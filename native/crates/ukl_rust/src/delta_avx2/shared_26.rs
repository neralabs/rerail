//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `enc_slope`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8173a8c2b63de0e2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x3_0, mut x3_8] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(0i64 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = i26eb9fbcfa37d8df(l, lid0, live, x1);
		let t5 = i26eb9fbcfa37d8df(l, lid0, live, x0);
		let t6 = iea16b1e97f0ac810(l, lid0, live, t4.as_ptr() as *const u8, 0u32, t5.as_ptr() as *const u8, 0u32);
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		x3_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t8, 16);
		let t9 = ix_on(live, t7);
		x3_8 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 16);
		x4 = lt64s(x3_8, splat64(0i64 as u64));
		let t10 = i0c3af27f6c67a55e(l, lid0, live, 0i64);
		let mut t11 = [[0u8; 16]; 8];
		let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
		let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
		for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
		let t14 = i434faa4ceb7b98e4(l, lid0, live, t10.as_ptr(), t11.as_ptr() as *const u8, 0u32);
		let mut t15 = [[0u8; 16]; 8];
		let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
		let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
		for j in 0..8 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[8 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		let t18 = i927d5541c11323ba(l, lid0, live, x4, t14.as_ptr() as *const u8, 0u32, t15.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t7);
		x3_0 = ld_u64((t18.as_ptr() as *const u8) as *const u8, t19, 16);
		let t20 = ix_on(live, t7);
		x3_8 = ld_u64((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 16);
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(x2[0], t21[0])]);
		x5 = cat_w(lo(t22), Z1);
		x6 = shl64(x3_0, 16u64 as u32);
		x7 = shr64(x3_0, 48u64 as u32);
		let (mut t23xl, mut t23xh, mut t23yl, mut t23yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t23xl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t23xh.as_mut_ptr().add(0), x7[1]); vst1q_u32(t23yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t23yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t23xh[j] as u64) << 32 | t23xl[j] as u64) as u64).checked_rem(((t23yh[j] as u64) << 32 | t23yl[j] as u64) as u64).unwrap_or(0) as u64; t23xl[j] = q as u32; t23xh[j] = (q >> 32) as u32; }
		let t24: R<1> = R([vld1q_u32(t23xl.as_ptr().add(0))]);
		let t25: R<1> = R([vld1q_u32(t23xh.as_ptr().add(0))]);
		x8 = cat_w(t24, t25);
		let t26 = shl64(x8, 32u64 as u32);
		let t27 = shr64(x6, 32u64 as u32);
		x9 = t26 | t27;
		let (mut t28xl, mut t28xh, mut t28yl, mut t28yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t28xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t28xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t28yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t28yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t28xh[j] as u64) << 32 | t28xl[j] as u64) as u64).checked_div(((t28yh[j] as u64) << 32 | t28yl[j] as u64) as u64).unwrap_or(0) as u64; t28xl[j] = q as u32; t28xh[j] = (q >> 32) as u32; }
		let t29: R<1> = R([vld1q_u32(t28xl.as_ptr().add(0))]);
		let t30: R<1> = R([vld1q_u32(t28xh.as_ptr().add(0))]);
		x10 = cat_w(t29, t30);
		let (mut t31xl, mut t31xh, mut t31yl, mut t31yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t31xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t31xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t31yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t31yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t31xh[j] as u64) << 32 | t31xl[j] as u64) as u64).checked_rem(((t31yh[j] as u64) << 32 | t31yl[j] as u64) as u64).unwrap_or(0) as u64; t31xl[j] = q as u32; t31xh[j] = (q >> 32) as u32; }
		let t32: R<1> = R([vld1q_u32(t31xl.as_ptr().add(0))]);
		let t33: R<1> = R([vld1q_u32(t31xh.as_ptr().add(0))]);
		x8 = cat_w(t32, t33);
		let t34 = shl64(x8, 32u64 as u32);
		let t35 = splat(4294967295u32);
		let t36: R<1> = R([vandq_u32(x6[0], t35[0])]);
		x9 = t34 | cat_w(t36, Z1);
		let t37 = shl64(x10, 32u64 as u32);
		let (mut t38xl, mut t38xh, mut t38yl, mut t38yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t38xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t38xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t38yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t38yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..8 { let q = (((t38xh[j] as u64) << 32 | t38xl[j] as u64) as u64).checked_div(((t38yh[j] as u64) << 32 | t38yl[j] as u64) as u64).unwrap_or(0) as u64; t38xl[j] = q as u32; t38xh[j] = (q >> 32) as u32; }
		let t39: R<1> = R([vld1q_u32(t38xl.as_ptr().add(0))]);
		let t40: R<1> = R([vld1q_u32(t38xh.as_ptr().add(0))]);
		let t41 = cat_w(t39, t40);
		x11 = t37 | t41;
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], x4[0])]);
		{
			let t45 = splat64(0u64) - x11;
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], x11[r], t42[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_runs_shape_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8173ce7b6f0c2fdd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `sk_labels_begin`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81cd153d6211179d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `wv_compare`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8228aa2bb06dde08(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if ((x0) == (0u32)) {
		res = x1 == x2;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1 != x2;
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 < x2;
		return res;
	}
	if ((x0) == (3u32)) {
		res = x1 <= x2;
		return res;
	}
	if ((x0) == (4u32)) {
		res = x1 > x2;
		return res;
	}
	res = x1 >= x2;
	return res;
}

/// `ukl_sg_sum`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82364be371bf28a3(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ifdfcf46e126f7f02(l, lid0, live, x0);
	return res;
}

/// `packed_perm`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82c196956b6d4d35(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 40u32, 8u32);
	x2 = x0.wrapping_add((t0 as u64) as usize);
	x3 = 0u32;
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	't1: loop {
		if !(x3 < x4) { break; }
		if (((x2.wrapping_add((((x3).wrapping_mul(200u32)) as u64) as usize).wrapping_add(0usize) as *const u32).read_unaligned()) == (x1)) {
			res = x2.wrapping_add((x3.wrapping_mul(200u32) as u64) as usize);
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 0u64 as u64 as usize as *const u8;
	return res;
}

