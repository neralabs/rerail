//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xfits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5055d37a0e0748f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 112);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x5);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat(x5);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x6 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 112);
		let t22: R<1> = R([x6[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 112);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 112);
			let t32 = splat(x5);
			let t33 = i63bb7d88164dfb91(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 112);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 112);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 112);
			let t40 = splat(4u32);
			let t41: R<1> = R([vaddq_u32(x6[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t39 + cat_w(t42, Z1);
			let t44 = lda_u32(t43, t27);
			let t45: R<1> = R([vshlq_u32(t44[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t46 = splat(255u32);
			let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
			let t48 = i63bb7d88164dfb91(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50: R<1> = R([vandq_u32(t27[0], t49[0])]);
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		let t52: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t52) {
			let t53: R<1>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t56 = [0u32; 8];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i85d4cfe69b256139(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t55[j], x5);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
				}
				t53 = core::mem::transmute::<[u32; 8], R<1>>(t56);
			} else {
				t53 = id069bb596a1c75fb(l, lid0, t52, x0b, x0i, x1, x5);
			}
			let t59: R<1> = R([vandq_u32(t52[0], t53[0])]);
			let mut t60: R<1> = t53;
			if any(&t59) {
				let t61 = ix_on(t59, t1);
				let t62 = ld_u64(x0b as *const u8, t61, 112);
				let t63 = ix_on(t59, t1);
				let t64 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t63, 112);
				let t65 = splat(x5);
				let t66 = i63bb7d88164dfb91(l, lid0, t59, t62, t64, x2, x3, x4, t65);
				let t67 = ic734de71056dc5b3(l, lid0, t59, x0b, x0i, x1, x5);
				let t68 = ne64(t66, t67);
				t60 = R([vbslq_u32(t59[0], t68[0], t60[0])]);
			}
			let t69: R<1> = R([vandq_u32(t52[0], t60[0])]);
			{
				let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t69[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], t69[0])]);
			}
		}
		let t71: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t72 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t73[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id54357cdfcf8d192(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = if247f00e12432f3f(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id551aee7ca9441a6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	res = i7e35253d2e06e481(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5600cd83245ccad(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8acf57bc1134448a(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `rl_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5731f759ce68c43(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(4294967295u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<1>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				t5 = i7565f67111ae4a23(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12: R<1> = R([vcltq_u32(t11[0], t5[0])]);
			t4 = R([vandq_u32(t4[0], t12[0])]);
			if !any(&t4) { break; }
			let t13: R<1>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t16 = [0u32; 8];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
			} else {
				let t19 = splat(x2);
				t13 = i5fc9e3d704c246fd(l, lid0, t4, x0, t19, 0u32);
			}
			let t20: R<1> = R([vceqq_u32(t13[0], x1[0])]);
			let t21: R<1> = R([vandq_u32(t4[0], t20[0])]);
			{
				let t22 = splat(x2);
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `layer_entries`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58af15ebada9a13(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `parts_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58c46b49e6c4cec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t5 = (8u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `choice_const`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5b56aa1e377c4f9(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64) -> [u8; 64] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: i64 = 0;
	let mut x2_32: i64 = 0;
	let mut x2_40: i64 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2_0 = 0u32;
	x2_4 = 0u32;
	x2_8 = 0u32;
	x2_12 = 0u32;
	x2_16 = x0;
	x2_24 = x1;
	x2_32 = 0i64;
	x2_40 = 0i64;
	x2_48 = 1u64;
	x2_56 = 0u64;
	let mut t0 = [0u8; 64];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut i64).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(32) as *mut i64).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(40) as *mut i64).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t0.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t0.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `ch_stratum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5d36c007492e1e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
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
	x2 = icd92f255d937ba05(l, lid0, live, a1, a0, 0u32, x1);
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

/// `ix_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5ea74a56baa53b1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 312]; 8] {
	let mut x2 = [[0u8; 312]; 8];
	let mut live = k;
	let mut res: [[u8; 312]; 8] = [[0u8; 312]; 8];
	if !any(&live) { return res; }
	let t0 = i0dde794b64ee3e35(l, lid0, live, x0b, x0i);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 216); } }
	let t2 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *mut u8).add(t5[j] as usize * 312));
	let t6 = i7f67053ae8df059c(l, lid0, live, x0b, x0i, x1);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t7[j] != 0 { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 80); } }
	let t8 = i8fe1953b96dea81d(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize), 0u32);
	let t9 = words1(t4);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *mut u8).add(t9[j] as usize * 312));
	let t10 = ix_on(live, t4);
	let t11 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *const u8, t10, 312);
	let t12 = splat(8u32);
	let t13: R<1> = R([vaddq_u32(t11[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x1 as *const u8, t14, 1);
	let t16 = words1(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(224u64 as usize) as *mut u8).add(t16[j] as usize * 312));
	let t17 = splat(1u32);
	let t18 = words1(t4);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t18[j] as usize * 312));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t4);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t20, 312);
		let t22 = ix_on(t19, t4);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *const u8, t22, 312);
		let t24: R<1> = R([vcltq_u32(t21[0], t23[0])]);
		t19 = R([vandq_u32(t19[0], t24[0])]);
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t4);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t25, 312);
		let t27 = splat(2u32);
		let t28: R<1> = R([vmulq_u32(t26[0], t27[0])]);
		let t29 = words1(t4);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t29[j] as usize * 312));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *const [u8; 312]).read_unaligned(); } }
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5fca817e27ac488(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = ibec2856a1e328437(l, lid0, live, x0, x1, 40u32);
	let t1: R<1> = R([vmulq_u32(x3[0], t0[0])]);
	let t2 = ib498fee022009f6d(l, lid0, live, x0, x1, 0u32);
	x4 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ibec2856a1e328437(l, lid0, live, x0, x1, 4u32);
	let t4: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	let t6 = splat(1024u32);
	x5 = idac1e0f63776b4cc(l, lid0, live, t5, t6);
	let t7 = ib498fee022009f6d(l, lid0, live, x0, x1, x2);
	let t8: R<1> = R([vmulq_u32(x5[0], t7[0])]);
	res = R([vaddq_u32(x4[0], t8[0])]);
	return res;
}

