//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `semi_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie235499531e84ede(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z1; 4];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba981afb3b278e7a(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i4ecaf2ebb6448d25(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = iaa6bad32afffe77b(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = iaa6bad32afffe77b(l, lid0, live, t4, t5, x3);
	let t6: R<1> = R([vmvnq_u32(x9[0])]);
	let t7: R<1> = R([vandq_u32(x8[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t8[0], t9[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = iec7d8b25d6ee4b51(l, lid0, t8, t11, t12, x3, t13);
			let t15 = i33b9b9e574cd2f1e(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<1> = R([vshrq_n_u32::<31>(t15[0])]);
			let t17 = splat((x7 as i32) as u32);
			t10 = R([vcneq_u32(t16[0], t17[0])]);
		}
		let mut t18 = Z1;
		let t19: R<1> = R([vandq_u32(t8[0], t10[0])]);
		let t20: R<1> = R([vbicq_u32(t8[0], t10[0])]);
		{
			let t21 = splat((-1i32) as u32);
			t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = R([vbslq_u32(t20[0], t22[0], t18[0])]);
		}
		res = R([vbslq_u32(t8[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t23: R<1> = R([vmvnq_u32(x8[0])]);
		let t24: R<1> = R([vandq_u32(x9[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t26[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = iec7d8b25d6ee4b51(l, lid0, t25, t28, t29, x3, t30);
				let t32 = i33b9b9e574cd2f1e(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<1> = R([vshrq_n_u32::<31>(t32[0])]);
				let t34 = splat((x7 as i32) as u32);
				t27 = R([vcneq_u32(t33[0], t34[0])]);
			}
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t37: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				let t38 = splat(1i32 as u32);
				t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = R([vbslq_u32(t37[0], t39[0], t35[0])]);
			}
			res = R([vbslq_u32(t25[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vmvnq_u32(x8[0])]);
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42: R<1> = R([vorrq_u32(t40[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			{
				let t44 = splat(0i32 as u32);
				res = R([vbslq_u32(t43[0], t44[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t45[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = iec7d8b25d6ee4b51(l, lid0, live, t46, t47, x3, t48);
				x11 = i33b9b9e574cd2f1e(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = i33b9b9e574cd2f1e(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
				let t50: R<1> = R([vshrq_n_u32::<31>(x11[0])]);
				let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
				let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
				{
					let t53 = splat(0i32 as u32);
					res = R([vbslq_u32(t52[0], t53[0], res[0])]);
					live = R([vbicq_u32(live[0], t52[0])]);
				}
				if any(&live) {
					let t54: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
					let t55 = splat((x7 as i32) as u32);
					let t56: R<1> = R([vcneq_u32(t54[0], t55[0])]);
					let mut t57 = Z1;
					let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
					let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
					{
						let t60 = splat(1i32 as u32);
						t57 = R([vbslq_u32(t58[0], t60[0], t57[0])]);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = R([vbslq_u32(t59[0], t61[0], t57[0])]);
					}
					res = R([vbslq_u32(live[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wv_doc`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie25ddbdbebf5c963(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: *const u8) -> [[u8; 168]; 8] {
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<1> = R([t8[0]]);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i46ba30499d95dd4a(l, lid0, live, t10, t9);
	let t12: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t13 = splat(4u32);
	let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vmulq_u32(t0[0], t14[0])]);
	let t16: R<1> = R([vaddq_u32(t5[0], t15[0])]);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t20 = splat(2u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmulq_u32(t0[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t5[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<1> = R([t25[0]]);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i46ba30499d95dd4a(l, lid0, live, t27, t26);
	let t29: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t30 = splat(6u32);
	let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vmulq_u32(t0[0], t31[0])]);
	let t33: R<1> = R([vaddq_u32(t5[0], t32[0])]);
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t37 = splat(7u32);
	let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
	let t39: R<1> = R([vmulq_u32(t0[0], t38[0])]);
	let t40: R<1> = R([vaddq_u32(t5[0], t39[0])]);
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t44 = splat(3u32);
	let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
	let t46: R<1> = R([vmulq_u32(t0[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t5[0], t46[0])]);
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<1> = R([t49[0]]);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i46ba30499d95dd4a(l, lid0, live, t51, t50);
	let t53 = i2ea60287e7808484(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	for j in 0..8 { { res[j] = (((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie25ff1a8c290d453(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia893664ddfd44c29(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a3ec8f32f97257(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x59: u32 = 0;
	let mut x63: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z1; 28];
	let [mut x22, mut x29, mut x40, mut x43, mut x53] = [Z2; 5];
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
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = i6c8e98bfafafbb28(l, lid0, live, x15);
		let t11 = Z1;
		x20 = t11;
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i556270d6317fc0ac(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t15 = i266138b07be78a8d(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t16 = splat(4294967295u32);
			let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			let mut t19: R<1> = t17;
			if any(&t18) {
				let t20: R<1>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
				} else {
					t20 = iac4933a38f1421b1(l, lid0, t18, x11, x14, x15, x23, x17);
				}
				t19 = R([vbslq_u32(t18[0], t20[0], t19[0])]);
			}
			let t25: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t26 = x20;
				x20 = R([vsubq_u32(x20[0], t25[0])]);
			}
			let t27 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t29 = i95883d5f5c3defea(l, lid0, live, t28);
		x24 = splat(t29);
		let t30: R<1> = R([vcgtq_u32(x20[0], t11[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		let mut t32: R<1> = t30;
		if any(&t31) {
			let t33: R<1> = R([vaddq_u32(x24[0], x20[0])]);
			let t34 = splat(32u32);
			let t35: R<1> = R([vmulq_u32(t34[0], t33[0])]);
			let t36 = splat(448u32);
			let t37: R<1> = R([vaddq_u32(t36[0], t35[0])]);
			let t38 = cat_w(lo(t37), Z1);
			let t39 = i33e515bd44c9eac0(l, lid0, t31, arg5, 14u32, t38);
			let t40: R<1> = R([vmvnq_u32(t39[0])]);
			t32 = R([vbslq_u32(t31[0], t40[0], t32[0])]);
		}
		let t41: R<1> = R([vandq_u32(live[0], t32[0])]);
		{
			live = R([vbicq_u32(live[0], t41[0])]);
		}
		if any(&live) {
			x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t42: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t42 {
				t42 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t42 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t43 = Z1;
					let t44 = i793a484afe7d18bd(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t44) {
						t43 = R([vorrq_u32(t43[0], live[0])]);
					}
					let t45: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t43[0])]);
					if any(&t45) {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = R([vbslq_u32(t45[0], t46[0], x27[0])]);
						let t47: R<2>;
						let t48 = bits(&t45);
						if t48.count_ones() <= 2 {
							let mut t49 = [0u32; 16];
							let mut t50 = t48;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								let t51: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t52 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t51);
								let t53: u64 = t52 as usize as u64;
								t49[j] = t53 as u32;
								t49[8 + j] = (t53 >> 32) as u32;
							}
							t47 = core::mem::transmute::<[u32; 16], R<2>>(t49);
						} else {
							let t54: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t55 = i23fa898e87babca6(l, lid0, t45, arg0, t54);
							t47 = splat64(t55 as usize as u64);
						}
						x29 = t47;
						let t56 = addrs_w(x29, t45);
						let t57: R<1>;
						let t58 = bits(&t45);
						if t58.count_ones() <= 2 {
							let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
							let mut t60 = [0u32; 8];
							let mut t61 = t58;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
								t60[j] = if t62 { u32::MAX } else { 0 };
							}
							t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
						} else {
							t57 = i4b7806d9e7fd4f05(l, lid0, t45, x29);
						}
						let t63: R<1> = R([vandq_u32(t45[0], t57[0])]);
						{
							let t64 = x29 + splat64(332u64);
							let t65: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add(332u64 as u64 as usize));
							let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
							let t67: R<1> = R([vaddq_u32(x26[0], t66[0])]);
							x26 = R([vbslq_u32(t63[0], t67[0], x26[0])]);
						}
					}
					let t68 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t69 = live;
				loop {
					let t70: R<1>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 8];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x14);
							t72[j] = t74;
						}
						t70 = core::mem::transmute::<[u32; 8], R<1>>(t72);
					} else {
						let t75 = i0b93bd43c346be7b(l, lid0, t69, x14);
						t70 = splat(t75);
					}
					let t76 = splat(x30);
					let t77: R<1> = R([vcltq_u32(t76[0], t70[0])]);
					t69 = R([vandq_u32(t69[0], t77[0])]);
					if !any(&t69) { break; }
					let t78: R<1>;
					let t79 = bits(&t69);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 8];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t80[j] = t82;
						}
						t78 = core::mem::transmute::<[u32; 8], R<1>>(t80);
					} else {
						let t83 = i096e30986a79374c(l, lid0, t69, x14, x30, 4u32);
						t78 = splat(t83);
					}
					x31 = t78;
					let t84 = splat(4294967295u32);
					let t85: R<1> = R([vcneq_u32(x31[0], t84[0])]);
					let t86: R<1> = R([vshlq_u32(x31[0], vdupq_n_s32(-3))]);
					let t87 = splat(x18);
					let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
					let t89: R<1> = R([vandq_u32(t85[0], t88[0])]);
					let t90: R<1> = R([vandq_u32(t69[0], t89[0])]);
					let mut t91: R<1> = t89;
					if any(&t90) {
						let t92: R<1>;
						let t93 = bits(&t90);
						if t93.count_ones() <= 2 {
							let t94 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
							let mut t95 = [0u32; 8];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t94[j]);
								t95[j] = if t97 { u32::MAX } else { 0 };
							}
							t92 = core::mem::transmute::<[u32; 8], R<1>>(t95);
						} else {
							let t98 = splat64(x14 as usize as u64);
							t92 = i34384edc517d1117(l, lid0, t90, t98, x31);
						}
						t91 = R([vbslq_u32(t90[0], t92[0], t91[0])]);
					}
					let t99: R<1> = R([vandq_u32(t69[0], t91[0])]);
					if any(&t99) {
						let t100: R<1>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 8];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t102[j] = t104;
							}
							t100 = core::mem::transmute::<[u32; 8], R<1>>(t102);
						} else {
							let t105 = i096e30986a79374c(l, lid0, t99, x14, x30, 2u32);
							t100 = splat(t105);
						}
						let t106: R<1>;
						let t107 = bits(&t99);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<1>, [u32; 8]>(t100);
							let mut t109 = [0u32; 8];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, t108[j]);
								t109[j] = t111;
							}
							t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
						} else {
							let t112 = splat64(arg0 as usize as u64);
							t106 = ibaeba8100e045b96(l, lid0, t99, t112, t100);
						}
						let t113: R<1> = R([vaddq_u32(x26[0], t106[0])]);
						x26 = R([vbslq_u32(t99[0], t113[0], x26[0])]);
					}
					let t114: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t115 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t116: R<1> = R([vandq_u32(live[0], x27[0])]);
				if any(&t116) {
					let t117 = splat(16u32);
					x32 = t117;
					let mut t118 = t116;
					loop {
						let t119 = bits(&t118);
						if t119.count_ones() <= 2 {
							let mut t120 = t119;
							while t120 != 0 {
								let j = t120.trailing_zeros() as usize;
								t120 &= t120 - 1;
								let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
								let mut x26_j: u32 = t121[j];
								let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut x32_j: u32 = t122[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t123 = words1(x32);
								t123[j] = x32_j as u32;
								x32 = regs1(t123);
							}
							break;
						}
						let t124 = splat(2u32);
						let t125: R<1> = R([vmulq_u32(t124[0], x26[0])]);
						let t126: R<1> = R([vcltq_u32(x32[0], t125[0])]);
						t118 = R([vandq_u32(t118[0], t126[0])]);
						if !any(&t118) { break; }
						let t127: R<1> = R([vmulq_u32(x32[0], t124[0])]);
						x32 = R([vbslq_u32(t118[0], t127[0], x32[0])]);
					}
					x33 = t11;
					let t128: R<1>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
						let mut t131 = [0u32; 8];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = core::mem::transmute::<[u32; 8], R<1>>(t131);
					} else {
						t128 = i6014be497089977a(l, lid0, t116, x32);
					}
					let t134 = splat(4u32);
					let t135: R<1> = R([vaddq_u32(t128[0], t134[0])]);
					let t136 = splat(160u32);
					x34 = R([vaddq_u32(t135[0], t136[0])]);
					x35 = (x11.wrapping_add(520usize) as *const u32).read_unaligned();
					x36 = 0u32;
					't137: loop {
						if !(x36 < x35) { break; }
						let t138: R<1>;
						let t139 = bits(&t116);
						if t139.count_ones() <= 2 {
							let mut t140 = [0u32; 8];
							let mut t141 = t139;
							while t141 != 0 {
								let j = t141.trailing_zeros() as usize;
								t141 &= t141 - 1;
								let t142 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 520u32, x36);
								t140[j] = t142;
							}
							t138 = core::mem::transmute::<[u32; 8], R<1>>(t140);
						} else {
							let t143 = if0fc942ef121545b(l, lid0, t116, x11, 520u32, x36);
							t138 = splat(t143);
						}
						let t144: R<1>;
						let t145 = bits(&t116);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 8]>(t138);
							let mut t147 = [0u32; 8];
							let mut t148 = t145;
							while t148 != 0 {
								let j = t148.trailing_zeros() as usize;
								t148 &= t148 - 1;
								let t149 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t146[j]);
								t147[j] = t149;
							}
							t144 = core::mem::transmute::<[u32; 8], R<1>>(t147);
						} else {
							let t150 = splat64(x11 as usize as u64);
							t144 = i8b008846a4031683(l, lid0, t116, t150, t138);
						}
						let t151 = splat(24u32);
						let t152: R<1> = R([vaddq_u32(t144[0], t151[0])]);
						let t153 = ix_on(t116, t152);
						x37 = ld_u32(x11 as *const u8, t153, 1);
						x38 = 1u32;
						let mut t154 = t116;
						loop {
							let t155 = splat(x38);
							let t156: R<1> = R([vcltq_u32(t155[0], x37[0])]);
							t154 = R([vandq_u32(t154[0], t156[0])]);
							if !any(&t154) { break; }
							let mut t157 = Z1;
							let t158: R<1>;
							let t159 = bits(&t154);
							if t159.count_ones() <= 2 {
								let mut t160 = [0u32; 8];
								let mut t161 = t159;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i325f0b5007266986(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t160[j] = vgetq_lane_u32::<0>(t162[0]);
								}
								t158 = core::mem::transmute::<[u32; 8], R<1>>(t160);
							} else {
								t158 = i325f0b5007266986(l, lid0, t154, x11, x14, x18, x36, x38);
							}
							x39 = t158;
							let t163: R<1> = R([vceqq_u32(x39[0], t11[0])]);
							let t164: R<1> = R([vbicq_u32(t154[0], t163[0])]);
							let mut t165: R<1> = t163;
							if any(&t164) {
								let t166: R<1>;
								let t167 = bits(&t164);
								if t167.count_ones() <= 2 {
									let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
									let mut t169 = [0u32; 8];
									let mut t170 = t167;
									while t170 != 0 {
										let j = t170.trailing_zeros() as usize;
										t170 &= t170 - 1;
										let t171 = i3e45e3cada239277(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t168[j]);
										t169[j] = vgetq_lane_u32::<0>(t171[0]);
									}
									t166 = core::mem::transmute::<[u32; 8], R<1>>(t169);
								} else {
									t166 = i6557885f8ded1b3a(l, lid0, t164, x11, x14, x18, x36, x38, x39);
								}
								let t172: R<1> = R([vmvnq_u32(t166[0])]);
								t165 = R([vbslq_u32(t164[0], t172[0], t165[0])]);
							}
							let t173: R<1> = R([vandq_u32(t154[0], t165[0])]);
							if any(&t173) {
								t157 = R([vorrq_u32(t157[0], t173[0])]);
							}
							let t174: R<1> = R([vbicq_u32(vandq_u32(t154[0], live[0]), t157[0])]);
							if any(&t174) {
								let t175 = splat(1u32);
								let t176: R<1> = R([vsubq_u32(x39[0], t175[0])]);
								let t177 = splat(255u32);
								let t178: R<1> = R([vandq_u32(t176[0], t177[0])]);
								let t179 = splat(5u32);
								let t180: R<1> = R([vaddq_u32(t179[0], t178[0])]);
								let t181 = ix_on(t174, t180);
								let t182 = arg1 as *const u32;
								let mut t183 = Z1;
								let t184 = words1(t181);
								t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
								let t185: R<2>;
								let t186 = bits(&t174);
								if t186.count_ones() <= 2 {
									let t187 = core::mem::transmute::<R<1>, [u32; 8]>(t183);
									let mut t188 = [0u32; 16];
									let mut t189 = t186;
									while t189 != 0 {
										let j = t189.trailing_zeros() as usize;
										t189 &= t189 - 1;
										let t190 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t187[j]);
										let t191: u64 = t190 as usize as u64;
										t188[j] = t191 as u32;
										t188[8 + j] = (t191 >> 32) as u32;
									}
									t185 = core::mem::transmute::<[u32; 16], R<2>>(t188);
								} else {
									let t192 = splat64(arg0 as usize as u64);
									t185 = i46ba30499d95dd4a(l, lid0, t174, t192, t183);
								}
								x40 = t185;
								let t193 = addrs_w(x40, t174);
								let t194: R<1>;
								let t195 = bits(&t174);
								if t195.count_ones() <= 2 {
									let t196 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
									let mut t197 = [0u32; 8];
									let mut t198 = t195;
									while t198 != 0 {
										let j = t198.trailing_zeros() as usize;
										t198 &= t198 - 1;
										let t199 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t196[8 + j] as u64) << 32 | t196[j] as u64) as usize as *const u8);
										t197[j] = if t199 { u32::MAX } else { 0 };
									}
									t194 = core::mem::transmute::<[u32; 8], R<1>>(t197);
								} else {
									t194 = i4b7806d9e7fd4f05(l, lid0, t174, x40);
								}
								let mut t200 = Z1;
								let t201: R<1> = R([vandq_u32(t174[0], t194[0])]);
								let t202: R<1> = R([vbicq_u32(t174[0], t194[0])]);
								{
									let t203 = x40 + splat64(332u64);
									let t204: [usize; 8] = core::array::from_fn(|j| t193[j].wrapping_add(332u64 as u64 as usize));
									let t205 = ldj_u32(|j| (t204[j] as *const u8) as *const u8);
									t200 = R([vbslq_u32(t201[0], t205[0], t200[0])]);
								}
								{
									t200 = R([vbslq_u32(t202[0], t11[0], t200[0])]);
								}
								x41 = t200;
								x42 = t117;
								let mut t206 = t174;
								loop {
									let t207 = bits(&t206);
									if t207.count_ones() <= 2 {
										let mut t208 = t207;
										while t208 != 0 {
											let j = t208.trailing_zeros() as usize;
											t208 &= t208 - 1;
											let t209 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
											let mut x41_j: u32 = t209[j];
											let t210 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
											let mut x42_j: u32 = t210[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t211 = words1(x42);
											t211[j] = x42_j as u32;
											x42 = regs1(t211);
										}
										break;
									}
									let t212 = splat(2u32);
									let t213: R<1> = R([vmulq_u32(t212[0], x41[0])]);
									let t214: R<1> = R([vcltq_u32(x42[0], t213[0])]);
									t206 = R([vandq_u32(t206[0], t214[0])]);
									if !any(&t206) { break; }
									let t215: R<1> = R([vmulq_u32(x42[0], t212[0])]);
									x42 = R([vbslq_u32(t206[0], t215[0], x42[0])]);
								}
								let t216 = x33;
								x33 = R([vsubq_u32(x33[0], t174[0])]);
								let t217: R<1> = R([vaddq_u32(x42[0], x41[0])]);
								let t218: R<1> = R([vmulq_u32(t134[0], t217[0])]);
								let t219: R<1> = R([vaddq_u32(x34[0], t218[0])]);
								x34 = R([vbslq_u32(t174[0], t219[0], x34[0])]);
							}
							let t220: R<1> = R([vandq_u32(t154[0], live[0])]);
							let t221 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t222 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t223 = splat(8u32);
					let t224: R<1> = R([vcgtq_u32(x33[0], t223[0])]);
					let t225: R<1> = R([vandq_u32(t116[0], t224[0])]);
					if any(&t225) {
						ib8e5a06b888390a3(l, lid0, t225, x25, arg5, 5u32);
						live = R([vbicq_u32(live[0], t225[0])]);
					}
					let t226: R<1> = R([vandq_u32(t116[0], live[0])]);
					if any(&t226) {
						let t227 = cat_w(lo(x34), Z1);
						let t228 = i33e515bd44c9eac0(l, lid0, t226, arg5, 15u32, t227);
						let t229: R<1> = R([vmvnq_u32(t228[0])]);
						let t230: R<1> = R([vandq_u32(t226[0], t229[0])]);
						{
							live = R([vbicq_u32(live[0], t230[0])]);
						}
						let t231: R<1> = R([vandq_u32(t226[0], live[0])]);
						if any(&t231) {
							let t232: R<2>;
							let t233 = bits(&t231);
							if t233.count_ones() <= 2 {
								let mut t234 = [0u32; 16];
								let mut t235 = t233;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t237: u64 = t236 as usize as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t232 = core::mem::transmute::<[u32; 16], R<2>>(t234);
							} else {
								let t238 = i23fa898e87babca6(l, lid0, t231, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t232 = splat64(t238 as usize as u64);
							}
							x43 = t232;
							let t239 = addrs_w(x43, t231);
							x44 = 0u32;
							let mut t240 = t231;
							loop {
								let t241 = splat(x44);
								let t242: R<1> = R([vcltq_u32(t241[0], x32[0])]);
								t240 = R([vandq_u32(t240[0], t242[0])]);
								if !any(&t240) { break; }
								let t243 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t244: [usize; 8] = core::array::from_fn(|j| t239[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t243, t240, t11);
								let t245: R<1> = R([vandq_u32(t240[0], live[0])]);
								let t246 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t247 = x43 + splat64(320u64);
							let t248: [usize; 8] = core::array::from_fn(|j| t239[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t247, t231, x32);
							let t249: R<1>;
							let t250 = bits(&t231);
							if t250.count_ones() <= 2 {
								let t251 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut t252 = [0u32; 8];
								let mut t253 = t250;
								while t253 != 0 {
									let j = t253.trailing_zeros() as usize;
									t253 &= t253 - 1;
									let t254 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t251[j]);
									t252[j] = t254;
								}
								t249 = core::mem::transmute::<[u32; 8], R<1>>(t252);
							} else {
								t249 = i6014be497089977a(l, lid0, t231, x32);
							}
							let t255: R<1> = R([t249[0]]);
							let t256 = x43 + cat_w(t255, Z1);
							sta_u32(t256, t231, x33);
							x45 = t11;
							let t257: R<1>;
							let t258 = bits(&t231);
							if t258.count_ones() <= 2 {
								let t259 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut t260 = [0u32; 8];
								let mut t261 = t258;
								while t261 != 0 {
									let j = t261.trailing_zeros() as usize;
									t261 &= t261 - 1;
									let t262 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t259[j]);
									t260[j] = t262;
								}
								t257 = core::mem::transmute::<[u32; 8], R<1>>(t260);
							} else {
								t257 = i6014be497089977a(l, lid0, t231, x32);
							}
							let t263: R<1> = R([vaddq_u32(t257[0], t134[0])]);
							x46 = R([vaddq_u32(t263[0], t136[0])]);
							x47 = 0u32;
							't264: loop {
								if !(x47 < x35) { break; }
								let t265: R<1>;
								let t266 = bits(&t231);
								if t266.count_ones() <= 2 {
									let mut t267 = [0u32; 8];
									let mut t268 = t266;
									while t268 != 0 {
										let j = t268.trailing_zeros() as usize;
										t268 &= t268 - 1;
										let t269 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 520u32, x47);
										t267[j] = t269;
									}
									t265 = core::mem::transmute::<[u32; 8], R<1>>(t267);
								} else {
									let t270 = if0fc942ef121545b(l, lid0, t231, x11, 520u32, x47);
									t265 = splat(t270);
								}
								let t271: R<1>;
								let t272 = bits(&t231);
								if t272.count_ones() <= 2 {
									let t273 = core::mem::transmute::<R<1>, [u32; 8]>(t265);
									let mut t274 = [0u32; 8];
									let mut t275 = t272;
									while t275 != 0 {
										let j = t275.trailing_zeros() as usize;
										t275 &= t275 - 1;
										let t276 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t273[j]);
										t274[j] = t276;
									}
									t271 = core::mem::transmute::<[u32; 8], R<1>>(t274);
								} else {
									let t277 = splat64(x11 as usize as u64);
									t271 = i8b008846a4031683(l, lid0, t231, t277, t265);
								}
								let t278 = splat(24u32);
								let t279: R<1> = R([vaddq_u32(t271[0], t278[0])]);
								let t280 = ix_on(t231, t279);
								x48 = ld_u32(x11 as *const u8, t280, 1);
								x49 = 1u32;
								let mut t281 = t231;
								loop {
									let t282 = splat(x49);
									let t283: R<1> = R([vcltq_u32(t282[0], x48[0])]);
									t281 = R([vandq_u32(t281[0], t283[0])]);
									if !any(&t281) { break; }
									let mut t284 = Z1;
									let t285: R<1>;
									let t286 = bits(&t281);
									if t286.count_ones() <= 2 {
										let mut t287 = [0u32; 8];
										let mut t288 = t286;
										while t288 != 0 {
											let j = t288.trailing_zeros() as usize;
											t288 &= t288 - 1;
											let t289 = i325f0b5007266986(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t287[j] = vgetq_lane_u32::<0>(t289[0]);
										}
										t285 = core::mem::transmute::<[u32; 8], R<1>>(t287);
									} else {
										t285 = i325f0b5007266986(l, lid0, t281, x11, x14, x18, x47, x49);
									}
									x50 = t285;
									let t290: R<1> = R([vceqq_u32(x50[0], t11[0])]);
									let t291: R<1> = R([vbicq_u32(t281[0], t290[0])]);
									let mut t292: R<1> = t290;
									if any(&t291) {
										let t293: R<1>;
										let t294 = bits(&t291);
										if t294.count_ones() <= 2 {
											let t295 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
											let mut t296 = [0u32; 8];
											let mut t297 = t294;
											while t297 != 0 {
												let j = t297.trailing_zeros() as usize;
												t297 &= t297 - 1;
												let t298 = i3e45e3cada239277(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t295[j]);
												t296[j] = vgetq_lane_u32::<0>(t298[0]);
											}
											t293 = core::mem::transmute::<[u32; 8], R<1>>(t296);
										} else {
											t293 = i6557885f8ded1b3a(l, lid0, t291, x11, x14, x18, x47, x49, x50);
										}
										let t299: R<1> = R([vmvnq_u32(t293[0])]);
										t292 = R([vbslq_u32(t291[0], t299[0], t292[0])]);
									}
									let t300: R<1> = R([vandq_u32(t281[0], t292[0])]);
									if any(&t300) {
										t284 = R([vorrq_u32(t284[0], t300[0])]);
									}
									let t301: R<1> = R([vbicq_u32(vandq_u32(t281[0], live[0]), t284[0])]);
									if any(&t301) {
										let t302 = splat(1u32);
										let t303: R<1> = R([vsubq_u32(x50[0], t302[0])]);
										let t304 = splat(255u32);
										x51 = R([vandq_u32(t303[0], t304[0])]);
										let t305: R<1>;
										let t306 = bits(&t301);
										if t306.count_ones() <= 2 {
											let t307 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
											let mut t308 = [0u32; 8];
											let mut t309 = t306;
											while t309 != 0 {
												let j = t309.trailing_zeros() as usize;
												t309 &= t309 - 1;
												let t310 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t307[j]);
												t308[j] = t310;
											}
											t305 = core::mem::transmute::<[u32; 8], R<1>>(t308);
										} else {
											t305 = i6014be497089977a(l, lid0, t301, x32);
										}
										let t311: R<1> = R([vaddq_u32(t305[0], t134[0])]);
										let t312 = splat(20u32);
										let t313: R<1> = R([vmulq_u32(t312[0], x45[0])]);
										x52 = R([vaddq_u32(t311[0], t313[0])]);
										let t314 = splat(5u32);
										let t315: R<1> = R([vaddq_u32(t314[0], x51[0])]);
										let t316 = ix_on(t301, t315);
										let t317 = arg1 as *const u32;
										let mut t318 = Z1;
										let t319 = words1(t316);
										t318 = ldj_u32(|j| t317.add(t319[j] as usize) as *const u8);
										let t320: R<2>;
										let t321 = bits(&t301);
										if t321.count_ones() <= 2 {
											let t322 = core::mem::transmute::<R<1>, [u32; 8]>(t318);
											let mut t323 = [0u32; 16];
											let mut t324 = t321;
											while t324 != 0 {
												let j = t324.trailing_zeros() as usize;
												t324 &= t324 - 1;
												let t325 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t322[j]);
												let t326: u64 = t325 as usize as u64;
												t323[j] = t326 as u32;
												t323[8 + j] = (t326 >> 32) as u32;
											}
											t320 = core::mem::transmute::<[u32; 16], R<2>>(t323);
										} else {
											let t327 = splat64(arg0 as usize as u64);
											t320 = i46ba30499d95dd4a(l, lid0, t301, t327, t318);
										}
										x53 = t320;
										let t328 = addrs_w(x53, t301);
										let t329: R<1>;
										let t330 = bits(&t301);
										if t330.count_ones() <= 2 {
											let t331 = core::mem::transmute::<R<2>, [u32; 16]>(x53);
											let mut t332 = [0u32; 8];
											let mut t333 = t330;
											while t333 != 0 {
												let j = t333.trailing_zeros() as usize;
												t333 &= t333 - 1;
												let t334 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t331[8 + j] as u64) << 32 | t331[j] as u64) as usize as *const u8);
												t332[j] = if t334 { u32::MAX } else { 0 };
											}
											t329 = core::mem::transmute::<[u32; 8], R<1>>(t332);
										} else {
											t329 = i4b7806d9e7fd4f05(l, lid0, t301, x53);
										}
										let mut t335 = Z1;
										let t336: R<1> = R([vandq_u32(t301[0], t329[0])]);
										let t337: R<1> = R([vbicq_u32(t301[0], t329[0])]);
										{
											let t338 = x53 + splat64(332u64);
											let t339: [usize; 8] = core::array::from_fn(|j| t328[j].wrapping_add(332u64 as u64 as usize));
											let t340 = ldj_u32(|j| (t339[j] as *const u8) as *const u8);
											t335 = R([vbslq_u32(t336[0], t340[0], t335[0])]);
										}
										{
											t335 = R([vbslq_u32(t337[0], t11[0], t335[0])]);
										}
										x54 = t335;
										x55 = t117;
										let mut t341 = t301;
										loop {
											let t342 = bits(&t341);
											if t342.count_ones() <= 2 {
												let mut t343 = t342;
												while t343 != 0 {
													let j = t343.trailing_zeros() as usize;
													t343 &= t343 - 1;
													let t344 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
													let mut x54_j: u32 = t344[j];
													let t345 = core::mem::transmute::<R<1>, [u32; 8]>(x55);
													let mut x55_j: u32 = t345[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t346 = words1(x55);
													t346[j] = x55_j as u32;
													x55 = regs1(t346);
												}
												break;
											}
											let t347 = splat(2u32);
											let t348: R<1> = R([vmulq_u32(t347[0], x54[0])]);
											let t349: R<1> = R([vcltq_u32(x55[0], t348[0])]);
											t341 = R([vandq_u32(t341[0], t349[0])]);
											if !any(&t341) { break; }
											let t350: R<1> = R([vmulq_u32(x55[0], t347[0])]);
											x55 = R([vbslq_u32(t341[0], t350[0], x55[0])]);
										}
										let t351: R<1> = R([vaddq_u32(x52[0], t11[0])]);
										let t352: R<1> = R([t351[0]]);
										let t353 = x43 + cat_w(t352, Z1);
										sta_u32(t353, t301, x51);
										let t354: R<1> = R([vsubq_u32(x50[0], t302[0])]);
										let t355: R<1> = R([vshlq_u32(t354[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t356: R<1> = R([vaddq_u32(x52[0], t134[0])]);
										let t357: R<1> = R([t356[0]]);
										let t358 = x43 + cat_w(t357, Z1);
										sta_u32(t358, t301, t355);
										let t359: R<1> = R([vaddq_u32(x52[0], t223[0])]);
										let t360: R<1> = R([t359[0]]);
										let t361 = x43 + cat_w(t360, Z1);
										sta_u32(t361, t301, x55);
										let t362 = splat(12u32);
										let t363: R<1> = R([vaddq_u32(x52[0], t362[0])]);
										let t364: R<1> = R([t363[0]]);
										let t365 = x43 + cat_w(t364, Z1);
										sta_u32(t365, t301, x46);
										let t366: R<1> = R([vmulq_u32(t134[0], x55[0])]);
										let t367: R<1> = R([vaddq_u32(x46[0], t366[0])]);
										let t368: R<1> = R([vaddq_u32(x52[0], t117[0])]);
										let t369: R<1> = R([t368[0]]);
										let t370 = x43 + cat_w(t369, Z1);
										sta_u32(t370, t301, t367);
										x56 = 0u32;
										let mut t371 = t301;
										loop {
											let t372 = splat(x56);
											let t373: R<1> = R([vcltq_u32(t372[0], x55[0])]);
											t371 = R([vandq_u32(t371[0], t373[0])]);
											if !any(&t371) { break; }
											let t374 = splat(4u32.wrapping_mul(x56));
											let t375: R<1> = R([vaddq_u32(x46[0], t374[0])]);
											let t376: R<1> = R([t375[0]]);
											let t377 = x43 + cat_w(t376, Z1);
											sta_u32(t377, t371, t11);
											let t378: R<1> = R([vandq_u32(t371[0], live[0])]);
											let t379 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t380: R<1> = R([vaddq_u32(x55[0], x54[0])]);
										let t381: R<1> = R([vmulq_u32(t134[0], t380[0])]);
										let t382: R<1> = R([vaddq_u32(x46[0], t381[0])]);
										x46 = R([vbslq_u32(t301[0], t382[0], x46[0])]);
										let t383 = x45;
										x45 = R([vsubq_u32(x45[0], t301[0])]);
									}
									let t384: R<1> = R([vandq_u32(t281[0], live[0])]);
									let t385 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t386 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t387 = bits(&t231);
							if t387 != 0 {
							    let j = 31 - t387.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t388 = live;
				loop {
					let t389 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t388 = R([vandq_u32(t388[0], t389[0])]);
					if !any(&t388) { break; }
					let mut t390 = Z1;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = iaf85c662b6f1646e(l, lid0, t388, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x59, x17, x18);
						let t391 = splat(4294967295u32);
						let t392: R<1> = R([vcneq_u32(x60[0], t391[0])]);
						let t393: R<1> = R([vandq_u32(t388[0], t392[0])]);
						let mut t394: R<1> = t392;
						if any(&t393) {
							let t395: R<1>;
							let t396 = bits(&t393);
							if t396.count_ones() <= 2 {
								let mut t397 = [0u32; 8];
								let mut t398 = t396;
								while t398 != 0 {
									let j = t398.trailing_zeros() as usize;
									t398 &= t398 - 1;
									let t399 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t397[j] = vgetq_lane_u32::<0>(t399[0]);
								}
								t395 = core::mem::transmute::<[u32; 8], R<1>>(t397);
							} else {
								t395 = i40475e6f4363a50f(l, lid0, t393, x11, x14, x15, x59, x17);
							}
							let t400 = splat(x57);
							let t401: R<1> = R([vceqq_u32(t395[0], t400[0])]);
							t394 = R([vbslq_u32(t393[0], t401[0], t394[0])]);
						}
						let t402: R<1> = R([vandq_u32(t388[0], t394[0])]);
						if any(&t402) {
							let t403: R<1>;
							let t404 = bits(&t402);
							if t404.count_ones() <= 2 {
								let t405 = core::mem::transmute::<R<1>, [u32; 8]>(x60);
								let mut t406 = [0u32; 8];
								let mut t407 = t404;
								while t407 != 0 {
									let j = t407.trailing_zeros() as usize;
									t407 &= t407 - 1;
									let t408 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t405[j]);
									t406[j] = t408;
								}
								t403 = core::mem::transmute::<[u32; 8], R<1>>(t406);
							} else {
								t403 = i13a2fef9f00fbee4(l, lid0, t402, x16, x60);
							}
							let t409: R<1> = R([vaddq_u32(x58[0], t403[0])]);
							x58 = R([vbslq_u32(t402[0], t409[0], x58[0])]);
						}
						let t410 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t411: R<1> = R([vceqq_u32(x58[0], t11[0])]);
					let t412: R<1> = R([vandq_u32(t388[0], t411[0])]);
					if any(&t412) {
						t390 = R([vorrq_u32(t390[0], t412[0])]);
					}
					let t413: R<1> = R([vbicq_u32(vandq_u32(t388[0], live[0]), t390[0])]);
					if any(&t413) {
						let t414: R<2>;
						let t415 = bits(&t413);
						if t415.count_ones() <= 2 {
							let mut t416 = [0u32; 16];
							let mut t417 = t415;
							while t417 != 0 {
								let j = t417.trailing_zeros() as usize;
								t417 &= t417 - 1;
								let t418: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t419 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t418);
								let t420: u64 = t419 as usize as u64;
								t416[j] = t420 as u32;
								t416[8 + j] = (t420 >> 32) as u32;
							}
							t414 = core::mem::transmute::<[u32; 16], R<2>>(t416);
						} else {
							let t421: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t422 = i23fa898e87babca6(l, lid0, t413, arg0, t421);
							t414 = splat64(t422 as usize as u64);
						}
						x61 = i5e3ec8b09dba24e5(l, lid0, t413, t414, x58);
						let t423 = splat(4294967295u32);
						let t424: R<1> = R([vceqq_u32(x61[0], t423[0])]);
						let mut t425 = Z1;
						let t426: R<1> = R([vandq_u32(t413[0], t424[0])]);
						let t427: R<1> = R([vbicq_u32(t413[0], t424[0])]);
						{
							let t428 = splat(268435455u32);
							t425 = R([vbslq_u32(t426[0], t428[0], t425[0])]);
						}
						{
							t425 = R([vbslq_u32(t427[0], x61[0], t425[0])]);
						}
						x62 = t425;
						x63 = 0u32;
						let mut t429 = t413;
						loop {
							let t430 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t429 = R([vandq_u32(t429[0], t430[0])]);
							if !any(&t429) { break; }
							let mut t431 = Z1;
							x64 = iaf85c662b6f1646e(l, lid0, t429, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x63, x17, x18);
							let t432: R<1> = R([vceqq_u32(x64[0], t423[0])]);
							let t433: R<1> = R([vbicq_u32(t429[0], t432[0])]);
							let mut t434: R<1> = t432;
							if any(&t433) {
								let t435: R<1>;
								let t436 = bits(&t433);
								if t436.count_ones() <= 2 {
									let mut t437 = [0u32; 8];
									let mut t438 = t436;
									while t438 != 0 {
										let j = t438.trailing_zeros() as usize;
										t438 &= t438 - 1;
										let t439 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t437[j] = vgetq_lane_u32::<0>(t439[0]);
									}
									t435 = core::mem::transmute::<[u32; 8], R<1>>(t437);
								} else {
									t435 = i40475e6f4363a50f(l, lid0, t433, x11, x14, x15, x63, x17);
								}
								let t440 = splat(x57);
								let t441: R<1> = R([vcneq_u32(t435[0], t440[0])]);
								t434 = R([vbslq_u32(t433[0], t441[0], t434[0])]);
							}
							let t442: R<1> = R([vbicq_u32(t429[0], t434[0])]);
							let mut t443: R<1> = t434;
							if any(&t442) {
								let t444: R<1>;
								let t445 = bits(&t442);
								if t445.count_ones() <= 2 {
									let t446 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
									let mut t447 = [0u32; 8];
									let mut t448 = t445;
									while t448 != 0 {
										let j = t448.trailing_zeros() as usize;
										t448 &= t448 - 1;
										let t449 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t446[j]);
										t447[j] = t449;
									}
									t444 = core::mem::transmute::<[u32; 8], R<1>>(t447);
								} else {
									t444 = i13a2fef9f00fbee4(l, lid0, t442, x16, x64);
								}
								let t450: R<1> = R([vceqq_u32(t444[0], t11[0])]);
								t443 = R([vbslq_u32(t442[0], t450[0], t443[0])]);
							}
							let t451: R<1> = R([vandq_u32(t429[0], t443[0])]);
							if any(&t451) {
								t431 = R([vorrq_u32(t431[0], t451[0])]);
							}
							let t452: R<1> = R([vbicq_u32(vandq_u32(t429[0], live[0]), t431[0])]);
							if any(&t452) {
								let t453 = splat(4u32);
								let t454: R<1> = R([vmulq_u32(t453[0], x64[0])]);
								let t455 = splat(3u32);
								let t456: R<1> = R([vaddq_u32(t454[0], t455[0])]);
								let t457: R<1> = R([vmulq_u32(t453[0], t456[0])]);
								let t458 = splat(384u32);
								let t459: R<1> = R([vaddq_u32(t458[0], t457[0])]);
								let t460 = words1(t459);
								stj_u32(t452, x62, |j| (x16 as *mut u8).add(t460[j] as usize * 1));
								let t461 = splat(268435455u32);
								let t462: R<1> = R([vcneq_u32(x62[0], t461[0])]);
								let t463: R<1> = R([vandq_u32(t452[0], t462[0])]);
								if any(&t463) {
									let t464: R<1>;
									let t465 = bits(&t463);
									if t465.count_ones() <= 2 {
										let t466 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
										let mut t467 = [0u32; 8];
										let mut t468 = t465;
										while t468 != 0 {
											let j = t468.trailing_zeros() as usize;
											t468 &= t468 - 1;
											let t469 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t466[j]);
											t467[j] = t469;
										}
										t464 = core::mem::transmute::<[u32; 8], R<1>>(t467);
									} else {
										t464 = i13a2fef9f00fbee4(l, lid0, t463, x16, x64);
									}
									let t470: R<1> = R([vaddq_u32(x62[0], t464[0])]);
									x62 = R([vbslq_u32(t463[0], t470[0], x62[0])]);
									let t471: R<1>;
									let t472 = bits(&t463);
									if t472.count_ones() <= 2 {
										let t473 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
										let mut t474 = [0u32; 8];
										let mut t475 = t472;
										while t475 != 0 {
											let j = t475.trailing_zeros() as usize;
											t475 &= t475 - 1;
											let t476 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t473[j]);
											t474[j] = t476;
										}
										t471 = core::mem::transmute::<[u32; 8], R<1>>(t474);
									} else {
										t471 = i13a2fef9f00fbee4(l, lid0, t463, x16, x64);
									}
									let t477: R<1> = R([t471[0]]);
									let t478 = x22 + cat_w(t477, Z1);
									x22 = R(core::array::from_fn(|r| vbslq_u32(t463[0], t478[r], x22[r])));
								}
							}
							let t479: R<1> = R([vandq_u32(t429[0], live[0])]);
							let t480 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t481: R<1> = R([vandq_u32(t388[0], live[0])]);
					let t482 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t483 = live;
				loop {
					let t484 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t483 = R([vandq_u32(t483[0], t484[0])]);
					if !any(&t483) { break; }
					let mut t485 = Z1;
					let t486: R<1>;
					let t487 = bits(&t483);
					if t487.count_ones() <= 2 {
						let mut t488 = [0u32; 8];
						let mut t489 = t487;
						while t489 != 0 {
							let j = t489.trailing_zeros() as usize;
							t489 &= t489 - 1;
							let t490 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t488[j] = vgetq_lane_u32::<0>(t490[0]);
						}
						t486 = core::mem::transmute::<[u32; 8], R<1>>(t488);
					} else {
						t486 = i266138b07be78a8d(l, lid0, t483, x11, x14, x15, x65, x17, x18);
					}
					let t491 = splat(4294967295u32);
					let t492: R<1> = R([vceqq_u32(t486[0], t491[0])]);
					let t493: R<1> = R([vbicq_u32(t483[0], t492[0])]);
					let mut t494: R<1> = t492;
					if any(&t493) {
						let t495: R<1>;
						let t496 = bits(&t493);
						if t496.count_ones() <= 2 {
							let mut t497 = [0u32; 8];
							let mut t498 = t496;
							while t498 != 0 {
								let j = t498.trailing_zeros() as usize;
								t498 &= t498 - 1;
								let t499 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t497[j] = vgetq_lane_u32::<0>(t499[0]);
							}
							t495 = core::mem::transmute::<[u32; 8], R<1>>(t497);
						} else {
							t495 = iac4933a38f1421b1(l, lid0, t493, x11, x14, x15, x65, x17);
						}
						let t500: R<1> = R([vmvnq_u32(t495[0])]);
						t494 = R([vbslq_u32(t493[0], t500[0], t494[0])]);
					}
					let t501: R<1> = R([vandq_u32(t483[0], t494[0])]);
					if any(&t501) {
						t485 = R([vorrq_u32(t485[0], t501[0])]);
					}
					let t502: R<1> = R([vbicq_u32(vandq_u32(t483[0], live[0]), t485[0])]);
					if any(&t502) {
						let t503 = splat(1610612736u32);
						let t504: R<1> = R([vorrq_u32(t503[0], x24[0])]);
						let t505: R<1>;
						let t506 = bits(&t502);
						if t506.count_ones() <= 2 {
							let mut t507 = [0u32; 8];
							let mut t508 = t506;
							while t508 != 0 {
								let j = t508.trailing_zeros() as usize;
								t508 &= t508 - 1;
								let t509 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t507[j] = t509;
							}
							t505 = core::mem::transmute::<[u32; 8], R<1>>(t507);
						} else {
							let t510 = ida1ddee9d697f8f3(l, lid0, t502, x15, x65, 3u32);
							t505 = splat(t510);
						}
						let t511 = words1(t505);
						stj_u32(t502, t504, |j| (x15 as *mut u8).add(t511[j] as usize * 1));
						let t512 = x24;
						x24 = R([vsubq_u32(x24[0], t502[0])]);
					}
					let t513: R<1> = R([vandq_u32(t483[0], live[0])]);
					let t514 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t515 = bits(&live);
				if t515 != 0 {
				    let j = 31 - t515.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x24)[j]);
				}
				x66 = 0u32;
				let mut t516 = live;
				loop {
					let t517 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t516 = R([vandq_u32(t516[0], t517[0])]);
					if !any(&t516) { break; }
					let mut t518 = Z1;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t519: R<1>;
						let t520 = bits(&t516);
						if t520.count_ones() <= 2 {
							let mut t521 = [0u32; 8];
							let mut t522 = t520;
							while t522 != 0 {
								let j = t522.trailing_zeros() as usize;
								t522 &= t522 - 1;
								let t523 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t521[j] = vgetq_lane_u32::<0>(t523[0]);
							}
							t519 = core::mem::transmute::<[u32; 8], R<1>>(t521);
						} else {
							t519 = i266138b07be78a8d(l, lid0, t516, x11, x14, x15, x68, x17, x18);
						}
						let t524 = splat(x66);
						let t525: R<1> = R([vceqq_u32(t519[0], t524[0])]);
						let t526: R<1> = R([vandq_u32(t516[0], t525[0])]);
						let mut t527: R<1> = t525;
						if any(&t526) {
							let t528: R<1>;
							let t529 = bits(&t526);
							if t529.count_ones() <= 2 {
								let mut t530 = [0u32; 8];
								let mut t531 = t529;
								while t531 != 0 {
									let j = t531.trailing_zeros() as usize;
									t531 &= t531 - 1;
									let t532 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t530[j] = vgetq_lane_u32::<0>(t532[0]);
								}
								t528 = core::mem::transmute::<[u32; 8], R<1>>(t530);
							} else {
								t528 = iac4933a38f1421b1(l, lid0, t526, x11, x14, x15, x68, x17);
							}
							let t533: R<1> = R([vmvnq_u32(t528[0])]);
							t527 = R([vbslq_u32(t526[0], t533[0], t527[0])]);
						}
						let t534: R<1> = R([vandq_u32(t516[0], t527[0])]);
						{
							let t535 = x67;
							x67 = R([vsubq_u32(x67[0], t534[0])]);
						}
						let t536 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t537: R<1> = R([vceqq_u32(x67[0], t11[0])]);
					let t538: R<1> = R([vandq_u32(t516[0], t537[0])]);
					if any(&t538) {
						t518 = R([vorrq_u32(t518[0], t538[0])]);
					}
					let t539: R<1> = R([vbicq_u32(vandq_u32(t516[0], live[0]), t518[0])]);
					if any(&t539) {
						let t540: R<2>;
						let t541 = bits(&t539);
						if t541.count_ones() <= 2 {
							let mut t542 = [0u32; 16];
							let mut t543 = t541;
							while t543 != 0 {
								let j = t543.trailing_zeros() as usize;
								t543 &= t543 - 1;
								let t544: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t545 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t544);
								let t546: u64 = t545 as usize as u64;
								t542[j] = t546 as u32;
								t542[8 + j] = (t546 >> 32) as u32;
							}
							t540 = core::mem::transmute::<[u32; 16], R<2>>(t542);
						} else {
							let t547: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t548 = i23fa898e87babca6(l, lid0, t539, arg0, t547);
							t540 = splat64(t548 as usize as u64);
						}
						x69 = i5e3ec8b09dba24e5(l, lid0, t539, t540, x67);
						let t549 = splat(4294967295u32);
						let t550: R<1> = R([vceqq_u32(x69[0], t549[0])]);
						let mut t551 = Z1;
						let t552: R<1> = R([vandq_u32(t539[0], t550[0])]);
						let t553: R<1> = R([vbicq_u32(t539[0], t550[0])]);
						{
							let t554 = splat(268435455u32);
							t551 = R([vbslq_u32(t552[0], t554[0], t551[0])]);
						}
						{
							t551 = R([vbslq_u32(t553[0], x69[0], t551[0])]);
						}
						x70 = t551;
						x71 = 0u32;
						let mut t555 = t539;
						loop {
							let t556 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t555 = R([vandq_u32(t555[0], t556[0])]);
							if !any(&t555) { break; }
							let mut t557 = Z1;
							let t558: R<1>;
							let t559 = bits(&t555);
							if t559.count_ones() <= 2 {
								let mut t560 = [0u32; 8];
								let mut t561 = t559;
								while t561 != 0 {
									let j = t561.trailing_zeros() as usize;
									t561 &= t561 - 1;
									let t562 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t560[j] = vgetq_lane_u32::<0>(t562[0]);
								}
								t558 = core::mem::transmute::<[u32; 8], R<1>>(t560);
							} else {
								t558 = i266138b07be78a8d(l, lid0, t555, x11, x14, x15, x71, x17, x18);
							}
							let t563 = splat(x66);
							let t564: R<1> = R([vcneq_u32(t558[0], t563[0])]);
							let t565: R<1> = R([vbicq_u32(t555[0], t564[0])]);
							let mut t566: R<1> = t564;
							if any(&t565) {
								let t567: R<1>;
								let t568 = bits(&t565);
								if t568.count_ones() <= 2 {
									let mut t569 = [0u32; 8];
									let mut t570 = t568;
									while t570 != 0 {
										let j = t570.trailing_zeros() as usize;
										t570 &= t570 - 1;
										let t571 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t569[j] = vgetq_lane_u32::<0>(t571[0]);
									}
									t567 = core::mem::transmute::<[u32; 8], R<1>>(t569);
								} else {
									t567 = iac4933a38f1421b1(l, lid0, t565, x11, x14, x15, x71, x17);
								}
								t566 = R([vbslq_u32(t565[0], t567[0], t566[0])]);
							}
							let t572: R<1> = R([vandq_u32(t555[0], t566[0])]);
							if any(&t572) {
								t557 = R([vorrq_u32(t557[0], t572[0])]);
							}
							let t573: R<1> = R([vbicq_u32(vandq_u32(t555[0], live[0]), t557[0])]);
							if any(&t573) {
								let t574 = splat(1610612736u32);
								let t575: R<1> = R([vorrq_u32(t574[0], x70[0])]);
								let t576: R<1>;
								let t577 = bits(&t573);
								if t577.count_ones() <= 2 {
									let mut t578 = [0u32; 8];
									let mut t579 = t577;
									while t579 != 0 {
										let j = t579.trailing_zeros() as usize;
										t579 &= t579 - 1;
										let t580 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t578[j] = t580;
									}
									t576 = core::mem::transmute::<[u32; 8], R<1>>(t578);
								} else {
									let t581 = ida1ddee9d697f8f3(l, lid0, t573, x15, x71, 3u32);
									t576 = splat(t581);
								}
								let t582 = words1(t576);
								stj_u32(t573, t575, |j| (x15 as *mut u8).add(t582[j] as usize * 1));
								let t583 = splat(268435455u32);
								let t584: R<1> = R([vcneq_u32(x70[0], t583[0])]);
								let t585: R<1> = R([vandq_u32(t573[0], t584[0])]);
								{
									let t586 = x70;
									x70 = R([vsubq_u32(x70[0], t585[0])]);
									let t587 = x22 + splat64(1u64);
									let t588 = x22;
									x22 = R(core::array::from_fn(|r| vbslq_u32(t585[0], t587[r], x22[r])));
								}
							}
							let t589: R<1> = R([vandq_u32(t555[0], live[0])]);
							let t590 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t591: R<1> = R([vandq_u32(t516[0], live[0])]);
					let t592 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t593 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t594 = core::mem::transmute::<R<2>, [u32; 16]>(t593);
				let t595 = bits(&live);
				if t595 != 0 { let j = 31 - t595.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t594[8 + j] as u64) << 32 | t594[j] as u64); }
			}
		}
	}
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ce9d5c0b08a4d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2d4e6b8164d9b14(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 88);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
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
				let t18 = id0b07d7c33c54756(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i520f3b4e29864296(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 88);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 8], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = iad0c2c044dc34e3e(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 8], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 8], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `chains_names_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ea4e5462b565cd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = ib8ff27fd109c0e5d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ff27fd109c0e5d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fx_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2eafda16d6e3230(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t4, 88);
	let t6: R<1> = R([vceqq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], t0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `wave_retract_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie31c60c43dcf6d2f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: bool = false;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x27: u32 = 0;
	let [mut x25, mut x26] = [Z1; 2];
	let mut x21 = Z2;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i95883d5f5c3defea(l, lid0, live, x12);
		if ((x14) == (4u32)) {
			let mut t11: bool = (x12.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t11 {
				t11 = (x12.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t11 {
				return;
			}
			x16 = (x12.wrapping_add(364usize) as *const u32).read_unaligned();
			x17 = (x12.wrapping_add(368usize) as *const u32).read_unaligned();
			x18 = 0u32;
			loop {
				if !(x18 < x15) { break; }
				x19 = (x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x20 = (x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				let mut t12: bool = x16 == 1u32;
				if t12 {
					t12 = x19 == 1u32;
				}
				let mut t13: bool = t12;
				if t13 {
					t13 = (x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x17;
				}
				if t13 {
					let t14: u32;
					if x20 {
						t14 = 2u32;
					} else {
						t14 = 5u32;
					}
					(x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t14);
				} else {
					let mut t15: bool = x16 == 2u32;
					if t15 {
						t15 = x19 == 3u32;
					}
					let mut t16: bool = t15;
					if t16 {
						t16 = x20;
					}
					if t16 {
						(x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t17 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		x21 = splat64(0u64);
		x22 = 0u32;
		't18: loop {
			if !(x22 < 8u32) { break; }
			't19: {
				x23 = 0u32;
				x24 = 0u32;
				loop {
					if !(x24 < x15) { break; }
					let t20 = ic9750fd86458a92d(l, lid0, live, x11, x12, x24, x13, x14);
					if ((t20) == (x22)) {
						let t21 = x23;
						x23 = x23.wrapping_add(1u32);
					}
					let t22 = x24;
					x24 = x24.wrapping_add(1u32);
				}
				if ((x23) == (0u32)) {
					break 't19;
				}
				let t23: u32 = (arg1.wrapping_add((2u32.wrapping_add(x22) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, t23);
				x25 = i96a440e2de3aaf62(l, lid0, live, t24, x23);
				let t25 = splat(4294967295u32);
				let t26: R<1> = R([vceqq_u32(x25[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(live[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(live[0], t26[0])]);
				{
					let t30 = splat(268435455u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					t27 = R([vbslq_u32(t29[0], x25[0], t27[0])]);
				}
				x26 = t27;
				x27 = 0u32;
				't31: loop {
					if !(x27 < x15) { break; }
					't32: {
						let t33 = ic9750fd86458a92d(l, lid0, live, x11, x12, x27, x13, x14);
						if ((t33) != (x22)) {
							break 't32;
						}
						let t34 = bits(&live);
						if t34 != 0 {
						    let j = 31 - t34.leading_zeros() as usize;
						    (x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x27).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x26)[j]);
						}
						let t35 = splat(268435455u32);
						let t36: R<1> = R([vcneq_u32(x26[0], t35[0])]);
						let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
						{
							let t38 = x26;
							x26 = R([vsubq_u32(x26[0], t37[0])]);
							let t39 = x21 + splat64(1u64);
							let t40 = x21;
							x21 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t39[r], x21[r])));
						}
					}
					let t41 = x27;
					x27 = x27.wrapping_add(1u32);
				}
			}
			let t42 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t43 = splat64((x12.wrapping_add(344usize) as *const u64).read_unaligned()) + x21;
		let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
		let t45 = bits(&live);
		if t45 != 0 { let j = 31 - t45.leading_zeros() as usize; (x12.wrapping_add(344usize) as *mut u64).write_unaligned((t44[8 + j] as u64) << 32 | t44[j] as u64); }
	}
}

/// `ukl_atomic_exchange`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie38ad06321b9039b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let mut t2 = [0u32; 8];
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).swap(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0))]);
	return res;
}

/// `cand_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f357bca6a85e80(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = iccf92246b536d40a(l, lid0, t6, arg0, x3);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
			} else {
				let t15 = ib1c631c7e82f2595(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t6[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = idb4b9e528d8d3007(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20: R<1> = R([vcltq_u32(x6[0], t19[0])]);
				let mut t21 = Z1;
				let t22: R<1> = R([vandq_u32(t17[0], t20[0])]);
				let t23: R<1> = R([vbicq_u32(t17[0], t20[0])]);
				{
					t21 = R([vbslq_u32(t22[0], x6[0], t21[0])]);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
				}
				res = R([vbslq_u32(t17[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t25: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t25) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f59bb709e17b41(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	res = lda_u32(t1, live);
	return res;
}

/// `consolidate_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3fb47429be41937(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i60e4fcb998168fd8(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vmvnq_u32(t20[0])]);
	let mut t22: R<1> = t20;
	if any(&t21) {
		let t23: R<1>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = core::mem::transmute::<[u32; 8], R<1>>(t25);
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
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t31 = i8529fe52b165be2c(l, lid0, live, t29, t15.as_ptr(), t30);
		idb2edcc7d3c94492(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t31.as_ptr(), 3u32, arg5);
		let t32 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t32) {
			let t33 = i78f67fed557d87ff(l, lid0, live, t15.as_ptr(), x17);
			ib37bb9af0327c48c(l, lid0, live, x17, t33.as_ptr(), arg5);
		}
		let t34 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t34) {
			let t35 = i78f67fed557d87ff(l, lid0, live, t15.as_ptr(), x17);
			i8112210e92a1cc94(l, lid0, live, t15.as_ptr(), x17, t35.as_ptr(), arg5);
		}
	}
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4101cf0783ba592(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = i218fe4c6db533ea3(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `wv_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4128d52277bfd6d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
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
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t10 = [0u32; 8];
				let mut t11 = t7;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = i4340704f39043bdc(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
					t10[j] = vgetq_lane_u32::<0>(t12[0]);
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
			} else {
				t6 = i2089b3824962714d(l, lid0, t5, x0, x2);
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

/// `delta_r64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie42f93f679a6950a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[1]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	for j in 0..8 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<1> = R([vld1q_u32(t2xl.as_ptr().add(0))]);
	let t4: R<1> = R([vld1q_u32(t2xh.as_ptr().add(0))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `merge_ranks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4520d9793de8d5e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib593f34075ff0641(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24: R<1> = R([vcltq_u32(t0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			i98e979c636027c15(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27: R<1> = R([vcltq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i86bfd904adce98a5(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<1>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<1>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i722995c195125eb2(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				t40 = ibaf11408bb982f28(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48: R<1> = R([vmulq_u32(t47[0], t40[0])]);
			let t49: R<1> = R([vaddq_u32(t32[0], t48[0])]);
			let t50: R<1> = R([t49[0]]);
			let t51 = t30 + cat_w(t50, Z1);
			sta_u32(t51, t28, t0);
		}
		let t52 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58: R<1> = R([vaddq_u32(t54[0], t57[0])]);
		let t59 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vcltq_u32(t0[0], t60[0])]);
		let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = id7d19b2a821f1be8(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = ic71b905d35ba6aeb(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = i968918f44c0d92e5(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = i968918f44c0d92e5(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75: R<1> = R([vaddq_u32(t71[0], t74[0])]);
			let t76: R<1>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = ibb398414e703c345(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = core::mem::transmute::<[u32; 8], R<1>>(t78);
			} else {
				t76 = iea67eccbc5506dda(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82: R<1> = R([vmulq_u32(t75[0], t76[0])]);
			let t83 = i9ad87c1796635ff3(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
			let t86: R<1> = R([vaddq_u32(t66[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t64 + cat_w(t87, Z1);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `ch_pattern_hash`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie46e91091797adb7(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie49a6f64311e5dfe(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = i293ef0e0d0148e6a(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

