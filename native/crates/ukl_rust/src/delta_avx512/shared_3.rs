//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f322b957e062f36(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(52usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i64eda2be7e4e2e2d(l, lid0, live, a0, 1u32);
	let t0: R<2>;
	if a1 {
		let t1 = splat(a3);
		let t2: R<1> = R([vsubq_u32(x1[0], t1[0])]);
		let t3 = splat64(a2 as usize as u64);
		t0 = ida10d64194e4ab8c(l, lid0, live, t3, t2, x2);
	} else {
		let t4 = splat64(a2 as usize as u64);
		t0 = ifcc406ae282bdf4e(l, lid0, live, t4, x1, x2);
	}
	res = t0;
	return res;
}

/// `live_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f55bf1fe15d2d60(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 != 4294967295u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = i3ce86c3b986e7f5e(l, lid0, t0, a0, x3);
		x5 = i50a0d71ed05c188c(l, lid0, t0, x0, t2.as_ptr(), x2);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		let mut t6: R<1> = t4;
		if any(&t5) {
			let t7 = i7b361b6d2e17a7db(l, lid0, t5, a0, x1, x5);
			t6 = R([vbslq_u32(t5[0], t7[0], t6[0])]);
		}
		let t8: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			res = R([vbslq_u32(t8[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t9) {
			x3 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_tg_agree`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f7bb67239c20698(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, arg8: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x0)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x3 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i20df2760bcb5ce2d(l, lid0, live);
	res = x3;
	return res;
}

/// `ukl_max`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ffe33dbef75b232(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x1[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x0[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i201cae49f3332ac6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8d374ed90ec60160(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_36;
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i202b0e13923014f7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if09170242fb9ebce(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[16 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t22 = splat(5u32);
			t15 = ifcc406ae282bdf4e(l, lid0, live, t14, x3, t22);
		}
		let t23: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t23[0])]);
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 64);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t30 = [0u32; 32];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[16 + j] = vgetq_lane_u32::<0>(t32[1]);
			}
			t26 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			let t33 = splat(3u32);
			t26 = ifcc406ae282bdf4e(l, lid0, live, t25, x3, t33);
		}
		x5 = R([t26[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t34 = live;
		loop {
			let t35: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let t36: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t36[0], vdupq_n_s32(-1))]);
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t37, 64);
			i08f10f040bc01b3c(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 64);
			let t41: R<2>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t45 = [0u32; 32];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[16 + j] = vgetq_lane_u32::<0>(t47[1]);
				}
				t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t48 = splat(1u32);
				t41 = ifcc406ae282bdf4e(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<1> = R([t41[0]]);
			let t50: R<1> = R([vcltq_u32(t49[0], x2[0])]);
			let t51: R<1> = R([vandq_u32(t34[0], t50[0])]);
			{
				let t52 = splat(1u32);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				x6 = R([vbslq_u32(t51[0], t53[0], x6[0])]);
			}
			let t54: R<1> = R([vbicq_u32(t34[0], t50[0])]);
			{
				x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
			}
		}
		let t55: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t56: R<1> = R([vcltq_u32(x6[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
		let mut t58: R<1> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 64);
			let t61: R<2>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t60);
				let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t65 = [0u32; 32];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[16 + j] = vgetq_lane_u32::<0>(t67[1]);
				}
				t61 = core::mem::transmute::<[u32; 32], R<2>>(t65);
			} else {
				let t68 = splat(1u32);
				t61 = ifcc406ae282bdf4e(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<1> = R([t61[0]]);
			let t70: R<1> = R([vceqq_u32(t69[0], x2[0])]);
			t58 = R([vbslq_u32(t57[0], t70[0], t58[0])]);
		}
		res = R([vbslq_u32(live[0], t58[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i207ce0ed1e60dd61(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: *const u8) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = i20fdf11b68c7cc01(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = R([vandq_u32(t0[0], t1[0])]);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x6[0])]);
		let t6 = splat(x5);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x7[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			let t12 = splat(4294967295u32);
			res = R([vbslq_u32(t11[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t13: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t13) {
			let t14: R<1>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t18 = [0u32; 16];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i811c2976aac694ba(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t18);
			} else {
				t14 = ia7bea45964fe7d08(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21: R<1> = R([vandq_u32(t13[0], t14[0])]);
			{
				res = R([vbslq_u32(t21[0], x7[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
		}
		let t22: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vaddq_u32(x6[0], t23[0])]);
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = R([vandq_u32(t24[0], t25[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `delta_batch_in_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2089fe7c28192dd6(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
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
			x4 = (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				(arg2.wrapping_add((8u32.wrapping_add((x0.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			} else {
				(arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
			}
			x5 = 0u32;
			loop {
				if !(x5 < (x0 as *const u32).read_unaligned()) { break; }
				x6 = arg1.wrapping_add((x5.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < (x0.wrapping_add(4usize) as *const u32).read_unaligned()) { break; }
					x8 = (arg2.wrapping_add(((x0.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(x5.wrapping_mul((x0.wrapping_add(4usize) as *const u32).read_unaligned())).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add((72u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t4 = x7;
					x7 = x7.wrapping_add(1u32);
				}
				let t5 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
	}
}

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20b283cddcbac401(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 4160];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z1; 5];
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
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i684977f1d7ea5054(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z1;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i76edd25a652fc16c(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i792f1155b995c57e(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = R([vaddq_u32(x21[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		t21 = R([vandq_u32(t21[0], t24[0])]);
		if !any(&t21) { break; }
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 32];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[16 + j] = (t30 >> 32) as u32;
			}
			t25 = core::mem::transmute::<[u32; 32], R<2>>(t27);
		} else {
			t25 = i76edd25a652fc16c(l, lid0, t21, x16, x22);
		}
		let t31 = i792f1155b995c57e(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32: R<1> = R([vaddq_u32(x21[0], t31[0])]);
		x21 = R([vbslq_u32(t21[0], t32[0], x21[0])]);
		let t33: R<1> = R([vandq_u32(t21[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		if any(&t43) {
			let t46: R<2>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 32];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[16 + j] = (t51 >> 32) as u32;
				}
				t46 = core::mem::transmute::<[u32; 32], R<2>>(t48);
			} else {
				t46 = i76edd25a652fc16c(l, lid0, t43, x16, x26);
			}
			let t52 = i792f1155b995c57e(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = R([vbslq_u32(t43[0], t52[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		x27 = t44;
		let t53 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		if any(&t55) {
			let t56: R<2>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 32];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[16 + j] = (t61 >> 32) as u32;
				}
				t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
			} else {
				t56 = i76edd25a652fc16c(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63: R<1> = R([vaddq_u32(t62[0], x24[0])]);
			let t64: R<1> = R([vaddq_u32(t63[0], x28_0[0])]);
			let t65 = i792f1155b995c57e(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20c3911fd564d54f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = R([vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))))]);
	return res;
}

/// `ukl_tg_barrier`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20df2760bcb5ce2d(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `text_it`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20edf5d9b3b76f07(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 16] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 16] = [[0u8; 40]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 16];
	let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1_0);
	let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1_4);
	let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x1_8);
	let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x1_12);
	let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1_16);
	let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x1_20);
	let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1_24);
	for j in 0..16 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..16 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20fdf11b68c7cc01(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: *const u8) -> R<1> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t1: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t2 = splat(t1 as u32);
	let t3 = splat((t1 >> 32) as u32);
	let t4: R<1> = R([veorq_u32(x0[0], t2[0])]);
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = R([t7[0]]);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i210131ddd6cbe814(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(x1);
	x3 = i31807b7792bd299a(l, lid0, live, x0, t0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = splat64(x0 as usize as u64);
		let t6 = i3d8be41e1c7a0368(l, lid0, t3, t5, x3);
		let t7 = splat64(x0 as usize as u64);
		let t8 = splat(x1);
		let t9 = ic51eb59b1e6cd091(l, lid0, t3, t7, t8, x3, t6.as_ptr() as *const u8, 0u32, x2);
		t4 = R([vbslq_u32(t3[0], t9[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `scan_gather`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21138aa36029a71b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: u32, x5: *const u8, x6: u32, x7: u32, arg8: *const u8) -> u64 {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14_0, mut x14_4] = [Z1; 3];
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x9 = 0u32;
	let t0 = splat(x4);
	x10 = i1f7bb67239c20698(l, lid0, live, t0, x6, arg8);
	x11 = i1f7bb67239c20698(l, lid0, live, x3, x6, arg8);
	loop {
		let mut t1: bool = x9 < x7;
		if t1 {
			t1 = x10 < x11;
		}
		if !t1 { break; }
		x12 = x6.wrapping_add(x10);
		let t2 = iota(x12);
		let t3: R<1> = R([vcltq_u32(t2[0], x3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		let mut t5: R<1> = t3;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t9 = [0u32; 16];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = ie95a475b318d255a(l, lid0, x0, x1, t8[j], x12.wrapping_add(j as u32));
					t9[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t9);
			} else {
				t6 = i154086c9c65c061e(l, lid0, t4, x0, x1, x2, t2);
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x13 = t5;
		let mut t12 = Z1;
		let t13: R<1> = R([vandq_u32(live[0], x13[0])]);
		let t14: R<1> = R([vbicq_u32(live[0], x13[0])]);
		{
			let t15 = splat(1u32);
			t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
		}
		{
			let t16 = Z1;
			t12 = R([vbslq_u32(t14[0], t16[0], t12[0])]);
		}
		let t17 = ic28e8299ae6df8b2(l, lid0, live, t12, x6, x7, arg8);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		x14_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t19, 8);
		let t20 = ix_on(live, t18);
		x14_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t20, 8);
		let t21 = splat(x9);
		let t22: R<1> = R([vaddq_u32(t21[0], x14_0[0])]);
		let t23 = splat(x7);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(x13[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		{
			let t27 = splat(x9);
			let t28: R<1> = R([vaddq_u32(t27[0], x14_0[0])]);
			let t29 = words1(t28);
			stj_u32(t26, t2, |j| (x5 as *mut u32).add(t29[j] as usize) as *mut u8);
		}
		let t30 = splat(x9);
		let t31: R<1> = R([vaddq_u32(t30[0], x14_0[0])]);
		let t32 = splat(x7);
		let t33: R<1> = R([vcgeq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(x13[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			t35 = R([vbslq_u32(t36[0], t2[0], t35[0])]);
		}
		{
			let t38 = splat(4294967295u32);
			t35 = R([vbslq_u32(t37[0], t38[0], t35[0])]);
		}
		x15 = i84c8f47fe652d41b(l, lid0, live, t35, x6, x7, arg8);
		let t39: u32;
		if ((x15) != (4294967295u32)) {
			t39 = x15;
		} else {
			let t40: u32;
			if (((x10).wrapping_add(x7)) < (x11)) {
				t40 = x10.wrapping_add(x7);
			} else {
				t40 = x11;
			}
			t39 = t40;
		}
		let t41 = splat(t39);
		x10 = i1f7bb67239c20698(l, lid0, live, t41, x6, arg8);
		let t42 = splat(x9);
		let t43: R<1> = R([vaddq_u32(t42[0], x14_4[0])]);
		let t44 = splat(x7);
		let t45: R<1> = R([vcltq_u32(t43[0], t44[0])]);
		let mut t46 = Z1;
		let t47: R<1> = R([vandq_u32(live[0], t45[0])]);
		let t48: R<1> = R([vbicq_u32(live[0], t45[0])]);
		{
			let t49 = splat(x9);
			let t50: R<1> = R([vaddq_u32(t49[0], x14_4[0])]);
			t46 = R([vbslq_u32(t47[0], t50[0], t46[0])]);
		}
		{
			let t51 = splat(x7);
			t46 = R([vbslq_u32(t48[0], t51[0], t46[0])]);
		}
		x9 = i1f7bb67239c20698(l, lid0, live, t46, x6, arg8);
	}
	i20df2760bcb5ce2d(l, lid0, live);
	res = (x10 as u64).wrapping_shl(32u64 as u32) | (x9 as u64);
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i211a70d81bde2a6a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i89862a7674892ff4(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `runs_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21437ad219764e5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(608usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `row_blob`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i220b3a823a2e37f9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<1>, x4: u32, x5: &mut [R<1>; 3]) -> R<1> {
	let mut x6: [R<2>; 4] = [Z2; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = ida10d64194e4ab8c(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t2[r], x6[t3][r])));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = i98ee0de08519cdda(l, lid0, live, arg0, x1, &mut x6, &mut (*x5));
	return res;
}

/// `semi_change_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22311f94ea767e32(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i9d4a668c287dcb93(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(344usize) as *mut u32).write_unaligned(1u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(392usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t44.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t48 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i9d4a668c287dcb93(l, lid0, live, t47, (t48.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232915115eac4db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 40u32);
	let t1 = icf82ceb38bc2948b(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 4u32);
	x5 = i5a8e63d4f8652547(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = icf82ceb38bc2948b(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `merge_xpasses_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23487983e9966fb1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if60ef38da36b419a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if60ef38da36b419a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2359ab7ea0ed9f54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `consolidate_xpasses_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i237c4c7a5632d374(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let mut t9 = [0u32; 16];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							i64171258a33c2bed(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ida03a254b9efc8ce(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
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
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t24)[j]);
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
							let mut t35 = [0u32; 16];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i549883539ed5c1f2(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i549883539ed5c1f2(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i64171258a33c2bed(l, lid0, x8, x3, t48[j]);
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

/// `clif_t_mask`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d466352d98c3fc(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23fa898e87babca6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i063dfadfd87d1465(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `probe_key_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2464b620d911ddd2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		x5 = if6d60129a3d0fc7a(l, lid0, t0, x1b, x1i, x2, t3);
		let t4 = iota(x0i);
		let t5 = ix_on(t0, t4);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 136);
		let t7 = ix_on(t0, t4);
		let t8 = ld_u32(x0b.wrapping_add(120u64 as usize) as *const u8, t7, 136);
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(t8);
			let mut t13 = [0u32; 32];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			let t17 = splat(x4);
			t9 = ida10d64194e4ab8c(l, lid0, t0, t6, t8, t17);
		}
		x6 = t9;
		let t18 = ne64(x5, x6);
		let t19: R<1> = R([vandq_u32(t0[0], t18[0])]);
		{
			let t20 = lt64s(x5, x6);
			let mut t21 = Z1;
			let t22: R<1> = R([vandq_u32(t19[0], t20[0])]);
			let t23: R<1> = R([vbicq_u32(t19[0], t20[0])]);
			{
				let t24 = splat((-1i32) as u32);
				t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
			}
			{
				let t25 = splat(1i32 as u32);
				t21 = R([vbslq_u32(t23[0], t25[0], t21[0])]);
			}
			res = R([vbslq_u32(t19[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t27 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t28 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e21c856eda1733(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i4980fabf12b12467(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2505a5f0729a1294(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6fc9e7a31181365f(l, lid0, live, x0, x1, x2);
	let t1 = i64c15a4f7fd4d551(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `phase_ixmarks`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25432885782b10cc(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0).unwrap_or(0);
	x6 = x4.checked_rem(a0).unwrap_or(0);
	x7 = ib3d2cb72f158fd81(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = icee69bb5ece9cecd(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	x9 = (a1.wrapping_add((a2.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u64).read_unaligned();
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	x10 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul((x9 as u32) & a3.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	x11 = (x9.wrapping_shr(32u64 as u32) as u32) & (!1u32);
	x12 = x6;
	't2: loop {
		let mut t3: bool = x12 > x10;
		if t3 {
			t3 = x12.wrapping_add(8u32) > x6;
		}
		if !t3 { break; }
		't4: {
			x13 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a0).wrapping_add(x12).wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
			if ((((((((a1.wrapping_add((((a2).wrapping_add((8u32).wrapping_mul(x13))) as u64) as usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32)) & (!(1u32)))) != (x11)) {
				break 't4;
			}
			let t5: u32 = (x2.wrapping_add(4usize).wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t6 = i7e4b655707ba4814(l, lid0, splat(u32::MAX), x0, a4, x13.checked_rem(a0).unwrap_or(0), x8.checked_rem(a0).unwrap_or(0), x2.wrapping_add(24usize).wrapping_add((x5 as u64).wrapping_mul(32u64) as usize), t5);
			if any(&t6) {
				let t7: R<1>;
				let t8 = bits(&t6);
				if t8.count_ones() <= 2 {
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(48u32), 4u32);
						t9[j] = t11;
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
				} else {
					let t12 = idbd574e8f70b9cd0(l, lid0, t6, x0, x7.wrapping_add(48u32), 4u32);
					t7 = splat(t12);
				}
				let t13 = splat(4u32.wrapping_mul(x6));
				let t14: R<1> = R([vaddq_u32(t7[0], t13[0])]);
				let t15 = ix_on(t6, t14);
				let t16 = ld_u32(x0 as *const u8, t15, 1);
				let t17 = splat(1u32);
				let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
				let t19 = words1(t14);
				stj_u32(t6, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
			}
			break 't2;
		}
		let t20 = x12;
		x12 = x12.wrapping_sub(1u32);
	}
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i262ff3503ab42418(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ibb63414ee8087003(l, lid0, live, x0, x1, x2);
	let t0 = i2505a5f0729a1294(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `semi_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i265727199114f430(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 1i32 != 0;
	let t1 = ie3393d6c508ab635(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1i32 as u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = ie3393d6c508ab635(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			let t9 = splat((-1i32) as u32);
			t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a8d1968575724a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i271da68351cb5484(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i061bd83fd2f3be87(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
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

/// `consolidate_ranges_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i277a86830aaf46af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iaafdf051271947be(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iaafdf051271947be(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i282b4c52560f9df9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_0: *const u8 = core::ptr::null();
	let mut x12_16: u32 = 0;
	let mut x12_20: u32 = 0;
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
		let t11 = i8d374ed90ec60160(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12_0 = (t13.as_ptr() as *const *const u8).read_unaligned();
		x12_16 = (t13.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x12_20 = (t13.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i9ee1cb3f6df44af3(l, lid0, live, t11.as_ptr(), x12_0, 12u32, x12_0, x12_16, x12_20, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), x10);
	}
}

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i283942dd52ea3fda(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i33913ec16f0e851f(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t4[0], vdupq_n_s32(-1))]);
		let t5: R<2>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t8 = [0u32; 32];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[16 + j] = vgetq_lane_u32::<0>(t10[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z1;
			t5 = ifcc406ae282bdf4e(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14: R<1> = R([vandq_u32(t2[0], t13[0])]);
		{
			let t15 = splat(1u32);
			let t16: R<1> = R([vaddq_u32(x5[0], t15[0])]);
			x2 = R([vbslq_u32(t14[0], t16[0], x2[0])]);
		}
		let t17: R<1> = R([vbicq_u32(t2[0], t13[0])]);
		{
			x3 = R([vbslq_u32(t17[0], x5[0], x3[0])]);
		}
	}
	let t18: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	let mut t20: R<1> = t18;
	if any(&t19) {
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t24 = [0u32; 32];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[16 + j] = vgetq_lane_u32::<0>(t26[1]);
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z1;
			t21 = ifcc406ae282bdf4e(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = R([vbslq_u32(t19[0], t29[0], t20[0])]);
	}
	let mut t30 = Z1;
	let t31: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		t30 = R([vbslq_u32(t31[0], x2[0], t30[0])]);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
	}
	res = t30;
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28ef393274f5b594(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 24];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	let t4 = splat(120u32);
	x16 = R([vmulq_u32(x15[0], t4[0])]);
	x7 = R([vaddq_u32(x14[0], x16[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `ord_a0`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i297b8b8b38ec277c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(104usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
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

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a12c2a15bb67c8c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i31f86a95bfca2afe(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `merge_segments_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ab8823d7e2ca13a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i201cae49f3332ac6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i201cae49f3332ac6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2af5ae17bf97d19d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t1 = i115fef5e94801565(l, lid0, live, x0, x1);
	let t2: R<1> = R([vshlq_n_u32::<2>(t1[0])]);
	let t3: R<1> = R([vshrq_n_u32::<30>(t1[0])]);
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = i37864869d0862691(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
	res = R([vceqq_u32(t6[0], t8[0])]);
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b4047ba06eb7a6b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	ife3eae1a980f51a3(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `order_passes_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b480cf8b2d43539(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if8df7593f9c97367(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if8df7593f9c97367(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2baf40ccbf07e081(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t2, 136);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i746378a5b2cf5ee2(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t12 = [0u32; 32];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[16 + j] as u64) << 32 | t10[j] as u64, (t11[16 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 64);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 64);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t48, 136);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 64);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
					let mut t61 = [0u32; 32];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[16 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i746378a5b2cf5ee2(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 64);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bf7193f3235a428(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x3 = i6a7d8e9b03ba0194(l, lid0, live, x0, x1, x2);
	let mut t0 = splat(if x3 != 4294967295u32 { u32::MAX } else { 0 });
	if (((x3) != (4294967295u32))) {
		let t1 = i3ce86c3b986e7f5e(l, lid0, live, x0, x3);
		t0 = ic05cddd9393461aa(l, lid0, live, x0, x1, x3, t1.as_ptr(), x2);
	}
	res = t0;
	return res;
}

/// `phase_ixplace`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c0476de7f451f96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let t3 = iota(x4);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x7 = icef0c0fa5b07427b(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = i8a6d629d79eb7252(l, lid0, live, x0, x2b, x2i, x5);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = iota(x1i);
		let t11 = ix_on(live, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 40);
		let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t14: R<1> = R([vaddq_u32(x3[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t12 + cat_w(t15, Z1);
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x2b.wrapping_add(192u64 as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 16];
		let mut t21y = [0u32; 16];
		for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
		for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
		let t23: R<1> = R([vaddq_u32(t18[0], t22[0])]);
		let t24 = splat(40u32);
		let t25: R<1> = R([vaddq_u32(x7[0], t24[0])]);
		let t26 = ife8caae31023a113(l, lid0, live, x0, t25, 4u32);
		let t27 = splat(4u32);
		let t28: R<1> = R([vmulq_u32(t27[0], x6[0])]);
		let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
		let t30 = words1(t29);
		stj_u32(live, t23, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
		let t31 = ix_on(live, t10);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t10);
		let t34 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36: R<1> = R([vmulq_u32(t35[0], x8[0])]);
		let t37: R<1> = R([vaddq_u32(t34[0], t36[0])]);
		let t38: R<1> = R([t37[0]]);
		let t39 = t32 + cat_w(t38, Z1);
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, 32u64 as u32);
		let t42: R<1> = R([t41[0]]);
		let t43 = splat(!1u32);
		let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
		let t45 = splat(48u32);
		let t46: R<1> = R([vaddq_u32(x7[0], t45[0])]);
		let t47 = ife8caae31023a113(l, lid0, live, x0, t46, 4u32);
		let t48: R<1> = R([vmulq_u32(t27[0], x6[0])]);
		let t49: R<1> = R([vaddq_u32(t47[0], t48[0])]);
		let t50 = words1(t49);
		stj_u32(live, t44, |j| (x0 as *mut u8).add(t50[j] as usize * 1));
	}
}

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c684bf9af4c3c61(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i8d374ed90ec60160(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i675fd771e3c8012d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21: R<1> = R([vmulq_u32(t18[0], t20[0])]);
		let t22 = id1fd849bef5655f9(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i31094903b6b44f74(l, lid0, live, t13.as_ptr());
		let t24 = splat(t23);
		let t25: R<1> = R([vcltq_u32(t0[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			ic0a69084e541d360(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
			i65d9f531bb055546(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
		}
		let t27 = i675fd771e3c8012d(l, lid0, live, t11.as_ptr());
		let t28 = ix_on(live, t16);
		let t29 = ld_u32((t27.as_ptr() as *const u8) as *const u8, t28, 184);
		let t30 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t31 = splat(t30);
		let t32: R<1> = R([vmulq_u32(t29[0], t31[0])]);
		let t33: R<1> = R([vcltq_u32(t0[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = if60a7a001d938891(l, lid0, t34, t11.as_ptr(), x13);
			let t36 = bits(&t34);
			if t36.count_ones() <= 2 {
				let mut t37 = t36;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t39: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					ib18f7c95aa2e02fa(l, lid0, x13, t38, t39, x10.wrapping_add(j as u32));
				}
			} else {
				ic36f6d1055380278(l, lid0, t34, x13, t22.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `kill_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c6b2c14cad040fb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(a1);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	x3 = ld_u32(a0 as *const u8, t4, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(t2[0], t5[0])]);
	let t7 = ix_on(live, t6);
	x4 = ld_u32(a0 as *const u8, t7, 1);
	let t8: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t12 = splat(a2);
		let t13: R<1> = R([vaddq_u32(t12[0], t11[0])]);
		let t14 = ix_on(live, t13);
		x5 = ld_u32(a0 as *const u8, t14, 1);
		let t15: R<1> = R([vmulq_u32(t0[0], x2[0])]);
		let t16: R<1> = R([vaddq_u32(t12[0], t15[0])]);
		let t17 = ix_on(live, t16);
		x6 = ld_u32(a0 as *const u8, t17, 1);
		let t18: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			let t20: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `item_digest`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cb3eda16b6a33d0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = icc6aaa53443cdadb(l, lid0, live, x0);
	loop {
		if !(x3 < x4) { break; }
		let t0 = splat(x3);
		let t1 = iec34385104902c5f(l, lid0, live, x0, x1, t0);
		let t2 = splat64(0u64);
		x2 = i9746db4fcee249a6(l, lid0, live, t2, 0u32, x2, t1);
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	res = i9746db4fcee249a6(l, lid0, live, t4, 0u32, x2, t5);
	return res;
}

/// `intern_hash_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d3308d045efd880(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5e0ae8cd6d6e8ce2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e0ae8cd6d6e8ce2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