/// `plan_order_patterns_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5fcf8ed9112f9b0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id60255e2188474b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = i40fa696889852631(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t13[0], t14[0], x8[0])]);
		let t15: R<1> = R([vcneq_u32(t14[0], t0[0])]);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vcneq_u32(x8[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		t13 = R([vandq_u32(t13[0], t18[0])]);
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21: R<1> = R([vcltq_u32(t20[0], x8[0])]);
			t19 = R([vandq_u32(t19[0], t21[0])]);
			if !any(&t19) { break; }
			let t22: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t23 = splat(x3);
			let t24: R<1> = R([vaddq_u32(t23[0], x4[0])]);
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t28 = splat(255u32);
			let t29: R<1> = R([vandq_u32(t27[0], t28[0])]);
			let t30: R<1> = R([vcneq_u32(t26[0], t29[0])]);
			let t31: R<1> = R([vorrq_u32(t22[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t19[0], t31[0])]);
			{
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t32[0], t33[0], res[0])]);
				live = R([vbicq_u32(live[0], t32[0])]);
			}
			let t34: R<1> = R([vandq_u32(t19[0], live[0])]);
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t34[0])]);
			t19 = R([vandq_u32(t19[0], live[0])]);
		}
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t37: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t38: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t39: R<1> = R([vandq_u32(t37[0], t38[0])]);
		res = R([vbslq_u32(live[0], t39[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kept_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6736421695a755d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i1b10311cb0d47a03(l, lid0, live, t0, t1, x2, x4);
	x12 = Z1;
	x13 = iefd3aa7c79041492(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x13[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = i7e300b3693a53b33(l, lid0, t3, arg0, x1, x13);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t3[0], t8[0])]);
		if any(&t9) {
			t6 = R([vorrq_u32(t6[0], t9[0])]);
		}
		let t10: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t10) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t11: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t12 = splat64(arg0 as usize as u64);
					let t13 = splat(x14);
					let t14 = iec7d8b25d6ee4b51(l, lid0, t10, t12, t1, x13, t13);
					let t15 = bits(&t10);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
						let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t16[j], x14, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64);
						}
					} else {
						let t19 = splat64(x6 as usize as u64);
						let t20 = splat(x14);
						ib268247b768f5e80(l, lid0, t10, t19, t11, t20, t14);
					}
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t23 = splat64(x6 as usize as u64);
				i7180a5603ce6cfe3(l, lid0, t10, t23, t22, x5);
			}
			let t24 = splat(x10);
			let t25: R<1> = R([vceqq_u32(x5[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t25[0])]);
			let t27: R<1> = R([vandq_u32(t26[0], t10[0])]);
			if any(&t27) {
				let t28: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t29 = bits(&t10);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
					let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t30[j], ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t10, x8, t28, x4);
				}
			}
			let t33 = x12;
			x12 = R([vsubq_u32(x12[0], t10[0])]);
		}
		let t34: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t35 = iefd3aa7c79041492(l, lid0, t34, t2.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t34[0], t35[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `wv_match_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id67bac8229ae6200(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: u32, x5: R<1>) -> R<1> {
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	x6 = ia6edcf8b6f2f322f(l, lid0, live, x0, x1, x2, x3, x4, x5);
	x7 = R([x6[0]]);
	let t0 = shr64(x6, 32u64 as u32);
	x8 = R([t0[0]]);
	x9 = Z1;
	let t1 = splat(1u32);
	let t2: R<1> = R([vceqq_u32(x8[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t1[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = splat(3u32);
		let t5: R<1> = R([vceqq_u32(x8[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t10 = [0u32; 8];
				let mut t11 = t8;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = ia4c1d4f3cd918378(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
					t10[j] = t12;
				}
				t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
			} else {
				t7 = i0b2a266bb5bf8137(l, lid0, t6, x1);
			}
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t13 = splat(2u32);
			let t14: R<1> = R([vceqq_u32(x8[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16: R<1>;
				let t17 = bits(&t15);
				if t17.count_ones() <= 2 {
					let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t20 = [0u32; 8];
					let mut t21 = t17;
					while t21 != 0 {
						let j = t21.trailing_zeros() as usize;
						t21 &= t21 - 1;
						let t22 = i4340704f39043bdc(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
						t20[j] = vgetq_lane_u32::<0>(t22[0]);
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
				} else {
					t16 = i2089b3824962714d(l, lid0, t15, x1, x7);
				}
				x10 = t16;
				let mut t23 = t15;
				loop {
					let t24 = splat(4294967295u32);
					let t25: R<1> = R([vcneq_u32(x10[0], t24[0])]);
					t23 = R([vandq_u32(t23[0], t25[0])]);
					if !any(&t23) { break; }
					let t26 = x9;
					x9 = R([vsubq_u32(x9[0], t23[0])]);
					let t27: R<1> = R([vandq_u32(t23[0], live[0])]);
					let t28: R<1>;
					let t29 = bits(&t27);
					if t29.count_ones() <= 2 {
						let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
						let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let mut t33 = [0u32; 8];
						let mut t34 = t29;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i8ebc453f0db6e1bb(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], t32[j]);
							t33[j] = vgetq_lane_u32::<0>(t35[0]);
						}
						t28 = core::mem::transmute::<[u32; 8], R<1>>(t33);
					} else {
						t28 = i3ebe48fc856acef7(l, lid0, t27, x1, x7, x10);
					}
					x10 = t28;
				}
			}
			res = R([vbslq_u32(live[0], x9[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `cache_index_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6889acb74cad66e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x5: [R<1>; 4] = [Z1; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = iedeb92724043aa38(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = R([vbslq_u32(live[0], t2[0], x5[t1][0])]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i80d297bd6c8e7a1c(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t5[0], t6[0])]);
	loop {
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], x7[0])]);
		let t9 = splat(x3);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = R([vandq_u32(t17[0], t18[0])]);
	}
	let t19 = splat(4u32);
	let t20: R<1> = R([vmulq_u32(t19[0], x7[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(t21[0], t20[0])]);
	let t23 = splat(x1);
	let t24 = words1(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `sk_ranks_made`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id69a61805849c379(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = i2f6b5b8a9d68cfaf(l, lid0, live, x0, x1);
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(t0);
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `kill_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c3322b79c14b0c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = t2 + cat_w(t8, Z1);
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14: R<1> = R([vmulq_u32(t5[0], x2[0])]);
	let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([t15[0]]);
	let t17 = t11 + cat_w(t16, Z1);
	x4 = lda_u32(t17, live);
	let t18: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25: R<1> = R([vmulq_u32(t5[0], x1[0])]);
		let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = t22 + cat_w(t27, Z1);
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33: R<1> = R([vmulq_u32(t5[0], x2[0])]);
		let t34: R<1> = R([vaddq_u32(t32[0], t33[0])]);
		let t35: R<1> = R([t34[0]]);
		let t36 = t30 + cat_w(t35, Z1);
		x6 = lda_u32(t36, live);
		let t37: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			let t39: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t38[0], t39[0], res[0])]);
			live = R([vbicq_u32(live[0], t38[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c7537b43f1adf2(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 33], x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i669f04acb94da896(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i3b28f919f8db2f9d(l, lid0, live, &mut (*x0), x1);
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
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..8 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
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

/// `house_places`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6cb6480bc2e3961(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg0: *const u8, x2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = t0.wrapping_add((x2 as *const u64).read_unaligned() as usize);
	return res;
}

/// `fx_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6d9d7f177de3d35(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = splat(4u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `wave_seed_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6ed5cdb6623b172(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ch_fn_entries`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7184a3855003e1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let [mut x2, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = ifd3afb788f5e3f41(l, lid0, live, t0, x1, t1);
	let t3: R<1> = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t4 = splat(255u32);
	x2 = R([vandq_u32(t3[0], t4[0])]);
	x3 = 1u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t5 = splat64(x0 as usize as u64);
		let t6 = splat(1u32.wrapping_add(x3));
		x4 = ifd3afb788f5e3f41(l, lid0, live, t5, x1, t6);
		let t7 = Z1;
		let t8: R<1> = R([vcneq_u32(x4[0], t7[0])]);
		let t9: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
		let t10 = splat(15u32);
		let t11: R<1> = R([vandq_u32(t9[0], t10[0])]);
		let t12: R<1> = R([vcgtq_u32(t11[0], x2[0])]);
		let t13: R<1> = R([vandq_u32(t8[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			let t15: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t16: R<1> = R([vandq_u32(t15[0], t10[0])]);
			x2 = R([vbslq_u32(t14[0], t16[0], x2[0])]);
		}
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = R([vaddq_u32(x2[0], t1[0])]);
	return res;
}

/// `clif_f16_size`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7315d13f6bff8b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = ib6bcd47123af6601(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `gone_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id736f5b3d36abc98(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1>;
	if ((x5) != (0u32)) {
		t0 = iafc50be540692ada(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i38082426ed09e3d7(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `enc_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7694b18c1ef7a03(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) -> [u8; 192] {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 192];
	let mut live = k;
	let mut res: [u8; 192] = [0u8; 192];
	if !any(&live) { return res; }
	let t0 = ide03f4a4ce2de1df(l, lid0, live, x0, x2);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	if any(&live) { core::ptr::copy(x3, (x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u8, 104); }
	let t1 = ied48224a11c59d7f(l, lid0, live, a0, 32u32, a1, a2);
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(t1);
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 192]).read_unaligned();
	return res;
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id784ef1eaf21fd18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: *const u8) -> R<1> {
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
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i811c2976aac694ba(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				t14 = i5fdcc3a4e723e22d(l, lid0, t13, x0, x7, x1, x2, x3);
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

/// `replace_rows_replace_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id794cb7958a00c47(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i51499d663f91626f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i51499d663f91626f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7d7f69100d8cba3(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wv_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7e2924bb77e2250(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (((x0.wrapping_add(((x5) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
		t0 = i5198fa1aac9d4476(l, lid0, live, x0, x1, x2, x3, x4, (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t1 = idc02e0ed499a2234(l, lid0, live, x0, x5);
		t0 = splat64(t1 as u64);
	}
	res = t0;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7f62e59ff03d75f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i4f183bad7316eb74(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = i18c01426f65d8c2e(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = i8aaa473b7933782c(l, lid0, t4, t6, t7, x3, t8);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t3[r])));
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = ic3ca8016af313954(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `rr_sym_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ff4ee21ded30b0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = ie94bf0d23aeb4259(l, lid0, live, x0, x1);
	let t3 = t1 + t2;
	res = lda_u32(t3, live);
	return res;
}

/// `merge_sort_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8036ffb53289980(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_16 = Z1;
	let mut x12_0 = Z2;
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t20 = ix_on(live, t13);
		let t21 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 48);
		let t22 = i87a72dc36b8ae511(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t21, x10);
		let t23 = splat(4u32);
		let t24: R<1> = R([vmulq_u32(t23[0], t22[0])]);
		let t25: R<1> = R([vaddq_u32(x12_16[0], t24[0])]);
		let t26: R<1> = R([t25[0]]);
		let t27 = x12_0 + cat_w(t26, Z1);
		sta_u32(t27, live, t0);
	}
}

/// `phase_ixplace`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id810ee1f17e83182(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10: R<1> = R([vcgeq_u32(x5[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x7 = i8f44aee08e46e8f5(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = iota(x1i);
		let t13 = ix_on(live, t12);
		let t14 = ld_u64(x1b as *const u8, t13, 104);
		let t15: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t16: R<1> = R([vaddq_u32(x3[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = t14 + cat_w(t17, Z1);
		x8 = lda_u32(t18, live);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(4u64 as usize) as *const u8, t19, 312);
		let t21: R<1> = R([vcgeq_u32(x5[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t23, 312);
			let mut t25x = [0u32; 8];
			let mut t25y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t25x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t25y.as_mut_ptr().add(8 * r), t24[r]); }
			for j in 0..8 { t25x[j] = (t25x[j] as u32).checked_rem(t25y[j] as u32).unwrap_or(0) as u32; }
			x9 = R([vld1q_u32(t25x.as_ptr().add(0))]);
			let t26 = ix_on(t22, t0);
			let t27 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t26, 312);
			let t28: R<1> = R([vaddq_u32(t27[0], x9[0])]);
			let t29 = splat(40u32);
			let t30: R<1> = R([vaddq_u32(x7[0], t29[0])]);
			let t31: R<1>;
			let t32 = bits(&t22);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t33[j], 4u32);
					t34[j] = t36;
				}
				t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
			} else {
				let t37 = splat64(x0 as usize as u64);
				t31 = i9b1c3f4b861184ea(l, lid0, t22, t37, t30, 4u32);
			}
			let t38 = splat(4u32);
			let t39: R<1> = R([vmulq_u32(t38[0], x6[0])]);
			let t40: R<1> = R([vaddq_u32(t31[0], t39[0])]);
			let t41 = words1(t40);
			stj_u32(t22, t28, |j| (x0 as *mut u8).add(t41[j] as usize * 1));
			let t42 = splat(72u32);
			let t43: R<1> = R([vaddq_u32(x7[0], t42[0])]);
			let t44: R<1>;
			let t45 = bits(&t22);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
				let mut t47 = [0u32; 8];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, t46[j]);
					t47[j] = t49;
				}
				t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
			} else {
				let t50 = splat64(x0 as usize as u64);
				t44 = ia794f45399d118eb(l, lid0, t22, t50, t43);
			}
			let t51 = Z1;
			let t52: R<1> = R([vcneq_u32(t44[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t22[0], t52[0])]);
			if any(&t53) {
				let t54: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
				let t55: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
				let t56 = cat_w(lo(t54), lo(t55));
				let t57 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t56;
				let t58 = cat_w(lo(t57), hi(t57));
				let t59: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
				let t60: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
				let t61 = cat_w(t59, t60);
				let t62 = t58 + t61;
				let t63: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
				let t64: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68: R<1> = R([vshlq_n_u32::<2>(x5[0])]);
				let t69: R<1> = R([vshrq_n_u32::<30>(x5[0])]);
				let t70 = cat_w(t68, t69);
				let t71 = t67 + t70;
				let t72 = lda_u32(t71, t53);
				let t73 = i8b38224802cf6ea6(l, lid0, t53, x2b.wrapping_add(232u64 as usize), x2i, x9, t62, t72);
				let t74: R<1> = R([vandq_u32(t73[0], vdupq_n_u32(255))]);
				let t75: R<1> = R([vaddq_u32(x7[0], t42[0])]);
				let t76: R<1>;
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(t75);
					let mut t79 = [0u32; 8];
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t78[j], 1u32);
						t79[j] = t81;
					}
					t76 = core::mem::transmute::<[u32; 8], R<1>>(t79);
				} else {
					let t82 = splat64(x0 as usize as u64);
					t76 = i9b1c3f4b861184ea(l, lid0, t53, t82, t75, 1u32);
				}
				let t83: R<1> = R([t76[0]]);
				let t84 = splat64(x0 as usize as u64) + cat_w(t83, Z1);
				let t85 = cat_w(lo(t84), hi(t84));
				let t86: R<1> = R([x6[0]]);
				let t87 = t85 + cat_w(t86, Z1);
				sta_u8(t87, t53, t74);
			}
			let t88 = splat(56u32);
			let t89: R<1> = R([vaddq_u32(x7[0], t88[0])]);
			let t90: R<1>;
			let t91 = bits(&t22);
			if t91.count_ones() <= 2 {
				let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, t92[j]);
					t93[j] = t95;
				}
				t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
			} else {
				let t96 = splat64(x0 as usize as u64);
				t90 = ia794f45399d118eb(l, lid0, t22, t96, t89);
			}
			let t97: R<1> = R([vcneq_u32(t90[0], t51[0])]);
			let t98: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(63u32))]);
			let t99: R<1> = R([vceqq_u32(t98[0], t51[0])]);
			let t100: R<1> = R([vandq_u32(t97[0], t99[0])]);
			let t101: R<1> = R([vandq_u32(t22[0], t100[0])]);
			if any(&t101) {
				let t102: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
				let t103: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
				let t104 = cat_w(lo(t102), lo(t103));
				let t105 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t104;
				let t106 = cat_w(lo(t105), hi(t105));
				let t107: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
				let t108: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
				let t109 = cat_w(t107, t108);
				let t110 = t106 + t109;
				let t111 = t110 + splat64(0u64.wrapping_mul(4u64));
				let t112 = lda_u32(t111, t101);
				let t113 = ia76361ed1946403f(l, lid0, t101, x2b.wrapping_add(232u64 as usize), x2i, x9, t112);
				let t114: R<1> = R([vaddq_u32(x7[0], t88[0])]);
				let t115: R<1>;
				let t116 = bits(&t101);
				if t116.count_ones() <= 2 {
					let t117 = core::mem::transmute::<R<1>, [u32; 8]>(t114);
					let mut t118 = [0u32; 8];
					let mut t119 = t116;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t117[j], 8u32);
						t118[j] = t120;
					}
					t115 = core::mem::transmute::<[u32; 8], R<1>>(t118);
				} else {
					let t121 = splat64(x0 as usize as u64);
					t115 = i9b1c3f4b861184ea(l, lid0, t101, t121, t114, 8u32);
				}
				let t122: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32(-6))]);
				let t123 = splat(8u32);
				let t124: R<1> = R([vmulq_u32(t123[0], t122[0])]);
				let t125: R<1> = R([vaddq_u32(t115[0], t124[0])]);
				let t126 = words1(t125);
				stj_u64(t101, t113, |j| (x0 as *mut u8).add(t126[j] as usize * 1));
			}
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		if any(&live) {
			let t127 = i72ab192a562ec65d(l, lid0, live, x0, x2b, x2i, x5);
			let t128: R<1> = R([vandq_u32(live[0], t127[0])]);
			{
				live = R([vbicq_u32(live[0], t128[0])]);
			}
			if any(&live) {
				let t129 = ix_on(live, t0);
				let t130 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t129, 312);
				let t131 = ix_on(live, t0);
				let t132 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t131, 312);
				let mut t133x = [0u32; 8];
				let mut t133y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t133x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t133y.as_mut_ptr().add(8 * r), t132[r]); }
				for j in 0..8 { t133x[j] = (t133x[j] as u32).checked_rem(t133y[j] as u32).unwrap_or(0) as u32; }
				let t134: R<1> = R([vld1q_u32(t133x.as_ptr().add(0))]);
				let t135: R<1> = R([vaddq_u32(t130[0], t134[0])]);
				let t136 = splat(40u32);
				let t137: R<1> = R([vaddq_u32(x7[0], t136[0])]);
				let t138 = splat64(x0 as usize as u64);
				let t139 = i9b1c3f4b861184ea(l, lid0, live, t138, t137, 4u32);
				let t140 = splat(4u32);
				let t141: R<1> = R([vmulq_u32(t140[0], x6[0])]);
				let t142: R<1> = R([vaddq_u32(t139[0], t141[0])]);
				let t143 = words1(t142);
				stj_u32(live, t135, |j| (x0 as *mut u8).add(t143[j] as usize * 1));
				let t144 = ix_on(live, t12);
				let t145 = ld_u64(x1b as *const u8, t144, 104);
				let t146 = ix_on(live, t12);
				let t147 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t146, 104);
				let t148 = splat(8u32);
				let t149: R<1> = R([vmulq_u32(t148[0], x8[0])]);
				let t150: R<1> = R([vaddq_u32(t147[0], t149[0])]);
				let t151: R<1> = R([t150[0]]);
				let t152 = t145 + cat_w(t151, Z1);
				let t153 = lda_u64(t152, live);
				let t154 = shr64(t153, 32u64 as u32);
				let t155: R<1> = R([t154[0]]);
				let t156 = splat(!1u32);
				let t157: R<1> = R([vandq_u32(t155[0], t156[0])]);
				let t158 = splat(48u32);
				let t159: R<1> = R([vaddq_u32(x7[0], t158[0])]);
				let t160 = splat64(x0 as usize as u64);
				let t161 = i9b1c3f4b861184ea(l, lid0, live, t160, t159, 4u32);
				let t162: R<1> = R([vmulq_u32(t140[0], x6[0])]);
				let t163: R<1> = R([vaddq_u32(t161[0], t162[0])]);
				let t164 = words1(t163);
				stj_u32(live, t157, |j| (x0 as *mut u8).add(t164[j] as usize * 1));
			}
		}
	}
}

