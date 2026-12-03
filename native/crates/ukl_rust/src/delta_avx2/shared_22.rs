//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6781c27d460af23d(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = (*x0)[1];
	res = i6ce36a5e134b84ef(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), t1, x1);
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67de0410cd6ce7b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i69c307633b7a805b(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4: R<1>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = ie713fe6cb41d6eb5(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			let t17 = splat64(a1 as usize as u64);
			let t18 = splat(5u32);
			t10 = i5f3bdfadb926e537(l, lid0, live, t17, x3, t18);
		}
		let t19: R<1> = R([t10[0]]);
		x4 = R([vaddq_u32(t4[0], t19[0])]);
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), a1, t22[j], 3u32);
				let t26: u64 = t25 as u64;
				t23[j] = t26 as u32;
				t23[8 + j] = (t26 >> 32) as u32;
			}
			t20 = core::mem::transmute::<[u32; 16], R<2>>(t23);
		} else {
			let t27 = splat64(a1 as usize as u64);
			let t28 = splat(3u32);
			t20 = i5f3bdfadb926e537(l, lid0, live, t27, x3, t28);
		}
		x5 = R([t20[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t29 = live;
		loop {
			let t30: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t29 = R([vandq_u32(t29[0], t30[0])]);
			if !any(&t29) { break; }
			let t31: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
			i399dbabfb8ec6f3a(l, lid0, t29, a2, 1u32);
			let t32: R<2>;
			let t33 = bits(&t29);
			if t33.count_ones() <= 2 {
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t35 = [0u32; 16];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), a0, t34[j], 1u32);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t32 = core::mem::transmute::<[u32; 16], R<2>>(t35);
			} else {
				let t39 = splat64(a0 as usize as u64);
				let t40 = splat(1u32);
				t32 = i5f3bdfadb926e537(l, lid0, t29, t39, x8, t40);
			}
			let t41: R<1> = R([t32[0]]);
			let t42: R<1> = R([vcltq_u32(t41[0], x2[0])]);
			let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
			{
				let t44 = splat(1u32);
				let t45: R<1> = R([vaddq_u32(x8[0], t44[0])]);
				x6 = R([vbslq_u32(t43[0], t45[0], x6[0])]);
			}
			let t46: R<1> = R([vbicq_u32(t29[0], t42[0])]);
			{
				x7 = R([vbslq_u32(t46[0], x8[0], x7[0])]);
			}
		}
		let t47: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t48: R<1> = R([vcltq_u32(x6[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		let mut t50: R<1> = t48;
		if any(&t49) {
			let t51: R<2>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t54 = [0u32; 16];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), a0, t53[j], 1u32);
					let t57: u64 = t56 as u64;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t51 = core::mem::transmute::<[u32; 16], R<2>>(t54);
			} else {
				let t58 = splat64(a0 as usize as u64);
				let t59 = splat(1u32);
				t51 = i5f3bdfadb926e537(l, lid0, t49, t58, x6, t59);
			}
			let t60: R<1> = R([t51[0]]);
			let t61: R<1> = R([vceqq_u32(t60[0], x2[0])]);
			t50 = R([vbslq_u32(t49[0], t61[0], t50[0])]);
		}
		res = R([vbslq_u32(live[0], t50[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `seq_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67f919bc67d3b07b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i04601883ceb9c1e3(l, lid0, live, x0b, x0i, x1b, x1i, x2);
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
		let t14 = i3bbfba42b82c8d52(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(t9);
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
			let mut t20 = [0u32; 16];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), t17[j], ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t20);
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

/// `sk_page_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6872a027d986fbe8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i59dd0bb06de017a5(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `phase_enckeys`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i687384f65a022db5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z1; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 352);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 352);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x3 = R([vandq_u32(t8[0], vdupq_n_u32(1u32))]);
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 352);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(8 * r), t10[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	x4 = R([vshlq_u32(t12[0], vdupq_n_s32(-1))]);
	let t13 = i7aac5b1448583148(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = R([vmulq_u32(x2[0], t14[0])]);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	x7 = i64966da535ac2d9c(l, lid0, live, t17, t18);
	let t19: R<1> = R([vcgeq_u32(x6[0], x7[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	{
		live = R([vbicq_u32(live[0], t20[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		x8 = i67f919bc67d3b07b(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
		let t26 = i67f919bc67d3b07b(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = i8173a8c2b63de0e2(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29: R<1> = R([vcgtq_u32(x6[0], t21[0])]);
		let mut t30 = Z2;
		let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
		let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
		if any(&t31) {
			let t33: R<1> = R([vsubq_u32(x6[0], t24[0])]);
			let t34 = i67f919bc67d3b07b(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t34[r], t30[r])));
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t35[r], t30[r])));
		}
		x12 = t30;
		let t36 = i657546445d0f8f16(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i80c55c8148687ae7(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39: R<1> = R([vcltq_u32(x16[0], x7[0])]);
			t38 = R([vandq_u32(t38[0], t39[0])]);
			if !any(&t38) { break; }
			x17 = i67f919bc67d3b07b(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z2;
			let t42: R<1> = R([vandq_u32(t38[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t38[0], t40[0])]);
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t42[0], x17[r], t41[r])));
			}
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x10[r], t41[r])));
			}
			x10 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t41[r], x10[r])));
			let t44 = lt64s(x11, x17);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t38[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t38[0], t44[0])]);
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], x17[r], t45[r])));
			}
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], t45[r])));
			}
			x11 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t45[r], x11[r])));
			let t48: R<1> = R([vceqq_u32(x16[0], t21[0])]);
			let t49 = ne64(x17, x12);
			let t50: R<1> = R([vorrq_u32(t48[0], t49[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(t38[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(t38[0], t50[0])]);
			{
				t51 = R([vbslq_u32(t52[0], t24[0], t51[0])]);
			}
			{
				t51 = R([vbslq_u32(t53[0], t21[0], t51[0])]);
			}
			let t54: R<1> = R([vaddq_u32(x15[0], t51[0])]);
			x15 = R([vbslq_u32(t38[0], t54[0], x15[0])]);
			x12 = x17;
			let t55 = ie76baf3ba956a120(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 8];
			let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x13_0);
			let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x13_8);
			for j in 0..8 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = iaa4a33f2b90f3199(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t61[r], x13_0[r])));
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t63[r], x13_8[r])));
			let mut t64 = [[0u8; 16]; 8];
			let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x14_0);
			let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x14_8);
			for j in 0..8 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[8 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i4d053d48d59f3043(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t69[r], x14_0[r])));
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t71[r], x14_8[r])));
			let t72: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t73: R<1> = R([vaddq_u32(x16[0], t24[0])]);
			let t74 = x16;
			x16 = t73;
		}
		x19 = i6e2bee9bd2254070(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t75, 352);
		let t77: R<1> = R([x19[0]]);
		let t78 = t76 + cat_w(t77, Z1);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t79, 352);
		let t81 = splat(8u32);
		let t82: R<1> = R([vaddq_u32(x19[0], t81[0])]);
		let t83: R<1> = R([t82[0]]);
		let t84 = t80 + cat_w(t83, Z1);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t85, 352);
		let t87 = splat(16u32);
		let t88: R<1> = R([vaddq_u32(x19[0], t87[0])]);
		let t89: R<1> = R([t88[0]]);
		let t90 = t86 + cat_w(t89, Z1);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t91, 352);
		let t93 = splat(24u32);
		let t94: R<1> = R([vaddq_u32(x19[0], t93[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96 = t92 + cat_w(t95, Z1);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t97, 352);
		let t99 = splat(32u32);
		let t100: R<1> = R([vaddq_u32(x19[0], t99[0])]);
		let t101: R<1> = R([t100[0]]);
		let t102 = t98 + cat_w(t101, Z1);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t103, 352);
		let t105 = splat(40u32);
		let t106: R<1> = R([vaddq_u32(x19[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t104 + cat_w(t107, Z1);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t109, 352);
		let t111 = splat(56u32);
		let t112: R<1> = R([vaddq_u32(x19[0], t111[0])]);
		let t113: R<1> = R([t112[0]]);
		let t114 = t110 + cat_w(t113, Z1);
		sta_u32(t114, live, x15);
	}
}

/// `k0_total`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6874341529fc457a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ch_list_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68a0a3359dc84a1c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	if ((x2) == (2u32)) {
		res = 3u32;
		return res;
	}
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		t0 = 1u32;
	} else {
		t0 = 2u32;
	}
	res = t0;
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68a7b422a8f795be(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = (x7 as i32) as u32;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	x11 = x8.wrapping_mul(8u32);
	x12 = x10.wrapping_add(x11);
	x13 = x5;
	x14 = x13.wrapping_mul(120u32);
	x15 = x12.wrapping_add(x14);
	x16 = (x0.wrapping_add((x15.wrapping_add(40u32) as u64) as usize) as *const u32).read_unaligned();
	x17 = (x16 as i32) as u32;
	x18 = x15.wrapping_add(40u32);
	x19 = x18 & (18446744073709551612u64 as u32);
	x20 = x17.wrapping_mul(4u32);
	x21 = x19.wrapping_add(x20);
	x22 = x6;
	x23 = x22.wrapping_mul(4u32);
	x24 = x21.wrapping_add(x23);
	x25 = (x0.wrapping_add((x24 as u64) as usize) as *const u32).read_unaligned();
	res = x25;
	return res;
}

/// `refs_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68b20ff2edf0268e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_xwalk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68c9be467cb0be27(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x30, mut x31, mut x32, mut x35, mut x36] = [Z1; 27];
	let mut x19 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t10, 256);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 256);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t31, 256);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t33, 256);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t35, 256);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i1bd9421cf38d5430(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
			} else {
				t47 = i15a4da2c85c3af68(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t55, 256);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t64 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				t57 = i310f353900fe5226(l, lid0, t21, t56, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t66: R<1> = R([vandq_u32(t21[0], t65[0])]);
			if any(&t66) {
				let t67: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let mut t68 = Z1;
				let t69: R<1> = R([vandq_u32(t66[0], t67[0])]);
				let t70: R<1> = R([vbicq_u32(t66[0], t67[0])]);
				if any(&t69) {
					let t71 = i75b5b548e609495d(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = R([vbslq_u32(t69[0], t71[0], t68[0])]);
				}
				{
					t68 = R([vbslq_u32(t70[0], t6[0], t68[0])]);
				}
				res = R([vbslq_u32(t66[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t72: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t73, 256);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t83, 256);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t89);
				} else {
					t85 = i5fc9e3d704c246fd(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92: R<1> = R([vceqq_u32(x10[0], t7[0])]);
				let t93: R<1> = R([vandq_u32(x9[0], t92[0])]);
				let t94: R<1> = R([vandq_u32(t72[0], t93[0])]);
				{
					res = R([vbslq_u32(t94[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t94[0])]);
				}
				let t95: R<1> = R([vandq_u32(t72[0], live[0])]);
				if any(&t95) {
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t95[0], x9[0])]);
					let t98: R<1> = R([vbicq_u32(t95[0], x9[0])]);
					if any(&t97) {
						let t99: R<1>;
						let t100 = bits(&t97);
						if t100.count_ones() <= 2 {
							let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let mut t102 = [0u32; 8];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i399fca033f7575a0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t101[j]);
								t102[j] = vgetq_lane_u32::<0>(t104[0]);
							}
							t99 = core::mem::transmute::<[u32; 8], R<1>>(t102);
						} else {
							t99 = ie21f57b78b474b91(l, lid0, t97, x0b, x0i, x10);
						}
						t96 = R([vbslq_u32(t97[0], t99[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t105 = ix_on(t95, t0);
					let t106 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t105, 256);
					let t107: R<1>;
					let t108 = bits(&t95);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t114 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t113, t110[j]);
							t111[j] = t114;
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t111);
					} else {
						t107 = i310f353900fe5226(l, lid0, t95, t106, x0b.wrapping_add(208u64 as usize), x0i, x5);
					}
					x12 = t107;
					let t115 = ix_on(t95, t0);
					let t116 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t115, 256);
					let t117: R<1>;
					let t118 = bits(&t95);
					if t118.count_ones() <= 2 {
						let t119 = core::mem::transmute::<R<2>, [u32; 16]>(t116);
						let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t121 = [0u32; 8];
						let mut t122 = t118;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j]);
							t121[j] = t123;
						}
						t117 = core::mem::transmute::<[u32; 8], R<1>>(t121);
					} else {
						t117 = i4e7f85ed6c92bde8(l, lid0, t95, t116, x1);
					}
					let t124 = splat(3u32);
					let t125: R<1> = R([vceqq_u32(t117[0], t124[0])]);
					let t126: R<1> = R([vandq_u32(t95[0], t125[0])]);
					let mut t127: R<1> = t125;
					if any(&t126) {
						let t128 = ix_on(t126, t0);
						let t129 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t128, 256);
						let t130 = ix_on(t126, t0);
						let t131 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t130, 256);
						let t132 = ix_on(t126, t0);
						let t133 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t132, 256);
						let t134: R<1>;
						let t135 = bits(&t126);
						if t135.count_ones() <= 2 {
							let t136 = core::mem::transmute::<R<2>, [u32; 16]>(t131);
							let t137 = core::mem::transmute::<R<1>, [u32; 8]>(t133);
							let mut t138 = [0u32; 8];
							let mut t139 = t135;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
								t138[j] = t140;
							}
							t134 = core::mem::transmute::<[u32; 8], R<1>>(t138);
						} else {
							t134 = i5eb6b67aede8ef98(l, lid0, t126, t131, t133, t19);
						}
						let t141: R<1> = R([t134[0]]);
						let t142 = t129 + cat_w(t141, Z1);
						let t143 = lda_u32(t142, t126);
						let t144 = splat(0i32 as u32);
						let t145: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t143[0]), vreinterpretq_s32_u32(t144[0]))]);
						t127 = R([vbslq_u32(t126[0], t145[0], t127[0])]);
					}
					x13 = t127;
					let t146 = iabd3445ae54c6058(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = ic6ab53fcbc6a6b30(l, lid0, t95, t146.as_ptr() as *const u8, 0u32);
					let mut t147 = t95;
					loop {
						let t148: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t147 = R([vandq_u32(t147[0], t148[0])]);
						if !any(&t147) { break; }
						let mut t149 = Z1;
						let t150: R<1> = R([vandq_u32(t147[0], x9[0])]);
						let mut t151: R<1> = x9;
						if any(&t150) {
							let t152: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t153: R<1> = R([vbicq_u32(t150[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = i5d4d348cdd1b61b5(l, lid0, t153, x0b, x0i, x10, x15);
								let t156: R<1> = R([vmvnq_u32(t155[0])]);
								t154 = R([vbslq_u32(t153[0], t156[0], t154[0])]);
							}
							t151 = R([vbslq_u32(t150[0], t154[0], t151[0])]);
						}
						let t157: R<1> = R([vandq_u32(t147[0], t151[0])]);
						if any(&t157) {
							t149 = R([vorrq_u32(t149[0], t157[0])]);
						}
						let t158: R<1> = R([vbicq_u32(vandq_u32(t147[0], live[0]), t149[0])]);
						if any(&t158) {
							let t159 = i6ad447536eded777(l, lid0, t158, x0b, x0i, x1, x5, x7, x15);
							let t160: R<1> = R([vmvnq_u32(t159[0])]);
							let t161: R<1> = R([vandq_u32(t158[0], t160[0])]);
							if any(&t161) {
								t149 = R([vorrq_u32(t149[0], t161[0])]);
							}
							let t162: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t149[0])]);
							if any(&t162) {
								let t163: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t164: R<1> = R([vandq_u32(t162[0], t163[0])]);
								let mut t165: R<1> = t163;
								if any(&t164) {
									let t166 = ix_on(t164, t0);
									let t167 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t166, 256);
									let t168 = i5261c9d5510b8e51(l, lid0, t164, x0b, x0i, t167, x0b.wrapping_add(208u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t169: R<1> = R([vmvnq_u32(t168[0])]);
									t165 = R([vbslq_u32(t164[0], t169[0], t165[0])]);
								}
								let t170: R<1> = R([vandq_u32(t162[0], t165[0])]);
								if any(&t170) {
									t149 = R([vorrq_u32(t149[0], t170[0])]);
								}
								let t171: R<1> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t149[0])]);
								if any(&t171) {
									let t172: R<1>;
									let t173 = bits(&t171);
									if t173.count_ones() <= 2 {
										let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
										let t176 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t179 = [0u32; 8];
										let mut t180 = t173;
										while t180 != 0 {
											let j = t180.trailing_zeros() as usize;
											t180 &= t180 - 1;
											let t181 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t174[j], t175[j], 1i32, ((t176[8 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8, t177[j], t178[j]);
											t179[j] = t181;
										}
										t172 = core::mem::transmute::<[u32; 8], R<1>>(t179);
									} else {
										let t182 = splat(1i32 as u32);
										t172 = i74562e4272be9466(l, lid0, t171, x0b, x0i, x1, x15, t182, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t171[0], t172[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t171[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t171[0])]);
									}
								}
							}
						}
						let t183: R<1> = R([vandq_u32(t147[0], live[0])]);
						let t184 = ic6ab53fcbc6a6b30(l, lid0, t183, t146.as_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t183[0], t184[0], x15[0])]);
						t147 = R([vandq_u32(t147[0], live[0])]);
					}
					let t185: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t185) {
						let t186: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t187 = Z1;
						let t188: R<1> = R([vandq_u32(t185[0], t186[0])]);
						let t189: R<1> = R([vbicq_u32(t185[0], t186[0])]);
						if any(&t188) {
							let t190 = i75b5b548e609495d(l, lid0, t188, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t187 = R([vbslq_u32(t188[0], t190[0], t187[0])]);
						}
						{
							t187 = R([vbslq_u32(t189[0], x6[0], t187[0])]);
						}
						res = R([vbslq_u32(t185[0], t187[0], res[0])]);
						live = R([vbicq_u32(live[0], t185[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t191 = ix_on(live, t0);
			let t192 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t191, 256);
			let t193: R<1>;
			let t194 = bits(&live);
			if t194.count_ones() <= 2 {
				let t195 = core::mem::transmute::<R<2>, [u32; 16]>(t192);
				let t196 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t197 = [0u32; 8];
				let mut t198 = t194;
				while t198 != 0 {
					let j = t198.trailing_zeros() as usize;
					t198 &= t198 - 1;
					let t199: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t200 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t199, t196[j]);
					t197[j] = t200;
				}
				t193 = core::mem::transmute::<[u32; 8], R<1>>(t197);
			} else {
				t193 = i0cf6bfea34c9fcbb(l, lid0, live, t192, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x16 = t193;
			let t201: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t202: R<1> = R([vandq_u32(live[0], t201[0])]);
			if any(&t202) {
				let t203: R<1>;
				let t204 = bits(&t202);
				if t204.count_ones() <= 2 {
					let t205 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t206 = [0u32; 8];
					let mut t207 = t204;
					while t207 != 0 {
						let j = t207.trailing_zeros() as usize;
						t207 &= t207 - 1;
						let t208: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t209 = i652e6620f433241a(l, lid0, splat(u32::MAX), t208, t205[j]);
						t206[j] = t209;
					}
					t203 = core::mem::transmute::<[u32; 8], R<1>>(t206);
				} else {
					t203 = i9a59188e17211526(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x17 = t203;
				let t210: R<1>;
				let t211 = bits(&t202);
				if t211.count_ones() <= 2 {
					let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t213 = [0u32; 8];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t216 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = core::mem::transmute::<[u32; 8], R<1>>(t213);
				} else {
					t210 = iac484e3e92c7f526(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x18 = t210;
				let t217: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t218: R<1> = R([vandq_u32(t202[0], t217[0])]);
				{
					res = R([vbslq_u32(t218[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t218[0])]);
				}
				let t219: R<1> = R([vandq_u32(t202[0], live[0])]);
				if any(&t219) {
					let t220: R<2>;
					let t221 = bits(&t219);
					if t221.count_ones() <= 2 {
						let t222 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut t223 = [0u32; 16];
						let mut t224 = t221;
						while t224 != 0 {
							let j = t224.trailing_zeros() as usize;
							t224 &= t224 - 1;
							let t225: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t226 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t225, t222[j]);
							let t227: u64 = t226 as usize as u64;
							t223[j] = t227 as u32;
							t223[8 + j] = (t227 >> 32) as u32;
						}
						t220 = core::mem::transmute::<[u32; 16], R<2>>(t223);
					} else {
						t220 = i6e0352c6bf79f6ca(l, lid0, t219, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x16);
					}
					x19 = t220;
					let t228 = addrs_w(x19, t219);
					x20 = x17;
					let mut t229 = t219;
					loop {
						let t230: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t229 = R([vandq_u32(t229[0], t230[0])]);
						if !any(&t229) { break; }
						let mut t231 = Z1;
						let t232 = i0f0b4eb3089527f3(l, lid0, t229, x0b, x0i, x1, x19, x20);
						let t233: R<1> = R([vmvnq_u32(t232[0])]);
						let t234: R<1> = R([vandq_u32(t229[0], t233[0])]);
						if any(&t234) {
							t231 = R([vorrq_u32(t231[0], t234[0])]);
						}
						let t235: R<1> = R([vbicq_u32(vandq_u32(t229[0], live[0]), t231[0])]);
						if any(&t235) {
							let t236: R<1>;
							let t237 = bits(&t235);
							if t237.count_ones() <= 2 {
								let t238 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
								let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t240 = [0u32; 8];
								let mut t241 = t237;
								while t241 != 0 {
									let j = t241.trailing_zeros() as usize;
									t241 &= t241 - 1;
									let t242 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t238[8 + j] as u64) << 32 | t238[j] as u64) as usize as *const u8, t239[j]);
									t240[j] = t242 as u32;
								}
								t236 = core::mem::transmute::<[u32; 8], R<1>>(t240);
							} else {
								t236 = i1c16358baa90b734(l, lid0, t235, x19, x20);
							}
							let t243: R<1>;
							let t244 = bits(&t235);
							if t244.count_ones() <= 2 {
								let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t246 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let t247 = core::mem::transmute::<R<1>, [u32; 8]>(t236);
								let t248 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
								let t249 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t250 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t251 = [0u32; 8];
								let mut t252 = t244;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t245[j], t246[j], t247[j] as i32, ((t248[8 + j] as u64) << 32 | t248[j] as u64) as usize as *const u8, t249[j], t250[j]);
									t251[j] = t253;
								}
								t243 = core::mem::transmute::<[u32; 8], R<1>>(t251);
							} else {
								t243 = i74562e4272be9466(l, lid0, t235, x0b, x0i, x1, x20, t236, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t235[0], t243[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t235[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t235[0])]);
							}
						}
						let t254: R<1> = R([vandq_u32(t229[0], live[0])]);
						let t255 = x20;
						x20 = R([vsubq_u32(x20[0], t254[0])]);
						t229 = R([vandq_u32(t229[0], live[0])]);
					}
					let t256: R<1> = R([vandq_u32(t219[0], live[0])]);
					if any(&t256) {
						res = R([vbslq_u32(t256[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t256[0])]);
					}
				}
			}
			if any(&live) {
				let t257: R<1>;
				let t258 = bits(&live);
				if t258.count_ones() <= 2 {
					let mut t259 = [0u32; 8];
					let mut t260 = t258;
					while t260 != 0 {
						let j = t260.trailing_zeros() as usize;
						t260 &= t260 - 1;
						let t261: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t262 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t261);
						t259[j] = if t262 { u32::MAX } else { 0 };
					}
					t257 = core::mem::transmute::<[u32; 8], R<1>>(t259);
				} else {
					t257 = i84972b558a15952e(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i);
				}
				let t263: R<1> = R([vmvnq_u32(t257[0])]);
				let t264: R<1> = R([vandq_u32(live[0], t263[0])]);
				{
					res = R([vbslq_u32(t264[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t264[0])]);
				}
				if any(&live) {
					let t265 = ix_on(live, t0);
					let t266 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t265, 256);
					let t267: R<1>;
					let t268 = bits(&live);
					if t268.count_ones() <= 2 {
						let t269 = core::mem::transmute::<R<2>, [u32; 16]>(t266);
						let t270 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t271 = [0u32; 8];
						let mut t272 = t268;
						while t272 != 0 {
							let j = t272.trailing_zeros() as usize;
							t272 &= t272 - 1;
							let t273 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t269[8 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, t270[j], 2u32);
							t271[j] = t273;
						}
						t267 = core::mem::transmute::<[u32; 8], R<1>>(t271);
					} else {
						t267 = i5fc9e3d704c246fd(l, lid0, live, t266, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t267[0], x21[0])]);
					let t274 = ix_on(live, t0);
					let t275 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t274, 256);
					let t276: R<1>;
					let t277 = bits(&live);
					if t277.count_ones() <= 2 {
						let t278 = core::mem::transmute::<R<2>, [u32; 16]>(t275);
						let t279 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t280 = [0u32; 8];
						let mut t281 = t277;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 3u32);
							t280[j] = t282;
						}
						t276 = core::mem::transmute::<[u32; 8], R<1>>(t280);
					} else {
						t276 = i5fc9e3d704c246fd(l, lid0, live, t275, x5, 3u32);
					}
					x22 = t276;
					let t283: R<1>;
					let t284 = bits(&live);
					if t284.count_ones() <= 2 {
						let t285 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t286 = [0u32; 8];
						let mut t287 = t284;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = i399fca033f7575a0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t285[j]);
							t286[j] = vgetq_lane_u32::<0>(t288[0]);
						}
						t283 = core::mem::transmute::<[u32; 8], R<1>>(t286);
					} else {
						t283 = ie21f57b78b474b91(l, lid0, live, x0b, x0i, x21);
					}
					x23 = t283;
					let t289 = ix_on(live, t0);
					let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 256);
					let t291: R<1>;
					let t292 = bits(&live);
					if t292.count_ones() <= 2 {
						let t293 = core::mem::transmute::<R<2>, [u32; 16]>(t290);
						let t294 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t295 = [0u32; 8];
						let mut t296 = t292;
						while t296 != 0 {
							let j = t296.trailing_zeros() as usize;
							t296 &= t296 - 1;
							let t297 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t293[8 + j] as u64) << 32 | t293[j] as u64) as usize as *const u8, t294[j]);
							t295[j] = if t297 { u32::MAX } else { 0 };
						}
						t291 = core::mem::transmute::<[u32; 8], R<1>>(t295);
					} else {
						t291 = i9b718872bf565273(l, lid0, live, t290, x1);
					}
					let mut t298 = Z1;
					let t299: R<1> = R([vandq_u32(live[0], t291[0])]);
					let t300: R<1> = R([vbicq_u32(live[0], t291[0])]);
					{
						let t301 = splat((-1i32) as u32);
						t298 = R([vbslq_u32(t299[0], t301[0], t298[0])]);
					}
					{
						let t302 = splat(1i32 as u32);
						t298 = R([vbslq_u32(t300[0], t302[0], t298[0])]);
					}
					x24 = t298;
					let t303: R<1>;
					let t304 = bits(&live);
					if t304.count_ones() <= 2 {
						let mut t305 = [0u32; 8];
						let mut t306 = t304;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i8ab4d98bead5f1da(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)));
							t305[j] = vgetq_lane_u32::<0>(t307[0]);
						}
						t303 = core::mem::transmute::<[u32; 8], R<1>>(t305);
					} else {
						t303 = iacec1932e6f74520(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t303[0], x25[0])]);
					let t308: R<1>;
					let t309 = bits(&live);
					if t309.count_ones() <= 2 {
						let t310 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let t311 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t312 = [0u32; 8];
						let mut t313 = t309;
						while t313 != 0 {
							let j = t313.trailing_zeros() as usize;
							t313 &= t313 - 1;
							let t314: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t315 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t314, t310[j] as i32, t311[j] != 0);
							t312[j] = if t315 { u32::MAX } else { 0 };
						}
						t308 = core::mem::transmute::<[u32; 8], R<1>>(t312);
					} else {
						t308 = i72401449152173c3(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, x24, x25);
					}
					x26 = t308;
					let t316: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t317: R<1>;
					let t318 = bits(&live);
					if t318.count_ones() <= 2 {
						let t319 = core::mem::transmute::<R<1>, [u32; 8]>(t316);
						let t320 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t321 = [0u32; 8];
						let mut t322 = t318;
						while t322 != 0 {
							let j = t322.trailing_zeros() as usize;
							t322 &= t322 - 1;
							let t323: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t324 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t323, t319[j] as i32, t320[j] != 0);
							t321[j] = if t324 { u32::MAX } else { 0 };
						}
						t317 = core::mem::transmute::<[u32; 8], R<1>>(t321);
					} else {
						t317 = i72401449152173c3(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, t316, x25);
					}
					x27 = t317;
					let t325: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t326: R<1> = R([vandq_u32(live[0], t325[0])]);
					if any(&t326) {
						let t327: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t328: R<1> = R([vmvnq_u32(x27[0])]);
						let t329: R<1> = R([vorrq_u32(t327[0], t328[0])]);
						let t330: R<1> = R([vandq_u32(t326[0], t329[0])]);
						{
							res = R([vbslq_u32(t330[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t330[0])]);
						}
						let t331: R<1> = R([vandq_u32(t326[0], live[0])]);
						if any(&t331) {
							let t332 = i93e8d22d65abe178(l, lid0, t331, x0b, x0i, x21);
							x29 = ic6ab53fcbc6a6b30(l, lid0, t331, t332.as_ptr() as *const u8, 0u32);
							let mut t333 = t331;
							loop {
								let t334: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t333 = R([vandq_u32(t333[0], t334[0])]);
								if !any(&t333) { break; }
								let mut t335 = Z1;
								let t336 = i6ad447536eded777(l, lid0, t333, x0b, x0i, x1, x5, x21, x29);
								let t337: R<1> = R([vmvnq_u32(t336[0])]);
								let t338: R<1> = R([vbicq_u32(t333[0], t337[0])]);
								let mut t339: R<1> = t337;
								if any(&t338) {
									let t340 = i506ecf634a38a067(l, lid0, t338, x0b, x0i, x1, x5, x29, -1i32);
									let t341: R<1> = R([vmvnq_u32(t340[0])]);
									t339 = R([vbslq_u32(t338[0], t341[0], t339[0])]);
								}
								let t342: R<1> = R([vandq_u32(t333[0], t339[0])]);
								if any(&t342) {
									t335 = R([vorrq_u32(t335[0], t342[0])]);
								}
								let t343: R<1> = R([vbicq_u32(vandq_u32(t333[0], live[0]), t335[0])]);
								if any(&t343) {
									let t344: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t345: R<1>;
									let t346 = bits(&t343);
									if t346.count_ones() <= 2 {
										let t347 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t348 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
										let t349 = core::mem::transmute::<R<1>, [u32; 8]>(t344);
										let t350 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t351 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t352 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t353 = [0u32; 8];
										let mut t354 = t346;
										while t354 != 0 {
											let j = t354.trailing_zeros() as usize;
											t354 &= t354 - 1;
											let t355 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t347[j], t348[j], t349[j] as i32, ((t350[8 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, t351[j], t352[j]);
											t353[j] = t355;
										}
										t345 = core::mem::transmute::<[u32; 8], R<1>>(t353);
									} else {
										t345 = i74562e4272be9466(l, lid0, t343, x0b, x0i, x1, x29, t344, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t343[0], t345[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t343[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t343[0])]);
									}
								}
								let t356: R<1> = R([vandq_u32(t333[0], live[0])]);
								let t357 = ic6ab53fcbc6a6b30(l, lid0, t356, t332.as_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t356[0], t357[0], x29[0])]);
								t333 = R([vandq_u32(t333[0], live[0])]);
							}
							let t358: R<1> = R([vandq_u32(t331[0], live[0])]);
							if any(&t358) {
								res = R([vbslq_u32(t358[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t358[0])]);
							}
						}
					}
					if any(&live) {
						x30 = R([vbslq_u32(live[0], x23[0], x30[0])]);
						let mut t359 = Z1;
						let t360: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t361: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t360) {
							let t362: R<1>;
							let t363 = bits(&t360);
							if t363.count_ones() <= 2 {
								let t364 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let mut t365 = [0u32; 8];
								let mut t366 = t363;
								while t366 != 0 {
									let j = t366.trailing_zeros() as usize;
									t366 &= t366 - 1;
									let t367 = i399fca033f7575a0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t364[j]);
									t365[j] = vgetq_lane_u32::<0>(t367[0]);
								}
								t362 = core::mem::transmute::<[u32; 8], R<1>>(t365);
							} else {
								t362 = ie21f57b78b474b91(l, lid0, t360, x0b, x0i, x22);
							}
							t359 = R([vbslq_u32(t360[0], t362[0], t359[0])]);
						}
						{
							t359 = R([vbslq_u32(t361[0], x23[0], t359[0])]);
						}
						x31 = R([vbslq_u32(live[0], t359[0], x31[0])]);
						let mut t368 = live;
						loop {
							let t369: R<1> = R([vcltq_u32(x30[0], x31[0])]);
							t368 = R([vandq_u32(t368[0], t369[0])]);
							if !any(&t368) { break; }
							let mut t370 = Z1;
							let t371 = i5d4d348cdd1b61b5(l, lid0, t368, x0b, x0i, x22, x30);
							let t372: R<1> = R([vmvnq_u32(t371[0])]);
							let t373: R<1> = R([vbicq_u32(t368[0], t372[0])]);
							let mut t374: R<1> = t372;
							if any(&t373) {
								let t375 = i6ad447536eded777(l, lid0, t373, x0b, x0i, x1, x5, x22, x30);
								let t376: R<1> = R([vmvnq_u32(t375[0])]);
								t374 = R([vbslq_u32(t373[0], t376[0], t374[0])]);
							}
							let t377: R<1> = R([vbicq_u32(t368[0], t374[0])]);
							let mut t378: R<1> = t374;
							if any(&t377) {
								let t379 = i506ecf634a38a067(l, lid0, t377, x0b, x0i, x1, x5, x30, 1i32);
								let t380: R<1> = R([vmvnq_u32(t379[0])]);
								t378 = R([vbslq_u32(t377[0], t380[0], t378[0])]);
							}
							let t381: R<1> = R([vandq_u32(t368[0], t378[0])]);
							if any(&t381) {
								t370 = R([vorrq_u32(t370[0], t381[0])]);
							}
							let t382: R<1> = R([vbicq_u32(vandq_u32(t368[0], live[0]), t370[0])]);
							if any(&t382) {
								let t383: R<1>;
								let t384 = bits(&t382);
								if t384.count_ones() <= 2 {
									let t385 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
									let t386 = core::mem::transmute::<R<1>, [u32; 8]>(x30);
									let t387 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t388 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
									let t389 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t390 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
									let mut t391 = [0u32; 8];
									let mut t392 = t384;
									while t392 != 0 {
										let j = t392.trailing_zeros() as usize;
										t392 &= t392 - 1;
										let t393 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t385[j], t386[j], t387[j] as i32, ((t388[8 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], t390[j]);
										t391[j] = t393;
									}
									t383 = core::mem::transmute::<[u32; 8], R<1>>(t391);
								} else {
									t383 = i74562e4272be9466(l, lid0, t382, x0b, x0i, x1, x30, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t382[0], t383[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t382[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t382[0])]);
								}
							}
							let t394: R<1> = R([vandq_u32(t368[0], live[0])]);
							let t395 = x30;
							x30 = R([vsubq_u32(x30[0], t394[0])]);
							t368 = R([vandq_u32(t368[0], live[0])]);
						}
						if any(&live) {
							let t396: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t397: R<1> = R([vmvnq_u32(x27[0])]);
							let t398: R<1> = R([vorrq_u32(t396[0], t397[0])]);
							let t399: R<1> = R([vandq_u32(live[0], t398[0])]);
							{
								res = R([vbslq_u32(t399[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t399[0])]);
							}
							if any(&live) {
								x32 = R([vbslq_u32(live[0], x22[0], x32[0])]);
								let mut t400 = live;
								loop {
									let t401: R<1> = R([vcneq_u32(x32[0], t7[0])]);
									let t402: R<1> = R([vcneq_u32(x32[0], x21[0])]);
									let t403: R<1> = R([vandq_u32(t401[0], t402[0])]);
									t400 = R([vandq_u32(t400[0], t403[0])]);
									if !any(&t400) { break; }
									let t404 = ie0491329df4b38f4(l, lid0, t400, x0b, x0i, x32);
									let t405 = iota(0u32);
									let t406 = ix_on(t400, t405);
									let t407 = ld_u32((t404.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t406, 80);
									x32 = R([vbslq_u32(t400[0], t407[0], x32[0])]);
								}
								let t408: R<1> = R([vceqq_u32(x32[0], x21[0])]);
								let t409: R<1> = R([vandq_u32(live[0], t408[0])]);
								if any(&t409) {
									x32 = x22;
									let mut t410 = t409;
									loop {
										let t411: R<1> = R([vcneq_u32(x32[0], x21[0])]);
										t410 = R([vandq_u32(t410[0], t411[0])]);
										if !any(&t410) { break; }
										let mut t412 = Z1;
										let t413 = ie0491329df4b38f4(l, lid0, t410, x0b, x0i, x32);
										x34 = 0u32;
										let t414: R<1>;
										let t415 = bits(&t410);
										if t415.count_ones() <= 2 {
											let mut t416 = [0u32; 8];
											let mut t417 = t415;
											while t417 != 0 {
												let j = t417.trailing_zeros() as usize;
												t417 &= t417 - 1;
												let t418: *const u8 = ((t413.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t419 = i4859e4c0ddcfe8c8(l, lid0, splat(u32::MAX), t418);
												t416[j] = t419;
											}
											t414 = core::mem::transmute::<[u32; 8], R<1>>(t416);
										} else {
											t414 = iefc2991f4b74ac65(l, lid0, t410, t413.as_ptr() as *const u8, 0u32);
										}
										x35 = t414;
										let mut t420 = t410;
										loop {
											let t421 = splat(x34);
											let t422: R<1> = R([vcltq_u32(t421[0], x35[0])]);
											t420 = R([vandq_u32(t420[0], t422[0])]);
											if !any(&t420) { break; }
											let mut t423 = Z1;
											let t424 = splat(x34);
											x36 = if5cd1a1ddbb78eb0(l, lid0, t420, x0b, x0i, t413.as_ptr() as *const u8, 0u32, t424);
											let t425: R<1> = R([vceqq_u32(x36[0], t7[0])]);
											let t426: R<1> = R([vcgeq_u32(x36[0], x23[0])]);
											let t427: R<1> = R([vorrq_u32(t425[0], t426[0])]);
											let t428: R<1> = R([vbicq_u32(t420[0], t427[0])]);
											let mut t429: R<1> = t427;
											if any(&t428) {
												let t430 = iota(0u32);
												let t431 = ix_on(t428, t430);
												let t432 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t431, 80);
												let t433 = i5d4d348cdd1b61b5(l, lid0, t428, x0b, x0i, t432, x36);
												let t434: R<1> = R([vmvnq_u32(t433[0])]);
												t429 = R([vbslq_u32(t428[0], t434[0], t429[0])]);
											}
											let t435: R<1> = R([vbicq_u32(t420[0], t429[0])]);
											let mut t436: R<1> = t429;
											if any(&t435) {
												let t437 = i6ad447536eded777(l, lid0, t435, x0b, x0i, x1, x5, x21, x36);
												let t438: R<1> = R([vmvnq_u32(t437[0])]);
												t436 = R([vbslq_u32(t435[0], t438[0], t436[0])]);
											}
											let t439: R<1> = R([vbicq_u32(t420[0], t436[0])]);
											let mut t440: R<1> = t436;
											if any(&t439) {
												let t441 = i506ecf634a38a067(l, lid0, t439, x0b, x0i, x1, x5, x36, -1i32);
												let t442: R<1> = R([vmvnq_u32(t441[0])]);
												t440 = R([vbslq_u32(t439[0], t442[0], t440[0])]);
											}
											let t443: R<1> = R([vandq_u32(t420[0], t440[0])]);
											if any(&t443) {
												t423 = R([vorrq_u32(t423[0], t443[0])]);
											}
											let t444: R<1> = R([vbicq_u32(vandq_u32(t420[0], live[0]), t423[0])]);
											if any(&t444) {
												let t445: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t446: R<1>;
												let t447 = bits(&t444);
												if t447.count_ones() <= 2 {
													let t448 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
													let t449 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
													let t450 = core::mem::transmute::<R<1>, [u32; 8]>(t445);
													let t451 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
													let t452 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t453 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let mut t454 = [0u32; 8];
													let mut t455 = t447;
													while t455 != 0 {
														let j = t455.trailing_zeros() as usize;
														t455 &= t455 - 1;
														let t456 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t448[j], t449[j], t450[j] as i32, ((t451[8 + j] as u64) << 32 | t451[j] as u64) as usize as *const u8, t452[j], t453[j]);
														t454[j] = t456;
													}
													t446 = core::mem::transmute::<[u32; 8], R<1>>(t454);
												} else {
													t446 = i74562e4272be9466(l, lid0, t444, x0b, x0i, x1, x36, t445, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t444[0], t446[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t444[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t444[0])]);
												}
											}
											let t457: R<1> = R([vandq_u32(t420[0], live[0])]);
											let t458 = x34;
											x34 = x34.wrapping_add(1u32);
											t420 = R([vandq_u32(t420[0], live[0])]);
										}
										let t459: R<1> = R([vbicq_u32(vandq_u32(t410[0], live[0]), t412[0])]);
										if any(&t459) {
											let t460 = iota(0u32);
											let t461 = ix_on(t459, t460);
											let t462 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t461, 80);
											x32 = R([vbslq_u32(t459[0], t462[0], x32[0])]);
										}
										let t463: R<1> = R([vandq_u32(t410[0], live[0])]);
										t410 = R([vandq_u32(t410[0], live[0])]);
									}
									let t464: R<1> = R([vandq_u32(t409[0], live[0])]);
									if any(&t464) {
										res = R([vbslq_u32(t464[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t464[0])]);
									}
								}
								if any(&live) {
									x37 = 0u32;
									let mut t465 = live;
									loop {
										let t466 = splat(x37);
										let t467: R<1> = R([vcltq_u32(t466[0], x23[0])]);
										t465 = R([vandq_u32(t465[0], t467[0])]);
										if !any(&t465) { break; }
										let mut t468 = Z1;
										let t469 = splat(x37);
										let t470 = i5d4d348cdd1b61b5(l, lid0, t465, x0b, x0i, x21, t469);
										let t471: R<1> = R([vmvnq_u32(t470[0])]);
										let t472: R<1> = R([vbicq_u32(t465[0], t471[0])]);
										let mut t473: R<1> = t471;
										if any(&t472) {
											let t474 = splat(x37);
											let t475 = i5d4d348cdd1b61b5(l, lid0, t472, x0b, x0i, x22, t474);
											t473 = R([vbslq_u32(t472[0], t475[0], t473[0])]);
										}
										let t476: R<1> = R([vbicq_u32(t465[0], t473[0])]);
										let mut t477: R<1> = t473;
										if any(&t476) {
											let t478 = splat(x37);
											let t479 = i6ad447536eded777(l, lid0, t476, x0b, x0i, x1, x5, x21, t478);
											let t480: R<1> = R([vmvnq_u32(t479[0])]);
											t477 = R([vbslq_u32(t476[0], t480[0], t477[0])]);
										}
										let t481: R<1> = R([vbicq_u32(t465[0], t477[0])]);
										let mut t482: R<1> = t477;
										if any(&t481) {
											let t483 = splat(x37);
											let t484 = i506ecf634a38a067(l, lid0, t481, x0b, x0i, x1, x5, t483, -1i32);
											let t485: R<1> = R([vmvnq_u32(t484[0])]);
											t482 = R([vbslq_u32(t481[0], t485[0], t482[0])]);
										}
										let t486: R<1> = R([vandq_u32(t465[0], t482[0])]);
										if any(&t486) {
											t468 = R([vorrq_u32(t468[0], t486[0])]);
										}
										let t487: R<1> = R([vbicq_u32(vandq_u32(t465[0], live[0]), t468[0])]);
										if any(&t487) {
											let t488: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t489: R<1>;
											let t490 = bits(&t487);
											if t490.count_ones() <= 2 {
												let t491 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
												let t492 = core::mem::transmute::<R<1>, [u32; 8]>(t488);
												let t493 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
												let t494 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
												let t495 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
												let mut t496 = [0u32; 8];
												let mut t497 = t490;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t491[j], x37, t492[j] as i32, ((t493[8 + j] as u64) << 32 | t493[j] as u64) as usize as *const u8, t494[j], t495[j]);
													t496[j] = t498;
												}
												t489 = core::mem::transmute::<[u32; 8], R<1>>(t496);
											} else {
												let t499 = splat(x37);
												t489 = i74562e4272be9466(l, lid0, t487, x0b, x0i, x1, t499, t488, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t487[0], t489[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t487[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t487[0])]);
											}
										}
										let t500: R<1> = R([vandq_u32(t465[0], live[0])]);
										let t501 = x37;
										x37 = x37.wrapping_add(1u32);
										t465 = R([vandq_u32(t465[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69106320b867b4e9(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x56 = [[0u8; 128]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x41, mut x42, mut x45, mut x46, mut x47, mut x48, mut x49, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59] = [Z1; 14];
	let mut x51 = Z2;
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
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x37 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(x37 as *const u8, t15, 1);
		let t17: R<1> = R([vshlq_u32(t16[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t18 = splat(6u32);
		let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			x39 = (arg2 as *const u32).read_unaligned();
			x40 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x41 = i0693096afc36626d(l, lid0, live, x33, x36, x37, t1, x39);
			let t21 = splat64(x37 as usize as u64);
			let t22 = Z1;
			let t23 = i5eb6b67aede8ef98(l, lid0, live, t21, t1, t22);
			let t24 = ix_on(live, t23);
			let t25 = ld_u32(x37 as *const u8, t24, 1);
			let t26 = splat64(x33 as usize as u64);
			let t27 = splat(x39);
			x42 = i71e0454f40234285(l, lid0, live, t26, t25, t27);
			x43 = (x38.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t28 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t30 = i556270d6317fc0ac(l, lid0, live, arg1, t28, t29, 5u32, x40, 2u32);
			let t31 = splat64(x37 as usize as u64);
			let t32 = splat(2u32);
			let t33 = i5eb6b67aede8ef98(l, lid0, live, t31, t1, t32);
			let t34 = ix_on(live, t33);
			x45 = ld_u32(x37 as *const u8, t34, 1);
			let t35 = i3532b192a3d98f53(l, lid0, live, x33, x36, x37, t1, x39);
			let t36 = splat(4294967295u32);
			x46 = R([vcneq_u32(t35[0], t36[0])]);
			x47 = ia53339eb93255292(l, lid0, live, x33, x36, x37, t1, x39, x40);
			let t37 = i71136973a549ba16(l, lid0, live, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x47);
			let t38 = splat(x43);
			x48 = R([vandq_u32(t37[0], t38[0])]);
			x49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x50 = 0u32;
			let mut t39 = live;
			let mut t40 = Z1;
			loop {
				let t41 = splat(if x50 <= x43 { u32::MAX } else { 0 });
				t39 = R([vandq_u32(vbicq_u32(t39[0], t40[0]), t41[0])]);
				if !any(&t39) { break; }
				let t42 = splat(16u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x48[0])]);
				let t44: R<1> = R([t43[0]]);
				let t45 = splat64(x38.wrapping_add(384usize) as usize as u64) + cat_w(t44, Z1);
				x51 = cat_w(lo(t45), hi(t45));
				let t46 = addrs_w(x51, t39);
				x52 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t39)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x51)))));
				let t47: R<1> = R([vceqq_u32(x52[0], t22[0])]);
				let t48: R<1> = R([vandq_u32(t39[0], t47[0])]);
				{
					let t49 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t48)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x51)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::seq::<u32, 8>(x32.wrapping_add(1u32) as u32))));
					x52 = R([vbslq_u32(t48[0], t49[0], x52[0])]);
				}
				let t50: R<1> = R([vceqq_u32(x52[0], t22[0])]);
				let t51: R<1> = R([vandq_u32(t39[0], t50[0])]);
				if any(&t51) {
					let t52 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x49 = R([vbslq_u32(t51[0], t52[0], x49[0])]);
					t40 = R([vorrq_u32(t40[0], t51[0])]);
				}
				let t53: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				if any(&t53) {
					let t54 = splat(1u32);
					let t55: R<1> = R([vsubq_u32(x52[0], t54[0])]);
					let t56 = i2712ce8cca0279a9(l, lid0, t53, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x47, t55, x39, x40);
					let t57: R<1> = R([vandq_u32(t53[0], t56[0])]);
					if any(&t57) {
						t40 = R([vorrq_u32(t40[0], t57[0])]);
					}
					let t58: R<1> = R([vbicq_u32(vandq_u32(t53[0], live[0]), t40[0])]);
					if any(&t58) {
						let t59: R<1> = R([vaddq_u32(x48[0], t54[0])]);
						let t60 = splat(x43);
						let t61: R<1> = R([vandq_u32(t59[0], t60[0])]);
						x48 = R([vbslq_u32(t58[0], t61[0], x48[0])]);
					}
				}
				let t62: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				let t63 = x50;
				x50 = x50.wrapping_add(1u32);
			}
			let t64: R<1> = R([vandq_u32(live[0], x46[0])]);
			{
				let t65 = splat(4u32);
				let t66: R<1> = R([vmulq_u32(t65[0], x48[0])]);
				let t67 = splat(1u32);
				let t68: R<1> = R([vaddq_u32(t66[0], t67[0])]);
				let t69: R<1> = R([vmulq_u32(t65[0], t68[0])]);
				let t70 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t64)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x38.wrapping_add(384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t69))), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x45)))));
				x53 = R([vbslq_u32(t64[0], x49[0], x53[0])]);
			}
			let t71: R<1> = R([vbicq_u32(live[0], x46[0])]);
			if any(&t71) {
				let t72 = splat(2147483647u32);
				x54 = R([vandq_u32(x47[0], t72[0])]);
				let t73 = splat(x40.wrapping_mul(8u32));
				let t74: R<1> = R([vaddq_u32(t73[0], x54[0])]);
				let t75: R<1>;
				let t76 = bits(&t71);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x36, t77[j]);
						t78[j] = if t80 { u32::MAX } else { 0 };
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					let t81 = splat64(x36 as usize as u64);
					t75 = i34384edc517d1117(l, lid0, t71, t81, t74);
				}
				x55 = t75;
				let t82: R<1> = R([vandq_u32(t71[0], x55[0])]);
				if any(&t82) {
					let t83 = splat(4u32);
					let t84: R<1> = R([vmulq_u32(t83[0], x48[0])]);
					let t85: R<1> = R([vaddq_u32(t84[0], t32[0])]);
					let t86: R<1> = R([vmulq_u32(t83[0], t85[0])]);
					let t87 = i504e432fa8450d31(l, lid0, t82, t0.as_ptr(), x33, x36, t30.as_ptr(), x37, x32);
					let t88: R<1> = R([t87[0]]);
					let t89: R<1> = R([vsubq_u32(t36[0], t88[0])]);
					let t90 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t82)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x38.wrapping_add(384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t86))), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t89)))));
				}
				let t91: R<1> = R([vmvnq_u32(x49[0])]);
				let t92: R<1> = R([vandq_u32(t71[0], t91[0])]);
				{
					let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x53 = R([vbslq_u32(t92[0], t93[0], x53[0])]);
				}
				let t94: R<1> = R([vbicq_u32(t71[0], t91[0])]);
				if any(&t94) {
					let t95 = splat(if (t30.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t96: R<1> = R([vandq_u32(x55[0], t95[0])]);
					let t97: R<1> = R([vandq_u32(t94[0], t96[0])]);
					if any(&t97) {
						x57 = i49941f676b708af7(l, lid0, t97, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x56.as_mut_ptr() as *const u8, 0u32);
						let t98 = splat64(x36 as usize as u64);
						x58 = ice392567592f1bb2(l, lid0, t97, t0.as_ptr(), t98, t30.as_ptr(), x54, x56.as_mut_ptr() as *const u8, 0u32, x57);
						let t99: R<1> = R([vcneq_u32(x41[0], t36[0])]);
						let t100: R<1> = R([vandq_u32(t97[0], t99[0])]);
						let mut t101: R<1> = t99;
						if any(&t100) {
							let t102 = i4daa46dbb56d055d(l, lid0, t100, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, x32, x42, x41);
							let t103: R<1> = R([vcneq_u32(t102[0], t36[0])]);
							t101 = R([vbslq_u32(t100[0], t103[0], t101[0])]);
						}
						x59 = t101;
						let t104 = splat(0i32 as u32);
						let t105: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x45[0]), vreinterpretq_s32_u32(t104[0]))]);
						let t106: R<1> = R([vandq_u32(t97[0], t105[0])]);
						{
							let t107: R<1> = R([vceqq_u32(x58[0], t22[0])]);
							let t108: R<1> = R([vandq_u32(t107[0], x59[0])]);
							x53 = R([vbslq_u32(t106[0], t108[0], x53[0])]);
						}
						let t109: R<1> = R([vbicq_u32(t97[0], t105[0])]);
						if any(&t109) {
							let t110: R<1> = R([vceqq_u32(x58[0], t22[0])]);
							let t111: R<1> = R([vandq_u32(t109[0], t110[0])]);
							{
								let t112: R<1> = R([vmvnq_u32(x59[0])]);
								x53 = R([vbslq_u32(t111[0], t112[0], x53[0])]);
							}
							let t113: R<1> = R([vbicq_u32(t109[0], t110[0])]);
							if any(&t113) {
								let t114 = splat(2147483648u32);
								let t115: R<1> = R([vandq_u32(x58[0], t114[0])]);
								let t116: R<1> = R([vceqq_u32(t115[0], t22[0])]);
								let t117: R<1> = R([vandq_u32(t113[0], t116[0])]);
								let mut t118: R<1> = t116;
								if any(&t117) {
									let t119: R<2>;
									let t120 = bits(&t117);
									if t120.count_ones() <= 2 {
										let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
										let mut t122 = [0u32; 16];
										let mut t123 = t120;
										while t123 != 0 {
											let j = t123.trailing_zeros() as usize;
											t123 &= t123 - 1;
											let t124 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), t0.as_ptr(), t30.as_ptr(), t121[j]);
											let t125: u64 = t124 as usize as u64;
											t122[j] = t125 as u32;
											t122[8 + j] = (t125 >> 32) as u32;
										}
										t119 = core::mem::transmute::<[u32; 16], R<2>>(t122);
									} else {
										t119 = ib3c78ed2b024bbcd(l, lid0, t117, t0.as_ptr(), t30.as_ptr(), x54);
									}
									let t126 = splat(268435455u32);
									let t127: R<1> = R([vandq_u32(x58[0], t126[0])]);
									let t128 = splat(1u32);
									let t129: R<1> = R([vsubq_u32(t127[0], t128[0])]);
									let t130: R<1>;
									let t131 = bits(&t117);
									if t131.count_ones() <= 2 {
										let t132 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
										let t133 = core::mem::transmute::<R<1>, [u32; 8]>(t129);
										let mut t134 = [0u32; 8];
										let mut t135 = t131;
										while t135 != 0 {
											let j = t135.trailing_zeros() as usize;
											t135 &= t135 - 1;
											let t136 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, t133[j]);
											t134[j] = t136 as u32;
										}
										t130 = core::mem::transmute::<[u32; 8], R<1>>(t134);
									} else {
										t130 = i1c16358baa90b734(l, lid0, t117, t119, t129);
									}
									let t137: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t130[0]), vreinterpretq_s32_u32(t104[0]))]);
									t118 = R([vbslq_u32(t117[0], t137[0], t118[0])]);
								}
								x53 = R([vbslq_u32(t113[0], t118[0], x53[0])]);
							}
						}
					}
					let t138: R<1> = R([vbicq_u32(t94[0], t96[0])]);
					if any(&t138) {
						let t139: R<1> = R([vceqq_u32(x41[0], t36[0])]);
						let t140: R<1> = R([vbicq_u32(t138[0], t139[0])]);
						let mut t141: R<1> = t139;
						if any(&t140) {
							let t142 = i4daa46dbb56d055d(l, lid0, t140, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, x32, x42, x41);
							let t143: R<1> = R([vcneq_u32(t142[0], t36[0])]);
							let t144 = splat(0i32 as u32);
							let t145: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x45[0]), vreinterpretq_s32_u32(t144[0]))]);
							let t146: R<1> = R([vshrq_n_u32::<31>(t143[0])]);
							let t147: R<1> = R([vshrq_n_u32::<31>(t145[0])]);
							let t148: R<1> = R([vceqq_u32(t146[0], t147[0])]);
							t141 = R([vbslq_u32(t140[0], t148[0], t141[0])]);
						}
						x53 = R([vbslq_u32(t138[0], t141[0], x53[0])]);
					}
				}
			}
			let t149: R<1> = R([vmvnq_u32(x53[0])]);
			let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
			{
				let t151: R<1>;
				let t152 = bits(&t150);
				if t152.count_ones() <= 2 {
					let mut t153 = [0u32; 8];
					let mut t154 = t152;
					while t154 != 0 {
						let j = t154.trailing_zeros() as usize;
						t154 &= t154 - 1;
						let t155 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x37, x32.wrapping_add(j as u32), 3u32);
						t153[j] = t155;
					}
					t151 = core::mem::transmute::<[u32; 8], R<1>>(t153);
				} else {
					let t156 = splat64(x37 as usize as u64);
					t151 = i5eb6b67aede8ef98(l, lid0, t150, t156, t1, t13);
				}
				let t157 = splat(1879048191u32);
				let t158 = words1(t151);
				stj_u32(t150, t157, |j| (x37 as *mut u8).add(t158[j] as usize * 1));
			}
		}
	}
}

