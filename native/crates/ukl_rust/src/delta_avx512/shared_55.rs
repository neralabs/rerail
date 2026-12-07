//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_stats_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc43efd32d92278e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i20f84c9e63179739(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ib27b4457c0149f1e(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	let t23 = i90881fc96c8a172c(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	i97f73142366e2b0a(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `anti_rows_anti_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcd0b3d954674b44(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i4a10d63a87ed7ff0(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `anti_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idce2665280f603ee(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_popcount32`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcf82539536700f9(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 as u32).count_ones() as u32;
	return res;
}

/// `sk_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd3d466807323926(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let [mut x4, mut x5, mut x7] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x4 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	x5 = ie4bbd2ef4cb219d2(l, lid0, live, x3);
	let t0 = ix_on(live, x4);
	let t1 = ld_u8(x0.wrapping_add(80usize) as *const u8, t0, 1);
	let t2: R<1> = R([vcgtq_u32(x5[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([vandq_u32(x5[0], vdupq_n_u32(255))]);
		let t5 = words1(x4);
		stj_u8(t3, t4, |j| (x0.wrapping_add(80usize) as *mut u8).add(t5[j] as usize * 1));
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t6 = if322c36acae7367f(l, lid0, live, x4, x5);
		let t7 = ix_on(live, t6);
		let t8 = x0.wrapping_add(51536usize) as *const u32;
		let mut t9 = Z1;
		let t10 = words1(t7);
		t9 = ldj_u32(|j| t8.add(t10[j] as usize) as *const u8);
		let t11 = splat(x2 as u32);
		let t12: R<1> = R([vaddq_u32(t9[0], t11[0])]);
		let t13 = words1(t6);
		stj_u32(live, t12, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	i8a9a5e70d8177ca8(l, lid0, live, x0, x3, x2 as i64);
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		let t14 = iad8f16fdb2e20327(l, lid0, live, x0, x1, x2);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			i799eab891560be4c(l, lid0, live, x0);
			x6 = 0u32;
			loop {
				if !((x6 as u64) < (x0.wrapping_add(48usize) as *const u64).read_unaligned()) { break; }
				let mut t16: bool = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
				if t16 {
					t16 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
				}
				if t16 {
					let t17: i64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t18: u64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i5762d2261d77eb42(l, lid0, live, x0, t17, t18);
				}
				let t19 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			i7d180aa8a3427080(l, lid0, live, x0, x1, x2);
			id69a61805849c379(l, lid0, live, x0);
		}
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			let t20 = i9a973df47c4d60b2(l, lid0, live, x0, x1, x2);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = ib7c24f594b631e17(l, lid0, live, x1);
				let t23 = splat(if (x0.wrapping_add(32usize) as *const u64).read_unaligned() < 1024u64 { u32::MAX } else { 0 });
				x7 = R([vandq_u32(t22[0], t23[0])]);
				let t24: R<1> = R([vandq_u32(live[0], x7[0])]);
				{
					let t25 = bits(&t24);
					if t25.count_ones() <= 2 {
						let mut t26 = t25;
						while t26 != 0 {
							let j = t26.trailing_zeros() as usize;
							t26 &= t26 - 1;
							i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i81cd153d6211179d(l, lid0, t24, x0);
					}
				}
				let t27: R<1> = R([vbicq_u32(live[0], x7[0])]);
				{
					let t28 = bits(&t27);
					if t28.count_ones() <= 2 {
						let mut t29 = t28;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i799eab891560be4c(l, lid0, t27, x0);
					}
				}
				x8 = 0u32;
				't30: loop {
					if !(x8 < 4096u32) { break; }
					't31: {
						x9 = (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
						if ((x9) == (0u64)) {
							break 't31;
						}
						let t32: R<1> = R([vandq_u32(live[0], x7[0])]);
						{
							let t33 = bits(&t32);
							if t33.count_ones() <= 2 {
								let mut t34 = t33;
								while t34 != 0 {
									let j = t34.trailing_zeros() as usize;
									t34 &= t34 - 1;
									i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								i35b2ba8b658743f1(l, lid0, t32, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
						let t35: R<1> = R([vbicq_u32(live[0], x7[0])]);
						{
							let t36 = bits(&t35);
							if t36.count_ones() <= 2 {
								let mut t37 = t36;
								while t37 != 0 {
									let j = t37.trailing_zeros() as usize;
									t37 &= t37 - 1;
									i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								i5762d2261d77eb42(l, lid0, t35, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
					}
					let t38 = x8;
					x8 = x8.wrapping_add(1u32);
				}
				let t39: R<1> = R([vandq_u32(live[0], x7[0])]);
				if any(&t39) {
					let t40: R<1>;
					let t41 = bits(&t39);
					if t41.count_ones() <= 2 {
						let t42 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
						let mut t43 = [0u32; 16];
						let mut t44 = t41;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = id4f92de0a7d7b1fd(l, lid0, splat(u32::MAX), x0, ((t42[16 + j] as u64) << 32 | t42[j] as u64) as i64, x2);
							t43[j] = if t45 { u32::MAX } else { 0 };
						}
						t40 = core::mem::transmute::<[u32; 16], R<1>>(t43);
					} else {
						t40 = iad8f16fdb2e20327(l, lid0, t39, x0, x1, x2);
					}
				}
				let t46: R<1> = R([vbicq_u32(live[0], x7[0])]);
				if any(&t46) {
					let t47 = bits(&t46);
					if t47.count_ones() <= 2 {
						let t48 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
						let mut t49 = t47;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, ((t48[16 + j] as u64) << 32 | t48[j] as u64) as i64, x2);
						}
					} else {
						i7d180aa8a3427080(l, lid0, t46, x0, x1, x2);
					}
					let t50 = bits(&t46);
					if t50.count_ones() <= 2 {
						let mut t51 = t50;
						while t51 != 0 {
							let j = t51.trailing_zeros() as usize;
							t51 &= t51 - 1;
							id69a61805849c379(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						id69a61805849c379(l, lid0, t46, x0);
					}
				}
			}
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t52 = i55bbb84fbe7600ac(l, lid0, live, x0, x1, x2 as i64);
				let t53: R<1> = R([vmvnq_u32(t52[0])]);
				let t54: R<1> = R([vandq_u32(live[0], t53[0])]);
				if any(&t54) {
					let t55 = bits(&t54);
					if t55.count_ones() <= 2 {
						let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
						let mut t57 = t55;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							i4ea6c23c99a3b0f3(l, lid0, splat(u32::MAX), x0, ((t56[16 + j] as u64) << 32 | t56[j] as u64) as i64, x2);
						}
					} else {
						ib9f6c71a14ba195f(l, lid0, t54, x0, x1, x2);
					}
				}
			}
		}
	}
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd78f41517331159(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(336u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = words1(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `pl_fold`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd9762334c5b6d07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x26, mut x27, mut x28, mut x29, mut x30, mut x37] = [Z1; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x23, mut x24, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 15];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1712u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(1712u32))]);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(16 * r))));
	} else {
		let mut t2 = Z1;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = Z1;
	let t10 = words1(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12: R<1> = R([vaddq_u32(x6[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18: R<1> = R([vaddq_u32(x6[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21: R<1> = R([vaddq_u32(x6[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23 = i631489da2ee5162f(l, lid0, live, x8);
	let t24: R<1> = R([vmvnq_u32(t23[0])]);
	let t25: R<1> = R([vmulq_u32(t20[0], x9[0])]);
	let t26 = splat(2560u32);
	let t27: R<1> = R([vaddq_u32(t26[0], t25[0])]);
	let t28 = splat(12u32);
	let t29: R<1> = R([vaddq_u32(t27[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u32(x1 as *const u8, t30, 1);
	let t32: R<1> = R([vcneq_u32(t31[0], t9[0])]);
	let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
	let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
	{
		live = R([vbicq_u32(live[0], t34[0])]);
	}
	if any(&live) {
		let t35 = iota(x4);
		let t36 = i2d2daa34c4cf4384(l, lid0, live, x0, x1, x2, x3, t35, x6);
		let t37 = iota(0u32);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t38, 128);
		let t40: R<1> = R([vceqq_u32(t39[0], t9[0])]);
		let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
		{
			live = R([vbicq_u32(live[0], t41[0])]);
		}
		if any(&live) {
			let t42 = i7891e1f8175390e0(l, lid0, live, x3, x5, 0u32);
			x12 = ne64(t42, splat64(0u64));
			x13 = i7891e1f8175390e0(l, lid0, live, x3, x5, 1u32);
			x14 = splat64(0u64);
			let t43 = splat(48u32);
			x15 = R([vaddq_u32(x6[0], t43[0])]);
			x16 = 0u32;
			let mut t44 = live;
			loop {
				let t45 = splat(x16);
				let t46: R<1> = R([vcltq_u32(t45[0], x10[0])]);
				let t47 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
				let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
				t44 = R([vandq_u32(t44[0], t48[0])]);
				if !any(&t44) { break; }
				let t49: R<2>;
				let t50 = bits(&t44);
				if t50.count_ones() <= 2 {
					let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t52 = [0u32; 32];
					let mut t53 = t50;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t51[j], x16);
						let t55: u64 = t54;
						t52[j] = t55 as u32;
						t52[16 + j] = (t55 >> 32) as u32;
					}
					t49 = core::mem::transmute::<[u32; 32], R<2>>(t52);
				} else {
					t49 = i7891e1f8175390e0(l, lid0, t44, x3, x5, x16);
				}
				x17 = t49;
				let t56 = splat(680u32);
				let t57: R<1> = R([vaddq_u32(x5[0], t56[0])]);
				let t58 = splat(4u32.wrapping_mul(x16));
				let t59: R<1> = R([vaddq_u32(t57[0], t58[0])]);
				let t60 = ix_on(t44, t59);
				let t61 = ld_u32(x3 as *const u8, t60, 1);
				x18 = cat_w(lo(t61), Z1);
				let t62 = lt64(splat64(0u64), x17);
				let t63: R<1> = R([vandq_u32(t44[0], t62[0])]);
				if any(&t63) {
					let t64 = x17 + x18;
					let t65: R<2>;
					let t66 = bits(&t63);
					if t66.count_ones() <= 2 {
						let t67 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t68 = core::mem::transmute::<R<2>, [u32; 32]>(t64);
						let mut t69 = [0u32; 32];
						let mut t70 = t66;
						while t70 != 0 {
							let j = t70.trailing_zeros() as usize;
							t70 &= t70 - 1;
							let t71 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t67[16 + j] as u64) << 32 | t67[j] as u64, (t68[16 + j] as u64) << 32 | t68[j] as u64);
							let t72: u64 = t71;
							t69[j] = t72 as u32;
							t69[16 + j] = (t72 >> 32) as u32;
						}
						t65 = core::mem::transmute::<[u32; 32], R<2>>(t69);
					} else {
						t65 = ifb0ed58d024ed8fa(l, lid0, t63, x14, t64);
					}
					x14 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t65[r], x14[r])));
					let t73: R<1> = R([vaddq_u32(x15[0], t11[0])]);
					let t74 = ix_on(t63, t73);
					let t75 = ld_u32(x1 as *const u8, t74, 1);
					x19 = sx64(t75);
					let t76: R<1> = R([vaddq_u32(x15[0], t14[0])]);
					let t77 = ix_on(t63, t76);
					let t78 = ld_u32(x1 as *const u8, t77, 1);
					x20 = sx64(t78);
					let t79 = splat(4294967295u32);
					x21 = t79;
					x22 = 0u32;
					let mut t80 = t63;
					loop {
						let t81 = ix_on(t80, t37);
						let t82 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t81, 128);
						let t83 = splat(x22);
						let t84: R<1> = R([vcltq_u32(t83[0], t82[0])]);
						let t85: R<1> = R([vceqq_u32(x21[0], t79[0])]);
						let t86: R<1> = R([vandq_u32(t84[0], t85[0])]);
						t80 = R([vandq_u32(t80[0], t86[0])]);
						if !any(&t80) { break; }
						let t87 = splat64(x1 as usize as u64);
						let t88 = splat(x22);
						let t89 = i5d01ec740d5a7dd7(l, lid0, t80, x0, t87, (t36.as_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32, t88);
						let t90 = splat64(x1 as usize as u64);
						let t91 = (t36.as_ptr() as *const u8).wrapping_add(72u64 as usize);
						i6362f46329d0855e(l, lid0, t80, x0, t90, t91, 0u32, t89, &mut x23, &mut x24);
						let t92 = eq64(x23, x19);
						let t93 = eq64(x24, x20);
						let t94: R<1> = R([vandq_u32(t92[0], t93[0])]);
						let t95: R<1> = R([vandq_u32(t80[0], t94[0])]);
						{
							let t96 = splat(x22);
							x21 = R([vbslq_u32(t95[0], t96[0], x21[0])]);
						}
						let t97: R<1> = R([vandq_u32(t80[0], live[0])]);
						let t98 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					let t99: R<1> = R([vcneq_u32(x21[0], t79[0])]);
					let t100: R<1> = R([vandq_u32(t63[0], t99[0])]);
					if any(&t100) {
						let t101: R<2>;
						let t102 = bits(&t100);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let mut t104 = [0u32; 32];
							let mut t105 = t102;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t103[j], x16.wrapping_add(1u32));
								let t107: u64 = t106;
								t104[j] = t107 as u32;
								t104[16 + j] = (t107 >> 32) as u32;
							}
							t101 = core::mem::transmute::<[u32; 32], R<2>>(t104);
						} else {
							t101 = i7891e1f8175390e0(l, lid0, t100, x3, x5, x16.wrapping_add(1u32));
						}
						let t108: R<2>;
						let t109 = bits(&t100);
						if t109.count_ones() <= 2 {
							let t110 = core::mem::transmute::<R<2>, [u32; 32]>(t101);
							let mut t111 = [0u32; 32];
							let mut t112 = t109;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t110[16 + j] as u64) << 32 | t110[j] as u64, 65536u64);
								let t114: u64 = t113;
								t111[j] = t114 as u32;
								t111[16 + j] = (t114 >> 32) as u32;
							}
							t108 = core::mem::transmute::<[u32; 32], R<2>>(t111);
						} else {
							let t115 = splat64(65536u64);
							t108 = i10d091c8a05d7d02(l, lid0, t100, t101, t115);
						}
						let (mut t116xl, mut t116xh, mut t116yl, mut t116yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t116xl.as_mut_ptr().add(0), t108[0]); vst1q_u32(t116xh.as_mut_ptr().add(0), t108[1]); vst1q_u32(t116yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t116yh.as_mut_ptr().add(0), x17[1]);
						for j in 0..16 { let q = (((t116xh[j] as u64) << 32 | t116xl[j] as u64) as u64).checked_div(((t116yh[j] as u64) << 32 | t116yl[j] as u64) as u64).unwrap_or(0) as u64; t116xl[j] = q as u32; t116xh[j] = (q >> 32) as u32; }
						let t117: R<1> = R([vld1q_u32(t116xl.as_ptr().add(0))]);
						let t118: R<1> = R([vld1q_u32(t116xh.as_ptr().add(0))]);
						let t119 = cat_w(t117, t118);
						let t120 = splat(936u32);
						let t121: R<1> = R([vaddq_u32(x5[0], t120[0])]);
						let t122 = splat(8u32);
						let t123: R<1> = R([vmulq_u32(t122[0], x21[0])]);
						let t124: R<1> = R([vaddq_u32(t121[0], t123[0])]);
						let t125 = words1(t124);
						stj_u64(t100, t119, |j| (x3 as *mut u8).add(t125[j] as usize * 1));
						let t126 = splat(28u32);
						let t127: R<1> = R([vaddq_u32(x15[0], t126[0])]);
						let t128 = ix_on(t100, t127);
						let t129 = ld_u32(x1 as *const u8, t128, 1);
						let t130: R<1> = R([vaddq_u32(x15[0], t28[0])]);
						let t131 = ix_on(t100, t130);
						let t132 = ld_u32(x1 as *const u8, t131, 1);
						let t133 = splat(234881024u32);
						let t134: R<1> = R([vandq_u32(t132[0], t133[0])]);
						let t135: R<1> = R([vcneq_u32(t134[0], t9[0])]);
						let mut t136 = Z1;
						let t137: R<1> = R([vandq_u32(t100[0], t135[0])]);
						let t138: R<1> = R([vbicq_u32(t100[0], t135[0])]);
						{
							let t139 = splat(2147483648u32);
							t136 = R([vbslq_u32(t137[0], t139[0], t136[0])]);
						}
						{
							t136 = R([vbslq_u32(t138[0], t9[0], t136[0])]);
						}
						let t140: R<1> = R([vorrq_u32(t129[0], t136[0])]);
						let t141 = splat(1448u32);
						let t142: R<1> = R([vaddq_u32(x5[0], t141[0])]);
						let t143 = splat(4u32);
						let t144: R<1> = R([vmulq_u32(t143[0], x21[0])]);
						let t145: R<1> = R([vaddq_u32(t142[0], t144[0])]);
						let t146 = words1(t145);
						stj_u32(t100, t140, |j| (x3 as *mut u8).add(t146[j] as usize * 1));
					}
				}
				let t147 = splat(8u32);
				let t148: R<1> = R([vaddq_u32(x15[0], t147[0])]);
				let t149 = ix_on(t44, t148);
				let t150 = ld_u32(x1 as *const u8, t149, 1);
				let t151 = splat(4u32);
				let t152: R<1> = R([vmulq_u32(t151[0], t150[0])]);
				let t153: R<1> = R([vaddq_u32(t147[0], t152[0])]);
				let t154: R<1> = R([vmulq_u32(t151[0], t153[0])]);
				x15 = R([vaddq_u32(x15[0], t154[0])]);
				let t155: R<1> = R([vandq_u32(t44[0], live[0])]);
				let t156 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			x25 = 0u32;
			let mut t157 = live;
			loop {
				let t158 = splat(1u32);
				let t159: R<1> = R([vaddq_u32(x10[0], t158[0])]);
				let t160 = splat(x25);
				let t161: R<1> = R([vcltq_u32(t160[0], t159[0])]);
				let t162 = splat(if x25 < 64u32 { u32::MAX } else { 0 });
				let t163: R<1> = R([vandq_u32(t161[0], t162[0])]);
				t157 = R([vandq_u32(t157[0], t163[0])]);
				if !any(&t157) { break; }
				let t164 = splat(424u32);
				let t165: R<1> = R([vaddq_u32(x5[0], t164[0])]);
				let t166 = splat(4u32.wrapping_mul(x25));
				let t167: R<1> = R([vaddq_u32(t165[0], t166[0])]);
				let t168 = words1(t167);
				stj_u32(t157, t9, |j| (x3 as *mut u8).add(t168[j] as usize * 1));
				let t169 = splat(680u32);
				let t170: R<1> = R([vaddq_u32(x5[0], t169[0])]);
				let t171 = splat(4u32.wrapping_mul(x25));
				let t172: R<1> = R([vaddq_u32(t170[0], t171[0])]);
				let t173 = words1(t172);
				stj_u32(t157, t9, |j| (x3 as *mut u8).add(t173[j] as usize * 1));
				let t174: R<1> = R([vandq_u32(t157[0], live[0])]);
				let t175 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			let t176: R<1> = R([vandq_u32(live[0], x12[0])]);
			{
				let t177: R<1> = R([x13[0]]);
				let t178 = splat(420u32);
				let t179: R<1> = R([vaddq_u32(x5[0], t178[0])]);
				let t180 = words1(t179);
				stj_u32(t176, t177, |j| (x3 as *mut u8).add(t180[j] as usize * 1));
				let t181 = splat(408u32);
				let t182: R<1> = R([vaddq_u32(x5[0], t181[0])]);
				let t183 = words1(t182);
				stj_u64(t176, x14, |j| (x3 as *mut u8).add(t183[j] as usize * 1));
			}
			let t184: R<1> = R([vaddq_u32(x5[0], t11[0])]);
			let t185 = ix_on(live, t184);
			x26 = ld_u32(x3 as *const u8, t185, 1);
			x27 = t9;
			let t186: R<1> = R([vceqq_u32(x26[0], t9[0])]);
			let t187: R<1> = R([vandq_u32(live[0], t186[0])]);
			if any(&t187) {
				x28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				let t188 = splat(4294967295u32);
				let t189: R<1> = R([vcneq_u32(x7[0], t188[0])]);
				let t190: R<1> = R([vandq_u32(t187[0], t189[0])]);
				if any(&t190) {
					let t191 = t36.as_ptr() as *const u8;
					let t192 = ic0b682b7e762626e(l, lid0, t190, x0, t191, 0u32, x7, &mut x29, &mut x30);
					let t193: R<1> = R([vcneq_u32(t192[0], t188[0])]);
					let t194: R<1> = R([vcneq_u32(x30[0], t188[0])]);
					let t195: R<1> = R([vandq_u32(t193[0], t194[0])]);
					let t196: R<1> = R([vcneq_u32(x30[0], x29[0])]);
					let t197: R<1> = R([vandq_u32(t195[0], t196[0])]);
					x28 = R([vbslq_u32(t190[0], t197[0], x28[0])]);
				}
				x31 = 0u32;
				let mut t198 = t187;
				loop {
					let t199 = ix_on(t198, t37);
					let t200 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t199, 128);
					let t201 = splat(x31);
					let t202: R<1> = R([vcltq_u32(t201[0], t200[0])]);
					let t203: R<1> = R([vmvnq_u32(x28[0])]);
					let t204: R<1> = R([vandq_u32(t202[0], t203[0])]);
					t198 = R([vandq_u32(t198[0], t204[0])]);
					if !any(&t198) { break; }
					let t205 = splat(x31);
					let t206: R<1> = R([vcneq_u32(t205[0], x7[0])]);
					let t207: R<1> = R([vandq_u32(t198[0], t206[0])]);
					let mut t208: R<1> = t206;
					if any(&t207) {
						let t209 = splat(x31);
						let t210 = i7629b7156a1d3787(l, lid0, t207, x0, t36.as_ptr() as *const u8, 0u32, t209);
						t208 = R([vbslq_u32(t207[0], t210[0], t208[0])]);
					}
					let t211: R<1> = R([vandq_u32(t198[0], t208[0])]);
					let mut t212: R<1> = t208;
					if any(&t211) {
						let t213 = iafb251b12cb9a3b8(l, lid0, t211, x0, t36.as_ptr() as *const u8, 0u32, x31);
						let t214 = lt64(splat64(0u64), t213);
						t212 = R([vbslq_u32(t211[0], t214[0], t212[0])]);
					}
					x28 = R([vbslq_u32(t198[0], t212[0], x28[0])]);
					let t215: R<1> = R([vandq_u32(t198[0], live[0])]);
					let t216 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				let t217: R<1> = R([vandq_u32(t187[0], x28[0])]);
				{
					let t218 = splat(1u32);
					x27 = R([vbslq_u32(t217[0], t218[0], x27[0])]);
				}
			}
			let t219: R<1> = R([vbicq_u32(live[0], t186[0])]);
			if any(&t219) {
				let t220 = splat(4u32);
				let t221: R<1> = R([vcneq_u32(x26[0], t220[0])]);
				let t222: R<1> = R([vandq_u32(t219[0], t221[0])]);
				if any(&t222) {
					let t223 = splat(408u32);
					let t224: R<1> = R([vaddq_u32(x5[0], t223[0])]);
					let t225 = ix_on(t222, t224);
					x32 = ld_u64(x3 as *const u8, t225, 1);
					let t226: R<1> = R([vaddq_u32(x5[0], t9[0])]);
					let t227 = ix_on(t222, t226);
					x33 = ld_u64(x3 as *const u8, t227, 1);
					let t228 = splat(420u32);
					let t229: R<1> = R([vaddq_u32(x5[0], t228[0])]);
					let t230 = ix_on(t222, t229);
					let t231 = ld_u32(x3 as *const u8, t230, 1);
					x34 = cat_w(lo(t231), Z1);
					let t232 = lt64(splat64(1u64), x34);
					let mut t233 = Z2;
					let t234: R<1> = R([vandq_u32(t222[0], t232[0])]);
					let t235: R<1> = R([vbicq_u32(t222[0], t232[0])]);
					{
						t233 = R(core::array::from_fn(|r| vbslq_u32(t234[0], x34[r], t233[r])));
					}
					{
						let t236 = splat64(1u64);
						t233 = R(core::array::from_fn(|r| vbslq_u32(t235[0], t236[r], t233[r])));
					}
					let t237: R<2>;
					let t238 = bits(&t222);
					if t238.count_ones() <= 2 {
						let t239 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
						let t240 = core::mem::transmute::<R<2>, [u32; 32]>(t233);
						let mut t241 = [0u32; 32];
						let mut t242 = t238;
						while t242 != 0 {
							let j = t242.trailing_zeros() as usize;
							t242 &= t242 - 1;
							let t243 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t239[16 + j] as u64) << 32 | t239[j] as u64, (t240[16 + j] as u64) << 32 | t240[j] as u64);
							let t244: u64 = t243;
							t241[j] = t244 as u32;
							t241[16 + j] = (t244 >> 32) as u32;
						}
						t237 = core::mem::transmute::<[u32; 32], R<2>>(t241);
					} else {
						t237 = i10d091c8a05d7d02(l, lid0, t222, x33, t233);
					}
					x35 = t237;
					let t245 = lt64(splat64(1u64), x32);
					let mut t246 = Z2;
					let t247: R<1> = R([vandq_u32(t222[0], t245[0])]);
					let t248: R<1> = R([vbicq_u32(t222[0], t245[0])]);
					{
						t246 = R(core::array::from_fn(|r| vbslq_u32(t247[0], x32[r], t246[r])));
					}
					{
						let t249 = splat64(1u64);
						t246 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t249[r], t246[r])));
					}
					x36 = t246;
					x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x38 = 0u32;
					let mut t250 = t222;
					loop {
						let t251 = ix_on(t250, t37);
						let t252 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 128);
						let t253 = splat(x38);
						let t254: R<1> = R([vcltq_u32(t253[0], t252[0])]);
						t250 = R([vandq_u32(t250[0], t254[0])]);
						if !any(&t250) { break; }
						let mut t255 = Z1;
						let t256 = splat(x38);
						let t257 = i7629b7156a1d3787(l, lid0, t250, x0, t36.as_ptr() as *const u8, 0u32, t256);
						let t258: R<1> = R([vmvnq_u32(t257[0])]);
						let t259: R<1> = R([vandq_u32(t250[0], t258[0])]);
						if any(&t259) {
							t255 = R([vorrq_u32(t255[0], t259[0])]);
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t250[0], live[0]), t255[0])]);
						if any(&t260) {
							let t261 = splat(152u32);
							let t262: R<1> = R([vaddq_u32(x5[0], t261[0])]);
							let t263 = splat(4u32.wrapping_mul(x38));
							let t264: R<1> = R([vaddq_u32(t262[0], t263[0])]);
							let t265 = ix_on(t260, t264);
							let t266 = ld_u32(x3 as *const u8, t265, 1);
							x39 = cat_w(lo(t266), Z1);
							x40 = iafb251b12cb9a3b8(l, lid0, t260, x0, t36.as_ptr() as *const u8, 0u32, x38);
							let t267 = lt64(splat64(0u64), x39);
							let t268 = lt64(x39, x40);
							let t269: R<1> = R([vandq_u32(t267[0], t268[0])]);
							let t270: R<1> = R([vandq_u32(t260[0], t269[0])]);
							{
								let t271: R<2>;
								let t272 = bits(&t270);
								if t272.count_ones() <= 2 {
									let t273 = core::mem::transmute::<R<2>, [u32; 32]>(x36);
									let t274 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
									let mut t275 = [0u32; 32];
									let mut t276 = t272;
									while t276 != 0 {
										let j = t276.trailing_zeros() as usize;
										t276 &= t276 - 1;
										let t277 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t273[16 + j] as u64) << 32 | t273[j] as u64, (t274[16 + j] as u64) << 32 | t274[j] as u64);
										let t278: u64 = t277;
										t275[j] = t278 as u32;
										t275[16 + j] = (t278 >> 32) as u32;
									}
									t271 = core::mem::transmute::<[u32; 32], R<2>>(t275);
								} else {
									t271 = i10d091c8a05d7d02(l, lid0, t270, x36, x40);
								}
								let (mut t279xl, mut t279xh, mut t279yl, mut t279yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
								vst1q_u32(t279xl.as_mut_ptr().add(0), t271[0]); vst1q_u32(t279xh.as_mut_ptr().add(0), t271[1]); vst1q_u32(t279yl.as_mut_ptr().add(0), x39[0]); vst1q_u32(t279yh.as_mut_ptr().add(0), x39[1]);
								for j in 0..16 { let q = (((t279xh[j] as u64) << 32 | t279xl[j] as u64) as u64).checked_div(((t279yh[j] as u64) << 32 | t279yl[j] as u64) as u64).unwrap_or(0) as u64; t279xl[j] = q as u32; t279xh[j] = (q >> 32) as u32; }
								let t280: R<1> = R([vld1q_u32(t279xl.as_ptr().add(0))]);
								let t281: R<1> = R([vld1q_u32(t279xh.as_ptr().add(0))]);
								let t282 = cat_w(t280, t281);
								x36 = R(core::array::from_fn(|r| vbslq_u32(t270[0], t282[r], x36[r])));
							}
							let t283 = eq64(x32, splat64(0u64));
							let t284 = splat(88u32);
							let t285: R<1> = R([vaddq_u32(x5[0], t284[0])]);
							let t286 = splat(x38);
							let t287: R<1> = R([vaddq_u32(t285[0], t286[0])]);
							let t288 = ix_on(t260, t287);
							let t289 = ld_u8(x3 as *const u8, t288, 1);
							let t290: R<1> = R([vcneq_u32(t289[0], t9[0])]);
							let t291: R<1> = R([vandq_u32(t283[0], t290[0])]);
							let t292 = lt64(splat64(1u64), x39);
							let mut t293 = Z2;
							let t294: R<1> = R([vandq_u32(t260[0], t292[0])]);
							let t295: R<1> = R([vbicq_u32(t260[0], t292[0])]);
							{
								t293 = R(core::array::from_fn(|r| vbslq_u32(t294[0], x39[r], t293[r])));
							}
							{
								let t296 = splat64(1u64);
								t293 = R(core::array::from_fn(|r| vbslq_u32(t295[0], t296[r], t293[r])));
							}
							let t297 = splat64(2u64) * t293;
							let t298 = ge64(x40, t297);
							let t299: R<1> = R([vandq_u32(t291[0], t298[0])]);
							let t300: R<1> = R([vandq_u32(t260[0], t299[0])]);
							{
								let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x37 = R([vbslq_u32(t300[0], t301[0], x37[0])]);
							}
						}
						let t302: R<1> = R([vandq_u32(t250[0], live[0])]);
						let t303 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t304: R<1> = R([vandq_u32(t222[0], x12[0])]);
					let mut t305: R<1> = x12;
					if any(&t304) {
						let t306 = lt64(x35, splat64(250u64));
						let t307 = ge64(x32, splat64(250u64));
						let t308: R<1> = R([vandq_u32(t306[0], t307[0])]);
						let t309: R<1> = R([vbicq_u32(t304[0], t308[0])]);
						let mut t310: R<1> = t308;
						if any(&t309) {
							let t311: R<2>;
							let t312 = bits(&t309);
							if t312.count_ones() <= 2 {
								let t313 = core::mem::transmute::<R<2>, [u32; 32]>(x35);
								let mut t314 = [0u32; 32];
								let mut t315 = t312;
								while t315 != 0 {
									let j = t315.trailing_zeros() as usize;
									t315 &= t315 - 1;
									let t316 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), 8u64, (t313[16 + j] as u64) << 32 | t313[j] as u64);
									let t317: u64 = t316;
									t314[j] = t317 as u32;
									t314[16 + j] = (t317 >> 32) as u32;
								}
								t311 = core::mem::transmute::<[u32; 32], R<2>>(t314);
							} else {
								let t318 = splat64(8u64);
								t311 = i10d091c8a05d7d02(l, lid0, t309, t318, x35);
							}
							let t319 = lt64(t311, x32);
							t310 = R([vbslq_u32(t309[0], t319[0], t310[0])]);
						}
						t305 = R([vbslq_u32(t304[0], t310[0], t305[0])]);
					}
					let t320: R<1> = R([vandq_u32(t222[0], t305[0])]);
					{
						let t321 = splat(2u32);
						x27 = R([vbslq_u32(t320[0], t321[0], x27[0])]);
					}
					let t322: R<1> = R([vbicq_u32(t222[0], t305[0])]);
					{
						let t323 = ge64(x36, splat64(250u64));
						let t324: R<1> = R([vorrq_u32(t323[0], x37[0])]);
						let t325: R<1> = R([vandq_u32(t322[0], t324[0])]);
						{
							let t326 = splat(1u32);
							x27 = R([vbslq_u32(t325[0], t326[0], x27[0])]);
						}
					}
				}
			}
			let t327: R<1> = R([vaddq_u32(x5[0], t7[0])]);
			let t328 = words1(t327);
			stj_u32(live, x27, |j| (x3 as *mut u8).add(t328[j] as usize * 1));
		}
	}
}

