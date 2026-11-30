//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `scan_gather`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21138aa36029a71b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: u32, x5: *const u8, x6: u32, x7: u32, arg8: *const u8) -> u64 {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14_0, mut x14_4] = [Z1; 3];
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x9 = 0u32;
	let t0 = splat(x4);
	x10 = i1f7bb67239c20698(l, lid0, live, t0, x6, arg8);
	x11 = i1f7bb67239c20698(l, lid0, live, x3, x6, arg8);
	loop {
		let mut t1: bool = x9 < x7;
		if t1 {
			t1 = x10 < x11;
		}
		if !t1 { break; }
		x12 = x6.wrapping_add(x10);
		let t2 = iota(x12);
		let t3: R<1> = R([vcltq_u32(t2[0], x3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		let mut t5: R<1> = t3;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t9 = [0u32; 16];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = ie95a475b318d255a(l, lid0, x0, x1, t8[j], x12.wrapping_add(j as u32));
					t9[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t9);
			} else {
				t6 = i154086c9c65c061e(l, lid0, t4, x0, x1, x2, t2);
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x13 = t5;
		let mut t12 = Z1;
		let t13: R<1> = R([vandq_u32(live[0], x13[0])]);
		let t14: R<1> = R([vbicq_u32(live[0], x13[0])]);
		{
			let t15 = splat(1u32);
			t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
		}
		{
			let t16 = Z1;
			t12 = R([vbslq_u32(t14[0], t16[0], t12[0])]);
		}
		let t17 = ic28e8299ae6df8b2(l, lid0, live, t12, x6, x7, arg8);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		x14_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t19, 8);
		let t20 = ix_on(live, t18);
		x14_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t20, 8);
		let t21 = splat(x9);
		let t22: R<1> = R([vaddq_u32(t21[0], x14_0[0])]);
		let t23 = splat(x7);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(x13[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		{
			let t27 = splat(x9);
			let t28: R<1> = R([vaddq_u32(t27[0], x14_0[0])]);
			let t29 = words1(t28);
			stj_u32(t26, t2, |j| (x5 as *mut u32).add(t29[j] as usize) as *mut u8);
		}
		let t30 = splat(x9);
		let t31: R<1> = R([vaddq_u32(t30[0], x14_0[0])]);
		let t32 = splat(x7);
		let t33: R<1> = R([vcgeq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(x13[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			t35 = R([vbslq_u32(t36[0], t2[0], t35[0])]);
		}
		{
			let t38 = splat(4294967295u32);
			t35 = R([vbslq_u32(t37[0], t38[0], t35[0])]);
		}
		x15 = i84c8f47fe652d41b(l, lid0, live, t35, x6, x7, arg8);
		let t39: u32;
		if ((x15) != (4294967295u32)) {
			t39 = x15;
		} else {
			let t40: u32;
			if (((x10).wrapping_add(x7)) < (x11)) {
				t40 = x10.wrapping_add(x7);
			} else {
				t40 = x11;
			}
			t39 = t40;
		}
		let t41 = splat(t39);
		x10 = i1f7bb67239c20698(l, lid0, live, t41, x6, arg8);
		let t42 = splat(x9);
		let t43: R<1> = R([vaddq_u32(t42[0], x14_4[0])]);
		let t44 = splat(x7);
		let t45: R<1> = R([vcltq_u32(t43[0], t44[0])]);
		let mut t46 = Z1;
		let t47: R<1> = R([vandq_u32(live[0], t45[0])]);
		let t48: R<1> = R([vbicq_u32(live[0], t45[0])]);
		{
			let t49 = splat(x9);
			let t50: R<1> = R([vaddq_u32(t49[0], x14_4[0])]);
			t46 = R([vbslq_u32(t47[0], t50[0], t46[0])]);
		}
		{
			let t51 = splat(x7);
			t46 = R([vbslq_u32(t48[0], t51[0], t46[0])]);
		}
		x9 = i1f7bb67239c20698(l, lid0, live, t46, x6, arg8);
	}
	i20df2760bcb5ce2d(l, lid0, live);
	res = (x10 as u64).wrapping_shl(32u64 as u32) | (x9 as u64);
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i211a70d81bde2a6a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i89862a7674892ff4(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22823a5c67be5cdd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i473e781f0a81c436(l, lid0, live, x0, x1, x2);
	if ((x3) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = id4ac1e30dc559dc0(l, lid0, live, x0, x3);
	x4 = i38ba6b1394624347(l, lid0, live, t0.as_ptr(), x2);
	x5 = x1;
	let mut t1 = live;
	loop {
		let t2 = splat(if x5 != x3 { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		let t3 = id4ac1e30dc559dc0(l, lid0, t1, x0, x5);
		let t4 = splat(x2);
		let t5 = iace4471af5b8708d(l, lid0, t1, t3.as_ptr(), x4, t4);
		let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t8: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t8) {
			x5 = (t3.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		}
		let t9: R<1> = R([vandq_u32(t1[0], live[0])]);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232915115eac4db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 40u32);
	let t1 = icf82ceb38bc2948b(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 4u32);
	x5 = i5a8e63d4f8652547(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = icf82ceb38bc2948b(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2359ab7ea0ed9f54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `clif_t_mask`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d466352d98c3fc(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23fa898e87babca6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i063dfadfd87d1465(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i249c4953d3a9409b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 4160];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z1; 5];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = ifefbf39883f20e02(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z1;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i76edd25a652fc16c(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i34e236439b74fc04(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = R([vaddq_u32(x21[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		t21 = R([vandq_u32(t21[0], t24[0])]);
		if !any(&t21) { break; }
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 32];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[16 + j] = (t30 >> 32) as u32;
			}
			t25 = core::mem::transmute::<[u32; 32], R<2>>(t27);
		} else {
			t25 = i76edd25a652fc16c(l, lid0, t21, x16, x22);
		}
		let t31 = i34e236439b74fc04(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32: R<1> = R([vaddq_u32(x21[0], t31[0])]);
		x21 = R([vbslq_u32(t21[0], t32[0], x21[0])]);
		let t33: R<1> = R([vandq_u32(t21[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x21);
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
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		if any(&t43) {
			let t46: R<2>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 32];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[16 + j] = (t51 >> 32) as u32;
				}
				t46 = core::mem::transmute::<[u32; 32], R<2>>(t48);
			} else {
				t46 = i76edd25a652fc16c(l, lid0, t43, x16, x26);
			}
			let t52 = i34e236439b74fc04(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = R([vbslq_u32(t43[0], t52[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		x27 = t44;
		let t53 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		if any(&t55) {
			let t56: R<2>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 32];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[16 + j] = (t61 >> 32) as u32;
				}
				t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
			} else {
				t56 = i76edd25a652fc16c(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63: R<1> = R([vaddq_u32(t62[0], x24[0])]);
			let t64: R<1> = R([vaddq_u32(t63[0], x28_0[0])]);
			let t65 = i34e236439b74fc04(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e21c856eda1733(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i4980fabf12b12467(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2505a5f0729a1294(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6fc9e7a31181365f(l, lid0, live, x0, x1, x2);
	let t1 = i64c15a4f7fd4d551(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `phase_ixmarks`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25432885782b10cc(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0).unwrap_or(0);
	x6 = x4.checked_rem(a0).unwrap_or(0);
	x7 = ib3d2cb72f158fd81(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = icee69bb5ece9cecd(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	x9 = (a1.wrapping_add((a2.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u64).read_unaligned();
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	x10 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul((x9 as u32) & a3.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	x11 = (x9.wrapping_shr(32u64 as u32) as u32) & (!1u32);
	x12 = x6;
	't2: loop {
		let mut t3: bool = x12 > x10;
		if t3 {
			t3 = x12.wrapping_add(8u32) > x6;
		}
		if !t3 { break; }
		't4: {
			x13 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a0).wrapping_add(x12).wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
			if ((((((((a1.wrapping_add((((a2).wrapping_add((8u32).wrapping_mul(x13))) as u64) as usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32)) & (!(1u32)))) != (x11)) {
				break 't4;
			}
			let t5: u32 = (x2.wrapping_add(4usize).wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t6 = i7e4b655707ba4814(l, lid0, splat(u32::MAX), x0, a4, x13.checked_rem(a0).unwrap_or(0), x8.checked_rem(a0).unwrap_or(0), x2.wrapping_add(24usize).wrapping_add((x5 as u64).wrapping_mul(32u64) as usize), t5);
			if any(&t6) {
				let t7: R<1>;
				let t8 = bits(&t6);
				if t8.count_ones() <= 2 {
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(48u32), 4u32);
						t9[j] = t11;
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
				} else {
					let t12 = idbd574e8f70b9cd0(l, lid0, t6, x0, x7.wrapping_add(48u32), 4u32);
					t7 = splat(t12);
				}
				let t13 = splat(4u32.wrapping_mul(x6));
				let t14: R<1> = R([vaddq_u32(t7[0], t13[0])]);
				let t15 = ix_on(t6, t14);
				let t16 = ld_u32(x0 as *const u8, t15, 1);
				let t17 = splat(1u32);
				let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
				let t19 = words1(t14);
				stj_u32(t6, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
			}
			break 't2;
		}
		let t20 = x12;
		x12 = x12.wrapping_sub(1u32);
	}
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i262ff3503ab42418(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ibb63414ee8087003(l, lid0, live, x0, x1, x2);
	let t0 = i2505a5f0729a1294(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `merge_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26458fd2eb05a998(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i675fd771e3c8012d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21: R<1> = R([vmulq_u32(t18[0], t20[0])]);
		let t22 = id1fd849bef5655f9(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i31094903b6b44f74(l, lid0, live, t13.as_ptr());
		let t24 = splat(t23);
		let t25: R<1> = R([vcltq_u32(t0[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			i40a8fff316828e6c(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
			i7986318807aae99c(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
		}
		let t27 = i675fd771e3c8012d(l, lid0, live, t11.as_ptr());
		let t28 = ix_on(live, t16);
		let t29 = ld_u32((t27.as_ptr() as *const u8) as *const u8, t28, 184);
		let t30 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t31 = splat(t30);
		let t32: R<1> = R([vmulq_u32(t29[0], t31[0])]);
		let t33: R<1> = R([vcltq_u32(t0[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = if60a7a001d938891(l, lid0, t34, t11.as_ptr(), x13);
			let t36 = bits(&t34);
			if t36.count_ones() <= 2 {
				let mut t37 = t36;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t39: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					ib18f7c95aa2e02fa(l, lid0, x13, t38, t39, x10.wrapping_add(j as u32));
				}
			} else {
				ic36f6d1055380278(l, lid0, t34, x13, t22.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i271da68351cb5484(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i061bd83fd2f3be87(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i061bd83fd2f3be87(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_sort_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28103d431f630f54(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i1b035fb820fbecc2(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `consolidate_passes_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2834e5a2c8a0a279(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ia4a1ab86f8177c7b(l, lid0, live, x7_0, 12u32, x6_36);
	return res;
}

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i283942dd52ea3fda(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i33913ec16f0e851f(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t4[0], vdupq_n_s32(-1))]);
		let t5: R<2>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t8 = [0u32; 32];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[16 + j] = vgetq_lane_u32::<0>(t10[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z1;
			t5 = ifcc406ae282bdf4e(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14: R<1> = R([vandq_u32(t2[0], t13[0])]);
		{
			let t15 = splat(1u32);
			let t16: R<1> = R([vaddq_u32(x5[0], t15[0])]);
			x2 = R([vbslq_u32(t14[0], t16[0], x2[0])]);
		}
		let t17: R<1> = R([vbicq_u32(t2[0], t13[0])]);
		{
			x3 = R([vbslq_u32(t17[0], x5[0], x3[0])]);
		}
	}
	let t18: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	let mut t20: R<1> = t18;
	if any(&t19) {
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t24 = [0u32; 32];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[16 + j] = vgetq_lane_u32::<0>(t26[1]);
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z1;
			t21 = ifcc406ae282bdf4e(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = R([vbslq_u32(t19[0], t29[0], t20[0])]);
	}
	let mut t30 = Z1;
	let t31: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		t30 = R([vbslq_u32(t31[0], x2[0], t30[0])]);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
	}
	res = t30;
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `consolidate_segments_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28a46425d23ed64f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		ifbd40eb762abd466(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x10);
	}
}

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28ef393274f5b594(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 24];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	let t4 = splat(120u32);
	x16 = R([vmulq_u32(x15[0], t4[0])]);
	x7 = R([vaddq_u32(x14[0], x16[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `ord_a0`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i297b8b8b38ec277c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(104usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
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

/// `consolidate_ranges_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29bd23f8cc7f04ea(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7c59c0dbdd9200f0(l, lid0, live, t11.as_ptr());
		let t16 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t17 = if0f919d1e21f7900(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = icc6aaa53443cdadb(l, lid0, live, t11.as_ptr());
		let t19 = splat(t18.wrapping_add(8u32));
		let t20: R<1> = R([vcltq_u32(t0[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22: R<1>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 16];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), t11.as_ptr());
					t24[j] = t26;
				}
				t22 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				let t27 = icc6aaa53443cdadb(l, lid0, t21, t11.as_ptr());
				t22 = splat(t27);
			}
			let t28 = i13e89c405610e99f(l, lid0, t21, x13, t22);
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let mut t30 = t29;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if06b8ef10f4b7d90(l, lid0, x13, t17.as_ptr(), t28.as_ptr(), x10.wrapping_add(j as u32));
				}
			} else {
				ie768023e0a86af06(l, lid0, t21, x13, t17.as_ptr(), t28.as_ptr(), x10);
			}
		}
		let t31 = i7c59c0dbdd9200f0(l, lid0, live, t11.as_ptr());
		let t32 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t33 = splat((t31.as_ptr() as *const u32).read_unaligned().wrapping_mul(t32));
		let t34: R<1> = R([vcltq_u32(t0[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
		if any(&t35) {
			let t36 = if5998b2119306dbb(l, lid0, t35, t11.as_ptr(), x13);
			let t37: R<1>;
			let t38 = bits(&t35);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 16];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = ied48224a11c59d7f(l, lid0, t35, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned());
				t37 = splat(t42);
			}
			let t43 = bits(&t35);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					i25432885782b10cc(l, lid0, x13, t17.as_ptr(), t36.as_ptr(), t44[j], x10.wrapping_add(j as u32));
				}
			} else {
				id0d97e320da85bc2(l, lid0, t35, x13, t17.as_ptr(), t36.as_ptr(), t37, x10);
			}
		}
	}
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a12c2a15bb67c8c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i31f86a95bfca2afe(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `live_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aea3e2f8ac4358b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 != 4294967295u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = id4ac1e30dc559dc0(l, lid0, t0, a0, x3);
		x5 = if4ac269f406232c0(l, lid0, t0, x0, t2.as_ptr(), x2);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		let mut t6: R<1> = t4;
		if any(&t5) {
			let t7 = ibc43f7e0812c059c(l, lid0, t5, a0, x1, x5);
			t6 = R([vbslq_u32(t5[0], t7[0], t6[0])]);
		}
		let t8: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			res = R([vbslq_u32(t8[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t9) {
			x3 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b4047ba06eb7a6b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	ife3eae1a980f51a3(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b6b9a19d45751ec(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i8617aed69e46bb67(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t10[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t11 = splat(4u32);
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
			t10 = R([vandq_u32(t10[0], live[0])]);
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = R([vandq_u32(t10[0], t12[0])]);
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = Z1;
		x6 = t14;
		let t15: R<1>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = if9959241832f8d67(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t15 = i01db6121af90ccc3(l, lid0, live, x4, x2);
		}
		x7 = t15;
		let mut t22 = live;
		loop {
			let t23: R<1> = R([vcneq_u32(x7[0], t13[0])]);
			t22 = R([vandq_u32(t22[0], t23[0])]);
			if !any(&t22) { break; }
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i2ff77367b1c1ed89(l, lid0, t22, x4, x7);
			}
			let t31 = splat(26u32);
			let t32: R<1> = R([vceqq_u32(t24[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t22[0], t32[0])]);
			{
				let t34: R<1> = R([vceqq_u32(x6[0], t14[0])]);
				let mut t35 = Z1;
				let t36: R<1> = R([vandq_u32(t33[0], t34[0])]);
				let t37: R<1> = R([vbicq_u32(t33[0], t34[0])]);
				{
					t35 = R([vbslq_u32(t36[0], x7[0], t35[0])]);
				}
				{
					t35 = R([vbslq_u32(t37[0], x5[0], t35[0])]);
				}
				x5 = R([vbslq_u32(t33[0], t35[0], x5[0])]);
				let t38 = x6;
				x6 = R([vsubq_u32(x6[0], t33[0])]);
			}
			let t39: R<1> = R([vandq_u32(t22[0], live[0])]);
			let t40: R<1>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t45 = [0u32; 16];
				let mut t46 = t41;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j]);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
				}
				t40 = core::mem::transmute::<[u32; 16], R<1>>(t45);
			} else {
				t40 = i9aa1d53949db50ef(l, lid0, t39, x4, x2, x7);
			}
			x7 = t40;
		}
		let t48 = splat(1u32);
		let t49: R<1> = R([vcneq_u32(x6[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
		if any(&t50) {
			let mut t51 = t50;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t51[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t52 = splat(5u32);
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
				t51 = R([vandq_u32(t51[0], live[0])]);
				if any(&t51) {
					let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t51 = R([vandq_u32(t51[0], t53[0])]);
				}
				if !any(&t51) { break; }
			}
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t58 = [0u32; 16];
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 29u32);
					t58[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = core::mem::transmute::<[u32; 16], R<1>>(t58);
			} else {
				t54 = ie4743477d8f67540(l, lid0, live, x4, x5, 29u32);
			}
			let t61: R<1> = R([vcneq_u32(t54[0], t13[0])]);
			let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
			if any(&t62) {
				let mut t63 = t62;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t63[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t64 = splat(6u32);
					res = R([vbslq_u32(t63[0], t64[0], res[0])]);
					live = R([vbicq_u32(live[0], t63[0])]);
					t63 = R([vandq_u32(t63[0], live[0])]);
					if any(&t63) {
						let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t63 = R([vandq_u32(t63[0], t65[0])]);
					}
					if !any(&t63) { break; }
				}
			}
			if any(&live) {
				let t66: R<1>;
				let t67 = bits(&live);
				if t67.count_ones() <= 2 {
					let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t70 = [0u32; 16];
					let mut t71 = t67;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t68[16 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], 28u32);
						t70[j] = vgetq_lane_u32::<0>(t72[0]);
					}
					t66 = core::mem::transmute::<[u32; 16], R<1>>(t70);
				} else {
					t66 = ie4743477d8f67540(l, lid0, live, x4, x2, 28u32);
				}
				let t73: R<1> = R([vcneq_u32(t66[0], t13[0])]);
				let t74: R<1> = R([vandq_u32(live[0], t73[0])]);
				if any(&t74) {
					let mut t75 = t74;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t75[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t76 = splat(7u32);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
						t75 = R([vandq_u32(t75[0], live[0])]);
						if any(&t75) {
							let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t75 = R([vandq_u32(t75[0], t77[0])]);
						}
						if !any(&t75) { break; }
					}
				}
				if any(&live) {
					let mut t78 = live;
					loop {
						x9 = ie06c29d46202a3ca(l, lid0, t78, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t79: R<1> = R([vcneq_u32(x9[0], t13[0])]);
						let t80: R<1> = R([vandq_u32(t78[0], t79[0])]);
						{
							res = R([vbslq_u32(t80[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t80[0])]);
						}
						t78 = R([vandq_u32(t78[0], live[0])]);
						if any(&t78) {
							let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t78 = R([vandq_u32(t78[0], t81[0])]);
						}
						if !any(&t78) { break; }
					}
					if any(&live) {
						let t82 = ix_on(live, t0);
						let t83 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t82, 200);
						let t84 = bits(&live);
						if t84.count_ones() <= 2 {
							let t85 = core::mem::transmute::<R<2>, [u32; 32]>(t83);
							let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
							let t87 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
							let mut t88 = t84;
							while t88 != 0 {
								let j = t88.trailing_zeros() as usize;
								t88 &= t88 - 1;
								id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, ((t85[16 + j] as u64) << 32 | t85[j] as u64) as i64, ((t86[j] as usize).wrapping_mul(1) as u64) as i64, ((t87[16 + j] as u64) << 32 | t87[j] as u64) as i64, 0i64, 0i64, 0i64);
							}
						} else {
							let t89 = cat_w(lo(x2), Z1);
							let t90 = splat64(0i64 as u64);
							i0f063624a8c4b0a8(l, lid0, live, x1b, x1i, 0u32, t83, t89, x8, 0i64, t90, t90);
						}
						let t91: R<1>;
						let t92 = bits(&live);
						if t92.count_ones() <= 2 {
							let t93 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
							let t94 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let mut t95 = [0u32; 16];
							let mut t96 = t92;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t93[16 + j] as u64) << 32 | t93[j] as u64) as usize as *const u8, t94[j], 30u32);
								t95[j] = vgetq_lane_u32::<0>(t97[0]);
							}
							t91 = core::mem::transmute::<[u32; 16], R<1>>(t95);
						} else {
							t91 = ie4743477d8f67540(l, lid0, live, x4, x5, 30u32);
						}
						x10 = t91;
						let t98: R<1> = R([vcneq_u32(x10[0], t13[0])]);
						let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
						if any(&t99) {
							let mut t100 = t99;
							loop {
								let t101 = splat((-1i32) as u32);
								x11 = if6cbd96e44e873f5(l, lid0, t100, x0b, x0i, x1b, x1i, x2, t101, x10, &mut (*x3));
								let t102: R<1> = R([vcneq_u32(x11[0], t13[0])]);
								let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
								{
									res = R([vbslq_u32(t103[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t103[0])]);
								}
								t100 = R([vandq_u32(t100[0], live[0])]);
								if any(&t100) {
									let t104 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t100 = R([vandq_u32(t100[0], t104[0])]);
								}
								if !any(&t100) { break; }
							}
						}
						if any(&live) {
							let t105: R<1>;
							let t106 = bits(&live);
							if t106.count_ones() <= 2 {
								let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
								let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
								let mut t109 = [0u32; 16];
								let mut t110 = t106;
								while t110 != 0 {
									let j = t110.trailing_zeros() as usize;
									t110 &= t110 - 1;
									let t111 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], 27u32);
									t109[j] = vgetq_lane_u32::<0>(t111[0]);
								}
								t105 = core::mem::transmute::<[u32; 16], R<1>>(t109);
							} else {
								t105 = ie4743477d8f67540(l, lid0, live, x4, x2, 27u32);
							}
							x12 = t105;
							let t112: R<1> = R([vceqq_u32(x12[0], t13[0])]);
							let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
							{
								res = R([vbslq_u32(t113[0], t13[0], res[0])]);
								live = R([vbicq_u32(live[0], t113[0])]);
							}
							if any(&live) {
								let t114: R<1>;
								let t115 = bits(&live);
								if t115.count_ones() <= 2 {
									let t116 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
									let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
									let mut t118 = [0u32; 16];
									let mut t119 = t115;
									while t119 != 0 {
										let j = t119.trailing_zeros() as usize;
										t119 &= t119 - 1;
										let t120 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t116[16 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t117[j]);
										t118[j] = vgetq_lane_u32::<0>(t120[0]);
									}
									t114 = core::mem::transmute::<[u32; 16], R<1>>(t118);
								} else {
									t114 = i8617aed69e46bb67(l, lid0, live, x4, x12);
								}
								let t121 = splat(23u32);
								let t122: R<1> = R([vcneq_u32(t114[0], t121[0])]);
								let t123: R<1> = R([vandq_u32(live[0], t122[0])]);
								if any(&t123) {
									let mut t124 = t123;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t124[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t125 = splat(8u32);
										res = R([vbslq_u32(t124[0], t125[0], res[0])]);
										live = R([vbicq_u32(live[0], t124[0])]);
										t124 = R([vandq_u32(t124[0], live[0])]);
										if any(&t124) {
											let t126 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t124 = R([vandq_u32(t124[0], t126[0])]);
										}
										if !any(&t124) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									let t127: R<1>;
									let t128 = bits(&live);
									if t128.count_ones() <= 2 {
										let t129 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
										let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
										let mut t131 = [0u32; 16];
										let mut t132 = t128;
										while t132 != 0 {
											let j = t132.trailing_zeros() as usize;
											t132 &= t132 - 1;
											let t133 = if9959241832f8d67(l, lid0, splat(u32::MAX), ((t129[16 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j]);
											t131[j] = vgetq_lane_u32::<0>(t133[0]);
										}
										t127 = core::mem::transmute::<[u32; 16], R<1>>(t131);
									} else {
										t127 = i01db6121af90ccc3(l, lid0, live, x4, x12);
									}
									x14 = t127;
									let mut t134 = live;
									loop {
										let t135: R<1> = R([vcneq_u32(x14[0], t13[0])]);
										t134 = R([vandq_u32(t134[0], t135[0])]);
										if !any(&t134) { break; }
										let mut t136 = Z1;
										let t137: R<1>;
										let t138 = bits(&t134);
										if t138.count_ones() <= 2 {
											let t139 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
											let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
											let mut t141 = [0u32; 16];
											let mut t142 = t138;
											while t142 != 0 {
												let j = t142.trailing_zeros() as usize;
												t142 &= t142 - 1;
												let t143 = i44cc0483fd77e7fd(l, lid0, splat(u32::MAX), ((t139[16 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j]);
												t141[j] = vgetq_lane_u32::<0>(t143[0]);
											}
											t137 = core::mem::transmute::<[u32; 16], R<1>>(t141);
										} else {
											t137 = i84ba200539be6069(l, lid0, t134, x4, x14);
										}
										let t144: R<1> = R([vmvnq_u32(t137[0])]);
										let t145: R<1> = R([vandq_u32(t134[0], t144[0])]);
										if any(&t145) {
											t136 = R([vorrq_u32(t136[0], t145[0])]);
										}
										let t146: R<1> = R([vbicq_u32(vandq_u32(t134[0], live[0]), t136[0])]);
										if any(&t146) {
											let t147: R<1>;
											let t148 = bits(&t146);
											if t148.count_ones() <= 2 {
												let t149 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
												let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
												let mut t151 = [0u32; 16];
												let mut t152 = t148;
												while t152 != 0 {
													let j = t152.trailing_zeros() as usize;
													t152 &= t152 - 1;
													let t153 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t149[16 + j] as u64) << 32 | t149[j] as u64) as usize as *const u8, t150[j]);
													t151[j] = vgetq_lane_u32::<0>(t153[0]);
												}
												t147 = core::mem::transmute::<[u32; 16], R<1>>(t151);
											} else {
												t147 = i8617aed69e46bb67(l, lid0, t146, x4, x14);
											}
											x15 = t147;
											let t154 = splat(25u32);
											let t155: R<1> = R([vceqq_u32(x15[0], t154[0])]);
											let t156: R<1> = R([vandq_u32(t146[0], t155[0])]);
											if any(&t156) {
												let mut t157 = t156;
												loop {
													let t158 = ix_on(t157, t0);
													let t159 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t158, 200);
													x16 = i828110edd96373fe(l, lid0, t157, x0b, x0i, x1b, x1i, x2, x13, t159, x14, &mut (*x3));
													let t160: R<1> = R([vcneq_u32(x16[0], t13[0])]);
													let t161: R<1> = R([vandq_u32(t157[0], t160[0])]);
													{
														res = R([vbslq_u32(t161[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t161[0])]);
													}
													t157 = R([vandq_u32(t157[0], live[0])]);
													if any(&t157) {
														let t162 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t157 = R([vandq_u32(t157[0], t162[0])]);
													}
													if !any(&t157) { break; }
												}
											}
											let t163: R<1> = R([vbicq_u32(t146[0], t155[0])]);
											if any(&t163) {
												let t164 = splat(26u32);
												let t165: R<1> = R([vceqq_u32(x15[0], t164[0])]);
												let t166: R<1> = R([vandq_u32(t163[0], t165[0])]);
												if any(&t166) {
													let t167: R<1>;
													let t168 = bits(&t166);
													if t168.count_ones() <= 2 {
														let t169 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
														let t170 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
														let mut t171 = [0u32; 16];
														let mut t172 = t168;
														while t172 != 0 {
															let j = t172.trailing_zeros() as usize;
															t172 &= t172 - 1;
															let t173 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t169[16 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], 33u32);
															t171[j] = vgetq_lane_u32::<0>(t173[0]);
														}
														t167 = core::mem::transmute::<[u32; 16], R<1>>(t171);
													} else {
														t167 = ie4743477d8f67540(l, lid0, t166, x4, x14, 33u32);
													}
													x17 = t167;
													let t174: R<1> = R([vceqq_u32(x17[0], t13[0])]);
													let t175: R<1> = R([vandq_u32(t166[0], t174[0])]);
													if any(&t175) {
														let mut t176 = t175;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t176[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t177 = splat(9u32);
															res = R([vbslq_u32(t176[0], t177[0], res[0])]);
															live = R([vbicq_u32(live[0], t176[0])]);
															t176 = R([vandq_u32(t176[0], live[0])]);
															if any(&t176) {
																let t178 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t176 = R([vandq_u32(t176[0], t178[0])]);
															}
															if !any(&t176) { break; }
														}
													}
													let t179: R<1> = R([vbicq_u32(vandq_u32(t166[0], live[0]), t136[0])]);
													if any(&t179) {
														let t180: R<1>;
														let t181 = bits(&t179);
														if t181.count_ones() <= 2 {
															let t182 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
															let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
															let mut t184 = [0u32; 16];
															let mut t185 = t181;
															while t185 != 0 {
																let j = t185.trailing_zeros() as usize;
																t185 &= t185 - 1;
																let t186 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t182[16 + j] as u64) << 32 | t182[j] as u64) as usize as *const u8, t183[j]);
																t184[j] = vgetq_lane_u32::<0>(t186[0]);
															}
															t180 = core::mem::transmute::<[u32; 16], R<1>>(t184);
														} else {
															t180 = i8617aed69e46bb67(l, lid0, t179, x4, x17);
														}
														let t187: R<1> = R([vcneq_u32(t180[0], t154[0])]);
														let t188: R<1> = R([vandq_u32(t179[0], t187[0])]);
														if any(&t188) {
															let mut t189 = t188;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t189[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t190 = splat(10u32);
																res = R([vbslq_u32(t189[0], t190[0], res[0])]);
																live = R([vbicq_u32(live[0], t189[0])]);
																t189 = R([vandq_u32(t189[0], live[0])]);
																if any(&t189) {
																	let t191 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t189 = R([vandq_u32(t189[0], t191[0])]);
																}
																if !any(&t189) { break; }
															}
														}
														let t192: R<1> = R([vbicq_u32(vandq_u32(t179[0], live[0]), t136[0])]);
														if any(&t192) {
															let mut t193 = t192;
															loop {
																let t194 = ix_on(t193, t0);
																let t195 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t194, 200);
																x18 = i828110edd96373fe(l, lid0, t193, x0b, x0i, x1b, x1i, x2, x13, t195, x17, &mut (*x3));
																let t196: R<1> = R([vcneq_u32(x18[0], t13[0])]);
																let t197: R<1> = R([vandq_u32(t193[0], t196[0])]);
																{
																	res = R([vbslq_u32(t197[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t197[0])]);
																}
																t193 = R([vandq_u32(t193[0], live[0])]);
																if any(&t193) {
																	let t198 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t193 = R([vandq_u32(t193[0], t198[0])]);
																}
																if !any(&t193) { break; }
															}
														}
													}
												}
												let t199: R<1> = R([vbicq_u32(t163[0], t165[0])]);
												if any(&t199) {
													let t200 = splat(27u32);
													let t201: R<1> = R([vceqq_u32(x15[0], t200[0])]);
													let t202: R<1> = R([vandq_u32(t199[0], t201[0])]);
													if any(&t202) {
														let t203: R<1>;
														let t204 = bits(&t202);
														if t204.count_ones() <= 2 {
															let t205 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
															let t206 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
															let mut t207 = [0u32; 16];
															let mut t208 = t204;
															while t208 != 0 {
																let j = t208.trailing_zeros() as usize;
																t208 &= t208 - 1;
																let t209 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t205[16 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j], 35u32);
																t207[j] = vgetq_lane_u32::<0>(t209[0]);
															}
															t203 = core::mem::transmute::<[u32; 16], R<1>>(t207);
														} else {
															t203 = ie4743477d8f67540(l, lid0, t202, x4, x14, 35u32);
														}
														x19 = t203;
														let t210: R<1> = R([vceqq_u32(x19[0], t13[0])]);
														let t211: R<1> = R([vandq_u32(t202[0], t210[0])]);
														if any(&t211) {
															let mut t212 = t211;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t212[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t213 = splat(11u32);
																res = R([vbslq_u32(t212[0], t213[0], res[0])]);
																live = R([vbicq_u32(live[0], t212[0])]);
																t212 = R([vandq_u32(t212[0], live[0])]);
																if any(&t212) {
																	let t214 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t212 = R([vandq_u32(t212[0], t214[0])]);
																}
																if !any(&t212) { break; }
															}
														}
														let t215: R<1> = R([vbicq_u32(vandq_u32(t202[0], live[0]), t136[0])]);
														if any(&t215) {
															let t216 = ix_on(t215, t0);
															let t217 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t216, 200);
															let t218 = sx64(x13);
															let t219 = ix_on(t215, t0);
															let t220 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t219, 200);
															let t221: R<2>;
															let t222 = bits(&t215);
															if t222.count_ones() <= 2 {
																let t223 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
																let mut t224 = [0u32; 32];
																let mut t225 = t222;
																while t225 != 0 {
																	let j = t225.trailing_zeros() as usize;
																	t225 &= t225 - 1;
																	let t226 = i01c0be4ab55ad97d(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t223[j]);
																	let t227: u64 = t226 as u64;
																	t224[j] = t227 as u32;
																	t224[16 + j] = (t227 >> 32) as u32;
																}
																t221 = core::mem::transmute::<[u32; 32], R<2>>(t224);
															} else {
																t221 = i2a12c2a15bb67c8c(l, lid0, t215, x0b, x0i, x19);
															}
															let t228 = bits(&t215);
															if t228.count_ones() <= 2 {
																let t229 = core::mem::transmute::<R<2>, [u32; 32]>(t217);
																let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
																let t231 = core::mem::transmute::<R<2>, [u32; 32]>(t218);
																let t232 = core::mem::transmute::<R<2>, [u32; 32]>(t220);
																let t233 = core::mem::transmute::<R<2>, [u32; 32]>(t221);
																let mut t234 = t228;
																while t234 != 0 {
																	let j = t234.trailing_zeros() as usize;
																	t234 &= t234 - 1;
																	id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t229[16 + j] as u64) << 32 | t229[j] as u64) as i64, ((t230[j] as usize).wrapping_mul(1) as u64) as i64, ((t231[16 + j] as u64) << 32 | t231[j] as u64) as i64, (-1i32) as i64, ((t232[16 + j] as u64) << 32 | t232[j] as u64) as i64, ((t233[16 + j] as u64) << 32 | t233[j] as u64) as i64);
																}
															} else {
																let t235 = cat_w(lo(x2), Z1);
																i0f063624a8c4b0a8(l, lid0, t215, x1b, x1i, 1u32, t217, t235, t218, (-1i32) as i64, t220, t221);
															}
															x20 = 0u32;
															let mut t236 = t215;
															loop {
																let t237 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t236 = R([vandq_u32(t236[0], t237[0])]);
																if !any(&t236) { break; }
																let t238: u32;
																if ((x20) == (0u32)) {
																	t238 = 34u32;
																} else {
																	t238 = 36u32;
																}
																let t239: R<1>;
																let t240 = bits(&t236);
																if t240.count_ones() <= 2 {
																	let t241 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
																	let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
																	let mut t243 = [0u32; 16];
																	let mut t244 = t240;
																	while t244 != 0 {
																		let j = t244.trailing_zeros() as usize;
																		t244 &= t244 - 1;
																		let t245 = ie31ab69257be1706(l, lid0, splat(u32::MAX), ((t241[16 + j] as u64) << 32 | t241[j] as u64) as usize as *const u8, t242[j], t238);
																		t243[j] = vgetq_lane_u32::<0>(t245[0]);
																	}
																	t239 = core::mem::transmute::<[u32; 16], R<1>>(t243);
																} else {
																	t239 = ie4743477d8f67540(l, lid0, t236, x4, x14, t238);
																}
																x21 = t239;
																let t246: R<1> = R([vceqq_u32(x21[0], t13[0])]);
																let t247: R<1> = R([vandq_u32(t236[0], t246[0])]);
																if any(&t247) {
																	let mut t248 = t247;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t248[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t249 = splat(12u32);
																		res = R([vbslq_u32(t248[0], t249[0], res[0])]);
																		live = R([vbicq_u32(live[0], t248[0])]);
																		t248 = R([vandq_u32(t248[0], live[0])]);
																		if any(&t248) {
																			let t250 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t248 = R([vandq_u32(t248[0], t250[0])]);
																		}
																		if !any(&t248) { break; }
																	}
																}
																let t251: R<1> = R([vandq_u32(t236[0], live[0])]);
																if any(&t251) {
																	let t252 = ix_on(t251, t0);
																	let t253 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t252, 200);
																	let t254 = sx64(x13);
																	let t255 = bits(&t251);
																	if t255.count_ones() <= 2 {
																		let t256 = core::mem::transmute::<R<2>, [u32; 32]>(t253);
																		let t257 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
																		let t258 = core::mem::transmute::<R<2>, [u32; 32]>(t254);
																		let t259 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
																		let mut t260 = t255;
																		while t260 != 0 {
																			let j = t260.trailing_zeros() as usize;
																			t260 &= t260 - 1;
																			id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t256[16 + j] as u64) << 32 | t256[j] as u64) as i64, ((t257[j] as usize).wrapping_mul(1) as u64) as i64, ((t258[16 + j] as u64) << 32 | t258[j] as u64) as i64, (-1i32) as i64, x20 as i64, ((t259[j] as usize).wrapping_mul(1) as u64) as i64);
																		}
																	} else {
																		let t261 = cat_w(lo(x2), Z1);
																		let t262 = splat64((x20 as i64) as u64);
																		let t263 = cat_w(lo(x21), Z1);
																		i0f063624a8c4b0a8(l, lid0, t251, x1b, x1i, 2u32, t253, t261, t254, (-1i32) as i64, t262, t263);
																	}
																	let mut t264 = t251;
																	loop {
																		x22 = ied24b0b9d516a7a7(l, lid0, t264, x0b, x0i, x1b, x1i, x21, &mut (*x3));
																		let t265: R<1> = R([vcneq_u32(x22[0], t13[0])]);
																		let t266: R<1> = R([vandq_u32(t264[0], t265[0])]);
																		{
																			res = R([vbslq_u32(t266[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t266[0])]);
																		}
																		t264 = R([vandq_u32(t264[0], live[0])]);
																		if any(&t264) {
																			let t267 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t264 = R([vandq_u32(t264[0], t267[0])]);
																		}
																		if !any(&t264) { break; }
																	}
																}
																let t268: R<1> = R([vandq_u32(t236[0], live[0])]);
																let t269 = x20;
																x20 = x20.wrapping_add(1u32);
																t236 = R([vandq_u32(t236[0], live[0])]);
															}
														}
													}
													let t270: R<1> = R([vbicq_u32(t199[0], t201[0])]);
													if any(&t270) {
														let mut t271 = t270;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t271[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t272 = splat(13u32);
															res = R([vbslq_u32(t271[0], t272[0], res[0])]);
															live = R([vbicq_u32(live[0], t271[0])]);
															t271 = R([vandq_u32(t271[0], live[0])]);
															if any(&t271) {
																let t273 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t271 = R([vandq_u32(t271[0], t273[0])]);
															}
															if !any(&t271) { break; }
														}
													}
												}
											}
											let t274: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t136[0])]);
											if any(&t274) {
												let t275 = x13;
												x13 = R([vsubq_u32(x13[0], t274[0])]);
											}
										}
										let t276: R<1> = R([vandq_u32(t134[0], live[0])]);
										let t277: R<1>;
										let t278 = bits(&t276);
										if t278.count_ones() <= 2 {
											let t279 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
											let t280 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
											let t281 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
											let mut t282 = [0u32; 16];
											let mut t283 = t278;
											while t283 != 0 {
												let j = t283.trailing_zeros() as usize;
												t283 &= t283 - 1;
												let t284 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t279[16 + j] as u64) << 32 | t279[j] as u64) as usize as *const u8, t280[j], t281[j]);
												t282[j] = vgetq_lane_u32::<0>(t284[0]);
											}
											t277 = core::mem::transmute::<[u32; 16], R<1>>(t282);
										} else {
											t277 = i9aa1d53949db50ef(l, lid0, t276, x4, x12, x14);
										}
										x14 = R([vbslq_u32(t276[0], t277[0], x14[0])]);
										t134 = R([vandq_u32(t134[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t13[0], res[0])]);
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

/// `phase_ixplace`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c0476de7f451f96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let t3 = iota(x4);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x7 = icef0c0fa5b07427b(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = i8a6d629d79eb7252(l, lid0, live, x0, x2b, x2i, x5);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = iota(x1i);
		let t11 = ix_on(live, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 40);
		let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t14: R<1> = R([vaddq_u32(x3[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t12 + cat_w(t15, Z1);
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x2b.wrapping_add(192u64 as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 16];
		let mut t21y = [0u32; 16];
		for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
		for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
		let t23: R<1> = R([vaddq_u32(t18[0], t22[0])]);
		let t24 = splat(40u32);
		let t25: R<1> = R([vaddq_u32(x7[0], t24[0])]);
		let t26 = ife8caae31023a113(l, lid0, live, x0, t25, 4u32);
		let t27 = splat(4u32);
		let t28: R<1> = R([vmulq_u32(t27[0], x6[0])]);
		let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
		let t30 = words1(t29);
		stj_u32(live, t23, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
		let t31 = ix_on(live, t10);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t10);
		let t34 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36: R<1> = R([vmulq_u32(t35[0], x8[0])]);
		let t37: R<1> = R([vaddq_u32(t34[0], t36[0])]);
		let t38: R<1> = R([t37[0]]);
		let t39 = t32 + cat_w(t38, Z1);
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, 32u64 as u32);
		let t42: R<1> = R([t41[0]]);
		let t43 = splat(!1u32);
		let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
		let t45 = splat(48u32);
		let t46: R<1> = R([vaddq_u32(x7[0], t45[0])]);
		let t47 = ife8caae31023a113(l, lid0, live, x0, t46, 4u32);
		let t48: R<1> = R([vmulq_u32(t27[0], x6[0])]);
		let t49: R<1> = R([vaddq_u32(t47[0], t48[0])]);
		let t50 = words1(t49);
		stj_u32(live, t44, |j| (x0 as *mut u8).add(t50[j] as usize * 1));
	}
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c0fff46997e814b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 112);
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
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 112);
		let t11 = ib2b95f0fd7332927(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `kill_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c6b2c14cad040fb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(a1);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	x3 = ld_u32(a0 as *const u8, t4, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(t2[0], t5[0])]);
	let t7 = ix_on(live, t6);
	x4 = ld_u32(a0 as *const u8, t7, 1);
	let t8: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t12 = splat(a2);
		let t13: R<1> = R([vaddq_u32(t12[0], t11[0])]);
		let t14 = ix_on(live, t13);
		x5 = ld_u32(a0 as *const u8, t14, 1);
		let t15: R<1> = R([vmulq_u32(t0[0], x2[0])]);
		let t16: R<1> = R([vaddq_u32(t12[0], t15[0])]);
		let t17 = ix_on(live, t16);
		x6 = ld_u32(a0 as *const u8, t17, 1);
		let t18: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			let t20: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `order_fences_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c9a9b6b651df92a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0401c493ca977722(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0401c493ca977722(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `due_to_merge`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d18f17336e42db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = i23fa898e87babca6(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = id4ac1e30dc559dc0(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `intern_hash_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d3308d045efd880(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5e0ae8cd6d6e8ce2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e0ae8cd6d6e8ce2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e0d46b38e479d83(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i653a46d6a9aae2b0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i653a46d6a9aae2b0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `phase_digests`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e59120d60c40dc4(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z1;
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x7 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x1);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t1 = iota(x4.wrapping_add(x9));
		let t2 = splat(64u32);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let t4 = iota(x10);
		let t5 = splat(x7);
		let t6: R<1> = R([vcltq_u32(t4[0], t5[0])]);
		x11 = R([vandq_u32(t3[0], t6[0])]);
		x12 = t0;
		if any(&x11) {
			let t7: R<1>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(a1)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
				let t8 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a1) as usize) * 1);
				t7 = R(core::array::from_fn(|r| vld1q_u32((t8 as *const u32).add(16 * r))));
			} else {
				let mut t9 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add(a1)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
					let t10 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a1) as usize) * 1);
					let t11 = (4u32 as usize) * 1;
					t9 = ldj_u32(|j| t10.add(j * t11) as *const u8);
				} else {
					let t12: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(a1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t13 = ix_on(x11, t12);
					t9 = ld_u32(a0 as *const u8, t13, 1);
				}
				t7 = t9;
			}
			let t14 = i35ffcc8d1ee96ddc(l, lid0, x11, x0, t7);
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t14[r], x12[r])));
			let t15: R<1>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(a2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
				let t16 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a2) as usize) * 1);
				t15 = R(core::array::from_fn(|r| vld1q_u32((t16 as *const u32).add(16 * r))));
			} else {
				let mut t17 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add(a2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
					let t18 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a2) as usize) * 1);
					let t19 = (4u32 as usize) * 1;
					t17 = ldj_u32(|j| t18.add(j * t19) as *const u8);
				} else {
					let t20: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(a2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t21 = ix_on(x11, t20);
					t17 = ld_u32(a0 as *const u8, t21, 1);
				}
				t15 = t17;
			}
			let t22 = splat(1u32);
			let t23: R<1> = R([vceqq_u32(t15[0], t22[0])]);
			let mut t24 = Z2;
			let t25: R<1> = R([vandq_u32(x11[0], t23[0])]);
			let t26: R<1> = R([vbicq_u32(x11[0], t23[0])]);
			{
				t24 = R(core::array::from_fn(|r| vbslq_u32(t25[0], x12[r], t24[r])));
			}
			{
				let t27 = splat64(0u64) - x12;
				t24 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], t24[r])));
			}
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t24[r], x12[r])));
		}
		let t28 = i16636c0fa9e87949(l, lid0, x12, x4, x5, arg8_x6);
		let t29 = iota(0u32);
		x13_0 = ld_u64((t28.as_ptr() as *const u8) as *const u8, t29, 16);
		x13_8 = ld_u64((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8, t29, 16);
		if any(&x11) {
			let t30 = x8 + x13_0;
			let t31 = iota(x2i);
			let t32 = ix_on(x11, t31);
			let t33 = ld_u64(x2b as *const u8, t32, 40);
			let t34 = ix_on(x11, t31);
			let t35 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t34, 40);
			let t36: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t37: R<1> = R([vaddq_u32(t35[0], t36[0])]);
			let t38: R<1> = R([t37[0]]);
			let t39 = t33 + cat_w(t38, Z1);
			sta_u64(t39, x11, t30);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t40 = iota(x4);
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		if any(&t43) {
			let t44 = iota(x2i);
			let t45 = ix_on(t43, t44);
			let t46 = ld_u64(x2b as *const u8, t45, 40);
			let t47 = ix_on(t43, t44);
			let t48 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
			let t49 = splat(8u32.wrapping_mul(x3));
			let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
			let t51: R<1> = R([t50[0]]);
			let t52 = t46 + cat_w(t51, Z1);
			sta_u64(t52, t43, x8);
		}
	}
}

/// `sk_decode_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f27decf6a296e40(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = i8b094cc3a77ea835(l, lid0, t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = i8b094cc3a77ea835(l, lid0, t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = i8b094cc3a77ea835(l, lid0, t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i0811a12302195364(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `ix_place_pass`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f456f3044f14153(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = i04b18f7fbf08dd5f(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