/// `wave_head_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69520b8fa970be55(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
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
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x33 = (t12.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x34 = 0u32;
			loop {
				if !(x34 < 32u32) { break; }
				let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t14 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t14.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x34)) as u64) as usize) as *mut u32).write_unaligned((t13.wrapping_add((x33.wrapping_add(4u32.wrapping_mul(x34)) as u64) as usize) as *const u32).read_unaligned());
				let t15 = x34;
				x34 = x34.wrapping_add(1u32);
			}
			let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t16, (t17.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x35 = (t18.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x36 = 0u32;
			loop {
				if !(x36 < 32u32) { break; }
				let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t20.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x36)) as u64) as usize) as *mut u32).write_unaligned((t19.wrapping_add((x35.wrapping_add(4u32.wrapping_mul(x36)) as u64) as usize) as *const u32).read_unaligned());
				let t21 = x36;
				x36 = x36.wrapping_add(1u32);
			}
			let t22 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t22, (t23.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t24 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = (t24.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x38 = 0u32;
			loop {
				if !(x38 < 32u32) { break; }
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t26.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x38)) as u64) as usize) as *mut u32).write_unaligned((t25.wrapping_add((x37.wrapping_add(4u32.wrapping_mul(x38)) as u64) as usize) as *const u32).read_unaligned());
				let t27 = x38;
				x38 = x38.wrapping_add(1u32);
			}
			let t28 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t28, (t29.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t30 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x39 = (t30.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x40 = 0u32;
			loop {
				if !(x40 < 32u32) { break; }
				let t31 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t32.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x40)) as u64) as usize) as *mut u32).write_unaligned((t31.wrapping_add((x39.wrapping_add(4u32.wrapping_mul(x40)) as u64) as usize) as *const u32).read_unaligned());
				let t33 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t35 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t34, (t35.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x41 = (t36.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x42 = 0u32;
			loop {
				if !(x42 < 32u32) { break; }
				let t37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t38.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x42)) as u64) as usize) as *mut u32).write_unaligned((t37.wrapping_add((x41.wrapping_add(4u32.wrapping_mul(x42)) as u64) as usize) as *const u32).read_unaligned());
				let t39 = x42;
				x42 = x42.wrapping_add(1u32);
			}
			let t40 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t41 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t40, (t41.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t42 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x43 = (t42.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x44 = 0u32;
			loop {
				if !(x44 < 32u32) { break; }
				let t43 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t44 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t44.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as usize) as *mut u32).write_unaligned((t43.wrapping_add((x43.wrapping_add(4u32.wrapping_mul(x44)) as u64) as usize) as *const u32).read_unaligned());
				let t45 = x44;
				x44 = x44.wrapping_add(1u32);
			}
			let t46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t47 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t46, (t47.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t48 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x45 = (t48.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x46 = 0u32;
			loop {
				if !(x46 < 32u32) { break; }
				let t49 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t50.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x46)) as u64) as usize) as *mut u32).write_unaligned((t49.wrapping_add((x45.wrapping_add(4u32.wrapping_mul(x46)) as u64) as usize) as *const u32).read_unaligned());
				let t51 = x46;
				x46 = x46.wrapping_add(1u32);
			}
			let t52 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t53 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t52, (t53.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t54 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x47 = (t54.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x48 = 0u32;
			loop {
				if !(x48 < 32u32) { break; }
				let t55 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t56 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t56.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x48)) as u64) as usize) as *mut u32).write_unaligned((t55.wrapping_add((x47.wrapping_add(4u32.wrapping_mul(x48)) as u64) as usize) as *const u32).read_unaligned());
				let t57 = x48;
				x48 = x48.wrapping_add(1u32);
			}
			let t58 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t59 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t58, (t59.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `phase_ixmarks`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i695c2f629b36adbf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z1; 8];
	let mut x9 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 472);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 472);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 472);
	let t10: R<1> = R([vcgeq_u32(x5[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x7 = i7bd9da8edf13e8ee(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = i762c3d951776a804(l, lid0, live, x0, x2b, x2i, x5);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
			let t19: R<1> = R([t18[0]]);
			let t20 = t16 + cat_w(t19, Z1);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26: R<1> = R([vmulq_u32(t25[0], x8[0])]);
			let t27: R<1> = R([vaddq_u32(t24[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t22 + cat_w(t28, Z1);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31: R<1> = R([vaddq_u32(x7[0], t30[0])]);
			let t32 = splat64(x0 as usize as u64);
			let t33 = i9b1c3f4b861184ea(l, lid0, live, t32, t31, 4u32);
			let t34: R<1> = R([x9[0]]);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 472);
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(t36[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t34[0], t38[0])]);
			let t40 = splat(4u32);
			let t41: R<1> = R([vmulq_u32(t40[0], t39[0])]);
			let t42: R<1> = R([vaddq_u32(t33[0], t41[0])]);
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<1> = R([t44[0]]);
			let t46 = splat(!1u32);
			x11 = R([vandq_u32(t45[0], t46[0])]);
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z1;
			loop {
				let t49: R<1> = R([vcgtq_u32(x12[0], x10[0])]);
				let t50: R<1> = R([vaddq_u32(x12[0], t25[0])]);
				let t51: R<1> = R([vcgtq_u32(t50[0], x6[0])]);
				let t52: R<1> = R([vandq_u32(t49[0], t51[0])]);
				t47 = R([vandq_u32(vbicq_u32(t47[0], t48[0]), t52[0])]);
				if !any(&t47) { break; }
				let mut t53 = Z1;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 472);
				let t58: R<1> = R([vmulq_u32(x5[0], t57[0])]);
				let t59: R<1> = R([vaddq_u32(t58[0], x12[0])]);
				let t60: R<1> = R([vsubq_u32(t59[0], t37[0])]);
				let t61: R<1> = R([vmulq_u32(t40[0], t60[0])]);
				let t62: R<1> = R([vaddq_u32(x3[0], t61[0])]);
				let t63: R<1> = R([t62[0]]);
				let t64 = t55 + cat_w(t63, Z1);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69: R<1> = R([vmulq_u32(t25[0], x13[0])]);
				let t70: R<1> = R([vaddq_u32(t68[0], t69[0])]);
				let t71: R<1> = R([t70[0]]);
				let t72 = t66 + cat_w(t71, Z1);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<1> = R([t74[0]]);
				let t76 = splat(!1u32);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				let t78: R<1> = R([vcneq_u32(t77[0], x11[0])]);
				let t79: R<1> = R([vandq_u32(t47[0], t78[0])]);
				if any(&t79) {
					t53 = R([vorrq_u32(t53[0], t79[0])]);
				}
				let t80: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t47[0], live[0]), t48[0]), t53[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 472);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t83x.as_mut_ptr().add(8 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(8 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<1> = R([vld1q_u32(t83x.as_ptr().add(0))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 472);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t87x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(8 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<1> = R([vld1q_u32(t87x.as_ptr().add(0))]);
					let t89: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(472))]);
					let t90: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(472))]);
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
					let t95: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(472))]);
					let t99: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(472))]);
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<1> = R([vshlq_n_u32::<2>(x5[0])]);
					let t104: R<1> = R([vshrq_n_u32::<30>(x5[0])]);
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = ia99faf352a38af3e(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109: R<1> = R([vandq_u32(t80[0], t108[0])]);
					if any(&t109) {
						let t110 = splat(48u32);
						let t111: R<1> = R([vaddq_u32(x7[0], t110[0])]);
						let t112: R<1>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 8]>(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = core::mem::transmute::<[u32; 8], R<1>>(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i9b1c3f4b861184ea(l, lid0, t109, t118, t111, 4u32);
						}
						let t119: R<1> = R([vmulq_u32(t40[0], x6[0])]);
						let t120: R<1> = R([vaddq_u32(t112[0], t119[0])]);
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123: R<1> = R([vorrq_u32(t122[0], t37[0])]);
						let t124 = words1(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = R([vorrq_u32(t48[0], t80[0])]);
				}
				let t125: R<1> = R([vbicq_u32(vandq_u32(t47[0], live[0]), t48[0])]);
				let t126 = x12;
				x12 = R([vaddq_u32(x12[0], t125[0])]);
			}
		}
	}
}

