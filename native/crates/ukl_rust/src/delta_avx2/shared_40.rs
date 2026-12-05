//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib881b6adb647fd35(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i6c657faeab41b8e6(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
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
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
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
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ie4271d779e47ac9e(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ie4271d779e47ac9e(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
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

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8a67d8293fcd8b9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut [R<1>; 16], x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = x6 as usize;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*x3)[t0][0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = x6 as usize;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*x3)[t8][0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(4u32);
		let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
		let t20 = words1(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = words1(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26: R<1> = R([vaddq_u32(x1[0], t25[0])]);
	let t27 = splat(x4);
	let t28 = words1(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30: R<1> = R([vaddq_u32(x1[0], t29[0])]);
	let t31 = splat(x4);
	i2fda202160dbcb07(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `wave_source_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ac136404b55f68(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `atoms_append`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8b40942641df213(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x6, mut x10, mut x11, mut x12] = [Z1; 4];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = ib4824771414547f4(l, lid0, live, x0, 40u32);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = i891915d49d37c703(l, lid0, live, x1);
	x7 = ib4824771414547f4(l, lid0, live, x0, 56u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 16u32);
	let mut t1 = splat(if x3 >= t0 { u32::MAX } else { 0 });
	if !(((x3) >= (t0))) {
		let t2 = splat(x4);
		let t3: R<1> = R([vaddq_u32(t2[0], x6[0])]);
		let t4 = ib4824771414547f4(l, lid0, live, x0, 24u32);
		let t5 = splat(t4);
		t1 = R([vcgtq_u32(t3[0], t5[0])]);
	}
	let t6 = splat(if x7 >= x5.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32) { u32::MAX } else { 0 });
	let t7: R<1> = R([vorrq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], live[0])]);
	if any(&t8) {
		res = 4294967295u32;
		return res;
	}
	let t9 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	x8 = t9.wrapping_add(x3);
	let t10 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	x9 = t10.wrapping_add(x4);
	x10 = splat(a0);
	let mut t11 = live;
	loop {
		let t12 = i3f6fd0a92e38e31c(l, lid0, t11, x1, &mut x10, &mut x11);
		x12 = t12;
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vcneq_u32(x12[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
		t11 = R([vandq_u32(t11[0], t17[0])]);
		if !any(&t11) { break; }
		x13 = 0u32;
		loop {
			let t18 = splat(x13);
			let t19: R<1> = R([vcltq_u32(t18[0], x12[0])]);
			let t20: R<1> = R([vandq_u32(t19[0], t11[0])]);
			if !any(&t20) { break; }
			let t21: R<1> = R([vshlq_u32(x11[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x13) & 31) as i32)))]);
			let t22: R<1> = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t23 = x9;
			x9 = x9.wrapping_add(1u32);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
			let t25 = bits(&t11);
			if t25 != 0 { let j = 31 - t25.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t23 as u64) as usize) as *mut u8).write_unaligned(t24[j] as u8); }
			let t26 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t27 = splat(x4);
	let t28: R<1> = R([vaddq_u32(t27[0], x6[0])]);
	let t29 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
	let t31 = bits(&live);
	if t31 != 0 { let j = 31 - t31.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t29.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t30[j] as usize).wrapping_mul(1) as u64); }
	let t32 = if4f8b1f886891105(l, lid0, live, x0, 72u32, 8u32);
	let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
	let t34 = bits(&live);
	if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t33[8 + j] as u64) << 32 | t33[j] as u64); }
	i6bb0d06247a0251e(l, lid0, live, x0, 56u32, x7.wrapping_add(1u32));
	if6cda26ab58397d6(l, lid0, live, x0, x8, x2);
	let t35 = splat(x4);
	let t36: R<1> = R([vaddq_u32(t35[0], x6[0])]);
	i9fd3e3c9393cea65(l, lid0, live, x0, 40u32, t36);
	i6bb0d06247a0251e(l, lid0, live, x0, 32u32, x3.wrapping_add(1u32));
	res = x8;
	return res;
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8c1577fa9db923f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia15e57508cc34329(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `ic_line`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8e16e74bc527b71(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64) -> i64 {
	let mut x2: u64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x2 = (x0 as u64).wrapping_mul((x1 as u32) as u64);
	x3 = (x0 as i64).wrapping_mul(x1.wrapping_shr(32i64 as u32));
	res = (x3 as u64).wrapping_shl(16u64 as u32).wrapping_add(x2.wrapping_shr(16u64 as u32)) as i64;
	return res;
}

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8e5a06b888390a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = idf5b6583818d6bfe(l, lid0, live, x0.wrapping_add(324usize), 0u32, x2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `parts_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8f6ffb1bfcd4b89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `chains_names_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ff27fd109c0e5d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib91e3d2e2f228e55(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = i6822bfd85dc4834e(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23: R<1> = R([vbicq_u32(live[0], t22[0])]);
	let mut t24: R<1> = t22;
	if any(&t23) {
		let t25 = ix_on(t23, t0);
		let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
		let mut t30: R<1> = t28;
		if any(&t29) {
			let t31 = ix_on(t29, t0);
			let t32 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t31, 200);
			let t33 = splat(4294967295u32);
			let t34: R<1> = R([vceqq_u32(t32[0], t33[0])]);
			t30 = R([vbslq_u32(t29[0], t34[0], t30[0])]);
		}
		t24 = R([vbslq_u32(t23[0], t30[0], t24[0])]);
	}
	let t35: R<1> = R([vandq_u32(live[0], t24[0])]);
	{
		live = R([vbicq_u32(live[0], t35[0])]);
	}
	if any(&live) {
		let t36 = ix_on(live, t6);
		let t37 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t36, 80);
		let t38: R<1> = R([vtstq_u32(t37[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		if any(&t39) {
			let t40 = ix_on(t39, t0);
			let t41 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t40, 200);
			let t42 = Z1;
			let t43: R<1> = R([vceqq_u32(t41[0], t42[0])]);
			let t44: R<1> = R([vandq_u32(t39[0], t43[0])]);
			{
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			let t45: R<1> = R([vandq_u32(t39[0], live[0])]);
			if any(&t45) {
				let t46: R<1>;
				let t47 = bits(&t45);
				if t47.count_ones() <= 2 {
					let mut t48 = [0u32; 8];
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t48[j] = t50;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					let t51: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
					let t52: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = splat64(x0b as usize as u64) + t53;
					let t55 = cat_w(lo(t54), hi(t54));
					t46 = i046cb95311d890c8(l, lid0, t45, t55, t42);
				}
				let t56 = splat(16u32);
				let t57: R<1> = R([vcltq_u32(t46[0], t56[0])]);
				let mut t58 = Z2;
				let t59: R<1> = R([vandq_u32(t45[0], t57[0])]);
				let t60: R<1> = R([vbicq_u32(t45[0], t57[0])]);
				if any(&t59) {
					let t61 = ix_on(t59, t6);
					let t62 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t61, 80);
					let t63: R<1>;
					let t64 = bits(&t59);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 8];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t65[j] = t67;
						}
						t63 = core::mem::transmute::<[u32; 8], R<1>>(t65);
					} else {
						let t68: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t69: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = splat64(x0b as usize as u64) + t70;
						let t72 = cat_w(lo(t71), hi(t71));
						t63 = i046cb95311d890c8(l, lid0, t59, t72, t42);
					}
					let t73 = splat(8u32);
					let t74: R<1> = R([vmulq_u32(t73[0], t63[0])]);
					let t75 = splat(648u32);
					let t76: R<1> = R([vaddq_u32(t75[0], t74[0])]);
					let t77: R<1> = R([t76[0]]);
					let t78 = t62 + cat_w(t77, Z1);
					let t79 = lda_u64(t78, t59);
					t58 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t79[r], t58[r])));
				}
				{
					let t80 = splat64(0u64);
					t58 = R(core::array::from_fn(|r| vbslq_u32(t60[0], t80[r], t58[r])));
				}
				x3 = t58;
				let t81 = eq64(x3, splat64(0u64));
				let t82: R<1> = R([vandq_u32(t45[0], t81[0])]);
				{
					live = R([vbicq_u32(live[0], t82[0])]);
				}
				let t83: R<1> = R([vandq_u32(t45[0], live[0])]);
				if any(&t83) {
					let t84 = ix_on(t83, t6);
					let t85 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t84, 80);
					let t86 = t85 + splat64(632u64);
					x4 = lda_u32(t86, t83);
					let t87 = splat(3u32);
					let t88 = words1(t0);
					stj_u32(t83, t87, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t88[j] as usize * 200));
					let t89: R<2>;
					let t90 = bits(&t83);
					if t90.count_ones() <= 2 {
						let t91 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
						let t92 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t93 = [0u32; 16];
						let mut t94 = t90;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t91[8 + j] as u64) << 32 | t91[j] as u64, t92[j]);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[8 + j] = (t96 >> 32) as u32;
						}
						t89 = core::mem::transmute::<[u32; 16], R<2>>(t93);
					} else {
						t89 = i37f75ddbc29308b4(l, lid0, t83, x3, x4);
					}
					let t97 = words1(t0);
					stj_u64(t83, t89, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t97[j] as usize * 200));
					let t98 = ix_on(t83, t6);
					let t99 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t98, 80);
					let t100: R<2>;
					let t101 = bits(&t83);
					if t101.count_ones() <= 2 {
						let mut t102 = [0u32; 16];
						let mut t103 = t101;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t105: u64 = t104 as u64;
							t102[j] = t105 as u32;
							t102[8 + j] = (t105 >> 32) as u32;
						}
						t100 = core::mem::transmute::<[u32; 16], R<2>>(t102);
					} else {
						let t106: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t107: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t108 = cat_w(lo(t106), lo(t107));
						let t109 = splat64(x0b as usize as u64) + t108;
						let t110 = cat_w(lo(t109), hi(t109));
						t100 = ib450a0b110bca58b(l, lid0, t83, t110, 0u32);
					}
					let t111: R<1>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
						let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as i64, t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 8], R<1>>(t115);
					} else {
						t111 = i3e5aa0d5c66006d2(l, lid0, t83, t100, x4);
					}
					let t118 = splat(4u32);
					let t119: R<1> = R([vmulq_u32(t118[0], t111[0])]);
					let t120: R<1> = R([t119[0]]);
					let t121 = x3 + cat_w(t120, Z1);
					let t122 = t99 + t121;
					let t123 = lda_u32(t122, t83);
					let t124 = words1(t0);
					stj_u32(t83, t123, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t124[j] as usize * 200));
					let t125 = words1(t0);
					stj_u32(t83, t42, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t125[j] as usize * 200));
					live = R([vbicq_u32(live[0], t83[0])]);
				}
			}
		}
		if any(&live) {
			let t126 = ix_on(live, t0);
			let t127 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t126, 200);
			let t128 = Z1;
			let t129: R<1> = R([vcneq_u32(t127[0], t128[0])]);
			let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
			let mut t131: R<1> = t129;
			if any(&t130) {
				let t132: R<1>;
				let t133 = bits(&t130);
				if t133.count_ones() <= 2 {
					let t134 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t135 = [0u32; 8];
					let mut t136 = t133;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t134[j]);
						t135[j] = if t137 { u32::MAX } else { 0 };
					}
					t132 = core::mem::transmute::<[u32; 8], R<1>>(t135);
				} else {
					t132 = i9b9ba94d3f9c3003(l, lid0, t130, x0b, x0i, x1);
				}
				let t138: R<1> = R([vmvnq_u32(t132[0])]);
				t131 = R([vbslq_u32(t130[0], t138[0], t131[0])]);
			}
			let t139: R<1> = R([vandq_u32(live[0], t131[0])]);
			if any(&t139) {
				let t140 = ix_on(t139, t0);
				let t141 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t140, 200);
				let t142 = words1(t0);
				stj_u32(t139, t141, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t142[j] as usize * 200));
				live = R([vbicq_u32(live[0], t139[0])]);
			}
			if any(&live) {
				let t143 = i854ce8e43c2e5790(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t144: R<1> = R([vandq_u32(live[0], t143[0])]);
				{
					live = R([vbicq_u32(live[0], t144[0])]);
				}
				if any(&live) {
					let t145 = ix_on(live, t0);
					let t146 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t145, 200);
					let t147: R<1> = R([vceqq_u32(t146[0], t128[0])]);
					let t148: R<1> = R([vandq_u32(live[0], t147[0])]);
					{
						live = R([vbicq_u32(live[0], t148[0])]);
					}
					if any(&live) {
						x5 = t128;
						let mut t149 = live;
						loop {
							let t150 = ix_on(t149, t0);
							let t151 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t150, 200);
							let t152: R<1> = R([vcltq_u32(x5[0], t151[0])]);
							let t153: R<1> = R([vandq_u32(t149[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t155, 80);
								let t157: R<1> = R([vcltq_u32(x5[0], t156[0])]);
								t154 = R([vbslq_u32(t153[0], t157[0], t154[0])]);
							}
							let t158: R<1> = R([vandq_u32(t149[0], t154[0])]);
							let mut t159: R<1> = t154;
							if any(&t158) {
								let t160 = ix_on(t158, t6);
								let t161 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t160, 80);
								let t162: R<1> = R([x5[0]]);
								let t163 = t161 + cat_w(t162, Z1);
								let t164 = lda_u8(t163, t158);
								let t165: R<1>;
								let t166 = bits(&t158);
								if t166.count_ones() <= 2 {
									let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
									let mut t168 = [0u32; 8];
									let mut t169 = t166;
									while t169 != 0 {
										let j = t169.trailing_zeros() as usize;
										t169 &= t169 - 1;
										let t170 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t167[j]);
										t168[j] = t170;
									}
									t165 = core::mem::transmute::<[u32; 8], R<1>>(t168);
								} else {
									let t171: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t172: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t173 = cat_w(lo(t171), lo(t172));
									let t174 = splat64(x0b as usize as u64) + t173;
									let t175 = cat_w(lo(t174), hi(t174));
									t165 = i046cb95311d890c8(l, lid0, t158, t175, x5);
								}
								let t176: R<1> = R([vceqq_u32(t164[0], t165[0])]);
								t159 = R([vbslq_u32(t158[0], t176[0], t159[0])]);
							}
							t149 = R([vandq_u32(t149[0], t159[0])]);
							if !any(&t149) { break; }
							let t177 = x5;
							x5 = R([vsubq_u32(x5[0], t149[0])]);
						}
						x6 = 0u32;
						let mut t178 = live;
						loop {
							let mut t179 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t180 = ix_on(t178, t0);
								let t181 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t180, 200);
								t179 = R([vcltq_u32(x5[0], t181[0])]);
							}
							t178 = R([vandq_u32(t178[0], t179[0])]);
							if !any(&t178) { break; }
							let mut t182 = Z1;
							let mut t183 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t184 = ix_on(t178, t0);
								let t185 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t184, 200);
								let t186 = splat(1u32);
								t183 = R([vceqq_u32(t185[0], t186[0])]);
							}
							let t187: R<1> = R([vandq_u32(t178[0], t183[0])]);
							let mut t188: R<1> = t183;
							if any(&t187) {
								let t189 = ix_on(t187, t6);
								let t190 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t189, 80);
								let t191 = ne64(t190, splat64(0u64));
								t188 = R([vbslq_u32(t187[0], t191[0], t188[0])]);
							}
							let t192: R<1> = R([vandq_u32(t178[0], t188[0])]);
							let mut t193: R<1> = t188;
							if any(&t192) {
								let t194 = ix_on(t192, t6);
								let t195 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t194, 80);
								let t196: R<1> = R([vcneq_u32(t195[0], t16[0])]);
								t193 = R([vbslq_u32(t192[0], t196[0], t193[0])]);
							}
							let t197: R<1> = R([vandq_u32(t178[0], t193[0])]);
							if any(&t197) {
								let t198 = ix_on(t197, t6);
								let t199 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t198, 80);
								let t200: R<1>;
								let t201 = bits(&t197);
								if t201.count_ones() <= 2 {
									let mut t202 = [0u32; 8];
									let mut t203 = t201;
									while t203 != 0 {
										let j = t203.trailing_zeros() as usize;
										t203 &= t203 - 1;
										let t204 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t202[j] = t204;
									}
									t200 = core::mem::transmute::<[u32; 8], R<1>>(t202);
								} else {
									let t205: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t206: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t207 = cat_w(lo(t205), lo(t206));
									let t208 = splat64(x0b as usize as u64) + t207;
									let t209 = cat_w(lo(t208), hi(t208));
									t200 = i046cb95311d890c8(l, lid0, t197, t209, t128);
								}
								let t210: R<2>;
								let t211 = bits(&t197);
								if t211.count_ones() <= 2 {
									let t212 = core::mem::transmute::<R<2>, [u32; 16]>(t199);
									let t213 = core::mem::transmute::<R<1>, [u32; 8]>(t200);
									let mut t214 = [0u32; 16];
									let mut t215 = t211;
									while t215 != 0 {
										let j = t215.trailing_zeros() as usize;
										t215 &= t215 - 1;
										let t216 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t212[8 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8, t213[j]);
										let t217: u64 = t216 as usize as u64;
										t214[j] = t217 as u32;
										t214[8 + j] = (t217 >> 32) as u32;
									}
									t210 = core::mem::transmute::<[u32; 16], R<2>>(t214);
								} else {
									t210 = i041a820f3f3153ad(l, lid0, t197, t199, t200);
								}
								x7 = t210;
								let t218 = addrs_w(x7, t197);
								let t219 = ne64(x7, splat64(0u64));
								let t220: R<1> = R([vandq_u32(t197[0], t219[0])]);
								if any(&t220) {
									let t221: R<2>;
									let t222 = bits(&t220);
									if t222.count_ones() <= 2 {
										let mut t223 = [0u32; 16];
										let mut t224 = t222;
										while t224 != 0 {
											let j = t224.trailing_zeros() as usize;
											t224 &= t224 - 1;
											let t225 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t226: u64 = t225 as u64;
											t223[j] = t226 as u32;
											t223[8 + j] = (t226 >> 32) as u32;
										}
										t221 = core::mem::transmute::<[u32; 16], R<2>>(t223);
									} else {
										let t227: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
										let t228: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
										let t229 = cat_w(lo(t227), lo(t228));
										let t230 = splat64(x0b as usize as u64) + t229;
										let t231 = cat_w(lo(t230), hi(t230));
										t221 = ib450a0b110bca58b(l, lid0, t220, t231, 0u32);
									}
									let t232 = i76916c19f6a6947e(l, lid0, t220, x7, t221);
									let t233 = ix_on(t220, t6);
									let t234 = ld_u32((t232.as_ptr() as *const u8) as *const u8, t233, 8);
									x8_0 = R([vbslq_u32(t220[0], t234[0], x8_0[0])]);
									let t235 = ix_on(t220, t6);
									let t236 = ld_u32((t232.as_ptr() as *const u8).wrapping_add(4) as *const u8, t235, 8);
									x8_4 = R([vbslq_u32(t220[0], t236[0], x8_4[0])]);
									let t237 = splat(5u32);
									let t238 = words1(t0);
									stj_u32(t220, t237, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t238[j] as usize * 200));
									let t239 = x7 + splat64(136u64);
									let t240: [usize; 8] = core::array::from_fn(|j| t218[j].wrapping_add(136u64 as u64 as usize));
									let t241 = ix_on(t220, t6);
									let t242 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t241, 80);
									let t243 = t239 - t242;
									let t244: u64 = 1i64 as u64;
									let t245 = splat(t244 as u32);
									let t246 = splat((t244 >> 32) as u32);
									let (mut t247xl, mut t247xh, mut t247yl, mut t247yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t247xl.as_mut_ptr().add(0), t243[0]); vst1q_u32(t247xh.as_mut_ptr().add(0), t243[1]); vst1q_u32(t247yl.as_mut_ptr().add(0), t245[0]); vst1q_u32(t247yh.as_mut_ptr().add(0), t246[0]);
									for j in 0..8 { let q = (((t247xh[j] as u64) << 32 | t247xl[j] as u64) as i64).checked_div(((t247yh[j] as u64) << 32 | t247yl[j] as u64) as i64).unwrap_or(0) as u64; t247xl[j] = q as u32; t247xh[j] = (q >> 32) as u32; }
									let t248: R<1> = R([vld1q_u32(t247xl.as_ptr().add(0))]);
									let t249: R<1> = R([vld1q_u32(t247xh.as_ptr().add(0))]);
									let t250 = cat_w(t248, t249);
									let t251: R<1> = R([t250[0]]);
									let t252 = words1(t0);
									stj_u32(t220, t251, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t252[j] as usize * 200));
									let t253 = words1(t0);
									stj_u32(t220, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t253[j] as usize * 200));
									let t254 = words1(t0);
									stj_u32(t220, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t254[j] as usize * 200));
									live = R([vbicq_u32(live[0], t220[0])]);
								}
							}
							let t255: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t182[0])]);
							if any(&t255) {
								x9 = 0u32;
								let t256: R<1>;
								let t257 = bits(&t255);
								if t257.count_ones() <= 2 {
									let mut t258 = [0u32; 8];
									let mut t259 = t257;
									while t259 != 0 {
										let j = t259.trailing_zeros() as usize;
										t259 &= t259 - 1;
										let t260: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t261 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t260);
										t258[j] = t261;
									}
									t256 = core::mem::transmute::<[u32; 8], R<1>>(t258);
								} else {
									t256 = i1d154bedb7f4de09(l, lid0, t255, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t256;
								let mut t262 = t255;
								loop {
									let t263 = splat(x9);
									let t264: R<1> = R([vcltq_u32(t263[0], x10[0])]);
									t262 = R([vandq_u32(t262[0], t264[0])]);
									if !any(&t262) { break; }
									let mut t265 = Z1;
									let t266: R<2>;
									let t267 = bits(&t262);
									if t267.count_ones() <= 2 {
										let mut t268 = [0u32; 16];
										let mut t269 = t267;
										while t269 != 0 {
											let j = t269.trailing_zeros() as usize;
											t269 &= t269 - 1;
											let t270: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t271 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t270, x9);
											let t272: u64 = t271 as usize as u64;
											t268[j] = t272 as u32;
											t268[8 + j] = (t272 >> 32) as u32;
										}
										t266 = core::mem::transmute::<[u32; 16], R<2>>(t268);
									} else {
										t266 = i8c672693af5a6bcf(l, lid0, t262, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t266;
									let t273 = addrs_w(x11, t262);
									let t274 = x11 + splat64(0u64);
									let t275: [usize; 8] = core::array::from_fn(|j| t273[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t275[j] as *const u8) as *const u8);
									let t276 = x11 + splat64(4u64);
									let t277: [usize; 8] = core::array::from_fn(|j| t273[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t277[j] as *const u8) as *const u8);
									let t278: R<1>;
									if ((x6) == (0u32)) {
										let t279: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t280: R<1> = R([vandq_u32(t262[0], t279[0])]);
										let mut t281: R<1> = t279;
										if any(&t280) {
											let t282 = ix_on(t280, t0);
											let t283 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t282, 200);
											let t284: R<1> = R([vcgeq_u32(x12[0], t283[0])]);
											t281 = R([vbslq_u32(t280[0], t284[0], t281[0])]);
										}
										t278 = R([vshrq_n_u32::<31>(t281[0])]);
									} else {
										let t285: R<1> = R([vceqq_u32(x13[0], t128[0])]);
										let t286: R<1> = R([vandq_u32(t262[0], t285[0])]);
										let mut t287: R<1> = t285;
										if any(&t286) {
											let t288 = ix_on(t286, t0);
											let t289 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t288, 200);
											let t290: R<1> = R([vceqq_u32(x12[0], t289[0])]);
											t287 = R([vbslq_u32(t286[0], t290[0], t287[0])]);
										}
										t278 = R([vshrq_n_u32::<31>(t287[0])]);
									}
									x14 = R([vtstq_u32(t278[0], t278[0])]);
									x15 = 0u32;
									let mut t291 = t262;
									loop {
										let t292 = ix_on(t291, t0);
										let t293 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t292, 200);
										let t294 = splat(x15);
										let t295: R<1> = R([vcltq_u32(t294[0], t293[0])]);
										let t296: R<1> = R([vandq_u32(t295[0], x14[0])]);
										t291 = R([vandq_u32(t291[0], t296[0])]);
										if !any(&t291) { break; }
										let t297: R<1>;
										let t298 = bits(&t291);
										if t298.count_ones() <= 2 {
											let t299 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
											let mut t300 = [0u32; 8];
											let mut t301 = t298;
											while t301 != 0 {
												let j = t301.trailing_zeros() as usize;
												t301 &= t301 - 1;
												let t302 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, x15);
												t300[j] = t302;
											}
											t297 = core::mem::transmute::<[u32; 8], R<1>>(t300);
										} else {
											let t303 = splat(x15);
											t297 = i71630803d8011a34(l, lid0, t291, x11, t303);
										}
										let t304: R<1>;
										let t305 = bits(&t291);
										if t305.count_ones() <= 2 {
											let mut t306 = [0u32; 8];
											let mut t307 = t305;
											while t307 != 0 {
												let j = t307.trailing_zeros() as usize;
												t307 &= t307 - 1;
												let t308 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t306[j] = t308;
											}
											t304 = core::mem::transmute::<[u32; 8], R<1>>(t306);
										} else {
											let t309: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t310: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t311 = cat_w(lo(t309), lo(t310));
											let t312 = splat64(x0b as usize as u64) + t311;
											let t313 = cat_w(lo(t312), hi(t312));
											let t314 = splat(x15);
											t304 = i046cb95311d890c8(l, lid0, t291, t313, t314);
										}
										let t315: R<1> = R([vceqq_u32(t297[0], t304[0])]);
										x14 = R([vbslq_u32(t291[0], t315[0], x14[0])]);
										let t316: R<1> = R([vandq_u32(t291[0], live[0])]);
										let t317 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t318: R<1> = R([vmvnq_u32(x14[0])]);
									let t319: R<1> = R([vandq_u32(t262[0], t318[0])]);
									if any(&t319) {
										t265 = R([vorrq_u32(t265[0], t319[0])]);
									}
									let t320: R<1> = R([vbicq_u32(vandq_u32(t262[0], live[0]), t265[0])]);
									if any(&t320) {
										if ((x6) == (0u32)) {
											let t321 = splat(4u32);
											let t322 = words1(t0);
											stj_u32(t320, t321, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t322[j] as usize * 200));
											let t323: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
											let t324: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
											let t325 = cat_w(lo(t323), lo(t324));
											let t326 = splat64(x0b as usize as u64) + t325;
											let t327 = cat_w(lo(t326), hi(t326));
											idc1b34ac8222b51c(l, lid0, t320, t327, x11);
											live = R([vbicq_u32(live[0], t320[0])]);
										}
										let t328: R<1> = R([vbicq_u32(vandq_u32(t320[0], live[0]), t265[0])]);
										if any(&t328) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t329 = t328;
											loop {
												let t330 = ix_on(t329, t0);
												let t331 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t330, 200);
												let t332 = splat(x17);
												let t333: R<1> = R([vcltq_u32(t332[0], t331[0])]);
												t329 = R([vandq_u32(t329[0], t333[0])]);
												if !any(&t329) { break; }
												let t334 = ix_on(t329, t6);
												let t335 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t334, 80);
												let t336: R<2>;
												let t337 = bits(&t329);
												if t337.count_ones() <= 2 {
													let mut t338 = [0u32; 16];
													let mut t339 = t337;
													while t339 != 0 {
														let j = t339.trailing_zeros() as usize;
														t339 &= t339 - 1;
														let t340 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t341: u64 = t340 as u64;
														t338[j] = t341 as u32;
														t338[8 + j] = (t341 >> 32) as u32;
													}
													t336 = core::mem::transmute::<[u32; 16], R<2>>(t338);
												} else {
													let t342: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
													let t343: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
													let t344 = cat_w(lo(t342), lo(t343));
													let t345 = splat64(x0b as usize as u64) + t344;
													let t346 = cat_w(lo(t345), hi(t345));
													t336 = ib450a0b110bca58b(l, lid0, t329, t346, x17);
												}
												let t347: R<2>;
												let t348 = bits(&t329);
												if t348.count_ones() <= 2 {
													let t349 = core::mem::transmute::<R<2>, [u32; 16]>(t335);
													let t350 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
													let t351 = core::mem::transmute::<R<2>, [u32; 16]>(t336);
													let mut t352 = [0u32; 16];
													let mut t353 = t348;
													while t353 != 0 {
														let j = t353.trailing_zeros() as usize;
														t353 &= t353 - 1;
														let t354 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t349[8 + j] as u64) << 32 | t349[j] as u64) as usize as *const u8, 0u32, (t350[8 + j] as u64) << 32 | t350[j] as u64, (t351[8 + j] as u64) << 32 | t351[j] as u64);
														let t355: u64 = t354;
														t352[j] = t355 as u32;
														t352[8 + j] = (t355 >> 32) as u32;
													}
													t347 = core::mem::transmute::<[u32; 16], R<2>>(t352);
												} else {
													t347 = i9746db4fcee249a6(l, lid0, t329, t335, 0u32, x16, t336);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t329[0], t347[r], x16[r])));
												let t356: R<1> = R([vandq_u32(t329[0], live[0])]);
												let t357 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t358 = ix_on(t328, t6);
											let t359 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t358, 80);
											let t360: R<2>;
											let t361 = bits(&t328);
											if t361.count_ones() <= 2 {
												let t362 = core::mem::transmute::<R<2>, [u32; 16]>(t359);
												let t363 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
												let mut t364 = [0u32; 16];
												let mut t365 = t361;
												while t365 != 0 {
													let j = t365.trailing_zeros() as usize;
													t365 &= t365 - 1;
													let t366 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t362[8 + j] as u64) << 32 | t362[j] as u64) as usize as *const u8, 0u32, x9, (t363[8 + j] as u64) << 32 | t363[j] as u64);
													let t367: u64 = t366;
													t364[j] = t367 as u32;
													t364[8 + j] = (t367 >> 32) as u32;
												}
												t360 = core::mem::transmute::<[u32; 16], R<2>>(t364);
											} else {
												t360 = ic27d7adb93d375ca(l, lid0, t328, t359, 0u32, x9, x16);
											}
											x18 = t360;
											let t368 = splat(1u32);
											let t369 = words1(t0);
											stj_u32(t328, t368, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t369[j] as usize * 200));
											let t370 = splat(x9);
											let t371 = words1(t0);
											stj_u32(t328, t370, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t371[j] as usize * 200));
											let t372 = shr64(x18, 32u64 as u32);
											let t373: R<1> = R([t372[0]]);
											let t374 = words1(t0);
											stj_u32(t328, t373, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t374[j] as usize * 200));
											let t375 = ix_on(t328, t0);
											let t376 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t375, 200);
											let t377: R<1> = R([x18[0]]);
											let t378: R<1> = R([vaddq_u32(t376[0], t377[0])]);
											let t379 = words1(t0);
											stj_u32(t328, t378, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t379[j] as usize * 200));
											live = R([vbicq_u32(live[0], t328[0])]);
										}
									}
									let t380: R<1> = R([vandq_u32(t262[0], live[0])]);
									let t381 = x9;
									x9 = x9.wrapping_add(1u32);
									t262 = R([vandq_u32(t262[0], live[0])]);
								}
							}
							let t382: R<1> = R([vandq_u32(t178[0], live[0])]);
							let t383 = x6;
							x6 = x6.wrapping_add(1u32);
							t178 = R([vandq_u32(t178[0], live[0])]);
						}
						if any(&live) {
							let t384: R<1> = R([vceqq_u32(x5[0], t128[0])]);
							let t385: R<1> = R([vandq_u32(live[0], t384[0])]);
							{
								live = R([vbicq_u32(live[0], t385[0])]);
							}
							if any(&live) {
								let t386 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t386, 80);
								let t387 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t387, 80);
								let mut t388 = live;
								loop {
									let t389: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t388 = R([vandq_u32(t388[0], t389[0])]);
									if !any(&t388) { break; }
									let t390: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t390[0], vdupq_n_s32(-1))]);
									let t391: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
									let t392: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
									let t393 = cat_w(lo(t391), lo(t392));
									let t394 = splat64(x0b as usize as u64) + t393;
									let t395 = cat_w(lo(t394), hi(t394));
									let t396 = i485640264fbfc78d(l, lid0, t388, t395, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t397 = splat(0i32 as u32);
									let t398: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t396[0]), vreinterpretq_s32_u32(t397[0]))]);
									let t399: R<1> = R([vandq_u32(t388[0], t398[0])]);
									{
										let t400 = splat(1u32);
										let t401: R<1> = R([vaddq_u32(x21[0], t400[0])]);
										x19 = R([vbslq_u32(t399[0], t401[0], x19[0])]);
									}
									let t402: R<1> = R([vbicq_u32(t388[0], t398[0])]);
									{
										x20 = R([vbslq_u32(t402[0], x21[0], x20[0])]);
									}
								}
								let t403 = words1(t0);
								stj_u32(live, t128, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t403[j] as usize * 200));
								let t404 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t405[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

/// `wv_up`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib927e19b631d6c14(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(7u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	res = R([vorrq_u32(t1[0], t3[0])]);
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9484c2bb8693485(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = i7c06605db28e5d24(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i84ae757f3a7328b8(l, lid0, live, x0);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t7 = bits(&live);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t9 = bits(&live);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t11 = bits(&live);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12 = i435eafb5f81714af(l, lid0, live, x2);
		let t13 = bits(&live);
		if t13 != 0 {
		    let j = 31 - t13.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t12)[j]);
		}
		let t14 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		let t15 = i50a5c4af9858619e(l, lid0, live, x0, t14);
		let t16 = bits(&live);
		if t16 != 0 {
		    let j = 31 - t16.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t15)[j]);
		}
		let t17 = ifffd04008e69d207(l, lid0, live, x2);
		let t18 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
		let t20 = bits(&live);
		if t20 != 0 {
		    let j = 31 - t20.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t19)[j]);
		}
		let t21 = x2 + splat64(344u64);
		let t22: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
		let t24 = bits(&live);
		if t24 != 0 {
		    let j = 31 - t24.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t23)[j]);
		}
		let t25 = x2 + splat64(348u64);
		let t26: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t27 = ldj_u32(|j| (t26[j] as *const u8) as *const u8);
		let t28 = bits(&live);
		if t28 != 0 {
		    let j = 31 - t28.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t27)[j]);
		}
		let t29 = x2 + splat64(344u64);
		let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t31 = t29 + splat64(48u64);
		let t32: [usize; 8] = core::array::from_fn(|j| t30[j].wrapping_add(48u64 as u64 as usize));
		let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
		let t34 = bits(&live);
		if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t33[8 + j] as u64) << 32 | t33[j] as u64) as u64 as usize as *const u8); }
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	let t35 = x2 + splat64(336u64);
	let t36: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38 = x2 + t37;
	let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
	let t40 = bits(&live);
	if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8); }
	let t41 = x2 + splat64(344u64);
	let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t43 = ldj_u64(|j| (t42[j] as *const u8) as *const u8);
	let t44 = x2 + t43;
	let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
	let t46 = bits(&live);
	if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t45[8 + j] as u64) << 32 | t45[j] as u64) as u64 as usize as *const u8); }
	let t47 = x2 + splat64(352u64);
	let t48: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
	let t52 = bits(&live);
	if t52 != 0 { let j = 31 - t52.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t51[8 + j] as u64) << 32 | t51[j] as u64) as u64 as usize as *const u8); }
	let t53 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t53);
	let t54 = x2 + splat64(444u64);
	let t55: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
	let t57 = bits(&live);
	if t57 != 0 {
	    let j = 31 - t57.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t56)[j]);
	}
	let mut t58 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
	if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
		let t59 = x2 + splat64(392u64);
		let t60: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t61 = ldj_u64(|j| (t60[j] as *const u8) as *const u8);
		t58 = ne64(t61, splat64(0u64));
	}
	let mut t62 = Z2;
	let t63: R<1> = R([vandq_u32(live[0], t58[0])]);
	let t64: R<1> = R([vbicq_u32(live[0], t58[0])]);
	{
		let t65 = x2 + splat64(392u64);
		let t66: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
		let t68 = x2 + t67;
		t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t68[r], t62[r])));
	}
	{
		let t69 = splat64(0u64);
		t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
	}
	let t70 = core::mem::transmute::<R<2>, [u32; 16]>(t62);
	let t71 = bits(&live);
	if t71 != 0 { let j = 31 - t71.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8); }
	let t72 = if39b3c31646052eb(l, lid0, live, x2);
	let t73 = bits(&live);
	if t73 != 0 {
	    let j = 31 - t73.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t72)[j]);
	}
	let t74: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t74 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t74 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t74);
	let t75 = x2 + splat64(432u64);
	let t76: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = bits(&live);
	if t78 != 0 {
	    let j = 31 - t78.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t77)[j]);
	}
	let t79 = x2 + splat64(436u64);
	let t80: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
	let t82 = bits(&live);
	if t82 != 0 {
	    let j = 31 - t82.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t81)[j]);
	}
	let t83 = x2 + splat64(432u64);
	let t84: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t85 = t83 + splat64(48u64);
	let t86: [usize; 8] = core::array::from_fn(|j| t84[j].wrapping_add(48u64 as u64 as usize));
	let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
	let t88 = bits(&live);
	if t88 != 0 { let j = 31 - t88.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t87[8 + j] as u64) << 32 | t87[j] as u64) as u64 as usize as *const u8); }
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib959f363e7329cc2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z1;
		let t0 = iota(x4);
		x9 = if7de10d30ee36032(l, lid0, live, x0, t0, &mut x8);
		x7_0 = R([vsubq_u32(x9[0], x0[0])]);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 8];
		let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x7_0);
		let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x7_4);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = idcc264b50ac979e0(l, lid0, live, x0, t4);
	let t5 = splat(7u32);
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x10)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	if ((x6) <= (8u32)) {
		let t9 = splat(x6);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		if any(&t12) {
			let mut t14: R<1>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z1;
				let t19 = words1(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t20 = Z1;
			t11 = R([vbslq_u32(t13[0], t20[0], t11[0])]);
		}
		x11 = t11;
		x12 = idcc264b50ac979e0(l, lid0, live, x11, t4);
		let t21: R<1> = R([vsubq_u32(x12[0], x11[0])]);
		let t22 = splat(x5);
		let t23 = idb2b372f05ad580c(l, lid0, live, t21, t22);
		let t24: R<1> = R([vaddq_u32(t23[0], x10[0])]);
		x7_0 = R([vsubq_u32(t24[0], x0[0])]);
		x7_4 = idb2b372f05ad580c(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31: R<1> = R([vaddq_u32(t30[0], x10[0])]);
		x7_0 = R([vsubq_u32(t31[0], x0[0])]);
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i20df2760bcb5ce2d(l, lid0, live);
	let mut t32 = [[0u8; 8]; 8];
	let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x7_0);
	let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x7_4);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `house_hash_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib969cad30dabc045(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = id6cb6480bc2e3961(l, lid0, live, x1, arg0, x2);
	res = idb16c44b2d552bb4(l, lid0, live, t0);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib995ceabe724d2e0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i4f52d341ecedc41c(l, lid0, live, x0, x1, x2);
	let t1 = i89cb8ce54b744ad9(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `wv_room_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9cac7c2e3f5523a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: &mut R<1>, x5: &mut R<1>) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x1, x2, 3u32);
	x6 = (x1.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x6.wrapping_shr(28u32 as u32) != 9u32;
	if !t1 {
		t1 = (x6 & 268435455u32) == 0u32;
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	let t2 = ida1ddee9d697f8f3(l, lid0, live, x1, x2, 0u32);
	x7 = iefafc038501827ae(l, lid0, live, x0, (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned(), x3);
	let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x7);
	let mut t4: bool = t3 != 9u32;
	if !t4 {
		let t5 = ic5dbd219deeb38f0(l, lid0, live, x0, x7);
		t4 = t5 == 4294967295u32;
	}
	if t4 {
		res = 0i32 != 0;
		return res;
	}
	let t6 = ic5dbd219deeb38f0(l, lid0, live, x0, x7);
	let t7 = splat(t6);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t7[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	let t8 = splat(4u32);
	let t9: R<1> = R([vaddq_u32(t8[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	let t10 = splat64(x1 as usize as u64);
	let t11 = splat(x2);
	let t12 = i5eb6b67aede8ef98(l, lid0, live, t10, t11, t9);
	let t13 = ix_on(live, t12);
	let t14 = ld_u32(x1 as *const u8, t13, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t14[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	res = 1i32 != 0;
	return res;
}

/// `po_free`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba02bbf934415744(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	x3 = t0;
	x4 = 0u32;
	x5 = ic27d4607e2807d12(l, lid0, live, x0, x1b, x1i, x2);
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x5[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		x6 = splat64(0i64 as u64);
		let t4 = ia6885a4d7e9334a9(l, lid0, t1, x0, x1b, x1i, x2, x4, &mut x6);
		let t5 = splat(6u32);
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
		{
			let t8 = splat(1u32);
			x3 = R([vbslq_u32(t7[0], t8[0], x3[0])]);
		}
		let t9: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t10 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = R([vcneq_u32(x3[0], t0[0])]);
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba4b1aab4d86ce52(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i69b7e33750a67faf(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i69b7e33750a67faf(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `wv_xknown`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba64bcb0fbfef3e6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ifc74e0efb45e3bd0(l, lid0, live, x1, x2);
	x4 = (a0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	if ((x4) == (1u32)) {
		let t0 = i2f40d1b7ade6a9fb(l, lid0, live, x0, x2);
		let t1 = splat(4294967295u32);
		res = R([vcneq_u32(t0[0], t1[0])]);
		return res;
	}
	let mut t2: bool = x4 == 2u32;
	if t2 {
		t2 = ((a0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == a1;
	}
	if t2 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = id042711a209e12bd(l, lid0, live, a0, x3);
	res = splat(if t3 { u32::MAX } else { 0 });
	return res;
}

/// `side_a`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba981afb3b278e7a(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa008ab1e0cd56f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25] = [Z1; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x7 = lda_u32(t1, live);
	x8 = x7;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x11 = R([vmulq_u32(x8[0], t2[0])]);
	let t3 = splat(x10);
	x12 = R([vaddq_u32(t3[0], x11[0])]);
	x13 = x5;
	let t4 = splat(120u32);
	x14 = R([vmulq_u32(x13[0], t4[0])]);
	x15 = R([vaddq_u32(x12[0], x14[0])]);
	let t5 = splat(40u32);
	let t6: R<1> = R([vaddq_u32(x15[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x16 = lda_u32(t8, live);
	x17 = x16;
	x18 = R([vaddq_u32(x15[0], t5[0])]);
	let t9 = splat(18446744073709551612u64 as u32);
	x19 = R([vandq_u32(x18[0], t9[0])]);
	let t10 = splat(4u32);
	x20 = R([vmulq_u32(x17[0], t10[0])]);
	x21 = R([vaddq_u32(x19[0], x20[0])]);
	x22 = x6;
	x23 = R([vmulq_u32(x22[0], t10[0])]);
	x24 = R([vaddq_u32(x21[0], x23[0])]);
	let t11: R<1> = R([x24[0]]);
	let t12 = x0 + cat_w(t11, Z1);
	x25 = lda_u32(t12, live);
	res = x25;
	return res;
}

/// `wv_outputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibae575c015d6bee0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i69f38b0511cbefe1(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ib4277bccd8f0705b(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = if33e7c1e04253656(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t39: R<1>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i5eb6b67aede8ef98(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = iec23a81d45c15c0a(l, lid0, live, arg0, x2, x13, x3, a0);
			let t49: R<2>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
				let mut t52 = [0u32; 16];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 16], R<2>>(t52);
			} else {
				t49 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<1>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = iad5df55d7c5124bd(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<2>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
					let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t68 = [0u32; 16];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t71 = i39068c41bc1483cb(l, lid0, x1, t70, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[8 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 16], R<2>>(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<1> = R([vmulq_u32(t72[0], vdupq_n_u32(176))]);
					let t74: R<1> = R([vmulhiq_u32(t72[0], vdupq_n_u32(176))]);
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = i9080601d306b17e9(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = R([x18[0]]);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = R([t78[0]]);
				let t79: R<1>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
					let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let mut t83 = [0u32; 8];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t86 = i593b73a74dc2020d(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = core::mem::transmute::<[u32; 8], R<1>>(t83);
				} else {
					t79 = i56d3038266ff5ea4(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x20, x19);
				}
				x21 = t79;
				let mut t87 = live;
				loop {
					let t88 = splat(4294967295u32);
					let t89: R<1> = R([vcneq_u32(x21[0], t88[0])]);
					t87 = R([vandq_u32(t87[0], t89[0])]);
					if !any(&t87) { break; }
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let t92 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t93 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let t94 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t95 = [0u32; 8];
						let mut t96 = t91;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t98 = i3bfd393de7558779(l, lid0, x1, t97, ((t92[8 + j] as u64) << 32 | t92[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t93[j], t94[j]);
							t95[j] = vgetq_lane_u32::<0>(t98[0]);
						}
						t90 = core::mem::transmute::<[u32; 8], R<1>>(t95);
					} else {
						let t99 = iota(0u32);
						let t100: R<1> = R([vmulq_u32(t99[0], vdupq_n_u32(176))]);
						let t101: R<1> = R([vmulhiq_u32(t99[0], vdupq_n_u32(176))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						t90 = i1e5408ada7199e7d(l, lid0, t87, x1, t104, x15, x7, x8, x9, x21);
					}
					let t105: R<1> = R([vandq_u32(t87[0], t90[0])]);
					{
						let t106 = ne64(x11, splat64(0u64));
						let t107: R<1> = R([vandq_u32(t105[0], t106[0])]);
						{
							let t108: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t109 = bits(&t107);
							if t109.count_ones() <= 2 {
								let t110 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
								let t111 = core::mem::transmute::<R<1>, [u32; 8]>(t108);
								let t112 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
								let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
								let mut t114 = t109;
								while t114 != 0 {
									let j = t114.trailing_zeros() as usize;
									t114 &= t114 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8, t111[j], 1i32, t112[j], t113[j]);
								}
							} else {
								let t115 = splat64(x7 as usize as u64);
								let t116 = iota(x8);
								let t117 = splat(1i32 as u32);
								i69f38b0511cbefe1(l, lid0, t107, t115, t116, x11, t108, t117, x17, x21);
							}
						}
						let t118 = x16;
						x16 = R([vsubq_u32(x16[0], t105[0])]);
					}
					let t119: R<1> = R([vandq_u32(t87[0], live[0])]);
					let t120: R<1>;
					let t121 = bits(&t119);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
						let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let t124 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t125 = [0u32; 8];
						let mut t126 = t121;
						while t126 != 0 {
							let j = t126.trailing_zeros() as usize;
							t126 &= t126 - 1;
							let t127: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t128 = i163593fe71dde785(l, lid0, splat(u32::MAX), t127, t122[j], t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t128[0]);
						}
						t120 = core::mem::transmute::<[u32; 8], R<1>>(t125);
					} else {
						let t129 = iota(0u32);
						let t130: R<1> = R([vmulq_u32(t129[0], vdupq_n_u32(176))]);
						let t131: R<1> = R([vmulhiq_u32(t129[0], vdupq_n_u32(176))]);
						let t132 = cat_w(lo(t130), lo(t131));
						let t133 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t132;
						let t134 = cat_w(lo(t133), hi(t133));
						t120 = if75fca6ecef52684(l, lid0, t119, t134, x20, x19, x21);
					}
					x21 = t120;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t135: R<2>;
					let t136 = bits(&live);
					if t136.count_ones() <= 2 {
						let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t138 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t139 = [0u32; 16];
						let mut t140 = t136;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t142 = i39068c41bc1483cb(l, lid0, x1, t141, ((t137[8 + j] as u64) << 32 | t137[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t138[j]);
							t139[j] = vgetq_lane_u32::<0>(t142[0]);
							t139[8 + j] = vgetq_lane_u32::<0>(t142[1]);
						}
						t135 = core::mem::transmute::<[u32; 16], R<2>>(t139);
					} else {
						let t143 = iota(0u32);
						let t144: R<1> = R([vmulq_u32(t143[0], vdupq_n_u32(176))]);
						let t145: R<1> = R([vmulhiq_u32(t143[0], vdupq_n_u32(176))]);
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t135 = i9080601d306b17e9(l, lid0, live, x1, t148, x15, x7, x8, x9);
					}
					x23 = t135;
					x24 = R([x23[0]]);
					let t149 = shr64(x23, 32u64 as u32);
					x25 = R([t149[0]]);
					let t150: R<1>;
					let t151 = bits(&live);
					if t151.count_ones() <= 2 {
						let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let mut t154 = [0u32; 8];
						let mut t155 = t151;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t157 = i593b73a74dc2020d(l, lid0, splat(u32::MAX), t156, t152[j], t153[j]);
							t154[j] = vgetq_lane_u32::<0>(t157[0]);
						}
						t150 = core::mem::transmute::<[u32; 8], R<1>>(t154);
					} else {
						t150 = i56d3038266ff5ea4(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x25, x24);
					}
					x26 = t150;
					let mut t158 = live;
					let mut t159 = Z1;
					loop {
						let t160 = splat(4294967295u32);
						let t161: R<1> = R([vcneq_u32(x26[0], t160[0])]);
						t158 = R([vandq_u32(vbicq_u32(t158[0], t159[0]), t161[0])]);
						if !any(&t158) { break; }
						let t162: R<1>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let t164 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
							let t165 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let t166 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let mut t167 = [0u32; 8];
							let mut t168 = t163;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t170 = i3bfd393de7558779(l, lid0, x1, t169, ((t164[8 + j] as u64) << 32 | t164[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t165[j], t166[j]);
								t167[j] = vgetq_lane_u32::<0>(t170[0]);
							}
							t162 = core::mem::transmute::<[u32; 8], R<1>>(t167);
						} else {
							let t171 = iota(0u32);
							let t172: R<1> = R([vmulq_u32(t171[0], vdupq_n_u32(176))]);
							let t173: R<1> = R([vmulhiq_u32(t171[0], vdupq_n_u32(176))]);
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t162 = i1e5408ada7199e7d(l, lid0, t158, x1, t176, x15, x7, x8, x9, x26);
						}
						let t177: R<1> = R([vandq_u32(t158[0], t162[0])]);
						if any(&t177) {
							let t178 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t177[0], t178[0], x22[0])]);
							t159 = R([vorrq_u32(t159[0], t177[0])]);
						}
						let t179: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t159[0])]);
						let t180: R<1>;
						let t181 = bits(&t179);
						if t181.count_ones() <= 2 {
							let t182 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
							let t183 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
							let t184 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let mut t185 = [0u32; 8];
							let mut t186 = t181;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t188 = i163593fe71dde785(l, lid0, splat(u32::MAX), t187, t182[j], t183[j], t184[j]);
								t185[j] = vgetq_lane_u32::<0>(t188[0]);
							}
							t180 = core::mem::transmute::<[u32; 8], R<1>>(t185);
						} else {
							let t189 = iota(0u32);
							let t190: R<1> = R([vmulq_u32(t189[0], vdupq_n_u32(176))]);
							let t191: R<1> = R([vmulhiq_u32(t189[0], vdupq_n_u32(176))]);
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							t180 = if75fca6ecef52684(l, lid0, t179, t194, x25, x24, x26);
						}
						x26 = t180;
					}
					let t195: R<1>;
					let t196 = bits(&live);
					if t196.count_ones() <= 2 {
						let t197 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t198 = [0u32; 8];
						let mut t199 = t196;
						while t199 != 0 {
							let j = t199.trailing_zeros() as usize;
							t199 &= t199 - 1;
							let t200 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t197[j]);
							t198[j] = if t200 { u32::MAX } else { 0 };
						}
						t195 = core::mem::transmute::<[u32; 8], R<1>>(t198);
					} else {
						let t201 = splat64(x1 as usize as u64);
						t195 = i9b718872bf565273(l, lid0, live, t201, x9);
					}
					let t202: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t203: R<1> = R([vshrq_n_u32::<31>(t195[0])]);
					let t204: R<1> = R([vcneq_u32(t202[0], t203[0])]);
					let mut t205 = Z1;
					let t206: R<1> = R([vandq_u32(live[0], t204[0])]);
					let t207: R<1> = R([vbicq_u32(live[0], t204[0])]);
					{
						let t208 = splat(1u32);
						t205 = R([vbslq_u32(t206[0], t208[0], t205[0])]);
					}
					{
						t205 = R([vbslq_u32(t207[0], t32[0], t205[0])]);
					}
					x16 = t205;
				} else {
					let t209: R<1>;
					let t210 = bits(&live);
					if t210.count_ones() <= 2 {
						let t211 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
						let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t213 = [0u32; 8];
						let mut t214 = t210;
						while t214 != 0 {
							let j = t214.trailing_zeros() as usize;
							t214 &= t214 - 1;
							let t215: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t216 = i664ae0480f43a1ec(l, lid0, x1, t215, ((t211[8 + j] as u64) << 32 | t211[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t212[j]);
							t213[j] = vgetq_lane_u32::<0>(t216[0]);
						}
						t209 = core::mem::transmute::<[u32; 8], R<1>>(t213);
					} else {
						let t217 = iota(0u32);
						let t218: R<1> = R([vmulq_u32(t217[0], vdupq_n_u32(176))]);
						let t219: R<1> = R([vmulhiq_u32(t217[0], vdupq_n_u32(176))]);
						let t220 = cat_w(lo(t218), lo(t219));
						let t221 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t220;
						let t222 = cat_w(lo(t221), hi(t221));
						t209 = ie9bfd8495a86190c(l, lid0, live, x1, t222, x15, x7, x8, x9);
					}
					let mut t223 = Z1;
					let t224: R<1> = R([vandq_u32(live[0], t209[0])]);
					let t225: R<1> = R([vbicq_u32(live[0], t209[0])]);
					{
						let t226 = splat(1u32);
						t223 = R([vbslq_u32(t224[0], t226[0], t223[0])]);
					}
					{
						t223 = R([vbslq_u32(t225[0], t32[0], t223[0])]);
					}
					x16 = t223;
				}
				let t227 = splat(1u32);
				let t228: R<1> = R([vceqq_u32(x16[0], t227[0])]);
				let t229 = ne64(x11, splat64(0u64));
				let t230: R<1> = R([vandq_u32(t228[0], t229[0])]);
				let t231: R<1> = R([vandq_u32(live[0], t230[0])]);
				{
					let t232 = bits(&t231);
					if t232.count_ones() <= 2 {
						let t233 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t234 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t235 = t232;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t233[8 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t236 = splat64(x7 as usize as u64);
						let t237 = iota(x8);
						let t238 = splat(1i32 as u32);
						let t239 = splat(4294967295u32);
						i69f38b0511cbefe1(l, lid0, t231, t236, t237, x11, x12, t238, t239, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `kill_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaf11408bb982f28(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t14 = id6c3322b79c14b0c(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t22: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t23 = splat(1u32);
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			let t24 = Z1;
			t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
		}
		let t25: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		x5 = R([vbslq_u32(t9[0], t25[0], x5[0])]);
		let t26: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t27 = splat(1u32);
		let t28: R<1> = R([vaddq_u32(x6[0], t27[0])]);
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `ord_a0`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb116806632ad0f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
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

/// `wave_gate_lowest_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb1353e84546f949(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let mut t0: bool = (x6.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		t0 = (x6.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x6.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	}
	x7 = t1;
	let mut t2: bool = (x2 as *const u32).read_unaligned() == 4u32;
	if t2 {
		t2 = x7;
	}
	let t3: u32;
	if t2 {
		t3 = i95883d5f5c3defea(l, lid0, live, x6);
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `ic_runs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3056cac68f2731(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(56u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	res = x0 + cat_w(t2, Z1);
	return res;
}

/// `n_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb398414e703c345(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `rec_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb7674d75d83d8a0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 192);
	let t3 = splat(2u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 192);
	let t8: R<1> = R([vmulq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(64u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbaf9df67f54aac7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i48a411dc0a9644e7(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ib8c1577fa9db923f(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
		let t12 = splat(2u32);
		let t13: R<1> = R([vcltq_u32(t11[0], t12[0])]);
		t10 = R([vbslq_u32(t9[0], t13[0], t10[0])]);
	}
	let t14: R<1> = R([vbicq_u32(live[0], t10[0])]);
	let mut t15: R<1> = t10;
	if any(&t14) {
		let t16: R<1> = R([x3_8[0]]);
		let t17 = x3_0 + cat_w(t16, Z1);
		let t18 = lda_u8(t17, t14);
		let t19 = splat(34i32 as u32);
		let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
		t15 = R([vbslq_u32(t14[0], t20[0], t15[0])]);
	}
	let t21: R<1> = R([vbicq_u32(live[0], t15[0])]);
	let mut t22: R<1> = t15;
	if any(&t21) {
		let t23 = splat(1u32);
		let t24: R<1> = R([vsubq_u32(x3_12[0], t23[0])]);
		let t25: R<1> = R([t24[0]]);
		let t26 = x3_0 + cat_w(t25, Z1);
		let t27 = lda_u8(t26, t21);
		let t28 = splat(34i32 as u32);
		let t29: R<1> = R([vcneq_u32(t27[0], t28[0])]);
		t22 = R([vbslq_u32(t21[0], t29[0], t22[0])]);
	}
	let t30: R<1> = R([vandq_u32(live[0], t22[0])]);
	{
		let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t30[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], t30[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t32 = addrs_w(x4_0, live);
		let t33 = Z1;
		x4_8 = t33;
		x4_12 = t33;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t34 = addrs_w(x4_0, live);
		let t35 = splat(1u32);
		x4_8 = R([vaddq_u32(x3_8[0], t35[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t35[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t36 = x2 + splat64(8u64);
		sta_u32(t36, live, x4_8);
		let t37 = x2 + splat64(12u64);
		sta_u32(t37, live, x4_12);
		let t38 = x2 + splat64(16u64);
		let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
		let t40 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t40[j] != 0 { ((((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t41 = x2 + splat64(17u64);
		let t42 = splat(x4_17 as u32);
		sta_u8(t41, live, t42);
		let t43 = x2 + splat64(18u64);
		let t44 = splat(x4_18 as u32);
		sta_u16(t43, live, t44);
		let t45 = x2 + splat64(20u64);
		let t46 = splat(x4_20);
		sta_u32(t45, live, t46);
		let mut t47 = [[0u8; 24]; 8];
		let t48 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		for j in 0..8 { (t47[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8); (t47[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t49[j]); (t47[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t50[j]); (t47[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t47[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t47[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t47[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t51: R<1>;
		let t52 = bits(&live);
		if t52.count_ones() <= 2 {
			let mut t53 = [0u32; 8];
			let mut t54 = t52;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t56 = i72aa38478b55d311(l, lid0, splat(u32::MAX), t55);
				t53[j] = vgetq_lane_u32::<0>(t56[0]);
			}
			t51 = core::mem::transmute::<[u32; 8], R<1>>(t53);
		} else {
			t51 = i31162753cfad07ba(l, lid0, live, t47.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t51[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbca1f04f095aa2a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5c6150a3302bb63d(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = splat(if a0 != 0u32 { u32::MAX } else { 0 });
		t3 = R([vbslq_u32(t2[0], t4[0], t3[0])]);
	}
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t6: R<1> = t3;
	if any(&t5) {
		let t7 = splat(a1.wrapping_mul(8u32));
		let t8: R<1> = R([vaddq_u32(t7[0], x3[0])]);
		let t9: R<1>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(t8);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = i34384edc517d1117(l, lid0, t5, x0, t8);
		}
		t6 = R([vbslq_u32(t5[0], t9[0], t6[0])]);
	}
	let mut t16 = Z1;
	let t17: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t6[0])]);
	{
		t16 = R([vbslq_u32(t17[0], x3[0], t16[0])]);
	}
	{
		t16 = R([vbslq_u32(t18[0], t0[0], t16[0])]);
	}
	res = t16;
	return res;
}

/// `wv_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbcd1180d8ec44c9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (((x0.wrapping_add(((x5) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
		t0 = i2028f1917c0e5893(l, lid0, live, x0, x1, x2, x3, x4, (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t1 = idc02e0ed499a2234(l, lid0, live, x0, x5);
		t0 = splat64(t1 as u64);
	}
	res = t0;
	return res;
}

/// `k0_pass_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbdad6aa4e720447(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 296]; 8];
	let mut x15 = [[0u8; 152]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x16] = [Z1; 4];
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
		let t11 = splat(4294967295u32);
		x13 = t11;
		let t12 = x11.as_mut_ptr() as *const u8;
		x14 = i68fe4b3ff47500fa(l, lid0, live, arg0, arg1, arg2, t0, t12, 0u32, &mut x12);
		let t13 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t13[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
		let t14 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t14[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t15 = Z1;
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 152));
		let t18 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t19 = words1(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t19[j] as usize * 152));
		let t20 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t20[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
		let t21 = splat64(0u64);
		let t22 = words1(t16);
		stj_u64(live, t21, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t22[j] as usize * 152));
		let t23 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t24 = words1(t16);
		stj_u8(live, t23, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t24[j] as usize * 152));
		let t25 = splat(0i32 as u32);
		let t26 = words1(t16);
		stj_u32(live, t25, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t26[j] as usize * 152));
		let t27 = x11.as_mut_ptr() as *const u8;
		let t28 = x15.as_mut_ptr() as *const u8;
		x16 = i207b6fb32fe1770b(l, lid0, live, t27, 0u32, t28, 0u32, x14, &mut x13);
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x20 = iedeb8262966b3b5c(l, lid0, live, x18);
		x21 = 0u32;
		loop {
			if !(x21 < 9u32) { break; }
			let t29 = ix_on(live, t16);
			let t30 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x21 as u64).wrapping_mul(4u64) as usize) as *const u8, t29, 152);
			let t31 = i794954fa85863b28(l, lid0, live, x20);
			let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(x21).wrapping_mul(4u32).wrapping_add(t31)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
			let t33 = words1(t32);
			stj_u32(live, t30, |j| (x17 as *mut u8).add(t33[j] as usize * 1));
			let t34 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t35: R<1> = R([vcneq_u32(x16[0], t11[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			let t37: R<1>;
			let t38 = bits(&t36);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i794954fa85863b28(l, lid0, splat(u32::MAX), x20);
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				let t42 = i794954fa85863b28(l, lid0, t36, x20);
				t37 = splat(t42);
			}
			let t43: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
			let t44: R<1> = R([vaddq_u32(t37[0], t43[0])]);
			let t45 = words1(t44);
			stj_u32(t36, t11, |j| (x17 as *mut u8).add(t45[j] as usize * 1));
		}
	}
}

/// `sk_vlen`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbee39a3eaa4acd2(l: &Launch, lid0: u32, k: R<1>, mut x0: R<2>) -> R<1> {
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut x0_j: u64 = (t3[8 + j] as u64) << 32 | t3[j] as u64;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words2(x0);
				t6[j] = x0_j as u32;
				t6[8 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs2(t6);
				let mut t7 = words1(x1);
				t7[j] = x1_j as u32;
				x1 = regs1(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `probe_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbf8b7bab701af3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(8usize) as *const *const u8).read_unaligned()) == (((0u64) as u64 as usize as *const u8))) {
		let t0: i64;
		if ((x1) == (0u32)) {
			t0 = (x0.wrapping_add(96usize) as *const i64).read_unaligned();
		} else {
			t0 = (x0.wrapping_add(104usize) as *const i64).read_unaligned();
		}
		res = t0;
		return res;
	}
	if (((x0.wrapping_add(132usize) as *const u32).read_unaligned()) != (4294967295u32)) {
		res = ((x0.wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
		return res;
	}
	let t1: u32 = ((x0.wrapping_add(120usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	res = i4f183bad7316eb74(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), (x0.wrapping_add(128usize) as *const u32).read_unaligned(), t1);
	return res;
}

/// `sk_page_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc27f6f1b4d57d64(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<2> = t0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z1;
		let t7 = words1(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z1);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z2;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], x2_w[r], t9[r])));
		}
		{
			t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], x4[r], t9[r])));
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z1;
			let t24 = words1(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<1> = R([x2_w[0]]);
			let t26: R<1> = R([vsubq_u32(t23[0], t25[0])]);
			let t27 = words1(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z1;
			let t31 = words1(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z1;
			let t33: R<1> = R([vceqq_u32(t30[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `pcol_whole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc37e8830cd374b5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i64e9bf741cfb7e87(l, lid0, live, t1, x1);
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
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t10 = i64e9bf741cfb7e87(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `packed_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc739953c5838145(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = ibc37e8830cd374b5(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i3fc027e268e943d9(l, lid0, live, x0, t4);
	x4 = ibc37e8830cd374b5(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = i64e9bf741cfb7e87(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = i64e9bf741cfb7e87(l, lid0, live, t14, x1);
	let t17: R<1> = R([x6[0]]);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<1> = R([x6[0]]);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<1> = R([x6[0]]);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

