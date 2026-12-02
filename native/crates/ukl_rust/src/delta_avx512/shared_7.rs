//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `i128_pick`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39424e0107048d74(l: &Launch, lid0: u32, k: R<1>, x0: bool, x1: *const u8, x2: *const u8) -> [u8; 16] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x2 as *const u64).read_unaligned();
    let a2: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x2.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	let t0: u64;
	if x0 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x3_0 = t0;
	let t1: i64;
	if x0 {
		t1 = a2;
	} else {
		t1 = a3;
	}
	x3_8 = t1;
	let mut t2 = [0u8; 16];
	(t2.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	res = (t2.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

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

/// `probe_of_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ae1c9a0aef7b0ff(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 184]; 16] {
	let mut x6 = [[0u8; 184]; 16];
	let mut live = k;
	let mut res: [[u8; 184]; 16] = [[0u8; 184]; 16];
	if !any(&live) { return res; }
	let t0 = i420a7843375c0dc1(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t3[j] as usize * 184));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 184));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 184));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 184));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 184));
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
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

/// `house_probe_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f03dd954ca635d7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z1; 6];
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
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = id6cb6480bc2e3961(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	let t15 = Z1;
	x20 = t15;
	x21 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i87123e1c78750312(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z1;
		let t21: R<1> = R([vmvnq_u32(t19[0])]);
		{
			let t22 = splat(1u32);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t21[0], t15[0], t20[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27 = i87123e1c78750312(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t23[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t23[0], t27[0])]);
		{
			let t31 = splat(1u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], t15[0], t28[0])]);
		}
		let t32: R<1> = R([vaddq_u32(x20[0], t28[0])]);
		x20 = R([vbslq_u32(t23[0], t32[0], x20[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x20);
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
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44: R<1> = t43;
		if any(&t43) {
			let t45 = i87123e1c78750312(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = R([vbslq_u32(t43[0], t45[0], t44[0])]);
		}
		let mut t46 = Z1;
		let t47: R<1> = R([vmvnq_u32(t44[0])]);
		{
			let t48 = splat(1u32);
			t46 = R([vbslq_u32(t44[0], t48[0], t46[0])]);
		}
		{
			t46 = R([vbslq_u32(t47[0], t15[0], t46[0])]);
		}
		x27 = t46;
		let t49 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
		if any(&t53) {
			let t54 = splat(x23);
			let t55: R<1> = R([vaddq_u32(t54[0], x24[0])]);
			x29 = R([vaddq_u32(t55[0], x28_0[0])]);
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<2>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 32];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[16 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
				} else {
					t56 = ibe660331f38e0100(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					iafb49baa218721ba(l, lid0, t53, t66, x29, x30, t56);
				}
				let t67 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t68: R<2>;
				let t69 = bits(&t53);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 32];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t73: u64 = t72 as u64;
						t70[j] = t73 as u32;
						t70[16 + j] = (t73 >> 32) as u32;
					}
					t68 = core::mem::transmute::<[u32; 32], R<2>>(t70);
				} else {
					let t74 = splat64(x16 as usize as u64);
					let t75 = splat(x31);
					t68 = ida10d64194e4ab8c(l, lid0, t53, t74, t41, t75);
				}
				let t76 = bits(&t53);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t77[j], 4u32.wrapping_add(x31), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as i64);
					}
				} else {
					let t80 = splat64(x18 as usize as u64);
					iafb49baa218721ba(l, lid0, t53, t80, x29, 4u32.wrapping_add(x31), t68);
				}
				let t81 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t82 = splat64(x18 as usize as u64);
			let t83 = splat(1i32 as u32);
			i08f29643d6b14a44(l, lid0, t53, t82, x29, t83);
		}
		if (((x26) as u64 + 15) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 15) < ((x19) as u64) {
			let t84: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t85 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t86: R<1> = R([vandq_u32(t84[0], t85[0])]);
			let mut t87 = Z1;
			let t88: R<1> = R([vmvnq_u32(t86[0])]);
			{
				let t89 = splat(1u32);
				t87 = R([vbslq_u32(t86[0], t89[0], t87[0])]);
			}
			{
				t87 = R([vbslq_u32(t88[0], t15[0], t87[0])]);
			}
			let t90: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t91 = words1(t90);
			stjf_u32(t87, |j| (x17 as *mut u8).add(t91[j] as usize * 1));
		} else {
			let t92 = splat(x19);
			let t93: R<1> = R([vcltq_u32(t41[0], t92[0])]);
			let t94: R<1> = R([vandq_u32(live[0], t93[0])]);
			{
				let t95: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t96 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t97: R<1> = R([vandq_u32(t95[0], t96[0])]);
				let mut t98 = Z1;
				let t99: R<1> = R([vandq_u32(t94[0], t97[0])]);
				let t100: R<1> = R([vbicq_u32(t94[0], t97[0])]);
				{
					let t101 = splat(1u32);
					t98 = R([vbslq_u32(t99[0], t101[0], t98[0])]);
				}
				{
					t98 = R([vbslq_u32(t100[0], t15[0], t98[0])]);
				}
				let t102: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t103 = words1(t102);
				stj_u32(t94, t98, |j| (x17 as *mut u8).add(t103[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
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

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f45aefb499429fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x17: bool = false;
	let mut x28: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x58: u32 = 0;
	let mut x66: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x16, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x29, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x49, mut x50, mut x51, mut x52, mut x53, mut x55, mut x56, mut x57, mut x59, mut x61, mut x62, mut x63, mut x64, mut x65, mut x67, mut x69, mut x70, mut x71, mut x72] = [Z1; 43];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x14, mut x15, mut x18, mut x19, mut x26, mut x27, mut x30, mut x31, mut x32, mut x33, mut x41, mut x54, mut x60, mut x68] = [Z2; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i649cf44627ba54aa(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z1;
		x5 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t10);
		x8 = i25e3ed5f5416b0e2(l, lid0, live, x0, x1, x5, x6);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 32];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 15u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			let t17 = i33c18fc931fb820f(l, lid0, live, x1, 15u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 14u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[16 + j] = (t23 >> 32) as u32;
			}
			t18 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			let t24 = i33c18fc931fb820f(l, lid0, live, x1, 14u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		let t25 = splat64(0i64 as u64);
		x14 = t25;
		x15 = t25;
		x16 = t8;
		x17 = 1i32 != 0;
		x18 = t25;
		x19 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x20 = i51d611231c342a04(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcneq_u32(x20[0], t1[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			x18 = i7d19448374910ed6(l, lid0, t27, x0, x20);
			x19 = i4482cd6f36c0d1a2(l, lid0, t27, x0, x20);
			x17 = 0i32 != 0;
			let mut t29 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t30 = splat(a2);
				let t31 = splat(4u32);
				let t32 = i35c2d45e0abb7129(l, lid0, t27, t5, t30, x20, t31);
				t29 = ne64(t32, x9);
			}
			let t33: R<1> = R([vandq_u32(t27[0], t29[0])]);
			{
				let t34 = x16;
				x16 = R([vsubq_u32(x16[0], t33[0])]);
				let t35 = splat(x3);
				let t36: R<1> = R([vceqq_u32(x16[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t33[0], t36[0])]);
				{
					x11 = R([vbslq_u32(t37[0], x20[0], x11[0])]);
					x14 = R(core::array::from_fn(|r| vbslq_u32(t37[0], x18[r], x14[r])));
					x15 = R(core::array::from_fn(|r| vbslq_u32(t37[0], x19[r], x15[r])));
					x12 = R([vbslq_u32(t37[0], x13[0], x12[0])]);
				}
			}
			let t38 = x13;
			x13 = R([vsubq_u32(x13[0], t27[0])]);
			let t39: R<1> = R([vandq_u32(t27[0], live[0])]);
			let t40 = splat(if x17 { u32::MAX } else { 0 });
			x20 = i51d611231c342a04(l, lid0, t39, x0, x5, x6, t40, x18, x19);
		}
		let t41 = splat64(((-1i32) as i64) as u64);
		let t42 = splat64(((-1i32) as i64) as u64);
		x21 = ibc0de9185dc3a746(l, lid0, live, x0, x5, x6, t41, t42);
		let t43: R<1> = R([x5[0]]);
		let t44: R<1> = R([vaddq_u32(x4[0], t8[0])]);
		let t45 = words1(t44);
		stj_u32(live, t43, |j| (x1 as *mut u8).add(t45[j] as usize * 1));
		let t46: R<1> = R([x6[0]]);
		let t47 = splat(4u32);
		let t48: R<1> = R([vaddq_u32(x4[0], t47[0])]);
		let t49 = words1(t48);
		stj_u32(live, t46, |j| (x1 as *mut u8).add(t49[j] as usize * 1));
		let t50: R<1> = R([x7[0]]);
		let t51 = splat(8u32);
		let t52: R<1> = R([vaddq_u32(x4[0], t51[0])]);
		let t53 = words1(t52);
		stj_u32(live, t50, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54 = ia5d4f8d59d0e9524(l, lid0, live, x0, x5);
		let t55 = splat(12u32);
		let t56: R<1> = R([vaddq_u32(x4[0], t55[0])]);
		let t57 = words1(t56);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t57[j] as usize * 1));
		let t58 = splat(16u32);
		let t59: R<1> = R([vaddq_u32(x4[0], t58[0])]);
		let t60 = words1(t59);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let mut t61 = Z1;
		let t62: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t63: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t61 = R([vbslq_u32(t62[0], t8[0], t61[0])]);
		}
		{
			t61 = R([vbslq_u32(t63[0], t9[0], t61[0])]);
		}
		let t64 = splat(20u32);
		let t65: R<1> = R([vaddq_u32(x4[0], t64[0])]);
		let t66 = words1(t65);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t66[j] as usize * 1));
		let t67 = splat(24u32);
		let t68: R<1> = R([vaddq_u32(x4[0], t67[0])]);
		let t69 = words1(t68);
		stj_u32(live, x13, |j| (x1 as *mut u8).add(t69[j] as usize * 1));
		let t70 = splat(28u32);
		let t71: R<1> = R([vaddq_u32(x4[0], t70[0])]);
		let t72 = words1(t71);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let t73 = splat(32u32);
		let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
		let t75 = words1(t74);
		stj_u32(live, x21, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let t76 = splat(36u32);
		let t77: R<1> = R([vaddq_u32(x4[0], t76[0])]);
		let t78 = words1(t77);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let t79 = splat(40u32);
		let t80: R<1> = R([vaddq_u32(x4[0], t79[0])]);
		let t81 = splat(x3);
		let t82 = words1(t80);
		stj_u32(live, t81, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
		let t83 = splat(44u32);
		let t84: R<1> = R([vaddq_u32(x4[0], t83[0])]);
		let t85 = words1(t84);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
		x22 = t55;
		x23 = t8;
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x26 = t25;
		x27 = t25;
		x28 = 0u32;
		let mut t86 = live;
		loop {
			let t87 = splat(x28);
			let t88: R<1> = R([vcltq_u32(t87[0], x13[0])]);
			t86 = R([vandq_u32(t86[0], t88[0])]);
			if !any(&t86) { break; }
			let t89: R<1> = R([vcneq_u32(x11[0], t1[0])]);
			let t90: R<1> = R([vandq_u32(vdupq_n_u32(if x28 == 0u32 { u32::MAX } else { 0 }), t89[0])]);
			let t91: R<1> = R([vandq_u32(t86[0], t90[0])]);
			{
				x29 = R([vbslq_u32(t91[0], x11[0], x29[0])]);
			}
			let t92: R<1> = R([vbicq_u32(t86[0], t90[0])]);
			if any(&t92) {
				let t93 = i51d611231c342a04(l, lid0, t92, x0, x5, x6, x24, x26, x27);
				x29 = R([vbslq_u32(t92[0], t93[0], x29[0])]);
				let t94: R<1> = R([vceqq_u32(x29[0], x11[0])]);
				let t95: R<1> = R([vandq_u32(t92[0], t94[0])]);
				if any(&t95) {
					let t96 = i7d19448374910ed6(l, lid0, t95, x0, x29);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t96[r], x26[r])));
					let t97 = i4482cd6f36c0d1a2(l, lid0, t95, x0, x29);
					x27 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t97[r], x27[r])));
					let t98 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x24 = R([vbslq_u32(t95[0], t98[0], x24[0])]);
					let t99 = i51d611231c342a04(l, lid0, t95, x0, x5, x6, x24, x26, x27);
					x29 = R([vbslq_u32(t95[0], t99[0], x29[0])]);
				}
				let t100 = i7d19448374910ed6(l, lid0, t92, x0, x29);
				x26 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t100[r], x26[r])));
				let t101 = i4482cd6f36c0d1a2(l, lid0, t92, x0, x29);
				x27 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t101[r], x27[r])));
				let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = R([vbslq_u32(t92[0], t102[0], x24[0])]);
			}
			x30 = i7d19448374910ed6(l, lid0, t86, x0, x29);
			x31 = i4482cd6f36c0d1a2(l, lid0, t86, x0, x29);
			let t103 = splat(a2);
			x32 = i35c2d45e0abb7129(l, lid0, t86, t5, t103, x29, t47);
			let t104 = splat(5u32);
			x33 = i35c2d45e0abb7129(l, lid0, t86, t5, t103, x29, t104);
			x34 = ibc0de9185dc3a746(l, lid0, t86, x0, x5, x6, x30, x31);
			let t105: R<1> = R([vcneq_u32(x11[0], t1[0])]);
			x35 = R([vandq_u32(vdupq_n_u32(if x28 == 0u32 { u32::MAX } else { 0 }), t105[0])]);
			let t106: R<1> = R([vceqq_u32(x11[0], t1[0])]);
			let t107 = eq64(x32, x9);
			let t108: R<1> = R([vorrq_u32(t106[0], t107[0])]);
			let mut t109 = Z1;
			let t110: R<1> = R([vandq_u32(t86[0], t108[0])]);
			let t111: R<1> = R([vbicq_u32(t86[0], t108[0])]);
			{
				t109 = R([vbslq_u32(t110[0], t8[0], t109[0])]);
			}
			if any(&t111) {
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(t111[0], x35[0])]);
				let t114: R<1> = R([vbicq_u32(t111[0], x35[0])]);
				{
					t112 = R([vbslq_u32(t113[0], t10[0], t112[0])]);
				}
				if any(&t114) {
					let t115: R<1>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
						let t118 = core::mem::transmute::<R<2>, [u32; 32]>(x31);
						let t119 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t120 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let mut t121 = [0u32; 16];
						let mut t122 = t116;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t117[16 + j] as u64) << 32 | t117[j] as u64) as i64, ((t118[16 + j] as u64) << 32 | t118[j] as u64) as i64, ((t119[16 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[16 + j] as u64) << 32 | t120[j] as u64) as i64);
							t121[j] = if t123 { u32::MAX } else { 0 };
						}
						t115 = core::mem::transmute::<[u32; 16], R<1>>(t121);
					} else {
						t115 = i5a57ff17ddeab67d(l, lid0, t114, x30, x31, x14, x15);
					}
					let mut t124 = Z1;
					let t125: R<1> = R([vandq_u32(t114[0], t115[0])]);
					let t126: R<1> = R([vbicq_u32(t114[0], t115[0])]);
					{
						t124 = R([vbslq_u32(t125[0], t8[0], t124[0])]);
					}
					{
						t124 = R([vbslq_u32(t126[0], t9[0], t124[0])]);
					}
					t112 = R([vbslq_u32(t114[0], t124[0], t112[0])]);
				}
				t109 = R([vbslq_u32(t111[0], t112[0], t109[0])]);
			}
			x36 = t109;
			x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x39 = 0u32;
			let mut t127 = t86;
			loop {
				let t128 = splat(x39);
				let t129: R<1> = R([vcltq_u32(t128[0], x34[0])]);
				t127 = R([vandq_u32(t127[0], t129[0])]);
				if !any(&t127) { break; }
				let t130 = splat(x39);
				x40 = ic410caec45c8c914(l, lid0, t127, x0, x5, x6, x30, x31, t130);
				let t131: R<1> = R([vceqq_u32(x40[0], t1[0])]);
				let t132: R<1> = R([vandq_u32(t127[0], t131[0])]);
				{
					res = R([vbslq_u32(t132[0], t51[0], res[0])]);
					live = R([vbicq_u32(live[0], t132[0])]);
				}
				let t133: R<1> = R([vandq_u32(t127[0], live[0])]);
				if any(&t133) {
					let t134 = cat_w(lo(x40), Z1);
					x42 = ia3b0d74f9fa584b0(l, lid0, t133, x0, x5, t134, &mut x41);
					let t135: R<1> = R([vceqq_u32(x42[0], t8[0])]);
					let t136: R<1> = R([vandq_u32(t133[0], t135[0])]);
					{
						res = R([vbslq_u32(t136[0], t51[0], res[0])]);
						live = R([vbicq_u32(live[0], t136[0])]);
					}
					let t137: R<1> = R([vandq_u32(t133[0], live[0])]);
					if any(&t137) {
						let t138: R<1> = R([vceqq_u32(x42[0], t9[0])]);
						let t139: R<1> = R([vandq_u32(t137[0], t138[0])]);
						let mut t140: R<1> = t138;
						if any(&t139) {
							let t141: R<1>;
							let t142 = bits(&t139);
							if t142.count_ones() <= 2 {
								let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let t145 = core::mem::transmute::<R<2>, [u32; 32]>(x41);
								let mut t146 = [0u32; 16];
								let mut t147 = t142;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t143[j], t144[j], ((t145[16 + j] as u64) << 32 | t145[j] as u64) as i64);
									t146[j] = t148;
								}
								t141 = core::mem::transmute::<[u32; 16], R<1>>(t146);
							} else {
								t141 = ib4ba6d4e10d9f135(l, lid0, t139, x1, x4, x22, x41);
							}
							let t149: R<1> = R([vceqq_u32(t141[0], t1[0])]);
							t140 = R([vbslq_u32(t139[0], t149[0], t140[0])]);
						}
						let t150: R<1> = R([vandq_u32(t137[0], t140[0])]);
						{
							let t151 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x37 = R([vbslq_u32(t150[0], t151[0], x37[0])]);
						}
						let t152 = splat(6u32);
						let t153: R<1> = R([vceqq_u32(x42[0], t152[0])]);
						let t154: R<1> = R([vandq_u32(t137[0], t153[0])]);
						{
							let t155 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x38 = R([vbslq_u32(t154[0], t155[0], x38[0])]);
						}
					}
				}
				let t156: R<1> = R([vandq_u32(t127[0], live[0])]);
				let t157 = x39;
				x39 = x39.wrapping_add(1u32);
				t127 = R([vandq_u32(t127[0], live[0])]);
			}
			let t158: R<1> = R([vandq_u32(t86[0], live[0])]);
			if any(&t158) {
				let t159 = eq64(x32, x9);
				let mut t160 = Z1;
				let t161: R<1> = R([vandq_u32(t158[0], t159[0])]);
				let t162: R<1> = R([vbicq_u32(t158[0], t159[0])]);
				{
					t160 = R([vbslq_u32(t161[0], t1[0], t160[0])]);
				}
				if any(&t162) {
					let t163: R<1>;
					let t164 = bits(&t162);
					if t164.count_ones() <= 2 {
						let t165 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
						let t166 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
						let mut t167 = [0u32; 16];
						let mut t168 = t164;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t165[16 + j] as u64) << 32 | t165[j] as u64) as i64, t166[j]);
							t167[j] = t169;
						}
						t163 = core::mem::transmute::<[u32; 16], R<1>>(t167);
					} else {
						t163 = i7804de745f772c98(l, lid0, t162, x1, x33, x34);
					}
					t160 = R([vbslq_u32(t162[0], t163[0], t160[0])]);
				}
				x43 = t160;
				x46 = t8;
				let t170 = eq64(x32, x9);
				let t171: R<1> = R([vandq_u32(t158[0], t170[0])]);
				if any(&t171) {
					x47 = t1;
					x48 = 0u32;
					let mut t172 = t171;
					loop {
						let t173: R<1> = R([vceqq_u32(x47[0], t1[0])]);
						let t174: R<1> = R([vandq_u32(vdupq_n_u32(if x48 < 6u32 { u32::MAX } else { 0 }), t173[0])]);
						t172 = R([vandq_u32(t172[0], t174[0])]);
						if !any(&t172) { break; }
						let t175: R<2>;
						let t176 = bits(&t172);
						if t176.count_ones() <= 2 {
							let mut t177 = [0u32; 32];
							let mut t178 = t176;
							while t178 != 0 {
								let j = t178.trailing_zeros() as usize;
								t178 &= t178 - 1;
								let t179 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x48));
								let t180: u64 = t179 as u64;
								t177[j] = t180 as u32;
								t177[16 + j] = (t180 >> 32) as u32;
							}
							t175 = core::mem::transmute::<[u32; 32], R<2>>(t177);
						} else {
							let t181 = i33c18fc931fb820f(l, lid0, t172, x1, 7u32.wrapping_add(x48));
							t175 = splat64(t181 as u64);
						}
						let t182 = ne64(t175, splat64(0i64 as u64));
						let t183: R<1> = R([vandq_u32(t172[0], t182[0])]);
						let mut t184: R<1> = t182;
						if any(&t183) {
							let t185: R<2>;
							let t186 = bits(&t183);
							if t186.count_ones() <= 2 {
								let mut t187 = [0u32; 32];
								let mut t188 = t186;
								while t188 != 0 {
									let j = t188.trailing_zeros() as usize;
									t188 &= t188 - 1;
									let t189 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x48));
									let t190: u64 = t189 as u64;
									t187[j] = t190 as u32;
									t187[16 + j] = (t190 >> 32) as u32;
								}
								t185 = core::mem::transmute::<[u32; 32], R<2>>(t187);
							} else {
								let t191 = i33c18fc931fb820f(l, lid0, t183, x1, 7u32.wrapping_add(x48));
								t185 = splat64(t191 as u64);
							}
							let t192 = eq64(t185, x33);
							t184 = R([vbslq_u32(t183[0], t192[0], t184[0])]);
						}
						let t193: R<1> = R([vandq_u32(t172[0], t184[0])]);
						{
							let t194 = splat(x48);
							x47 = R([vbslq_u32(t193[0], t194[0], x47[0])]);
						}
						let t195: R<1> = R([vandq_u32(t172[0], live[0])]);
						let t196 = x48;
						x48 = x48.wrapping_add(1u32);
					}
					let t197: R<1> = R([vceqq_u32(x47[0], t1[0])]);
					let t198: R<1> = R([vandq_u32(t171[0], t197[0])]);
					{
						let t199 = splat(7u32);
						res = R([vbslq_u32(t198[0], t199[0], res[0])]);
						live = R([vbicq_u32(live[0], t198[0])]);
					}
					let t200: R<1> = R([vandq_u32(t171[0], live[0])]);
					if any(&t200) {
						let t201: R<1> = R([vorrq_u32(x37[0], x38[0])]);
						let t202: R<1> = R([vandq_u32(t200[0], t201[0])]);
						{
							res = R([vbslq_u32(t202[0], t104[0], res[0])]);
							live = R([vbicq_u32(live[0], t202[0])]);
						}
						let t203: R<1> = R([vandq_u32(t200[0], live[0])]);
						if any(&t203) {
							x44 = R([vbslq_u32(t203[0], t104[0], x44[0])]);
							x45 = R([vbslq_u32(t203[0], x47[0], x45[0])]);
						}
					}
				}
				let t204: R<1> = R([vbicq_u32(t158[0], t170[0])]);
				if any(&t204) {
					let t205 = eq64(x32, x10);
					let t206: R<1> = R([vandq_u32(t204[0], t205[0])]);
					if any(&t206) {
						let t207: R<1> = R([vmvnq_u32(x35[0])]);
						let t208: R<1> = R([vandq_u32(t207[0], x37[0])]);
						let t209: R<1> = R([vandq_u32(t206[0], t208[0])]);
						{
							res = R([vbslq_u32(t209[0], t47[0], res[0])]);
							live = R([vbicq_u32(live[0], t209[0])]);
						}
						let t210: R<1> = R([vandq_u32(t206[0], live[0])]);
						if any(&t210) {
							let mut t211 = Z1;
							let t212: R<1> = R([vandq_u32(t210[0], x35[0])]);
							let t213: R<1> = R([vbicq_u32(t210[0], x35[0])]);
							{
								t211 = R([vbslq_u32(t212[0], t9[0], t211[0])]);
							}
							{
								t211 = R([vbslq_u32(t213[0], t47[0], t211[0])]);
							}
							x44 = R([vbslq_u32(t210[0], t211[0], x44[0])]);
							let t214: R<1> = R([vceqq_u32(x43[0], t1[0])]);
							let mut t215 = Z1;
							let t216: R<1> = R([vandq_u32(t210[0], t214[0])]);
							let t217: R<1> = R([vbicq_u32(t210[0], t214[0])]);
							{
								let t218 = splat(255u32);
								t215 = R([vbslq_u32(t216[0], t218[0], t215[0])]);
							}
							{
								t215 = R([vbslq_u32(t217[0], x43[0], t215[0])]);
							}
							x45 = R([vbslq_u32(t210[0], t215[0], x45[0])]);
							x46 = R([vbslq_u32(t210[0], t9[0], x46[0])]);
						}
					}
					let t219: R<1> = R([vbicq_u32(t204[0], t205[0])]);
					if any(&t219) {
						let t220: R<1> = R([vandq_u32(x37[0], x25[0])]);
						let t221: R<1> = R([vorrq_u32(x35[0], t220[0])]);
						let mut t222 = Z1;
						let t223: R<1> = R([vandq_u32(t219[0], t221[0])]);
						let t224: R<1> = R([vbicq_u32(t219[0], t221[0])]);
						{
							t222 = R([vbslq_u32(t223[0], t9[0], t222[0])]);
						}
						{
							let mut t225 = Z1;
							let t226: R<1> = R([vandq_u32(t224[0], x37[0])]);
							let t227: R<1> = R([vbicq_u32(t224[0], x37[0])]);
							{
								t225 = R([vbslq_u32(t226[0], t10[0], t225[0])]);
							}
							{
								let t228 = splat(3u32);
								t225 = R([vbslq_u32(t227[0], t228[0], t225[0])]);
							}
							t222 = R([vbslq_u32(t224[0], t225[0], t222[0])]);
						}
						x44 = R([vbslq_u32(t219[0], t222[0], x44[0])]);
						let t229: R<1> = R([vceqq_u32(x43[0], t1[0])]);
						let mut t230 = Z1;
						let t231: R<1> = R([vandq_u32(t219[0], t229[0])]);
						let t232: R<1> = R([vbicq_u32(t219[0], t229[0])]);
						{
							let t233 = splat(255u32);
							t230 = R([vbslq_u32(t231[0], t233[0], t230[0])]);
						}
						{
							t230 = R([vbslq_u32(t232[0], x43[0], t230[0])]);
						}
						x45 = R([vbslq_u32(t219[0], t230[0], x45[0])]);
					}
				}
				let t234: R<1> = R([vandq_u32(t158[0], live[0])]);
				if any(&t234) {
					x49 = t1;
					x50 = splat(255u32);
					let t235: R<1> = R([vceqq_u32(x44[0], t9[0])]);
					let t236: R<1> = R([vceqq_u32(x44[0], t10[0])]);
					let t237: R<1> = R([vorrq_u32(t235[0], t236[0])]);
					let t238: R<1> = R([vandq_u32(t234[0], t237[0])]);
					if any(&t238) {
						let t239: R<1> = R([vceqq_u32(x43[0], t1[0])]);
						let mut t240 = Z1;
						let t241: R<1> = R([vandq_u32(t238[0], t239[0])]);
						let t242: R<1> = R([vbicq_u32(t238[0], t239[0])]);
						{
							t240 = R([vbslq_u32(t241[0], t1[0], t240[0])]);
						}
						if any(&t242) {
							let t243: R<1>;
							let t244 = bits(&t242);
							if t244.count_ones() <= 2 {
								let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x43);
								let mut t246 = [0u32; 16];
								let mut t247 = t244;
								while t247 != 0 {
									let j = t247.trailing_zeros() as usize;
									t247 &= t247 - 1;
									let t248 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t245[j]);
									t246[j] = t248;
								}
								t243 = core::mem::transmute::<[u32; 16], R<1>>(t246);
							} else {
								t243 = i353605ab1b6da8e1(l, lid0, t242, x43);
							}
							t240 = R([vbslq_u32(t242[0], t243[0], t240[0])]);
						}
						x51 = t240;
						x52 = t1;
						let t249: R<1> = R([vcneq_u32(x51[0], t1[0])]);
						let t250: R<1> = R([vandq_u32(t238[0], t249[0])]);
						if any(&t250) {
							x53 = ic410caec45c8c914(l, lid0, t250, x0, x5, x6, x30, x31, x51);
							let t251: R<1> = R([vcneq_u32(x53[0], t1[0])]);
							let t252: R<1> = R([vandq_u32(t250[0], t251[0])]);
							let mut t253: R<1> = t251;
							if any(&t252) {
								let t254 = cat_w(lo(x53), Z1);
								let t255 = ia3b0d74f9fa584b0(l, lid0, t252, x0, x5, t254, &mut x54);
								let t256: R<1> = R([vceqq_u32(t255[0], t9[0])]);
								t253 = R([vbslq_u32(t252[0], t256[0], t253[0])]);
							}
							let t257: R<1> = R([vandq_u32(t250[0], t253[0])]);
							if any(&t257) {
								let t258: R<1>;
								let t259 = bits(&t257);
								if t259.count_ones() <= 2 {
									let t260 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t261 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
									let t262 = core::mem::transmute::<R<2>, [u32; 32]>(x54);
									let mut t263 = [0u32; 16];
									let mut t264 = t259;
									while t264 != 0 {
										let j = t264.trailing_zeros() as usize;
										t264 &= t264 - 1;
										let t265 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t260[j], t261[j], ((t262[16 + j] as u64) << 32 | t262[j] as u64) as i64);
										t263[j] = t265;
									}
									t258 = core::mem::transmute::<[u32; 16], R<1>>(t263);
								} else {
									t258 = ib4ba6d4e10d9f135(l, lid0, t257, x1, x4, x22, x54);
								}
								x55 = t258;
								let t266: R<1> = R([vcneq_u32(x55[0], t1[0])]);
								let t267: R<1> = R([vandq_u32(t257[0], t266[0])]);
								if any(&t267) {
									let t268: R<1> = R([vaddq_u32(x55[0], t9[0])]);
									let t269: R<1> = R([vmulq_u32(t47[0], t268[0])]);
									let t270: R<1> = R([vaddq_u32(x4[0], t269[0])]);
									let t271 = ix_on(t267, t270);
									x56 = ld_u32(x1 as *const u8, t271, 1);
									let t272: R<1>;
									let t273 = bits(&t267);
									if t273.count_ones() <= 2 {
										let t274 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
										let mut t275 = [0u32; 16];
										let mut t276 = t273;
										while t276 != 0 {
											let j = t276.trailing_zeros() as usize;
											t276 &= t276 - 1;
											let t277 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t274[j]);
											t275[j] = t277;
										}
										t272 = core::mem::transmute::<[u32; 16], R<1>>(t275);
									} else {
										t272 = i417e6678c131dda1(l, lid0, t267, x56);
									}
									let t278 = splat(6u32);
									let t279: R<1> = R([vcltq_u32(t272[0], t278[0])]);
									let t280: R<1> = R([vandq_u32(t267[0], t279[0])]);
									let mut t281: R<1> = t279;
									if any(&t280) {
										let t282: R<1>;
										let t283 = bits(&t280);
										if t283.count_ones() <= 2 {
											let t284 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
											let mut t285 = [0u32; 16];
											let mut t286 = t283;
											while t286 != 0 {
												let j = t286.trailing_zeros() as usize;
												t286 &= t286 - 1;
												let t287 = iacc2235152d60125(l, lid0, splat(u32::MAX), t284[j]);
												t285[j] = t287;
											}
											t282 = core::mem::transmute::<[u32; 16], R<1>>(t285);
										} else {
											t282 = i8befe95a94bef25a(l, lid0, t280, x56);
										}
										let t288: R<1>;
										let t289 = bits(&t280);
										if t289.count_ones() <= 2 {
											let t290 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
											let mut t291 = [0u32; 16];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t290[j]);
												t291[j] = t293;
											}
											t288 = core::mem::transmute::<[u32; 16], R<1>>(t291);
										} else {
											t288 = i417e6678c131dda1(l, lid0, t280, x56);
										}
										let t294: R<1>;
										let t295 = bits(&t280);
										if t295.count_ones() <= 2 {
											let t296 = core::mem::transmute::<R<1>, [u32; 16]>(t288);
											let mut t297 = [0u32; 16];
											let mut t298 = t295;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t296[j]);
												t297[j] = t299;
											}
											t294 = core::mem::transmute::<[u32; 16], R<1>>(t297);
										} else {
											t294 = i353605ab1b6da8e1(l, lid0, t280, t288);
										}
										let t300: R<1> = R([vceqq_u32(t282[0], t294[0])]);
										t281 = R([vbslq_u32(t280[0], t300[0], t281[0])]);
									}
									let t301: R<1> = R([vandq_u32(t267[0], t281[0])]);
									{
										x52 = R([vbslq_u32(t301[0], x56[0], x52[0])]);
									}
								}
							}
						}
						let t302: R<1> = R([vcneq_u32(x52[0], t1[0])]);
						let t303: R<1> = R([vandq_u32(t238[0], t302[0])]);
						{
							let t304: R<1>;
							let t305 = bits(&t303);
							if t305.count_ones() <= 2 {
								let t306 = core::mem::transmute::<R<1>, [u32; 16]>(x52);
								let mut t307 = [0u32; 16];
								let mut t308 = t305;
								while t308 != 0 {
									let j = t308.trailing_zeros() as usize;
									t308 &= t308 - 1;
									let t309 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t306[j]);
									t307[j] = t309;
								}
								t304 = core::mem::transmute::<[u32; 16], R<1>>(t307);
							} else {
								t304 = iede3aa064b7dd162(l, lid0, t303, x52);
							}
							x50 = R([vbslq_u32(t303[0], t304[0], x50[0])]);
						}
						let t310: R<1> = R([vbicq_u32(t238[0], t302[0])]);
						{
							let t311 = splat(6u32);
							let t312: R<1> = R([vceqq_u32(x43[0], t311[0])]);
							let t313: R<1> = R([vandq_u32(x8[0], t312[0])]);
							let t314: R<1> = R([vmvnq_u32(t313[0])]);
							let t315: R<1> = R([vorrq_u32(t314[0], x35[0])]);
							let t316: R<1> = R([vandq_u32(t310[0], t315[0])]);
							{
								x49 = R([vbslq_u32(t316[0], x23[0], x49[0])]);
								x50 = R([vbslq_u32(t316[0], x23[0], x50[0])]);
								let t317 = x23;
								x23 = R([vsubq_u32(x23[0], t316[0])]);
							}
						}
					}
					let t318: R<1> = R([vmulq_u32(t47[0], x22[0])]);
					let t319: R<1> = R([vaddq_u32(x4[0], t318[0])]);
					let t320 = words1(t319);
					stj_u32(t234, x44, |j| (x1 as *mut u8).add(t320[j] as usize * 1));
					let t321: R<1> = R([x33[0]]);
					let t322: R<1> = R([vaddq_u32(x22[0], t9[0])]);
					let t323: R<1> = R([vmulq_u32(t47[0], t322[0])]);
					let t324: R<1> = R([vaddq_u32(x4[0], t323[0])]);
					let t325 = words1(t324);
					stj_u32(t234, t321, |j| (x1 as *mut u8).add(t325[j] as usize * 1));
					let t326: R<1> = R([vaddq_u32(x22[0], t10[0])]);
					let t327: R<1> = R([vmulq_u32(t47[0], t326[0])]);
					let t328: R<1> = R([vaddq_u32(x4[0], t327[0])]);
					let t329 = words1(t328);
					stj_u32(t234, x34, |j| (x1 as *mut u8).add(t329[j] as usize * 1));
					let t330: R<1> = R([vshlq_u32(x36[0], vdupq_n_s32((8u32 & 31) as i32))]);
					let t331: R<1> = R([vorrq_u32(x45[0], t330[0])]);
					let t332: R<1> = R([vshlq_u32(x46[0], vdupq_n_s32((16u32 & 31) as i32))]);
					let t333: R<1> = R([vorrq_u32(t331[0], t332[0])]);
					let t334 = splat(3u32);
					let t335: R<1> = R([vaddq_u32(x22[0], t334[0])]);
					let t336: R<1> = R([vmulq_u32(t47[0], t335[0])]);
					let t337: R<1> = R([vaddq_u32(x4[0], t336[0])]);
					let t338 = words1(t337);
					stj_u32(t234, t333, |j| (x1 as *mut u8).add(t338[j] as usize * 1));
					let t339: R<1> = R([x30[0]]);
					let t340: R<1> = R([vaddq_u32(x22[0], t47[0])]);
					let t341: R<1> = R([vmulq_u32(t47[0], t340[0])]);
					let t342: R<1> = R([vaddq_u32(x4[0], t341[0])]);
					let t343 = words1(t342);
					stj_u32(t234, t339, |j| (x1 as *mut u8).add(t343[j] as usize * 1));
					let t344: R<1> = R([x31[0]]);
					let t345: R<1> = R([vaddq_u32(x22[0], t104[0])]);
					let t346: R<1> = R([vmulq_u32(t47[0], t345[0])]);
					let t347: R<1> = R([vaddq_u32(x4[0], t346[0])]);
					let t348 = words1(t347);
					stj_u32(t234, t344, |j| (x1 as *mut u8).add(t348[j] as usize * 1));
					let t349 = splat(6u32);
					let t350: R<1> = R([vaddq_u32(x22[0], t349[0])]);
					let t351: R<1> = R([vmulq_u32(t47[0], t350[0])]);
					let t352: R<1> = R([vaddq_u32(x4[0], t351[0])]);
					let t353 = words1(t352);
					stj_u32(t234, x49, |j| (x1 as *mut u8).add(t353[j] as usize * 1));
					x57 = t8;
					x58 = 0u32;
					let mut t354 = t234;
					loop {
						let t355 = splat(x58);
						let t356: R<1> = R([vcltq_u32(t355[0], x34[0])]);
						t354 = R([vandq_u32(t354[0], t356[0])]);
						if !any(&t354) { break; }
						let t357 = splat(x58);
						x59 = ic410caec45c8c914(l, lid0, t354, x0, x5, x6, x30, x31, t357);
						let t358 = cat_w(lo(x59), Z1);
						x61 = ia3b0d74f9fa584b0(l, lid0, t354, x0, x5, t358, &mut x60);
						x62 = t8;
						let t359: R<1> = R([vaddq_u32(x22[0], t51[0])]);
						let t360 = splat(4u32.wrapping_mul(x58));
						x63 = R([vaddq_u32(t359[0], t360[0])]);
						let t361: R<1> = R([vmulq_u32(t47[0], x63[0])]);
						let t362: R<1> = R([vaddq_u32(x4[0], t361[0])]);
						let t363 = words1(t362);
						stj_u32(t354, t8, |j| (x1 as *mut u8).add(t363[j] as usize * 1));
						let t364: R<1> = R([vceqq_u32(x61[0], t9[0])]);
						let t365: R<1> = R([vandq_u32(t354[0], t364[0])]);
						if any(&t365) {
							let t366: R<1>;
							let t367 = bits(&t365);
							if t367.count_ones() <= 2 {
								let t368 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t369 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
								let t370 = core::mem::transmute::<R<2>, [u32; 32]>(x60);
								let mut t371 = [0u32; 16];
								let mut t372 = t367;
								while t372 != 0 {
									let j = t372.trailing_zeros() as usize;
									t372 &= t372 - 1;
									let t373 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t368[j], t369[j], ((t370[16 + j] as u64) << 32 | t370[j] as u64) as i64);
									t371[j] = t373;
								}
								t366 = core::mem::transmute::<[u32; 16], R<1>>(t371);
							} else {
								t366 = ib4ba6d4e10d9f135(l, lid0, t365, x1, x4, x63, x60);
							}
							x64 = t366;
							let t374: R<1> = R([vcneq_u32(x64[0], t1[0])]);
							let t375: R<1> = R([vcgeq_u32(x64[0], x22[0])]);
							let t376: R<1> = R([vandq_u32(t374[0], t375[0])]);
							let t377: R<1> = R([vandq_u32(t365[0], t376[0])]);
							if any(&t377) {
								x61 = R([vbslq_u32(t377[0], t334[0], x61[0])]);
								let t378: R<1> = R([vaddq_u32(x64[0], t9[0])]);
								let t379: R<1> = R([vmulq_u32(t47[0], t378[0])]);
								let t380: R<1> = R([vaddq_u32(x4[0], t379[0])]);
								let t381 = ix_on(t377, t380);
								let t382 = ld_u32(x1 as *const u8, t381, 1);
								x62 = R([vbslq_u32(t377[0], t382[0], x62[0])]);
							}
							let t383: R<1> = R([vbicq_u32(t365[0], t376[0])]);
							if any(&t383) {
								let t384: R<1> = R([vcneq_u32(x64[0], t1[0])]);
								let t385: R<1> = R([vandq_u32(t383[0], t384[0])]);
								if any(&t385) {
									x61 = R([vbslq_u32(t385[0], t10[0], x61[0])]);
									let t386: R<1> = R([vaddq_u32(x64[0], t9[0])]);
									let t387: R<1> = R([vmulq_u32(t47[0], t386[0])]);
									let t388: R<1> = R([vaddq_u32(x4[0], t387[0])]);
									let t389 = ix_on(t385, t388);
									let t390 = ld_u32(x1 as *const u8, t389, 1);
									x62 = R([vbslq_u32(t385[0], t390[0], x62[0])]);
								}
								let t391: R<1> = R([vbicq_u32(t383[0], t384[0])]);
								{
									let t392: R<1> = R([vcneq_u32(x43[0], t1[0])]);
									let t393: R<1> = R([vandq_u32(x8[0], t392[0])]);
									let t394 = splat(if x58 == 0u32 { u32::MAX } else { 0 });
									let t395: R<1> = R([vandq_u32(t393[0], t394[0])]);
									let t396: R<1> = R([vandq_u32(t391[0], t395[0])]);
									{
										let t397: R<1>;
										let t398 = bits(&t396);
										if t398.count_ones() <= 2 {
											let mut t399 = [0u32; 16];
											let mut t400 = t398;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												let t401 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
												t399[j] = t401;
											}
											t397 = core::mem::transmute::<[u32; 16], R<1>>(t399);
										} else {
											let t402 = ia74b283322bfa4b0(l, lid0, t396, 255u32, 255u32, 0u32);
											t397 = splat(t402);
										}
										x62 = R([vbslq_u32(t396[0], t397[0], x62[0])]);
									}
									let t403: R<1> = R([vbicq_u32(t391[0], t395[0])]);
									{
										let t404: R<1> = R([vceqq_u32(x43[0], t1[0])]);
										let mut t405 = Z1;
										let t406: R<1> = R([vandq_u32(t403[0], t404[0])]);
										let t407: R<1> = R([vbicq_u32(t403[0], t404[0])]);
										{
											let t408 = splat(254u32);
											t405 = R([vbslq_u32(t406[0], t408[0], t405[0])]);
										}
										{
											t405 = R([vbslq_u32(t407[0], x43[0], t405[0])]);
										}
										let t409: R<1>;
										let t410 = bits(&t403);
										if t410.count_ones() <= 2 {
											let t411 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
											let t412 = core::mem::transmute::<R<1>, [u32; 16]>(t405);
											let mut t413 = [0u32; 16];
											let mut t414 = t410;
											while t414 != 0 {
												let j = t414.trailing_zeros() as usize;
												t414 &= t414 - 1;
												let t415 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t411[j], t412[j], x58);
												t413[j] = t415;
											}
											t409 = core::mem::transmute::<[u32; 16], R<1>>(t413);
										} else {
											t409 = i0ccbb6aa19eaf48c(l, lid0, t403, x50, t405, x58);
										}
										x62 = R([vbslq_u32(t403[0], t409[0], x62[0])]);
									}
								}
							}
						}
						let t416: R<1> = R([vceqq_u32(x61[0], t10[0])]);
						let t417: R<1> = R([vceqq_u32(x61[0], t47[0])]);
						let t418: R<1> = R([vorrq_u32(t416[0], t417[0])]);
						let t419: R<1> = R([vceqq_u32(x61[0], t104[0])]);
						let t420: R<1> = R([vorrq_u32(t418[0], t419[0])]);
						let t421: R<1> = R([vandq_u32(t354[0], t420[0])]);
						{
							let t422 = splat(1u32.wrapping_shl(x58 as u32));
							let t423: R<1> = R([vorrq_u32(x57[0], t422[0])]);
							x57 = R([vbslq_u32(t421[0], t423[0], x57[0])]);
						}
						let t424: R<1> = R([vmulq_u32(t47[0], x63[0])]);
						let t425: R<1> = R([vaddq_u32(x4[0], t424[0])]);
						let t426 = words1(t425);
						stj_u32(t354, x61, |j| (x1 as *mut u8).add(t426[j] as usize * 1));
						let t427: R<1> = R([vaddq_u32(x63[0], t9[0])]);
						let t428: R<1> = R([vmulq_u32(t47[0], t427[0])]);
						let t429: R<1> = R([vaddq_u32(x4[0], t428[0])]);
						let t430 = words1(t429);
						stj_u32(t354, x62, |j| (x1 as *mut u8).add(t430[j] as usize * 1));
						let t431: R<1> = R([x60[0]]);
						let t432: R<1> = R([vaddq_u32(x63[0], t10[0])]);
						let t433: R<1> = R([vmulq_u32(t47[0], t432[0])]);
						let t434: R<1> = R([vaddq_u32(x4[0], t433[0])]);
						let t435 = words1(t434);
						stj_u32(t354, t431, |j| (x1 as *mut u8).add(t435[j] as usize * 1));
						let t436 = shr64(x60, 32u64 as u32);
						let t437: R<1> = R([t436[0]]);
						let t438: R<1> = R([vaddq_u32(x63[0], t334[0])]);
						let t439: R<1> = R([vmulq_u32(t47[0], t438[0])]);
						let t440: R<1> = R([vaddq_u32(x4[0], t439[0])]);
						let t441 = words1(t440);
						stj_u32(t354, t437, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
						let t442: R<1> = R([vandq_u32(t354[0], live[0])]);
						let t443 = x58;
						x58 = x58.wrapping_add(1u32);
					}
					let t444 = splat(7u32);
					let t445: R<1> = R([vaddq_u32(x22[0], t444[0])]);
					let t446: R<1> = R([vmulq_u32(t47[0], t445[0])]);
					let t447: R<1> = R([vaddq_u32(x4[0], t446[0])]);
					let t448 = words1(t447);
					stj_u32(t234, x57, |j| (x1 as *mut u8).add(t448[j] as usize * 1));
					let t449: R<1> = R([vmulq_u32(t47[0], x34[0])]);
					let t450: R<1> = R([vaddq_u32(t51[0], t449[0])]);
					let t451: R<1> = R([vaddq_u32(x22[0], t450[0])]);
					x22 = R([vbslq_u32(t234[0], t451[0], x22[0])]);
					let t452 = ne64(x32, x9);
					let t453: R<1> = R([vandq_u32(t234[0], t452[0])]);
					{
						let t454 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x25 = R([vbslq_u32(t453[0], t454[0], x25[0])]);
					}
				}
			}
			let t455: R<1> = R([vandq_u32(t86[0], live[0])]);
			let t456 = x28;
			x28 = x28.wrapping_add(1u32);
			t86 = R([vandq_u32(t86[0], live[0])]);
		}
		if any(&live) {
			let t457: R<1> = R([vmulq_u32(t47[0], x22[0])]);
			let t458: R<1> = R([vaddq_u32(x4[0], t457[0])]);
			let t459 = splat(6u32);
			let t460 = words1(t458);
			stj_u32(live, t459, |j| (x1 as *mut u8).add(t460[j] as usize * 1));
			let t461: R<1> = R([x7[0]]);
			let t462: R<1> = R([vaddq_u32(x22[0], t9[0])]);
			let t463: R<1> = R([vmulq_u32(t47[0], t462[0])]);
			let t464: R<1> = R([vaddq_u32(x4[0], t463[0])]);
			let t465 = words1(t464);
			stj_u32(live, t461, |j| (x1 as *mut u8).add(t465[j] as usize * 1));
			let t466: R<1> = R([vaddq_u32(x22[0], t10[0])]);
			let t467: R<1> = R([vmulq_u32(t47[0], t466[0])]);
			let t468: R<1> = R([vaddq_u32(x4[0], t467[0])]);
			let t469 = words1(t468);
			stj_u32(live, x21, |j| (x1 as *mut u8).add(t469[j] as usize * 1));
			let t470 = splat(3u32);
			let t471: R<1> = R([vaddq_u32(x22[0], t470[0])]);
			let t472: R<1> = R([vmulq_u32(t47[0], t471[0])]);
			let t473: R<1> = R([vaddq_u32(x4[0], t472[0])]);
			let t474 = splat(255u32);
			let t475 = words1(t473);
			stj_u32(live, t474, |j| (x1 as *mut u8).add(t475[j] as usize * 1));
			let t476: R<1> = R([vaddq_u32(x22[0], t47[0])]);
			let t477: R<1> = R([vmulq_u32(t47[0], t476[0])]);
			let t478: R<1> = R([vaddq_u32(x4[0], t477[0])]);
			let t479 = words1(t478);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t479[j] as usize * 1));
			let t480 = splat(5u32);
			let t481: R<1> = R([vaddq_u32(x22[0], t480[0])]);
			let t482: R<1> = R([vmulq_u32(t47[0], t481[0])]);
			let t483: R<1> = R([vaddq_u32(x4[0], t482[0])]);
			let t484 = words1(t483);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t484[j] as usize * 1));
			let t485: R<1> = R([vaddq_u32(x22[0], t459[0])]);
			let t486: R<1> = R([vmulq_u32(t47[0], t485[0])]);
			let t487: R<1> = R([vaddq_u32(x4[0], t486[0])]);
			let t488 = words1(t487);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t488[j] as usize * 1));
			x65 = t8;
			x66 = 0u32;
			let mut t489 = live;
			loop {
				let t490 = splat(x66);
				let t491: R<1> = R([vcltq_u32(t490[0], x21[0])]);
				t489 = R([vandq_u32(t489[0], t491[0])]);
				if !any(&t489) { break; }
				let t492 = splat64(((-1i32) as i64) as u64);
				let t493 = splat64(((-1i32) as i64) as u64);
				let t494 = splat(x66);
				x67 = ic410caec45c8c914(l, lid0, t489, x0, x5, x6, t492, t493, t494);
				let t495: R<1> = R([vceqq_u32(x67[0], t1[0])]);
				let t496: R<1> = R([vandq_u32(t489[0], t495[0])]);
				{
					res = R([vbslq_u32(t496[0], t51[0], res[0])]);
					live = R([vbicq_u32(live[0], t496[0])]);
				}
				let t497: R<1> = R([vandq_u32(t489[0], live[0])]);
				if any(&t497) {
					let t498 = cat_w(lo(x67), Z1);
					x69 = ia3b0d74f9fa584b0(l, lid0, t497, x0, x5, t498, &mut x68);
					x70 = t8;
					let t499: R<1> = R([vaddq_u32(x22[0], t51[0])]);
					let t500 = splat(4u32.wrapping_mul(x66));
					x71 = R([vaddq_u32(t499[0], t500[0])]);
					let t501: R<1> = R([vceqq_u32(x69[0], t9[0])]);
					let t502: R<1> = R([vandq_u32(t497[0], t501[0])]);
					if any(&t502) {
						let t503: R<1>;
						let t504 = bits(&t502);
						if t504.count_ones() <= 2 {
							let t505 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t506 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
							let t507 = core::mem::transmute::<R<2>, [u32; 32]>(x68);
							let mut t508 = [0u32; 16];
							let mut t509 = t504;
							while t509 != 0 {
								let j = t509.trailing_zeros() as usize;
								t509 &= t509 - 1;
								let t510 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t505[j], t506[j], ((t507[16 + j] as u64) << 32 | t507[j] as u64) as i64);
								t508[j] = t510;
							}
							t503 = core::mem::transmute::<[u32; 16], R<1>>(t508);
						} else {
							t503 = ib4ba6d4e10d9f135(l, lid0, t502, x1, x4, x22, x68);
						}
						x72 = t503;
						let t511: R<1> = R([vceqq_u32(x72[0], t1[0])]);
						let t512: R<1> = R([vandq_u32(t502[0], t511[0])]);
						{
							res = R([vbslq_u32(t512[0], t459[0], res[0])]);
							live = R([vbicq_u32(live[0], t512[0])]);
						}
						let t513: R<1> = R([vandq_u32(t502[0], live[0])]);
						if any(&t513) {
							x69 = R([vbslq_u32(t513[0], t10[0], x69[0])]);
							let t514: R<1> = R([vaddq_u32(x72[0], t9[0])]);
							let t515: R<1> = R([vmulq_u32(t47[0], t514[0])]);
							let t516: R<1> = R([vaddq_u32(x4[0], t515[0])]);
							let t517 = ix_on(t513, t516);
							let t518 = ld_u32(x1 as *const u8, t517, 1);
							x70 = R([vbslq_u32(t513[0], t518[0], x70[0])]);
						}
					}
					let t519: R<1> = R([vbicq_u32(t497[0], t501[0])]);
					if any(&t519) {
						let t520: R<1> = R([vceqq_u32(x69[0], t459[0])]);
						let t521: R<1> = R([vandq_u32(t519[0], t520[0])]);
						{
							res = R([vbslq_u32(t521[0], t459[0], res[0])]);
							live = R([vbicq_u32(live[0], t521[0])]);
						}
						let t522: R<1> = R([vbicq_u32(t519[0], t520[0])]);
						if any(&t522) {
							let t523: R<1> = R([vceqq_u32(x69[0], t8[0])]);
							let t524: R<1> = R([vandq_u32(t522[0], t523[0])]);
							{
								res = R([vbslq_u32(t524[0], t51[0], res[0])]);
								live = R([vbicq_u32(live[0], t524[0])]);
							}
						}
					}
					let t525: R<1> = R([vandq_u32(t497[0], live[0])]);
					if any(&t525) {
						let t526 = splat(1u32.wrapping_shl(x66 as u32));
						let t527: R<1> = R([vorrq_u32(x65[0], t526[0])]);
						x65 = R([vbslq_u32(t525[0], t527[0], x65[0])]);
						let t528: R<1> = R([vmulq_u32(t47[0], x71[0])]);
						let t529: R<1> = R([vaddq_u32(x4[0], t528[0])]);
						let t530 = words1(t529);
						stj_u32(t525, x69, |j| (x1 as *mut u8).add(t530[j] as usize * 1));
						let t531: R<1> = R([vaddq_u32(x71[0], t9[0])]);
						let t532: R<1> = R([vmulq_u32(t47[0], t531[0])]);
						let t533: R<1> = R([vaddq_u32(x4[0], t532[0])]);
						let t534 = words1(t533);
						stj_u32(t525, x70, |j| (x1 as *mut u8).add(t534[j] as usize * 1));
						let t535: R<1> = R([x68[0]]);
						let t536: R<1> = R([vaddq_u32(x71[0], t10[0])]);
						let t537: R<1> = R([vmulq_u32(t47[0], t536[0])]);
						let t538: R<1> = R([vaddq_u32(x4[0], t537[0])]);
						let t539 = words1(t538);
						stj_u32(t525, t535, |j| (x1 as *mut u8).add(t539[j] as usize * 1));
						let t540 = shr64(x68, 32u64 as u32);
						let t541: R<1> = R([t540[0]]);
						let t542: R<1> = R([vaddq_u32(x71[0], t470[0])]);
						let t543: R<1> = R([vmulq_u32(t47[0], t542[0])]);
						let t544: R<1> = R([vaddq_u32(x4[0], t543[0])]);
						let t545 = words1(t544);
						stj_u32(t525, t541, |j| (x1 as *mut u8).add(t545[j] as usize * 1));
					}
				}
				let t546: R<1> = R([vandq_u32(t489[0], live[0])]);
				let t547 = x66;
				x66 = x66.wrapping_add(1u32);
				t489 = R([vandq_u32(t489[0], live[0])]);
			}
			if any(&live) {
				let t548 = splat(7u32);
				let t549: R<1> = R([vaddq_u32(x22[0], t548[0])]);
				let t550: R<1> = R([vmulq_u32(t47[0], t549[0])]);
				let t551: R<1> = R([vaddq_u32(x4[0], t550[0])]);
				let t552 = words1(t551);
				stj_u32(live, x65, |j| (x1 as *mut u8).add(t552[j] as usize * 1));
				let t553: R<1> = R([vaddq_u32(x4[0], t70[0])]);
				let t554 = words1(t553);
				stj_u32(live, x23, |j| (x1 as *mut u8).add(t554[j] as usize * 1));
				res = R([vbslq_u32(live[0], t8[0], res[0])]);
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

/// `rr_sym_value`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40f955b307b7a8d6(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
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

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41ddf852e0570cd4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i43c26d38fba320c6(l, lid0, live, x0, x1);
	}
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i420a7843375c0dc1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 184] {
	let mut x2 = [0u8; 184];
	let mut live = k;
	let mut res: [u8; 184] = [0u8; 184];
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(4294967295u32);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 184]).read_unaligned();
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

/// `cache_open_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i428947b4fed15781(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie8b9bdb68e9147d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8b9bdb68e9147d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

