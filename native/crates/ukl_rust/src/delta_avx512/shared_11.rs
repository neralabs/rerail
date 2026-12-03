//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ukl_umulhi64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3944897c5860e7e7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let (mut t0l, mut t0h) = ([0u32; 16], [0u32; 16]);
	{ let v = (((((vgetq_lane_u32::<0>(x0[1]) as u64) << 32 | vgetq_lane_u32::<0>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[1]) as u64) << 32 | vgetq_lane_u32::<0>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[0] = v as u32; t0h[0] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[1]) as u64) << 32 | vgetq_lane_u32::<1>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[1]) as u64) << 32 | vgetq_lane_u32::<1>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[1] = v as u32; t0h[1] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[1]) as u64) << 32 | vgetq_lane_u32::<2>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[1]) as u64) << 32 | vgetq_lane_u32::<2>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[2] = v as u32; t0h[2] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[1]) as u64) << 32 | vgetq_lane_u32::<3>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[1]) as u64) << 32 | vgetq_lane_u32::<3>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[3] = v as u32; t0h[3] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<4>(x0[1]) as u64) << 32 | vgetq_lane_u32::<4>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<4>(x1[1]) as u64) << 32 | vgetq_lane_u32::<4>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[4] = v as u32; t0h[4] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<5>(x0[1]) as u64) << 32 | vgetq_lane_u32::<5>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<5>(x1[1]) as u64) << 32 | vgetq_lane_u32::<5>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[5] = v as u32; t0h[5] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<6>(x0[1]) as u64) << 32 | vgetq_lane_u32::<6>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<6>(x1[1]) as u64) << 32 | vgetq_lane_u32::<6>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[6] = v as u32; t0h[6] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<7>(x0[1]) as u64) << 32 | vgetq_lane_u32::<7>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<7>(x1[1]) as u64) << 32 | vgetq_lane_u32::<7>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[7] = v as u32; t0h[7] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<8>(x0[1]) as u64) << 32 | vgetq_lane_u32::<8>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<8>(x1[1]) as u64) << 32 | vgetq_lane_u32::<8>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[8] = v as u32; t0h[8] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<9>(x0[1]) as u64) << 32 | vgetq_lane_u32::<9>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<9>(x1[1]) as u64) << 32 | vgetq_lane_u32::<9>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[9] = v as u32; t0h[9] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<10>(x0[1]) as u64) << 32 | vgetq_lane_u32::<10>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<10>(x1[1]) as u64) << 32 | vgetq_lane_u32::<10>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[10] = v as u32; t0h[10] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<11>(x0[1]) as u64) << 32 | vgetq_lane_u32::<11>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<11>(x1[1]) as u64) << 32 | vgetq_lane_u32::<11>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[11] = v as u32; t0h[11] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<12>(x0[1]) as u64) << 32 | vgetq_lane_u32::<12>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<12>(x1[1]) as u64) << 32 | vgetq_lane_u32::<12>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[12] = v as u32; t0h[12] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<13>(x0[1]) as u64) << 32 | vgetq_lane_u32::<13>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<13>(x1[1]) as u64) << 32 | vgetq_lane_u32::<13>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[13] = v as u32; t0h[13] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<14>(x0[1]) as u64) << 32 | vgetq_lane_u32::<14>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<14>(x1[1]) as u64) << 32 | vgetq_lane_u32::<14>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[14] = v as u32; t0h[14] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<15>(x0[1]) as u64) << 32 | vgetq_lane_u32::<15>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<15>(x1[1]) as u64) << 32 | vgetq_lane_u32::<15>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[15] = v as u32; t0h[15] = (v >> 32) as u32; }
	let t1: R<1> = R([vld1q_u32(t0l.as_ptr().add(0))]);
	let t2: R<1> = R([vld1q_u32(t0h.as_ptr().add(0))]);
	res = cat_w(t1, t2);
	return res;
}

/// `stat_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i395bdb0745a0efda(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-10))]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = splat(24u32);
	res = R([vmulq_u32(t3[0], t2[0])]);
	return res;
}