/// `wave_filter_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddaebe3e2d5d900a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddc71ba9aee9eec9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
					let mut t38 = [0u32; 16];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic09a807fc5542f37(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(32)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = ib8244bbf64301bff(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `merge_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idde3df59a8008196(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_44: u32 = 0;
	let mut x22 = Z1;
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	x15_44 = (t15.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, x15_44);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let t21 = iota(x21);
		let t22 = splat(x15_44);
		let t23: R<1> = R([vcltq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
		let mut t25 = Z1;
		let t26: R<1> = R([vmvnq_u32(t24[0])]);
		if any(&t24) {
			let t27: R<1>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(16 * r))));
			} else {
				let mut t29 = Z1;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = R([vbslq_u32(t24[0], t27[0], t25[0])]);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = R([vbslq_u32(t26[0], t34[0], t25[0])]);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36: R<1> = R([vcneq_u32(x22[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		{
			let t39 = splat(1u32);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			let t40 = Z1;
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		let t41 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x22[0]), vreinterpretq_s32_u32(t35[0]))]);
		let mut t43 = Z1;
		let t44: R<1> = R([vmvnq_u32(t42[0])]);
		{
			let t45 = splat(1u32);
			t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
		}
		{
			let t46 = Z1;
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		let t47 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z1;
		let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `wn_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddfc6c026b86413e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: R<1>, x5: &mut [R<2>; 17], x6: u32) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x6);
	let t1 = i2ba2c6f9d5e92f8a(l, lid0, live, x4, &mut (*x5), t0);
	let t2 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t1[0], t2[0])]);
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut x7_j: u32 = t6[j];
				loop {
					if !((x0.wrapping_add((x1.wrapping_add(x7_j.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t7 = words1(x7);
				t7[j] = x7_j as u32;
				x7 = regs1(t7);
			}
			break;
		}
		let t8 = splat(x3);
		let t9: R<1> = R([vmulq_u32(x7[0], t8[0])]);
		let t10 = splat(x1);
		let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
		let t12 = ix_on(t3, t11);
		let t13 = ld_u32(x0 as *const u8, t12, 1);
		let t14 = Z1;
		let t15: R<1> = R([vcneq_u32(t13[0], t14[0])]);
		t3 = R([vandq_u32(t3[0], t15[0])]);
		if !any(&t3) { break; }
		let t16 = splat(1u32);
		let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
		let t18 = splat(x2.wrapping_sub(1u32));
		let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
		x7 = R([vbslq_u32(t3[0], t19[0], x7[0])]);
	}
	let t20 = splat(x3);
	let t21: R<1> = R([vmulq_u32(x7[0], t20[0])]);
	let t22 = splat(x1);
	x8 = R([vaddq_u32(t22[0], t21[0])]);
	let t23 = splat(1u32);
	let t24 = words1(x8);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(4u32);
	let t26: R<1> = R([vaddq_u32(x8[0], t25[0])]);
	let t27 = words1(t26);
	stj_u32(live, x4, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
	x9 = 0u32;
	loop {
		if !(x9 < x6) { break; }
		let t28 = (x9 as u64).wrapping_mul(8u64) as usize / 8;
		let t29 = splat(8u32);
		let t30: R<1> = R([vaddq_u32(x8[0], t29[0])]);
		let t31 = splat(8u32.wrapping_mul(x9));
		let t32: R<1> = R([vaddq_u32(t30[0], t31[0])]);
		let t33 = words1(t32);
		stj_u64(live, (*x5)[t28], |j| (x0 as *mut u8).add(t33[j] as usize * 1));
		let t34 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	res = x8;
	return res;
}

/// `own_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide03f4a4ce2de1df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 80] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 80];
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i69f60da5feb217b2(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 48); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `wv_px_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide19aaa1b44e3899(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 16];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = ie6fb055942485464(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 16], R<1>>(t4);
		} else {
			let t7 = ie6fb055942485464(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<1>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t2);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i3efa102eeb2d1d20(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(t8[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20: R<1> = R([vcltq_u32(t19[0], x7[0])]);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			t18 = R([vandq_u32(t18[0], t23[0])]);
			if !any(&t18) { break; }
			let t24: R<1>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i843e06db5bb76fd8(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t26);
			} else {
				t24 = i843e06db5bb76fd8(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30: R<1> = R([vceqq_u32(t24[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t18[0], t30[0])]);
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t31[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t35: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_xsame`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide5ad7a29757a2eb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>, x12: u32, x13: u32) -> R<1> {
	let mut x14: [R<1>; 6] = [Z1; 6];
	let mut x17: u32 = 0;
	let [mut x15, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ic40758184bb97e7d(l, lid0, live, x1, x4, x6, x11, x12, x13, &mut x14);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vcneq_u32(x14[4][0], x10[0])]);
	let t3: R<1> = R([vorrq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vcneq_u32(x14[1][0], x9[0])]);
	let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t10[j], 0u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat64(x6 as usize as u64);
			let t15 = Z1;
			t8 = i5eb6b67aede8ef98(l, lid0, live, t14, x11, t15);
		}
		let t16 = ix_on(live, t8);
		let t17 = ld_u32(x6 as *const u8, t16, 1);
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x1, t20[j], x12);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			let t25 = splat(x12);
			t18 = i3268e3e4b94dcb0a(l, lid0, live, t24, t17, t25);
		}
		x15 = t18;
		x16 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x17 = 0u32;
		let mut t26 = live;
		loop {
			let t27 = splat(x17);
			let t28: R<1> = R([vcltq_u32(t27[0], x9[0])]);
			let t29: R<1> = R([vandq_u32(t28[0], x16[0])]);
			t26 = R([vandq_u32(t26[0], t29[0])]);
			if !any(&t26) { break; }
			let t30 = splat(x17);
			let t31 = ia7b7e07fa7574b94(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t30);
			let t32 = splat(x17);
			let t33 = ia7b7e07fa7574b94(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x11, x15, t32);
			let t34 = eq64(t31, t33);
			x16 = R([vbslq_u32(t26[0], t34[0], x16[0])]);
			let t35: R<1> = R([vandq_u32(t26[0], live[0])]);
			let t36 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		res = R([vbslq_u32(live[0], x16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide6a7350b5999875(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z1; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 208);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x2[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 208);
		let t9 = i134db8613b1ab0de(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = R([vsubq_u32(t12[0], t14[0])]);
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = R([vbslq_u32(t3[0], t16[0], x2[0])]);
		let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
		for j in 0..16 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 80); } }
		let t18: R<1> = R([vceqq_u32(x5[0], t0[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			t6 = R([vorrq_u32(t6[0], t19[0])]);
		}
		let t20: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23: R<1> = R([vtstq_u32(t22[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 208);
				let t27: R<1> = R([vcneq_u32(t26[0], t0[0])]);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(t24[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(t24[0], t27[0])]);
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<1>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 16];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
					} else {
						let t38: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t39: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = i046cb95311d890c8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44: R<1> = R([vmulq_u32(t43[0], t33[0])]);
					let t45 = splat(648u32);
					let t46: R<1> = R([vaddq_u32(t45[0], t44[0])]);
					let t47: R<1> = R([t46[0]]);
					let t48 = t32 + cat_w(t47, Z1);
					let t49 = lda_u64(t48, t29);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t49[r], t28[r])));
				}
				{
					let t50 = splat64(0u64);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t50[r], t28[r])));
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52: R<1> = R([vandq_u32(t24[0], t51[0])]);
				if any(&t52) {
					let t53: R<1> = R([vaddq_u32(x1[0], x5[0])]);
					x1 = R([vbslq_u32(t52[0], t53[0], x1[0])]);
					t6 = R([vorrq_u32(t6[0], t52[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t24[0], live[0]), t6[0])]);
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<2>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x6);
						let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t62 = [0u32; 32];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t60[16 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[16 + j] = (t65 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 32], R<2>>(t62);
					} else {
						t58 = ib078bf246a262a09(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<2>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 32];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[16 + j] = (t73 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 32], R<2>>(t70);
					} else {
						let t74: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t75: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = ib7ea59d01a9d09cb(l, lid0, t54, t78, 0u32);
					}
					let t79: R<1>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t83 = [0u32; 16];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t81[16 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t83);
					} else {
						t79 = i3e5aa0d5c66006d2(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87: R<1> = R([vmulq_u32(t86[0], t79[0])]);
					let t88: R<1> = R([t87[0]]);
					let t89 = x6 + cat_w(t88, Z1);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92: R<1> = R([vcneq_u32(x9[0], t0[0])]);
						t91 = R([vandq_u32(t91[0], t92[0])]);
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95: R<1> = R([vaddq_u32(t94[0], x9[0])]);
						let t96 = splat(1u32);
						let t97: R<1> = R([vsubq_u32(t95[0], t96[0])]);
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 208);
						let t100: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t101: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = i20874525e34f04d3(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107: R<1> = R([vceqq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t91[0], t107[0])]);
						let mut t109: R<1> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112: R<1> = R([vaddq_u32(t111[0], x9[0])]);
							let t113: R<1> = R([vsubq_u32(t112[0], t96[0])]);
							let t114: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
							let t115: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = ie6ec45b83c1195b5(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120: R<1> = R([vmvnq_u32(t119[0])]);
							t109 = R([vbslq_u32(t108[0], t120[0], t109[0])]);
						}
						let t121: R<1> = R([vandq_u32(t91[0], t109[0])]);
						{
							let t122 = x1;
							x1 = R([vsubq_u32(x1[0], t121[0])]);
						}
						let t123: R<1> = R([vandq_u32(t91[0], live[0])]);
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126: R<1> = R([vsubq_u32(x9[0], t96[0])]);
							let t127: R<1> = R([vmulq_u32(t86[0], t126[0])]);
							let t128: R<1> = R([t127[0]]);
							let t129 = x8 + cat_w(t128, Z1);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = R([vbslq_u32(t123[0], t131[0], x9[0])]);
						}
					}
					t6 = R([vorrq_u32(t6[0], t54[0])]);
				}
			}
			let t132: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t6[0])]);
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 208);
				let t135: R<1> = R([vcneq_u32(t134[0], t0[0])]);
				let t136: R<1> = R([vandq_u32(t132[0], t135[0])]);
				let mut t137: R<1> = t135;
				if any(&t136) {
					let t138: R<1>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t141 = [0u32; 16];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = core::mem::transmute::<[u32; 16], R<1>>(t141);
					} else {
						t138 = i3dba5ff9119875df(l, lid0, t136, x0b, x0i, x4);
					}
					let t144: R<1> = R([vmvnq_u32(t138[0])]);
					t137 = R([vbslq_u32(t136[0], t144[0], t137[0])]);
				}
				let t145: R<1> = R([vandq_u32(t132[0], t137[0])]);
				if any(&t145) {
					t6 = R([vorrq_u32(t6[0], t145[0])]);
				}
				let t146: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t6[0])]);
				if any(&t146) {
					let t147 = i7bfd12cd3cbafc76(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
					let t148: R<1> = R([vandq_u32(t146[0], t147[0])]);
					if any(&t148) {
						let t149 = ix_on(t148, t1);
						let t150 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t149, 208);
						let t151 = ix_on(t148, t1);
						let t152 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t151, 208);
						let t153: R<1> = R([vsubq_u32(t150[0], t152[0])]);
						let t154: R<1> = R([vaddq_u32(x1[0], t153[0])]);
						x1 = R([vbslq_u32(t148[0], t154[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t148[0])]);
					}
					let t155: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t6[0])]);
					if any(&t155) {
						let t156 = ix_on(t155, t1);
						let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 208);
						let t158: R<1> = R([vceqq_u32(t157[0], t0[0])]);
						let t159: R<1> = R([vandq_u32(t155[0], t158[0])]);
						if any(&t159) {
							let t160: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t159[0], t160[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t159[0])]);
						}
						let t161: R<1> = R([vbicq_u32(vandq_u32(t155[0], live[0]), t6[0])]);
						if any(&t161) {
							x10 = t0;
							let mut t162 = t161;
							loop {
								let t163 = ix_on(t162, t1);
								let t164 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t163, 208);
								let t165: R<1> = R([vcltq_u32(x10[0], t164[0])]);
								let t166 = ix_on(t162, t10);
								let t167 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t166, 80);
								let t168: R<1> = R([vcltq_u32(x10[0], t167[0])]);
								let t169: R<1> = R([vandq_u32(t165[0], t168[0])]);
								let t170: R<1> = R([vandq_u32(t162[0], t169[0])]);
								let mut t171: R<1> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t10);
									let t173 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t172, 80);
									let t174: R<1> = R([x10[0]]);
									let t175 = t173 + cat_w(t174, Z1);
									let t176 = lda_u8(t175, t170);
									let t177: R<1>;
									let t178 = bits(&t170);
									if t178.count_ones() <= 2 {
										let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
										let mut t180 = [0u32; 16];
										let mut t181 = t178;
										while t181 != 0 {
											let j = t181.trailing_zeros() as usize;
											t181 &= t181 - 1;
											let t182 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t179[j]);
											t180[j] = t182;
										}
										t177 = core::mem::transmute::<[u32; 16], R<1>>(t180);
									} else {
										let t183: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t184: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t185 = cat_w(lo(t183), lo(t184));
										let t186 = splat64(x0b as usize as u64) + t185;
										let t187 = cat_w(lo(t186), hi(t186));
										t177 = i046cb95311d890c8(l, lid0, t170, t187, x10);
									}
									let t188: R<1> = R([vceqq_u32(t176[0], t177[0])]);
									t171 = R([vbslq_u32(t170[0], t188[0], t171[0])]);
								}
								t162 = R([vandq_u32(t162[0], t171[0])]);
								if !any(&t162) { break; }
								let t189 = x10;
								x10 = R([vsubq_u32(x10[0], t162[0])]);
							}
							let t190 = ix_on(t161, t1);
							let t191 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t190, 208);
							let t192: R<1> = R([vceqq_u32(x10[0], t191[0])]);
							let t193: R<1> = R([vandq_u32(t161[0], t192[0])]);
							if any(&t193) {
								let t194 = ix_on(t193, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t194, 80);
								let t195 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t195, 80);
								let mut t196 = t193;
								loop {
									let t197: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t196 = R([vandq_u32(t196[0], t197[0])]);
									if !any(&t196) { break; }
									let t198: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t198[0], vdupq_n_s32(-1))]);
									let t199: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
									let t200: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
									let t201 = cat_w(lo(t199), lo(t200));
									let t202 = splat64(x0b as usize as u64) + t201;
									let t203 = cat_w(lo(t202), hi(t202));
									let t204 = i20874525e34f04d3(l, lid0, t196, t203, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t205 = splat(0i32 as u32);
									let t206: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t204[0]), vreinterpretq_s32_u32(t205[0]))]);
									let t207: R<1> = R([vandq_u32(t196[0], t206[0])]);
									{
										let t208 = splat(1u32);
										let t209: R<1> = R([vaddq_u32(x13[0], t208[0])]);
										x11 = R([vbslq_u32(t207[0], t209[0], x11[0])]);
									}
									let t210: R<1> = R([vbicq_u32(t196[0], t206[0])]);
									{
										x12 = R([vbslq_u32(t210[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t211 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t211, 80);
								let mut t212 = t193;
								loop {
									let t213: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t212 = R([vandq_u32(t212[0], t213[0])]);
									if !any(&t212) { break; }
									let t214: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t214[0], vdupq_n_s32(-1))]);
									let t215: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
									let t216: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
									let t217 = cat_w(lo(t215), lo(t216));
									let t218 = splat64(x0b as usize as u64) + t217;
									let t219 = cat_w(lo(t218), hi(t218));
									let t220 = i20874525e34f04d3(l, lid0, t212, t219, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t221 = splat(0i32 as u32);
									let t222: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t220[0]), vreinterpretq_s32_u32(t221[0]))]);
									let t223: R<1> = R([vandq_u32(t212[0], t222[0])]);
									{
										let t224 = splat(1u32);
										let t225: R<1> = R([vaddq_u32(x15[0], t224[0])]);
										x11 = R([vbslq_u32(t223[0], t225[0], x11[0])]);
									}
									let t226: R<1> = R([vbicq_u32(t212[0], t222[0])]);
									{
										x12 = R([vbslq_u32(t226[0], x15[0], x12[0])]);
									}
								}
								let t227: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t228: R<1> = R([vaddq_u32(x1[0], t227[0])]);
								x1 = R([vbslq_u32(t193[0], t228[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t193[0])]);
							}
							let t229: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t6[0])]);
							if any(&t229) {
								x16 = t4;
								x17 = 0u32;
								let t230: R<1>;
								let t231 = bits(&t229);
								if t231.count_ones() <= 2 {
									let mut t232 = [0u32; 16];
									let mut t233 = t231;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t235 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t234);
										t232[j] = t235;
									}
									t230 = core::mem::transmute::<[u32; 16], R<1>>(t232);
								} else {
									t230 = i1d154bedb7f4de09(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t230;
								let mut t236 = t229;
								loop {
									let t237 = splat(x17);
									let t238: R<1> = R([vcltq_u32(t237[0], x18[0])]);
									let t239: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t240: R<1> = R([vandq_u32(t238[0], t239[0])]);
									t236 = R([vandq_u32(t236[0], t240[0])]);
									if !any(&t236) { break; }
									let mut t241 = Z1;
									let t242: R<2>;
									let t243 = bits(&t236);
									if t243.count_ones() <= 2 {
										let mut t244 = [0u32; 32];
										let mut t245 = t243;
										while t245 != 0 {
											let j = t245.trailing_zeros() as usize;
											t245 &= t245 - 1;
											let t246: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t247 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t246, x17);
											let t248: u64 = t247 as usize as u64;
											t244[j] = t248 as u32;
											t244[16 + j] = (t248 >> 32) as u32;
										}
										t242 = core::mem::transmute::<[u32; 32], R<2>>(t244);
									} else {
										t242 = i8c672693af5a6bcf(l, lid0, t236, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t242;
									let t249 = addrs_w(x19, t236);
									let t250 = x19 + splat64(4u64);
									let t251: [usize; 16] = core::array::from_fn(|j| t249[j].wrapping_add(4u64 as u64 as usize));
									let t252 = ldj_u32(|j| (t251[j] as *const u8) as *const u8);
									let t253 = splat(2u32);
									let t254: R<1> = R([vceqq_u32(t252[0], t253[0])]);
									let t255 = x19 + splat64(0u64);
									let t256: [usize; 16] = core::array::from_fn(|j| t249[j].wrapping_add(0u64 as u64 as usize));
									let t257 = ldj_u32(|j| (t256[j] as *const u8) as *const u8);
									let t258 = ix_on(t236, t1);
									let t259 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t258, 208);
									let t260: R<1> = R([vcgeq_u32(t257[0], t259[0])]);
									x20 = R([vandq_u32(t254[0], t260[0])]);
									x21 = 0u32;
									let mut t261 = t236;
									loop {
										let t262 = ix_on(t261, t1);
										let t263 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t262, 208);
										let t264 = splat(x21);
										let t265: R<1> = R([vcltq_u32(t264[0], t263[0])]);
										let t266: R<1> = R([vandq_u32(t265[0], x20[0])]);
										t261 = R([vandq_u32(t261[0], t266[0])]);
										if !any(&t261) { break; }
										let t267: R<1>;
										let t268 = bits(&t261);
										if t268.count_ones() <= 2 {
											let t269 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
											let mut t270 = [0u32; 16];
											let mut t271 = t268;
											while t271 != 0 {
												let j = t271.trailing_zeros() as usize;
												t271 &= t271 - 1;
												let t272 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t269[16 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, x21);
												t270[j] = t272;
											}
											t267 = core::mem::transmute::<[u32; 16], R<1>>(t270);
										} else {
											let t273 = splat(x21);
											t267 = i71630803d8011a34(l, lid0, t261, x19, t273);
										}
										let t274: R<1>;
										let t275 = bits(&t261);
										if t275.count_ones() <= 2 {
											let mut t276 = [0u32; 16];
											let mut t277 = t275;
											while t277 != 0 {
												let j = t277.trailing_zeros() as usize;
												t277 &= t277 - 1;
												let t278 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x21);
												t276[j] = t278;
											}
											t274 = core::mem::transmute::<[u32; 16], R<1>>(t276);
										} else {
											let t279: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t280: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t281 = cat_w(lo(t279), lo(t280));
											let t282 = splat64(x0b as usize as u64) + t281;
											let t283 = cat_w(lo(t282), hi(t282));
											let t284 = splat(x21);
											t274 = i046cb95311d890c8(l, lid0, t261, t283, t284);
										}
										let t285: R<1> = R([vceqq_u32(t267[0], t274[0])]);
										x20 = R([vbslq_u32(t261[0], t285[0], x20[0])]);
										let t286: R<1> = R([vandq_u32(t261[0], live[0])]);
										let t287 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t288: R<1> = R([vmvnq_u32(x20[0])]);
									let t289: R<1> = R([vandq_u32(t236[0], t288[0])]);
									if any(&t289) {
										t241 = R([vorrq_u32(t241[0], t289[0])]);
									}
									let t290: R<1> = R([vbicq_u32(vandq_u32(t236[0], live[0]), t241[0])]);
									if any(&t290) {
										let t291: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t292: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t293 = cat_w(lo(t291), lo(t292));
										let t294 = splat64(x0b as usize as u64) + t293;
										let t295 = cat_w(lo(t294), hi(t294));
										icd2ffb5d024fa7d7(l, lid0, t290, t295, x19);
										let t296 = ix_on(t290, t1);
										let t297 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t296, 208);
										let t298 = ix_on(t290, t1);
										let t299 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t298, 208);
										let t300: R<1> = R([vsubq_u32(t297[0], t299[0])]);
										x16 = R([vbslq_u32(t290[0], t300[0], x16[0])]);
									}
									let t301: R<1> = R([vandq_u32(t236[0], live[0])]);
									let t302 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t303: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t304 = ix_on(t229, t1);
								let t305 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t304, 208);
								let t306 = splat(1u32);
								let t307: R<1> = R([vceqq_u32(t305[0], t306[0])]);
								let t308: R<1> = R([vandq_u32(t303[0], t307[0])]);
								let t309 = ix_on(t229, t10);
								let t310 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t309, 80);
								let t311 = ne64(t310, splat64(0u64));
								let t312: R<1> = R([vandq_u32(t308[0], t311[0])]);
								let t313 = ix_on(t229, t10);
								let t314 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t313, 80);
								let t315 = splat(2u32);
								let t316: R<1> = R([vcneq_u32(t314[0], t315[0])]);
								let t317: R<1> = R([vandq_u32(t312[0], t316[0])]);
								let t318: R<1> = R([vandq_u32(t229[0], t317[0])]);
								if any(&t318) {
									let t319 = ix_on(t318, t10);
									let t320 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t319, 80);
									let t321: R<1>;
									let t322 = bits(&t318);
									if t322.count_ones() <= 2 {
										let mut t323 = [0u32; 16];
										let mut t324 = t322;
										while t324 != 0 {
											let j = t324.trailing_zeros() as usize;
											t324 &= t324 - 1;
											let t325 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
											t323[j] = t325;
										}
										t321 = core::mem::transmute::<[u32; 16], R<1>>(t323);
									} else {
										let t326: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t327: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t328 = cat_w(lo(t326), lo(t327));
										let t329 = splat64(x0b as usize as u64) + t328;
										let t330 = cat_w(lo(t329), hi(t329));
										t321 = i046cb95311d890c8(l, lid0, t318, t330, t0);
									}
									let t331: R<2>;
									let t332 = bits(&t318);
									if t332.count_ones() <= 2 {
										let t333 = core::mem::transmute::<R<2>, [u32; 32]>(t320);
										let t334 = core::mem::transmute::<R<1>, [u32; 16]>(t321);
										let mut t335 = [0u32; 32];
										let mut t336 = t332;
										while t336 != 0 {
											let j = t336.trailing_zeros() as usize;
											t336 &= t336 - 1;
											let t337 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t333[16 + j] as u64) << 32 | t333[j] as u64) as usize as *const u8, t334[j]);
											let t338: u64 = t337 as usize as u64;
											t335[j] = t338 as u32;
											t335[16 + j] = (t338 >> 32) as u32;
										}
										t331 = core::mem::transmute::<[u32; 32], R<2>>(t335);
									} else {
										t331 = i227c51ba3514b5aa(l, lid0, t318, t320, t321);
									}
									x22 = t331;
									let t339 = addrs_w(x22, t318);
									let t340 = ne64(x22, splat64(0u64));
									let t341: R<1> = R([vandq_u32(t318[0], t340[0])]);
									if any(&t341) {
										let t342: R<2>;
										let t343 = bits(&t341);
										if t343.count_ones() <= 2 {
											let mut t344 = [0u32; 32];
											let mut t345 = t343;
											while t345 != 0 {
												let j = t345.trailing_zeros() as usize;
												t345 &= t345 - 1;
												let t346 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
												let t347: u64 = t346 as u64;
												t344[j] = t347 as u32;
												t344[16 + j] = (t347 >> 32) as u32;
											}
											t342 = core::mem::transmute::<[u32; 32], R<2>>(t344);
										} else {
											let t348: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t349: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t350 = cat_w(lo(t348), lo(t349));
											let t351 = splat64(x0b as usize as u64) + t350;
											let t352 = cat_w(lo(t351), hi(t351));
											t342 = ib7ea59d01a9d09cb(l, lid0, t341, t352, 0u32);
										}
										let t353 = icba029c2629288b7(l, lid0, t341, x22, t342);
										let t354 = ix_on(t341, t10);
										let t355 = ld_u32((t353.as_ptr() as *const u8) as *const u8, t354, 8);
										x23_0 = R([vbslq_u32(t341[0], t355[0], x23_0[0])]);
										let t356 = ix_on(t341, t10);
										let t357 = ld_u32((t353.as_ptr() as *const u8).wrapping_add(4) as *const u8, t356, 8);
										x23_4 = R([vbslq_u32(t341[0], t357[0], x23_4[0])]);
										let t358: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t341[0], t358[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t359: R<1>;
								let t360 = bits(&t229);
								if t360.count_ones() <= 2 {
									let mut t361 = [0u32; 16];
									let mut t362 = t360;
									while t362 != 0 {
										let j = t362.trailing_zeros() as usize;
										t362 &= t362 - 1;
										let t363: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t364 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t363);
										t361[j] = t364;
									}
									t359 = core::mem::transmute::<[u32; 16], R<1>>(t361);
								} else {
									t359 = i1d154bedb7f4de09(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t359;
								let mut t365 = t229;
								loop {
									let t366 = splat(x24);
									let t367: R<1> = R([vcltq_u32(t366[0], x25[0])]);
									let t368: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t369: R<1> = R([vandq_u32(t367[0], t368[0])]);
									t365 = R([vandq_u32(t365[0], t369[0])]);
									if !any(&t365) { break; }
									let mut t370 = Z1;
									let t371: R<2>;
									let t372 = bits(&t365);
									if t372.count_ones() <= 2 {
										let mut t373 = [0u32; 32];
										let mut t374 = t372;
										while t374 != 0 {
											let j = t374.trailing_zeros() as usize;
											t374 &= t374 - 1;
											let t375: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t376 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t375, x24);
											let t377: u64 = t376 as usize as u64;
											t373[j] = t377 as u32;
											t373[16 + j] = (t377 >> 32) as u32;
										}
										t371 = core::mem::transmute::<[u32; 32], R<2>>(t373);
									} else {
										t371 = i8c672693af5a6bcf(l, lid0, t365, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t371;
									let t378 = addrs_w(x26, t365);
									let t379 = x26 + splat64(4u64);
									let t380: [usize; 16] = core::array::from_fn(|j| t378[j].wrapping_add(4u64 as u64 as usize));
									let t381 = ldj_u32(|j| (t380[j] as *const u8) as *const u8);
									let t382: R<1> = R([vceqq_u32(t381[0], t0[0])]);
									let t383 = x26 + splat64(0u64);
									let t384: [usize; 16] = core::array::from_fn(|j| t378[j].wrapping_add(0u64 as u64 as usize));
									let t385 = ldj_u32(|j| (t384[j] as *const u8) as *const u8);
									let t386 = ix_on(t365, t1);
									let t387 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t386, 208);
									let t388: R<1> = R([vceqq_u32(t385[0], t387[0])]);
									x27 = R([vandq_u32(t382[0], t388[0])]);
									x28 = 0u32;
									let mut t389 = t365;
									loop {
										let t390 = ix_on(t389, t1);
										let t391 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t390, 208);
										let t392 = splat(x28);
										let t393: R<1> = R([vcltq_u32(t392[0], t391[0])]);
										let t394: R<1> = R([vandq_u32(t393[0], x27[0])]);
										t389 = R([vandq_u32(t389[0], t394[0])]);
										if !any(&t389) { break; }
										let t395: R<1>;
										let t396 = bits(&t389);
										if t396.count_ones() <= 2 {
											let t397 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
											let mut t398 = [0u32; 16];
											let mut t399 = t396;
											while t399 != 0 {
												let j = t399.trailing_zeros() as usize;
												t399 &= t399 - 1;
												let t400 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t397[16 + j] as u64) << 32 | t397[j] as u64) as usize as *const u8, x28);
												t398[j] = t400;
											}
											t395 = core::mem::transmute::<[u32; 16], R<1>>(t398);
										} else {
											let t401 = splat(x28);
											t395 = i71630803d8011a34(l, lid0, t389, x26, t401);
										}
										let t402: R<1>;
										let t403 = bits(&t389);
										if t403.count_ones() <= 2 {
											let mut t404 = [0u32; 16];
											let mut t405 = t403;
											while t405 != 0 {
												let j = t405.trailing_zeros() as usize;
												t405 &= t405 - 1;
												let t406 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x28);
												t404[j] = t406;
											}
											t402 = core::mem::transmute::<[u32; 16], R<1>>(t404);
										} else {
											let t407: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t408: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t409 = cat_w(lo(t407), lo(t408));
											let t410 = splat64(x0b as usize as u64) + t409;
											let t411 = cat_w(lo(t410), hi(t410));
											let t412 = splat(x28);
											t402 = i046cb95311d890c8(l, lid0, t389, t411, t412);
										}
										let t413: R<1> = R([vceqq_u32(t395[0], t402[0])]);
										x27 = R([vbslq_u32(t389[0], t413[0], x27[0])]);
										let t414: R<1> = R([vandq_u32(t389[0], live[0])]);
										let t415 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t416: R<1> = R([vmvnq_u32(x27[0])]);
									let t417: R<1> = R([vandq_u32(t365[0], t416[0])]);
									if any(&t417) {
										t370 = R([vorrq_u32(t370[0], t417[0])]);
									}
									let t418: R<1> = R([vbicq_u32(vandq_u32(t365[0], live[0]), t370[0])]);
									if any(&t418) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t419 = t418;
										loop {
											let t420 = ix_on(t419, t1);
											let t421 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t420, 208);
											let t422 = splat(x30);
											let t423: R<1> = R([vcltq_u32(t422[0], t421[0])]);
											t419 = R([vandq_u32(t419[0], t423[0])]);
											if !any(&t419) { break; }
											let t424 = ix_on(t419, t10);
											let t425 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t424, 80);
											let t426: R<2>;
											let t427 = bits(&t419);
											if t427.count_ones() <= 2 {
												let mut t428 = [0u32; 32];
												let mut t429 = t427;
												while t429 != 0 {
													let j = t429.trailing_zeros() as usize;
													t429 &= t429 - 1;
													let t430 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x30);
													let t431: u64 = t430 as u64;
													t428[j] = t431 as u32;
													t428[16 + j] = (t431 >> 32) as u32;
												}
												t426 = core::mem::transmute::<[u32; 32], R<2>>(t428);
											} else {
												let t432: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
												let t433: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
												let t434 = cat_w(lo(t432), lo(t433));
												let t435 = splat64(x0b as usize as u64) + t434;
												let t436 = cat_w(lo(t435), hi(t435));
												t426 = ib7ea59d01a9d09cb(l, lid0, t419, t436, x30);
											}
											let t437: R<2>;
											let t438 = bits(&t419);
											if t438.count_ones() <= 2 {
												let t439 = core::mem::transmute::<R<2>, [u32; 32]>(t425);
												let t440 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
												let t441 = core::mem::transmute::<R<2>, [u32; 32]>(t426);
												let mut t442 = [0u32; 32];
												let mut t443 = t438;
												while t443 != 0 {
													let j = t443.trailing_zeros() as usize;
													t443 &= t443 - 1;
													let t444 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t439[16 + j] as u64) << 32 | t439[j] as u64) as usize as *const u8, 0u32, (t440[16 + j] as u64) << 32 | t440[j] as u64, (t441[16 + j] as u64) << 32 | t441[j] as u64);
													let t445: u64 = t444;
													t442[j] = t445 as u32;
													t442[16 + j] = (t445 >> 32) as u32;
												}
												t437 = core::mem::transmute::<[u32; 32], R<2>>(t442);
											} else {
												t437 = i9746db4fcee249a6(l, lid0, t419, t425, 0u32, x29, t426);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t437[r], x29[r])));
											let t446: R<1> = R([vandq_u32(t419[0], live[0])]);
											let t447 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t448 = ix_on(t418, t10);
										let t449 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t448, 80);
										let t450: R<2>;
										let t451 = bits(&t418);
										if t451.count_ones() <= 2 {
											let t452 = core::mem::transmute::<R<2>, [u32; 32]>(t449);
											let t453 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
											let mut t454 = [0u32; 32];
											let mut t455 = t451;
											while t455 != 0 {
												let j = t455.trailing_zeros() as usize;
												t455 &= t455 - 1;
												let t456 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t452[16 + j] as u64) << 32 | t452[j] as u64) as usize as *const u8, 0u32, x24, (t453[16 + j] as u64) << 32 | t453[j] as u64);
												let t457: u64 = t456;
												t454[j] = t457 as u32;
												t454[16 + j] = (t457 >> 32) as u32;
											}
											t450 = core::mem::transmute::<[u32; 32], R<2>>(t454);
										} else {
											t450 = ic27d7adb93d375ca(l, lid0, t418, t449, 0u32, x24, x29);
										}
										let t458: R<1> = R([t450[0]]);
										x16 = R([vbslq_u32(t418[0], t458[0], x16[0])]);
									}
									let t459: R<1> = R([vandq_u32(t365[0], live[0])]);
									let t460 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t461: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t462 = Z1;
								let t463: R<1> = R([vandq_u32(t229[0], t461[0])]);
								let t464: R<1> = R([vbicq_u32(t229[0], t461[0])]);
								{
									t462 = R([vbslq_u32(t463[0], x5[0], t462[0])]);
								}
								{
									t462 = R([vbslq_u32(t464[0], x16[0], t462[0])]);
								}
								let t465: R<1> = R([vaddq_u32(x1[0], t462[0])]);
								x1 = R([vbslq_u32(t229[0], t465[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t466: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `po_kf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideb53d7c30006c60(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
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
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = if6753cef51633a2d(l, lid0, live, a0);
	x2_12 = if6753cef51633a2d(l, lid0, live, a1);
	x2_16 = if6753cef51633a2d(l, lid0, live, a2);
	x2_20 = if6753cef51633a2d(l, lid0, live, a3);
	x2_24 = if6753cef51633a2d(l, lid0, live, a4);
	x2_28 = if6753cef51633a2d(l, lid0, live, a5);
	x2_32 = if6753cef51633a2d(l, lid0, live, a6);
	x2_36 = if6753cef51633a2d(l, lid0, live, a7);
	x2_40 = if6753cef51633a2d(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `wv_up`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idec9c905c7ea2213(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 7u32;
	}
	res = t0;
	return res;
}

/// `wv_run_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ided2ab2cc1ed7c1e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<2>, x5: R<1>, mut x6: R<1>) -> R<1> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z1; 6];
	let [mut x9, mut x10, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i20942d595ed866d1(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		res = R([vbslq_u32(t1[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t2 = Z1;
		x7 = t2;
		x8 = i7ca02a28801a0d22(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vceqq_u32(x8[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			res = R([vbslq_u32(t5[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 144);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 144);
			let t11: R<2>;
			let t12 = bits(&live);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t10);
				let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t15 = [0u32; 32];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t18 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[16 + j] = (t19 >> 32) as u32;
				}
				t11 = core::mem::transmute::<[u32; 32], R<2>>(t15);
			} else {
				t11 = i60f36124f4439fa2(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x10 = t11;
			let t20 = addrs_w(x10, live);
			let t21: R<1>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8);
					t24[j] = t26;
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				t21 = i6cd760f636978dbc(l, lid0, live, x10);
			}
			let t27 = splat(1u32);
			x11 = R([vsubq_u32(t21[0], t27[0])]);
			let t28 = ix_on(live, t6);
			let t29 = ld_u64(x0b as *const u8, t28, 144);
			let t30: R<2>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t29);
				let mut t33 = [0u32; 32];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[16 + j] = (t36 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 32], R<2>>(t33);
			} else {
				t30 = i524ceb8a82eb5d04(l, lid0, live, t29);
			}
			x12 = t30;
			let t37 = addrs_w(x12, live);
			let t38: R<1> = R([x8[0]]);
			let t39 = x9 + cat_w(t38, Z1);
			x13 = lda_u32(t39, live);
			let mut t40 = live;
			loop {
				let t41: R<1> = R([vcneq_u32(x13[0], t2[0])]);
				t40 = R([vandq_u32(t40[0], t41[0])]);
				if !any(&t40) { break; }
				let mut t42 = Z1;
				x14 = R([vsubq_u32(x13[0], t27[0])]);
				x15 = i0fdef4f960ee9242(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43: R<1> = R([vandq_u32(t40[0], x15[0])]);
				{
					i17ff651b8f259c45(l, lid0, t43, x12, 1u32);
				}
				let t44: R<1>;
				let t45 = bits(&t40);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j]);
						t48[j] = t50 as u32;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					t44 = i1c16358baa90b734(l, lid0, t40, x10, x14);
				}
				let t51 = splat(0i32 as u32);
				let t52: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t51[0]))]);
				let t53: R<1> = R([vandq_u32(t40[0], t52[0])]);
				if any(&t53) {
					t42 = R([vorrq_u32(t42[0], t53[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t40[0], live[0]), t42[0])]);
				if any(&t54) {
					let t55: R<1>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let mut t57 = [0u32; 16];
						let mut t58 = t56;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t60 = i007c3db79376a3eb(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = core::mem::transmute::<[u32; 16], R<1>>(t57);
					} else {
						t55 = ieabbe3a138990a32(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t61: R<1> = R([vandq_u32(t54[0], t55[0])]);
					let mut t62: R<1> = t55;
					if any(&t61) {
						let t63: R<2>;
						let t64 = bits(&t61);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
							let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
							let mut t68 = [0u32; 32];
							let mut t69 = t64;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], t67[j]);
								let t71: u64 = t70 as u64;
								t68[j] = t71 as u32;
								t68[16 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 32], R<2>>(t68);
						} else {
							t63 = ida10d64194e4ab8c(l, lid0, t61, x10, x14, x11);
						}
						let t72 = ix_on(t61, t6);
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t72, 144);
						let t74: R<1> = R([t73[0]]);
						let t75 = lt64s(cat_w(t74, Z1), t63);
						t62 = R([vbslq_u32(t61[0], t75[0], t62[0])]);
					}
					let t76: R<1> = R([vandq_u32(t54[0], t62[0])]);
					if any(&t76) {
						t42 = R([vorrq_u32(t42[0], t76[0])]);
					}
					let t77: R<1> = R([vbicq_u32(vandq_u32(t54[0], live[0]), t42[0])]);
					if any(&t77) {
						let t78 = i1ce4a570858d7564(l, lid0, t77, x0b, x0i, x1, x10, x14);
						let t79: R<1> = R([vmvnq_u32(t78[0])]);
						let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
						if any(&t80) {
							t42 = R([vorrq_u32(t42[0], t80[0])]);
						}
						let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t42[0])]);
						if any(&t81) {
							let t82 = splat(2147483648u32);
							let t83: R<1> = R([vorrq_u32(x14[0], t82[0])]);
							let t84: R<1>;
							let t85 = bits(&t81);
							if t85.count_ones() <= 2 {
								let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t87 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
								let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
								let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
								let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t91 = [0u32; 16];
								let mut t92 = t85;
								while t92 != 0 {
									let j = t92.trailing_zeros() as usize;
									t92 &= t92 - 1;
									let t93 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t86[j], t87[j], 1i32, ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = core::mem::transmute::<[u32; 16], R<1>>(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = i4f478a473be8b1f3(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
							}
							x6 = R([vbslq_u32(t81[0], t84[0], x6[0])]);
							if x3 {
								res = R([vbslq_u32(t81[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t81[0])]);
							}
						}
					}
				}
				let t95: R<1> = R([vandq_u32(t40[0], live[0])]);
				if any(&t95) {
					let t96: R<1> = R([vsubq_u32(x13[0], t27[0])]);
					let t97 = splat(4u32);
					let t98: R<1> = R([vmulq_u32(t97[0], t96[0])]);
					let t99: R<1> = R([vaddq_u32(x7[0], t98[0])]);
					let t100: R<1> = R([t99[0]]);
					let t101 = x9 + cat_w(t100, Z1);
					let t102 = lda_u32(t101, t95);
					x13 = R([vbslq_u32(t95[0], t102[0], x13[0])]);
				}
				t40 = R([vandq_u32(t40[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_count_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ided61ca77ca94c2b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	x6 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	x7 = i839886fbcd4be0ab(l, lid0, live, arg0, x2, x3, x4, x6);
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
		let t8 = i35c2d45e0abb7129(l, lid0, t5, t7, x6, x7, x4);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t8[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `wv_tuple`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf13de43a1d6957f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: *const u8, x7: R<1>) -> [u8; 144] {
	let mut x8 = [0u8; 144];
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	if !any(&live) { return res; }
	let t0 = i06dbfceae06892af(l, lid0, live, arg0, x1, x4, x6, x7, x5);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x8.as_mut_ptr() as *const u8) as *mut u8, 144); }
	let t1 = splat64(x6 as usize as u64);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t1, x7, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x6 as *const u8, t4, 1);
	let t6 = i42fff55eda965c86(l, lid0, live, x1, t5);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t9 = bits(&t7);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x8.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut *const u8).write_unaligned(((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
		let t11 = bits(&t7);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x8.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut *const u8).write_unaligned(((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12: R<1>;
		let t13 = bits(&t7);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t14[j], 1u32);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			let t18 = splat64(x6 as usize as u64);
			let t19 = splat(1u32);
			t12 = i5eb6b67aede8ef98(l, lid0, t7, t18, x7, t19);
		}
		let t20 = ix_on(t7, t12);
		let t21 = ld_u32(x6 as *const u8, t20, 1);
		let t22 = bits(&t7);
		if t22 != 0 {
		    let j = 31 - t22.leading_zeros() as usize;
		    ((x8.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t21)[j]);
		}
	}
	res = ((x8.as_mut_ptr() as *const u8) as *const [u8; 144]).read_unaligned();
	return res;
}

