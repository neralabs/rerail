//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `text_ok`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0021d13ce57999c7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = ie48aad283aad7d65(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z1;
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vandq_u32(t2[0], t5[0])]);
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_checked_here`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00230f7bb1e0d1f8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(5u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], t3[0])]);
	let t6 = splat(448u32);
	let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
	let t8 = ix_on(live, t7);
	x2 = ld_u32(a0 as *const u8, t8, 1);
	let mut t9: bool = a1 == 4u32;
	if t9 {
		t9 = a2 == 1u32;
	}
	if t9 {
		let t10 = splat(1u32);
		let t11: R<1> = R([vceqq_u32(x2[0], t10[0])]);
		let t12: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t4[0])]);
		let t14: R<1> = R([vmulq_u32(t4[0], t13[0])]);
		let t15: R<1> = R([vaddq_u32(t6[0], t14[0])]);
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(a0 as *const u8, t16, 1);
		let t18 = splat(a3);
		let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		res = R([vandq_u32(t11[0], t19[0])]);
		return res;
	}
	if ((a1) == (4u32)) {
		let t20 = splat(3u32);
		res = R([vceqq_u32(x2[0], t20[0])]);
		return res;
	}
	let t21 = Z1;
	res = R([vceqq_u32(x2[0], t21[0])]);
	return res;
}

/// `runs_net_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i003b33ff69a946c1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if3dd915c981a8c52(l, lid0, live, x0);
	let t1: R<1> = R([vshlq_n_u32::<2>(x1[0])]);
	let t2: R<1> = R([vshrq_n_u32::<30>(x1[0])]);
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t4)))));
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0068c9d4c6357383(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i676fee0f691407d3(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i660dda3e40a87544(l, lid0, live, x0b, x0i, t0);
	res = i6f65989250b28feb(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `merge_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00813b5faafe7dec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f17_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00887c97dc033a9c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = icafcd1bce6875212(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x3[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00a3c6741a172882(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x4, mut x6, mut x7, mut x13] = [Z1; 4];
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x4 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x5 = i36599e989cc4ff65(l, lid0, live, x0, &mut (*x1), x2, x4);
	let t0 = splat(8u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	x7 = R([vsubq_u32(x3[0], x6[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x7[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x5[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i2768344955b9b038(l, lid0, live, x0, &mut (*x1), x2, 1u32);
		let t6 = splat(1u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t10 = ia74546467c0ccf69(l, lid0, t8, x0, &mut (*x1), x2, 2u32, t9);
			let t11 = splat(1023u32);
			let t12: R<1> = R([vandq_u32(x6[0], t11[0])]);
			x8 = ie0cbc76e7f5bb6b6(l, lid0, t8, x0, &mut (*x1), x2, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14: R<1> = R([vsubq_u32(t13[0], x7[0])]);
			let t15: R<1> = R([vmulq_u32(t14[0], t0[0])]);
			let t16: R<1> = R([t15[0]]);
			let t17 = shrv64(splat64(!0u64), t16);
			x9 = t17 & splat64(!255u64);
			x8 = x8 & x9;
			x10 = R(core::array::from_fn(|r| vmvnq_u32(x8[r])));
			let t18 = x10 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x10;
			let t21 = !t20;
			x11 = t21 & splat64(9259542123273814144u64);
			let t22 = x11 & x9;
			let t23 = eq64(t22, splat64(0u64));
			let t24: R<1> = R([vandq_u32(t8[0], t23[0])]);
			if any(&t24) {
				let t25 = x8 & splat64(71777214294589695u64);
				let t26 = shr64(x8, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t28[r], x8[r])));
				let t29 = x8 & splat64(281470681808895u64);
				let t30 = shr64(x8, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t32[r], x8[r])));
				let t33 = splat(4294967295u32);
				let t34: R<1> = R([vandq_u32(x8[0], t33[0])]);
				let t35 = shr64(x8, 32u64 as u32);
				let t36 = cat_w(t34, Z1) + t35;
				x8 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t36[r], x8[r])));
				let t37 = x5 + x8;
				let t38: R<1> = R([t37[0]]);
				res = R([vbslq_u32(t24[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
			}
		}
		if any(&live) {
			x12 = x5;
			x13 = R([vaddq_u32(x6[0], t6[0])]);
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcleq_u32(x13[0], x3[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41 = i4f2d2268e0a6da64(l, lid0, t39, x0, &mut (*x1), x2, 1u32, x13);
				let t42 = x12 + t41;
				x12 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t42[r], x12[r])));
				let t43: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t44: R<1> = R([vaddq_u32(x13[0], t6[0])]);
				let t45 = x13;
				x13 = t44;
			}
			let t46: R<1> = R([x12[0]]);
			res = R([vbslq_u32(live[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f17_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0174a8250d6d6b19(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i678735e06c98d110(l, lid0, live, x0, x1, x2, x3);
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))));
	return res;
}

/// `rl_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i017719937ff0c9f7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = if4789732e2c5d00e(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = if4789732e2c5d00e(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = i1eea949076f6d660(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x9[0]);
				let mut t22 = [0u32; 32];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t21[j]);
					let t25: u64 = t24 as usize as u64;
					t22[j] = t25 as u32;
					t22[16 + j] = (t25 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 32], R<2>>(t22);
			} else {
				t19 = iede743ebd9b24640(l, lid0, live, x0, x9[0]);
			}
			let t26 = splat(324u32);
			let t27: R<1> = R([vaddq_u32(x9[1][0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t19 + cat_w(t28, Z1);
			let t30 = lda_u32(t29, live);
			let t31 = cat_w(lo(t30), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_known_mask`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i019732591ee018c1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 16];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x0, x1);
				t3[j] = t5;
			}
			t1 = core::mem::transmute::<[u32; 16], R<1>>(t3);
		} else {
			let t6 = iab2b78b9b400bc01(l, lid0, t0, x0, x1);
			t1 = splat(t6);
		}
		let t7 = splat(x3);
		let t8: R<1> = R([vcltq_u32(t7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9: R<1>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x1, x3);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = ifc74e0efb45e3bd0(l, lid0, t0, x1, x3);
			t9 = splat(t14);
		}
		let t15: R<1>;
		let t16 = bits(&t0);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
			let mut t18 = [0u32; 16];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t17[j]);
				t18[j] = if t20 { u32::MAX } else { 0 };
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x0 as usize as u64);
			t15 = i8923314ba697ade8(l, lid0, t0, t21, t9);
		}
		let t22: R<1> = R([vandq_u32(t0[0], t15[0])]);
		{
			let t23 = splat(1u32.wrapping_shl(x3 as u32));
			let t24: R<1> = R([vorrq_u32(x2[0], t23[0])]);
			x2 = R([vbslq_u32(t22[0], t24[0], x2[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01bd31b3f8539263(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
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
	let t2 = ie81cb7f0e5363be1(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t4) {
		let t6 = splat(a1);
		let t7 = splat(x2);
		let t8 = i22c9561399628184(l, lid0, t4, x0, t6, x3, t7);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t8[r], t3[r])));
	}
	if any(&t5) {
		let t9 = splat(x2);
		let t10 = ifb164c78262664c0(l, lid0, t5, t2.as_ptr(), x3, t9);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t10[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `enc_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01dafae6215df449(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3b: *const u8, x3i: u32) -> [[u8; 352]; 16] {
	let mut x4 = [[0u8; 352]; 16];
	let mut live = k;
	let mut res: [[u8; 352]; 16] = [[0u8; 352]; 16];
	if !any(&live) { return res; }
	let t0 = i306eeea879b16b9a(l, lid0, live, x0b, x0i, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(240)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 240); } }
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(104)), ((x4.as_mut_ptr() as *const u8).wrapping_add(240u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 104); } }
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = iota(x3i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t7, 104);
	let t9 = ix_on(live, t6);
	let t10 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t9, 104);
	let t11 = i869658fcd4733343(l, lid0, live, t5, 32u32, t8, t10);
	let t12 = iota(0u32);
	let t13 = words1(t12);
	stj_u32(live, t11, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(344u64 as usize) as *mut u8).add(t13[j] as usize * 352));
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `house_probe_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01dd517a38761148(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib33e1f40b8e354ff(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib33e1f40b8e354ff(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_tape_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0218fc55887bb133(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = i36cd74efc0d82aba(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = if0a36856a99ece9a(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `names_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i023b79c6d094f719(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 56]; 16] {
	let mut x3 = [[0u8; 56]; 16];
	let mut x2 = Z1;
	let mut live = k;
	let mut res: [[u8; 56]; 16] = [[0u8; 56]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = id1fd659833815771(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = id6584be5ee1b1d4b(l, lid0, live, t1, x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = splat(42u32);
	let t7: R<1> = R([vceqq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([vorrq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vshrq_n_u32::<31>(t8[0])]);
	let t10 = iota(0u32);
	let t11 = words1(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14: R<1> = R([vtstq_u32(t13[0], t13[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t14[0])]);
	let mut t16: R<1> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18: R<1> = R([vcgeq_u32(x2[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = id2c6424908bf82a1(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				t21 = i604a02fe795ef894(l, lid0, t19, x0, x1);
			}
			t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
		}
		t16 = R([vbslq_u32(t15[0], t20[0], t16[0])]);
	}
	let t27: R<1> = R([vshrq_n_u32::<31>(t16[0])]);
	let t28 = words1(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<1> = R([vmulq_u32(t10[0], vdupq_n_u32(56))]);
	let t31: R<1> = R([vmulhiq_u32(t10[0], vdupq_n_u32(56))]);
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = i40ca8ed54e58b4f8(l, lid0, live, t29, x1, t34);
	let t36: R<1> = R([vshrq_n_u32::<31>(t35[0])]);
	let t37 = words1(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `enc_word`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0267b4525b8fb85c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>, x5: R<1>, x6: R<1>) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x25, mut x27, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x41, mut x44, mut x45, mut x46, mut x47, mut x48, mut x51, mut x52, mut x53, mut x54, mut x56, mut x57, mut x58] = [Z1; 36];
	let [mut x12, mut x13, mut x14, mut x15, mut x18, mut x23, mut x24, mut x26, mut x32, mut x33, mut x39, mut x42, mut x43, mut x49, mut x50, mut x55] = [Z2; 16];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, t1);
	x7 = ld_u32(x1 as *const u8, t2, 1);
	let t3 = splat(4u32);
	let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
	let t5 = ix_on(live, t4);
	x8 = ld_u32(x1 as *const u8, t5, 1);
	let t6 = splat(8u32);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8 = ix_on(live, t7);
	x9 = ld_u32(x1 as *const u8, t8, 1);
	let t9 = splat(12u32);
	let t10: R<1> = R([vaddq_u32(x2[0], t9[0])]);
	let t11 = ix_on(live, t10);
	x10 = ld_u32(x1 as *const u8, t11, 1);
	let t12 = splat(16u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14 = ix_on(live, t13);
	x11 = ld_u32(x1 as *const u8, t14, 1);
	let t15 = splat(24u32);
	let t16: R<1> = R([vaddq_u32(x2[0], t15[0])]);
	let t17 = ix_on(live, t16);
	x12 = ld_u64(x1 as *const u8, t17, 1);
	let t18 = splat(32u32);
	let t19: R<1> = R([vaddq_u32(x2[0], t18[0])]);
	let t20 = ix_on(live, t19);
	x13 = ld_u64(x1 as *const u8, t20, 1);
	let t21 = splat(40u32);
	let t22: R<1> = R([vaddq_u32(x2[0], t21[0])]);
	let t23 = ix_on(live, t22);
	x14 = ld_u64(x1 as *const u8, t23, 1);
	let t24 = splat64(0u64);
	x15 = t24;
	let t25 = splat(1u32);
	let t26: R<1> = R([vceqq_u32(x7[0], t25[0])]);
	let t27 = splat(3u32);
	let t28: R<1> = R([vceqq_u32(x7[0], t27[0])]);
	let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
	let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
	if any(&t30) {
		let t31: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t32[0], t24[r], res[r])));
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		let t33: R<1> = R([vandq_u32(t30[0], live[0])]);
		if any(&t33) {
			let t34: R<1>;
			let t35 = bits(&t33);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t38 = [0u32; 16];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				t34 = iececff687b497605(l, lid0, t33, x6, x8);
			}
			x16 = t34;
			let t41: R<1>;
			let t42 = bits(&t33);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t46 = [0u32; 16];
				let mut t47 = t42;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t43[j], t44[j], t45[j]);
					t46[j] = t48;
				}
				t41 = core::mem::transmute::<[u32; 16], R<1>>(t46);
			} else {
				t41 = i1c9ed8de3e5281ed(l, lid0, t33, x6, x8, x9);
			}
			x17 = t41;
			let mut t49 = t33;
			loop {
				let t50: R<1> = R([vcltq_u32(x16[0], x17[0])]);
				t49 = R([vandq_u32(t49[0], t50[0])]);
				if !any(&t49) { break; }
				let t51 = i02a166c74ab6872d(l, lid0, t49, x0b, x0i, x3b, x3i, x16);
				x18 = t51 - x12;
				let t52: R<1> = R([vceqq_u32(x7[0], t27[0])]);
				let t53: R<1> = R([vandq_u32(t49[0], t52[0])]);
				{
					let t54: R<2>;
					let t55 = bits(&t53);
					if t55.count_ones() <= 2 {
						let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
						let mut t58 = [0u32; 32];
						let mut t59 = t55;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = ib8e16e74bc527b71(l, lid0, splat(u32::MAX), t56[j], ((t57[16 + j] as u64) << 32 | t57[j] as u64) as i64);
							let t61: u64 = t60 as u64;
							t58[j] = t61 as u32;
							t58[16 + j] = (t61 >> 32) as u32;
						}
						t54 = core::mem::transmute::<[u32; 32], R<2>>(t58);
					} else {
						t54 = ic6522407b9f492f1(l, lid0, t53, x16, x13);
					}
					let t62 = x18 - t54;
					let t63 = t62 - x14;
					x18 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t63[r], x18[r])));
				}
				let t64: R<1> = R([x16[0]]);
				let t65: R<1> = R([x8[0]]);
				let t66 = cat_w(t64, Z1) * cat_w(t65, Z1);
				let t67: R<2>;
				let t68 = bits(&t49);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
					let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let t71 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
					let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t73 = [0u32; 32];
					let mut t74 = t68;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t69[16 + j] as u64) << 32 | t69[j] as u64, t70[j], (t71[16 + j] as u64) << 32 | t71[j] as u64, t72[j]);
						let t76: u64 = t75;
						t73[j] = t76 as u32;
						t73[16 + j] = (t76 >> 32) as u32;
					}
					t67 = core::mem::transmute::<[u32; 32], R<2>>(t73);
				} else {
					t67 = i23cab893f6e9a37b(l, lid0, t49, t66, x8, x18, x6);
				}
				let t77 = x15 | t67;
				x15 = R(core::array::from_fn(|r| vbslq_u32(t49[0], t77[r], x15[r])));
				let t78: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t79: R<1> = R([vaddq_u32(x16[0], t25[0])]);
				let t80 = x16;
				x16 = t79;
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t33[0], x15[r], res[r])));
			live = R([vbicq_u32(live[0], t33[0])]);
		}
	}
	if any(&live) {
		let t81 = splat(2u32);
		let t82: R<1> = R([vceqq_u32(x7[0], t81[0])]);
		let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
		if any(&t83) {
			let t84: R<1> = R([vceqq_u32(x4[0], t0[0])]);
			let mut t85 = Z1;
			let t86: R<1> = R([vandq_u32(t83[0], t84[0])]);
			let t87: R<1> = R([vbicq_u32(t83[0], t84[0])]);
			{
				t85 = R([vbslq_u32(t86[0], x8[0], t85[0])]);
			}
			{
				t85 = R([vbslq_u32(t87[0], x10[0], t85[0])]);
			}
			x19 = t85;
			let t88: R<1>;
			let t89 = bits(&t83);
			if t89.count_ones() <= 2 {
				let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t91 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
				let mut t92 = [0u32; 16];
				let mut t93 = t89;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t90[j], t91[j]);
					t92[j] = t94;
				}
				t88 = core::mem::transmute::<[u32; 16], R<1>>(t92);
			} else {
				t88 = iececff687b497605(l, lid0, t83, x6, x19);
			}
			x20 = t88;
			let t95: R<1>;
			let t96 = bits(&t83);
			if t96.count_ones() <= 2 {
				let t97 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
				let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t100 = [0u32; 16];
				let mut t101 = t96;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t97[j], t98[j], t99[j]);
					t100[j] = t102;
				}
				t95 = core::mem::transmute::<[u32; 16], R<1>>(t100);
			} else {
				t95 = i1c9ed8de3e5281ed(l, lid0, t83, x6, x19, x11);
			}
			x21 = t95;
			let mut t103 = t83;
			loop {
				let t104: R<1> = R([vcltq_u32(x20[0], x21[0])]);
				t103 = R([vandq_u32(t103[0], t104[0])]);
				if !any(&t103) { break; }
				x22 = i83140da4ebfa44d2(l, lid0, t103, x0b, x0i, x3b, x3i, x20);
				let t105: R<1> = R([vceqq_u32(x4[0], t0[0])]);
				let mut t106 = Z2;
				let t107: R<1> = R([vandq_u32(t103[0], t105[0])]);
				let t108: R<1> = R([vbicq_u32(t103[0], t105[0])]);
				if any(&t107) {
					let t109 = i02a166c74ab6872d(l, lid0, t107, x0b, x0i, x3b, x3i, x22);
					let t110 = t109 - x12;
					t106 = R(core::array::from_fn(|r| vbslq_u32(t107[0], t110[r], t106[r])));
				}
				{
					let t111 = cat_w(lo(x22), Z1);
					t106 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t111[r], t106[r])));
				}
				x23 = t106;
				let t112: R<1> = R([x20[0]]);
				let t113: R<1> = R([x19[0]]);
				let t114 = cat_w(t112, Z1) * cat_w(t113, Z1);
				let t115: R<2>;
				let t116 = bits(&t103);
				if t116.count_ones() <= 2 {
					let t117 = core::mem::transmute::<R<2>, [u32; 32]>(t114);
					let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let t119 = core::mem::transmute::<R<2>, [u32; 32]>(x23);
					let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t121 = [0u32; 32];
					let mut t122 = t116;
					while t122 != 0 {
						let j = t122.trailing_zeros() as usize;
						t122 &= t122 - 1;
						let t123 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t117[16 + j] as u64) << 32 | t117[j] as u64, t118[j], (t119[16 + j] as u64) << 32 | t119[j] as u64, t120[j]);
						let t124: u64 = t123;
						t121[j] = t124 as u32;
						t121[16 + j] = (t124 >> 32) as u32;
					}
					t115 = core::mem::transmute::<[u32; 32], R<2>>(t121);
				} else {
					t115 = i23cab893f6e9a37b(l, lid0, t103, t114, x19, x23, x6);
				}
				let t125 = x15 | t115;
				x15 = R(core::array::from_fn(|r| vbslq_u32(t103[0], t125[r], x15[r])));
				let t126: R<1> = R([vandq_u32(t103[0], live[0])]);
				let t127: R<1> = R([vaddq_u32(x20[0], t25[0])]);
				let t128 = x20;
				x20 = t127;
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t83[0], x15[r], res[r])));
			live = R([vbicq_u32(live[0], t83[0])]);
		}
		if any(&live) {
			let t129: R<1> = R([vceqq_u32(x7[0], t3[0])]);
			let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
			if any(&t130) {
				let t131 = iota(x0i);
				let t132 = ix_on(t130, t131);
				x24 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t132, 352);
				let t133 = addrs_w(x24, t130);
				x25 = x11;
				let t134: R<1> = R([vceqq_u32(x4[0], t0[0])]);
				let t135: R<1> = R([vandq_u32(t130[0], t134[0])]);
				if any(&t135) {
					let t136: R<1> = R([vshlq_n_u32::<6>(x6[0])]);
					let t137: R<1> = R([vshrq_n_u32::<26>(x6[0])]);
					x26 = cat_w(t136, t137);
					x27 = t0;
					x28 = x25;
					let mut t138 = t135;
					loop {
						let t139: R<1> = R([vsubq_u32(x28[0], x27[0])]);
						let t140: R<1> = R([vcgtq_u32(t139[0], t25[0])]);
						t138 = R([vandq_u32(t138[0], t140[0])]);
						if !any(&t138) { break; }
						let t141 = bits(&t138);
						if t141.count_ones() <= 2 {
							let mut t142 = t141;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = core::mem::transmute::<R<2>, [u32; 32]>(x24);
								let mut x24_j: *const u8 = ((t143[16 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8;
								let t144 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
								let mut x26_j: u64 = (t144[16 + j] as u64) << 32 | t144[j] as u64;
								let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
								let mut x27_j: u32 = t145[j];
								let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
								let mut x28_j: u32 = t146[j];
								let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
								let mut x29_j: u32 = t147[j];
								loop {
									if !(x28_j.wrapping_sub(x27_j) > 1u32) { break; }
									x29_j = x27_j.wrapping_add(x28_j).checked_div(2u32).unwrap_or(0);
									if (((x24_j.wrapping_add((((((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x29_j).wrapping_mul((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(48u32)) as u64) as usize) as *const u64).read_unaligned()) <= (x26_j)) {
										x27_j = x29_j;
									} else {
										x28_j = x29_j;
									}
								}
								let mut t148 = words1(x27);
								t148[j] = x27_j as u32;
								x27 = regs1(t148);
								let mut t149 = words1(x28);
								t149[j] = x28_j as u32;
								x28 = regs1(t149);
								let mut t150 = words1(x29);
								t150[j] = x29_j as u32;
								x29 = regs1(t150);
							}
							break;
						}
						let t151: R<1> = R([vaddq_u32(x27[0], x28[0])]);
						x29 = R([vshlq_u32(t151[0], vdupq_n_s32(-1))]);
						let t152 = iota(x3i);
						let t153 = ix_on(t138, t152);
						let t154 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t153, 32);
						let t155 = ix_on(t138, t152);
						let t156 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t155, 32);
						let t157: R<1> = R([vmulq_u32(x29[0], t156[0])]);
						let t158: R<1> = R([vaddq_u32(t154[0], t157[0])]);
						let t159 = splat(48u32);
						let t160: R<1> = R([vaddq_u32(t158[0], t159[0])]);
						let t161: R<1> = R([t160[0]]);
						let t162 = x24 + cat_w(t161, Z1);
						let t163 = lda_u64(t162, t138);
						let t164 = ge64(x26, t163);
						let t165: R<1> = R([vandq_u32(t138[0], t164[0])]);
						{
							x27 = R([vbslq_u32(t165[0], x29[0], x27[0])]);
						}
						let t166: R<1> = R([vbicq_u32(t138[0], t164[0])]);
						{
							x28 = R([vbslq_u32(t166[0], x29[0], x28[0])]);
						}
					}
					x30 = x27;
					let mut t167 = t135;
					let mut t168 = Z1;
					loop {
						let t169: R<1> = R([vcltq_u32(x30[0], x25[0])]);
						t167 = R([vandq_u32(vbicq_u32(t167[0], t168[0]), t169[0])]);
						if !any(&t167) { break; }
						let mut t170 = Z1;
						let t171 = iota(x3i);
						let t172 = ix_on(t167, t171);
						let t173 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t172, 32);
						let t174 = ix_on(t167, t171);
						let t175 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t174, 32);
						let t176: R<1> = R([vmulq_u32(x30[0], t175[0])]);
						x31 = R([vaddq_u32(t173[0], t176[0])]);
						let t177 = splat(48u32);
						let t178: R<1> = R([vaddq_u32(x31[0], t177[0])]);
						let t179: R<1> = R([t178[0]]);
						let t180 = x24 + cat_w(t179, Z1);
						x32 = lda_u64(t180, t167);
						let t181 = x26 + splat64(64u64);
						let t182 = ge64(x32, t181);
						let t183: R<1> = R([vandq_u32(t167[0], t182[0])]);
						if any(&t183) {
							t168 = R([vorrq_u32(t168[0], t183[0])]);
						}
						let t184: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t167[0], live[0]), t168[0]), t170[0])]);
						if any(&t184) {
							let t185: R<1> = R([x31[0]]);
							let t186 = x24 + cat_w(t185, Z1);
							x33 = lda_u64(t186, t184);
							let t187: R<1> = R([vaddq_u32(x31[0], t6[0])]);
							let t188: R<1> = R([t187[0]]);
							let t189 = x24 + cat_w(t188, Z1);
							let t190 = lda_u64(t189, t184);
							let t191 = t190 - x33;
							let t192: R<1>;
							let t193 = bits(&t184);
							if t193.count_ones() <= 2 {
								let t194 = core::mem::transmute::<R<2>, [u32; 32]>(t191);
								let mut t195 = [0u32; 16];
								let mut t196 = t193;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = ib888c62cc25f3a1c(l, lid0, splat(u32::MAX), (t194[16 + j] as u64) << 32 | t194[j] as u64);
									t195[j] = t197;
								}
								t192 = core::mem::transmute::<[u32; 16], R<1>>(t195);
							} else {
								t192 = i998f3cd8644295dd(l, lid0, t184, t191);
							}
							x34 = t192;
							let t198 = splat(128u32);
							let t199: R<1> = R([vmulq_u32(x30[0], t198[0])]);
							let t200: R<1> = R([vsubq_u32(x9[0], t199[0])]);
							let t201: R<1>;
							let t202 = bits(&t184);
							if t202.count_ones() <= 2 {
								let t203 = core::mem::transmute::<R<1>, [u32; 16]>(t200);
								let mut t204 = [0u32; 16];
								let mut t205 = t202;
								while t205 != 0 {
									let j = t205.trailing_zeros() as usize;
									t205 &= t205 - 1;
									let t206 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 128u32, t203[j]);
									t204[j] = t206;
								}
								t201 = core::mem::transmute::<[u32; 16], R<1>>(t204);
							} else {
								t201 = i64966da535ac2d9c(l, lid0, t184, t198, t200);
							}
							x35 = t201;
							let t207: R<1> = R([vceqq_u32(x34[0], t0[0])]);
							let t208: R<1> = R([vandq_u32(t184[0], t207[0])]);
							if any(&t208) {
								t170 = R([vorrq_u32(t170[0], t208[0])]);
							}
							let t209: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t184[0], live[0]), t168[0]), t170[0])]);
							if any(&t209) {
								let t210 = ge64(x32, x26);
								let mut t211 = Z1;
								let t212: R<1> = R([vandq_u32(t209[0], t210[0])]);
								let t213: R<1> = R([vbicq_u32(t209[0], t210[0])]);
								{
									t211 = R([vbslq_u32(t212[0], t0[0], t211[0])]);
								}
								{
									let t214 = x26 - x32;
									let (mut t215xl, mut t215xh, mut t215yl, mut t215yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
									vst1q_u32(t215xl.as_mut_ptr().add(0), t214[0]); vst1q_u32(t215xh.as_mut_ptr().add(0), t214[1]); vst1q_u32(t215yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t215yh.as_mut_ptr().add(0), Z);
									for j in 0..16 { let q = (((t215xh[j] as u64) << 32 | t215xl[j] as u64) as u64).checked_div(((t215yh[j] as u64) << 32 | t215yl[j] as u64) as u64).unwrap_or(0) as u64; t215xl[j] = q as u32; t215xh[j] = (q >> 32) as u32; }
									let t216: R<1> = R([vld1q_u32(t215xl.as_ptr().add(0))]);
									let t217: R<1> = R([vld1q_u32(t215xh.as_ptr().add(0))]);
									let t218 = cat_w(t216, t217);
									let t219: R<1> = R([t218[0]]);
									t211 = R([vbslq_u32(t213[0], t219[0], t211[0])]);
								}
								x36 = t211;
								let t220 = x26 + splat64(63u64);
								let t221 = t220 - x32;
								let (mut t222xl, mut t222xh, mut t222yl, mut t222yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
								vst1q_u32(t222xl.as_mut_ptr().add(0), t221[0]); vst1q_u32(t222xh.as_mut_ptr().add(0), t221[1]); vst1q_u32(t222yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t222yh.as_mut_ptr().add(0), Z);
								for j in 0..16 { let q = (((t222xh[j] as u64) << 32 | t222xl[j] as u64) as u64).checked_div(((t222yh[j] as u64) << 32 | t222yl[j] as u64) as u64).unwrap_or(0) as u64; t222xl[j] = q as u32; t222xh[j] = (q >> 32) as u32; }
								let t223: R<1> = R([vld1q_u32(t222xl.as_ptr().add(0))]);
								let t224: R<1> = R([vld1q_u32(t222xh.as_ptr().add(0))]);
								let t225 = cat_w(t223, t224);
								let t226: R<1> = R([t225[0]]);
								let t227: R<1> = R([vaddq_u32(t226[0], t25[0])]);
								let t228: R<1>;
								let t229 = bits(&t209);
								if t229.count_ones() <= 2 {
									let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
									let t231 = core::mem::transmute::<R<1>, [u32; 16]>(t227);
									let mut t232 = [0u32; 16];
									let mut t233 = t229;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), t230[j], t231[j]);
										t232[j] = t234;
									}
									t228 = core::mem::transmute::<[u32; 16], R<1>>(t232);
								} else {
									t228 = i64966da535ac2d9c(l, lid0, t209, x35, t227);
								}
								x37 = t228;
								let t235 = x26 + splat64(63u64);
								let t236 = lt64(t235, x32);
								let t237: R<1> = R([vandq_u32(t209[0], t236[0])]);
								{
									x37 = R([vbslq_u32(t237[0], t0[0], x37[0])]);
								}
								x38 = x36;
								let mut t238 = t209;
								loop {
									let t239: R<1> = R([vcltq_u32(x38[0], x37[0])]);
									t238 = R([vandq_u32(t238[0], t239[0])]);
									if !any(&t238) { break; }
									let t240: R<1> = R([vmulq_u32(x30[0], t198[0])]);
									let t241: R<1> = R([vaddq_u32(t240[0], x38[0])]);
									let t242 = i02a166c74ab6872d(l, lid0, t238, x0b, x0i, x3b, x3i, t241);
									x39 = t242 - x33;
									let t243: R<1> = R([x38[0]]);
									let t244: R<1> = R([x34[0]]);
									let t245 = cat_w(t243, Z1) * cat_w(t244, Z1);
									let t246 = x32 + t245;
									let t247: R<2>;
									let t248 = bits(&t238);
									if t248.count_ones() <= 2 {
										let t249 = core::mem::transmute::<R<2>, [u32; 32]>(t246);
										let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
										let t251 = core::mem::transmute::<R<2>, [u32; 32]>(x39);
										let t252 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t253 = [0u32; 32];
										let mut t254 = t248;
										while t254 != 0 {
											let j = t254.trailing_zeros() as usize;
											t254 &= t254 - 1;
											let t255 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t249[16 + j] as u64) << 32 | t249[j] as u64, t250[j], (t251[16 + j] as u64) << 32 | t251[j] as u64, t252[j]);
											let t256: u64 = t255;
											t253[j] = t256 as u32;
											t253[16 + j] = (t256 >> 32) as u32;
										}
										t247 = core::mem::transmute::<[u32; 32], R<2>>(t253);
									} else {
										t247 = i23cab893f6e9a37b(l, lid0, t238, t246, x34, x39, x6);
									}
									let t257 = x15 | t247;
									x15 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t257[r], x15[r])));
									let t258: R<1> = R([vandq_u32(t238[0], live[0])]);
									let t259 = x38;
									x38 = R([vsubq_u32(x38[0], t258[0])]);
								}
							}
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t167[0], live[0]), t168[0])]);
						let t261 = x30;
						x30 = R([vsubq_u32(x30[0], t260[0])]);
					}
					res = R(core::array::from_fn(|r| vbslq_u32(t135[0], x15[r], res[r])));
					live = R([vbicq_u32(live[0], t135[0])]);
				}
				let t262: R<1> = R([vandq_u32(t130[0], live[0])]);
				if any(&t262) {
					let t263: R<1> = R([vcgtq_u32(x8[0], t0[0])]);
					let t264: R<1> = R([vandq_u32(t262[0], t263[0])]);
					if any(&t264) {
						let t265: R<1>;
						let t266 = bits(&t264);
						if t266.count_ones() <= 2 {
							let t267 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t268 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let mut t269 = [0u32; 16];
							let mut t270 = t266;
							while t270 != 0 {
								let j = t270.trailing_zeros() as usize;
								t270 &= t270 - 1;
								let t271 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t267[j], t268[j]);
								t269[j] = t271;
							}
							t265 = core::mem::transmute::<[u32; 16], R<1>>(t269);
						} else {
							t265 = iececff687b497605(l, lid0, t264, x6, x8);
						}
						x40 = t265;
						let t272: R<1>;
						let t273 = bits(&t264);
						if t273.count_ones() <= 2 {
							let t274 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t275 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let t276 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let mut t277 = [0u32; 16];
							let mut t278 = t273;
							while t278 != 0 {
								let j = t278.trailing_zeros() as usize;
								t278 &= t278 - 1;
								let t279 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t274[j], t275[j], t276[j]);
								t277[j] = t279;
							}
							t272 = core::mem::transmute::<[u32; 16], R<1>>(t277);
						} else {
							t272 = i1c9ed8de3e5281ed(l, lid0, t264, x6, x8, x25);
						}
						x41 = t272;
						let mut t280 = t264;
						loop {
							let t281: R<1> = R([vcltq_u32(x40[0], x41[0])]);
							t280 = R([vandq_u32(t280[0], t281[0])]);
							if !any(&t280) { break; }
							let t282: R<1> = R([x40[0]]);
							let t283: R<1> = R([x8[0]]);
							let t284 = cat_w(t282, Z1) * cat_w(t283, Z1);
							let t285 = iota(x3i);
							let t286 = ix_on(t280, t285);
							let t287 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t286, 32);
							let t288 = ix_on(t280, t285);
							let t289 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t288, 32);
							let t290: R<1> = R([vmulq_u32(x40[0], t289[0])]);
							let t291: R<1> = R([vaddq_u32(t287[0], t290[0])]);
							let t292: R<1> = R([t291[0]]);
							let t293 = x24 + cat_w(t292, Z1);
							let t294 = lda_u64(t293, t280);
							let t295 = t294 - x12;
							let t296: R<2>;
							let t297 = bits(&t280);
							if t297.count_ones() <= 2 {
								let t298 = core::mem::transmute::<R<2>, [u32; 32]>(t284);
								let t299 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
								let t300 = core::mem::transmute::<R<2>, [u32; 32]>(t295);
								let t301 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t302 = [0u32; 32];
								let mut t303 = t297;
								while t303 != 0 {
									let j = t303.trailing_zeros() as usize;
									t303 &= t303 - 1;
									let t304 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t298[16 + j] as u64) << 32 | t298[j] as u64, t299[j], (t300[16 + j] as u64) << 32 | t300[j] as u64, t301[j]);
									let t305: u64 = t304;
									t302[j] = t305 as u32;
									t302[16 + j] = (t305 >> 32) as u32;
								}
								t296 = core::mem::transmute::<[u32; 32], R<2>>(t302);
							} else {
								t296 = i23cab893f6e9a37b(l, lid0, t280, t284, x8, t295, x6);
							}
							let t306 = x15 | t296;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t280[0], t306[r], x15[r])));
							let t307: R<1> = R([vandq_u32(t280[0], live[0])]);
							let t308: R<1> = R([vaddq_u32(x40[0], t25[0])]);
							let t309 = x40;
							x40 = t308;
						}
					}
					let t310: R<2>;
					let t311 = bits(&t262);
					if t311.count_ones() <= 2 {
						let t312 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t313 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t314 = [0u32; 32];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = i0923fb02808295b1(l, lid0, splat(u32::MAX), (t312[j] as usize).wrapping_mul(1) as u64, t313[j]);
							let t317: u64 = t316;
							t314[j] = t317 as u32;
							t314[16 + j] = (t317 >> 32) as u32;
						}
						t310 = core::mem::transmute::<[u32; 32], R<2>>(t314);
					} else {
						let t318 = cat_w(lo(x25), Z1);
						t310 = i2ce8e3cd9b29000f(l, lid0, t262, t318, x8);
					}
					x42 = t310 * splat64(64u64);
					let t319: R<1> = R([vshlq_n_u32::<6>(x6[0])]);
					let t320: R<1> = R([vshrq_n_u32::<26>(x6[0])]);
					x43 = cat_w(t319, t320);
					let t321 = x43 + splat64(64u64);
					let t322 = ge64(x42, t321);
					let t323: R<1> = R([vandq_u32(t262[0], t322[0])]);
					{
						res = R(core::array::from_fn(|r| vbslq_u32(t323[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t323[0])]);
					}
					let t324: R<1> = R([vandq_u32(t262[0], live[0])]);
					if any(&t324) {
						let t325 = lt64(x42, x43);
						let mut t326 = Z1;
						let t327: R<1> = R([vandq_u32(t324[0], t325[0])]);
						let t328: R<1> = R([vbicq_u32(t324[0], t325[0])]);
						{
							let t329 = x43 - x42;
							let (mut t330xl, mut t330xh, mut t330yl, mut t330yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
							vst1q_u32(t330xl.as_mut_ptr().add(0), t329[0]); vst1q_u32(t330xh.as_mut_ptr().add(0), t329[1]); vst1q_u32(t330yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t330yh.as_mut_ptr().add(0), Z);
							for j in 0..16 { let q = (((t330xh[j] as u64) << 32 | t330xl[j] as u64) as u64).checked_div(((t330yh[j] as u64) << 32 | t330yl[j] as u64) as u64).unwrap_or(0) as u64; t330xl[j] = q as u32; t330xh[j] = (q >> 32) as u32; }
							let t331: R<1> = R([vld1q_u32(t330xl.as_ptr().add(0))]);
							let t332: R<1> = R([vld1q_u32(t330xh.as_ptr().add(0))]);
							let t333 = cat_w(t331, t332);
							let t334: R<1> = R([t333[0]]);
							t326 = R([vbslq_u32(t327[0], t334[0], t326[0])]);
						}
						{
							t326 = R([vbslq_u32(t328[0], t0[0], t326[0])]);
						}
						x44 = t326;
						let t335 = x43 + splat64(63u64);
						let t336 = t335 - x42;
						let (mut t337xl, mut t337xh, mut t337yl, mut t337yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t337xl.as_mut_ptr().add(0), t336[0]); vst1q_u32(t337xh.as_mut_ptr().add(0), t336[1]); vst1q_u32(t337yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t337yh.as_mut_ptr().add(0), Z);
						for j in 0..16 { let q = (((t337xh[j] as u64) << 32 | t337xl[j] as u64) as u64).checked_div(((t337yh[j] as u64) << 32 | t337yl[j] as u64) as u64).unwrap_or(0) as u64; t337xl[j] = q as u32; t337xh[j] = (q >> 32) as u32; }
						let t338: R<1> = R([vld1q_u32(t337xl.as_ptr().add(0))]);
						let t339: R<1> = R([vld1q_u32(t337xh.as_ptr().add(0))]);
						let t340 = cat_w(t338, t339);
						let t341: R<1> = R([t340[0]]);
						let t342: R<1> = R([vaddq_u32(t341[0], t25[0])]);
						let t343: R<1>;
						let t344 = bits(&t324);
						if t344.count_ones() <= 2 {
							let t345 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t346 = core::mem::transmute::<R<1>, [u32; 16]>(t342);
							let mut t347 = [0u32; 16];
							let mut t348 = t344;
							while t348 != 0 {
								let j = t348.trailing_zeros() as usize;
								t348 &= t348 - 1;
								let t349 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), t345[j], t346[j]);
								t347[j] = t349;
							}
							t343 = core::mem::transmute::<[u32; 16], R<1>>(t347);
						} else {
							t343 = i64966da535ac2d9c(l, lid0, t324, x25, t342);
						}
						x45 = t343;
						x46 = x44;
						let mut t350 = t324;
						loop {
							let t351: R<1> = R([vcltq_u32(x46[0], x45[0])]);
							t350 = R([vandq_u32(t350[0], t351[0])]);
							if !any(&t350) { break; }
							let t352 = iota(x3i);
							let t353 = ix_on(t350, t352);
							let t354 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t353, 32);
							let t355 = ix_on(t350, t352);
							let t356 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t355, 32);
							let t357: R<1> = R([vmulq_u32(x46[0], t356[0])]);
							x47 = R([vaddq_u32(t354[0], t357[0])]);
							let t358: R<1> = R([vaddq_u32(x47[0], t6[0])]);
							let t359: R<1> = R([t358[0]]);
							let t360 = x24 + cat_w(t359, Z1);
							let t361 = lda_u64(t360, t350);
							let t362: R<1> = R([x47[0]]);
							let t363 = x24 + cat_w(t362, Z1);
							let t364 = lda_u64(t363, t350);
							let t365 = t361 - t364;
							let t366: R<1>;
							let t367 = bits(&t350);
							if t367.count_ones() <= 2 {
								let t368 = core::mem::transmute::<R<2>, [u32; 32]>(t365);
								let mut t369 = [0u32; 16];
								let mut t370 = t367;
								while t370 != 0 {
									let j = t370.trailing_zeros() as usize;
									t370 &= t370 - 1;
									let t371 = ib888c62cc25f3a1c(l, lid0, splat(u32::MAX), (t368[16 + j] as u64) << 32 | t368[j] as u64);
									t369[j] = t371;
								}
								t366 = core::mem::transmute::<[u32; 16], R<1>>(t369);
							} else {
								t366 = i998f3cd8644295dd(l, lid0, t350, t365);
							}
							x48 = t366;
							let t372 = splat(48u32);
							let t373: R<1> = R([vaddq_u32(x47[0], t372[0])]);
							let t374: R<1> = R([t373[0]]);
							let t375 = x24 + cat_w(t374, Z1);
							let t376 = lda_u64(t375, t350);
							let t377 = shl64(t376, 7u64 as u32);
							let t378: R<1> = R([x48[0]]);
							x49 = t377 | cat_w(t378, Z1);
							let t379: R<1> = R([x46[0]]);
							let t380: R<1> = R([x10[0]]);
							let t381 = cat_w(t379, Z1) * cat_w(t380, Z1);
							let t382 = x42 + t381;
							let t383: R<2>;
							let t384 = bits(&t350);
							if t384.count_ones() <= 2 {
								let t385 = core::mem::transmute::<R<2>, [u32; 32]>(t382);
								let t386 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
								let t387 = core::mem::transmute::<R<2>, [u32; 32]>(x49);
								let t388 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t389 = [0u32; 32];
								let mut t390 = t384;
								while t390 != 0 {
									let j = t390.trailing_zeros() as usize;
									t390 &= t390 - 1;
									let t391 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t385[16 + j] as u64) << 32 | t385[j] as u64, t386[j], (t387[16 + j] as u64) << 32 | t387[j] as u64, t388[j]);
									let t392: u64 = t391;
									t389[j] = t392 as u32;
									t389[16 + j] = (t392 >> 32) as u32;
								}
								t383 = core::mem::transmute::<[u32; 32], R<2>>(t389);
							} else {
								t383 = i23cab893f6e9a37b(l, lid0, t350, t382, x10, x49, x6);
							}
							let t393 = x15 | t383;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t350[0], t393[r], x15[r])));
							let t394: R<1> = R([vandq_u32(t350[0], live[0])]);
							let t395: R<1> = R([vaddq_u32(x46[0], t25[0])]);
							let t396 = x46;
							x46 = t395;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t324[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t324[0])]);
					}
				}
			}
			if any(&live) {
				let t397 = splat(5u32);
				let t398: R<1> = R([vceqq_u32(x7[0], t397[0])]);
				let t399: R<1> = R([vandq_u32(live[0], t398[0])]);
				if any(&t399) {
					let t400 = iota(x0i);
					let t401 = ix_on(t399, t400);
					let t402 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t401, 352);
					let t403 = ix_on(t399, t400);
					let t404 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(56u64 as usize) as *const u8, t403, 352);
					let t405: R<1> = R([t404[0]]);
					let t406 = t402 + cat_w(t405, Z1);
					let t407: R<1> = R([vmulq_u32(t6[0], x5[0])]);
					let t408 = ix_on(t399, t400);
					let t409 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(64u64 as usize) as *const u8, t408, 352);
					let t410: R<1> = R([vmulq_u32(t407[0], t409[0])]);
					let t411: R<1> = R([t410[0]]);
					x50 = t406 + cat_w(t411, Z1);
					let t412 = addrs_w(x50, t399);
					let t413: R<1> = R([vceqq_u32(x4[0], t25[0])]);
					let t414: R<1> = R([vandq_u32(t399[0], t413[0])]);
					if any(&t414) {
						let t415: R<1>;
						let t416 = bits(&t414);
						if t416.count_ones() <= 2 {
							let t417 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t418 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let mut t419 = [0u32; 16];
							let mut t420 = t416;
							while t420 != 0 {
								let j = t420.trailing_zeros() as usize;
								t420 &= t420 - 1;
								let t421 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t417[j], t418[j]);
								t419[j] = t421;
							}
							t415 = core::mem::transmute::<[u32; 16], R<1>>(t419);
						} else {
							t415 = iececff687b497605(l, lid0, t414, x6, x8);
						}
						x51 = t415;
						let t422: R<1>;
						let t423 = bits(&t414);
						if t423.count_ones() <= 2 {
							let t424 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t425 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let t426 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
							let mut t427 = [0u32; 16];
							let mut t428 = t423;
							while t428 != 0 {
								let j = t428.trailing_zeros() as usize;
								t428 &= t428 - 1;
								let t429 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t424[j], t425[j], t426[j]);
								t427[j] = t429;
							}
							t422 = core::mem::transmute::<[u32; 16], R<1>>(t427);
						} else {
							t422 = i1c9ed8de3e5281ed(l, lid0, t414, x6, x8, x11);
						}
						x52 = t422;
						let mut t430 = t414;
						loop {
							let t431: R<1> = R([vcltq_u32(x51[0], x52[0])]);
							t430 = R([vandq_u32(t430[0], t431[0])]);
							if !any(&t430) { break; }
							let t432: R<1> = R([x51[0]]);
							let t433: R<1> = R([x8[0]]);
							let t434 = cat_w(t432, Z1) * cat_w(t433, Z1);
							let t435: R<1> = R([vmulq_u32(t6[0], x51[0])]);
							let t436: R<1> = R([t435[0]]);
							let t437 = x50 + cat_w(t436, Z1);
							let t438 = lda_u64(t437, t430);
							let t439 = t438 - x12;
							let t440: R<2>;
							let t441 = bits(&t430);
							if t441.count_ones() <= 2 {
								let t442 = core::mem::transmute::<R<2>, [u32; 32]>(t434);
								let t443 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
								let t444 = core::mem::transmute::<R<2>, [u32; 32]>(t439);
								let t445 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t446 = [0u32; 32];
								let mut t447 = t441;
								while t447 != 0 {
									let j = t447.trailing_zeros() as usize;
									t447 &= t447 - 1;
									let t448 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t442[16 + j] as u64) << 32 | t442[j] as u64, t443[j], (t444[16 + j] as u64) << 32 | t444[j] as u64, t445[j]);
									let t449: u64 = t448;
									t446[j] = t449 as u32;
									t446[16 + j] = (t449 >> 32) as u32;
								}
								t440 = core::mem::transmute::<[u32; 32], R<2>>(t446);
							} else {
								t440 = i23cab893f6e9a37b(l, lid0, t430, t434, x8, t439, x6);
							}
							let t450 = x15 | t440;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t430[0], t450[r], x15[r])));
							let t451: R<1> = R([vandq_u32(t430[0], live[0])]);
							let t452: R<1> = R([vaddq_u32(x51[0], t25[0])]);
							let t453 = x51;
							x51 = t452;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t414[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t414[0])]);
					}
					let t454: R<1> = R([vandq_u32(t399[0], live[0])]);
					if any(&t454) {
						let t455: R<1>;
						let t456 = bits(&t454);
						if t456.count_ones() <= 2 {
							let t457 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t458 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let mut t459 = [0u32; 16];
							let mut t460 = t456;
							while t460 != 0 {
								let j = t460.trailing_zeros() as usize;
								t460 &= t460 - 1;
								let t461 = icbc7c08dd4988d52(l, lid0, splat(u32::MAX), t457[j], t458[j]);
								t459[j] = t461;
							}
							t455 = core::mem::transmute::<[u32; 16], R<1>>(t459);
						} else {
							t455 = iececff687b497605(l, lid0, t454, x6, x10);
						}
						x53 = t455;
						let t462: R<1>;
						let t463 = bits(&t454);
						if t463.count_ones() <= 2 {
							let t464 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t465 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let t466 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t467 = [0u32; 16];
							let mut t468 = t463;
							while t468 != 0 {
								let j = t468.trailing_zeros() as usize;
								t468 &= t468 - 1;
								let t469 = i9aadf7d144cc37b5(l, lid0, splat(u32::MAX), t464[j], t465[j], t466[j]);
								t467[j] = t469;
							}
							t462 = core::mem::transmute::<[u32; 16], R<1>>(t467);
						} else {
							t462 = i1c9ed8de3e5281ed(l, lid0, t454, x6, x10, x9);
						}
						x54 = t462;
						let mut t470 = t454;
						loop {
							let t471: R<1> = R([vcltq_u32(x53[0], x54[0])]);
							t470 = R([vandq_u32(t470[0], t471[0])]);
							if !any(&t470) { break; }
							x55 = i02a166c74ab6872d(l, lid0, t470, x0b, x0i, x3b, x3i, x53);
							x56 = t0;
							x57 = x11;
							let mut t472 = t470;
							loop {
								let t473: R<1> = R([vcltq_u32(x56[0], x57[0])]);
								t472 = R([vandq_u32(t472[0], t473[0])]);
								if !any(&t472) { break; }
								let t474 = bits(&t472);
								if t474.count_ones() <= 2 {
									let mut t475 = t474;
									while t475 != 0 {
										let j = t475.trailing_zeros() as usize;
										t475 &= t475 - 1;
										let t476 = core::mem::transmute::<R<2>, [u32; 32]>(x50);
										let mut x50_j: *const u8 = ((t476[16 + j] as u64) << 32 | t476[j] as u64) as usize as *const u8;
										let t477 = core::mem::transmute::<R<2>, [u32; 32]>(x55);
										let mut x55_j: i64 = ((t477[16 + j] as u64) << 32 | t477[j] as u64) as i64;
										let t478 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
										let mut x56_j: u32 = t478[j];
										let t479 = core::mem::transmute::<R<1>, [u32; 16]>(x57);
										let mut x57_j: u32 = t479[j];
										let t480 = core::mem::transmute::<R<1>, [u32; 16]>(x58);
										let mut x58_j: u32 = t480[j];
										loop {
											if !(x56_j < x57_j) { break; }
											x58_j = x56_j.wrapping_add(x57_j).checked_div(2u32).unwrap_or(0);
											if (((x50_j.wrapping_add((((8u32).wrapping_mul(x58_j)) as u64) as usize) as *const i64).read_unaligned()) < (x55_j)) {
												x56_j = x58_j.wrapping_add(1u32);
											} else {
												x57_j = x58_j;
											}
										}
										let mut t481 = words1(x56);
										t481[j] = x56_j as u32;
										x56 = regs1(t481);
										let mut t482 = words1(x57);
										t482[j] = x57_j as u32;
										x57 = regs1(t482);
										let mut t483 = words1(x58);
										t483[j] = x58_j as u32;
										x58 = regs1(t483);
									}
									break;
								}
								let t484: R<1> = R([vaddq_u32(x56[0], x57[0])]);
								x58 = R([vshlq_u32(t484[0], vdupq_n_s32(-1))]);
								let t485: R<1> = R([vmulq_u32(t6[0], x58[0])]);
								let t486: R<1> = R([t485[0]]);
								let t487 = x50 + cat_w(t486, Z1);
								let t488 = lda_u64(t487, t472);
								let t489 = lt64s(t488, x55);
								let t490: R<1> = R([vandq_u32(t472[0], t489[0])]);
								{
									let t491: R<1> = R([vaddq_u32(x58[0], t25[0])]);
									x56 = R([vbslq_u32(t490[0], t491[0], x56[0])]);
								}
								let t492: R<1> = R([vbicq_u32(t472[0], t489[0])]);
								{
									x57 = R([vbslq_u32(t492[0], x58[0], x57[0])]);
								}
							}
							let t493: R<1> = R([x53[0]]);
							let t494: R<1> = R([x10[0]]);
							let t495 = cat_w(t493, Z1) * cat_w(t494, Z1);
							let t496: R<2>;
							let t497 = bits(&t470);
							if t497.count_ones() <= 2 {
								let t498 = core::mem::transmute::<R<2>, [u32; 32]>(t495);
								let t499 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
								let t500 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
								let t501 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t502 = [0u32; 32];
								let mut t503 = t497;
								while t503 != 0 {
									let j = t503.trailing_zeros() as usize;
									t503 &= t503 - 1;
									let t504 = if92f26b78b5905cb(l, lid0, splat(u32::MAX), (t498[16 + j] as u64) << 32 | t498[j] as u64, t499[j], (t500[j] as usize).wrapping_mul(1) as u64, t501[j]);
									let t505: u64 = t504;
									t502[j] = t505 as u32;
									t502[16 + j] = (t505 >> 32) as u32;
								}
								t496 = core::mem::transmute::<[u32; 32], R<2>>(t502);
							} else {
								let t506 = cat_w(lo(x56), Z1);
								t496 = i23cab893f6e9a37b(l, lid0, t470, t495, x10, t506, x6);
							}
							let t507 = x15 | t496;
							x15 = R(core::array::from_fn(|r| vbslq_u32(t470[0], t507[r], x15[r])));
							let t508: R<1> = R([vandq_u32(t470[0], live[0])]);
							let t509: R<1> = R([vaddq_u32(x53[0], t25[0])]);
							let t510 = x53;
							x53 = t509;
						}
						res = R(core::array::from_fn(|r| vbslq_u32(t454[0], x15[r], res[r])));
						live = R([vbicq_u32(live[0], t454[0])]);
					}
				}
				if any(&live) {
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t24[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `seq_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02a166c74ab6872d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i6a3153307fbdb636(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13: R<1> = R([vcgeq_u32(t11[0], t12[0])]);
		let t14 = iff38a2b3372a4841(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let mut t20 = [0u32; 32];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), t17[j], ((t18[16 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[16 + j] = (t23 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			t15 = i612bc30ef97ed4f9(l, lid0, t6, t9, x3, t14);
		}
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t15[r], t5[r])));
	}
	{
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x3[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `sk_cell`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02c133942fbd0384(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x1) < (32u32)) {
		t0 = x1;
	} else {
		t0 = 32u32;
	}
	res = x0.wrapping_mul(32u32).wrapping_add(t0).wrapping_sub(1u32);
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02e5ae8359211b98(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	loop {
		let t4: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
		if !any(&t5) { break; }
		let t6: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t6[0], vdupq_n_s32(-1))]);
		let t7: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12: R<1> = R([vcltq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = R([vaddq_u32(x6[0], t14[0])]);
		} else {
			x5 = x6;
		}
	}
	let t15: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t16: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t17: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21: R<1> = R([vceqq_u32(t20[0], x1[0])]);
	let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
	let mut t23 = Z2;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t27: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t29[r], t23[r])));
	}
	{
		let t30 = splat64(0u64);
		t23 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t30[r], t23[r])));
	}
	res = t23;
	return res;
}

/// `consolidate_segments_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02fd929caddd7df2(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = i7fb54eae4240f8ad(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i9f1df5d194b99a0f(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i45085018ed070cf7(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `text_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i030a5145c31ae5bb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = i934729109d25be14(l, lid0, live, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
		(x0.wrapping_add(32usize) as *mut u32).write_unaligned(t0);
		(x0.wrapping_add(36usize) as *mut u32).write_unaligned(0u32);
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (0u32)) {
			res = -1i32;
			return res;
		}
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (4294967295u32)) {
			res = -2i32;
			return res;
		}
	}
	let t1 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	(x0.wrapping_add(36usize) as *mut u32).write_unaligned((x0.wrapping_add(36usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_shr(8u32.wrapping_mul(t1) as u32) & 255u32) as i32;
	return res;
}

/// `consolidate_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0344a04c1ce0e66b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = iffc0dea497817942(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = iffc0dea497817942(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i038efe0b189c8eaa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `semi_change_clear_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03bf06b4057086b5(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12: u32;
		if ((((((arg2.wrapping_add(60usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != (0u32)) {
			let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t12 = ib59470767bced6f5(l, lid0, live, t13);
		} else {
			t12 = 0u32;
		}
		let t14 = splat(t12);
		let t15: R<1> = R([vcltq_u32(t1[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		{
			let t17: R<2>;
			let t18 = bits(&t16);
			if t18.count_ones() <= 2 {
				let mut t19 = [0u32; 32];
				let mut t20 = t18;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t22: u64 = t21 as usize as u64;
					t19[j] = t22 as u32;
					t19[16 + j] = (t22 >> 32) as u32;
				}
				t17 = core::mem::transmute::<[u32; 32], R<2>>(t19);
			} else {
				let t23 = i3263a9b19f7c8ac8(l, lid0, t16, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t17 = splat64(t23 as usize as u64);
			}
			let t24: R<2>;
			let t25 = bits(&t16);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 32];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[16 + j] = (t29 >> 32) as u32;
				}
				t24 = core::mem::transmute::<[u32; 32], R<2>>(t26);
			} else {
				let t30 = i3263a9b19f7c8ac8(l, lid0, t16, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31 = t24 + splat64(616u64);
			let t32 = lda_u32(t31, t16);
			let t33: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t34: R<1> = R([vaddq_u32(t32[0], t33[0])]);
			let t35: R<1> = R([t34[0]]);
			let t36 = t17 + cat_w(t35, Z1);
			let t37 = Z1;
			sta_u32(t36, t16, t37);
		}
		let t38: u32;
		if ((((((arg2.wrapping_add(60usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != (0u32)) {
			let t39 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t38 = ib59470767bced6f5(l, lid0, live, t39);
		} else {
			t38 = 0u32;
		}
		let t40 = splat(t38);
		let t41: R<1> = R([vcltq_u32(t1[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		{
			let t43: R<2>;
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = [0u32; 32];
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t48: u64 = t47 as usize as u64;
					t45[j] = t48 as u32;
					t45[16 + j] = (t48 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t49 = i3263a9b19f7c8ac8(l, lid0, t42, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t43 = splat64(t49 as usize as u64);
			}
			let t50: R<2>;
			let t51 = bits(&t42);
			if t51.count_ones() <= 2 {
				let mut t52 = [0u32; 32];
				let mut t53 = t51;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t55: u64 = t54 as usize as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t50 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				let t56 = i3263a9b19f7c8ac8(l, lid0, t42, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t50 = splat64(t56 as usize as u64);
			}
			let t57 = t50 + splat64(616u64);
			let t58 = lda_u32(t57, t42);
			let t59: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t60: R<1> = R([vaddq_u32(t58[0], t59[0])]);
			let t61: R<1> = R([t60[0]]);
			let t62 = t43 + cat_w(t61, Z1);
			let t63 = Z1;
			sta_u32(t62, t42, t63);
		}
	}
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0428a7fce19e4568(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x1))));
}

/// `text_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i043b9df691044633(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 40);
	let t5: R<1> = R([vceqq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7: R<1>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11: *const u8 = (x0b.wrapping_add(24u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t12: *const u8 = (x0b.wrapping_add(28u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t13 = i934729109d25be14(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t11, t12);
				t9[j] = t13;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			t7 = icf84b48cbd84a746(l, lid0, t6, x0b, x0i, x0b.wrapping_add(24u64 as usize), x0i, x0b.wrapping_add(28u64 as usize), x0i);
		}
		let t14 = words1(t0);
		stj_u32(t6, t7, |j| (x0b.wrapping_add(32u64 as usize) as *mut u8).add(t14[j] as usize * 40));
		let t15 = Z1;
		let t16 = words1(t0);
		stj_u32(t6, t15, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t16[j] as usize * 40));
		let t17 = ix_on(t6, t0);
		let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 40);
		let t19: R<1> = R([vceqq_u32(t18[0], t15[0])]);
		let t20: R<1> = R([vandq_u32(t6[0], t19[0])]);
		{
			let t21 = splat((-1i32) as u32);
			res = R([vbslq_u32(t20[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		let t22: R<1> = R([vandq_u32(t6[0], live[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t23, 40);
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t22[0], t26[0])]);
			{
				let t28 = splat((-2i32) as u32);
				res = R([vbslq_u32(t27[0], t28[0], res[0])]);
				live = R([vbicq_u32(live[0], t27[0])]);
			}
		}
	}
	if any(&live) {
		let t29 = ix_on(live, t0);
		let t30 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t31, 40);
		let t33 = t32;
		let t34 = splat(1u32);
		let t35: R<1> = R([vaddq_u32(t32[0], t34[0])]);
		let t36 = words1(t0);
		stj_u32(live, t35, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t36[j] as usize * 40));
		let t37 = splat(8u32);
		let t38: R<1> = R([vmulq_u32(t37[0], t33[0])]);
		let t39: R<1> = R([vshlq_u32(t30[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t38[0], vdupq_n_u32(31)))))]);
		let t40 = splat(255u32);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04413c2151f27d1a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 208] {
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
	let t4 = i3263a9b19f7c8ac8(l, lid0, live, x0, x5_0);
	let t5 = i9d717b69ec7f538a(l, lid0, live, t4);
	let t6: u32;
	if t5 {
		t6 = 344u32;
	} else {
		t6 = 432u32;
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(t3.wrapping_add((t6 as u64) as usize));
	((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(0u32);
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t7 = i0e3fe6cefe973e8f(l, lid0, live, x0, x6);
		let t8 = i5778e131cb2a4e89(l, lid0, live, t7.as_ptr());
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub((t7.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()).wrapping_add(t8)));
		x6 = (t7.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
		let t9 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `merge_encruns_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i044a25cea3dbe2ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = if9ee2fac816f33cf(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `digest_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04dc1a215280acfd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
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
		let t4 = ld_u64(x1b as *const u8, t3, 104);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 104);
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
		let t20 = ld_u64(x1b as *const u8, t19, 104);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 104);
		let t23: R<1> = R([vshlq_u32(x2[0], vdupq_n_s32(-6))]);
		let t24 = splat(8u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(t22[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = t20 + cat_w(t27, Z1);
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 104);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 104);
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

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04e1099cdc922ba9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = x3.wrapping_shr(3u32 as u32);
	x5 = i563346415aad46c3(l, lid0, live, x0, x1, x2, x4);
	x6 = x4.wrapping_mul(8u32);
	x7 = x3.wrapping_sub(x6);
	if ((x7) == (0u32)) {
		res = x5 as u32;
		return res;
	}
	let t0 = ic98fe408eba121a3(l, lid0, live, x0, x1, x2, 1u32);
	if ((t0) == (1u32)) {
		let t1 = ia70517574e3027a4(l, lid0, live, x0, x1, x2, 2u32, x6.wrapping_shr(10u32 as u32));
		x8 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(t1), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x6 & 1023u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(8u32)).0;
		x9 = (!0u64).wrapping_shr((7u32.wrapping_sub(x7).wrapping_mul(8u32) as u64) as u32) & (!255u64);
		x8 = x8 & x9;
		x10 = !x8;
		x11 = (!((x10 & 9187201950435737471u64).wrapping_add(9187201950435737471u64) | x10)) & 9259542123273814144u64;
		if ((((x11) & (x9))) == (0u64)) {
			x8 = (x8 & 71777214294589695u64).wrapping_add(x8.wrapping_shr(8u64 as u32) & 71777214294589695u64);
			x8 = (x8 & 281470681808895u64).wrapping_add(x8.wrapping_shr(16u64 as u32) & 281470681808895u64);
			x8 = (x8 & 4294967295u64).wrapping_add(x8.wrapping_shr(32u64 as u32));
			res = x5.wrapping_add(x8) as u32;
			return res;
		}
	}
	x12 = x5;
	x13 = x6.wrapping_add(1u32);
	loop {
		if !(x13 <= x3) { break; }
		let t2 = ie399122d2f4d2098(l, lid0, live, x0, x1, x2, 1u32, x13);
		x12 = x12.wrapping_add(t2);
		let t3 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	res = x12 as u32;
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04f0ed898ef29e43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	ib6e5a194c415317a(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `i128_pick`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04fd684fac7dfa1c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> [[u8; 16]; 16] {
	let [mut x3_0, mut x3_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let mut t0 = Z2;
	let t1: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t1) {
		let t3 = iota(x1i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x1b as *const u8, t4, 16);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t5[r], t0[r])));
	}
	if any(&t2) {
		let t6 = iota(x2i);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u64(x2b as *const u8, t7, 88);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t8[r], t0[r])));
	}
	x3_0 = t0;
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t10) {
		let t12 = iota(x1i);
		let t13 = ix_on(t10, t12);
		let t14 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t13, 16);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], t9[r])));
	}
	if any(&t11) {
		let t15 = iota(x2i);
		let t16 = ix_on(t11, t15);
		let t17 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t16, 88);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t17[r], t9[r])));
	}
	x3_8 = t9;
	let mut t18 = [[0u8; 16]; 16];
	let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
	let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
	for j in 0..16 { (t18[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t19[16 + j] as u64) << 32 | t19[j] as u64); (t18[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t20[16 + j] as u64) << 32 | t20[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ix_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05104b8ef7cf9976(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z1; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 280);
	let mut t3x = [0u32; 16];
	let mut t3y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(16 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 280);
	let mut t6x = [0u32; 16];
	let mut t6y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(16 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(16 * r), t5[r]); }
	for j in 0..16 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 280);
		let t12: R<1> = R([vcgeq_u32(x3[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(184u64 as usize) as *const u8, t14, 280);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 280);
			let t18: R<1> = R([vsubq_u32(x3[0], t17[0])]);
			let t19: R<1>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t18);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				t19 = icc902e6f7f316a22(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 280);
			let mut t28x = [0u32; 16];
			let mut t28y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t28x.as_mut_ptr().add(16 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(16 * r), t27[r]); }
			for j in 0..16 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<1> = R([vld1q_u32(t28x.as_ptr().add(0))]);
			x6 = i2779350b1e93ebc4(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 280);
			let mut t32x = [0u32; 16];
			let mut t32y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t32x.as_mut_ptr().add(16 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(16 * r), t31[r]); }
			for j in 0..16 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<1> = R([vld1q_u32(t32x.as_ptr().add(0))]);
			x7 = i2779350b1e93ebc4(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t13[0], t34[0])]);
			let t37: R<1> = R([vbicq_u32(t13[0], t34[0])]);
			{
				let t38 = lt64s(x6, x7);
				let t39: R<1> = R([vshrq_n_u32::<31>(t38[0])]);
				t35 = R([vbslq_u32(t36[0], t39[0], t35[0])]);
			}
			{
				let t40: R<1> = R([vcltq_u32(x1[0], x2[0])]);
				let t41: R<1> = R([vshrq_n_u32::<31>(t40[0])]);
				t35 = R([vbslq_u32(t37[0], t41[0], t35[0])]);
			}
			let t42: R<1> = R([vtstq_u32(t35[0], t35[0])]);
			res = R([vbslq_u32(t13[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 280);
			let t45: R<1> = R([vcgeq_u32(x3[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 280);
				let t49 = splat(120u32);
				let t50: R<1> = R([vmulq_u32(x3[0], t49[0])]);
				x8 = R([vaddq_u32(t48[0], t50[0])]);
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 280);
				let t53 = Z1;
				let t54: R<1> = R([vaddq_u32(x8[0], t53[0])]);
				let t55: R<1> = R([t54[0]]);
				let t56 = t52 + cat_w(t55, Z1);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59: R<1> = R([vcltq_u32(t58[0], x9[0])]);
					t57 = R([vandq_u32(t57[0], t59[0])]);
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 280);
					let t62: R<1> = R([x8[0]]);
					let t63 = t61 + cat_w(t62, Z1);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 280);
					let mut t68x = [0u32; 16];
					let mut t68y = [0u32; 16];
					for r in 0..1 { vst1q_u32(t68x.as_mut_ptr().add(16 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(16 * r), t67[r]); }
					for j in 0..16 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<1> = R([vld1q_u32(t68x.as_ptr().add(0))]);
					x12 = i2779350b1e93ebc4(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 280);
					let mut t72x = [0u32; 16];
					let mut t72y = [0u32; 16];
					for r in 0..1 { vst1q_u32(t72x.as_mut_ptr().add(16 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(16 * r), t71[r]); }
					for j in 0..16 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<1> = R([vld1q_u32(t72x.as_ptr().add(0))]);
					x13 = i2779350b1e93ebc4(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75: R<1> = R([vandq_u32(t57[0], t74[0])]);
					{
						let t76 = lt64s(x12, x13);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
					}
					let t77: R<1> = R([vandq_u32(t57[0], live[0])]);
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = R([vandq_u32(t57[0], live[0])]);
				}
				let t79: R<1> = R([vandq_u32(t46[0], live[0])]);
				if any(&t79) {
					let t80: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(t79[0], t80[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 280);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 280);
				let t85 = splat(8u32);
				let t86: R<1> = R([vmulq_u32(t85[0], x1[0])]);
				let t87: R<1> = R([vaddq_u32(t84[0], t86[0])]);
				let t88: R<1> = R([t87[0]]);
				let t89 = t82 + cat_w(t88, Z1);
				let t90 = lda_u64(t89, live);
				let t91: R<1> = R([t90[0]]);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 280);
				x14 = R([vandq_u32(t91[0], t93[0])]);
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 280);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 280);
				let t98: R<1> = R([vmulq_u32(t85[0], x2[0])]);
				let t99: R<1> = R([vaddq_u32(t97[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t95 + cat_w(t100, Z1);
				let t102 = lda_u64(t101, live);
				let t103: R<1> = R([t102[0]]);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 280);
				x15 = R([vandq_u32(t103[0], t105[0])]);
				let t106: R<1> = R([vcneq_u32(x14[0], x15[0])]);
				let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
				{
					let t108: R<1> = R([vcltq_u32(x14[0], x15[0])]);
					res = R([vbslq_u32(t107[0], t108[0], res[0])]);
					live = R([vbicq_u32(live[0], t107[0])]);
				}
				if any(&live) {
					let t109: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(live[0], t109[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `sk_remove_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0543631bf7fc810c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i7f8593abc9257b6d(l, lid0, live, x3, x4, x8, 1u32);
		let t1 = i4d4e75b9d966e1fc(l, lid0, live, x1, x2, t0 as u32, x5);
		id3070e699dc39868(l, lid0, live, x0, t1, 1u64);
		let t2 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `chunks_hold`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0574360066bd113d(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = ib4bfce1b1ede9047(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `bloom_words`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05d2dbd38ed457a9(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	x2 = 1u32;
	loop {
		if !(x2 < x1) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

