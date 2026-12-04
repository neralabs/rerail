//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i893faceacc7f9a27(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x26: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ic_run_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8975444dc3212fe9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(12u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(16u64);
	let t2 = lda_u32(t1, live);
	let t3: R<1> = R([vcgeq_u32(x1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic222c997abfacc75(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = i2e9b44fd035b876b(l, lid0, t5, x0);
		}
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t13: R<2>;
		let t14 = bits(&t6);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8);
				let t19: u64 = t18 as usize as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			t13 = ibb3056cac68f2731(l, lid0, t6, x0);
		}
		let t20: R<1> = R([x1[0]]);
		let t21: R<1> = R([x2[0]]);
		let t22 = cat_w(t20, Z1) * cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t26 = [0u32; 16];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t25[j]);
				let t29: u64 = t28;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 16], R<2>>(t26);
		} else {
			t23 = i5ea57dfc800e1234(l, lid0, t6, x2);
		}
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t22);
			let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
			let mut t35 = [0u32; 16];
			let mut t36 = t31;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, (t33[8 + j] as u64) << 32 | t33[j] as u64, (t34[8 + j] as u64) << 32 | t34[j] as u64);
				let t38: u64 = t37;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 16], R<2>>(t35);
		} else {
			t30 = i800022d4b7c7e079(l, lid0, t6, t13, t22, t23);
		}
		let t39: R<1> = R([t30[0]]);
		t4 = R([vbslq_u32(t6[0], t39[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89cb8ce54b744ad9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i190e9ae4ce8c7bf1(l, lid0, live, x0, x1, 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `cache_open_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89f023a06e8963f2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u64 = 0;
	let mut x13: bool = false;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = (arg2 as *const u64).read_unaligned();
		let mut t11: bool = (x11.wrapping_add(336usize) as *const u64).read_unaligned() == 0u64;
		if t11 {
			t11 = (x11.wrapping_add(328usize) as *const u64).read_unaligned() == x12;
		}
		x13 = t11;
		(x11.wrapping_add(320usize) as *mut u64).write_unaligned(64u64);
		let t12: u32;
		if x13 {
			t12 = 1u32;
		} else {
			t12 = 0u32;
		}
		(x11.wrapping_add(344usize) as *mut u64).write_unaligned(t12 as u64);
		if !(x13) {
			(x11.wrapping_add(352usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(360usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
		}
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(1u64);
	}
}

/// `delta_wide_grid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5db54fa690bdfb(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a736af0189a1ff8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_stats_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aa58e6b37985b56(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibdd5359f609cf162(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibdd5359f609cf162(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aaa473b7933782c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7f11222f6092c9ac(l, lid0, live, x0, x1, x2);
	let t1 = i0b6c449cdedff4b9(l, lid0, live, x0, t0);
	res = ic3ca8016af313954(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8acf57bc1134448a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = i590e6daa4d10d7b8(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(336u32);
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([t9[0]]);
	let t11 = t1 + cat_w(t10, Z1);
	res = lda_u32(t11, live);
	return res;
}

/// `wv_chain_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b008846a4031683(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(488u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = x0 + cat_w(t5, Z1);
	res = lda_u32(t6, live);
	return res;
}

/// `own_print`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b38224802cf6ea6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = ia76361ed1946403f(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x4[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = R([t10[0]]);
	return res;
}

/// `sk_group_add_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b3cbf70a764cdb3(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x11 = Z1;
	let [mut x10, mut x13] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x6 = i089732c819d78a5d(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x6) { break; }
		x8 = x3.wrapping_add(x7);
		x9 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x8);
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t0[0], t1[0])]);
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(t2[0])]);
		if any(&t2) {
			let t5 = splat(x2);
			let t6 = i0319e7a4dc5add49(l, lid0, t2, x1, t0, t5);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t6[r], t3[r])));
		}
		{
			let t7 = splat64(0i64 as u64);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t3[r])));
		}
		x10 = t3;
		let mut t8 = splat(if x9 == 3u32 { u32::MAX } else { 0 });
		if !(((x9) == (3u32))) {
			let mut t9 = splat(if x9 == 1u32 { u32::MAX } else { 0 });
			if (((x9) == (1u32))) {
				let t10 = splat(x6);
				let t11: R<1> = R([vcgeq_u32(t0[0], t10[0])]);
				let t12: R<1> = R([vmvnq_u32(t11[0])]);
				let mut t13: R<1> = t11;
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
						let mut t17 = [0u32; 8];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						t14 = ifc23fee657993e91(l, lid0, t12, x0, x10);
					}
					let t20 = splat(4294967295u32);
					let t21: R<1> = R([vcneq_u32(t14[0], t20[0])]);
					t13 = R([vbslq_u32(t12[0], t21[0], t13[0])]);
				}
				t9 = t13;
			}
			t8 = t9;
		}
		x11 = t8;
		let mut t22 = Z1;
		let t23: R<1> = R([vmvnq_u32(x11[0])]);
		{
			let t24 = splat(1u32);
			t22 = R([vbslq_u32(x11[0], t24[0], t22[0])]);
		}
		{
			let t25 = Z1;
			t22 = R([vbslq_u32(t23[0], t25[0], t22[0])]);
		}
		let t26 = i6bb0a54df7032608(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30: R<1> = R([vcltq_u32(t0[0], t29[0])]);
			let mut t31 = Z2;
			let t32: R<1> = R([vmvnq_u32(t30[0])]);
			if any(&t30) {
				let t33 = i20aac5d7a28eb9b8(l, lid0, t30, x0, x10);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t33[r], t31[r])));
			}
			{
				let t34 = splat64(0u64);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t34[r], t31[r])));
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36: R<1> = R([vandq_u32(x13[0], t35[0])]);
			x14 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<1> = R([t37[0]]);
			x15 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
			let t39 = eq64(x13, splat64(1u64));
			let mut t40 = Z1;
			let t41: R<1> = R([vmvnq_u32(t39[0])]);
			{
				let t42 = splat(1u32);
				t40 = R([vbslq_u32(t39[0], t42[0], t40[0])]);
			}
			{
				let t43 = Z1;
				t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
			}
			x16 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 7))) {
			} else {
				let t44 = iota(x3);
				let t45 = Z1;
				let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
				{
					let t48: u32;
					if (((x6).wrapping_sub(x7)) < (x4)) {
						t48 = x6.wrapping_sub(x7);
					} else {
						t48 = x4;
					}
					if any(&t47) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t48 as u64)); }
					if ((x9) == (1u32)) {
						if any(&t47) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x14 as u64).wrapping_add((x15 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t47) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x16 as u64)); }
					}
				}
			}
		} else {
			let t49 = iota(x3);
			let t50 = Z1;
			let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
			if any(&t51) {
				let t52: u32;
				if (((x6).wrapping_sub(x7)) < (x4)) {
					t52 = x6;
				} else {
					t52 = x7.wrapping_add(x4);
				}
				i6ca50d3a2ebc4717(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b9f583bcaa74dcc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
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
					let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic3cbac88e427dff6(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
				} else {
					t35 = id60255e2188474b2(l, lid0, t31, x0, t34, x1);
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

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8befe95a94bef25a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `live_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c22d796d15d4f22(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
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
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 48);
		let t6 = i8606449c724b172b(l, lid0, t0, t5, x3);
		x5 = i35014abff3753d9e(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		let mut t9: R<1> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 48);
			let t12 = i528d0ba5eb22eeb9(l, lid0, t8, t11, x1, x5);
			t9 = R([vbslq_u32(t8[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			res = R([vbslq_u32(t13[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c2e34f872a36041(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i0d692dfd4793cfb8(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `ic_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c3f977d400ef2df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = x1.wrapping_shr(6u64 as u32) as u32;
	x4 = (x1 & 63u64) as u32;
	x5 = (x0.wrapping_add((8u32.wrapping_mul(x3) as u64) as usize) as *const u64).read_unaligned();
	x6 = (x0.wrapping_add((8u32.wrapping_mul(x3).wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	res = (x5.wrapping_shr((x4 as u64) as u32) | x6.wrapping_shl(1u64 as u32).wrapping_shl((63u32.wrapping_sub(x4) as u64) as u32)) & x2;
	return res;
}

/// `k0_shape`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c5a9ee0ece29fd0(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 33], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z1; 11];
	let [mut x8, mut x11, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	x4 = t0;
	x5 = *((*x0)[31].as_mut_ptr().add(1 * 1) as *mut R<1>);
	let mut t1 = live;
	let mut t2 = Z1;
	loop {
		let t3 = Z1;
		let t4: R<1> = R([vcgtq_u32(x5[0], t3[0])]);
		t1 = R([vandq_u32(vbicq_u32(t1[0], t2[0]), t4[0])]);
		if !any(&t1) { break; }
		let mut t5 = Z1;
		let t6: R<1>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(*((*x0)[31].as_mut_ptr().add(0 * 1) as *mut R<1>));
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), t8[j]);
				t9[j] = t11;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			t6 = icb646d0194fb55bd(l, lid0, t1, *((*x0)[31].as_mut_ptr().add(0 * 1) as *mut R<1>));
		}
		let t12: R<1>;
		let t13 = bits(&t1);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[30]);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(*((*x0)[31].as_mut_ptr().add(0 * 1) as *mut R<1>));
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = iec67ed22902865fc(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i26f7846fd6355819(l, lid0, t1, (*x0)[30], *((*x0)[31].as_mut_ptr().add(0 * 1) as *mut R<1>));
		}
		let t19 = splat(36u32);
		let t20: R<1> = R([vmulq_u32(t19[0], t12[0])]);
		let t21: R<1> = R([vaddq_u32(t6[0], t20[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vsubq_u32(x5[0], t22[0])]);
		let t24 = splat(2u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], t3[0])]);
		let t27 = splat(4u32);
		let t28: R<1> = R([vmulq_u32(t27[0], t26[0])]);
		let t29: R<1> = R([vaddq_u32(t21[0], t28[0])]);
		let t30: R<1> = R([t29[0]]);
		let t31 = (*x0)[30] + cat_w(t30, Z1);
		let t32 = lda_u32(t31, t1);
		let t33: R<1> = R([vcneq_u32(t32[0], (*((*x0)[32].as_mut_ptr().add(0 * 1) as *mut R<1>)).0[0])]);
		let t34: R<1> = R([vandq_u32(t1[0], t33[0])]);
		if any(&t34) {
			t2 = R([vorrq_u32(t2[0], t34[0])]);
		}
		let t35: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t1[0], live[0]), t2[0]), t5[0])]);
		if any(&t35) {
			let t36: R<1>;
			let t37 = bits(&t35);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<1>, [u32; 8]>(*((*x0)[31].as_mut_ptr().add(0 * 1) as *mut R<1>));
				let mut t39 = [0u32; 8];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), t38[j]);
					t39[j] = t41;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				t36 = icb646d0194fb55bd(l, lid0, t35, *((*x0)[31].as_mut_ptr().add(0 * 1) as *mut R<1>));
			}
			let t42: R<1>;
			let t43 = bits(&t35);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[30]);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(*((*x0)[31].as_mut_ptr().add(0 * 1) as *mut R<1>));
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = iec67ed22902865fc(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = t48;
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t46);
			} else {
				t42 = i26f7846fd6355819(l, lid0, t35, (*x0)[30], *((*x0)[31].as_mut_ptr().add(0 * 1) as *mut R<1>));
			}
			let t49: R<1> = R([vmulq_u32(t19[0], t42[0])]);
			let t50: R<1> = R([vaddq_u32(t36[0], t49[0])]);
			let t51: R<1> = R([vsubq_u32(x5[0], t22[0])]);
			let t52: R<1> = R([vmulq_u32(t24[0], t51[0])]);
			let t53: R<1> = R([vaddq_u32(t52[0], t22[0])]);
			let t54: R<1> = R([vmulq_u32(t27[0], t53[0])]);
			let t55: R<1> = R([vaddq_u32(t50[0], t54[0])]);
			let t56: R<1> = R([t55[0]]);
			let t57 = (*x0)[30] + cat_w(t56, Z1);
			x6 = lda_u32(t57, t35);
			let t58 = iab73f01d51c713e0(l, lid0, t35, &mut (*x0), x6);
			let t59: R<1> = R([vandq_u32(t35[0], t58[0])]);
			if any(&t59) {
				t5 = R([vorrq_u32(t5[0], t59[0])]);
			}
			let t60: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t35[0], live[0]), t2[0]), t5[0])]);
			if any(&t60) {
				let t61 = i669f04acb94da896(l, lid0, t60, &mut (*x0), x6);
				let t62 = splat(21u32);
				let t63: R<1> = R([vceqq_u32(t61[0], t62[0])]);
				let t64: R<1> = R([vandq_u32(t60[0], t63[0])]);
				{
					x4 = R([vbslq_u32(t64[0], x6[0], x4[0])]);
				}
				t2 = R([vorrq_u32(t2[0], t60[0])]);
			}
		}
		let t65: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t2[0])]);
		let t66 = x5;
		x5 = R([vaddq_u32(x5[0], t65[0])]);
	}
	let t67: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let mut t68 = Z1;
	let t69: R<1> = R([vandq_u32(live[0], t67[0])]);
	let t70: R<1> = R([vbicq_u32(live[0], t67[0])]);
	{
		t68 = R([vbslq_u32(t69[0], t0[0], t68[0])]);
	}
	if any(&t70) {
		let t71 = i9f797cea92644976(l, lid0, t70, &mut (*x0), x4, 26u32);
		t68 = R([vbslq_u32(t70[0], t71[0], t68[0])]);
	}
	x7 = t68;
	let t72: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let t73: R<1> = R([vandq_u32(live[0], t72[0])]);
	if any(&t73) {
		let mut t74 = t73;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t74[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t75 = splat(14u32);
			res = R([vbslq_u32(t74[0], t75[0], res[0])]);
			live = R([vbicq_u32(live[0], t74[0])]);
			t74 = R([vandq_u32(t74[0], live[0])]);
			if any(&t74) {
				let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t74 = R([vandq_u32(t74[0], t76[0])]);
			}
			if !any(&t74) { break; }
		}
	}
	if any(&live) {
		let mut t77 = live;
		loop {
			x9 = i7ce6f1d176b62d29(l, lid0, t77, &mut (*x0), x7, &mut x8, &mut (*x3));
			let t78: R<1> = R([vcneq_u32(x9[0], t0[0])]);
			let t79: R<1> = R([vandq_u32(t77[0], t78[0])]);
			{
				res = R([vbslq_u32(t79[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t79[0])]);
			}
			t77 = R([vandq_u32(t77[0], live[0])]);
			if any(&t77) {
				let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t77 = R([vandq_u32(t77[0], t80[0])]);
			}
			if !any(&t77) { break; }
		}
		if any(&live) {
			let t81 = Z1;
			x10 = t81;
			let t82 = splat64(0i64 as u64);
			x11 = t82;
			x12 = t82;
			x13 = i3eff6594ab63cbce(l, lid0, live, &mut (*x0), x2);
			let mut t83 = live;
			loop {
				let t84: R<1> = R([vcneq_u32(x13[0], t0[0])]);
				t83 = R([vandq_u32(t83[0], t84[0])]);
				if !any(&t83) { break; }
				let mut t85 = Z1;
				let t86 = i0a2c2468abb4b152(l, lid0, t83, &mut (*x0), x13);
				let t87: R<1> = R([vmvnq_u32(t86[0])]);
				let t88: R<1> = R([vbicq_u32(t83[0], t87[0])]);
				let mut t89: R<1> = t87;
				if any(&t88) {
					let t90 = ia557fa8d75eee338(l, lid0, t88, &mut (*x0), x13);
					let t91 = splat(12u32);
					let t92: R<1> = R([vcneq_u32(t90[0], t91[0])]);
					t89 = R([vbslq_u32(t88[0], t92[0], t89[0])]);
				}
				let t93: R<1> = R([vandq_u32(t83[0], t89[0])]);
				if any(&t93) {
					t85 = R([vorrq_u32(t85[0], t93[0])]);
				}
				let t94: R<1> = R([vbicq_u32(vandq_u32(t83[0], live[0]), t85[0])]);
				if any(&t94) {
					let t95 = i669f04acb94da896(l, lid0, t94, &mut (*x0), x13);
					let t96 = splat(41u32);
					let t97: R<1> = R([vcneq_u32(t95[0], t96[0])]);
					let t98: R<1> = R([vandq_u32(t94[0], t97[0])]);
					if any(&t98) {
						let mut t99 = t98;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
							let t100 = splat(15u32);
							res = R([vbslq_u32(t99[0], t100[0], res[0])]);
							live = R([vbicq_u32(live[0], t99[0])]);
							t99 = R([vandq_u32(t99[0], live[0])]);
							if any(&t99) {
								let t101 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t99 = R([vandq_u32(t99[0], t101[0])]);
							}
							if !any(&t99) { break; }
						}
					}
					let t102: R<1> = R([vbicq_u32(vandq_u32(t94[0], live[0]), t85[0])]);
					if any(&t102) {
						let t103: R<1> = R([vceqq_u32(x10[0], t81[0])]);
						let t104: R<1> = R([vandq_u32(t102[0], t103[0])]);
						{
							let t105 = iccf17c9bdb4e6df7(l, lid0, t104, &mut (*x0), x13);
							x11 = R(core::array::from_fn(|r| vbslq_u32(t104[0], t105[r], x11[r])));
						}
						let t106 = splat(1u32);
						let t107: R<1> = R([vceqq_u32(x10[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t102[0], t107[0])]);
						{
							let t109 = iccf17c9bdb4e6df7(l, lid0, t108, &mut (*x0), x13);
							x12 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t109[r], x12[r])));
						}
						let t110 = x10;
						x10 = R([vsubq_u32(x10[0], t102[0])]);
					}
				}
				let t111: R<1> = R([vandq_u32(t83[0], live[0])]);
				let t112 = ice4a2193a5c4cc44(l, lid0, t111, &mut (*x0), x2, x13);
				x13 = R([vbslq_u32(t111[0], t112[0], x13[0])]);
				t83 = R([vandq_u32(t83[0], live[0])]);
			}
			if any(&live) {
				let t113 = eq64(x12, (*x0)[28]);
				let t114 = ne64((*x0)[28], splat64(0i64 as u64));
				let t115: R<1> = R([vandq_u32(t113[0], t114[0])]);
				let t116 = splat(3u32);
				let t117: R<1> = R([vceqq_u32(x10[0], t116[0])]);
				x14 = R([vandq_u32(t115[0], t117[0])]);
				let t118 = eq64(x12, (*x0)[29]);
				let t119 = ne64((*x0)[29], splat64(0i64 as u64));
				x15 = R([vandq_u32(t118[0], t119[0])]);
				let t120: R<1> = R([vcltq_u32(x10[0], t116[0])]);
				let t121: R<1> = R([vorrq_u32(x14[0], x15[0])]);
				let t122: R<1> = R([vmvnq_u32(t121[0])]);
				let t123: R<1> = R([vorrq_u32(t120[0], t122[0])]);
				let t124: R<1> = R([vandq_u32(live[0], t123[0])]);
				if any(&t124) {
					let mut t125 = t124;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t125[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t126 = splat(15u32);
						res = R([vbslq_u32(t125[0], t126[0], res[0])]);
						live = R([vbicq_u32(live[0], t125[0])]);
						t125 = R([vandq_u32(t125[0], live[0])]);
						if any(&t125) {
							let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t125 = R([vandq_u32(t125[0], t127[0])]);
						}
						if !any(&t125) { break; }
					}
				}
				if any(&live) {
					x16 = R([vbslq_u32(live[0], t81[0], x16[0])]);
					let t128 = i3eff6594ab63cbce(l, lid0, live, &mut (*x0), x2);
					x17 = R([vbslq_u32(live[0], t128[0], x17[0])]);
					let mut t129 = live;
					loop {
						let t130: R<1> = R([vcneq_u32(x17[0], t0[0])]);
						t129 = R([vandq_u32(t129[0], t130[0])]);
						if !any(&t129) { break; }
						let mut t131 = Z1;
						let t132 = i0a2c2468abb4b152(l, lid0, t129, &mut (*x0), x17);
						let t133: R<1> = R([vmvnq_u32(t132[0])]);
						let t134: R<1> = R([vbicq_u32(t129[0], t133[0])]);
						let mut t135: R<1> = t133;
						if any(&t134) {
							let t136 = ia557fa8d75eee338(l, lid0, t134, &mut (*x0), x17);
							let t137 = splat(12u32);
							let t138: R<1> = R([vcneq_u32(t136[0], t137[0])]);
							t135 = R([vbslq_u32(t134[0], t138[0], t135[0])]);
						}
						let t139: R<1> = R([vandq_u32(t129[0], t135[0])]);
						if any(&t139) {
							t131 = R([vorrq_u32(t131[0], t139[0])]);
						}
						let t140: R<1> = R([vbicq_u32(vandq_u32(t129[0], live[0]), t131[0])]);
						if any(&t140) {
							let t141 = splat(2u32);
							let t142: R<1> = R([vcgeq_u32(x16[0], t141[0])]);
							let t143: R<1> = R([vandq_u32(t140[0], t142[0])]);
							if any(&t143) {
								let t144 = iccf17c9bdb4e6df7(l, lid0, t143, &mut (*x0), x17);
								let t145 = cat_w(lo(x2), Z1);
								id3fd4ead39d0f9ab(l, lid0, t143, x1b, x1i, 8u32, (*x0)[21], x8, x11, x12, t144, t145);
							}
							let t146 = x16;
							x16 = R([vsubq_u32(x16[0], t140[0])]);
						}
						let t147: R<1> = R([vandq_u32(t129[0], live[0])]);
						let t148 = ice4a2193a5c4cc44(l, lid0, t147, &mut (*x0), x2, x17);
						x17 = R([vbslq_u32(t147[0], t148[0], x17[0])]);
					}
					res = R([vbslq_u32(live[0], t0[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `layer_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c672693af5a6bcf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 80);
	let t5 = splat(112u32);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t4, t5, 8u32);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = t8 + splat64(x1.wrapping_mul(120u32) as u64);
	return res;
}

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c7684a2c88c2adb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i5b4363d8dcb638af(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			ib68f5da431c4ed70(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = id5ea74a56baa53b1(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i1e40c1fd8bb51811(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = idb0608be361c9111(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i5bed1daace9e24c3(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = id5ea74a56baa53b1(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i88dabee63633c43e(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ca92eecdd98b43a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iccf92246b536d40a(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), x0.wrapping_add(16usize) as *mut u8, 80); }
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(164usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		let mut t2: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 0u32;
		if t2 {
			t2 = (x0.wrapping_add(184usize) as *const u32).read_unaligned() == 4294967295u32;
		}
		t1 = t2;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t3 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
		let t4: u64;
		if ((t3) < (16u32)) {
			let t5 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
			t4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t5)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		x3 = t4;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(152usize) as *mut u32).write_unaligned(3u32);
		let t6 = i76770aa9d4fe605b(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t6);
		let t7 = ibbf8b7bab701af3c(l, lid0, live, x0, 0u32);
		let t8 = i87318ad3e22927be(l, lid0, live, t7, x4);
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t8) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let mut t9: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() != 0u32;
	if t9 {
		let t10 = i97abe7a30354f859(l, lid0, live, x0, x1);
		t9 = !t10;
	}
	if t9 {
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned());
		return;
	}
	let t11 = ic6ad480532349516(l, lid0, live, x0, t0.as_ptr());
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t13 = Z1;
		x5 = t13;
		let mut t14 = live;
		loop {
			let t15 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t16: R<1> = R([vcltq_u32(x5[0], t15[0])]);
			let t17 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
			let t18: R<1> = R([vcltq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(t16[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(t14[0], t19[0])]);
			let mut t21: R<1> = t19;
			if any(&t20) {
				let t22 = ix_on(t20, x5);
				let t23 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t22, 1);
				let t24: R<1>;
				let t25 = bits(&t20);
				if t25.count_ones() <= 2 {
					let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t27 = [0u32; 8];
					let mut t28 = t25;
					while t28 != 0 {
						let j = t28.trailing_zeros() as usize;
						t28 &= t28 - 1;
						let t29 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t26[j]);
						t27[j] = t29;
					}
					t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
				} else {
					let t30 = splat64(x0 as usize as u64);
					t24 = i046cb95311d890c8(l, lid0, t20, t30, x5);
				}
				let t31: R<1> = R([vceqq_u32(t23[0], t24[0])]);
				t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
			}
			t14 = R([vandq_u32(t14[0], t21[0])]);
			if !any(&t14) { break; }
			let t32 = x5;
			x5 = R([vsubq_u32(x5[0], t14[0])]);
		}
		x6 = 0u32;
		let mut t33 = live;
		loop {
			let mut t34 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
			if (((x6) < (2u32))) {
				let t35 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
				t34 = R([vcltq_u32(x5[0], t35[0])]);
			}
			t33 = R([vandq_u32(t33[0], t34[0])]);
			if !any(&t33) { break; }
			let mut t36 = Z1;
			let mut t37: bool = x6 == 1u32;
			if t37 {
				t37 = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t38: bool = t37;
			if t38 {
				t38 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
			}
			let mut t39: bool = t38;
			if t39 {
				t39 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
			}
			if t39 {
				let t40: R<1>;
				let t41 = bits(&t33);
				if t41.count_ones() <= 2 {
					let mut t42 = [0u32; 8];
					let mut t43 = t41;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, 0u32);
						t42[j] = t44;
					}
					t40 = core::mem::transmute::<[u32; 8], R<1>>(t42);
				} else {
					let t45 = ia5c16cbc3ac1a6ed(l, lid0, t33, x0, 0u32);
					t40 = splat(t45);
				}
				let t46: R<2>;
				let t47 = bits(&t33);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t40);
					let mut t49 = [0u32; 16];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t48[j]);
						let t52: u64 = t51 as usize as u64;
						t49[j] = t52 as u32;
						t49[8 + j] = (t52 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t49);
				} else {
					let t53 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
					t46 = i041a820f3f3153ad(l, lid0, t33, t53, t40);
				}
				x7 = t46;
				let t54 = addrs_w(x7, t33);
				let t55 = ne64(x7, splat64(0u64));
				let t56: R<1> = R([vandq_u32(t33[0], t55[0])]);
				if any(&t56) {
					let t57: R<2>;
					let t58 = bits(&t56);
					if t58.count_ones() <= 2 {
						let mut t59 = [0u32; 16];
						let mut t60 = t58;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, 0u32);
							let t62: u64 = t61 as u64;
							t59[j] = t62 as u32;
							t59[8 + j] = (t62 >> 32) as u32;
						}
						t57 = core::mem::transmute::<[u32; 16], R<2>>(t59);
					} else {
						let t63 = ibbf8b7bab701af3c(l, lid0, t56, x0, 0u32);
						t57 = splat64(t63 as u64);
					}
					let t64 = i76916c19f6a6947e(l, lid0, t56, x7, t57);
					let t65 = iota(0u32);
					let t66 = ix_on(t56, t65);
					let t67 = ld_u32((t64.as_ptr() as *const u8) as *const u8, t66, 8);
					x8_0 = R([vbslq_u32(t56[0], t67[0], x8_0[0])]);
					let t68 = ix_on(t56, t65);
					let t69 = ld_u32((t64.as_ptr() as *const u8).wrapping_add(4) as *const u8, t68, 8);
					x8_4 = R([vbslq_u32(t56[0], t69[0], x8_4[0])]);
					if any(&t56) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(5u32); }
					let t70 = x7 + splat64(136u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t54[j].wrapping_add(136u64 as u64 as usize));
					let t72 = t70 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
					let t73: u64 = 1i64 as u64;
					let t74 = splat(t73 as u32);
					let t75 = splat((t73 >> 32) as u32);
					let (mut t76xl, mut t76xh, mut t76yl, mut t76yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t76xl.as_mut_ptr().add(0), t72[0]); vst1q_u32(t76xh.as_mut_ptr().add(0), t72[1]); vst1q_u32(t76yl.as_mut_ptr().add(0), t74[0]); vst1q_u32(t76yh.as_mut_ptr().add(0), t75[0]);
					for j in 0..8 { let q = (((t76xh[j] as u64) << 32 | t76xl[j] as u64) as i64).checked_div(((t76yh[j] as u64) << 32 | t76yl[j] as u64) as i64).unwrap_or(0) as u64; t76xl[j] = q as u32; t76xh[j] = (q >> 32) as u32; }
					let t77: R<1> = R([vld1q_u32(t76xl.as_ptr().add(0))]);
					let t78: R<1> = R([vld1q_u32(t76xh.as_ptr().add(0))]);
					let t79 = cat_w(t77, t78);
					let t80: R<1> = R([t79[0]]);
					let t81 = bits(&t56);
					if t81 != 0 {
					    let j = 31 - t81.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t80)[j]);
					}
					let t82 = bits(&t56);
					if t82 != 0 {
					    let j = 31 - t82.leading_zeros() as usize;
					    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8_0)[j]);
					}
					let t83 = bits(&t56);
					if t83 != 0 {
					    let j = 31 - t83.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8_4)[j]);
					}
					live = R([vbicq_u32(live[0], t56[0])]);
				}
			}
			let t84: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t36[0])]);
			if any(&t84) {
				x9 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t84);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t0.as_ptr());
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t87);
				} else {
					let t90 = id58af15ebada9a13(l, lid0, t84, t0.as_ptr());
					t85 = splat(t90);
				}
				x10 = t85;
				let mut t91 = t84;
				loop {
					let t92 = splat(x9);
					let t93: R<1> = R([vcltq_u32(t92[0], x10[0])]);
					t91 = R([vandq_u32(t91[0], t93[0])]);
					if !any(&t91) { break; }
					let mut t94 = Z1;
					let t95: R<2>;
					let t96 = bits(&t91);
					if t96.count_ones() <= 2 {
						let mut t97 = [0u32; 16];
						let mut t98 = t96;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
							let t100: u64 = t99 as usize as u64;
							t97[j] = t100 as u32;
							t97[8 + j] = (t100 >> 32) as u32;
						}
						t95 = core::mem::transmute::<[u32; 16], R<2>>(t97);
					} else {
						let t101 = i2c591d154bbbacce(l, lid0, t91, t0.as_ptr(), x9);
						t95 = splat64(t101 as usize as u64);
					}
					x11 = t95;
					let t102 = addrs_w(x11, t91);
					let t103 = x11 + splat64(0u64);
					let t104: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(0u64 as u64 as usize));
					x12 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
					let t105 = x11 + splat64(4u64);
					let t106: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(4u64 as u64 as usize));
					x13 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
					let t107: R<1>;
					if ((x6) == (0u32)) {
						let t108 = splat(2u32);
						let t109: R<1> = R([vceqq_u32(x13[0], t108[0])]);
						let t110 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t111: R<1> = R([vcgeq_u32(x12[0], t110[0])]);
						let t112: R<1> = R([vandq_u32(t109[0], t111[0])]);
						t107 = R([vshrq_n_u32::<31>(t112[0])]);
					} else {
						let t113: R<1> = R([vceqq_u32(x13[0], t13[0])]);
						let t114 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t115: R<1> = R([vceqq_u32(x12[0], t114[0])]);
						let t116: R<1> = R([vandq_u32(t113[0], t115[0])]);
						t107 = R([vshrq_n_u32::<31>(t116[0])]);
					}
					x14 = R([vtstq_u32(t107[0], t107[0])]);
					x15 = 0u32;
					let mut t117 = t91;
					loop {
						let t118: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(136usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[0])]);
						t117 = R([vandq_u32(t117[0], t118[0])]);
						if !any(&t117) { break; }
						let t119: R<1>;
						let t120 = bits(&t117);
						if t120.count_ones() <= 2 {
							let t121 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t122 = [0u32; 8];
							let mut t123 = t120;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, x15);
								t122[j] = t124;
							}
							t119 = core::mem::transmute::<[u32; 8], R<1>>(t122);
						} else {
							let t125 = splat(x15);
							t119 = i71630803d8011a34(l, lid0, t117, x11, t125);
						}
						let t126: R<1>;
						let t127 = bits(&t117);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 8];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x15);
								t128[j] = t130;
							}
							t126 = core::mem::transmute::<[u32; 8], R<1>>(t128);
						} else {
							let t131 = ia5c16cbc3ac1a6ed(l, lid0, t117, x0, x15);
							t126 = splat(t131);
						}
						let t132: R<1> = R([vceqq_u32(t119[0], t126[0])]);
						x14 = R([vbslq_u32(t117[0], t132[0], x14[0])]);
						let t133: R<1> = R([vandq_u32(t117[0], live[0])]);
						let t134 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t135: R<1> = R([vmvnq_u32(x14[0])]);
					let t136: R<1> = R([vandq_u32(t91[0], t135[0])]);
					if any(&t136) {
						t94 = R([vorrq_u32(t94[0], t136[0])]);
					}
					let t137: R<1> = R([vbicq_u32(vandq_u32(t91[0], live[0]), t94[0])]);
					if any(&t137) {
						if ((x6) == (0u32)) {
							if any(&t137) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
							let t138 = splat64(x0 as usize as u64);
							i2bf616801962a084(l, lid0, t137, t138, x11);
							live = R([vbicq_u32(live[0], t137[0])]);
						}
						let t139: R<1> = R([vbicq_u32(vandq_u32(t137[0], live[0]), t94[0])]);
						if any(&t139) {
							x16 = splat64(2611923443488327891u64);
							x17 = 0u32;
							loop {
								if !(x17 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
								let t140: R<2>;
								let t141 = bits(&t139);
								if t141.count_ones() <= 2 {
									let mut t142 = [0u32; 16];
									let mut t143 = t141;
									while t143 != 0 {
										let j = t143.trailing_zeros() as usize;
										t143 &= t143 - 1;
										let t144 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, x17);
										let t145: u64 = t144 as u64;
										t142[j] = t145 as u32;
										t142[8 + j] = (t145 >> 32) as u32;
									}
									t140 = core::mem::transmute::<[u32; 16], R<2>>(t142);
								} else {
									let t146 = ibbf8b7bab701af3c(l, lid0, t139, x0, x17);
									t140 = splat64(t146 as u64);
								}
								let t147: R<2>;
								let t148 = bits(&t139);
								if t148.count_ones() <= 2 {
									let t149 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
									let t150 = core::mem::transmute::<R<2>, [u32; 16]>(t140);
									let mut t151 = [0u32; 16];
									let mut t152 = t148;
									while t152 != 0 {
										let j = t152.trailing_zeros() as usize;
										t152 &= t152 - 1;
										let t153 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t149[8 + j] as u64) << 32 | t149[j] as u64, (t150[8 + j] as u64) << 32 | t150[j] as u64);
										let t154: u64 = t153;
										t151[j] = t154 as u32;
										t151[8 + j] = (t154 >> 32) as u32;
									}
									t147 = core::mem::transmute::<[u32; 16], R<2>>(t151);
								} else {
									let t155 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
									t147 = i9746db4fcee249a6(l, lid0, t139, t155, 0u32, x16, t140);
								}
								x16 = t147;
								let t156 = x17;
								x17 = x17.wrapping_add(1u32);
							}
							let t157: R<2>;
							let t158 = bits(&t139);
							if t158.count_ones() <= 2 {
								let t159 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let mut t160 = [0u32; 16];
								let mut t161 = t158;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t159[8 + j] as u64) << 32 | t159[j] as u64);
									let t163: u64 = t162;
									t160[j] = t163 as u32;
									t160[8 + j] = (t163 >> 32) as u32;
								}
								t157 = core::mem::transmute::<[u32; 16], R<2>>(t160);
							} else {
								let t164 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t157 = ic27d7adb93d375ca(l, lid0, t139, t164, 0u32, x9, x16);
							}
							x18 = t157;
							if any(&t139) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(1u32); }
							if any(&t139) { (x0.wrapping_add(156usize) as *mut u32).write_unaligned(x9); }
							let t165 = shr64(x18, 32u64 as u32);
							let t166: R<1> = R([t165[0]]);
							let t167 = bits(&t139);
							if t167 != 0 {
							    let j = 31 - t167.leading_zeros() as usize;
							    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t166)[j]);
							}
							let t168: R<1> = R([x18[0]]);
							let t169 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
							let t170: R<1> = R([vaddq_u32(t169[0], t168[0])]);
							let t171 = bits(&t139);
							if t171 != 0 {
							    let j = 31 - t171.leading_zeros() as usize;
							    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t170)[j]);
							}
							live = R([vbicq_u32(live[0], t139[0])]);
						}
					}
					let t172: R<1> = R([vandq_u32(t91[0], live[0])]);
					let t173 = x9;
					x9 = x9.wrapping_add(1u32);
					t91 = R([vandq_u32(t91[0], live[0])]);
				}
			}
			let t174: R<1> = R([vandq_u32(t33[0], live[0])]);
			let t175 = x6;
			x6 = x6.wrapping_add(1u32);
			t33 = R([vandq_u32(t33[0], live[0])]);
		}
		if any(&live) {
			let t176: R<1> = R([vceqq_u32(x5[0], t13[0])]);
			let t177: R<1> = R([vandq_u32(live[0], t176[0])]);
			{
				live = R([vbicq_u32(live[0], t177[0])]);
			}
			if any(&live) {
				x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
				x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
				let mut t178 = live;
				loop {
					let t179: R<1> = R([vcltq_u32(x19[0], x20[0])]);
					t178 = R([vandq_u32(t178[0], t179[0])]);
					if !any(&t178) { break; }
					let t180: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					x21 = R([vshlq_u32(t180[0], vdupq_n_s32(-1))]);
					let t181 = splat64(x0 as usize as u64);
					let t182 = idfc4a587615c9eb8(l, lid0, t178, t181, t0.as_ptr(), x21, x5);
					let t183 = splat(0i32 as u32);
					let t184: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t182[0]), vreinterpretq_s32_u32(t183[0]))]);
					let t185: R<1> = R([vandq_u32(t178[0], t184[0])]);
					{
						let t186 = splat(1u32);
						let t187: R<1> = R([vaddq_u32(x21[0], t186[0])]);
						x19 = R([vbslq_u32(t185[0], t187[0], x19[0])]);
					}
					let t188: R<1> = R([vbicq_u32(t178[0], t184[0])]);
					{
						x20 = R([vbslq_u32(t188[0], x21[0], x20[0])]);
					}
				}
				(x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32);
				let t189 = bits(&live);
				if t189 != 0 {
				    let j = 31 - t189.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x5)[j]);
				}
				let t190 = bits(&live);
				if t190 != 0 {
				    let j = 31 - t190.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x19)[j]);
				}
			}
		}
	}
}

/// `clif_rel_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cdcd4922b1d51e5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z1; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R([vshrq_n_u32::<31>(t3[0])]);
	let t4 = splat(0i32 as u32);
	let t5: R<1> = R([vcneq_u32(x15[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = t6;
		let mut t8 = Z1;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R([vandq_u32(vbicq_u32(t7[0], t8[0]), t9[0])]);
			if !any(&t7) { break; }
			let mut t10 = Z1;
			let t11 = splat(8u32);
			let t12: R<1> = R([vaddq_u32(x10[0], t11[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16: R<1> = R([vaddq_u32(x10[0], t15[0])]);
			let t17: R<1> = R([t16[0]]);
			let t18 = x0 + cat_w(t17, Z1);
			x13 = lda_u64(t18, t7);
			let t19: R<1> = R([vcltq_u32(x6[0], x17[0])]);
			x18 = R([vshrq_n_u32::<31>(t19[0])]);
			let t20 = ne64(x13, splat64(0u64));
			x19 = R([vshrq_n_u32::<31>(t20[0])]);
			let t21: R<1> = R([vandq_u32(x18[0], x19[0])]);
			x20 = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t22: R<1> = R([vcneq_u32(x20[0], t4[0])]);
			let t23: R<1> = R([vandq_u32(t7[0], t22[0])]);
			if any(&t23) {
				let t24 = splat(4u32);
				let t25: R<1> = R([vaddq_u32(x10[0], t24[0])]);
				let t26: R<1> = R([t25[0]]);
				let t27 = x0 + cat_w(t26, Z1);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = R([vandq_u32(x21[0], t28[0])]);
				let t29: R<1> = R([vcneq_u32(x22[0], t0[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t23[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t23[0], t29[0])]);
				{
					let t33 = splat(x8);
					t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
				}
				{
					t30 = R([vbslq_u32(t32[0], x10[0], t30[0])]);
				}
				x23 = t30;
				let t34: R<1> = R([x13[0]]);
				x24 = R([vaddq_u32(x23[0], t34[0])]);
				let t35 = splat(152u32);
				let t36: R<1> = R([vaddq_u32(x10[0], t35[0])]);
				let t37: R<1> = R([t36[0]]);
				let t38 = x0 + cat_w(t37, Z1);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40: R<1> = R([vaddq_u32(x10[0], t39[0])]);
				let t41: R<1> = R([t40[0]]);
				let t42 = x0 + cat_w(t41, Z1);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R([vshrq_n_u32::<31>(t43[0])]);
				let t44: R<1> = R([vcltq_u32(x6[0], x26[0])]);
				x28 = R([vshrq_n_u32::<31>(t44[0])]);
				let t45: R<1> = R([vandq_u32(x27[0], x28[0])]);
				x29 = R([vandq_u32(t45[0], vdupq_n_u32(255))]);
				let t46: R<1> = R([x25[0]]);
				x30 = R([vaddq_u32(x10[0], t46[0])]);
				let t47: R<1> = R([vcneq_u32(x29[0], t4[0])]);
				let mut t48 = Z1;
				let t49: R<1> = R([vandq_u32(t23[0], t47[0])]);
				let t50: R<1> = R([vbicq_u32(t23[0], t47[0])]);
				{
					t48 = R([vbslq_u32(t49[0], x30[0], t48[0])]);
				}
				{
					t48 = R([vbslq_u32(t50[0], x24[0], t48[0])]);
				}
				x31 = t48;
				x32 = x31;
				x10 = R([vbslq_u32(t23[0], x32[0], x10[0])]);
				t10 = R([vorrq_u32(t10[0], t23[0])]);
			}
			let t51: R<1> = R([vbicq_u32(t7[0], t22[0])]);
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = R([vbslq_u32(t51[0], x33[0], x11[0])]);
				x12 = R([vbslq_u32(t51[0], x34[0], x12[0])]);
				t8 = R([vorrq_u32(t8[0], t51[0])]);
			}
		}
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t52 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t52[0])]);
		let t53: R<2>;
		let t54 = bits(&t6);
		if t54.count_ones() <= 2 {
			let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t56 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
			let t57 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
			let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t59 = [0u32; 16];
			let mut t60 = t54;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = ibda38fae827ca1ee(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], t57[j], t58[j]);
				t59[j] = vgetq_lane_u32::<0>(t61[0]);
				t59[8 + j] = vgetq_lane_u32::<0>(t61[1]);
			}
			t53 = core::mem::transmute::<[u32; 16], R<2>>(t59);
		} else {
			t53 = ib3a71fb5f5be7744(l, lid0, t6, x0, x36, x35, x7);
		}
		x37 = t53;
		x38 = x37;
		x9 = R(core::array::from_fn(|r| vbslq_u32(t6[0], x38[r], x9[r])));
	}
	let t62: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t62) {
		let t63 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t63, t62);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t64: R<2>;
		let t65 = bits(&t62);
		if t65.count_ones() <= 2 {
			let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x40);
			let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t69 = [0u32; 16];
			let mut t70 = t65;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = ibda38fae827ca1ee(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, x41, t67[j], t68[j]);
				t69[j] = vgetq_lane_u32::<0>(t71[0]);
				t69[8 + j] = vgetq_lane_u32::<0>(t71[1]);
			}
			t64 = core::mem::transmute::<[u32; 16], R<2>>(t69);
		} else {
			let t72 = splat(x41);
			t64 = ib3a71fb5f5be7744(l, lid0, t62, x0, t72, x40, x7);
		}
		x42 = t64;
		x43 = x42;
		x9 = R(core::array::from_fn(|r| vbslq_u32(t62[0], x43[r], x9[r])));
	}
	res = x9;
	return res;
}

/// `rr_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d241f19ec09f2d5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5d05aeab48c00782(l, lid0, live, x0, x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = if4dfdfe503a36bd1(l, lid0, live, x0, x1);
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

/// `consolidate_encsum_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d31071734ee99a5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i87ce024d2df104bb(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `order_fences_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d88ab761830e461(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_112: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_112;
	}
	res = t1;
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d932a5564efb227(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = ied87afa470499b40(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8df087dee25f66e0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x36 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x33, mut x34, mut x35, mut x37, mut x38] = [Z1; 14];
	let mut x29 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<1> = R([vshlq_u32(t15[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = iaab80d2482503645(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = if5c1a8d9aa4812fb(l, lid0, live, t25, t24, t26);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i556270d6317fc0ac(l, lid0, live, arg1, t27, t28, 5u32, x18, 2u32);
			let t30 = splat64(x15 as usize as u64);
			let t31 = splat(2u32);
			let t32 = i5eb6b67aede8ef98(l, lid0, live, t30, t0, t31);
			let t33 = ix_on(live, t32);
			x23 = ld_u32(x15 as *const u8, t33, 1);
			let t34 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x17);
			let t35 = splat(4294967295u32);
			x24 = R([vcneq_u32(t34[0], t35[0])]);
			x25 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t36 = i344dcdc624c2e2bf(l, lid0, live, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x25);
			let t37 = splat(x21);
			x26 = R([vandq_u32(t36[0], t37[0])]);
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t38 = live;
			let mut t39 = Z1;
			loop {
				let t40 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t38 = R([vandq_u32(vbicq_u32(t38[0], t39[0]), t40[0])]);
				if !any(&t38) { break; }
				let t41 = splat(16u32);
				let t42: R<1> = R([vmulq_u32(t41[0], x26[0])]);
				let t43: R<1> = R([t42[0]]);
				let t44 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t43, Z1);
				x29 = cat_w(lo(t44), hi(t44));
				let t45 = addrs_w(x29, t38);
				let t46: R<1>;
				let t47 = bits(&t38);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
					let mut t49 = [0u32; 8];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8);
						t49[j] = t51;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t49);
				} else {
					t46 = i37864869d0862691(l, lid0, t38, x29);
				}
				x30 = t46;
				let t52: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t53: R<1> = R([vandq_u32(t38[0], t52[0])]);
				{
					let t54 = iota(x10.wrapping_add(1u32));
					let t55 = ifa235788f3a6c942(l, lid0, t53, x29, t21, t54);
					x30 = R([vbslq_u32(t53[0], t55[0], x30[0])]);
				}
				let t56: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t57: R<1> = R([vandq_u32(t38[0], t56[0])]);
				if any(&t57) {
					let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = R([vbslq_u32(t57[0], t58[0], x27[0])]);
					let t59: R<1>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let mut t62 = [0u32; 8];
						let mut t63 = t60;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t61[j]);
							t62[j] = t64;
						}
						t59 = core::mem::transmute::<[u32; 8], R<1>>(t62);
					} else {
						t59 = ibd061457d81b382a(l, lid0, t57, x16, x26);
					}
					x31 = t59;
					x32 = 0u32;
					let mut t65 = t57;
					loop {
						let t66: R<1>;
						let t67 = bits(&t65);
						if t67.count_ones() <= 2 {
							let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let mut t69 = [0u32; 8];
							let mut t70 = t67;
							while t70 != 0 {
								let j = t70.trailing_zeros() as usize;
								t70 &= t70 - 1;
								let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t68[j]);
								t69[j] = t71;
							}
							t66 = core::mem::transmute::<[u32; 8], R<1>>(t69);
						} else {
							let t72 = splat64(x11 as usize as u64);
							t66 = i6b371e870e33c626(l, lid0, t65, t72, x20);
						}
						let t73 = splat(x32);
						let t74: R<1> = R([vcltq_u32(t73[0], t66[0])]);
						t65 = R([vandq_u32(t65[0], t74[0])]);
						if !any(&t65) { break; }
						let t75 = if4d1388d28b04efb(l, lid0, t65, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x32);
						let t76 = splat(8u32.wrapping_mul(x32));
						let t77: R<1> = R([vaddq_u32(x31[0], t76[0])]);
						let t78 = words1(t77);
						stj_u64(t65, t75, |j| (x16 as *mut u8).add(t78[j] as usize * 1));
						let t79: R<1> = R([vandq_u32(t65[0], live[0])]);
						let t80 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					t39 = R([vorrq_u32(t39[0], t57[0])]);
				}
				let t81: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t39[0])]);
				if any(&t81) {
					let t82 = splat(1u32);
					let t83: R<1> = R([vsubq_u32(x30[0], t82[0])]);
					let t84 = ifd3c8e2fd2d3fadb(l, lid0, t81, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x25, t83, x17, x18);
					let t85: R<1> = R([vandq_u32(t81[0], t84[0])]);
					if any(&t85) {
						t39 = R([vorrq_u32(t39[0], t85[0])]);
					}
					let t86: R<1> = R([vbicq_u32(vandq_u32(t81[0], live[0]), t39[0])]);
					if any(&t86) {
						let t87: R<1> = R([vaddq_u32(x26[0], t82[0])]);
						let t88 = splat(x21);
						let t89: R<1> = R([vandq_u32(t87[0], t88[0])]);
						x26 = R([vbslq_u32(t86[0], t89[0], x26[0])]);
					}
				}
				let t90: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t39[0])]);
				let t91 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t92: R<1> = R([vandq_u32(live[0], x24[0])]);
			{
				let t93 = splat(4u32);
				let t94: R<1> = R([vmulq_u32(t93[0], x26[0])]);
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
				let t97: R<1> = R([vmulq_u32(t93[0], t96[0])]);
				let t98: R<1> = R([t97[0]]);
				let t99 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t98, Z1);
				let t100 = cat_w(lo(t99), hi(t99));
				let t101 = i6f740536c8e71488(l, lid0, t92, t100, x23);
				x33 = R([vbslq_u32(t92[0], x27[0], x33[0])]);
			}
			let t102: R<1> = R([vbicq_u32(live[0], x24[0])]);
			if any(&t102) {
				let t103 = splat(2147483647u32);
				x34 = R([vandq_u32(x25[0], t103[0])]);
				let t104 = splat(x18.wrapping_mul(8u32));
				let t105: R<1> = R([vaddq_u32(t104[0], x34[0])]);
				let t106: R<1>;
				let t107 = bits(&t102);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 8]>(t105);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
				} else {
					let t112 = splat64(x14 as usize as u64);
					t106 = i34384edc517d1117(l, lid0, t102, t112, t105);
				}
				x35 = t106;
				let t113: R<1> = R([vandq_u32(t102[0], x35[0])]);
				if any(&t113) {
					let t114 = splat(4u32);
					let t115: R<1> = R([vmulq_u32(t114[0], x26[0])]);
					let t116: R<1> = R([vaddq_u32(t115[0], t31[0])]);
					let t117: R<1> = R([vmulq_u32(t114[0], t116[0])]);
					let t118 = i20d28d9e53086a63(l, lid0, t113, arg0, x11, x14, t29.as_ptr(), x15, x10);
					let t119: R<1> = R([t118[0]]);
					let t120: R<1> = R([vsubq_u32(t35[0], t119[0])]);
					let t121: R<1> = R([t117[0]]);
					let t122 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t121, Z1);
					let t123 = cat_w(lo(t122), hi(t122));
					let t124 = i44b6f6fa60418a4c(l, lid0, t113, t123, t120);
				}
				let t125: R<1> = R([vmvnq_u32(x27[0])]);
				let t126: R<1> = R([vandq_u32(t102[0], t125[0])]);
				{
					let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x33 = R([vbslq_u32(t126[0], t127[0], x33[0])]);
				}
				let t128: R<1> = R([vbicq_u32(t102[0], t125[0])]);
				if any(&t128) {
					let t129 = splat(if (t29.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t130: R<1> = R([vandq_u32(x35[0], t129[0])]);
					let t131: R<1> = R([vandq_u32(t128[0], t130[0])]);
					if any(&t131) {
						x37 = i0ea7d343c3bef33a(l, lid0, t131, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x36.as_mut_ptr() as *const u8, 0u32);
						let t132 = splat64(arg0 as usize as u64);
						let t133 = splat64(x14 as usize as u64);
						x38 = i2c2229c19a955a65(l, lid0, t131, t132, t133, t29.as_ptr(), x34, x36.as_mut_ptr() as *const u8, 0u32, x37);
						let t134 = splat(0i32 as u32);
						let t135: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t134[0]))]);
						let t136: R<1> = R([vandq_u32(t131[0], t135[0])]);
						{
							let t137: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							x33 = R([vbslq_u32(t136[0], t137[0], x33[0])]);
						}
						let t138: R<1> = R([vbicq_u32(t131[0], t135[0])]);
						if any(&t138) {
							let t139: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							let t140: R<1> = R([vandq_u32(t138[0], t139[0])]);
							if any(&t140) {
								let t141: R<1> = R([vceqq_u32(x19[0], t35[0])]);
								let t142: R<1> = R([vbicq_u32(t140[0], t141[0])]);
								let mut t143: R<1> = t141;
								if any(&t142) {
									let t144 = id551aee7ca9441a6(l, lid0, t142, arg0, x14, x16, x26, x37, x19);
									let t145: R<1> = R([vceqq_u32(t144[0], t35[0])]);
									t143 = R([vbslq_u32(t142[0], t145[0], t143[0])]);
								}
								x33 = R([vbslq_u32(t140[0], t143[0], x33[0])]);
							}
							let t146: R<1> = R([vbicq_u32(t138[0], t139[0])]);
							if any(&t146) {
								let t147 = splat(2147483648u32);
								let t148: R<1> = R([vandq_u32(x38[0], t147[0])]);
								let t149: R<1> = R([vceqq_u32(t148[0], t21[0])]);
								let t150: R<1> = R([vandq_u32(t146[0], t149[0])]);
								let mut t151: R<1> = t149;
								if any(&t150) {
									let t152: R<2>;
									let t153 = bits(&t150);
									if t153.count_ones() <= 2 {
										let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
										let mut t155 = [0u32; 16];
										let mut t156 = t153;
										while t156 != 0 {
											let j = t156.trailing_zeros() as usize;
											t156 &= t156 - 1;
											let t157 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), arg0, t29.as_ptr(), t154[j]);
											let t158: u64 = t157 as usize as u64;
											t155[j] = t158 as u32;
											t155[8 + j] = (t158 >> 32) as u32;
										}
										t152 = core::mem::transmute::<[u32; 16], R<2>>(t155);
									} else {
										let t159 = splat64(arg0 as usize as u64);
										t152 = i4f1e80375c560e64(l, lid0, t150, t159, t29.as_ptr(), x34);
									}
									let t160 = splat(268435455u32);
									let t161: R<1> = R([vandq_u32(x38[0], t160[0])]);
									let t162 = splat(1u32);
									let t163: R<1> = R([vsubq_u32(t161[0], t162[0])]);
									let t164: R<1>;
									let t165 = bits(&t150);
									if t165.count_ones() <= 2 {
										let t166 = core::mem::transmute::<R<2>, [u32; 16]>(t152);
										let t167 = core::mem::transmute::<R<1>, [u32; 8]>(t163);
										let mut t168 = [0u32; 8];
										let mut t169 = t165;
										while t169 != 0 {
											let j = t169.trailing_zeros() as usize;
											t169 &= t169 - 1;
											let t170 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j]);
											t168[j] = t170 as u32;
										}
										t164 = core::mem::transmute::<[u32; 8], R<1>>(t168);
									} else {
										t164 = i1c16358baa90b734(l, lid0, t150, t152, t163);
									}
									let t171: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t164[0]), vreinterpretq_s32_u32(t134[0]))]);
									t151 = R([vbslq_u32(t150[0], t171[0], t151[0])]);
								}
								x33 = R([vbslq_u32(t146[0], t151[0], x33[0])]);
							}
						}
					}
					let t172: R<1> = R([vbicq_u32(t128[0], t130[0])]);
					if any(&t172) {
						let t173: R<1> = R([vceqq_u32(x19[0], t35[0])]);
						let t174: R<1> = R([vbicq_u32(t172[0], t173[0])]);
						let mut t175: R<1> = t173;
						if any(&t174) {
							let t176: R<1>;
							let t177 = bits(&t174);
							if t177.count_ones() <= 2 {
								let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t179 = [0u32; 8];
								let mut t180 = t177;
								while t180 != 0 {
									let j = t180.trailing_zeros() as usize;
									t180 &= t180 - 1;
									let t181 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t178[j]);
									t179[j] = t181;
								}
								t176 = core::mem::transmute::<[u32; 8], R<1>>(t179);
							} else {
								let t182 = splat64(x11 as usize as u64);
								t176 = i6b371e870e33c626(l, lid0, t174, t182, x20);
							}
							let t183 = id551aee7ca9441a6(l, lid0, t174, arg0, x14, x16, x26, t176, x19);
							let t184: R<1> = R([vcneq_u32(t183[0], t35[0])]);
							let t185 = splat(0i32 as u32);
							let t186: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t185[0]))]);
							let t187: R<1> = R([vshrq_n_u32::<31>(t184[0])]);
							let t188: R<1> = R([vshrq_n_u32::<31>(t186[0])]);
							let t189: R<1> = R([vceqq_u32(t187[0], t188[0])]);
							t175 = R([vbslq_u32(t174[0], t189[0], t175[0])]);
						}
						x33 = R([vbslq_u32(t172[0], t175[0], x33[0])]);
					}
				}
			}
			let t190: R<1> = R([vmvnq_u32(x33[0])]);
			let t191: R<1> = R([vandq_u32(live[0], t190[0])]);
			{
				let t192: R<1>;
				let t193 = bits(&t191);
				if t193.count_ones() <= 2 {
					let mut t194 = [0u32; 8];
					let mut t195 = t193;
					while t195 != 0 {
						let j = t195.trailing_zeros() as usize;
						t195 &= t195 - 1;
						let t196 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t194[j] = t196;
					}
					t192 = core::mem::transmute::<[u32; 8], R<1>>(t194);
				} else {
					let t197 = splat64(x15 as usize as u64);
					t192 = i5eb6b67aede8ef98(l, lid0, t191, t197, t0, t12);
				}
				let t198 = splat(1879048191u32);
				let t199 = words1(t192);
				stj_u32(t191, t198, |j| (x15 as *mut u8).add(t199[j] as usize * 1));
			}
		}
	}
}

/// `wv_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e574a2edd9c500c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize).wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = iaa91abd5026983eb(l, lid0, live, x0.wrapping_add(40usize));
	}
	if t0 {
		let t1 = i096e30986a79374c(l, lid0, live, a0, x2, 1u32);
		ic9eeecf195fa2d54(l, lid0, live, x1, t1.wrapping_sub(1u32), (a1 as i64).wrapping_add(1i64));
	}
}

/// `consolidate_xpasses_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e7294c6ff2b562b(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = ibb398414e703c345(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `enc_bits`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e8c8f05a0dfba13(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i5923df5ac12442c6(l, lid0, live, x0);
	res = 64u32.wrapping_sub(t0);
	return res;
}

/// `atoms_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8eaea66ddcbc26ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ebc453f0db6e1bb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if26cdcc4e3d9b057(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x2);
	let t0 = if26cdcc4e3d9b057(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1: R<1> = R([vcltq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], x3[0], t2[0])]);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0])]);
	}
	res = t2;
	return res;
}