/// `text_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id83049e4b6fbd206(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: i32 = 0;
	let mut x5: i32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ie66b65b1283b46b7(l, lid0, live, x0);
	let t1 = ie66b65b1283b46b7(l, lid0, live, x1);
	't2: loop {
		if !true { break; }
		x4 = i2f52beb2f64fcf7d(l, lid0, live, t0.as_ptr());
		x5 = i2f52beb2f64fcf7d(l, lid0, live, t1.as_ptr());
		if ((x4) != (x5)) {
			res = 0i32 != 0;
			return res;
		}
		if ((x4) < (0i32)) {
			res = x4 == (-1i32);
			return res;
		}
	}
	res
}

/// `wave_head_settle_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8928871cf5cdb80(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7f4a136e325143d7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7f4a136e325143d7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_walk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id89a55d56a59255f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia580efaaa6ebae1e(l, lid0, live, x0.wrapping_add(1u64.wrapping_mul(4u64) as usize), x1);
	}
}

/// `consolidate_ranks_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8b14a66ad014a15(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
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

/// `clif_f16_parent`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8b8bfbcf8188c29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = i2bd28cdfa0766460(l, lid0, live, x0, x1, x2);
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
			let t10 = splat64(x0 as usize as u64);
			let t11 = splat64(x1 as usize as u64);
			t4 = i720151a564ceabee(l, lid0, t0, t10, t11, t3);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t4[r], x3[r])));
	}
	res = R([x3[0]]);
	return res;
}

