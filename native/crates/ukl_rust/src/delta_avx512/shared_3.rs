//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_gone`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fb898d5d4a4ba6b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = i869658fcd4733343(l, lid0, live, t4, 24u32, t6, t8);
	let t10: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t11: R<1> = R([vaddq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([t11[0]]);
	let t13 = t2 + cat_w(t12, Z1);
	x4 = lda_u32(t13, live);
	let t14 = ix_on(live, t0);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19: R<1> = R([vmulq_u32(t18[0], x4[0])]);
	let t20: R<1> = R([vaddq_u32(t17[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = t15 + cat_w(t21, Z1);
	let t23 = lda_u32(t22, live);
	let t24 = i6c86c6ff5c793c7f(l, lid0, live, x1b, x1i, t23);
	let t25 = iota(0u32);
	let t26 = ix_on(live, t25);
	x5_0 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t26, 24);
	let t27 = ix_on(live, t25);
	x5_16 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(16) as *const u8, t27, 24);
	let t28 = ix_on(live, t25);
	x5_20 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(20) as *const u8, t28, 24);
	let t29 = iota(x3);
	x6 = R([vsubq_u32(t29[0], x5_0[0])]);
	let t30: R<1> = R([vcgeq_u32(x6[0], x5_16[0])]);
	let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
	{
		live = R([vbicq_u32(live[0], t31[0])]);
	}
	if any(&live) {
		let t32 = i5f24ed675e925d7d(l, lid0, live, x2);
		let t33: R<1> = R([vaddq_u32(x5_20[0], x6[0])]);
		let t34 = if7dfbb22580d7b7b(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		let t35 = splat(t32);
		i86775277cdb3258d(l, lid0, live, x2, t35, t33, 0u32, t34);
		let t36 = i5f24ed675e925d7d(l, lid0, live, x2);
		let t37: R<1> = R([vaddq_u32(x5_20[0], x6[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x1b as *const u8, t38, 64);
		let t40 = ix_on(live, t0);
		let t41 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t40, 64);
		let t42: R<1> = R([vmulq_u32(t18[0], x4[0])]);
		let t43: R<1> = R([vaddq_u32(t41[0], t42[0])]);
		let t44: R<1> = R([t43[0]]);
		let t45 = t39 + cat_w(t44, Z1);
		let t46 = lda_u32(t45, live);
		let t47 = splat(t36);
		let t48 = cat_w(lo(t46), Z1);
		i86775277cdb3258d(l, lid0, live, x2, t47, t37, 1u32, t48);
	}
}

/// `merge_count_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ff4c9ed0d2697c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_204);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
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

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20c3911fd564d54f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = R([vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))))]);
	return res;
}

