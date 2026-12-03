//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_seed_seed_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic69c0d4c4e44bc2c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z1; 4];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i50f14941f585e4f8(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z1;
		x16 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 16];
			let mut t14y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(16 * r), t13[r]); }
			for j in 0..16 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
			x17 = i18020c1d9e92c5db(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 16];
			let mut t17y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t17x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(16 * r), t16[r]); }
			for j in 0..16 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i18020c1d9e92c5db(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = i59cd80ad08d379e9(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 16];
					let mut t21y = [0u32; 16];
					for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
					for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 528u32, t22);
					let t23: R<1>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 16];
						let mut t26y = [0u32; 16];
						for r in 0..1 { vst1q_u32(t26x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(16 * r), t25[r]); }
						for j in 0..16 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<1> = R([vld1q_u32(t26x.as_ptr().add(0))]);
						let t28 = splat(4u32);
						let t29: R<1> = R([vmulq_u32(t28[0], t27[0])]);
						let t30 = splat(384u32);
						let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 16];
						let mut t34y = [0u32; 16];
						for r in 0..1 { vst1q_u32(t34x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(16 * r), t33[r]); }
						for j in 0..16 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36: R<1> = R([vmulq_u32(t35[0], x18[0])]);
					let t37 = splat(1u32);
					let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
					let t39 = splat(4u32);
					let t40: R<1> = R([vmulq_u32(t39[0], t38[0])]);
					let t41 = splat(480u32);
					let t42: R<1> = R([vaddq_u32(t41[0], t40[0])]);
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45: R<1> = R([vaddq_u32(x16[0], t44[0])]);
			let t46 = words1(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48: R<1> = R([vaddq_u32(x16[0], t12[0])]);
		let t49 = words1(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51: R<1> = R([vaddq_u32(x16[0], t50[0])]);
		let t52 = words1(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54: R<1> = R([vaddq_u32(x16[0], t53[0])]);
		let t55 = splat(1u32);
		let t56 = words1(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58: R<1> = R([vaddq_u32(x16[0], t57[0])]);
			let t59 = words1(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `ukl_atomic_load`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a60a85d1b7b2a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0 as *const u32).read_unaligned();
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c09ce1ad2f83b8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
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
		x12 = iacd0be03f57b3ae6(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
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

/// `sk_atomic_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6cf0ad741cf116b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x1 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z1;
		let t6: R<1> = R([vcneq_u32(x2[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8: R<1> = R([vsubq_u32(x2[0], t7[0])]);
		x3 = i7de927e637aaac8c(l, lid0, t4, x1, x2, t8);
		let t9: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		{
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t11: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t11) {
			x2 = x3;
		}
		let t12: R<1> = R([vandq_u32(t4[0], live[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
}

/// `rl_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6e3d9144be532e0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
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
		let t3 = i82db13a05fa554d4(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = i82db13a05fa554d4(l, lid0, live, x0, x3, x4, t4);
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
		let t15 = i4722d9cebd81e845(l, lid0, live, x0, t8, &mut x7, &mut x9);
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
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x9[0]);
				let mut t23 = [0u32; 32];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[16 + j] = (t26 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 32], R<2>>(t23);
			} else {
				t19 = i24e21c856eda1733(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28: R<1> = R([vaddq_u32(x9[1][0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t19 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t32[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `parts_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic75f83983a7ac625(l: &Launch, lid0: u32, x0: R<1>, x1: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let t1 = splat(x1 & 15u32);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(t1);
	let mut t3 = [0u32; 16];
	for j in 0..16 { let v: u32 = match Some((j ^ t2[j] as usize) & 15) { Some(s) if (65535u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = core::mem::transmute::<[u32; 16], R<1>>(t3);
	return res;
}

/// `ch_view_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77ae4622f2e0427(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic78b82b75579f94e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = id5de6e8fea7fc899(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic79e5f9823173c29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `rel_continue_far`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a97ec65ebd02c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(x4);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = splat(x2);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words1(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17: R<1> = R([vorrq_u32(t15[0], t16[0])]);
	let t18 = words1(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `drop_parts_drop_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b9d6ba740827b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_stats_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c327144948ab2e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i56dd51b4131eaad8(l, lid0, live, t0.as_ptr(), x8);
		t4 = i98854e79d964f87d(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wv_held_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c8851ae9be4198(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3: R<1>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t3 = ibd061457d81b382a(l, lid0, live, x1, x2);
		}
		let t9 = i05c227ecb452104f(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = i3f6105b1c25b736d(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic848a1b9e59e9e96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8804ddb89aa1363(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i44227a70812e0d62(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i134db8613b1ab0de(l, lid0, t2, x0, x3);
		let t5 = i53f84efd37c87b54(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8a85980d2634ae8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 16] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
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
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = ie70256970ca01312(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i54cd4115f7e83a6a(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 16];
	let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	for j in 0..16 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..16 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d0e22a2c5c15e8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i9cfba28390378804(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t14 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words1(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words1(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let t19 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words1(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words1(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t24 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t25: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t26 = splat(1u32);
	let t27: R<1> = R([vaddq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vmulq_u32(t6[0], t27[0])]);
	let t29 = splat(t23.wrapping_add(32u32.wrapping_mul(t24)));
	let t30: R<1> = R([vaddq_u32(t29[0], t28[0])]);
	let t31 = ix_on(live, t30);
	res = ld_u32(x6 as *const u8, t31, 1);
	return res;
}

/// `xt_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8e42795002328b7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<1>, x5: *const u8) -> [[u8; 88]; 16] {
	let mut x6 = [[0u8; 88]; 16];
	let mut live = k;
	let mut res: [[u8; 88]; 16] = [[0u8; 88]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 88));
	let t3 = splat64(x1 as usize as u64);
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 88));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words1(t1);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t6[j] as usize * 88));
	let t7 = splat64(x3 as usize as u64);
	let t8 = words1(t1);
	stj_u64(live, t7, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t8[j] as usize * 88));
	let t9 = words1(t1);
	stj_u32(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t9[j] as usize * 88));
	let t10 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t10[j] != 0 { core::ptr::copy(x5, ((x6.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 48); } }
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *const [u8; 88]).read_unaligned(); } }
	return res;
}

/// `fx_inputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic95fc8ed205069ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 <= 1u32;
	if !t0 {
		t0 = a1 == 2u32;
	}
	res = t0;
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `packed_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c37b461257cb30(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 32u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(136u32) as u64) as usize);
	return res;
}

/// `refs_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c5ec104d5cbdcc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `uglycl_gate_run_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9d4602055362e9e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_below`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9eeecf195fa2d54(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(184usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(192usize) as *mut i64).write_unaligned(x2);
}

/// `wave_semi_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica245970ff3bda1a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a95e9a6969dccb9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a95e9a6969dccb9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `replace_rows_replace_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica3ff0eca2c6c8fd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i51499d663f91626f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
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

/// `merge_encsum_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica850d2f825c2548(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2fe7e28ca5775905(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2fe7e28ca5775905(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `kill_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icaddf96784b4e1cc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	let t1 = iota(x5);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), x6[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	x7 = R([vmulq_u32(t3[0], x6[0])]);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), x4[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<1> = R([vld1q_u32(t4x.as_ptr().add(0))]);
	x8 = R([vmulq_u32(t5[0], x4[0])]);
	let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x1 + cat_w(t8, Z1);
	x9 = lda_u32(t9, live);
	let t10: R<1> = R([vsubq_u32(t1[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t10[0])]);
	let t11: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t12: R<1> = R([vcltq_u32(t11[0], x6[0])]);
	let mut t13 = Z1;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		t13 = R([vbslq_u32(t14[0], x3[0], t13[0])]);
	}
	{
		let t16: R<1> = R([vaddq_u32(x7[0], x6[0])]);
		t13 = R([vbslq_u32(t15[0], t16[0], t13[0])]);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t17 = R([vandq_u32(t17[0], t18[0])]);
		if !any(&t17) { break; }
		let mut t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t21: R<1> = R([vandq_u32(t17[0], t20[0])]);
		if any(&t21) {
			t19 = R([vorrq_u32(t19[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t19[0])]);
		if any(&t22) {
			x13 = x12;
			let t23: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t24: R<1> = R([vcltq_u32(t23[0], x4[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x11[0], t25[0])]);
			}
			{
				let t28: R<1> = R([vaddq_u32(x12[0], x4[0])]);
				t25 = R([vbslq_u32(t27[0], t28[0], t25[0])]);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let t31: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x15[0])]);
				let t34: R<1> = R([vaddq_u32(x2[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x1 + cat_w(t35, Z1);
				let t37 = lda_u32(t36, t29);
				let t38: R<1>;
				let t39 = bits(&t29);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
					let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t42 = [0u32; 16];
					let mut t43 = t39;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t40[j], t41[j]);
						t42[j] = if t44 { u32::MAX } else { 0 };
					}
					t38 = core::mem::transmute::<[u32; 16], R<1>>(t42);
				} else {
					t38 = id6c3322b79c14b0c(l, lid0, t29, x0b, x0i, t37, x9);
				}
				let t45: R<1> = R([vandq_u32(t29[0], t38[0])]);
				{
					let t46 = splat(1u32);
					let t47: R<1> = R([vaddq_u32(x15[0], t46[0])]);
					x13 = R([vbslq_u32(t45[0], t47[0], x13[0])]);
				}
				let t48: R<1> = R([vbicq_u32(t29[0], t38[0])]);
				{
					x14 = R([vbslq_u32(t48[0], x15[0], x14[0])]);
				}
			}
			let t49: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t50: R<1> = R([vaddq_u32(x10[0], t49[0])]);
			x10 = R([vbslq_u32(t22[0], t50[0], x10[0])]);
		}
		let t51: R<1> = R([vandq_u32(t17[0], live[0])]);
		let t52: R<1> = R([vaddq_u32(x12[0], x4[0])]);
		x12 = R([vbslq_u32(t51[0], t52[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `consolidate_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb2e1f3e648339a3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i30c826419577f56a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i30c826419577f56a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `perm_span`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icba029c2629288b7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> [[u8; 8]; 16] {
	let [mut x4, mut x5_0, mut x5_4] = [Z1; 3];
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	if !any(&live) { return res; }
	x2 = x0 + splat64(8u64);
	let t0 = addrs_w(x2, live);
	x3 = x0 + splat64(72u64);
	let t1 = addrs_w(x3, live);
	x4 = i7f72b3d970a19051(l, lid0, live, x2, x1);
	let t2 = Z1;
	x5_0 = t2;
	x5_4 = t2;
	x5_0 = t2;
	x5_4 = t2;
	let t3 = i2e9b44fd035b876b(l, lid0, live, x2);
	let t4: R<1> = R([vcltq_u32(x4[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t11 = [0u32; 32];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[16 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t11);
		} else {
			t7 = icfc42eae69312c46(l, lid0, t5, x2, x4);
		}
		let t15 = eq64(t7, x1);
		t6 = R([vbslq_u32(t5[0], t15[0], t6[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t17: R<2>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t21 = [0u32; 32];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				let t24: u64 = t23 as u64;
				t21[j] = t24 as u32;
				t21[16 + j] = (t24 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 32], R<2>>(t21);
		} else {
			t17 = icfc42eae69312c46(l, lid0, t16, x3, x4);
		}
		let t25: R<1> = R([t17[0]]);
		x5_0 = R([vbslq_u32(t16[0], t25[0], x5_0[0])]);
		let t26 = splat(1u32);
		let t27: R<1> = R([vaddq_u32(x4[0], t26[0])]);
		let t28: R<2>;
		let t29 = bits(&t16);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			let mut t32 = [0u32; 32];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				let t35: u64 = t34 as u64;
				t32[j] = t35 as u32;
				t32[16 + j] = (t35 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			t28 = icfc42eae69312c46(l, lid0, t16, x3, t27);
		}
		let t36: R<1> = R([t28[0]]);
		x5_4 = R([vbslq_u32(t16[0], t36[0], x5_4[0])]);
	}
	let mut t37 = [[0u8; 8]; 16];
	let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
	for j in 0..16 { (t37[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t38[j]); (t37[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t39[j]); }
	for j in 0..16 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `delta_group_scan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icba082ff76a8185c(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = Z1;
	x6 = t0;
	x7 = 0u32;
	loop {
		if !(x7 < x2) { break; }
		x8 = x3.wrapping_add(x7);
		let t1 = iota(x8);
		let t2 = splat(x2);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let t6: R<1>;
			if (4u32) == 4u32 && ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(16 * r))));
			} else {
				let mut t8 = Z1;
				if ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t12 = ix_on(t3, t11);
					t8 = ld_u32(x0 as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x9 = t4;
		let t13 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t14 = iota(0u32);
		x10_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x10_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x8) as u64 + 15) <= u32::MAX as u64 && ((x8) as u64) >= ((x2) as u64)) {
		} else if ((x8) as u64 + 15) < ((x2) as u64) {
			let t15: R<1> = R([vaddq_u32(x6[0], x10_0[0])]);
			let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t17 = words1(t16);
			stjf_u32(t15, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		} else {
			let t18 = splat(x2);
			let t19: R<1> = R([vcltq_u32(t1[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t21: R<1> = R([vaddq_u32(x6[0], x10_0[0])]);
				let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
				let t23 = words1(t22);
				stj_u32(t20, t21, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
			}
		}
		x6 = R([vaddq_u32(x6[0], x10_4[0])]);
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbab8ffa7e9ae6ea(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 304);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 304);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 304);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i74bcc09541c91d47(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 304);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 304);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `delta_sort_to`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb71b0266e4bfc8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `enc_first_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbc7c08dd4988d52(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 as u64).wrapping_mul(64u64).checked_div(x1 as u64).unwrap_or(0) as u32;
	return res;
}

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbecdb72ff88ee7a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	res = id511644f306e57bf(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `merge_open_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc12245b0685a789(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i9200ec78b43360e8(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vmvnq_u32(t20[0])]);
	let mut t22: R<1> = t20;
	if any(&t21) {
		let t23: R<1>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 16];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			let t28 = if9cb0dc09e4ef856(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = R([vbslq_u32(t21[0], t23[0], t22[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t31 = i8529fe52b165be2c(l, lid0, live, t29, t15.as_ptr(), t30);
		i1db7c5ba0685cdba(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t31.as_ptr(), 2u32, arg5);
		let t32 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t32) {
			let t33 = i78f67fed557d87ff(l, lid0, live, t15.as_ptr(), x17);
			i4989127975b19780(l, lid0, live, x17, t33.as_ptr(), arg5);
		}
		let t34 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t34) {
			let t35 = i78f67fed557d87ff(l, lid0, live, t15.as_ptr(), x17);
			i584787ac85ad510d(l, lid0, live, t15.as_ptr(), x17, t35.as_ptr(), arg5);
		}
	}
}

/// `src_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc6aaa53443cdadb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc75d240d0822501(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<1> {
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
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				i1f036dd376d92b34(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], x3, x4, t35[j]);
			}
		} else {
			i34d323c57ea661fb(l, lid0, live, x0, t23, t25, x3, x4, t26);
		}
		x10 = t7;
		x10 = splat(4u32);
		let t37 = splat(72u32);
		let t38: R<1> = R([vaddq_u32(x8[0], t37[0])]);
		let t39: R<1> = R([vaddq_u32(x8[0], t24[0])]);
		let t40 = splat(x4.wrapping_mul(776u32));
		let t41: R<1> = R([vaddq_u32(t39[0], t40[0])]);
		let t42 = splat(6u32);
		ie91df85af503c493(l, lid0, live, x0, t38, t41, &mut x10, 1u32, t42);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `extra_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc902e6f7f316a22(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5: R<1>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t5 = ib506404988dba191(l, lid0, t0, x0, x2);
		}
		let t11 = splat(32u32);
		let t12: R<1> = R([vceqq_u32(t5[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = R([vaddq_u32(x1[0], t13[0])]);
			let t16 = Z1;
			let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
			t14 = R([vbslq_u32(t13[0], t17[0], t14[0])]);
		}
		let t18: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			let t19 = x0 + splat64(64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64);
			let t20 = lda_u8(t19, t18);
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t21: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t22 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x1[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccf92246b536d40a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = i23fa898e87babca6(l, lid0, live, x0, x1);
	let t0 = i3190d2aeec91e013(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = i9d717b69ec7f538a(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = i62d8bbccd25488cd(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = i2caa2bd41f18fd1a(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = idb16c44b2d552bb4(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = if298084b9426c423(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `phase_stats`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd2038431d9b0895(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z1; 7];
	let [mut x13, mut x14, mut x16] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z1;
	x7 = t0;
	x8 = splat(x3);
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut x7_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut x8_j: u32 = t5[j];
				loop {
					if !(x8_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned())) { break; }
					x8_j = x8_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					let t6 = x7_j;
					x7_j = x7_j.wrapping_add(1u32);
				}
				let mut t7 = words1(x7);
				t7[j] = x7_j as u32;
				x7 = regs1(t7);
				let mut t8 = words1(x8);
				t8[j] = x8_j as u32;
				x8 = regs1(t8);
			}
			break;
		}
		let t9 = iota(x2i);
		let t10: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(112))]);
		let t11: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(112))]);
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t16: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = lda_u32(t18, t1);
		let t20: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(112))]);
		let t21: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(112))]);
		let t22 = cat_w(lo(t20), lo(t21));
		let t23 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t22;
		let t24 = cat_w(lo(t23), hi(t23));
		let t25: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t26: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t27 = cat_w(t25, t26);
		let t28 = t24 + t27;
		let t29 = lda_u32(t28, t1);
		let t30: R<1> = R([vmulq_u32(t19[0], t29[0])]);
		let t31: R<1> = R([vcgeq_u32(x8[0], t30[0])]);
		t1 = R([vandq_u32(t1[0], t31[0])]);
		if !any(&t1) { break; }
		let t32: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(112))]);
		let t33: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(112))]);
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t38: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t39 = cat_w(t37, t38);
		let t40 = t36 + t39;
		let t41 = lda_u32(t40, t1);
		let t42: R<1> = R([vmulq_u32(t9[0], vdupq_n_u32(112))]);
		let t43: R<1> = R([vmulhiq_u32(t9[0], vdupq_n_u32(112))]);
		let t44 = cat_w(lo(t42), lo(t43));
		let t45 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t44;
		let t46 = cat_w(lo(t45), hi(t45));
		let t47: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t48: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t49 = cat_w(t47, t48);
		let t50 = t46 + t49;
		let t51 = lda_u32(t50, t1);
		let t52: R<1> = R([vmulq_u32(t41[0], t51[0])]);
		let t53: R<1> = R([vsubq_u32(x8[0], t52[0])]);
		x8 = R([vbslq_u32(t1[0], t53[0], x8[0])]);
		let t54 = x7;
		x7 = R([vsubq_u32(x7[0], t1[0])]);
	}
	let t55 = iota(x2i);
	let t56: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(112))]);
	let t57: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(112))]);
	let t58 = cat_w(lo(t56), lo(t57));
	let t59 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t58;
	let t60 = cat_w(lo(t59), hi(t59));
	let t61: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
	let t62: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
	let t63 = cat_w(t61, t62);
	let t64 = t60 + t63;
	let t65 = lda_u32(t64, splat(u32::MAX));
	let mut t66x = [0u32; 16];
	let mut t66y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t66x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t66y.as_mut_ptr().add(16 * r), t65[r]); }
	for j in 0..16 { t66x[j] = (t66x[j] as u32).checked_div(t66y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t66x.as_ptr().add(0))]);
	let t67: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(112))]);
	let t68: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(112))]);
	let t69 = cat_w(lo(t67), lo(t68));
	let t70 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t69;
	let t71 = cat_w(lo(t70), hi(t70));
	let t72: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
	let t73: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
	let t74 = cat_w(t72, t73);
	let t75 = t71 + t74;
	let t76 = lda_u32(t75, splat(u32::MAX));
	let mut t77x = [0u32; 16];
	let mut t77y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t77x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t77y.as_mut_ptr().add(16 * r), t76[r]); }
	for j in 0..16 { t77x[j] = (t77x[j] as u32).checked_rem(t77y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t77x.as_ptr().add(0))]);
	let t78: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let mut t79 = Z1;
	let t80: R<1> = R([vmvnq_u32(t78[0])]);
	if any(&t78) {
		let t81: R<1>;
		let t82 = bits(&t78);
		if t82.count_ones() <= 2 {
			let mut t83 = [0u32; 16];
			let mut t84 = t82;
			while t84 != 0 {
				let j = t84.trailing_zeros() as usize;
				t84 &= t84 - 1;
				let t85: *const u8 = (x2b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t86 = i089732c819d78a5d(l, lid0, splat(u32::MAX), t85);
				t83[j] = t86;
			}
			t81 = core::mem::transmute::<[u32; 16], R<1>>(t83);
		} else {
			t81 = i6e17e9c1d8cb93cb(l, lid0, t78, x2b.wrapping_add(40u64 as usize), x2i);
		}
		t79 = R([vbslq_u32(t78[0], t81[0], t79[0])]);
	}
	if any(&t80) {
		let t87: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(112))]);
		let t88: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(112))]);
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64(x2b as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t93: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		let t96 = lda_u32(t95, t80);
		let t97: R<1>;
		let t98 = bits(&t80);
		if t98.count_ones() <= 2 {
			let t99 = core::mem::transmute::<R<1>, [u32; 16]>(t96);
			let mut t100 = [0u32; 16];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x0, t99[j]);
				t100[j] = t102;
			}
			t97 = core::mem::transmute::<[u32; 16], R<1>>(t100);
		} else {
			let t103 = splat64(x0 as usize as u64);
			t97 = i3f17f166ad8bc938(l, lid0, t80, t103, t96);
		}
		t79 = R([vbslq_u32(t80[0], t97[0], t79[0])]);
	}
	x11 = t79;
	let t104 = splat(1u32);
	let t105: R<1> = R([vaddq_u32(x10[0], t104[0])]);
	let t106 = splat(1024u32);
	let t107: R<1> = R([vmulq_u32(t105[0], t106[0])]);
	let t108: R<1> = R([vcltq_u32(t107[0], x11[0])]);
	let mut t109 = Z1;
	let t110: R<1> = R([vmvnq_u32(t108[0])]);
	{
		let t111: R<1> = R([vaddq_u32(x10[0], t104[0])]);
		let t112: R<1> = R([vmulq_u32(t111[0], t106[0])]);
		t109 = R([vbslq_u32(t108[0], t112[0], t109[0])]);
	}
	{
		t109 = R([vbslq_u32(t110[0], x11[0], t109[0])]);
	}
	x12 = t109;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t113: R<1> = R([vmulq_u32(x10[0], t106[0])]);
	let t114 = iota(x4);
	x15 = R([vaddq_u32(t113[0], t114[0])]);
	let mut t115 = live;
	loop {
		let t116: R<1> = R([vcltq_u32(x15[0], x12[0])]);
		t115 = R([vandq_u32(t115[0], t116[0])]);
		if !any(&t115) { break; }
		let t117: R<1> = R([vceqq_u32(x7[0], t0[0])]);
		let mut t118 = Z2;
		let t119: R<1> = R([vandq_u32(t115[0], t117[0])]);
		let t120: R<1> = R([vbicq_u32(t115[0], t117[0])]);
		if any(&t119) {
			let t121 = i658249f7e78aff5c(l, lid0, t119, x2b.wrapping_add(40u64 as usize), x2i, x15, x9);
			t118 = R(core::array::from_fn(|r| vbslq_u32(t119[0], t121[r], t118[r])));
		}
		if any(&t120) {
			let t122: R<1> = R([vmulq_u32(t55[0], vdupq_n_u32(112))]);
			let t123: R<1> = R([vmulhiq_u32(t55[0], vdupq_n_u32(112))]);
			let t124 = cat_w(lo(t122), lo(t123));
			let t125 = splat64(x2b as usize as u64) + t124;
			let t126 = cat_w(lo(t125), hi(t125));
			let t127: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
			let t128: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
			let t129 = cat_w(t127, t128);
			let t130 = t126 + t129;
			let t131 = lda_u32(t130, t120);
			let t132: R<2>;
			let t133 = bits(&t120);
			if t133.count_ones() <= 2 {
				let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t131);
				let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t137 = [0u32; 32];
				let mut t138 = t133;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, t134[j], t135[j], t136[j]);
					t137[j] = vgetq_lane_u32::<0>(t139[0]);
					t137[16 + j] = vgetq_lane_u32::<0>(t139[1]);
				}
				t132 = core::mem::transmute::<[u32; 32], R<2>>(t137);
			} else {
				let t140 = splat64(x0 as usize as u64);
				t132 = ic3bf9e2590c16834(l, lid0, t120, t140, t131, x15, x9);
			}
			t118 = R(core::array::from_fn(|r| vbslq_u32(t120[0], t132[r], t118[r])));
		}
		x16 = t118;
		let t141 = lt64s(x16, x13);
		let mut t142 = Z2;
		let t143: R<1> = R([vandq_u32(t115[0], t141[0])]);
		let t144: R<1> = R([vbicq_u32(t115[0], t141[0])]);
		{
			t142 = R(core::array::from_fn(|r| vbslq_u32(t143[0], x16[r], t142[r])));
		}
		{
			t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], x13[r], t142[r])));
		}
		x13 = R(core::array::from_fn(|r| vbslq_u32(t115[0], t142[r], x13[r])));
		let t145 = lt64s(x14, x16);
		let mut t146 = Z2;
		let t147: R<1> = R([vandq_u32(t115[0], t145[0])]);
		let t148: R<1> = R([vbicq_u32(t115[0], t145[0])]);
		{
			t146 = R(core::array::from_fn(|r| vbslq_u32(t147[0], x16[r], t146[r])));
		}
		{
			t146 = R(core::array::from_fn(|r| vbslq_u32(t148[0], x14[r], t146[r])));
		}
		x14 = R(core::array::from_fn(|r| vbslq_u32(t115[0], t146[r], x14[r])));
		let t149: R<1> = R([vandq_u32(t115[0], live[0])]);
		let t150 = splat(x5);
		x15 = R([vaddq_u32(x15[0], t150[0])]);
	}
	x13 = i4e10f74ab2c336b8(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i4e10f74ab2c336b8(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
		return;
	} else {
		let t151: R<1> = R([vcneq_u32(t114[0], t0[0])]);
		let t152: R<1> = R([vandq_u32(live[0], t151[0])]);
		{
			live = R([vbicq_u32(live[0], t152[0])]);
		}
		if any(&live) {
			let t153 = iota(x1i);
			let t154 = ix_on(live, t153);
			let t155 = ld_u64(x1b as *const u8, t154, 104);
			let t156 = ix_on(live, t153);
			let t157 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t156, 104);
			let t158 = splat(16u32.wrapping_mul(x3));
			let t159: R<1> = R([vaddq_u32(t157[0], t158[0])]);
			let t160: R<1> = R([t159[0]]);
			let t161 = t155 + cat_w(t160, Z1);
			sta_u64(t161, live, x13);
			let t162 = ix_on(live, t153);
			let t163 = ld_u64(x1b as *const u8, t162, 104);
			let t164 = ix_on(live, t153);
			let t165 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t164, 104);
			let t166 = splat(16u32.wrapping_mul(x3));
			let t167: R<1> = R([vaddq_u32(t165[0], t166[0])]);
			let t168 = splat(8u32);
			let t169: R<1> = R([vaddq_u32(t167[0], t168[0])]);
			let t170: R<1> = R([t169[0]]);
			let t171 = t163 + cat_w(t170, Z1);
			sta_u64(t171, live, x14);
		}
	}
}

/// `probe_order`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd2ffb5d024fa7d7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z1; 17];
	let [mut x2, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	for j in 0..16 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<1> = R([vld1q_u32(t6xl.as_ptr().add(0))]);
	let t8: R<1> = R([vld1q_u32(t6xh.as_ptr().add(0))]);
	let t9 = cat_w(t7, t8);
	x3 = R([t9[0]]);
	let t10 = splat(40u32);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x4 = ia794f45399d118eb(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
	x5 = ia794f45399d118eb(l, lid0, live, x2, t13);
	let t14: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	let t15 = i9b1c3f4b861184ea(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(172u64);
	sta_u32(t16, live, t15);
	let t17 = Z1;
	x6 = t17;
	x7 = x4;
	let t18: R<1> = R([vcneq_u32(x5[0], t17[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vaddq_u32(x3[0], t12[0])]);
		let t21: R<1>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(t20);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			t21 = i9b1c3f4b861184ea(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29: R<1> = R([vcltq_u32(x9[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
			let mut t31: R<1> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x9[0])]);
				let t34: R<1> = R([vaddq_u32(x8[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x2 + cat_w(t35, Z1);
				let t37 = lda_u64(t36, t30);
				let t38: R<2>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut t41 = [0u32; 32];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t40[16 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[16 + j] = (t44 >> 32) as u32;
					}
					t38 = core::mem::transmute::<[u32; 32], R<2>>(t41);
				} else {
					t38 = ib7ea59d01a9d09cb(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = R([vbslq_u32(t30[0], t45[0], t31[0])]);
			}
			t28 = R([vandq_u32(t28[0], t31[0])]);
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = R([vsubq_u32(x9[0], t28[0])]);
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48: R<1> = R([vcltq_u32(x10[0], x5[0])]);
			let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52: R<1> = R([vmulq_u32(t51[0], x10[0])]);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				let t54: R<1> = R([t53[0]]);
				let t55 = x2 + cat_w(t54, Z1);
				let t56 = lda_u64(t55, t49);
				let t57: R<2>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut t60 = [0u32; 32];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[16 + j] = (t63 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t60);
				} else {
					t57 = ib7ea59d01a9d09cb(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = R([vbslq_u32(t49[0], t64[0], t50[0])]);
			}
			t47 = R([vandq_u32(t47[0], t50[0])]);
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = R([vsubq_u32(x10[0], t47[0])]);
		}
		let t66: R<1> = R([vcgtq_u32(x9[0], t17[0])]);
		let mut t67 = Z1;
		let t68: R<1> = R([vandq_u32(t19[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t19[0], t66[0])]);
		{
			let t70 = splat(1u32);
			let t71: R<1> = R([vsubq_u32(x9[0], t70[0])]);
			t67 = R([vbslq_u32(t68[0], t71[0], t67[0])]);
		}
		{
			t67 = R([vbslq_u32(t69[0], t17[0], t67[0])]);
		}
		let t72 = splat(64u32);
		let t73: R<1> = R([vmulq_u32(t67[0], t72[0])]);
		x6 = R([vbslq_u32(t19[0], t73[0], x6[0])]);
		let t74: R<1> = R([vmulq_u32(x10[0], t72[0])]);
		let t75: R<1> = R([vcltq_u32(t74[0], x4[0])]);
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t19[0], t75[0])]);
		let t78: R<1> = R([vbicq_u32(t19[0], t75[0])]);
		{
			let t79: R<1> = R([vmulq_u32(x10[0], t72[0])]);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], x4[0], t76[0])]);
		}
		x7 = R([vbslq_u32(t19[0], t76[0], x7[0])]);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82: R<1> = R([vaddq_u32(x3[0], t81[0])]);
	x12 = ia794f45399d118eb(l, lid0, live, x2, t82);
	let t83: R<1> = R([vcneq_u32(x12[0], t17[0])]);
	let t84 = x0 + splat64(136u64);
	let t85 = lda_u32(t84, live);
	let t86: R<1> = R([vcgeq_u32(t85[0], x11[0])]);
	let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
	let t88: R<1> = R([vandq_u32(live[0], t87[0])]);
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91: R<1> = R([vcltq_u32(t90[0], x11[0])]);
			t89 = R([vandq_u32(t89[0], t91[0])]);
			if !any(&t89) { break; }
			let t92: R<2>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t95 = [0u32; 32];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t94[16 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[16 + j] = (t98 >> 32) as u32;
				}
				t92 = core::mem::transmute::<[u32; 32], R<2>>(t95);
			} else {
				t92 = ib7ea59d01a9d09cb(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t100[r], x13[r])));
			let t101: R<1> = R([vandq_u32(t89[0], live[0])]);
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103: R<1> = R([vaddq_u32(x3[0], t81[0])]);
		let t104: R<1>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t107 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
			let mut t108 = [0u32; 16];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t106[16 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = core::mem::transmute::<[u32; 16], R<1>>(t108);
		} else {
			t104 = i9b1c3f4b861184ea(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = R([t111[0]]);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z1;
		loop {
			let t114: R<1> = R([vcltq_u32(x18[0], x7[0])]);
			t112 = R([vandq_u32(vbicq_u32(t112[0], t113[0]), t114[0])]);
			if !any(&t112) { break; }
			let t115: R<1> = R([vaddq_u32(x15[0], x18[0])]);
			let t116: R<1> = R([t115[0]]);
			let t117 = x2 + cat_w(t116, Z1);
			let t118 = lda_u8(t117, t112);
			let t119: R<1> = R([vceqq_u32(t118[0], x16[0])]);
			let t120: R<1> = R([vandq_u32(t112[0], t119[0])]);
			let mut t121: R<1> = t119;
			if any(&t120) {
				let t122 = i3c66931203d71590(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124: R<1> = R([vceqq_u32(t122[0], t123[0])]);
				t121 = R([vbslq_u32(t120[0], t124[0], t121[0])]);
			}
			let t125: R<1> = R([vandq_u32(t112[0], t121[0])]);
			if any(&t125) {
				x17 = R([vbslq_u32(t125[0], x18[0], x17[0])]);
				t113 = R([vorrq_u32(t113[0], t125[0])]);
			}
			let t126: R<1> = R([vbicq_u32(vandq_u32(t112[0], live[0]), t113[0])]);
			let t127 = splat(1u32);
			let t128: R<1> = R([vaddq_u32(x18[0], t127[0])]);
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130: R<1> = R([vcltq_u32(x17[0], x7[0])]);
		let t131: R<1> = R([vandq_u32(t88[0], t130[0])]);
		{
			let t132 = splat(1u32);
			let t133: R<1> = R([vaddq_u32(x17[0], t132[0])]);
			x19 = R([vbslq_u32(t131[0], t133[0], x19[0])]);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
						let mut x2_j: *const u8 = ((t137[16 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words1(x19);
						t144[j] = x19_j as u32;
						x19 = regs1(t144);
					}
					break;
				}
				let t145: R<1> = R([vcltq_u32(x19[0], x7[0])]);
				let t146: R<1> = R([vaddq_u32(x15[0], x19[0])]);
				let t147: R<1> = R([t146[0]]);
				let t148 = x2 + cat_w(t147, Z1);
				let t149 = lda_u8(t148, t134);
				let t150: R<1> = R([vceqq_u32(t149[0], x16[0])]);
				let t151: R<1> = R([vandq_u32(t145[0], t150[0])]);
				t134 = R([vandq_u32(t134[0], t151[0])]);
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = R([vsubq_u32(x19[0], t134[0])]);
			}
			let mut t153 = t131;
			loop {
				let t154: R<1> = R([vaddq_u32(x17[0], t132[0])]);
				let t155: R<1> = R([vcgtq_u32(x19[0], t154[0])]);
				let t156: R<1> = R([vandq_u32(t153[0], t155[0])]);
				let mut t157: R<1> = t155;
				if any(&t156) {
					let t158: R<1> = R([vsubq_u32(x19[0], t132[0])]);
					let t159 = i3c66931203d71590(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161: R<1> = R([vcneq_u32(t159[0], t160[0])]);
					t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
				}
				t153 = R([vandq_u32(t153[0], t157[0])]);
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = R([vaddq_u32(x19[0], t153[0])]);
			}
		}
		let t163 = x0 + splat64(160u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(164u64);
		sta_u32(t164, t88, x19);
		live = R([vbicq_u32(live[0], t88[0])]);
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t165 = R([vandq_u32(t165[0], t166[0])]);
			if !any(&t165) { break; }
			let t167: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x20 = R([vshlq_u32(t167[0], vdupq_n_s32(-1))]);
			let t168 = x0 + splat64(136u64);
			let t169 = lda_u32(t168, t165);
			let t170 = i3c66931203d71590(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t170[0]), vreinterpretq_s32_u32(t171[0]))]);
			let t173: R<1> = R([vandq_u32(t165[0], t172[0])]);
			{
				let t174 = splat(1u32);
				let t175: R<1> = R([vaddq_u32(x20[0], t174[0])]);
				x6 = R([vbslq_u32(t173[0], t175[0], x6[0])]);
			}
			let t176: R<1> = R([vbicq_u32(t165[0], t172[0])]);
			{
				x7 = R([vbslq_u32(t176[0], x20[0], x7[0])]);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178: R<1> = R([vcltq_u32(x21[0], x4[0])]);
			let t179: R<1> = R([vandq_u32(t177[0], t178[0])]);
			let mut t180: R<1> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(136u64);
				let t182 = lda_u32(t181, t179);
				let t183 = i3c66931203d71590(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185: R<1> = R([vceqq_u32(t183[0], t184[0])]);
				t180 = R([vbslq_u32(t179[0], t185[0], t180[0])]);
			}
			t177 = R([vandq_u32(t177[0], t180[0])]);
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = R([vsubq_u32(x21[0], t177[0])]);
		}
		let t187 = x0 + splat64(160u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(164u64);
		sta_u32(t188, live, x21);
	}
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd45087a90455ab4(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	let t0 = i1cba9b614f67d330(l, lid0, splat(u32::MAX), x0, x1);
	res = t0 as i64;
	return res;
}

/// `k0_is_statement`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd4bbc9bd30db161(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let mut t0 = splat(if x1 != 0u32 { u32::MAX } else { 0 });
	if (((x1) != (0u32))) {
		let t1 = ifdd5201f30056a9e(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		let t2 = Z1;
		t0 = R([vceqq_u32(t1[0], t2[0])]);
	}
	let mut t3: R<1> = t0;
	if any(&t0) {
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i44cc0483fd77e7fd(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = i44cc0483fd77e7fd(l, lid0, t0, x0, x1);
		}
		t3 = R([vbslq_u32(t0[0], t4[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ukl_atomic_store`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd6747b5aa9dac9c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	sta_u32(x0, live, x1);
}

/// `enc_region`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd6fecdc31029bc9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(x1);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x6);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2));
}

/// `ukl_sg_inclusive_sum`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd8e507a95feb1e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = ib77537da819f33f2(l, lid0, live, x0, x1);
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdb8a3469405e6fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i096e30986a79374c(l, lid0, live, x0, x2, 4u32);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = x3.checked_div(8u32).unwrap_or(0) == a0;
	}
	let t1: u32;
	if t0 {
		t1 = x3.checked_rem(8u32).unwrap_or(0);
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `ukl_atomic_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdbd8537707d5465(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_min(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `cache_slots`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdebbcf750390b4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `own_alive`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice2c97a2e3df69ac(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t6, 80);
		x2 = R([vsubq_u32(x1[0], t7[0])]);
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t10 = i2af5ae17bf97d19d(l, lid0, live, t9, x2);
		}
		let t17: R<1> = R([vandq_u32(live[0], t10[0])]);
		let mut t18: R<1> = t10;
		if any(&t17) {
			let t19 = ix_on(t17, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 80);
			let t21: R<1>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
				let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t25 = [0u32; 16];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
					t25[j] = t27 as u32;
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
			} else {
				t21 = i04388703f7e34912(l, lid0, t17, t20, x2);
			}
			let t28 = splat(0i32 as u32);
			let t29: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t28[0]))]);
			t18 = R([vbslq_u32(t17[0], t29[0], t18[0])]);
		}
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_for_reads`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice4fd4076bf65f80(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z1; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	let t0 = i99ba57168d0dc66d(l, lid0, live, x0, 32u32);
	x3 = i0ad452a6699a07a1(l, lid0, live, t0.as_ptr());
	let t1: R<1> = R([x1[0]]);
	let t2 = ge64(splat64(x3), cat_w(t1, Z1));
	let t3: R<1> = R([vandq_u32(vdupq_n_u32(if x3 >= 2u64 { u32::MAX } else { 0 }), t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let t5 = i18a1b3b9a4907977(l, lid0, live, t0.as_ptr(), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
		let t8 = ix_on(live, t6);
		x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
		let t9 = ix_on(live, t6);
		x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
		let t10 = ix_on(live, t6);
		x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
		let t11 = ix_on(live, t6);
		x4_16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
		let t12 = ix_on(live, t6);
		x4_20 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t12, 64);
		let t13 = ix_on(live, t6);
		x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
		let t14 = ix_on(live, t6);
		x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
		let t15 = ix_on(live, t6);
		x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
		let t16 = ix_on(live, t6);
		x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
		let t17 = ix_on(live, t6);
		x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
		let t18 = ix_on(live, t6);
		x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
		let t19 = ix_on(live, t6);
		x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
		let t20 = ix_on(live, t6);
		x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
		let t21 = ix_on(live, t6);
		x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
		let t22 = ix_on(live, t6);
		x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
		let t23 = splat(5u32);
		let t24: R<1> = R([vceqq_u32(x4_0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t24[0], live[0])]);
		if any(&t25) {
			let mut t26 = [[0u8; 64]; 16];
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x4_0);
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x4_4);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x4_16);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x4_20);
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x4_28);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x4_32);
			let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4_36);
			let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x4_40);
			let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x4_44);
			let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x4_48);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x4_52);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x4_56);
			let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x4_60);
			for j in 0..16 { (t26[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t27[j]); (t26[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t28[j]); (t26[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t29[j]); (t26[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t30[j]); (t26[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t31[j]); (t26[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t32[j]); (t26[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t33[j]); (t26[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t34[j]); (t26[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t35[j]); (t26[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t36[j]); (t26[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t37[j]); (t26[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t38[j]); (t26[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t39[j]); (t26[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t40[j]); (t26[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t41[j]); (t26[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t42[j]); }
			for j in 0..16 { { res[j] = (((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			return res;
		}
	}
	let t43 = i6a3b36628f030456(l, lid0, live, t0.as_ptr());
	for j in 0..16 { { res[j] = (t43.as_ptr() as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `clif_rows_width`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice917ba9f9d7e38d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = Z1;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x4);
	x5 = i4d811ae6bb673851(l, lid0, live, t0, x3, t1);
	let t2 = ix_on(live, x5);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	res = x6;
	return res;
}