/// `wv_xbound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82eb6cb1dfc06aac(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10 = [[0u8; 200]; 8];
	let mut x18 = [[0u8; 200]; 8];
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x3 = i4e7f85ed6c92bde8(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(x2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = Z1;
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13: R<1> = R([vceqq_u32(x3[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 120);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t24 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t17 = i173f440489d068de(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25: R<1> = R([vcneq_u32(x4[0], t8[0])]);
			let t26: R<1> = R([vandq_u32(t14[0], t25[0])]);
			if any(&t26) {
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
				} else {
					t27 = i91ca01abcac2a8ea(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t40 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t34 = iea8db5a70420b40d(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41: R<1> = R([vcltq_u32(x5[0], x6[0])]);
				let mut t42 = Z1;
				let t43: R<1> = R([vandq_u32(t26[0], t41[0])]);
				let t44: R<1> = R([vbicq_u32(t26[0], t41[0])]);
				{
					let t45: R<1> = R([vsubq_u32(x6[0], x5[0])]);
					t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
				}
				{
					let t46 = Z1;
					t42 = R([vbslq_u32(t44[0], t46[0], t42[0])]);
				}
				res = R([vbslq_u32(t26[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
			let t47: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t47) {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t53 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t48 = i7813a1234be5318a(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54: R<1> = R([vmvnq_u32(t48[0])]);
				let t55: R<1> = R([vandq_u32(t47[0], t54[0])]);
				{
					let t56 = Z1;
					res = R([vbslq_u32(t55[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(live[0], t13[0])]);
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 120);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 120);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 120);
			let t64: R<1>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t79);
			} else {
				t74 = i4761ca19c80b7dfd(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 120);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t91 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i072e3a104ad87eb0(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = i5c60ab2d2c727565(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
			}
			{
				let t97 = Z1;
				t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
			}
			x9 = t93;
			let t98: R<1> = R([vceqq_u32(x7[0], t8[0])]);
			let t99: R<1> = R([vandq_u32(t57[0], t98[0])]);
			{
				res = R([vbslq_u32(t99[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t99[0])]);
			}
			let t100: R<1> = R([vandq_u32(t57[0], live[0])]);
			if any(&t100) {
				let t101 = splat(4u32);
				let t102: R<1> = R([vceqq_u32(x3[0], t101[0])]);
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 120);
					let t107: R<1>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t111);
					} else {
						t107 = i5fc9e3d704c246fd(l, lid0, t103, t106, x2, 2u32);
					}
					let t114: R<1> = R([vceqq_u32(t107[0], t8[0])]);
					t104 = R([vbslq_u32(t103[0], t114[0], t104[0])]);
				}
				let t115: R<1> = R([vandq_u32(t100[0], t104[0])]);
				{
					let t116 = Z1;
					res = R([vbslq_u32(t115[0], t116[0], res[0])]);
					live = R([vbicq_u32(live[0], t115[0])]);
				}
				let t117: R<1> = R([vandq_u32(t100[0], live[0])]);
				if any(&t117) {
					let t118 = i5840b875e8d79415(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = core::mem::transmute::<R<1>, [u32; 8]>(t117);
					for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
					let t120 = bits(&t117);
					if t120.count_ones() <= 2 {
						let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let mut t123 = t120;
						while t123 != 0 {
							let j = t123.trailing_zeros() as usize;
							t123 &= t123 - 1;
							let t124: *const u8 = ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							id0e1e64fd7711eec(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t124, t121[j], t122[j]);
						}
					} else {
						if6e8544a64c3ae39(l, lid0, t117, x0b, x0i, x10.as_mut_ptr() as *const u8, 0u32, x2, x8);
					}
					let t125 = iea5f8d9ad63ad1f4(l, lid0, t117, x10.as_mut_ptr() as *const u8, 0u32);
					let t126: R<1> = R([vaddq_u32(t125[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t126[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t127 = ix_on(live, t0);
			let t128 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t127, 120);
			let t129: R<1>;
			let t130 = bits(&live);
			if t130.count_ones() <= 2 {
				let t131 = core::mem::transmute::<R<2>, [u32; 16]>(t128);
				let t132 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t133 = [0u32; 8];
				let mut t134 = t130;
				while t134 != 0 {
					let j = t134.trailing_zeros() as usize;
					t134 &= t134 - 1;
					let t135 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t131[8 + j] as u64) << 32 | t131[j] as u64) as usize as *const u8, t132[j], 2u32);
					t133[j] = t135;
				}
				t129 = core::mem::transmute::<[u32; 8], R<1>>(t133);
			} else {
				t129 = i5fc9e3d704c246fd(l, lid0, live, t128, x2, 2u32);
			}
			x11 = t129;
			let t136 = ix_on(live, t0);
			let t137 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t136, 120);
			let t138: R<1>;
			let t139 = bits(&live);
			if t139.count_ones() <= 2 {
				let t140 = core::mem::transmute::<R<2>, [u32; 16]>(t137);
				let t141 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t142 = [0u32; 8];
				let mut t143 = t139;
				while t143 != 0 {
					let j = t143.trailing_zeros() as usize;
					t143 &= t143 - 1;
					let t144 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t140[8 + j] as u64) << 32 | t140[j] as u64) as usize as *const u8, t141[j], 3u32);
					t142[j] = t144;
				}
				t138 = core::mem::transmute::<[u32; 8], R<1>>(t142);
			} else {
				t138 = i5fc9e3d704c246fd(l, lid0, live, t137, x2, 3u32);
			}
			x12 = t138;
			let t145 = ix_on(live, t0);
			let t146 = ld_u64(x0b as *const u8, t145, 120);
			let t147: R<1>;
			let t148 = bits(&live);
			if t148.count_ones() <= 2 {
				let t149 = core::mem::transmute::<R<2>, [u32; 16]>(t146);
				let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t151 = [0u32; 8];
				let mut t152 = t148;
				while t152 != 0 {
					let j = t152.trailing_zeros() as usize;
					t152 &= t152 - 1;
					let t153 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t149[8 + j] as u64) << 32 | t149[j] as u64) as usize as *const u8, t150[j]);
					t151[j] = vgetq_lane_u32::<0>(t153[0]);
				}
				t147 = core::mem::transmute::<[u32; 8], R<1>>(t151);
			} else {
				t147 = ia931b8b27c609d86(l, lid0, live, t146, x11);
			}
			x13 = t147;
			let t154 = ix_on(live, t0);
			let t155 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t154, 120);
			let t156: R<1>;
			let t157 = bits(&live);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 16]>(t155);
				let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t160 = [0u32; 8];
				let mut t161 = t157;
				while t161 != 0 {
					let j = t161.trailing_zeros() as usize;
					t161 &= t161 - 1;
					let t162 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j]);
					t160[j] = if t162 { u32::MAX } else { 0 };
				}
				t156 = core::mem::transmute::<[u32; 8], R<1>>(t160);
			} else {
				t156 = i9b718872bf565273(l, lid0, live, t155, x1);
			}
			let mut t163 = Z1;
			let t164: R<1> = R([vandq_u32(live[0], t156[0])]);
			let t165: R<1> = R([vbicq_u32(live[0], t156[0])]);
			{
				let t166 = splat((-1i32) as u32);
				t163 = R([vbslq_u32(t164[0], t166[0], t163[0])]);
			}
			{
				let t167 = splat(1i32 as u32);
				t163 = R([vbslq_u32(t165[0], t167[0], t163[0])]);
			}
			x14 = t163;
			let t168: R<1>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let mut t170 = [0u32; 8];
				let mut t171 = t169;
				while t171 != 0 {
					let j = t171.trailing_zeros() as usize;
					t171 &= t171 - 1;
					let t172 = i78fa0051023a8e26(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
					t170[j] = vgetq_lane_u32::<0>(t172[0]);
				}
				t168 = core::mem::transmute::<[u32; 8], R<1>>(t170);
			} else {
				t168 = i76ede5023530741f(l, lid0, live, x0b, x0i);
			}
			x15 = t168;
			let t173: R<1>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t177 = [0u32; 8];
				let mut t178 = t174;
				while t178 != 0 {
					let j = t178.trailing_zeros() as usize;
					t178 &= t178 - 1;
					let t179: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t180 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t179, t175[j] as i32, t176[j] != 0);
					t177[j] = if t180 { u32::MAX } else { 0 };
				}
				t173 = core::mem::transmute::<[u32; 8], R<1>>(t177);
			} else {
				t173 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t173;
			let t181: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t182: R<1>;
			let t183 = bits(&live);
			if t183.count_ones() <= 2 {
				let t184 = core::mem::transmute::<R<1>, [u32; 8]>(t181);
				let t185 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t186 = [0u32; 8];
				let mut t187 = t183;
				while t187 != 0 {
					let j = t187.trailing_zeros() as usize;
					t187 &= t187 - 1;
					let t188: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t189 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t188, t184[j] as i32, t185[j] != 0);
					t186[j] = if t189 { u32::MAX } else { 0 };
				}
				t182 = core::mem::transmute::<[u32; 8], R<1>>(t186);
			} else {
				t182 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t181, x15);
			}
			x17 = t182;
			let t190: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t191: R<1> = R([vandq_u32(live[0], t190[0])]);
			if any(&t191) {
				let t192: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t193: R<1> = R([vmvnq_u32(x17[0])]);
				let t194: R<1> = R([vorrq_u32(t192[0], t193[0])]);
				let t195: R<1> = R([vandq_u32(t191[0], t194[0])]);
				{
					let t196 = Z1;
					res = R([vbslq_u32(t195[0], t196[0], res[0])]);
					live = R([vbicq_u32(live[0], t195[0])]);
				}
				let t197: R<1> = R([vandq_u32(t191[0], live[0])]);
				if any(&t197) {
					let t198 = ix_on(t197, t0);
					let t199 = ld_u64(x0b as *const u8, t198, 120);
					let t200 = i834f346c3d6670a6(l, lid0, t197, t199, x11);
					let t201 = core::mem::transmute::<R<1>, [u32; 8]>(t197);
					for j in 0..8 { if t201[j] != 0 { core::ptr::copy(((t200.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
					let t202 = iea5f8d9ad63ad1f4(l, lid0, t197, x18.as_mut_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t197[0], t202[0], res[0])]);
					live = R([vbicq_u32(live[0], t197[0])]);
				}
			}
			if any(&live) {
				let mut t203 = Z1;
				let t204: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t205: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t204) {
					let t206 = ix_on(t204, t0);
					let t207 = ld_u64(x0b as *const u8, t206, 120);
					let t208: R<1>;
					let t209 = bits(&t204);
					if t209.count_ones() <= 2 {
						let t210 = core::mem::transmute::<R<2>, [u32; 16]>(t207);
						let t211 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t212 = [0u32; 8];
						let mut t213 = t209;
						while t213 != 0 {
							let j = t213.trailing_zeros() as usize;
							t213 &= t213 - 1;
							let t214 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t210[8 + j] as u64) << 32 | t210[j] as u64) as usize as *const u8, t211[j]);
							t212[j] = vgetq_lane_u32::<0>(t214[0]);
						}
						t208 = core::mem::transmute::<[u32; 8], R<1>>(t212);
					} else {
						t208 = ia931b8b27c609d86(l, lid0, t204, t207, x12);
					}
					let t215: R<1> = R([vsubq_u32(t208[0], x13[0])]);
					t203 = R([vbslq_u32(t204[0], t215[0], t203[0])]);
				}
				{
					let t216 = Z1;
					t203 = R([vbslq_u32(t205[0], t216[0], t203[0])]);
				}
				x19 = t203;
				let t217: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t218: R<1> = R([vmvnq_u32(x17[0])]);
				let t219: R<1> = R([vorrq_u32(t217[0], t218[0])]);
				let t220: R<1> = R([vandq_u32(live[0], t219[0])]);
				{
					res = R([vbslq_u32(t220[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t220[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t221 = live;
					loop {
						let t222: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t223: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t224: R<1> = R([vandq_u32(t222[0], t223[0])]);
						t221 = R([vandq_u32(t221[0], t224[0])]);
						if !any(&t221) { break; }
						let t225 = ix_on(t221, t0);
						let t226 = ld_u64(x0b as *const u8, t225, 120);
						let t227 = i8606449c724b172b(l, lid0, t221, t226, x20);
						let t228 = iota(0u32);
						let t229 = ix_on(t221, t228);
						let t230 = ld_u32((t227.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t229, 80);
						x20 = R([vbslq_u32(t221[0], t230[0], x20[0])]);
					}
					let t231: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t232: R<1> = R([vandq_u32(live[0], t231[0])]);
					{
						let t233: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t232[0], t233[0], res[0])]);
						live = R([vbicq_u32(live[0], t232[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t234 = live;
						loop {
							let t235: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t234 = R([vandq_u32(t234[0], t235[0])]);
							if !any(&t234) { break; }
							let t236 = ix_on(t234, t0);
							let t237 = ld_u64(x0b as *const u8, t236, 120);
							let t238 = i8606449c724b172b(l, lid0, t234, t237, x20);
							let t239: R<1>;
							let t240 = bits(&t234);
							if t240.count_ones() <= 2 {
								let mut t241 = [0u32; 8];
								let mut t242 = t240;
								while t242 != 0 {
									let j = t242.trailing_zeros() as usize;
									t242 &= t242 - 1;
									let t243: *const u8 = ((t238.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t244 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t243);
									t241[j] = t244;
								}
								t239 = core::mem::transmute::<[u32; 8], R<1>>(t241);
							} else {
								t239 = i54e2521cc0e44927(l, lid0, t234, t238.as_ptr() as *const u8, 0u32);
							}
							let t245: R<1> = R([vaddq_u32(x19[0], t239[0])]);
							x19 = R([vbslq_u32(t234[0], t245[0], x19[0])]);
							let t246 = iota(0u32);
							let t247 = ix_on(t234, t246);
							x20 = ld_u32((t238.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t247, 80);
							let t248: R<1> = R([vandq_u32(t234[0], live[0])]);
						}
						res = R([vbslq_u32(live[0], x19[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `cache_reindex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82f4f665ae52fb72(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i12904d9fceec0513(l, lid0, live, x0);
	if !(t0) {
		return;
	}
	let t1 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t1);
	x2 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	let t2: u32;
	if ((x1) > (16u32)) {
		t2 = x1;
	} else {
		t2 = 16u32;
	}
	x1 = t2;
	(x0.wrapping_add((x2 as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32);
	x3 = 0u32;
	loop {
		if !(x3 < 4u32) { break; }
		(x0.wrapping_add((x2 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x3) as u64) as usize) as *mut u16).write_unaligned(0u16);
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add((x2.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		(x0.wrapping_add((x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(352usize) as *mut u64).write_unaligned(x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64);
	(x0.wrapping_add(360usize) as *mut u64).write_unaligned(x2 as u64);
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
	x5 = 384u32;
	loop {
		if !(x5 < x2) { break; }
		let mut t5: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() <= 4u32;
		if t5 {
			t5 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		if t5 {
			id6889acb74cad66e(l, lid0, live, x0, x5);
		}
		x5 = icfbf9a2ce19e136f(l, lid0, live, x0, x5);
	}
}

/// `house_hash_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83073f3017bec0aa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x15 = [[0u8; 32]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z1; 3];
	let mut x12 = Z2;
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
		x11 = id6cb6480bc2e3961(l, lid0, live, arg1, arg0, arg2);
		let t11 = idb16c44b2d552bb4(l, lid0, live, x11);
		let t12 = splat(t11);
		let t13: R<1> = R([vcgeq_u32(t0[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(x11 as usize as u64);
			let t16 = Z1;
			let t17 = ida10d64194e4ab8c(l, lid0, live, t15, t0, t16);
			let t18: R<1> = R([t17[0]]);
			let t19 = splat64(arg0 as usize as u64);
			x12 = i46ba30499d95dd4a(l, lid0, live, t19, t18);
			let t20 = addrs_w(x12, live);
			let t21 = splat64(x11 as usize as u64);
			let t22 = splat(1u32);
			let t23 = ida10d64194e4ab8c(l, lid0, live, t21, t0, t22);
			x13 = R([t23[0]]);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(2u32);
			let t26 = ida10d64194e4ab8c(l, lid0, live, t24, t0, t25);
			x14 = R([t26[0]]);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t27[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words1(t29);
			stj_u32(live, t28, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words1(t29);
			stj_u32(live, t31, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words1(t29);
			stj_u32(live, t33, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words1(t29);
			stj_u32(live, t35, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words1(t29);
			stj_u32(live, t37, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words1(t29);
			stj_u32(live, t39, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words1(t29);
			stj_u32(live, t41, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words1(t29);
			stj_u32(live, t43, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46: R<1> = R([vaddq_u32(x14[0], t45[0])]);
			let t47 = splat(63u32);
			let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
			x16 = R([vshlq_u32(t48[0], vdupq_n_s32(-6))]);
			x17 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x17);
				let t51: R<1> = R([vcltq_u32(t50[0], x16[0])]);
				t49 = R([vandq_u32(t49[0], t51[0])]);
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
					let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						i59dc9adfdeb03ac8(l, lid0, t57, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x17);
					}
				} else {
					ieac529df256aa0ed(l, lid0, t49, x15.as_mut_ptr() as *const u8, 0u32, x12, x13, x14, x17);
				}
				let t58: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t59 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = 0u32;
			loop {
				if !(x19 < 8u32) { break; }
				x20 = 0u32;
				loop {
					if !(x20 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<1> = R([vshlq_u32(t61[0], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x20)) & 31) as i32)))]);
					let t63: R<1> = R([vandq_u32(t62[0], vdupq_n_u32(255))]);
					let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x19)).wrapping_add(x20)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
					let t65 = words1(t64);
					stj_u8(live, t63, |j| (x18 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x20;
					x20 = x20.wrapping_add(1u32);
				}
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
}

/// `wv_proposed`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8310554f47d8d5cc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x13 = [[0u8; 200]; 8];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x6 = i4e7f85ed6c92bde8(l, lid0, live, t7, x2);
	let t8 = Z1;
	x7 = t8;
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 120);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 120);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t15, 120);
	let t17 = ix_on(live, t0);
	let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 120);
	let t19 = ix_on(live, t0);
	let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
	let t21 = iad5df55d7c5124bd(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = i1a56240d19f65836(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 120);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 120);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 120);
	let t30 = splat(2u32);
	let t31 = i5eb6b67aede8ef98(l, lid0, live, t27, t29, t30);
	let t32: R<1> = R([t31[0]]);
	let t33 = t25 + cat_w(t32, Z1);
	let t34 = lda_u32(t33, live);
	x9 = i4761ca19c80b7dfd(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35: R<1> = R([vceqq_u32(x9[0], t22[0])]);
	let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
	{
		res = R([vbslq_u32(t36[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t36[0])]);
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = R([vceqq_u32(x6[0], t37[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 120);
		let t40: R<1>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t44 = [0u32; 8];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = core::mem::transmute::<[u32; 8], R<1>>(t44);
		} else {
			t40 = i5fc9e3d704c246fd(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47: R<1> = R([vceqq_u32(x11[0], t22[0])]);
		let t48: R<1> = R([vandq_u32(x10[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		{
			res = R([vbslq_u32(t49[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t49[0])]);
		}
		if any(&live) {
			let mut t50 = Z1;
			let t51: R<1> = R([vandq_u32(live[0], x10[0])]);
			let t52: R<1> = R([vbicq_u32(live[0], x10[0])]);
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 120);
				let t55: R<1>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = core::mem::transmute::<[u32; 8], R<1>>(t59);
				} else {
					t55 = ia931b8b27c609d86(l, lid0, t51, t54, x11);
				}
				t50 = R([vbslq_u32(t51[0], t55[0], t50[0])]);
			}
			{
				t50 = R([vbslq_u32(t52[0], t8[0], t50[0])]);
			}
			x12 = t50;
			let t62 = i5840b875e8d79415(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
			x14 = i47bcc84841f33d29(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t64 = live;
			loop {
				let t65: R<1> = R([vcneq_u32(x14[0], t22[0])]);
				t64 = R([vandq_u32(t64[0], t65[0])]);
				if !any(&t64) { break; }
				let mut t66 = Z1;
				let t67: R<1> = R([vandq_u32(t64[0], x10[0])]);
				let mut t68: R<1> = x10;
				if any(&t67) {
					let t69: R<1> = R([vcgeq_u32(x14[0], x12[0])]);
					let t70: R<1> = R([vbicq_u32(t67[0], t69[0])]);
					let mut t71: R<1> = t69;
					if any(&t70) {
						let t72 = ix_on(t70, t0);
						let t73 = ld_u64(x0b as *const u8, t72, 120);
						let t74 = i528d0ba5eb22eeb9(l, lid0, t70, t73, x11, x14);
						let t75: R<1> = R([vmvnq_u32(t74[0])]);
						t71 = R([vbslq_u32(t70[0], t75[0], t71[0])]);
					}
					t68 = R([vbslq_u32(t67[0], t71[0], t68[0])]);
				}
				let t76: R<1> = R([vandq_u32(t64[0], t68[0])]);
				if any(&t76) {
					t66 = R([vorrq_u32(t66[0], t76[0])]);
				}
				let t77: R<1> = R([vbicq_u32(vandq_u32(t64[0], live[0]), t66[0])]);
				if any(&t77) {
					let t78 = i5223d96bca0dc8e6(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t79: R<1> = R([vmvnq_u32(t78[0])]);
					let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
					if any(&t80) {
						t66 = R([vorrq_u32(t66[0], t80[0])]);
					}
					let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t66[0])]);
					if any(&t81) {
						let t82 = ix_on(t81, t0);
						let t83 = ld_u64(x0b as *const u8, t82, 120);
						let t84 = ix_on(t81, t0);
						let t85 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t84, 120);
						let t86 = ix_on(t81, t0);
						let t87 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t86, 120);
						let t88 = ix_on(t81, t0);
						let t89 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t88, 120);
						let t90 = ix_on(t81, t0);
						let t91 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t90, 120);
						let t92 = ix_on(t81, t0);
						let t93 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t92, 120);
						let t94: R<1>;
						let t95 = bits(&t81);
						if t95.count_ones() <= 2 {
							let t96 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
							let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = core::mem::transmute::<[u32; 8], R<1>>(t98);
						} else {
							t94 = iad5df55d7c5124bd(l, lid0, t81, t93, x1);
						}
						let t101 = i1a56240d19f65836(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102: R<1> = R([vaddq_u32(x4[0], x7[0])]);
						let t103 = idc7417656ed42a0c(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104: R<1> = R([vaddq_u32(x7[0], t103[0])]);
						x7 = R([vbslq_u32(t81[0], t104[0], x7[0])]);
					}
				}
				let t105: R<1> = R([vandq_u32(t64[0], live[0])]);
				let t106 = i47bcc84841f33d29(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = R([vbslq_u32(t105[0], t106[0], x14[0])]);
			}
			res = R([vbslq_u32(live[0], x7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `runs_sign`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i831f1dd950df02ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i832571e07e236597(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = i17d75b1609337e35(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `ch_fn_f`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8325e7d25dbae902(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = ifd3afb788f5e3f41(l, lid0, live, t0, x1, t1);
	let t3 = splat(255u32);
	res = R([vandq_u32(t2[0], t3[0])]);
	return res;
}

/// `ch_stratum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i832ae3581f2bb3da(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = ia1a2a0cc8a6a7896(l, lid0, live, a1, a0, 0u32, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(1u32);
		let t8 = ie66e47c31f67939d(l, lid0, t4, t5, t6, x2, t7);
		let t9: R<1> = R([t8[0]]);
		t2 = R([vbslq_u32(t4[0], t9[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834f346c3d6670a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 200]; 8] {
	let mut x2 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 200));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(140u64 as usize) as *mut u8).add(t2[j] as usize * 200));
	let t3 = splat(4294967295u32);
	let t4 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(144u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = words1(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(148u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = Z1;
	let t7 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	let t8 = splat(2u32);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(152u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(156u64 as usize) as *mut u8).add(t10[j] as usize * 200));
	let t11 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(160u64 as usize) as *mut u8).add(t11[j] as usize * 200));
	let t12 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(164u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(168u64 as usize) as *mut u8).add(t13[j] as usize * 200));
	let t14 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(172u64 as usize) as *mut u8).add(t14[j] as usize * 200));
	let t15 = splat64(0u64);
	let t16 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = splat64(0i64 as u64);
	let t19 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t19[j] as usize * 200));
	let t20 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = words1(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t21[j] as usize * 200));
	let t22 = words1(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t23[j] as usize * 200));
	let t24 = words1(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t24[j] as usize * 200));
	let t25 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t25[j] as usize * 200));
	let t26 = words1(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t26[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83b9a2288b0dd3c6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 200] {
	let mut x2 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `wave_head_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83f656a06270983a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_past`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i841ace4ff1a53720(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, t4);
		let t8 = i9a821bfbf336214e(l, lid0, t4, x1b, x1i, x2, t7);
		let t9 = x0 + splat64(192u64);
		let t10 = lda_u64(t9, t4);
		let t11 = ge64s(t8, t10);
		t5 = R([vbslq_u32(t4[0], t11[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `wv_xany`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i843dd519a5be76e6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let mut x5 = [[0u8; 200]; 8];
	let [mut x3, mut x4, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x3 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i5eb6b67aede8ef98(l, lid0, live, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, live);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			let t34 = splat(x2);
			t27 = i4761ca19c80b7dfd(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t36[0], t37[0], res[0])]);
			live = R([vbicq_u32(live[0], t36[0])]);
		}
		if any(&live) {
			let t38 = i9dccbe0a50f88c27(l, lid0, live, x0b, x0i, x1, x3, x4);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t39[j] != 0 { core::ptr::copy(((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
			x6 = ia6a089b5ddbd4809(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let mut t40 = live;
			loop {
				let t41: R<1> = R([vcneq_u32(x6[0], t6[0])]);
				t40 = R([vandq_u32(t40[0], t41[0])]);
				if !any(&t40) { break; }
				let t42 = ib6dbcca17e69abd8(l, lid0, t40, x0b, x0i, x1, x3, x4, x6);
				let t43: R<1> = R([vandq_u32(t40[0], t42[0])]);
				{
					let t44 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t43[0], t44[0], res[0])]);
					live = R([vbicq_u32(live[0], t43[0])]);
				}
				let t45: R<1> = R([vandq_u32(t40[0], live[0])]);
				x6 = ia6a089b5ddbd4809(l, lid0, t45, x5.as_mut_ptr() as *const u8, 0u32);
				t40 = R([vandq_u32(t40[0], live[0])]);
			}
			if any(&live) {
				let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t46[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i843ec1208e80c34d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i7027bd2a5f43b330(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t5, t7, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<2>;
			let t27 = bits(&t24);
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
				t26 = i8662c43f4e55a1aa(l, lid0, t24, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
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
					t46 = i22e1dc45614ecf98(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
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
					t60 = i87ee83fcd475e0d9(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `po_added`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85081aa5721dca26(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = splat64(65536u64);
	let t4 = i10d091c8a05d7d02(l, lid0, live, t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 48);
	let t7 = ifb0ed58d024ed8fa(l, lid0, live, t4, t6);
	let t8 = i20b42e3bc53d17de(l, lid0, live, x2, t7);
	let t9 = ifb0ed58d024ed8fa(l, lid0, live, x1, t8);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 48);
	let t12 = i10d091c8a05d7d02(l, lid0, live, t11, t3);
	res = ifb0ed58d024ed8fa(l, lid0, live, t9, t12);
	return res;
}

/// `po_cost`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8514cd365766357c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = splat64(65536u64);
	let t4 = i10d091c8a05d7d02(l, lid0, live, t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
	res = ifb0ed58d024ed8fa(l, lid0, live, t4, t6);
	return res;
}

/// `runs_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85354f40b8bb50f2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	i111df4cd4a9c0e4d(l, lid0, live, x0, x1, x2);
}

/// `sk_reading`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85aad59ef921ffa9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: &mut [R<2>; 3]) -> R<1> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let mut x18: u64 = 0;
	let mut x21: u64 = 0;
	let mut x24: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x5, mut x9, mut x11] = [Z1; 3];
	let [mut x6, mut x7, mut x8, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x22, mut x23, mut x25, mut x26, mut x27, mut x29, mut x30] = [Z2; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words1(t0);
	stj_u32(live, x2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words1(t0);
	stj_u8(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x5 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t11 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x6 = t11;
		let t18 = splat64(0u64);
		x7 = t18;
		x8 = t18;
		let t19 = Z1;
		x9 = t19;
		x10 = 0u32;
		loop {
			if !(x10 < 256u32) { break; }
			x11 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			let t20: R<2>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i488fb76ad6429a6c(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t20 = i1ba7e7d4a9126123(l, lid0, live, x11);
			}
			x7 = x7 + t20;
			let t27: R<1> = R([vceqq_u32(x11[0], t19[0])]);
			let mut t28 = Z1;
			let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
			{
				t28 = R([vbslq_u32(t29[0], t7[0], t28[0])]);
			}
			{
				t28 = R([vbslq_u32(t30[0], t19[0], t28[0])]);
			}
			x9 = R([vaddq_u32(x9[0], t28[0])]);
			let t31 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 256u32) { break; }
			let t32: R<2>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t37 = i5ad7abb50c6bcaf2(l, lid0, t36);
					let t38: u64 = t37;
					t34[j] = t38 as u32;
					t34[8 + j] = (t38 >> 32) as u32;
				}
				t32 = core::mem::transmute::<[u32; 16], R<2>>(t34);
			} else {
				t32 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			}
			let t39: R<2>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t32);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64);
					let t45: u64 = t44 as u64;
					t42[j] = t45 as u32;
					t42[8 + j] = (t45 >> 32) as u32;
				}
				t39 = core::mem::transmute::<[u32; 16], R<2>>(t42);
			} else {
				t39 = icf9216f333892545(l, lid0, live, t32);
			}
			let t46: R<1> = R([t39[0]]);
			x13 = sx64(t46);
			let t47 = lt64s(x13, splat64(0i64 as u64));
			let mut t48 = Z2;
			let t49: R<1> = R([vandq_u32(live[0], t47[0])]);
			let t50: R<1> = R([vbicq_u32(live[0], t47[0])]);
			{
				let t51 = splat64(0u64) - x13;
				t48 = R(core::array::from_fn(|r| vbslq_u32(t49[0], t51[r], t48[r])));
			}
			{
				t48 = R(core::array::from_fn(|r| vbslq_u32(t50[0], x13[r], t48[r])));
			}
			x14 = t48;
			let t52 = x14 * x14;
			let t53: R<2>;
			let t54 = bits(&live);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t52);
				let mut t57 = [0u32; 16];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					let t60: u64 = t59;
					t57[j] = t60 as u32;
					t57[8 + j] = (t60 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 16], R<2>>(t57);
			} else {
				t53 = ifb0ed58d024ed8fa(l, lid0, live, x8, t52);
			}
			x8 = t53;
			let t61 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t62: R<2>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let mut t64 = [0u32; 16];
			let mut t65 = t63;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t67 = i5ad7abb50c6bcaf2(l, lid0, t66);
				let t68: u64 = t67;
				t64[j] = t68 as u32;
				t64[8 + j] = (t68 >> 32) as u32;
			}
			t62 = core::mem::transmute::<[u32; 16], R<2>>(t64);
		} else {
			t62 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t62;
		x16 = t18;
		x17 = t18;
		let t69 = ix_on(live, t0);
		let t70 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t69, 24);
		let t71: R<1> = R([vceqzq_u32(t70[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			let t73 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t72[0], t73[0], res[0])]);
			live = R([vbicq_u32(live[0], t72[0])]);
		}
		if any(&live) {
			let t74: R<1> = R([vceqq_u32(x5[0], t19[0])]);
			let t75: R<1> = R([vandq_u32(live[0], t74[0])]);
			if any(&t75) {
				let t76 = lt64(splat64(64u64), x15);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				{
					let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t77[0], t78[0], res[0])]);
					live = R([vbicq_u32(live[0], t77[0])]);
				}
				let t79: R<1> = R([vandq_u32(t75[0], live[0])]);
				if any(&t79) {
					x18 = 0u64;
					let mut t80 = t79;
					loop {
						let t81 = lt64(splat64(x18), x15);
						let t82 = ix_on(t80, t0);
						let t83 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t82, 24);
						let t84: R<1> = R([vtstq_u32(t83[0], t83[0])]);
						let t85: R<1> = R([vandq_u32(t81[0], t84[0])]);
						t80 = R([vandq_u32(t80[0], t85[0])]);
						if !any(&t80) { break; }
						let t86: R<2>;
						let t87 = bits(&t80);
						if t87.count_ones() <= 2 {
							let mut t88 = [0u32; 16];
							let mut t89 = t87;
							while t89 != 0 {
								let j = t89.trailing_zeros() as usize;
								t89 &= t89 - 1;
								let t90: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t91 = i5ad7abb50c6bcaf2(l, lid0, t90);
								let t92: u64 = t91;
								t88[j] = t92 as u32;
								t88[8 + j] = (t92 >> 32) as u32;
							}
							t86 = core::mem::transmute::<[u32; 16], R<2>>(t88);
						} else {
							t86 = i1420ba1b9add0390(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						let t93: R<2>;
						let t94 = bits(&t80);
						if t94.count_ones() <= 2 {
							let mut t95 = [0u32; 16];
							let mut t96 = t94;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t98 = i5ad7abb50c6bcaf2(l, lid0, t97);
								let t99: u64 = t98;
								t95[j] = t99 as u32;
								t95[8 + j] = (t99 >> 32) as u32;
							}
							t93 = core::mem::transmute::<[u32; 16], R<2>>(t95);
						} else {
							t93 = i1420ba1b9add0390(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x19 = t93;
						let t100 = lt64s(splat64(0i64 as u64), x19);
						let mut t101 = Z1;
						let t102: R<1> = R([vandq_u32(t80[0], t100[0])]);
						let t103: R<1> = R([vbicq_u32(t80[0], t100[0])]);
						{
							t101 = R([vbslq_u32(t102[0], t7[0], t101[0])]);
						}
						{
							t101 = R([vbslq_u32(t103[0], t19[0], t101[0])]);
						}
						let t104: R<1> = R([t101[0]]);
						let t105 = x16 + cat_w(t104, Z1);
						x16 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t105[r], x16[r])));
						let t106 = x19 * x19;
						let t107 = x17 + t106;
						x17 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t107[r], x17[r])));
						let t108: R<1> = R([vandq_u32(t80[0], live[0])]);
						let t109 = x18;
						x18 = x18.wrapping_add(1u64);
					}
				}
			}
			let t110: R<1> = R([vbicq_u32(live[0], t74[0])]);
			if any(&t110) {
				let t111: R<1> = R([vceqq_u32(x5[0], t7[0])]);
				let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
				if any(&t112) {
					let t113: R<2>;
					let t114 = bits(&t112);
					if t114.count_ones() <= 2 {
						let mut t115 = [0u32; 16];
						let mut t116 = t114;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t118 = i5ad7abb50c6bcaf2(l, lid0, t117);
							let t119: u64 = t118;
							t115[j] = t119 as u32;
							t115[8 + j] = (t119 >> 32) as u32;
						}
						t113 = core::mem::transmute::<[u32; 16], R<2>>(t115);
					} else {
						t113 = i1420ba1b9add0390(l, lid0, t112, x4.as_mut_ptr() as *const u8, 0u32);
					}
					x20 = t18;
					x21 = 0u64;
					let mut t120 = t112;
					loop {
						let t121 = lt64(splat64(x21), x15);
						let t122 = ix_on(t120, t0);
						let t123 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t122, 24);
						let t124: R<1> = R([vtstq_u32(t123[0], t123[0])]);
						let t125: R<1> = R([vandq_u32(t121[0], t124[0])]);
						t120 = R([vandq_u32(t120[0], t125[0])]);
						if !any(&t120) { break; }
						let t126: R<2>;
						let t127 = bits(&t120);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 16];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t131 = i5ad7abb50c6bcaf2(l, lid0, t130);
								let t132: u64 = t131;
								t128[j] = t132 as u32;
								t128[8 + j] = (t132 >> 32) as u32;
							}
							t126 = core::mem::transmute::<[u32; 16], R<2>>(t128);
						} else {
							t126 = i1420ba1b9add0390(l, lid0, t120, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x22 = t126;
						x20 = x20 + x22;
						let t133 = eq64(x22, splat64(0u64));
						let t134: R<1> = R([vandq_u32(vdupq_n_u32(if x21 > 0u64 { u32::MAX } else { 0 }), t133[0])]);
						let t135 = ge64(x20, splat64(4096u64));
						let t136: R<1> = R([vorrq_u32(t134[0], t135[0])]);
						let t137: R<1> = R([vandq_u32(t120[0], t136[0])]);
						{
							let t138 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t137[0], t138[0], res[0])]);
							live = R([vbicq_u32(live[0], t137[0])]);
						}
						let t139: R<1> = R([vandq_u32(t120[0], live[0])]);
						if any(&t139) {
							let t140: R<2>;
							let t141 = bits(&t139);
							if t141.count_ones() <= 2 {
								let mut t142 = [0u32; 16];
								let mut t143 = t141;
								while t143 != 0 {
									let j = t143.trailing_zeros() as usize;
									t143 &= t143 - 1;
									let t144: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t145 = i5ad7abb50c6bcaf2(l, lid0, t144);
									let t146: u64 = t145;
									t142[j] = t146 as u32;
									t142[8 + j] = (t146 >> 32) as u32;
								}
								t140 = core::mem::transmute::<[u32; 16], R<2>>(t142);
							} else {
								t140 = i1420ba1b9add0390(l, lid0, t139, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x23 = t140;
							let t147 = x23 * x23;
							let t148 = x17 + t147;
							x17 = R(core::array::from_fn(|r| vbslq_u32(t139[0], t148[r], x17[r])));
						}
						let t149: R<1> = R([vandq_u32(t120[0], live[0])]);
						let t150 = x21;
						x21 = x21.wrapping_add(1u64);
						t120 = R([vandq_u32(t120[0], live[0])]);
					}
					let t151: R<1> = R([vandq_u32(t112[0], live[0])]);
					if any(&t151) {
						x16 = R(core::array::from_fn(|r| vbslq_u32(t151[0], x15[r], x16[r])));
					}
				}
				let t152: R<1> = R([vbicq_u32(t110[0], t111[0])]);
				if any(&t152) {
					let t153 = splat(2u32);
					let t154: R<1> = R([vceqq_u32(x5[0], t153[0])]);
					let t155: R<1> = R([vandq_u32(t152[0], t154[0])]);
					if any(&t155) {
						x24 = 0u64;
						let mut t156 = t155;
						loop {
							let t157 = lt64(splat64(x24), x15);
							let t158 = ix_on(t156, t0);
							let t159 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t158, 24);
							let t160: R<1> = R([vtstq_u32(t159[0], t159[0])]);
							let t161: R<1> = R([vandq_u32(t157[0], t160[0])]);
							t156 = R([vandq_u32(t156[0], t161[0])]);
							if !any(&t156) { break; }
							let t162: R<2>;
							let t163 = bits(&t156);
							if t163.count_ones() <= 2 {
								let mut t164 = [0u32; 16];
								let mut t165 = t163;
								while t165 != 0 {
									let j = t165.trailing_zeros() as usize;
									t165 &= t165 - 1;
									let t166: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t167 = i5ad7abb50c6bcaf2(l, lid0, t166);
									let t168: u64 = t167;
									t164[j] = t168 as u32;
									t164[8 + j] = (t168 >> 32) as u32;
								}
								t162 = core::mem::transmute::<[u32; 16], R<2>>(t164);
							} else {
								t162 = i1420ba1b9add0390(l, lid0, t156, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x25 = t162;
							let t169: R<2>;
							let t170 = bits(&t156);
							if t170.count_ones() <= 2 {
								let mut t171 = [0u32; 16];
								let mut t172 = t170;
								while t172 != 0 {
									let j = t172.trailing_zeros() as usize;
									t172 &= t172 - 1;
									let t173: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t174 = i5ad7abb50c6bcaf2(l, lid0, t173);
									let t175: u64 = t174;
									t171[j] = t175 as u32;
									t171[8 + j] = (t175 >> 32) as u32;
								}
								t169 = core::mem::transmute::<[u32; 16], R<2>>(t171);
							} else {
								t169 = i1420ba1b9add0390(l, lid0, t156, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x26 = t169;
							let t176 = ge64(x25, splat64(4294967296u64));
							let t177: R<1> = R([vandq_u32(t156[0], t176[0])]);
							{
								let t178 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t177[0], t178[0], res[0])]);
								live = R([vbicq_u32(live[0], t177[0])]);
							}
							let t179: R<1> = R([vandq_u32(t156[0], live[0])]);
							if any(&t179) {
								let t180 = lt64(splat64(0u64), x26);
								let t181: R<1> = R([vandq_u32(t179[0], t180[0])]);
								{
									let t182 = x16 + splat64(1u64);
									let t183 = x16;
									x16 = R(core::array::from_fn(|r| vbslq_u32(t181[0], t182[r], x16[r])));
									let t184 = x26 * x26;
									let t185 = x17 + t184;
									x17 = R(core::array::from_fn(|r| vbslq_u32(t181[0], t185[r], x17[r])));
								}
							}
							let t186: R<1> = R([vandq_u32(t156[0], live[0])]);
							let t187 = x24;
							x24 = x24.wrapping_add(1u64);
							t156 = R([vandq_u32(t156[0], live[0])]);
						}
						let t188: R<1> = R([vandq_u32(t155[0], live[0])]);
						if any(&t188) {
							let t189 = lt64(splat64(1024u64), x15);
							let t190: R<1> = R([vandq_u32(t188[0], t189[0])]);
							{
								let t191 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t190[0], t191[0], res[0])]);
								live = R([vbicq_u32(live[0], t190[0])]);
							}
						}
					}
					let t192: R<1> = R([vbicq_u32(t152[0], t154[0])]);
					if any(&t192) {
						let t193 = splat(3u32);
						let t194: R<1> = R([vceqq_u32(x5[0], t193[0])]);
						let t195: R<1> = R([vandq_u32(t192[0], t194[0])]);
						if any(&t195) {
							x27 = t18;
							x28 = 0u64;
							let mut t196 = t195;
							loop {
								let t197 = lt64(splat64(x28), x15);
								let t198 = ix_on(t196, t0);
								let t199 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t198, 24);
								let t200: R<1> = R([vtstq_u32(t199[0], t199[0])]);
								let t201: R<1> = R([vandq_u32(t197[0], t200[0])]);
								t196 = R([vandq_u32(t196[0], t201[0])]);
								if !any(&t196) { break; }
								let t202: R<2>;
								let t203 = bits(&t196);
								if t203.count_ones() <= 2 {
									let mut t204 = [0u32; 16];
									let mut t205 = t203;
									while t205 != 0 {
										let j = t205.trailing_zeros() as usize;
										t205 &= t205 - 1;
										let t206: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
										let t207 = i5ad7abb50c6bcaf2(l, lid0, t206);
										let t208: u64 = t207;
										t204[j] = t208 as u32;
										t204[8 + j] = (t208 >> 32) as u32;
									}
									t202 = core::mem::transmute::<[u32; 16], R<2>>(t204);
								} else {
									t202 = i1420ba1b9add0390(l, lid0, t196, x4.as_mut_ptr() as *const u8, 0u32);
								}
								x29 = t202;
								x27 = x27 + x29;
								let t209 = eq64(x29, splat64(0u64));
								let t210: R<1> = R([vandq_u32(vdupq_n_u32(if x28 > 0u64 { u32::MAX } else { 0 }), t209[0])]);
								let t211 = ge64(x27, splat64(256u64.wrapping_mul(32u64)));
								let t212: R<1> = R([vorrq_u32(t210[0], t211[0])]);
								let t213: R<1> = R([vandq_u32(t196[0], t212[0])]);
								{
									let t214 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									res = R([vbslq_u32(t213[0], t214[0], res[0])]);
									live = R([vbicq_u32(live[0], t213[0])]);
								}
								let t215: R<1> = R([vandq_u32(t196[0], live[0])]);
								if any(&t215) {
									let t216: R<2>;
									let t217 = bits(&t215);
									if t217.count_ones() <= 2 {
										let mut t218 = [0u32; 16];
										let mut t219 = t217;
										while t219 != 0 {
											let j = t219.trailing_zeros() as usize;
											t219 &= t219 - 1;
											let t220: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
											let t221 = i5ad7abb50c6bcaf2(l, lid0, t220);
											let t222: u64 = t221;
											t218[j] = t222 as u32;
											t218[8 + j] = (t222 >> 32) as u32;
										}
										t216 = core::mem::transmute::<[u32; 16], R<2>>(t218);
									} else {
										t216 = i1420ba1b9add0390(l, lid0, t215, x4.as_mut_ptr() as *const u8, 0u32);
									}
								}
								let t223: R<1> = R([vandq_u32(t196[0], live[0])]);
								let t224 = x28;
								x28 = x28.wrapping_add(1u64);
								t196 = R([vandq_u32(t196[0], live[0])]);
							}
							let t225: R<1> = R([vandq_u32(t195[0], live[0])]);
							if any(&t225) {
								let t226: R<2>;
								let t227 = bits(&t225);
								if t227.count_ones() <= 2 {
									let t228 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
									let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
									let t230 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let mut t231 = [0u32; 16];
									let mut t232 = t227;
									while t232 != 0 {
										let j = t232.trailing_zeros() as usize;
										t232 &= t232 - 1;
										let t233 = i13b420b068968acb(l, lid0, splat(u32::MAX), (t228[8 + j] as u64) << 32 | t228[j] as u64, t229[j], (t230[8 + j] as u64) << 32 | t230[j] as u64);
										let t234: u64 = t233;
										t231[j] = t234 as u32;
										t231[8 + j] = (t234 >> 32) as u32;
									}
									t226 = core::mem::transmute::<[u32; 16], R<2>>(t231);
								} else {
									t226 = i9bbaa6425ba6f401(l, lid0, t225, x7, x9, x6);
								}
								x16 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t226[r], x16[r])));
								let t235: R<2>;
								let t236 = bits(&t225);
								if t236.count_ones() <= 2 {
									let t237 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let t238 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let mut t239 = [0u32; 16];
									let mut t240 = t236;
									while t240 != 0 {
										let j = t240.trailing_zeros() as usize;
										t240 &= t240 - 1;
										let t241 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t237[8 + j] as u64) << 32 | t237[j] as u64, (t238[8 + j] as u64) << 32 | t238[j] as u64);
										let t242: u64 = t241;
										t239[j] = t242 as u32;
										t239[8 + j] = (t242 >> 32) as u32;
									}
									t235 = core::mem::transmute::<[u32; 16], R<2>>(t239);
								} else {
									t235 = i10d091c8a05d7d02(l, lid0, t225, x6, x6);
								}
								x30 = t235;
								let t243 = lt64(x8, x6);
								let mut t244 = Z2;
								let t245: R<1> = R([vandq_u32(t225[0], t243[0])]);
								let t246: R<1> = R([vbicq_u32(t225[0], t243[0])]);
								{
									t244 = R(core::array::from_fn(|r| vbslq_u32(t245[0], x6[r], t244[r])));
								}
								{
									let t247 = lt64(x30, x8);
									let mut t248 = Z2;
									let t249: R<1> = R([vandq_u32(t246[0], t247[0])]);
									let t250: R<1> = R([vbicq_u32(t246[0], t247[0])]);
									{
										t248 = R(core::array::from_fn(|r| vbslq_u32(t249[0], x30[r], t248[r])));
									}
									{
										t248 = R(core::array::from_fn(|r| vbslq_u32(t250[0], x8[r], t248[r])));
									}
									t244 = R(core::array::from_fn(|r| vbslq_u32(t246[0], t248[r], t244[r])));
								}
								x17 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t244[r], x17[r])));
							}
						}
						let t251: R<1> = R([vbicq_u32(t192[0], t194[0])]);
						{
							let t252 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t251[0], t252[0], res[0])]);
							live = R([vbicq_u32(live[0], t251[0])]);
						}
					}
				}
			}
			if any(&live) {
				let t253 = ix_on(live, t0);
				let t254 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t253, 24);
				let t255: R<1> = R([vceqzq_u32(t254[0])]);
				let t256 = ix_on(live, t0);
				let t257 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t256, 24);
				let t258: R<1> = R([vcneq_u32(t257[0], x2[0])]);
				let t259: R<1> = R([vorrq_u32(t255[0], t258[0])]);
				let t260: R<1> = R([vandq_u32(live[0], t259[0])]);
				{
					let t261 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t260[0], t261[0], res[0])]);
					live = R([vbicq_u32(live[0], t260[0])]);
				}
				if any(&live) {
					(*x3)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x6[r], (*x3)[0][r])));
					(*x3)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], x16[r], (*x3)[1][r])));
					(*x3)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], x17[r], (*x3)[2][r])));
					let t262 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t262[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wv_xvalue`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85b554d264b6a76f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(40usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = splat(253u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(t7[0], x2[0])]);
		let t9: R<1>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t11[j]);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat64(a1 as usize as u64);
			let t16 = splat(a2);
			t9 = i5eb6b67aede8ef98(l, lid0, t6, t15, t16, t8);
		}
		let t17 = ix_on(t6, t9);
		let t18 = ld_u32(a1 as *const u8, t17, 1);
		let t19: R<2>;
		let t20 = bits(&t6);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i358eb926e38b5413(l, lid0, splat(u32::MAX), a0, t21[j]);
				let t25: u64 = t24 as u64;
				t22[j] = t25 as u32;
				t22[8 + j] = (t25 >> 32) as u32;
			}
			t19 = core::mem::transmute::<[u32; 16], R<2>>(t22);
		} else {
			let t26 = splat64(a0 as usize as u64);
			t19 = i161679ae21517bdb(l, lid0, t6, t26, t18);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t19[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, 0u32);
				t29[j] = t31;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			let t32 = ida1ddee9d697f8f3(l, lid0, live, a1, a2, 0u32);
			t27 = splat(t32);
		}
		let t33 = ix_on(live, t27);
		let t34 = ld_u32(a1 as *const u8, t33, 1);
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
			let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t39 = [0u32; 8];
			let mut t40 = t36;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i9dffd2ab33210322(l, lid0, splat(u32::MAX), a3, t37[j], t38[j]);
				t39[j] = t41;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t39);
		} else {
			let t42 = splat64(a3 as usize as u64);
			t35 = i374348aecf310442(l, lid0, live, t42, t34, x2);
		}
		x4 = t35;
		let t43: R<1>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t46 = [0u32; 8];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), a3, t45[j]);
				t46[j] = t48;
			}
			t43 = core::mem::transmute::<[u32; 8], R<1>>(t46);
		} else {
			let t49 = splat64(a3 as usize as u64);
			t43 = i7c06c1558ed043dc(l, lid0, live, t49, x4);
		}
		let t50: R<1>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let mut t53 = [0u32; 8];
			let mut t54 = t51;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = i0eef5517b0747716(l, lid0, splat(u32::MAX), a4, t52[j]);
				t53[j] = vgetq_lane_u32::<0>(t55[0]);
			}
			t50 = core::mem::transmute::<[u32; 8], R<1>>(t53);
		} else {
			let t56 = splat64(a4 as usize as u64);
			t50 = id5731f759ce68c43(l, lid0, live, t56, t43);
		}
		x5 = t50;
		let t57: R<1>;
		let t58 = bits(&live);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t59[j]);
				t60[j] = t62;
			}
			t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
		} else {
			let t63 = splat64(a3 as usize as u64);
			t57 = i4e7f85ed6c92bde8(l, lid0, live, t63, x4);
		}
		let t64 = splat(2u32);
		let t65: R<1> = R([vceqq_u32(t57[0], t64[0])]);
		let mut t66 = Z1;
		let t67: R<1> = R([vandq_u32(live[0], t65[0])]);
		let t68: R<1> = R([vbicq_u32(live[0], t65[0])]);
		if any(&t67) {
			let t69: R<1>;
			let t70 = bits(&t67);
			if t70.count_ones() <= 2 {
				let t71 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t72 = [0u32; 8];
				let mut t73 = t70;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t71[j]);
					t72[j] = t74;
				}
				t69 = core::mem::transmute::<[u32; 8], R<1>>(t72);
			} else {
				let t75 = splat64(a4 as usize as u64);
				t69 = i0634ea037a392563(l, lid0, t67, t75, x0.wrapping_add(40usize), x5);
			}
			t66 = R([vbslq_u32(t67[0], t69[0], t66[0])]);
		}
		{
			let t76 = splat(4294967295u32);
			t66 = R([vbslq_u32(t68[0], t76[0], t66[0])]);
		}
		x6 = t66;
		let t77 = splat(4294967295u32);
		let t78: R<1> = R([vcneq_u32(x6[0], t77[0])]);
		let t79: R<1> = R([vandq_u32(live[0], t78[0])]);
		if any(&t79) {
			let t80: R<2>;
			let t81 = bits(&t79);
			if t81.count_ones() <= 2 {
				let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t83 = [0u32; 16];
				let mut t84 = t81;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t82[j]);
					let t86: u64 = t85 as usize as u64;
					t83[j] = t86 as u32;
					t83[8 + j] = (t86 >> 32) as u32;
				}
				t80 = core::mem::transmute::<[u32; 16], R<2>>(t83);
			} else {
				let t87 = splat64(a5 as usize as u64);
				t80 = id0e6af1afcc94e57(l, lid0, t79, t87, x0.wrapping_add(40usize), x6);
			}
			let t88 = splat(4u32);
			let t89: R<1> = R([vaddq_u32(t88[0], x2[0])]);
			let t90: R<1>;
			let t91 = bits(&t79);
			if t91.count_ones() <= 2 {
				let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t92[j]);
					t93[j] = t95;
				}
				t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
			} else {
				let t96 = splat64(a1 as usize as u64);
				let t97 = splat(a2);
				t90 = i5eb6b67aede8ef98(l, lid0, t79, t96, t97, t89);
			}
			let t98 = ix_on(t79, t90);
			let t99 = ld_u32(a1 as *const u8, t98, 1);
			let t100: R<2>;
			let t101 = bits(&t79);
			if t101.count_ones() <= 2 {
				let t102 = core::mem::transmute::<R<2>, [u32; 16]>(t80);
				let t103 = core::mem::transmute::<R<1>, [u32; 8]>(t99);
				let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t105 = [0u32; 16];
				let mut t106 = t101;
				while t106 != 0 {
					let j = t106.trailing_zeros() as usize;
					t106 &= t106 - 1;
					let t107 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t102[8 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t103[j], t104[j]);
					let t108: u64 = t107 as u64;
					t105[j] = t108 as u32;
					t105[8 + j] = (t108 >> 32) as u32;
				}
				t100 = core::mem::transmute::<[u32; 16], R<2>>(t105);
			} else {
				t100 = ida10d64194e4ab8c(l, lid0, t79, t80, t99, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t79[0], t100[r], res[r])));
			live = R([vbicq_u32(live[0], t79[0])]);
		}
		if any(&live) {
			let t109: R<1>;
			let t110 = bits(&live);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 8];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, 2u32);
					t111[j] = t113;
				}
				t109 = core::mem::transmute::<[u32; 8], R<1>>(t111);
			} else {
				let t114 = ida1ddee9d697f8f3(l, lid0, live, a1, a2, 2u32);
				t109 = splat(t114);
			}
			let t115 = ix_on(live, t109);
			x7 = ld_u32(a1 as *const u8, t115, 1);
			let t116: R<1>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t119 = [0u32; 8];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t118[j]);
					t119[j] = t121;
				}
				t116 = core::mem::transmute::<[u32; 8], R<1>>(t119);
			} else {
				let t122 = splat64(a3 as usize as u64);
				t116 = i4e7f85ed6c92bde8(l, lid0, live, t122, x4);
			}
			let t123: R<1> = R([vceqq_u32(t116[0], t64[0])]);
			let t124: R<1> = R([vandq_u32(live[0], t123[0])]);
			let mut t125: R<1> = t123;
			if any(&t124) {
				let t126: R<1>;
				let t127 = bits(&t124);
				if t127.count_ones() <= 2 {
					let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t129 = [0u32; 8];
					let mut t130 = t127;
					while t130 != 0 {
						let j = t130.trailing_zeros() as usize;
						t130 &= t130 - 1;
						let t131 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), a3, t128[j]);
						t129[j] = if t131 { u32::MAX } else { 0 };
					}
					t126 = core::mem::transmute::<[u32; 8], R<1>>(t129);
				} else {
					let t132 = splat64(a3 as usize as u64);
					t126 = i9b718872bf565273(l, lid0, t124, t132, x4);
				}
				t125 = R([vbslq_u32(t124[0], t126[0], t125[0])]);
			}
			let t133: R<1> = R([vandq_u32(live[0], t125[0])]);
			{
				let t134: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t133[0], t134[0], x7[0])]);
			}
			let t135 = splat(4u32);
			let t136: R<1> = R([vaddq_u32(t135[0], x2[0])]);
			let t137: R<1>;
			let t138 = bits(&live);
			if t138.count_ones() <= 2 {
				let t139 = core::mem::transmute::<R<1>, [u32; 8]>(t136);
				let mut t140 = [0u32; 8];
				let mut t141 = t138;
				while t141 != 0 {
					let j = t141.trailing_zeros() as usize;
					t141 &= t141 - 1;
					let t142 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t139[j]);
					t140[j] = t142;
				}
				t137 = core::mem::transmute::<[u32; 8], R<1>>(t140);
			} else {
				let t143 = splat64(a1 as usize as u64);
				let t144 = splat(a2);
				t137 = i5eb6b67aede8ef98(l, lid0, live, t143, t144, t136);
			}
			let t145 = ix_on(live, t137);
			x8 = ld_u32(a1 as *const u8, t145, 1);
			let t146: R<1>;
			let t147 = bits(&live);
			if t147.count_ones() <= 2 {
				let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t149 = [0u32; 8];
				let mut t150 = t147;
				while t150 != 0 {
					let j = t150.trailing_zeros() as usize;
					t150 &= t150 - 1;
					let t151 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t148[j]);
					t149[j] = t151;
				}
				t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
			} else {
				let t152 = splat64(a4 as usize as u64);
				t146 = i7e355091b6acf7f2(l, lid0, live, t152, x0.wrapping_add(40usize), x5);
			}
			x9 = t146;
			let t153 = splat(2147483648u32);
			let t154: R<1> = R([vandq_u32(x8[0], t153[0])]);
			let t155 = Z1;
			let t156: R<1> = R([vcneq_u32(t154[0], t155[0])]);
			let t157: R<1> = R([vcneq_u32(x9[0], t77[0])]);
			let t158: R<1> = R([vandq_u32(t156[0], t157[0])]);
			let t159: R<1> = R([vandq_u32(live[0], t158[0])]);
			if any(&t159) {
				let t160: R<2>;
				let t161 = bits(&t159);
				if t161.count_ones() <= 2 {
					let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let t163 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t165 = [0u32; 16];
					let mut t166 = t161;
					while t166 != 0 {
						let j = t166.trailing_zeros() as usize;
						t166 &= t166 - 1;
						let t167 = i303338d114a2f49b(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t162[j], t163[j], t164[j]);
						let t168: u64 = t167 as u64;
						t165[j] = t168 as u32;
						t165[8 + j] = (t168 >> 32) as u32;
					}
					t160 = core::mem::transmute::<[u32; 16], R<2>>(t165);
				} else {
					let t169 = splat64(a5 as usize as u64);
					t160 = icb7eddaec0f9dc7d(l, lid0, t159, t169, x0.wrapping_add(40usize), x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t159[0], t160[r], res[r])));
				live = R([vbicq_u32(live[0], t159[0])]);
			}
			if any(&live) {
				let t170: R<1>;
				let t171 = bits(&live);
				if t171.count_ones() <= 2 {
					let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t173 = [0u32; 8];
					let mut t174 = t171;
					while t174 != 0 {
						let j = t174.trailing_zeros() as usize;
						t174 &= t174 - 1;
						let t175 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t172[j]);
						t173[j] = t175;
					}
					t170 = core::mem::transmute::<[u32; 8], R<1>>(t173);
				} else {
					let t176 = splat64(a3 as usize as u64);
					t170 = i4e7f85ed6c92bde8(l, lid0, live, t176, x4);
				}
				let t177: R<1>;
				let t178 = bits(&live);
				if t178.count_ones() <= 2 {
					let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let t180 = core::mem::transmute::<R<1>, [u32; 8]>(t170);
					let t181 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t182 = [0u32; 8];
					let mut t183 = t178;
					while t183 != 0 {
						let j = t183.trailing_zeros() as usize;
						t183 &= t183 - 1;
						let t184 = i754bee682957cf06(l, lid0, splat(u32::MAX), x0, t179[j], t180[j], t181[j] as i32);
						t182[j] = t184;
					}
					t177 = core::mem::transmute::<[u32; 8], R<1>>(t182);
				} else {
					t177 = i4cc054573dd6d17e(l, lid0, live, x0, x5, t170, x7);
				}
				x10 = t177;
				let t185 = splat64(a5 as usize as u64);
				let t186 = splat64(a4 as usize as u64);
				let t187 = i02cc0e5fc6317d75(l, lid0, live, t185, t186, x5, x10, x8, x3);
				res = R(core::array::from_fn(|r| vbslq_u32(live[0], t187[r], res[r])));
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `room_of_room_of_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c291d689c0386b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