/// `consolidate_sort_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20dad1901fe3657e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x34_16 = Z1;
	let mut x34_0 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i68b1b0592c76ad56(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i10ec81a4ee76e698(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t14);
		let t22 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t21, 208);
		let t23 = if3305cea775a2232(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t22, x32);
		let t24 = splat(4u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(x34_16[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = x34_0 + cat_w(t27, Z1);
		sta_u32(t28, live, t1);
	}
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

/// `src_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i219b64a821183566(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 208] {
	let mut x4 = [0u8; 208];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x4.as_mut_ptr() as *const u8) as *mut u8, 176); }
	if x3 {
		let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(t0);
		((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const *const u8).read_unaligned().wrapping_add(344usize));
		((x4.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned((x2 as *const u32).read_unaligned());
		let t1: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const *const u8).read_unaligned();
		let t2 = idb16c44b2d552bb4(l, lid0, live, t1);
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(t2);
		((x4.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned(4294967295u32);
		((x4.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(0u32);
		res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x4.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned(x5_0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(x5_4);
	((x4.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned(x5_8);
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, x5_0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(t3.wrapping_add(424usize));
	((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(0u32);
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t4 = i923e9125912f276d(l, lid0, live, x0, x6);
		let t5 = ia55efe13f274c1d4(l, lid0, live, t4.as_ptr());
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *const u32).read_unaligned().wrapping_add((t4.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub((t4.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_add(t5)));
		x6 = (t4.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		let t6 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22446ccf5269848f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z1; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24] = [Z2; 5];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	x2 = ida4573057e0cc25a(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = i802454d4e888592b(l, lid0, live, x3_0);
	x3_36 = i4ea0ba58beddf592(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 16] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
	let t18 = Z1;
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 16] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = R([vbslq_u32(t21[0], t25[0], t20[0])]);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = R([vbslq_u32(t22[0], t26[0], t20[0])]);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 16] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let mut t36 = [[0u8; 64]; 16];
	let t37 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
	let t38 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
	let t39 = core::mem::transmute::<R<2>, [u32; 32]>(x3_16);
	let t40 = core::mem::transmute::<R<2>, [u32; 32]>(x3_24);
	let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x3_32);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x3_36);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x3_40);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x3_44);
	let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x3_48);
	for j in 0..16 { (t36[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t40[16 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t41[j]); (t36[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t42[j]); (t36[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t43[j]); (t36[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t44[j]); (t36[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t45[j]); (t36[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t36[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56); }
	for j in 0..16 { { res[j] = (((t36.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `row_blob`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i230a06edb757f11c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8, x3: R<1>, x4: u32, x5: &mut [R<1>; 3]) -> R<1> {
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
	res = i9ffb20a2b9225dc3(l, lid0, live, x0, x1, &mut x6, &mut (*x5));
	return res;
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

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2571a5c6cd69b7f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// `doc_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25c40bb3719e985a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg1: *const u8, arg2: *const u8) -> [u8; 168] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i3ccf0fb077a7a3b2(l, lid0, live, t0, x3_0, t1, x3_16, t2, t3);
	res = (t4.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `semi_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25e74d3ac8ef8288(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 1i32 != 0;
	let t1 = i94004a3f1b4e8adc(l, lid0, live, x0, x1, x2, t0, x3, &mut (*x4));
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1i32 as u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i94004a3f1b4e8adc(l, lid0, live, x0, x1, x2, t4, x3, &mut (*x4));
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

/// `phase_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2641063996dd759a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = i5d1e6755a9f85b05(l, lid0, live, x2);
		x5 = iae1f517d99912b43(l, lid0, live, x2, t0);
		let t1 = i5f24ed675e925d7d(l, lid0, live, x2);
		x6 = iae1f517d99912b43(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x2);
		let t3 = iae1f517d99912b43(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(48u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t4 = i31094903b6b44f74(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t4 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t5: u32;
	if ((x4) == (0u32)) {
		t5 = i9b4b1c265615a1f1(l, lid0, live, x0, a1, x5.wrapping_add(x6));
	} else {
		t5 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t5 as u64);
}

/// `phase_ixhash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2641eee152d7e1de(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = x3.checked_div(a0).unwrap_or(0);
	let t0 = icee69bb5ece9cecd(l, lid0, splat(u32::MAX), x0, x2, x4);
	let t1: R<2>;
	if t0 {
		t1 = splat64(0u64);
	} else {
		let t2: u32 = (x2.wrapping_add(4usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		t1 = ic02e6e4fcae53ef7(l, lid0, x0, a1, x3.checked_rem(a0).unwrap_or(0), x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(32u64) as usize), t2);
	}
	let t3 = core::mem::transmute::<R<2>, [u32; 32]>(t1);
	{ let j = 15; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(20usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t3[16 + j] as u64) << 32 | t3[j] as u64); }
}

/// `phase_dscan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26607bdcf6c34f40(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg29_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let t0 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x0);
	x5 = t0.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4: R<1> = R([vcltq_u32(t2[0], t3[0])]);
		let mut t5 = Z2;
		let t6: R<1> = R([vmvnq_u32(t4[0])]);
		if any(&t4) {
			let t7: R<2>;
			if (8u32) == 8u32 && ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
				let t8 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
				let t9 = vld2q_u32((t8 as *const u32).add(0));
				t7 = R([t9.0, t9.1]);
			} else {
				let mut t10 = Z2;
				if ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
					let t11 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
					let t12 = (8u32 as usize) * 1;
					t10 = ldj_u64(|j| t11.add(j * t12) as *const u8);
				} else {
					let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
					let t14 = ix_on(t4, t13);
					t10 = ld_u64((x1 as *const *const u8).read_unaligned() as *const u8, t14, 1);
				}
				t7 = t10;
			}
			t5 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t5[r])));
		}
		{
			t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t1[r], t5[r])));
		}
		x9 = t5;
		let t15 = i87f43df5c334a3fc(l, lid0, x9, x2, x3, arg29_x4);
		let t16 = iota(0u32);
		x10_0 = ld_u64((t15.as_ptr() as *const u8) as *const u8, t16, 16);
		x10_8 = ld_u64((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 16);
		if (((x8) as u64 + 15) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 15) < ((x5) as u64) {
			let t17 = x6 + x10_0;
			let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t19 = words1(t18);
			stjf_u64(t17, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t19[j] as usize * 1));
		} else {
			let t20 = splat(x5);
			let t21: R<1> = R([vcltq_u32(t2[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				let t23 = x6 + x10_0;
				let t24: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
				let t25 = words1(t24);
				stj_u64(t22, t23, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t25[j] as usize * 1));
			}
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 15))) {
		return;
	} else {
		let t26 = iota(x2);
		let t27 = Z1;
		let t28: R<1> = R([vcneq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		if any(&live) {
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
			let t31 = bits(&live);
			if t31 != 0 { let j = 31 - t31.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned((t30[16 + j] as u64) << 32 | t30[j] as u64); }
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
			let t33 = bits(&live);
			if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40usize) as *mut u64).write_unaligned((t32[16 + j] as u64) << 32 | t32[j] as u64); }
		}
	}
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2768344955b9b038(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x3) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27b63692c10de0a1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i79d3d6d50ca35e43(l, lid0, live, x0, x1, x2, x3);
	res = i1b13eaf0f2dbf263(l, lid0, live, x0, x1, x2, x3, t0);
	return res;
}

/// `rr_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27c335de563882e2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>) -> R<1> {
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
	let t6 = i0a62159c6f08adac(l, lid0, live, t5, x1);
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
		let t16 = ie8f861bf58e498b2(l, lid0, live, t15, x1);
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
				let (mut t61xl, mut t61xh, mut t61yl, mut t61yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t61xl.as_mut_ptr().add(0), t59[0]); vst1q_u32(t61xh.as_mut_ptr().add(0), t59[1]); vst1q_u32(t61yl.as_mut_ptr().add(0), t60[0]); vst1q_u32(t61yh.as_mut_ptr().add(0), Z);
				for j in 0..16 { let q = (((t61xh[j] as u64) << 32 | t61xl[j] as u64) as u64).checked_div(((t61yh[j] as u64) << 32 | t61yl[j] as u64) as u64).unwrap_or(0) as u64; t61xl[j] = q as u32; t61xh[j] = (q >> 32) as u32; }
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

/// `merge_ranges_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2810e96b2cde956e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i219b64a821183566(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i0aa8d24318f1973d(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = idf15d465efeb3803(l, lid0, live, t12.as_ptr());
		let t17 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t18 = if0f919d1e21f7900(l, lid0, live, t15, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t16.as_ptr() as *const u32).read_unaligned().wrapping_mul(t17));
		let t19 = if564251c6af5ebfb(l, lid0, live, t12.as_ptr());
		let t20 = splat(t19.wrapping_add(8u32));
		let t21: R<1> = R([vcltq_u32(t1[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23: R<1>;
			let t24 = bits(&t22);
			if t24.count_ones() <= 2 {
				let mut t25 = [0u32; 16];
				let mut t26 = t24;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = if564251c6af5ebfb(l, lid0, splat(u32::MAX), t12.as_ptr());
					t25[j] = t27;
				}
				t23 = core::mem::transmute::<[u32; 16], R<1>>(t25);
			} else {
				let t28 = if564251c6af5ebfb(l, lid0, t22, t12.as_ptr());
				t23 = splat(t28);
			}
			let t29 = i13e89c405610e99f(l, lid0, t22, x35, t23);
			let t30 = bits(&t22);
			if t30.count_ones() <= 2 {
				let mut t31 = t30;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if06b8ef10f4b7d90(l, lid0, x35, t18.as_ptr(), t29.as_ptr(), x32.wrapping_add(j as u32));
				}
			} else {
				i07a97c18b50f7376(l, lid0, t22, x35, t18.as_ptr(), t29.as_ptr(), x32);
			}
		}
		let t32 = idf15d465efeb3803(l, lid0, live, t12.as_ptr());
		let t33 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t34 = splat((t32.as_ptr() as *const u32).read_unaligned().wrapping_mul(t33));
		let t35: R<1> = R([vcltq_u32(t1[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			let t37 = id0bc0e032c7d5e0c(l, lid0, t36, t12.as_ptr(), x35);
			let t38: R<1>;
			let t39 = bits(&t36);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 16];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
					t40[j] = t42;
				}
				t38 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				let t43 = ied48224a11c59d7f(l, lid0, t36, (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
				t38 = splat(t43);
			}
			let t44 = bits(&t36);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t38);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					i25432885782b10cc(l, lid0, x35, t18.as_ptr(), t37.as_ptr(), t45[j], x32.wrapping_add(j as u32));
				}
			} else {
				i6ddf604d3a938435(l, lid0, t36, x35, t18.as_ptr(), t37.as_ptr(), t38, x32);
			}
		}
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

/// `square_map_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2865218c7be7eaee(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u64 = 0;
	let mut x36 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = (x33.wrapping_add(328usize) as *const u64).read_unaligned();
		(x34.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x35)));
		(x34.wrapping_add(328usize) as *mut u64).write_unaligned(x35);
		let t12 = (x33.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		let mut t13: R<2>;
		if all(&live) {
			let t14 = vld2q_u32((t12 as *const u32).add(0));
			t13 = R([t14.0, t14.1]);
		} else {
			let t15 = ix_on(live, t1);
			t13 = ld_u64(x33.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x36 = t13;
		let t16 = x36 * x36;
		let t17 = t16 * x36;
		let t18 = (x34.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		if all(&live) {
			vst2q_u32((t18 as *mut u32).add(0), Reg2(t17[0], t17[1]));
		} else {
			stj_u64(live, t17, |j| (t18 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `semi_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28d1322fd5b0c093(l: &Launch, lid0: u32, x0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, arg29: *const u8, arg29_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z1; 25];
	let [mut x26, mut x42] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = iba981afb3b278e7a(l, lid0, splat(u32::MAX), arg2);
	let t1 = i4ecaf2ebb6448d25(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = i92a4e35a54786d52(l, lid0, x0, t0.as_ptr());
	let t6 = i92a4e35a54786d52(l, lid0, x0, t1.as_ptr());
	let t7: u32;
	if x12 {
		t7 = (t5.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t8: bool = x2;
	if t8 {
		let mut t9: bool = x13;
		if !t9 {
			let mut t10: bool = x12;
			if t10 {
				t10 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
			}
			t9 = t10;
		}
		t8 = t9;
	}
	let t11: u32;
	if t8 {
		t11 = (t6.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t11 = 0u32;
	}
	x17 = t11;
	let mut t12: bool = x12;
	if t12 {
		t12 = x2;
	}
	let mut t13: bool = t12;
	if t13 {
		t13 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
	}
	x18 = t13;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t14 = Z1;
	x20 = t14;
	x21 = t14;
	x22 = x6;
	loop {
		let t15 = iota(x22);
		let t16 = splat(x16);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		if !all(&t17) { break; }
		x24 = i4d273b87b51e2499(l, lid0, splat(u32::MAX), x0, t5.as_ptr(), t15);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x24[0], t18[0])]);
		let mut t20: R<1> = t19;
		if any(&t19) {
			let t21 = i99ecbff00413e670(l, lid0, t19, x0, arg2, x2, x24, &mut x23);
			let t22 = splat(0i32 as u32);
			let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
			t20 = R([vbslq_u32(t19[0], t23[0], t20[0])]);
		}
		let mut t24 = Z1;
		let t25: R<1> = R([vmvnq_u32(t20[0])]);
		{
			let t26 = splat(1u32);
			t24 = R([vbslq_u32(t20[0], t26[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t14[0], t24[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t24[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let mut t27 = live;
	loop {
		let t28 = iota(x22);
		let t29 = splat(x16);
		let t30: R<1> = R([vcltq_u32(t28[0], t29[0])]);
		t27 = R([vandq_u32(t27[0], t30[0])]);
		if !any(&t27) { break; }
		let t31: R<1>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let mut t33 = [0u32; 16];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = if57732fdb5ab918f(l, lid0, x0, t5.as_ptr(), x22.wrapping_add(j as u32));
				t33[j] = vgetq_lane_u32::<0>(t35[0]);
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t33);
		} else {
			t31 = i4d273b87b51e2499(l, lid0, t27, x0, t5.as_ptr(), t28);
		}
		x24 = t31;
		let t36 = splat(4294967295u32);
		let t37: R<1> = R([vcneq_u32(x24[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t27[0], t37[0])]);
		let mut t39: R<1> = t37;
		if any(&t38) {
			let t40 = i99ecbff00413e670(l, lid0, t38, x0, arg2, x2, x24, &mut x23);
			let t41 = splat(0i32 as u32);
			let t42: R<1> = R([vcneq_u32(t40[0], t41[0])]);
			t39 = R([vbslq_u32(t38[0], t42[0], t39[0])]);
		}
		let mut t43 = Z1;
		let t44: R<1> = R([vandq_u32(t27[0], t39[0])]);
		let t45: R<1> = R([vbicq_u32(t27[0], t39[0])]);
		{
			let t46 = splat(1u32);
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		{
			t43 = R([vbslq_u32(t45[0], t14[0], t43[0])]);
		}
		let t47: R<1> = R([vaddq_u32(x20[0], t43[0])]);
		x20 = R([vbslq_u32(t27[0], t47[0], x20[0])]);
		let t48: R<1> = R([vandq_u32(t27[0], live[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let t49 = iota(x6);
	x25 = t49;
	let mut t50 = live;
	loop {
		let t51 = splat(x17);
		let t52: R<1> = R([vcltq_u32(x25[0], t51[0])]);
		t50 = R([vandq_u32(t50[0], t52[0])]);
		if !any(&t50) { break; }
		let mut t53 = Z1;
		let t54 = t6.as_ptr();
		let t55 = t1.as_ptr();
		let t56 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i52b1db581ccb0da3(l, lid0, t50, x0, t54, t55, t56, x25, &mut x26);
		let t57 = splat(0i32 as u32);
		let t58: R<1> = R([vceqq_u32(x27[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t50[0], t58[0])]);
		if any(&t59) {
			t53 = R([vorrq_u32(t53[0], t59[0])]);
		}
		let t60: R<1> = R([vbicq_u32(vandq_u32(t50[0], live[0]), t53[0])]);
		if any(&t60) {
			let t61: u32;
			if x13 {
				t61 = 1u32;
			} else {
				t61 = 0u32;
			}
			let t62 = splat(t61);
			let t63: R<1> = R([vaddq_u32(x21[0], t62[0])]);
			x21 = R([vbslq_u32(t60[0], t63[0], x21[0])]);
			if x18 {
				let t64 = i8aec173d045221e1(l, lid0, t60, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t57, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
				let t65: R<1> = R([vaddq_u32(x20[0], t64[0])]);
				x20 = R([vbslq_u32(t60[0], t65[0], x20[0])]);
			}
		}
		let t66: R<1> = R([vandq_u32(t50[0], live[0])]);
		let t67 = splat(x7);
		let t68: R<1> = R([vaddq_u32(x25[0], t67[0])]);
		x25 = R([vbslq_u32(t66[0], t68[0], x25[0])]);
	}
	let t69 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), x20, x6, x7, arg29);
	x20 = splat(t69);
	let t70 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), x21, x6, x7, arg29);
	x21 = splat(t70);
	if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
	} else {
		let t71: R<1> = R([vceqq_u32(t49[0], t14[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			let t73: R<1>;
			if x12 {
				let t74 = splat64(x3 as usize as u64);
				t73 = i579d367207b3efc8(l, lid0, t72, t74, x20);
			} else {
				t73 = splat(4294967295u32);
			}
			let t75 = bits(&t72);
			if t75 != 0 {
			    let j = 31 - t75.leading_zeros() as usize;
			    (arg29_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t73)[j]);
			}
			let t76: R<1>;
			if x13 {
				let t77 = splat64(x5 as usize as u64);
				t76 = i579d367207b3efc8(l, lid0, t72, t77, x21);
			} else {
				t76 = splat(4294967295u32);
			}
			let t78 = bits(&t72);
			if t78 != 0 {
			    let j = 31 - t78.leading_zeros() as usize;
			    (arg29_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t76)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x28 = (arg29_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg29_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t14;
	x31 = t14;
	x32 = t14;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t79 = splat(4294967295u32);
		x35 = t79;
		let t80 = iota(x34);
		let t81 = splat(x16);
		let t82: R<1> = R([vcltq_u32(t80[0], t81[0])]);
		let mut t83 = Z1;
		let t84: R<1> = R([vmvnq_u32(t82[0])]);
		if any(&t82) {
			let t85: R<1>;
			let t86 = bits(&t82);
			if t86.count_ones() <= 2 {
				let mut t87 = [0u32; 16];
				let mut t88 = t86;
				while t88 != 0 {
					let j = t88.trailing_zeros() as usize;
					t88 &= t88 - 1;
					let t89 = if57732fdb5ab918f(l, lid0, x0, t5.as_ptr(), x34.wrapping_add(j as u32));
					t87[j] = vgetq_lane_u32::<0>(t89[0]);
				}
				t85 = core::mem::transmute::<[u32; 16], R<1>>(t87);
			} else {
				t85 = i4d273b87b51e2499(l, lid0, t82, x0, t5.as_ptr(), t80);
			}
			t83 = R([vbslq_u32(t82[0], t85[0], t83[0])]);
		}
		{
			t83 = R([vbslq_u32(t84[0], t79[0], t83[0])]);
		}
		x36 = t83;
		let t90: R<1> = R([vcneq_u32(x36[0], t79[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vmvnq_u32(t90[0])]);
		if any(&t90) {
			let t93 = i99ecbff00413e670(l, lid0, t90, x0, arg2, x2, x36, &mut x35);
			t91 = R([vbslq_u32(t90[0], t93[0], t91[0])]);
		}
		{
			let t94 = splat(0i32 as u32);
			t91 = R([vbslq_u32(t92[0], t94[0], t91[0])]);
		}
		x37 = t91;
		let t95 = splat(0i32 as u32);
		let t96: R<1> = R([vcneq_u32(x37[0], t95[0])]);
		let mut t97 = Z1;
		let t98: R<1> = R([vmvnq_u32(t96[0])]);
		{
			let t99 = splat(1u32);
			t97 = R([vbslq_u32(t96[0], t99[0], t97[0])]);
		}
		{
			t97 = R([vbslq_u32(t98[0], t14[0], t97[0])]);
		}
		let t100 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), t97, x6, x7, arg29);
		let t101 = iota(0u32);
		x38_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t101, 8);
		x38_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
		let t102: R<1> = R([vcneq_u32(x37[0], t95[0])]);
		let t103 = splat(x19);
		let t104: R<1> = R([vceqq_u32(x37[0], t103[0])]);
		let t105: R<1> = R([vandq_u32(t102[0], t104[0])]);
		let mut t106 = Z1;
		let t107: R<1> = R([vmvnq_u32(t105[0])]);
		{
			let t108 = splat(1u32);
			t106 = R([vbslq_u32(t105[0], t108[0], t106[0])]);
		}
		{
			t106 = R([vbslq_u32(t107[0], t14[0], t106[0])]);
		}
		let t109 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), t106, x6, x7, arg29);
		x39_0 = ld_u32((t109.as_ptr() as *const u8) as *const u8, t101, 8);
		x39_4 = ld_u32((t109.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
		let t110: R<1> = R([vcneq_u32(x37[0], t95[0])]);
		let t111 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
		if any(&t112) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t113 = splat(x28);
				let t114: R<1> = R([vaddq_u32(t113[0], x30[0])]);
				let t115: R<1> = R([vaddq_u32(t114[0], x38_0[0])]);
				let t116 = splat(x40);
				let t117 = i30da25e2531f725f(l, lid0, t112, x0, x35, x36, t116);
				let t118 = bits(&t112);
				if t118.count_ones() <= 2 {
					let t119 = core::mem::transmute::<R<1>, [u32; 16]>(t115);
					let t120 = core::mem::transmute::<R<2>, [u32; 32]>(t117);
					let mut t121 = t118;
					while t121 != 0 {
						let j = t121.trailing_zeros() as usize;
						t121 &= t121 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t119[j], x40, ((t120[16 + j] as u64) << 32 | t120[j] as u64) as i64);
					}
				} else {
					let t122 = splat64(x3 as usize as u64);
					if2cccd7e64f25353(l, lid0, t112, t122, t115, x40, t117);
				}
				let t123 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t124 = splat(x28);
			let t125: R<1> = R([vaddq_u32(t124[0], x30[0])]);
			let t126: R<1> = R([vaddq_u32(t125[0], x38_0[0])]);
			let t127 = bits(&t112);
			if t127.count_ones() <= 2 {
				let t128 = core::mem::transmute::<R<1>, [u32; 16]>(t126);
				let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
				let mut t130 = t127;
				while t130 != 0 {
					let j = t130.trailing_zeros() as usize;
					t130 &= t130 - 1;
					ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x3, t128[j], t129[j] as i32);
				}
			} else {
				let t131 = splat64(x3 as usize as u64);
				i32ca016f1705c17e(l, lid0, t112, t131, t126, x37);
			}
		}
		let t132: R<1> = R([vcneq_u32(x37[0], t95[0])]);
		let t133 = splat(x19);
		let t134: R<1> = R([vceqq_u32(x37[0], t133[0])]);
		let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
		if any(&t135) {
			let t136: R<1> = R([vaddq_u32(x31[0], x39_0[0])]);
			let t137 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t138 = i30da25e2531f725f(l, lid0, t135, x0, x35, x36, t137);
			let t139 = bits(&t135);
			if t139.count_ones() <= 2 {
				let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
				let t141 = core::mem::transmute::<R<2>, [u32; 32]>(t138);
				let mut t142 = t139;
				while t142 != 0 {
					let j = t142.trailing_zeros() as usize;
					t142 &= t142 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x4, t140[j], ((t141[16 + j] as u64) << 32 | t141[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, t135, x4, t136, t138);
			}
		}
		x30 = R([vaddq_u32(x30[0], x38_4[0])]);
		x31 = R([vaddq_u32(x31[0], x39_4[0])]);
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		if !(x41 < x17) { break; }
		x42 = splat64(0i64 as u64);
		let t143 = iota(x6.wrapping_add(x41));
		let t144 = splat(u32::MAX);
		let t145 = t6.as_ptr();
		let t146 = t1.as_ptr();
		let t147 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i52b1db581ccb0da3(l, lid0, t144, x0, t145, t146, t147, t143, &mut x42);
		let t148 = splat(1i32 as u32);
		let t149: R<1> = R([vceqq_u32(x43[0], t148[0])]);
		let t150: R<1> = R([vshrq_n_u32::<31>(t149[0])]);
		let t151 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t152: R<1> = R([vcneq_u32(t150[0], t151[0])]);
		let mut t153 = Z1;
		let t154: R<1> = R([vmvnq_u32(t152[0])]);
		{
			t153 = R([vbslq_u32(t152[0], t148[0], t153[0])]);
		}
		{
			let t155 = splat((-1i32) as u32);
			t153 = R([vbslq_u32(t154[0], t155[0], t153[0])]);
		}
		x44 = t153;
		let t156 = splat(0i32 as u32);
		let t157: R<1> = R([vcneq_u32(x43[0], t156[0])]);
		let t158: R<1> = R([vandq_u32(vdupq_n_u32(if x18 { u32::MAX } else { 0 }), t157[0])]);
		let mut t159 = Z1;
		let t160: R<1> = R([vmvnq_u32(t158[0])]);
		if any(&t158) {
			let t161 = i76acb1ffd9f75e7b(l, lid0, t158, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
			t159 = R([vbslq_u32(t158[0], t161[0], t159[0])]);
		}
		{
			t159 = R([vbslq_u32(t160[0], t14[0], t159[0])]);
		}
		x45 = t159;
		let t162: R<1> = R([vcneq_u32(x43[0], t156[0])]);
		let t163: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t162[0])]);
		let mut t164 = Z1;
		let t165: R<1> = R([vmvnq_u32(t163[0])]);
		{
			let t166 = splat(1u32);
			t164 = R([vbslq_u32(t163[0], t166[0], t164[0])]);
		}
		{
			t164 = R([vbslq_u32(t165[0], t14[0], t164[0])]);
		}
		let t167 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), t164, x6, x7, arg29);
		let t168 = iota(0u32);
		x46_0 = ld_u32((t167.as_ptr() as *const u8) as *const u8, t168, 8);
		x46_4 = ld_u32((t167.as_ptr() as *const u8).wrapping_add(4) as *const u8, t168, 8);
		let t169 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), x45, x6, x7, arg29);
		x47_0 = ld_u32((t169.as_ptr() as *const u8) as *const u8, t168, 8);
		x47_4 = ld_u32((t169.as_ptr() as *const u8).wrapping_add(4) as *const u8, t168, 8);
		let t170 = splat(x19);
		let t171: R<1> = R([vceqq_u32(x44[0], t170[0])]);
		let mut t172 = Z1;
		let t173: R<1> = R([vmvnq_u32(t171[0])]);
		{
			t172 = R([vbslq_u32(t171[0], x45[0], t172[0])]);
		}
		{
			t172 = R([vbslq_u32(t173[0], t14[0], t172[0])]);
		}
		let t174 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), t172, x6, x7, arg29);
		x48_0 = ld_u32((t174.as_ptr() as *const u8) as *const u8, t168, 8);
		x48_4 = ld_u32((t174.as_ptr() as *const u8).wrapping_add(4) as *const u8, t168, 8);
		let t175: R<1> = R([vcneq_u32(x43[0], t156[0])]);
		let t176: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t175[0])]);
		let t177 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t178: R<1> = R([vandq_u32(t176[0], t177[0])]);
		{
			let t179 = splat(x29);
			let t180: R<1> = R([vaddq_u32(t179[0], x32[0])]);
			let t181: R<1> = R([vaddq_u32(t180[0], x46_0[0])]);
			let t182 = bits(&t178);
			if t182.count_ones() <= 2 {
				let t183 = core::mem::transmute::<R<1>, [u32; 16]>(t181);
				let t184 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
				let mut t185 = t182;
				while t185 != 0 {
					let j = t185.trailing_zeros() as usize;
					t185 &= t185 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t183[j], 0u32, ((t184[16 + j] as u64) << 32 | t184[j] as u64) as i64);
				}
			} else {
				let t186 = splat64(x5 as usize as u64);
				if2cccd7e64f25353(l, lid0, t178, t186, t181, 0u32, x42);
			}
			let t187 = splat(x29);
			let t188: R<1> = R([vaddq_u32(t187[0], x32[0])]);
			let t189: R<1> = R([vaddq_u32(t188[0], x46_0[0])]);
			let t190 = bits(&t178);
			if t190.count_ones() <= 2 {
				let t191 = core::mem::transmute::<R<1>, [u32; 16]>(t189);
				let t192 = core::mem::transmute::<R<1>, [u32; 16]>(x43);
				let mut t193 = t190;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x5, t191[j], t192[j] as i32);
				}
			} else {
				let t194 = splat64(x5 as usize as u64);
				i32ca016f1705c17e(l, lid0, t178, t194, t189, x43);
			}
		}
		let t195: R<1> = R([vcneq_u32(x45[0], t14[0])]);
		if any(&t195) {
			let t196: *const u8;
			if ((x28) != (4294967295u32)) {
				t196 = x3;
			} else {
				t196 = 0u64 as u64 as usize as *const u8;
			}
			let t197 = splat(x28);
			let t198: R<1> = R([vaddq_u32(t197[0], x30[0])]);
			let t199: R<1> = R([vaddq_u32(t198[0], x47_0[0])]);
			let t200: R<1> = R([vaddq_u32(x31[0], x48_0[0])]);
			let t201 = i76acb1ffd9f75e7b(l, lid0, t195, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t196, t199, x4, t200, x19);
		}
		x32 = R([vaddq_u32(x32[0], x46_4[0])]);
		x30 = R([vaddq_u32(x30[0], x47_4[0])]);
		x31 = R([vaddq_u32(x31[0], x48_4[0])]);
		x41 = x41.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t202 = i81ec4e14c373c70c(l, lid0, x4, x31, x6, x7, arg29);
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

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a3151572362b6e7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z1; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24] = [Z2; 5];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	x2 = ifefda53e15e689ec(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = i802454d4e888592b(l, lid0, live, x3_0);
	x3_36 = i4ea0ba58beddf592(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 16] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
	let t18 = Z1;
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 16] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = R([vbslq_u32(t21[0], t25[0], t20[0])]);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = R([vbslq_u32(t22[0], t26[0], t20[0])]);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 16] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let mut t36 = [[0u8; 64]; 16];
	let t37 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
	let t38 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
	let t39 = core::mem::transmute::<R<2>, [u32; 32]>(x3_16);
	let t40 = core::mem::transmute::<R<2>, [u32; 32]>(x3_24);
	let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x3_32);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x3_36);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x3_40);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x3_44);
	let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x3_48);
	for j in 0..16 { (t36[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t40[16 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t41[j]); (t36[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t42[j]); (t36[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t43[j]); (t36[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t44[j]); (t36[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t45[j]); (t36[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t36[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56); }
	for j in 0..16 { { res[j] = (((t36.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `consolidate_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aabc0e6ac2d9ff7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x38_0: *const u8 = core::ptr::null();
	let mut x38_24: u32 = 0;
	let mut x38_28: u32 = 0;
	let mut x38_32: u32 = 0;
	let mut x37_204: u32 = 0;
	let mut x44 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i219b64a821183566(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	x37_204 = (t16.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t17, x37_204);
	x38_0 = (t18.as_ptr() as *const *const u8).read_unaligned();
	x38_24 = (t18.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x38_28 = (t18.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x38_32 = (t18.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = 0u32;
	x41 = 0u32;
	x42 = 0u32;
	loop {
		if !(x42 < 64u32) { break; }
		x43 = x30.wrapping_add(x35.wrapping_mul(64u32).wrapping_add(x42));
		let t19 = iota(x30.wrapping_add(x42));
		let t20 = splat(64u32);
		let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
		let t22 = iota(x43);
		let t23 = splat(x37_204);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t21[0], t24[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vmvnq_u32(t25[0])]);
		if any(&t25) {
			let t28: R<1>;
			if (4u32) == 4u32 && ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
				let t29 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
				t28 = R(core::array::from_fn(|r| vld1q_u32((t29 as *const u32).add(16 * r))));
			} else {
				let mut t30 = Z1;
				if ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
					let t31 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
					let t32 = (4u32 as usize) * 1;
					t30 = ldj_u32(|j| t31.add(j * t32) as *const u8);
				} else {
					let t33: R<1> = R([vmlaq_u32(vdupq_n_u32(x43.wrapping_mul(4u32).wrapping_add(x38_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t34 = ix_on(t25, t33);
					t30 = ld_u32(x38_0 as *const u8, t34, 1);
				}
				t28 = t30;
			}
			t26 = R([vbslq_u32(t25[0], t28[0], t26[0])]);
		}
		{
			let t35 = splat(0i32 as u32);
			t26 = R([vbslq_u32(t27[0], t35[0], t26[0])]);
		}
		x44 = t26;
		let t36 = splat(0i32 as u32);
		let t37: R<1> = R([vcneq_u32(x44[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vmvnq_u32(t37[0])]);
		{
			let t40 = splat(1u32);
			t38 = R([vbslq_u32(t37[0], t40[0], t38[0])]);
		}
		{
			let t41 = Z1;
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		let t42 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), t38, x30, x31, arg29);
		x40 = x40.wrapping_add(t42);
		let t43: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x44[0]), vreinterpretq_s32_u32(t36[0]))]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		{
			let t46 = splat(1u32);
			t44 = R([vbslq_u32(t43[0], t46[0], t44[0])]);
		}
		{
			let t47 = Z1;
			t44 = R([vbslq_u32(t45[0], t47[0], t44[0])]);
		}
		let t48 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), t44, x30, x31, arg29);
		x41 = x41.wrapping_add(t48);
		x42 = x42.wrapping_add(x31);
	}
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t49 = iota(x30);
		let t50 = Z1;
		let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
		let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
		{
			if any(&t52) { (x38_0.wrapping_add((x38_28.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x40); }
			if any(&t52) { (x38_0.wrapping_add((x38_32.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x41); }
		}
	}
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b359deb38ec1c2d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i03573f85bd55b9c0(l, lid0, live, x0, x1, x2, 2u32, x3);
	res = R([t0[0]]);
	return res;
}

/// `merge_seal_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c431a2d8131bc73(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i219b64a821183566(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i0aa8d24318f1973d(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = if9cb0dc09e4ef856(l, lid0, live, t14.as_ptr());
		if !(t15) {
			ic851767aa300618c(l, lid0, live, t12.as_ptr(), x35);
		}
		i2641063996dd759a(l, lid0, live, t12.as_ptr(), t14.as_ptr(), x35, 0u64 as u64 as usize as *const u8);
		let t16 = if9cb0dc09e4ef856(l, lid0, live, t14.as_ptr());
		if t16 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t14.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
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

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2def1cbf4aebde38(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i03573f85bd55b9c0(l, lid0, live, x0, x1, x2, 0u32, x3);
	return res;
}

/// `consolidate_ranges_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e92cf3b3c823f20(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i556c76443a1a9121(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i556c76443a1a9121(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `sk_decode_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f27decf6a296e40(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = i8b094cc3a77ea835(l, lid0, t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = i8b094cc3a77ea835(l, lid0, t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = i8b094cc3a77ea835(l, lid0, t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i0811a12302195364(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `ix_place_pass`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f456f3044f14153(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = i04b18f7fbf08dd5f(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `k0_relation`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f52482a3f129bc5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = iefeb329b9ce6b1e4(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t9[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t10 = splat(3u32);
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
			t9 = R([vandq_u32(t9[0], live[0])]);
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = R([vandq_u32(t9[0], t11[0])]);
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i080fc3b2be3fca85(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			t12 = ie25c15c8f4d8ca93(l, lid0, live, x0b, x0i, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