/// `k0_pass_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i699c48316d9fd34a(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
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
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ied166af09aa6ee4c(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ied166af09aa6ee4c(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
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

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69b7e33750a67faf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if ((x2) == (0u32)) {
		res = x5;
		return res;
	}
	if ((x2) == (1u32)) {
		let t0 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t1 = i889334a4d0167dda(l, lid0, live, x3);
		let t2 = i8c3f977d400ef2df(l, lid0, live, t0, (x1 as u64).wrapping_mul(x3 as u64), t1);
		res = x5.wrapping_add(t2 as i64);
		return res;
	}
	if ((x2) == (2u32)) {
		x6 = 0u32;
		x7 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		loop {
			if !(x7.wrapping_sub(x6) > 1u32) { break; }
			x8 = x6.wrapping_add(x7).checked_div(2u32).unwrap_or(0);
			let t3 = i17b04bd68410dd2f(l, lid0, live, x0, x8);
			if ((t3) <= (x1)) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t4 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t5 = i889334a4d0167dda(l, lid0, live, x3);
		let t6 = i8c3f977d400ef2df(l, lid0, live, t4, (x6 as u64).wrapping_mul(x3 as u64), t5);
		res = x5.wrapping_add(t6 as i64);
		return res;
	}
	if ((x2) == (3u32)) {
		let t7: u64;
		if ((x3) == (0u32)) {
			t7 = 0u64;
		} else {
			let t8 = i9f64ced9b7cb9384(l, lid0, live, x0);
			let t9 = i889334a4d0167dda(l, lid0, live, x3);
			t7 = i8c3f977d400ef2df(l, lid0, live, t8, (x1 as u64).wrapping_mul(x3 as u64), t9);
		}
		x9 = t7;
		let t10 = ib8e16e74bc527b71(l, lid0, live, x1, (x0.wrapping_add(32usize) as *const i64).read_unaligned());
		res = x5.wrapping_add(t10).wrapping_add((x0.wrapping_add(40usize) as *const i64).read_unaligned()).wrapping_add(x9 as i64);
		return res;
	}
	if ((x2) == (4u32)) {
		x10 = ibe3b12774145c74b(l, lid0, live, x0);
		x11 = x1.wrapping_shr(7u32 as u32);
		let t11 = i0923fb02808295b1(l, lid0, live, (x0.wrapping_add(16usize) as *const u32).read_unaligned() as u64, x3);
		x12 = t11.wrapping_mul(64u64);
		let t12 = i889334a4d0167dda(l, lid0, live, x3);
		x13 = i8c3f977d400ef2df(l, lid0, live, x10, (x11 as u64).wrapping_mul(x3 as u64), t12);
		let t13 = i889334a4d0167dda(l, lid0, live, x4);
		x14 = i8c3f977d400ef2df(l, lid0, live, x10, x12.wrapping_add((x11 as u64).wrapping_mul(x4 as u64)), t13);
		x15 = (x14 & 127u64) as u32;
		let t14 = i9f64ced9b7cb9384(l, lid0, live, x0);
		let t15 = i889334a4d0167dda(l, lid0, live, x15);
		let t16: u64 = x14.wrapping_shr(7u64 as u32).wrapping_add(((x1 & 127u32) as u64).wrapping_mul(x15 as u64));
		x16 = i8c3f977d400ef2df(l, lid0, live, t14, t16, t15);
		res = x5.wrapping_add(x13 as i64).wrapping_add(x16 as i64);
		return res;
	}
	let t17 = i9f64ced9b7cb9384(l, lid0, live, x0);
	let t18 = i889334a4d0167dda(l, lid0, live, x4);
	x17 = i8c3f977d400ef2df(l, lid0, live, t17, (x1 as u64).wrapping_mul(x4 as u64), t18);
	let t19 = ibe3b12774145c74b(l, lid0, live, x0);
	let t20 = i889334a4d0167dda(l, lid0, live, x3);
	let t21 = i8c3f977d400ef2df(l, lid0, live, t19, x17.wrapping_mul(x3 as u64), t20);
	res = x5.wrapping_add(t21 as i64);
	return res;
}