/// `sk_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i399d9dc57ea65b75(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) {
	let mut x3 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ie2ce9d5c0b08a4d6(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z1;
	let t3 = words1(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i8fa391c66739d81b(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6: R<1> = R([vmulq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t2[0], t6[0])]);
	let t8 = words1(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39a4a961c3a90a2e(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i18bd3816eefd2f18(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0 as u64);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a009b85300785f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i41ddf852e0570cd4(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = ifcc406ae282bdf4e(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i6a907a1fd05b018b(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i3875a2bc9f07d6cd(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a18264d73fcaf14(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i1232130a5d5eea34(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t10 = i1232130a5d5eea34(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `k0_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a2bcfc8cb4ea878(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = i96e62f9ad7b0f2c5(l, lid0, live, x0, x1);
	let mut t0: bool = x2 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
	}
	let t1: u32;
	if t0 {
		t1 = x2;
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `wv_run_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a33655836d70162(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z1; 4];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iadb7f030fcd238ef(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = Z1;
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x3 = t3;
		x4 = ibca125ab78c68eee(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 88);
			let t10: R<2>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
				let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t14 = [0u32; 32];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t17 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[16 + j] = (t18 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
			} else {
				t10 = i38b11d8700c3f011(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 88);
			let t22: R<1> = R([x4[0]]);
			let t23 = t21 + cat_w(t22, Z1);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25: R<1> = R([vcneq_u32(x7[0], t3[0])]);
				t24 = R([vandq_u32(t24[0], t25[0])]);
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27: R<1> = R([vsubq_u32(x7[0], t26[0])]);
				let t28 = i6ffcf43dbebfeb80(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29: R<1> = R([vandq_u32(t24[0], t28[0])]);
				{
					let t30 = x5;
					x5 = R([vsubq_u32(x5[0], t29[0])]);
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 88);
					let t34: R<1> = R([vsubq_u32(x7[0], t26[0])]);
					let t35 = splat(4u32);
					let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
					let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
					let t38: R<1> = R([t37[0]]);
					let t39 = t33 + cat_w(t38, Z1);
					x7 = lda_u32(t39, t31);
				}
			}
			res = R([vbslq_u32(live[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a409deb8d655a29(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i6033fd1f2df56c71(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i14b6a640887881a7(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i82db13a05fa554d4(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i82db13a05fa554d4(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i82db13a05fa554d4(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i82db13a05fa554d4(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = i14b6a640887881a7(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a4e02407586ac3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		t0 = ia449974c8b5fa9bd(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
	} else {
		t0 = i7e5ffe48d8d65498(l, lid0, live, a3, a4, x1, x2);
	}
	res = t0;
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a7e3e0f15190c05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i65c44fa4aefaaf28(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = splat(if a0 != 0u32 { u32::MAX } else { 0 });
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = splat(a1.wrapping_mul(8u32));
		let t7: R<1> = R([vaddq_u32(t6[0], x3[0])]);
		let t8: R<1>;
		let t9 = bits(&t4);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j]);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t8 = i34384edc517d1117(l, lid0, t4, x0, t7);
		}
		t5 = R([vbslq_u32(t4[0], t8[0], t5[0])]);
	}
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		t15 = R([vbslq_u32(t16[0], x3[0], t15[0])]);
	}
	{
		t15 = R([vbslq_u32(t17[0], t0[0], t15[0])]);
	}
	res = t15;
	return res;
}

/// `probe_of_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3adde24757dddff6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>) -> [[u8; 200]; 16] {
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 200]; 16] = [[0u8; 200]; 16];
	x5 = 0u64;
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1: R<1> = R([vcltq_u32(t0[0], x4[0])]);
		let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
		if !any(&t2) { break; }
		x5 = x5 | (x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat64(x5);
	let t5 = i84208fb5f5e744b5(l, lid0, live, x0, x1, x2, x3, t4, x4);
	for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `ix_ordered`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af3ceb5f3563f73(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ia5efe7b374f5c47b(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `doc_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b2b80f21a5d3b8d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [u8; 168] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut x3_24: u64 = 0;
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	x3_24 = (arg2.wrapping_add(24) as *const u64).read_unaligned();
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i2b4047ba06eb7a6b(l, lid0, live, t0, x3_0, t1, x3_16, x3_24, t2, t3);
	res = (t4.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `shape_ix_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b4fe6801cb6dab9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	x4 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = 0u32;
	loop {
		if !(x5 < x4) { break; }
		(x2.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x3.wrapping_add(8u32).wrapping_add(x5) as u64) as usize) as *const u8).read_unaligned() as u32);
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `sk_reg`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3baf8410a39a5cfd(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(56u64 as u32) as u32;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bf13aff7ca7e8c9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic4a258fd651f7426(l, lid0, live, x0, x1, x2);
	let t1 = ie8835a0165756e3e(l, lid0, live, x0, t0);
	res = i81ec57fa4bfb0930(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `wave_gate_lowest_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c28790dcf0aa227(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(16 * r))));
		} else {
			let mut t13 = Z1;
			if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x11 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		let t18 = splat(1u32);
		let t19: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		if any(&t20) {
			let t21: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
				let t22 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t21 = R(core::array::from_fn(|r| vld1q_u32((t22 as *const u32).add(16 * r))));
			} else {
				let mut t23 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
					let t24 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t25 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t23 = ldj_u32(|j| t24.add(j * t25) as *const u8);
				} else {
					let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t27 = ix_on(t20, t26);
					t23 = ld_u32(x11 as *const u8, t27, 1);
				}
				t21 = t23;
			}
			let t28 = splat(4294967295u32);
			let t29: R<1> = R([vsubq_u32(t28[0], t21[0])]);
			let t30 = splat64(x11.wrapping_add(372usize) as usize as u64);
			let t31 = if5155aa0a9a14fc5(l, lid0, t20, t30, t29);
		}
	}
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c2fd6a4e63a2fcc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = ifa0d24b2f422e795(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = i35c2d45e0abb7129(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_cmp_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c66931203d71590(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 + splat64(16u64);
	let t1 = i6f93f05bd9060bb2(l, lid0, live, x0, x1);
	res = i4eaf8151f7556cfb(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c8e8855414f1482(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t10 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c93650d814cc535(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x10 = R([veorq_u32(t0[0], x9[0])]);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<1>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t5 = [0u32; 16];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 16], R<1>>(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = i6b371e870e33c626(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10: R<1> = R([vcltq_u32(t9[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x12 = i851f58ede4b1d558(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<1> = R([x12[0]]);
		let t12: R<1> = R([veorq_u32(x10[0], t11[0])]);
		let t13 = splat(2246822519u32);
		let t14: R<1> = R([vmulq_u32(t12[0], t13[0])]);
		x10 = R([vbslq_u32(t1[0], t14[0], x10[0])]);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([veorq_u32(x10[0], t16[0])]);
		let t18 = splat(3266489917u32);
		let t19: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		x10 = R([vbslq_u32(t1[0], t19[0], x10[0])]);
		let t20: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x10[0], t22[0])]);
	return res;
}

/// `wave_head_size_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cc019015879edae(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cede4d3b72c3629(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<1>; 16], x4: u32, x5: u32, x6: u32) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i13aaad50c5777d28(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4: R<1> = R([vaddq_u32(x8[0], t3[0])]);
			let t5 = splat64(0u64);
			let t6 = words1(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z1;
		let t8: R<1> = R([vaddq_u32(x8[0], t7[0])]);
		let t9 = splat(x4);
		let t10 = words1(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12: R<1> = R([vaddq_u32(x8[0], t11[0])]);
		let t13 = words1(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words1(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19: R<1> = R([vaddq_u32(x8[0], t18[0])]);
		let t20 = splat(t17);
		let t21 = words1(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
		let t24 = splat(256u32);
		let t25: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i9e8c38cba9212e07(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			let t31 = i9e8c38cba9212e07(l, lid0, live, x6);
			t26 = splat(t31);
		}
		ibf1e2447e4fb47e1(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33: R<1> = R([vaddq_u32(x8[0], t32[0])]);
		let t34: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
		let t37 = splat(6u32);
		ie91df85af503c493(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d50bbc1402ec244(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = i134db8613b1ab0de(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i8b3596c4c8a22e92(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = R([vbslq_u32(t2[0], t9[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6e11819a6812e6(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d892b08e7df27b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u8 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3 as u32;
	x9 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x10 = (x9 as i32) as u32;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	x13 = x10.wrapping_mul(8u32);
	x14 = x12.wrapping_add(x13);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	x7 = x14.wrapping_add(x16);
	x17 = (x0.wrapping_add((x7.wrapping_add(36u32) as u64) as usize) as *const u32).read_unaligned();
	x18 = x17 as u64;
	x19 = (x18 == 0u64) as u8;
	if ((((x19) as i32)) != (0i32)) {
		x20 = 0u64;
		x21 = x20;
		x8 = x21;
	} else {
		x22 = (x0.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x23 = x6 & x22;
		x24 = (x0.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned();
		x25 = (x24 as i32) as u32;
		x26 = x7.wrapping_add(32u32);
		x27 = x26 & (18446744073709551612u64 as u32);
		x28 = x25.wrapping_mul(4u32);
		x29 = x27.wrapping_add(x28);
		let t0: u32;
		if ((2u32) < (32u32)) {
			t0 = x23.wrapping_shl(2u32 as u32);
		} else {
			t0 = 0u32;
		}
		x30 = t0;
		x31 = x29.wrapping_add(x30);
		x32 = (x0.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
		x33 = (x0.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x34 = x33.wrapping_sub(x32);
		x35 = x32 as u64;
		x36 = x35.wrapping_shl(32u64 as u32);
		x37 = x34 as u64;
		x38 = x36 | x37;
		x39 = x38;
		x8 = x39;
	}
	res = x8;
	return res;
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3da319545b454c17(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = i21d2b84271414bae(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i21d2b84271414bae(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_rank_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dcd1e24e39d4c1e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i00f4e48e99fdaaa2(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(t12);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()));
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `fx_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e0b48153e3edc2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5aa0d5c66006d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	res = R([vandq_u32(t2[0], x1[0])]);
	return res;
}

/// `sha_rotr`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e781e8730a8d263(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))]);
	let t1: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))]);
	res = R([vorrq_u32(t0[0], t1[0])]);
	return res;
}

/// `rel_own_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f17f166ad8bc938(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u32(t5, live);
	return res;
}

/// `rr_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f48bb5b4428981e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8617aed69e46bb67(l, lid0, live, x0, x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i1648f6b4cd4c0abb(l, lid0, live, x0, x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([x4[0]]);
		let t13 = x3_0 + cat_w(t12, Z1);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		x5 = R([vandq_u32(t11[0], t16[0])]);
		let t17: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t18: R<1> = R([x4[0]]);
		let t19 = x3_0 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		let t21: R<1> = R([vceqq_u32(t20[0], t15[0])]);
		let t22: R<1> = R([x4[0]]);
		let t23 = x3_0 + cat_w(t22, Z1);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t17[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			let t30 = x4;
			x4 = R([vsubq_u32(x4[0], t29[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z2;
			let t35: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t36: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([x4[0]]);
				let t42 = x3_0 + cat_w(t41, Z1);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = R([vsubq_u32(t43[0], t44[0])]);
				let t45 = splat(9u32);
				let t46: R<1> = R([vcgtq_u32(x8[0], t45[0])]);
				let t47: R<1> = R([x8[0]]);
				let t48 = x7 - cat_w(t47, Z1);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..16 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<1> = R([vld1q_u32(t50xl.as_ptr().add(0))]);
				let t52: R<1> = R([vld1q_u32(t50xh.as_ptr().add(0))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55: R<1> = R([vorrq_u32(t46[0], t54[0])]);
				let t56: R<1> = R([vandq_u32(t39[0], t55[0])]);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t56[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], t56[0])]);
				}
				let t58: R<1> = R([vandq_u32(t39[0], live[0])]);
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<1> = R([x8[0]]);
					let t61 = t59 + cat_w(t60, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t61[r], x6[r])));
				}
				let t62: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t63 = splat(1u32);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = x4;
				x4 = t64;
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let mut t66 = Z2;
				let t67: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t68: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t69 = splat64(0u64) - x6;
					t66 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t69[r], t66[r])));
				}
				{
					t66 = R(core::array::from_fn(|r| vbslq_u32(t68[0], x6[r], t66[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f6cf31972c6f5ce(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5f0fe974c520be0a(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f926715c4274649(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = ibe52f8ac600b8d44(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9: R<1> = R([vcltq_u32(t8[0], x5[0])]);
			let t10: R<1> = R([vandq_u32(t9[0], t1[0])]);
			if !any(&t10) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([t13[0]]);
			let t15 = shl64(cat_w(t14, Z1), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t16[r], x2[r])));
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<2>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t21 = [0u32; 32];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t19[16 + j] as u64) << 32 | t19[j] as u64, (t20[16 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[16 + j] = (t24 >> 32) as u32;
					}
					t17 = core::mem::transmute::<[u32; 32], R<2>>(t21);
				} else {
					t17 = i611fd4470fc4c518(l, lid0, t1, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t0[r], x2[r])));
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i611fd4470fc4c518(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i611fd4470fc4c518(l, lid0, live, x1, t27);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fa94271c3808dcf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 304);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 304);
	let t5 = i134db8613b1ab0de(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 16];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t14 = i80798cef8da89bec(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t22, 304);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
					let mut t39 = [0u32; 16];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t48 = [0u32; 32];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[16 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 32], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = ifcc406ae282bdf4e(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			for j in 0..16 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 304);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i134db8613b1ab0de(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			for j in 0..16 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fb7dcb080539139(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibdc4475d5a554697(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `packed_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc027e268e943d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(136u32);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	res = t3 + cat_w(t6, Z1);
	return res;
}

/// `wv_map_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fcba49fa3bf03cf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z1;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = i1834a27b3dbcfa12(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = R([vandq_u32(t0[0], t1[0])]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x8[0])]);
		let t6 = splat(328u32);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x10[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			res = R([vbslq_u32(t11[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t12: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t12) {
			let t13: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t14 = splat(7u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vceqq_u32(t15[0], x3[0])]);
			let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = i0bfa577c23ec0eb7(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
			}
			let t20: R<1> = R([vandq_u32(t12[0], t18[0])]);
			{
				res = R([vbslq_u32(t20[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			let t21: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t21) {
				let t22 = splat(1u32);
				let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
				let t24 = splat(x7);
				x8 = R([vandq_u32(t23[0], t24[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_w64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408024fafb680a6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t0[0])]);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4098d356b0a3da14(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i81ec57fa4bfb0930(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `wv_wave`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40d7fc972253f69e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib46858e26e0899ab(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i410d9ceae7187312(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibdc4475d5a554697(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `house_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i414a32bad8c817f2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(16usize), 16u32);
		if ((((((arg2.wrapping_add(144usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(7u32);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(4294967295u32);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(16843009u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(65792u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(394500u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i417e6678c131dda1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `same_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41adb8247628e496(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<1> = R([t3[0]]);
		let t5 = splat(15u32);
		x6 = R([vandq_u32(t4[0], t5[0])]);
		let t6 = i3c2fd6a4e63a2fcc(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = i3c2fd6a4e63a2fcc(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_semi_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41c62397a5850772(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22] = [Z1; 7];
	let mut x18 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16: R<1> = R([vcneq_u32(t15[0], t12[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = if080c8f993050596(l, lid0, live, x11, t18, x12, x10, x14, 3u32);
			let t19 = splat(4294967295u32);
			let t20: R<1> = R([vceqq_u32(x15[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i556270d6317fc0ac(l, lid0, live, arg1, t22, t23, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				x17 = i87a738be9cda9282(l, lid0, live, x11, x12, x10, x14);
				let mut t25 = Z2;
				let t26: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t27: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t26) {
					let t28: R<2>;
					let t29 = bits(&t26);
					if t29.count_ones() <= 2 {
						let mut t30 = [0u32; 32];
						let mut t31 = t29;
						while t31 != 0 {
							let j = t31.trailing_zeros() as usize;
							t31 &= t31 - 1;
							let t32 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t33: u64 = t32 as usize as u64;
							t30[j] = t33 as u32;
							t30[16 + j] = (t33 >> 32) as u32;
						}
						t28 = core::mem::transmute::<[u32; 32], R<2>>(t30);
					} else {
						let t34 = i23fa898e87babca6(l, lid0, t26, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t28 = splat64(t34 as usize as u64);
					}
					t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t28[r], t25[r])));
				}
				if any(&t27) {
					let t35: R<2>;
					let t36 = bits(&t27);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 32];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[16 + j] = (t40 >> 32) as u32;
						}
						t35 = core::mem::transmute::<[u32; 32], R<2>>(t37);
					} else {
						let t41 = i23fa898e87babca6(l, lid0, t27, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t35[r], t25[r])));
				}
				x18 = t25;
				let t42 = addrs_w(x18, live);
				let t43 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t43[0])]);
				let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = id7f5a40b89bb2bd6(l, lid0, live, arg0, x11, t44, t45, t46, t47, t24.as_ptr(), x12, x10, x15, 3u32);
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = iadc088ddd9d19956(l, lid0, live, arg0, x11, t48, t49, t50, t51, t24.as_ptr(), x12, x10, x15, 3u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t52 = live;
				loop {
					let t53: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t54: R<1> = R([vcltq_u32(x22[0], t53[0])]);
					t52 = R([vandq_u32(t52[0], t54[0])]);
					if !any(&t52) { break; }
					let t55 = bits(&t52);
					if t55.count_ones() <= 2 {
						let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
						let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
						let mut t58 = t55;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t52, x18, x22);
					}
					let t59: R<1> = R([vandq_u32(t52[0], live[0])]);
					let t60 = splat(1u32);
					let t61: R<1> = R([vaddq_u32(x22[0], t60[0])]);
					let t62 = x22;
					x22 = t61;
				}
				let mut t63: bool = 3u32 == 1u32;
				if !t63 {
					t63 = 3u32 == 2u32;
				}
				let t64: R<1> = R([vmvnq_u32(x17[0])]);
				let t65: R<1> = R([vandq_u32(vdupq_n_u32(if t63 { u32::MAX } else { 0 }), t64[0])]);
				let t66 = Z1;
				let t67: R<1> = R([vcneq_u32(x21[0], t66[0])]);
				let t68: R<1> = R([vandq_u32(t65[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(live[0], t68[0])]);
				{
					let t70: R<2>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 32];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t75: u64 = t74 as usize as u64;
							t72[j] = t75 as u32;
							t72[16 + j] = (t75 >> 32) as u32;
						}
						t70 = core::mem::transmute::<[u32; 32], R<2>>(t72);
					} else {
						let t76 = i23fa898e87babca6(l, lid0, t69, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t70 = splat64(t76 as usize as u64);
					}
					i67e7875b22669271(l, lid0, t69, t70, 328u32, x21);
				}
			}
		}
	}
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41ddf852e0570cd4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i43c26d38fba320c6(l, lid0, live, x0, x1);
	}
}

/// `fx_wants`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41f8e7476d06a35e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `wv_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4233f30ef9952b84(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = splat(2u32);
		let t4: R<1> = R([vceqq_u32(x1[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		if any(&t5) {
			let t6: R<1>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t10 = [0u32; 16];
				let mut t11 = t7;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = if9959241832f8d67(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
					t10[j] = vgetq_lane_u32::<0>(t12[0]);
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t10);
			} else {
				t6 = i01db6121af90ccc3(l, lid0, t5, x0, x2);
			}
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t13 = splat(3u32);
			let t14: R<1> = R([vceqq_u32(x1[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16 = Z1;
				res = R([vbslq_u32(t15[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t17 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `chains_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i423cc60f20c25e86(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = i49b9bc60d0ff60ed(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i49b9bc60d0ff60ed(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42efa86eb878399d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = i468c0b5d5328f12c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i468c0b5d5328f12c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42f72f4e50dbb2c3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 112);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i27e78b1a7127ecbf(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 112);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 112);
			let t24 = i35c2d45e0abb7129(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i432ee795c44c84ee(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	res = R([vorrq_u32(t1[0], t3[0])]);
	return res;
}

/// `merge_places_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4345bc92ea12dbf9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t12 = i78f67fed557d87ff(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `delta_stopped`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43961c6d73e6846f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `phase_freeze`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43b050164629515a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = i51ca57f8c0a59267(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `delta_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43b1945caa0dc020(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t7 = [0u32; 32];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			t3 = i24e21c856eda1733(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<1>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			t12 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t18: R<1> = R([vmvnq_u32(t12[0])]);
		let t19: R<1> = R([vandq_u32(t0[0], t18[0])]);
		if any(&t19) {
			let t20: R<1>;
			let t21 = bits(&t19);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				t20 = i2c932108ba5b6433(l, lid0, t19, x4);
			}
			let t26: R<1> = R([vaddq_u32(x2[0], t20[0])]);
			res = R([vbslq_u32(t19[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t27: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t27) {
			let t28: R<1>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t31 = [0u32; 16];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
			} else {
				t28 = ifffd04008e69d207(l, lid0, t27, x4);
			}
			let t34: R<1> = R([vaddq_u32(x2[0], t28[0])]);
			x2 = R([vbslq_u32(t27[0], t34[0], x2[0])]);
			let t35: R<1>;
			let t36 = bits(&t27);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t38 = [0u32; 16];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				t35 = i096028717b329210(l, lid0, t27, x4);
			}
			x3 = t35;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_atomic_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43c26d38fba320c6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); }
	let mut t1 = [0u32; 16];
	let mut t2 = 0u32;
	for j in 0..16 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<1> = R([vld1q_u32(t1.as_ptr().add(0))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R([vmlaq_u32(vdupq_n_u32(t4), t3[0], vdupq_n_u32(x1))]);
	return res;
}

/// `cands_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43d14417e5c076d2(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [u8; 24] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: bool = false;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 24] = [0u8; 24];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = a1;
	x4 = 0u32;
	loop {
		let mut t0: bool = x3 != 4294967295u32;
		if t0 {
			t0 = x3 != a0;
		}
		if !t0 { break; }
		let t1 = iccf92246b536d40a(l, lid0, splat(u32::MAX), arg0, x3);
		let t2 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t1.as_ptr());
		x4 = x4.wrapping_add(t2);
		x3 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	let mut t3: bool = a0 == 4294967295u32;
	if !t3 {
		t3 = x3 != a0;
	}
	x2_20 = t3;
	let t4: u32;
	if x2_20 {
		let t5: u32;
		if ((x2_8) > (x2_12)) {
			t5 = x2_8;
		} else {
			t5 = x2_12;
		}
		t4 = t5;
	} else {
		t4 = x2_12.wrapping_sub(x2_8).wrapping_add(x4);
	}
	x2_16 = t4;
	let mut t6 = [0u8; 24];
	(t6.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t6.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t6.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t6.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t6.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t6.as_mut_ptr().add(20) as *mut bool).write_unaligned(x2_20);
	(t6.as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21);
	(t6.as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22);
	res = (t6.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i441ddada7021dfc0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i097996eee91be24d(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44227a70812e0d62(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i134db8613b1ab0de(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_52;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4464444c16b1aa87(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `ch_sj`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4482cd6f36c0d1a2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(3u32);
	res = i35c2d45e0abb7129(l, lid0, live, t0, t1, x1, t2);
	return res;
}