/// `k0_reindex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8bbda7a653c0f6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = Z1;
		let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t6 = words1(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x5 = x5.wrapping_add(x3);
	}
	i1524a186ede64168(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z1;
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14: R<1> = R([vcltq_u32(x7[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], t11[0])]);
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20: R<1> = R([vcleq_u32(t19[0], t16[0])]);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24: R<1> = R([vcneq_u32(t22[0], t23[0])]);
			let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], t11[0])]);
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					icf96c2d4c774a9d8(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<1>;
			let t31 = bits(&t11);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = icfbf9a2ce19e136f(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			x7 = t30;
		}
	}
	i1524a186ede64168(l, lid0, live);
}

/// `wv_ends_here`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8f91d3b44be06f4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = if5c1a8d9aa4812fb(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = ie3f59bb709e17b41(l, lid0, live, t9, t8);
	res = i432ee795c44c84ee(l, lid0, live, t10);
	return res;
}

/// `wave_source_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id93973e3e2791e29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iaa87880ec7c1763d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iaa87880ec7c1763d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_count_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9a8542a6dec05a0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	x6 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	x7 = i7e35253d2e06e481(l, lid0, live, arg0, x2, x3, x4, x6);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x7[0], t1[0])]);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat64(0i64 as u64);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t3[r])));
	}
	if any(&t5) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = ie66e47c31f67939d(l, lid0, t5, t7, x6, x7, x4);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t8[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9af1314c936e648(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 4u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(24u32);
	let t5: R<1> = R([vmulq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x3 = t3 + cat_w(t6, Z1);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i9b1c3f4b861184ea(l, lid0, live, x3, t8, 8u32);
	let t10: R<1> = R([t9[0]]);
	x4 = x3 + cat_w(t10, Z1);
	let t11 = addrs_w(x4, live);
	x5 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t12 = splat(4095u32);
	x6 = R([vandq_u32(x1[0], t12[0])]);
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		res = i2cab3e7538638aa3(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t25 = splat(64u32);
	let t26: R<1> = R([vmulq_u32(t24[0], t25[0])]);
	let t27: R<1> = R([t26[0]]);
	let t28 = x4 + cat_w(t27, Z1);
	x7 = i2cab3e7538638aa3(l, lid0, live, t28, x6);
	let t29: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t30: R<1> = R([vaddq_u32(t29[0], t16[0])]);
	let t31: R<1> = R([vmulq_u32(t30[0], t25[0])]);
	let t32: R<1> = R([t31[0]]);
	let t33 = x4 + cat_w(t32, Z1);
	x8 = i2cab3e7538638aa3(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<1> = R([t36[0]]);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `ch_reads_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9dd9710a31bb56e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < x5) { break; }
		x7 = x1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x6))));
		x8 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t0: bool = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned() == 2u32;
		if t0 {
			let t1 = i7e6f951f51af87ab(l, lid0, live, x8);
			t0 = t1 == x2;
		}
		if t0 {
			let t2: u32;
			if ((x3) != (0u32)) {
				t2 = x6;
			} else {
				t2 = iacc2235152d60125(l, lid0, live, x8);
			}
			x4 = x4 | 1u32.wrapping_shl(t2 as u32);
		}
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `runs_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida10d64194e4ab8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let mut t13 = Z2;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		let t16: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x3 + cat_w(t17, Z1);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t20[r], t13[r])));
	}
	{
		let t21 = splat(4u32);
		let t22: R<1> = R([vmulq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = x3 + cat_w(t23, Z1);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t27[r], t13[r])));
	}
	res = t13;
	return res;
}

/// `ft_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida1ddee9d697f8f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i50f14941f585e4f8(l, lid0, live, x0);
	res = 384u32.wrapping_add(4u32.wrapping_mul(t0.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `wv_seeds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida2fd85f5e9bcda1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x5 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 != 3u32;
	if t0 {
		t0 = x5 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x4) == (0u32)) {
		let t2 = iedeb8262966b3b5c(l, lid0, live, x1);
		res = (x0.wrapping_add(500usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x4) == (1u32)) {
		res = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
		return res;
	}
	let mut t3: bool = x4 == 2u32;
	if t3 {
		t3 = x5 >= 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t4 {
		let t5 = i59cd80ad08d379e9(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(536usize) as *const u32).read_unaligned().wrapping_sub(t5);
		return res;
	}
	if ((x4) == (2u32)) {
		let t6 = i59cd80ad08d379e9(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_sub(t6);
		return res;
	}
	let mut t7: bool = x4 == 4u32;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t7 {
		res = 0u32;
		return res;
	}
	if ((x5) != (0u32)) {
		res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t8 = i95883d5f5c3defea(l, lid0, live, x2);
	res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul(t8);
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida58100b7d8436d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i190e9ae4ce8c7bf1(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `ukl_min`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac1e0f63776b4cc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `enc_join`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac5cff89be93cdf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) {
	let mut x4 = [[0u8; 88]; 8];
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8, mut x13] = [Z1; 4];
	let [mut x3, mut x9, mut x10, mut x11_0, mut x12_0, mut x11_8, mut x12_8] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t1, 192);
	let t2 = addrs_w(x3, live);
	let t3 = splat64(9223372036854775807i64 as u64);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u64(live, t3, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 88));
	let t6 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t7 = words1(t4);
	stj_u64(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t7[j] as usize * 88));
	let t8 = ix_on(live, t4);
	let t9 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 88);
	let t10 = words1(t4);
	stj_u64(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 88));
	let t11 = i657546445d0f8f16(l, lid0, live);
	let t12 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t12[j] != 0 { core::ptr::copy(t11.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t13 = i80c55c8148687ae7(l, lid0, live);
	let t14 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t14[j] != 0 { core::ptr::copy(t13.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t15 = splat64(0u64);
	let t16 = words1(t4);
	stj_u64(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t16[j] as usize * 88));
	let t17 = Z1;
	let t18 = words1(t4);
	stj_u32(live, t17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t18[j] as usize * 88));
	let t19 = iota(x1i);
	let t20 = ix_on(live, t19);
	let t21 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t20, 32);
	let t22 = words1(t4);
	stj_u32(live, t21, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t22[j] as usize * 88));
	x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = ix_on(t23, t19);
		let t25 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t24, 32);
		let t26 = splat(x6.wrapping_mul(128u32));
		let t27: R<1> = R([vcltq_u32(t26[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t27[0])]);
		if !any(&t23) { break; }
		let t28 = ix_on(t23, t19);
		let t29 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t28, 32);
		let t30 = ix_on(t23, t19);
		let t31 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t30, 32);
		let t32 = splat(x6);
		let t33: R<1> = R([vmulq_u32(t32[0], t31[0])]);
		x7 = R([vaddq_u32(t29[0], t33[0])]);
		let t34 = ix_on(t23, t19);
		let t35 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t34, 32);
		let t36 = splat(x6.wrapping_mul(128u32));
		let t37: R<1> = R([vsubq_u32(t35[0], t36[0])]);
		let t38: R<1>;
		let t39 = bits(&t23);
		if t39.count_ones() <= 2 {
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
			let mut t41 = [0u32; 8];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 128u32, t40[j]);
				t41[j] = t43;
			}
			t38 = core::mem::transmute::<[u32; 8], R<1>>(t41);
		} else {
			let t44 = splat(128u32);
			t38 = i64966da535ac2d9c(l, lid0, t23, t44, t37);
		}
		x8 = t38;
		let t45: R<1> = R([x7[0]]);
		let t46 = x3 + cat_w(t45, Z1);
		x9 = lda_u64(t46, t23);
		let t47 = splat(8u32);
		let t48: R<1> = R([vaddq_u32(x7[0], t47[0])]);
		let t49: R<1> = R([t48[0]]);
		let t50 = x3 + cat_w(t49, Z1);
		x10 = lda_u64(t50, t23);
		let t51 = splat(16u32);
		let t52: R<1> = R([vaddq_u32(x7[0], t51[0])]);
		let t53: R<1> = R([t52[0]]);
		let t54 = x3 + cat_w(t53, Z1);
		x11_0 = lda_u64(t54, t23);
		let t55 = splat(24u32);
		let t56: R<1> = R([vaddq_u32(x7[0], t55[0])]);
		let t57: R<1> = R([t56[0]]);
		let t58 = x3 + cat_w(t57, Z1);
		x11_8 = lda_u64(t58, t23);
		let t59 = splat(32u32);
		let t60: R<1> = R([vaddq_u32(x7[0], t59[0])]);
		let t61: R<1> = R([t60[0]]);
		let t62 = x3 + cat_w(t61, Z1);
		x12_0 = lda_u64(t62, t23);
		let t63 = splat(40u32);
		let t64: R<1> = R([vaddq_u32(x7[0], t63[0])]);
		let t65: R<1> = R([t64[0]]);
		let t66 = x3 + cat_w(t65, Z1);
		x12_8 = lda_u64(t66, t23);
		let t67 = splat(56u32);
		let t68: R<1> = R([vaddq_u32(x7[0], t67[0])]);
		let t69: R<1> = R([t68[0]]);
		let t70 = x3 + cat_w(t69, Z1);
		x13 = lda_u32(t70, t23);
		let t71 = ix_on(t23, t4);
		let t72 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t71, 88);
		let t73 = splat(48u32);
		let t74: R<1> = R([vaddq_u32(x7[0], t73[0])]);
		let t75: R<1> = R([t74[0]]);
		let t76 = x3 + cat_w(t75, Z1);
		sta_u64(t76, t23, t72);
		let t77 = ix_on(t23, t4);
		let t78 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t77, 88);
		let t79 = splat(60u32);
		let t80: R<1> = R([vaddq_u32(x7[0], t79[0])]);
		let t81: R<1> = R([t80[0]]);
		let t82 = x3 + cat_w(t81, Z1);
		sta_u32(t82, t23, t78);
		let t83 = ix_on(t23, t4);
		let t84 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t83, 88);
		let t85 = lt64s(x9, t84);
		let mut t86 = Z2;
		let t87: R<1> = R([vandq_u32(t23[0], t85[0])]);
		let t88: R<1> = R([vbicq_u32(t23[0], t85[0])]);
		{
			t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], x9[r], t86[r])));
		}
		if any(&t88) {
			let t89 = ix_on(t88, t4);
			let t90 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t89, 88);
			t86 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t90[r], t86[r])));
		}
		let t91 = words1(t4);
		stj_u64(t23, t86, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 88));
		let t92 = ix_on(t23, t4);
		let t93 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t92, 88);
		let t94 = lt64s(t93, x10);
		let mut t95 = Z2;
		let t96: R<1> = R([vandq_u32(t23[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(t23[0], t94[0])]);
		{
			t95 = R(core::array::from_fn(|r| vbslq_u32(t96[0], x10[r], t95[r])));
		}
		if any(&t97) {
			let t98 = ix_on(t97, t4);
			let t99 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t98, 88);
			t95 = R(core::array::from_fn(|r| vbslq_u32(t97[0], t99[r], t95[r])));
		}
		let t100 = words1(t4);
		stj_u64(t23, t95, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t100[j] as usize * 88));
		let t101 = ix_on(t23, t4);
		let t102 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t101, 88);
		let t103 = lt64s(t102, x9);
		let mut t104 = Z2;
		let t105: R<1> = R([vandq_u32(t23[0], t103[0])]);
		let t106: R<1> = R([vbicq_u32(t23[0], t103[0])]);
		{
			t104 = R(core::array::from_fn(|r| vbslq_u32(t105[0], x9[r], t104[r])));
		}
		if any(&t106) {
			let t107 = ix_on(t106, t4);
			let t108 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t107, 88);
			t104 = R(core::array::from_fn(|r| vbslq_u32(t106[0], t108[r], t104[r])));
		}
		let t109 = words1(t4);
		stj_u64(t23, t104, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t109[j] as usize * 88));
		let mut t110 = [[0u8; 16]; 8];
		let t111 = core::mem::transmute::<R<2>, [u32; 16]>(x11_0);
		let t112 = core::mem::transmute::<R<2>, [u32; 16]>(x11_8);
		for j in 0..8 { (t110[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t111[8 + j] as u64) << 32 | t111[j] as u64); (t110[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t112[8 + j] as u64) << 32 | t112[j] as u64) as i64); }
		let t113 = i20286234fd402273(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32, t110.as_ptr() as *const u8, 0u32);
		let t114 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
		for j in 0..8 { if t114[j] != 0 { core::ptr::copy(((t113.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let mut t115 = [[0u8; 16]; 8];
		let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x12_0);
		let t117 = core::mem::transmute::<R<2>, [u32; 16]>(x12_8);
		for j in 0..8 { (t115[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t116[8 + j] as u64) << 32 | t116[j] as u64); (t115[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t117[8 + j] as u64) << 32 | t117[j] as u64) as i64); }
		let t118 = i022b08e9e2b9742c(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize), 0u32, t115.as_ptr() as *const u8, 0u32);
		let t119 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
		for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let t120 = ix_on(t23, t4);
		let t121 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t120, 88);
		let t122 = splat(65535u32);
		let t123: R<1> = R([vandq_u32(x13[0], t122[0])]);
		let t124: R<1> = R([vaddq_u32(t121[0], t123[0])]);
		let t125 = words1(t4);
		stj_u32(t23, t124, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t125[j] as usize * 88));
		let t126 = ix_on(t23, t4);
		let t127 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t126, 88);
		let t128 = x10 - x9;
		let t129: R<1>;
		let t130 = bits(&t23);
		if t130.count_ones() <= 2 {
			let t131 = core::mem::transmute::<R<2>, [u32; 16]>(t128);
			let mut t132 = [0u32; 8];
			let mut t133 = t130;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				let t134 = i8e8c8f05a0dfba13(l, lid0, splat(u32::MAX), (t131[8 + j] as u64) << 32 | t131[j] as u64);
				t132[j] = t134;
			}
			t129 = core::mem::transmute::<[u32; 8], R<1>>(t132);
		} else {
			t129 = i36ce1f07c91d220a(l, lid0, t23, t128);
		}
		let t135: R<1> = R([x8[0]]);
		let t136: R<1> = R([t129[0]]);
		let t137 = cat_w(t135, Z1) * cat_w(t136, Z1);
		let t138 = t127 + t137;
		let t139 = words1(t4);
		stj_u64(t23, t138, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t139[j] as usize * 88));
		let t140: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
		let t141: R<1> = R([vcneq_u32(t140[0], t17[0])]);
		let t142: R<1> = R([vorrq_u32(x5[0], t141[0])]);
		x5 = R([vbslq_u32(t23[0], t142[0], x5[0])]);
		let t143: R<1> = R([vandq_u32(t23[0], live[0])]);
		let t144 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t145 = ix_on(live, t19);
	let t146 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t145, 32);
	let t147: R<1> = R([vceqq_u32(t146[0], t17[0])]);
	let mut t148 = Z2;
	let t149: R<1> = R([vandq_u32(live[0], t147[0])]);
	let t150: R<1> = R([vbicq_u32(live[0], t147[0])]);
	{
		let t151 = splat64(0i64 as u64);
		t148 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t151[r], t148[r])));
	}
	if any(&t150) {
		let t152 = i22627972c4818d3f(l, lid0, t150, x0b, x0i, x1b, x1i, t17);
		t148 = R(core::array::from_fn(|r| vbslq_u32(t150[0], t152[r], t148[r])));
	}
	let t153 = words1(t4);
	stj_u64(live, t148, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t153[j] as usize * 88));
	let t154 = ix_on(live, t19);
	let t155 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t154, 32);
	let t156: R<1> = R([vceqq_u32(t155[0], t17[0])]);
	let mut t157 = Z2;
	let t158: R<1> = R([vandq_u32(live[0], t156[0])]);
	let t159: R<1> = R([vbicq_u32(live[0], t156[0])]);
	{
		let t160 = splat64(0i64 as u64);
		t157 = R(core::array::from_fn(|r| vbslq_u32(t158[0], t160[r], t157[r])));
	}
	if any(&t159) {
		let t161 = ix_on(t159, t4);
		let t162 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t161, 88);
		let t163 = ix_on(t159, t19);
		let t164 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t163, 32);
		let t165 = splat(1u32);
		let t166: R<1> = R([vsubq_u32(t164[0], t165[0])]);
		let t167 = i22627972c4818d3f(l, lid0, t159, x0b, x0i, x1b, x1i, t166);
		let t168 = ix_on(t159, t19);
		let t169 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t168, 32);
		let t170: R<2>;
		let t171 = bits(&t159);
		if t171.count_ones() <= 2 {
			let t172 = core::mem::transmute::<R<2>, [u32; 16]>(t162);
			let t173 = core::mem::transmute::<R<2>, [u32; 16]>(t167);
			let t174 = core::mem::transmute::<R<1>, [u32; 8]>(t169);
			let mut t175 = [0u32; 16];
			let mut t176 = t171;
			while t176 != 0 {
				let j = t176.trailing_zeros() as usize;
				t176 &= t176 - 1;
				let t177 = i477b64830f37bf10(l, lid0, splat(u32::MAX), ((t172[8 + j] as u64) << 32 | t172[j] as u64) as i64, ((t173[8 + j] as u64) << 32 | t173[j] as u64) as i64, t174[j]);
				let t178: u64 = t177 as u64;
				t175[j] = t178 as u32;
				t175[8 + j] = (t178 >> 32) as u32;
			}
			t170 = core::mem::transmute::<[u32; 16], R<2>>(t175);
		} else {
			t170 = i8173a8c2b63de0e2(l, lid0, t159, t162, t167, t169);
		}
		t157 = R(core::array::from_fn(|r| vbslq_u32(t159[0], t170[r], t157[r])));
	}
	let t179 = words1(t4);
	stj_u64(live, t157, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t179[j] as usize * 88));
	let t180 = ix_on(live, t4);
	let t181 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t180, 88);
	let t182: R<1> = R([x2[0]]);
	let t183 = x3 + cat_w(t182, Z1);
	sta_u64(t183, live, t181);
	let t184 = ix_on(live, t4);
	let t185 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t184, 88);
	let t186 = splat(8u32);
	let t187: R<1> = R([vaddq_u32(x2[0], t186[0])]);
	let t188: R<1> = R([t187[0]]);
	let t189 = x3 + cat_w(t188, Z1);
	sta_u64(t189, live, t185);
	let t190 = ix_on(live, t4);
	let t191 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t190, 88);
	let t192 = splat(16u32);
	let t193: R<1> = R([vaddq_u32(x2[0], t192[0])]);
	let t194: R<1> = R([t193[0]]);
	let t195 = x3 + cat_w(t194, Z1);
	sta_u64(t195, live, t191);
	let t196 = ix_on(live, t4);
	let t197 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t196, 88);
	let t198 = splat(24u32);
	let t199: R<1> = R([vaddq_u32(x2[0], t198[0])]);
	let t200: R<1> = R([t199[0]]);
	let t201 = x3 + cat_w(t200, Z1);
	sta_u64(t201, live, t197);
	let t202 = ix_on(live, t4);
	let t203 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t202, 88);
	let t204 = splat(32u32);
	let t205: R<1> = R([vaddq_u32(x2[0], t204[0])]);
	let t206: R<1> = R([t205[0]]);
	let t207 = x3 + cat_w(t206, Z1);
	sta_u64(t207, live, t203);
	let t208 = ix_on(live, t4);
	let t209 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize).wrapping_add(8u64 as usize) as *const u8, t208, 88);
	let t210 = splat(40u32);
	let t211: R<1> = R([vaddq_u32(x2[0], t210[0])]);
	let t212: R<1> = R([t211[0]]);
	let t213 = x3 + cat_w(t212, Z1);
	sta_u64(t213, live, t209);
	let t214 = ix_on(live, t4);
	let t215 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t214, 88);
	let t216 = splat(48u32);
	let t217: R<1> = R([vaddq_u32(x2[0], t216[0])]);
	let t218: R<1> = R([t217[0]]);
	let t219 = x3 + cat_w(t218, Z1);
	sta_u64(t219, live, t215);
	let t220 = ix_on(live, t4);
	let t221 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t220, 88);
	let t222 = splat(56u32);
	let t223: R<1> = R([vaddq_u32(x2[0], t222[0])]);
	let t224: R<1> = R([t223[0]]);
	let t225 = x3 + cat_w(t224, Z1);
	sta_u32(t225, live, t221);
	let t226 = ix_on(live, t4);
	let t227 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *const u8, t226, 88);
	let t228 = splat(60u32);
	let t229: R<1> = R([vaddq_u32(x2[0], t228[0])]);
	let t230: R<1> = R([t229[0]]);
	let t231 = x3 + cat_w(t230, Z1);
	sta_u32(t231, live, t227);
	let t232 = ix_on(live, t4);
	let t233 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 88);
	let t234 = splat(64u32);
	let t235: R<1> = R([vaddq_u32(x2[0], t234[0])]);
	let t236: R<1> = R([t235[0]]);
	let t237 = x3 + cat_w(t236, Z1);
	sta_u64(t237, live, t233);
	let t238 = ix_on(live, t4);
	let t239 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t238, 88);
	let t240 = splat(72u32);
	let t241: R<1> = R([vaddq_u32(x2[0], t240[0])]);
	let t242: R<1> = R([t241[0]]);
	let t243 = x3 + cat_w(t242, Z1);
	sta_u64(t243, live, t239);
	let t244 = ix_on(live, t4);
	let t245 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 88);
	let t246 = splat(80u32);
	let t247: R<1> = R([vaddq_u32(x2[0], t246[0])]);
	let t248: R<1> = R([t247[0]]);
	let t249 = x3 + cat_w(t248, Z1);
	sta_u64(t249, live, t245);
	let mut t250 = Z1;
	let t251: R<1> = R([vandq_u32(live[0], x5[0])]);
	let t252: R<1> = R([vbicq_u32(live[0], x5[0])]);
	{
		let t253 = splat(1u32);
		t250 = R([vbslq_u32(t251[0], t253[0], t250[0])]);
	}
	{
		t250 = R([vbslq_u32(t252[0], t17[0], t250[0])]);
	}
	let t254 = splat(88u32);
	let t255: R<1> = R([vaddq_u32(x2[0], t254[0])]);
	let t256: R<1> = R([t255[0]]);
	let t257 = x3 + cat_w(t256, Z1);
	sta_u32(t257, live, t250);
}

/// `sk_remove_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idad36bd2ea344e16(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i7a883994139c7412(l, lid0, live, x3, x4, x8, 1u32);
		let t1: R<1> = R([t0[0]]);
		let t2 = splat64(x1 as usize as u64);
		let t3 = splat(x2);
		let t4 = splat(x5);
		let t5 = i4804dd4dc680e9c6(l, lid0, live, t2, t3, t1, t4);
		ie58a16a09f51e41b(l, lid0, live, x0, t5, 1u64);
		let t6 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `shape_ix_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf11e0ce7804221(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(x1[0], t0[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = x0 + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `blooms_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb0608be361c9111(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = x0 + splat64(24u64);
		let t3 = lda_u32(t2, t1);
		let t4 = splat(x2);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t1 = R([vandq_u32(t1[0], t5[0])]);
		if !any(&t1) { break; }
		let t6: R<1>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, x2);
				t9[j] = t11;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			t6 = ib506404988dba191(l, lid0, t1, x0, x2);
		}
		let t12 = splat(16u32);
		let t13: R<1> = R([vceqq_u32(t6[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t1[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t1[0], t13[0])]);
		{
			let t17 = splat(1u32);
			t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
		}
		{
			t14 = R([vbslq_u32(t16[0], t0[0], t14[0])]);
		}
		let t18: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		x1 = R([vbslq_u32(t1[0], t18[0], x1[0])]);
		let t19: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `runs_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb16c44b2d552bb4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(336usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = x1;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `part_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb197bc63cf29f8d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> [[u8; 24]; 8] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = t2 + cat_w(t8, Z1);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(t13[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = t11 + cat_w(t18, Z1);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24: R<1> = R([vmulq_u32(t5[0], x2_0[0])]);
	let t25: R<1> = R([vaddq_u32(t23[0], t24[0])]);
	let t26: R<1> = R([t25[0]]);
	let t27 = t21 + cat_w(t26, Z1);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32: R<1> = R([vmulq_u32(t5[0], x2_4[0])]);
	let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
	let t34: R<1> = R([t33[0]]);
	let t35 = t29 + cat_w(t34, Z1);
	let t36 = lda_u32(t35, live);
	x2_12 = R([vsubq_u32(t36[0], x2_8[0])]);
	let t37: R<1> = R([vsubq_u32(x2_4[0], x2_0[0])]);
	x2_16 = R([vsubq_u32(t37[0], x2_12[0])]);
	x2_20 = R([vsubq_u32(x2_0[0], x2_8[0])]);
	let mut t38 = [[0u8; 24]; 8];
	let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x2_0);
	let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x2_4);
	let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x2_16);
	let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x2_20);
	for j in 0..8 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..8 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb1a588ddb6113e9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i9a821bfbf336214e(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = ib450a0b110bca58b(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

