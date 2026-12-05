//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_line_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f93c12ee5728394(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<1>, x5: R<1>) -> [[u8; 64]; 16] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_60: u32 = 0;
	let [mut x7, mut x8, mut x6_48, mut x6_52, mut x6_56] = [Z1; 5];
	let [mut x6_24, mut x6_32, mut x6_40] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	x6_0 = x1;
	x6_8 = x2;
	x6_16 = x3;
	let t0 = ix_on(live, x5);
	let t1 = ld_u32(x1 as *const u8, t0, 1);
	x6_24 = sx64(t1);
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	x6_32 = sx64(t5);
	let t6: R<1>;
	if ((a0) == (4294967295u32)) {
		t6 = splat(4294967295u32);
	} else {
		t6 = i7ea318e884760a70(l, lid0, live, a1, a0, x6_24, x6_32);
	}
	x7 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x7[0], t7[0])]);
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat64(0i64 as u64);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t12[r], t9[r])));
	}
	if any(&t11) {
		let t13 = splat64(a1 as usize as u64);
		let t14 = splat(a0);
		let t15 = splat(2u32);
		let t16 = ida951a5a039503cf(l, lid0, t11, t13, t14, x7, t15);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t16[r], t9[r])));
	}
	x6_40 = t9;
	let t17 = splat(20u32);
	let t18: R<1> = R([vaddq_u32(x5[0], t17[0])]);
	let t19 = ix_on(live, t18);
	let t20 = ld_u32(x1 as *const u8, t19, 1);
	let t21 = splat(2u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26 = splat(1u32);
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	{
		let t27 = Z1;
		t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
	}
	x6_48 = t23;
	let t28 = splat(1704u32);
	let t29: R<1> = R([vmulq_u32(t28[0], x4[0])]);
	let t30 = splat(336u32);
	x6_56 = R([vaddq_u32(t30[0], t29[0])]);
	x6_52 = Z1;
	let t31 = splat64(0i64 as u64);
	x8 = i4db09abb3756e5a3(l, lid0, live, x0, x6_24, x6_32, 1i32 != 0, t31, t31);
	let mut t32 = live;
	loop {
		let t33: R<1> = R([vcneq_u32(x8[0], t7[0])]);
		t32 = R([vandq_u32(t32[0], t33[0])]);
		if !any(&t32) { break; }
		let t34 = x6_52;
		x6_52 = R([vsubq_u32(x6_52[0], t32[0])]);
		let t35: R<1> = R([vandq_u32(t32[0], live[0])]);
		if any(&t35) {
			let t36 = ic7a29c5649eb8755(l, lid0, t35, x0, x8);
			let t37 = i23e7bf80acfcc569(l, lid0, t35, x0, x8);
			x8 = i4db09abb3756e5a3(l, lid0, t35, x0, x6_24, x6_32, 0i32 != 0, t36, t37);
		}
	}
	let mut t38 = [[0u8; 64]; 16];
	let t39 = core::mem::transmute::<R<2>, [u32; 32]>(x6_24);
	let t40 = core::mem::transmute::<R<2>, [u32; 32]>(x6_32);
	let t41 = core::mem::transmute::<R<2>, [u32; 32]>(x6_40);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x6_48);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x6_52);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x6_56);
	for j in 0..16 { (t38[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t38[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8); (t38[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16); (t38[j].as_mut_ptr().add(24) as *mut i64).write_unaligned(((t39[16 + j] as u64) << 32 | t39[j] as u64) as i64); (t38[j].as_mut_ptr().add(32) as *mut i64).write_unaligned(((t40[16 + j] as u64) << 32 | t40[j] as u64) as i64); (t38[j].as_mut_ptr().add(40) as *mut i64).write_unaligned(((t41[16 + j] as u64) << 32 | t41[j] as u64) as i64); (t38[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t44[j]); (t38[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x6_60); }
	for j in 0..16 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `rel_create`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fdfb96c5c9fe228(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<1> {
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
		i5d3c9402c299e29b(l, lid0, live, x0, t38, t41, &mut x10, 1u32, t42);
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_clear`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fe257a76abe5928(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		(x0.wrapping_add((x1.wrapping_add(x3) as u64) as usize) as *mut u32).write_unaligned(0u32);
		x3 = x3.wrapping_add(4u32);
	}
}

/// `ch_maps_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ffc2932fcf7adde(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_add(48u32);
	x3 = 0u32;
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	loop {
		if !(x4 < x5) { break; }
		let mut t0: bool = (x0.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned() == 9u32;
		if !t0 {
			t0 = (x0.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned() == 10u32;
		}
		if t0 {
			let t1 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		x2 = x2.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `order_open_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100dd9627511c0a4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [0u8; 144];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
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
		if any(&live) { core::ptr::copy(t11.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i09bfa32b7b3a4511(l, lid0, live, x12);
		let t13: u64 = ((x11.as_mut_ptr() as *const u8).wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned())).wrapping_add(t12) as u64;
		let t14 = i13d2d51d43a9d28e(l, lid0, live, arg5, 1u32, t13);
		if !(t14) {
			return;
		}
		ia707db57f677e374(l, lid0, live, x12);
		let t15 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t15.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		x13 = 0u32;
		loop {
			if !(x13 < 4u32) { break; }
			(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x13) as u64) as usize) as *mut u16).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t16 = x13;
			x13 = x13.wrapping_add(1u32);
		}
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
		i15b47feaab53df79(l, lid0, live, x12, ((x11.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned());
	}
}

/// `k0_args`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i101490cb4b3445bd(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = icf0eb2287ce2071a(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i76bcd3c7c093baed(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = cat_w(lo(x2), Z1);
			let t12 = splat64(((-1i32) as i64) as u64);
			let t13 = cat_w(lo(x7), Z1);
			ie111cecce1a06da3(l, lid0, t7, x1b, x1i, 2u32, (*x0)[22], t11, t8, t12, t10, t13);
			let mut t14 = t7;
			loop {
				x8 = i1b79bdd8705b32b6(l, lid0, t14, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t15: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t16: R<1> = R([vandq_u32(t14[0], t15[0])]);
				{
					res = R([vbslq_u32(t16[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t16[0])]);
				}
				t14 = R([vandq_u32(t14[0], live[0])]);
				if any(&t14) {
					let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t14 = R([vandq_u32(t14[0], t17[0])]);
				}
				if !any(&t14) { break; }
			}
		}
		let t18: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t19 = i745af0e450c2d198(l, lid0, t18, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t18[0], t19[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_page_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a583c461c60f83(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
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
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[16 + j] as u64) << 32 | t19[j] as u64); }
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

/// `ch_lower_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10b2c95678264c13(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: R<1>, x8: R<1>, x9: &mut R<1>, x10: &mut R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x18: u32 = 0;
	let [mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 10];
	let [mut x11, mut x12, mut x22] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x11 = ic7a29c5649eb8755(l, lid0, live, x0, x6);
	x12 = i23e7bf80acfcc569(l, lid0, live, x0, x6);
	x13 = i94cd209cd5fbea49(l, lid0, live, x0, x4, x5, x11, x12);
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x13[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(8u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4: R<1> = R([vmvnq_u32(x8[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		let mut t6: R<1> = t4;
		if any(&t5) {
			let t7 = i65472607b179a35e(l, lid0, t5, x0, x1, x2, x3, x4, x5, x6);
			t6 = R([vbslq_u32(t5[0], t7[0], t6[0])]);
		}
		x14 = t6;
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(live[0], x14[0])]);
		let t10: R<1> = R([vbicq_u32(live[0], x14[0])]);
		{
			t8 = R([vbslq_u32(t9[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t8[0])]);
		}
		{
			let t11 = splat(4294967295u32);
			t8 = R([vbslq_u32(t10[0], t11[0], t8[0])]);
		}
		x15 = t8;
		let t12: R<1> = R([vandq_u32(live[0], x14[0])]);
		{
			let t13 = splat(1u32);
			let t14: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t13[0])]);
			(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t12[0], t14[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
		}
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x3[0])]);
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(10u32);
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x1 as *mut u8).add(t19[j] as usize * 1));
		let t20 = splat64(a0 as usize as u64);
		let t21 = splat(a1);
		let t22 = splat(5u32);
		let t23 = ida951a5a039503cf(l, lid0, live, t20, t21, x6, t22);
		let t24: R<1> = R([t23[0]]);
		let t25 = splat(1u32);
		let t26: R<1> = R([vaddq_u32(x3[0], t25[0])]);
		let t27: R<1> = R([vmulq_u32(t15[0], t26[0])]);
		let t28: R<1> = R([vaddq_u32(x2[0], t27[0])]);
		let t29 = words1(t28);
		stj_u32(live, t24, |j| (x1 as *mut u8).add(t29[j] as usize * 1));
		let t30: R<1> = R([vaddq_u32(x3[0], t0[0])]);
		let t31: R<1> = R([vmulq_u32(t15[0], t30[0])]);
		let t32: R<1> = R([vaddq_u32(x2[0], t31[0])]);
		let t33 = words1(t32);
		stj_u32(live, x13, |j| (x1 as *mut u8).add(t33[j] as usize * 1));
		let mut t34 = Z1;
		let t35: R<1> = R([vandq_u32(live[0], x7[0])]);
		let t36: R<1> = R([vbicq_u32(live[0], x7[0])]);
		{
			t34 = R([vbslq_u32(t35[0], t25[0], t34[0])]);
		}
		{
			let t37 = Z1;
			t34 = R([vbslq_u32(t36[0], t37[0], t34[0])]);
		}
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t40: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t38 = R([vbslq_u32(t39[0], t25[0], t38[0])]);
		}
		{
			let t41 = Z1;
			t38 = R([vbslq_u32(t40[0], t41[0], t38[0])]);
		}
		let t42: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((16u32 & 31) as i32))]);
		let t43: R<1> = R([vorrq_u32(t34[0], t42[0])]);
		let t44 = splat(3u32);
		let t45: R<1> = R([vaddq_u32(x3[0], t44[0])]);
		let t46: R<1> = R([vmulq_u32(t15[0], t45[0])]);
		let t47: R<1> = R([vaddq_u32(x2[0], t46[0])]);
		let t48 = words1(t47);
		stj_u32(live, t43, |j| (x1 as *mut u8).add(t48[j] as usize * 1));
		let t49: R<1> = R([x11[0]]);
		let t50: R<1> = R([vaddq_u32(x3[0], t15[0])]);
		let t51: R<1> = R([vmulq_u32(t15[0], t50[0])]);
		let t52: R<1> = R([vaddq_u32(x2[0], t51[0])]);
		let t53 = words1(t52);
		stj_u32(live, t49, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54: R<1> = R([x12[0]]);
		let t55: R<1> = R([vaddq_u32(x3[0], t22[0])]);
		let t56: R<1> = R([vmulq_u32(t15[0], t55[0])]);
		let t57: R<1> = R([vaddq_u32(x2[0], t56[0])]);
		let t58 = words1(t57);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = splat(6u32);
		let t60: R<1> = R([vaddq_u32(x3[0], t59[0])]);
		let t61: R<1> = R([vmulq_u32(t15[0], t60[0])]);
		let t62: R<1> = R([vaddq_u32(x2[0], t61[0])]);
		let t63 = words1(t62);
		stj_u32(live, x15, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let t64 = splat(7u32);
		let t65: R<1> = R([vaddq_u32(x3[0], t64[0])]);
		let t66: R<1> = R([vmulq_u32(t15[0], t65[0])]);
		let t67: R<1> = R([vaddq_u32(x2[0], t66[0])]);
		let t68 = Z1;
		let t69 = words1(t67);
		stj_u32(live, t68, |j| (x1 as *mut u8).add(t69[j] as usize * 1));
		x16 = t68;
		x17 = t68;
		x18 = 0u32;
		let mut t70 = live;
		loop {
			let t71 = splat(x18);
			let t72: R<1> = R([vcltq_u32(t71[0], x13[0])]);
			t70 = R([vandq_u32(t70[0], t72[0])]);
			if !any(&t70) { break; }
			let t73 = splat(8u32);
			let t74: R<1> = R([vaddq_u32(x3[0], t73[0])]);
			let t75 = splat(4u32.wrapping_mul(x18));
			x19 = R([vaddq_u32(t74[0], t75[0])]);
			let t76: R<1> = R([vmulq_u32(t15[0], x19[0])]);
			let t77: R<1> = R([vaddq_u32(x2[0], t76[0])]);
			let t78 = words1(t77);
			stj_u32(t70, t68, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
			let t79 = splat64((x18 as i64) as u64);
			x20 = i3c1f4fb54e7ed30e(l, lid0, t70, x0, x4, x5, x11, x12, t79);
			x21 = t68;
			x22 = splat64(0i64 as u64);
			let t80 = splat(4294967295u32);
			let t81: R<1> = R([vceqq_u32(x20[0], t80[0])]);
			let mut t82 = Z1;
			let t83: R<1> = R([vandq_u32(t70[0], t81[0])]);
			let t84: R<1> = R([vbicq_u32(t70[0], t81[0])]);
			{
				t82 = R([vbslq_u32(t83[0], t59[0], t82[0])]);
			}
			if any(&t84) {
				let t85 = cat_w(lo(x20), Z1);
				let t86 = i88963862ee3f2f85(l, lid0, t84, x0, x4, t85, &mut x22);
				t82 = R([vbslq_u32(t84[0], t86[0], t82[0])]);
			}
			x23 = t82;
			let t87: R<1> = R([vceqq_u32(x23[0], t25[0])]);
			let t88: R<1> = R([vandq_u32(t70[0], t87[0])]);
			if any(&t88) {
				let t89: R<1>;
				let t90 = bits(&t88);
				if t90.count_ones() <= 2 {
					let t91 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t92 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let t93 = core::mem::transmute::<R<2>, [u32; 32]>(x22);
					let mut t94 = [0u32; 16];
					let mut t95 = t90;
					while t95 != 0 {
						let j = t95.trailing_zeros() as usize;
						t95 &= t95 - 1;
						let t96 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t91[j], t92[j], ((t93[16 + j] as u64) << 32 | t93[j] as u64) as i64);
						t94[j] = t96;
					}
					t89 = core::mem::transmute::<[u32; 16], R<1>>(t94);
				} else {
					t89 = ib4ba6d4e10d9f135(l, lid0, t88, x1, x2, x19, x22);
				}
				x24 = t89;
				let t97: R<1> = R([vcneq_u32(x24[0], t80[0])]);
				let t98: R<1> = R([vcgeq_u32(x24[0], x3[0])]);
				let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
				let t100: R<1> = R([vandq_u32(t88[0], t99[0])]);
				if any(&t100) {
					x23 = R([vbslq_u32(t100[0], t44[0], x23[0])]);
					let t101: R<1> = R([vaddq_u32(x24[0], t25[0])]);
					let t102: R<1> = R([vmulq_u32(t15[0], t101[0])]);
					let t103: R<1> = R([vaddq_u32(x2[0], t102[0])]);
					let t104 = ix_on(t100, t103);
					let t105 = ld_u32(x1 as *const u8, t104, 1);
					x21 = R([vbslq_u32(t100[0], t105[0], x21[0])]);
				}
				let t106: R<1> = R([vbicq_u32(t88[0], t99[0])]);
				if any(&t106) {
					let t107: R<1> = R([vcneq_u32(x24[0], t80[0])]);
					let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
					if any(&t108) {
						x23 = R([vbslq_u32(t108[0], t0[0], x23[0])]);
						let t109: R<1> = R([vaddq_u32(x24[0], t25[0])]);
						let t110: R<1> = R([vmulq_u32(t15[0], t109[0])]);
						let t111: R<1> = R([vaddq_u32(x2[0], t110[0])]);
						let t112 = ix_on(t108, t111);
						let t113 = ld_u32(x1 as *const u8, t112, 1);
						x21 = R([vbslq_u32(t108[0], t113[0], x21[0])]);
					}
					let t114: R<1> = R([vbicq_u32(t106[0], t107[0])]);
					if any(&t114) {
						let t115: R<1> = R([vmvnq_u32(x8[0])]);
						let t116: R<1> = R([vandq_u32(vdupq_n_u32(if x18 >= 2u32 { u32::MAX } else { 0 }), t115[0])]);
						let t117: R<1> = R([vandq_u32(t114[0], t116[0])]);
						if any(&t117) {
							let t118: R<1>;
							let t119 = bits(&t117);
							if t119.count_ones() <= 2 {
								let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
								let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let mut t122 = [0u32; 16];
								let mut t123 = t119;
								while t123 != 0 {
									let j = t123.trailing_zeros() as usize;
									t123 &= t123 - 1;
									let t124 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t120[j], 253u32, t121[j]);
									t122[j] = t124;
								}
								t118 = core::mem::transmute::<[u32; 16], R<1>>(t122);
							} else {
								let t125 = splat(253u32);
								t118 = i935f4daf2796e405(l, lid0, t117, x15, t125, x17);
							}
							x21 = R([vbslq_u32(t117[0], t118[0], x21[0])]);
							let t126 = x17;
							x17 = R([vsubq_u32(x17[0], t117[0])]);
						}
						let t127: R<1> = R([vbicq_u32(t114[0], t116[0])]);
						{
							let mut t128 = Z1;
							let t129: R<1> = R([vandq_u32(t127[0], x8[0])]);
							let t130: R<1> = R([vbicq_u32(t127[0], x8[0])]);
							{
								t128 = R([vbslq_u32(t129[0], t15[0], t128[0])]);
							}
							{
								let t131 = splat(11u32);
								t128 = R([vbslq_u32(t130[0], t131[0], t128[0])]);
							}
							res = R([vbslq_u32(t127[0], t128[0], res[0])]);
							live = R([vbicq_u32(live[0], t127[0])]);
						}
					}
				}
			}
			let t132: R<1> = R([vbicq_u32(t70[0], t87[0])]);
			if any(&t132) {
				let t133: R<1> = R([vceqq_u32(x23[0], t59[0])]);
				let t134: R<1> = R([vandq_u32(t132[0], t133[0])]);
				if any(&t134) {
					if ((x18) < (2u32)) {
						let t135 = splat(11u32);
						res = R([vbslq_u32(t134[0], t135[0], res[0])]);
						live = R([vbicq_u32(live[0], t134[0])]);
					}
				}
				let t136: R<1> = R([vbicq_u32(t132[0], t133[0])]);
				if any(&t136) {
					let t137: R<1> = R([vcneq_u32(x23[0], t15[0])]);
					let t138: R<1> = R([vcneq_u32(x23[0], t22[0])]);
					let t139: R<1> = R([vandq_u32(t137[0], t138[0])]);
					let t140: R<1> = R([vandq_u32(t136[0], t139[0])]);
					{
						res = R([vbslq_u32(t140[0], t73[0], res[0])]);
						live = R([vbicq_u32(live[0], t140[0])]);
					}
				}
			}
			let t141: R<1> = R([vandq_u32(t70[0], live[0])]);
			if any(&t141) {
				let t142: R<1> = R([vceqq_u32(x23[0], t0[0])]);
				let t143: R<1> = R([vceqq_u32(x23[0], t15[0])]);
				let t144: R<1> = R([vorrq_u32(t142[0], t143[0])]);
				let t145: R<1> = R([vceqq_u32(x23[0], t22[0])]);
				let t146: R<1> = R([vorrq_u32(t144[0], t145[0])]);
				let t147: R<1> = R([vandq_u32(t141[0], t146[0])]);
				{
					let t148 = splat(1u32.wrapping_shl(x18 as u32));
					let t149: R<1> = R([vorrq_u32(x16[0], t148[0])]);
					x16 = R([vbslq_u32(t147[0], t149[0], x16[0])]);
				}
				let t150: R<1> = R([vmulq_u32(t15[0], x19[0])]);
				let t151: R<1> = R([vaddq_u32(x2[0], t150[0])]);
				let t152 = words1(t151);
				stj_u32(t141, x23, |j| (x1 as *mut u8).add(t152[j] as usize * 1));
				let t153: R<1> = R([vaddq_u32(x19[0], t25[0])]);
				let t154: R<1> = R([vmulq_u32(t15[0], t153[0])]);
				let t155: R<1> = R([vaddq_u32(x2[0], t154[0])]);
				let t156 = words1(t155);
				stj_u32(t141, x21, |j| (x1 as *mut u8).add(t156[j] as usize * 1));
				let t157: R<1> = R([x22[0]]);
				let t158: R<1> = R([vaddq_u32(x19[0], t0[0])]);
				let t159: R<1> = R([vmulq_u32(t15[0], t158[0])]);
				let t160: R<1> = R([vaddq_u32(x2[0], t159[0])]);
				let t161 = words1(t160);
				stj_u32(t141, t157, |j| (x1 as *mut u8).add(t161[j] as usize * 1));
				let t162 = shr64(x22, 32u64 as u32);
				let t163: R<1> = R([t162[0]]);
				let t164: R<1> = R([vaddq_u32(x19[0], t44[0])]);
				let t165: R<1> = R([vmulq_u32(t15[0], t164[0])]);
				let t166: R<1> = R([vaddq_u32(x2[0], t165[0])]);
				let t167 = words1(t166);
				stj_u32(t141, t163, |j| (x1 as *mut u8).add(t167[j] as usize * 1));
			}
			let t168: R<1> = R([vandq_u32(t70[0], live[0])]);
			let t169 = x18;
			x18 = x18.wrapping_add(1u32);
			t70 = R([vandq_u32(t70[0], live[0])]);
		}
		if any(&live) {
			let t170: R<1> = R([vaddq_u32(x3[0], t64[0])]);
			let t171: R<1> = R([vmulq_u32(t15[0], t170[0])]);
			let t172: R<1> = R([vaddq_u32(x2[0], t171[0])]);
			let t173 = words1(t172);
			stj_u32(live, x16, |j| (x1 as *mut u8).add(t173[j] as usize * 1));
			let t174 = splat(8u32);
			let t175: R<1> = R([vaddq_u32(x3[0], t174[0])]);
			let t176: R<1> = R([vmulq_u32(t15[0], x13[0])]);
			let t177: R<1> = R([vaddq_u32(t175[0], t176[0])]);
			(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t177[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
			res = R([vbslq_u32(live[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `sk_sat_mul`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10d091c8a05d7d02(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	x2 = shr64(x0, 32u64 as u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vandq_u32(x0[0], t0[0])]);
	x3 = cat_w(lo(t1), Z1);
	x4 = shr64(x1, 32u64 as u32);
	let t2: R<1> = R([vandq_u32(x1[0], t0[0])]);
	x5 = cat_w(lo(t2), Z1);
	let t3 = ne64(x2, splat64(0u64));
	let t4 = ne64(x4, splat64(0u64));
	let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat64(18446744073709551615u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = x2 * x5;
		let t9 = x3 * x4;
		x6 = t8 + t9;
		let t10 = lt64(splat64(4294967295u64), x6);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		{
			let t12 = splat64(18446744073709551615u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t11[0], t12[r], res[r])));
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			x7 = x3 * x5;
			let t13 = shl64(x6, 32u64 as u32);
			x8 = x7 + t13;
			let t14 = lt64(x8, x7);
			let mut t15 = Z2;
			let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
			let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
			{
				let t18 = splat64(18446744073709551615u64);
				t15 = R(core::array::from_fn(|r| vbslq_u32(t16[0], t18[r], t15[r])));
			}
			{
				t15 = R(core::array::from_fn(|r| vbslq_u32(t17[0], x8[r], t15[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_ascii`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10dfb54ebaf6a1b2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	x4 = idac1e0f63776b4cc(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x5[0], x4[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([x5[0]]);
		let t5 = x0 + cat_w(t4, Z1);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8: R<1> = R([vcgeq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t2[0], t8[0])]);
		{
			let t10 = splat(4294967295u32);
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t12 = splat(1u32);
		let t13: R<1> = R([vaddq_u32(x5[0], t12[0])]);
		let t14 = x5;
		x5 = t13;
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `own_alive`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10ec3b94461d31fe(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 200);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t6, 200);
		x2 = R([vsubq_u32(x1[0], t7[0])]);
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 200);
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
			let t20 = ld_u64(x0b as *const u8, t19, 200);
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

/// `rec_a`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10f917c933bdc701(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t3, 192);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(64u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i110fa4169e3edb82(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = i1e4ab50ce1c36d56(l, lid0, live, x0, x1, x2);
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
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
			let mut t9 = [0u32; 32];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ic395575d6c67cf6b(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[16 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t4 = i1e4ab50ce1c36d56(l, lid0, t0, x0, x1, t3);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t4[r], x3[r])));
	}
	res = R([x3[0]]);
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i112db50a95c06f76(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 120);
		let t11 = splat(8u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t5[0])]);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(480u32);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t10 + cat_w(t18, Z1);
		x8 = lda_u32(t19, t7);
		let t20: R<1>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t24 = [0u32; 16];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 120);
		let t29: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t30: R<1> = R([vaddq_u32(t29[0], t2[0])]);
		let t31: R<1> = R([vmulq_u32(t14[0], t30[0])]);
		let t32: R<1> = R([vaddq_u32(t16[0], t31[0])]);
		let t33: R<1> = R([t32[0]]);
		let t34 = t28 + cat_w(t33, Z1);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37: R<1> = R([vcltq_u32(t36[0], x6[0])]);
			t35 = R([vandq_u32(t35[0], t37[0])]);
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i2e3505a29f6b1e0a(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = x11 as usize;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42: R<1> = R([vandq_u32(t35[0], t41[0])]);
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t42[0], t43[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t44: R<1> = R([vandq_u32(t35[0], live[0])]);
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = R([vandq_u32(t35[0], live[0])]);
		}
		let t46: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t46[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
	}
	if any(&live) {
		let t48: R<2>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t52 = [0u32; 32];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t50[16 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[16 + j] = (t55 >> 32) as u32;
			}
			t48 = core::mem::transmute::<[u32; 32], R<2>>(t52);
		} else {
			t48 = ib9ff796d2a6b1dca(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59: R<1> = R([vcltq_u32(t58[0], x6[0])]);
			t57 = R([vandq_u32(t57[0], t59[0])]);
			if !any(&t57) { break; }
			let t60: R<2>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t64 = [0u32; 32];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[16 + j] = (t67 >> 32) as u32;
				}
				t60 = core::mem::transmute::<[u32; 32], R<2>>(t64);
			} else {
				let t68 = splat(x13);
				t60 = ida10d64194e4ab8c(l, lid0, t57, x12, x7, t68);
			}
			let t69 = x13 as usize;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71: R<1> = R([vandq_u32(t57[0], t70[0])]);
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t71[0], t72[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
			let t73: R<1> = R([vandq_u32(t57[0], live[0])]);
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = R([vandq_u32(t57[0], live[0])]);
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t75[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `square_map_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1134be9f254d3bea(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z2;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<2>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			t12 = R([t13.0, t13.1]);
		} else {
			let t14 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t14, 8);
		}
		x14 = t12;
		let t15 = x14 * x14;
		let t16 = t15 * x14;
		let t17 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), Reg2(t16[0], t16[1]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `runs_slot`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i115fef5e94801565(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(608u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `named_blocks_named_blocks_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1167a97b86d23694(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 16];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z1; 11];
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
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z1;
	x19 = t15;
	x20 = t15;
	x21 = 0u32;
	x22 = id782936bceaff4f0(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..16 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 12));
		let t18 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t18[j] as usize * 12));
		let t19 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t19[j] as usize * 12));
		x25 = t15;
		let t20 = iota(x23);
		let t21 = splat(x22);
		let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
		let mut t23: R<1> = t22;
		if any(&t22) {
			let t24 = splat64(arg0 as usize as u64);
			let t25 = splat(x18);
			let t26 = idc6e3863b9722f4b(l, lid0, t22, t24, t25, t20);
			t23 = R([vbslq_u32(t22[0], t26[0], t23[0])]);
		}
		x26 = t23;
		if any(&x26) {
			let mut t27 = [0u8; 40];
			(t27.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t27.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t27.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t27.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t27.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t27.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t27.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t27.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t27.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t28 = ie4f3c8953b9f5bf5(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = R([vbslq_u32(x26[0], t28[0], x25[0])]);
		}
		let t29 = splat(1u32);
		let t30: R<1> = R([vandq_u32(x25[0], t29[0])]);
		let t31: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t32: R<1> = R([vandq_u32(t31[0], t29[0])]);
		let t33: R<1> = R([vaddq_u32(t30[0], t32[0])]);
		let t34: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))]);
		let t35: R<1> = R([vandq_u32(t34[0], t29[0])]);
		x27 = R([vaddq_u32(t33[0], t35[0])]);
		let t36 = splat(3u32);
		let t37: R<1> = R([vandq_u32(x25[0], t36[0])]);
		let t38: R<1> = R([vcneq_u32(t37[0], t36[0])]);
		x28 = R([vandq_u32(x26[0], t38[0])]);
		let t39 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t40 = Z1;
		let t41: R<1> = R([vmvnq_u32(x28[0])]);
		{
			t40 = R([vbslq_u32(x28[0], t29[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t41[0], t15[0], t40[0])]);
		}
		let t42 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		x30_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t43: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))]);
			let t44: R<1> = R([vandq_u32(t43[0], t29[0])]);
			let t45: R<1> = R([vcneq_u32(t44[0], t15[0])]);
			if any(&t45) {
				let t46: R<1> = R([vaddq_u32(x19[0], x29_0[0])]);
				let t47 = x32;
				x32 = R([vsubq_u32(x32[0], t45[0])]);
				let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
				let t49 = ix_on(t45, t16);
				let t50 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t49, 12);
				let t51 = bits(&t45);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t50);
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x16, t52[j], ((t53[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t55 = cat_w(lo(t50), Z1);
					idd78f41517331159(l, lid0, t45, x16, t48, t55);
				}
			}
			let t56 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t57: R<1> = R([vaddq_u32(x20[0], x30_0[0])]);
			let t58 = splat64(arg0 as usize as u64);
			let t59 = splat(x18);
			let t60 = splat(x15_20);
			let t61 = ida951a5a039503cf(l, lid0, x28, t58, t59, t20, t60);
			let t62 = bits(&x28);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
				let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x17, t63[j], ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, x28, x17, t57, t61);
			}
		}
		x19 = R([vaddq_u32(x19[0], x29_4[0])]);
		x20 = R([vaddq_u32(x20[0], x30_4[0])]);
		x21 = x21.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t66 = ifbc6282b65fafc06(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = ifbc6282b65fafc06(l, lid0, x17, x20, x9, x10, arg8);
}

/// `merge_place_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11d5654c1b51745b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = id6527c2488aacb83(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i65fe7a47a8fef91a(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i121b40612c4e31f3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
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
		let t21 = i6573ee1fbea3ba0b(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `ic_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1232130a5d5eea34(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z1; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = x5;
		return res;
	}
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(t8[0], live[0])]);
	if any(&t9) {
		let t10 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t11: R<1> = R([x1[0]]);
		let t12: R<1> = R([x3[0]]);
		let t13 = cat_w(t11, Z1) * cat_w(t12, Z1);
		let t14 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t15 = i800022d4b7c7e079(l, lid0, live, t10, t13, t14);
		res = x5 + t15;
		return res;
	}
	let t16 = splat(2u32);
	let t17: R<1> = R([vceqq_u32(x2[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		x6 = t4;
		let t19 = x0 + splat64(16u64);
		x7 = lda_u32(t19, live);
		loop {
			let t20: R<1> = R([vsubq_u32(x7[0], x6[0])]);
			let t21: R<1> = R([vcgtq_u32(t20[0], t7[0])]);
			let t22: R<1> = R([vandq_u32(t21[0], live[0])]);
			if !any(&t22) { break; }
			let t23: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t23[0], vdupq_n_s32(-1))]);
			let t24 = i9093d58b20966ed4(l, lid0, live, x0, x8);
			let t25: R<1> = R([vcleq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], live[0])]);
			if any(&t26) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t27 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t28: R<1> = R([x6[0]]);
		let t29: R<1> = R([x3[0]]);
		let t30 = cat_w(t28, Z1) * cat_w(t29, Z1);
		let t31 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t32 = i800022d4b7c7e079(l, lid0, live, t27, t30, t31);
		res = x5 + t32;
		return res;
	}
	let t33 = splat(3u32);
	let t34: R<1> = R([vceqq_u32(x2[0], t33[0])]);
	let t35: R<1> = R([vandq_u32(t34[0], live[0])]);
	if any(&t35) {
		let t36: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let mut t37 = Z2;
		let t38: R<1> = R([vandq_u32(live[0], t36[0])]);
		let t39: R<1> = R([vbicq_u32(live[0], t36[0])]);
		{
			let t40 = splat64(0u64);
			t37 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], t37[r])));
		}
		if any(&t39) {
			let t41: R<2>;
			let t42 = bits(&t39);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t44 = [0u32; 32];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8);
					let t47: u64 = t46 as usize as u64;
					t44[j] = t47 as u32;
					t44[16 + j] = (t47 >> 32) as u32;
				}
				t41 = core::mem::transmute::<[u32; 32], R<2>>(t44);
			} else {
				t41 = iebac7ddb61a85bb8(l, lid0, t39, x0);
			}
			let t48: R<1> = R([x1[0]]);
			let t49: R<1> = R([x3[0]]);
			let t50 = cat_w(t48, Z1) * cat_w(t49, Z1);
			let t51: R<2>;
			let t52 = bits(&t39);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t54 = [0u32; 32];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t53[j]);
					let t57: u64 = t56;
					t54[j] = t57 as u32;
					t54[16 + j] = (t57 >> 32) as u32;
				}
				t51 = core::mem::transmute::<[u32; 32], R<2>>(t54);
			} else {
				t51 = i5ea57dfc800e1234(l, lid0, t39, x3);
			}
			let t58: R<2>;
			let t59 = bits(&t39);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<2>, [u32; 32]>(t41);
				let t61 = core::mem::transmute::<R<2>, [u32; 32]>(t50);
				let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
				let mut t63 = [0u32; 32];
				let mut t64 = t59;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, (t61[16 + j] as u64) << 32 | t61[j] as u64, (t62[16 + j] as u64) << 32 | t62[j] as u64);
					let t66: u64 = t65;
					t63[j] = t66 as u32;
					t63[16 + j] = (t66 >> 32) as u32;
				}
				t58 = core::mem::transmute::<[u32; 32], R<2>>(t63);
			} else {
				t58 = i800022d4b7c7e079(l, lid0, t39, t41, t50, t51);
			}
			t37 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t58[r], t37[r])));
		}
		x9 = t37;
		let t67 = x0 + splat64(32u64);
		let t68 = lda_u64(t67, live);
		let t69 = ic6522407b9f492f1(l, lid0, live, x1, t68);
		let t70 = x5 + t69;
		let t71 = x0 + splat64(40u64);
		let t72 = lda_u64(t71, live);
		let t73 = t70 + t72;
		res = t73 + x9;
		return res;
	}
	let t74 = splat(4u32);
	let t75: R<1> = R([vceqq_u32(x2[0], t74[0])]);
	let t76: R<1> = R([vandq_u32(t75[0], live[0])]);
	if any(&t76) {
		x10 = ibb3056cac68f2731(l, lid0, live, x0);
		let t77 = addrs_w(x10, live);
		x11 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
		let t78 = x0 + splat64(16u64);
		let t79 = lda_u32(t78, live);
		let t80 = cat_w(lo(t79), Z1);
		let t81 = i2ce8e3cd9b29000f(l, lid0, live, t80, x3);
		x12 = t81 * splat64(64u64);
		let t82: R<1> = R([x11[0]]);
		let t83: R<1> = R([x3[0]]);
		let t84 = cat_w(t82, Z1) * cat_w(t83, Z1);
		let t85 = i5ea57dfc800e1234(l, lid0, live, x3);
		x13 = i800022d4b7c7e079(l, lid0, live, x10, t84, t85);
		let t86: R<1> = R([x11[0]]);
		let t87: R<1> = R([x4[0]]);
		let t88 = cat_w(t86, Z1) * cat_w(t87, Z1);
		let t89 = x12 + t88;
		let t90 = i5ea57dfc800e1234(l, lid0, live, x4);
		x14 = i800022d4b7c7e079(l, lid0, live, x10, t89, t90);
		let t91 = splat(127u32);
		x15 = R([vandq_u32(x14[0], t91[0])]);
		let t92 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t93 = shr64(x14, 7u64 as u32);
		let t94: R<1> = R([vandq_u32(x1[0], t91[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96: R<1> = R([x15[0]]);
		let t97 = cat_w(t95, Z1) * cat_w(t96, Z1);
		let t98 = t93 + t97;
		let t99 = i5ea57dfc800e1234(l, lid0, live, x15);
		x16 = i800022d4b7c7e079(l, lid0, live, t92, t98, t99);
		let t100 = x5 + x13;
		res = t100 + x16;
		return res;
	}
	let t101 = iebac7ddb61a85bb8(l, lid0, live, x0);
	let t102: R<1> = R([x1[0]]);
	let t103: R<1> = R([x4[0]]);
	let t104 = cat_w(t102, Z1) * cat_w(t103, Z1);
	let t105 = i5ea57dfc800e1234(l, lid0, live, x4);
	x17 = i800022d4b7c7e079(l, lid0, live, t101, t104, t105);
	let t106 = ibb3056cac68f2731(l, lid0, live, x0);
	let t107: R<1> = R([x3[0]]);
	let t108 = x17 * cat_w(t107, Z1);
	let t109 = i5ea57dfc800e1234(l, lid0, live, x3);
	let t110 = i800022d4b7c7e079(l, lid0, live, t106, t108, t109);
	res = x5 + t110;
	return res;
}

/// `drop_parts_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1258c1a83ec70fba(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i125bbd58c97bcd8e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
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
		let t5: R<1> = R([vandq_u32(t4[0], t3[0])]);
		if any(&t5) {
			let t6 = bits(&t3);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i530c0a62a65041a1(l, lid0, t3, t10, t11, x11, x12, t12, t13, t14);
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
			let mut t18 = [0u32; 16];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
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
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ia5cf6af0419e359e(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = id933629c5db76d12(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t39: R<1>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 16];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i5eb6b67aede8ef98(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = splat64(x2 as usize as u64);
			let t49 = splat64(x3 as usize as u64);
			let t50 = i804f7b60f34b7496(l, lid0, live, arg0, t48, x13, t49, a0);
			let t51: R<2>;
			let t52 = bits(&live);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t54 = [0u32; 32];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t53[j]);
					let t57: u64 = t56 as u64;
					t54[j] = t57 as u32;
					t54[16 + j] = (t57 >> 32) as u32;
				}
				t51 = core::mem::transmute::<[u32; 32], R<2>>(t54);
			} else {
				let t58 = splat64(x2 as usize as u64);
				t51 = i075147a08bfd61a8(l, lid0, live, t58, x13);
			}
			x15 = t51;
			x16 = t32;
			let mut t59: bool = x10 == 1u32;
			if !t59 {
				t59 = x10 == 2u32;
			}
			if t59 {
				let t60: R<1>;
				let t61 = bits(&live);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t63 = [0u32; 16];
					let mut t64 = t61;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t62[j]);
						t63[j] = t65;
					}
					t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
				} else {
					let t66 = splat64(x1 as usize as u64);
					t60 = iad5df55d7c5124bd(l, lid0, live, t66, x9);
				}
				x17 = t60;
				let t67: R<2>;
				let t68 = bits(&live);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t71 = [0u32; 32];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t74 = i9111a9077531fe6f(l, lid0, x1, t73, ((t69[16 + j] as u64) << 32 | t69[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t70[j]);
						t71[j] = vgetq_lane_u32::<0>(t74[0]);
						t71[16 + j] = vgetq_lane_u32::<0>(t74[1]);
					}
					t67 = core::mem::transmute::<[u32; 32], R<2>>(t71);
				} else {
					let t75 = iota(0u32);
					let t76: R<1> = R([vmulq_u32(t75[0], vdupq_n_u32(176))]);
					let t77: R<1> = R([vmulhiq_u32(t75[0], vdupq_n_u32(176))]);
					let t78 = cat_w(lo(t76), lo(t77));
					let t79 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t78;
					let t80 = cat_w(lo(t79), hi(t79));
					t67 = i7e468f2472b2f3aa(l, lid0, live, x1, t80, x15, x7, x8, x9);
				}
				x18 = t67;
				x19 = R([x18[0]]);
				let t81 = shr64(x18, 32u64 as u32);
				x20 = R([t81[0]]);
				let t82: R<1>;
				let t83 = bits(&live);
				if t83.count_ones() <= 2 {
					let t84 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let t85 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut t86 = [0u32; 16];
					let mut t87 = t83;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t89 = i5e9ed02f9de2f17a(l, lid0, splat(u32::MAX), t88, t84[j], t85[j]);
						t86[j] = vgetq_lane_u32::<0>(t89[0]);
					}
					t82 = core::mem::transmute::<[u32; 16], R<1>>(t86);
				} else {
					t82 = i4c123492375bce8f(l, lid0, live, t50.as_ptr() as *const u8, 0u32, x20, x19);
				}
				x21 = t82;
				let mut t90 = live;
				loop {
					let t91 = splat(4294967295u32);
					let t92: R<1> = R([vcneq_u32(x21[0], t91[0])]);
					t90 = R([vandq_u32(t90[0], t92[0])]);
					if !any(&t90) { break; }
					let t93: R<1>;
					let t94 = bits(&t90);
					if t94.count_ones() <= 2 {
						let t95 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t96 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let t97 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t98 = [0u32; 16];
						let mut t99 = t94;
						while t99 != 0 {
							let j = t99.trailing_zeros() as usize;
							t99 &= t99 - 1;
							let t100: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t101 = i80a4886aee81cde3(l, lid0, x1, t100, ((t95[16 + j] as u64) << 32 | t95[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t96[j], t97[j]);
							t98[j] = vgetq_lane_u32::<0>(t101[0]);
						}
						t93 = core::mem::transmute::<[u32; 16], R<1>>(t98);
					} else {
						let t102 = iota(0u32);
						let t103: R<1> = R([vmulq_u32(t102[0], vdupq_n_u32(176))]);
						let t104: R<1> = R([vmulhiq_u32(t102[0], vdupq_n_u32(176))]);
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t93 = i5e5a66e634800b00(l, lid0, t90, x1, t107, x15, x7, x8, x9, x21);
					}
					let t108: R<1> = R([vandq_u32(t90[0], t93[0])]);
					{
						let t109 = ne64(x11, splat64(0u64));
						let t110: R<1> = R([vandq_u32(t109[0], t108[0])]);
						if any(&t110) {
							let t111: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t112 = bits(&t108);
							if t112.count_ones() <= 2 {
								let t113 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
								let t114 = core::mem::transmute::<R<1>, [u32; 16]>(t111);
								let t115 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
								let mut t117 = t112;
								while t117 != 0 {
									let j = t117.trailing_zeros() as usize;
									t117 &= t117 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t113[16 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j], 1i32, t115[j], t116[j]);
								}
							} else {
								let t118 = splat64(x7 as usize as u64);
								let t119 = iota(x8);
								let t120 = splat(1i32 as u32);
								i530c0a62a65041a1(l, lid0, t108, t118, t119, x11, t111, t120, x17, x21);
							}
						}
						let t121 = x16;
						x16 = R([vsubq_u32(x16[0], t108[0])]);
					}
					let t122: R<1> = R([vandq_u32(t90[0], live[0])]);
					let t123: R<1>;
					let t124 = bits(&t122);
					if t124.count_ones() <= 2 {
						let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t126 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t128 = [0u32; 16];
						let mut t129 = t124;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t131 = icbd7fe5bc57616cd(l, lid0, splat(u32::MAX), t130, t125[j], t126[j], t127[j]);
							t128[j] = vgetq_lane_u32::<0>(t131[0]);
						}
						t123 = core::mem::transmute::<[u32; 16], R<1>>(t128);
					} else {
						let t132 = iota(0u32);
						let t133: R<1> = R([vmulq_u32(t132[0], vdupq_n_u32(176))]);
						let t134: R<1> = R([vmulhiq_u32(t132[0], vdupq_n_u32(176))]);
						let t135 = cat_w(lo(t133), lo(t134));
						let t136 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t135;
						let t137 = cat_w(lo(t136), hi(t136));
						t123 = idb067ffc786e3db7(l, lid0, t122, t137, x20, x19, x21);
					}
					x21 = t123;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t138: R<2>;
					let t139 = bits(&live);
					if t139.count_ones() <= 2 {
						let t140 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t141 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t142 = [0u32; 32];
						let mut t143 = t139;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t145 = i9111a9077531fe6f(l, lid0, x1, t144, ((t140[16 + j] as u64) << 32 | t140[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t141[j]);
							t142[j] = vgetq_lane_u32::<0>(t145[0]);
							t142[16 + j] = vgetq_lane_u32::<0>(t145[1]);
						}
						t138 = core::mem::transmute::<[u32; 32], R<2>>(t142);
					} else {
						let t146 = iota(0u32);
						let t147: R<1> = R([vmulq_u32(t146[0], vdupq_n_u32(176))]);
						let t148: R<1> = R([vmulhiq_u32(t146[0], vdupq_n_u32(176))]);
						let t149 = cat_w(lo(t147), lo(t148));
						let t150 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t149;
						let t151 = cat_w(lo(t150), hi(t150));
						t138 = i7e468f2472b2f3aa(l, lid0, live, x1, t151, x15, x7, x8, x9);
					}
					x23 = t138;
					x24 = R([x23[0]]);
					let t152 = shr64(x23, 32u64 as u32);
					x25 = R([t152[0]]);
					let t153: R<1>;
					let t154 = bits(&live);
					if t154.count_ones() <= 2 {
						let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t156 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t157 = [0u32; 16];
						let mut t158 = t154;
						while t158 != 0 {
							let j = t158.trailing_zeros() as usize;
							t158 &= t158 - 1;
							let t159: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t160 = i5e9ed02f9de2f17a(l, lid0, splat(u32::MAX), t159, t155[j], t156[j]);
							t157[j] = vgetq_lane_u32::<0>(t160[0]);
						}
						t153 = core::mem::transmute::<[u32; 16], R<1>>(t157);
					} else {
						t153 = i4c123492375bce8f(l, lid0, live, t50.as_ptr() as *const u8, 0u32, x25, x24);
					}
					x26 = t153;
					let mut t161 = live;
					let mut t162 = Z1;
					loop {
						let t163 = splat(4294967295u32);
						let t164: R<1> = R([vcneq_u32(x26[0], t163[0])]);
						t161 = R([vandq_u32(vbicq_u32(t161[0], t162[0]), t164[0])]);
						if !any(&t161) { break; }
						let t165: R<1>;
						let t166 = bits(&t161);
						if t166.count_ones() <= 2 {
							let t167 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
							let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let t169 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t170 = [0u32; 16];
							let mut t171 = t166;
							while t171 != 0 {
								let j = t171.trailing_zeros() as usize;
								t171 &= t171 - 1;
								let t172: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t173 = i80a4886aee81cde3(l, lid0, x1, t172, ((t167[16 + j] as u64) << 32 | t167[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t168[j], t169[j]);
								t170[j] = vgetq_lane_u32::<0>(t173[0]);
							}
							t165 = core::mem::transmute::<[u32; 16], R<1>>(t170);
						} else {
							let t174 = iota(0u32);
							let t175: R<1> = R([vmulq_u32(t174[0], vdupq_n_u32(176))]);
							let t176: R<1> = R([vmulhiq_u32(t174[0], vdupq_n_u32(176))]);
							let t177 = cat_w(lo(t175), lo(t176));
							let t178 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t177;
							let t179 = cat_w(lo(t178), hi(t178));
							t165 = i5e5a66e634800b00(l, lid0, t161, x1, t179, x15, x7, x8, x9, x26);
						}
						let t180: R<1> = R([vandq_u32(t161[0], t165[0])]);
						if any(&t180) {
							let t181 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t180[0], t181[0], x22[0])]);
							t162 = R([vorrq_u32(t162[0], t180[0])]);
						}
						let t182: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t162[0])]);
						let t183: R<1>;
						let t184 = bits(&t182);
						if t184.count_ones() <= 2 {
							let t185 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t186 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t188 = [0u32; 16];
							let mut t189 = t184;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t191 = icbd7fe5bc57616cd(l, lid0, splat(u32::MAX), t190, t185[j], t186[j], t187[j]);
								t188[j] = vgetq_lane_u32::<0>(t191[0]);
							}
							t183 = core::mem::transmute::<[u32; 16], R<1>>(t188);
						} else {
							let t192 = iota(0u32);
							let t193: R<1> = R([vmulq_u32(t192[0], vdupq_n_u32(176))]);
							let t194: R<1> = R([vmulhiq_u32(t192[0], vdupq_n_u32(176))]);
							let t195 = cat_w(lo(t193), lo(t194));
							let t196 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t195;
							let t197 = cat_w(lo(t196), hi(t196));
							t183 = idb067ffc786e3db7(l, lid0, t182, t197, x25, x24, x26);
						}
						x26 = t183;
					}
					let t198: R<1>;
					let t199 = bits(&live);
					if t199.count_ones() <= 2 {
						let t200 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t201 = [0u32; 16];
						let mut t202 = t199;
						while t202 != 0 {
							let j = t202.trailing_zeros() as usize;
							t202 &= t202 - 1;
							let t203 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t200[j]);
							t201[j] = if t203 { u32::MAX } else { 0 };
						}
						t198 = core::mem::transmute::<[u32; 16], R<1>>(t201);
					} else {
						let t204 = splat64(x1 as usize as u64);
						t198 = i9b718872bf565273(l, lid0, live, t204, x9);
					}
					let t205: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t206: R<1> = R([vshrq_n_u32::<31>(t198[0])]);
					let t207: R<1> = R([vcneq_u32(t205[0], t206[0])]);
					let mut t208 = Z1;
					let t209: R<1> = R([vandq_u32(live[0], t207[0])]);
					let t210: R<1> = R([vbicq_u32(live[0], t207[0])]);
					{
						let t211 = splat(1u32);
						t208 = R([vbslq_u32(t209[0], t211[0], t208[0])]);
					}
					{
						t208 = R([vbslq_u32(t210[0], t32[0], t208[0])]);
					}
					x16 = t208;
				} else {
					let t212: R<1>;
					let t213 = bits(&live);
					if t213.count_ones() <= 2 {
						let t214 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t215 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t216 = [0u32; 16];
						let mut t217 = t213;
						while t217 != 0 {
							let j = t217.trailing_zeros() as usize;
							t217 &= t217 - 1;
							let t218: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t219 = ic2b610701422cb98(l, lid0, x1, t218, ((t214[16 + j] as u64) << 32 | t214[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t215[j]);
							t216[j] = vgetq_lane_u32::<0>(t219[0]);
						}
						t212 = core::mem::transmute::<[u32; 16], R<1>>(t216);
					} else {
						let t220 = iota(0u32);
						let t221: R<1> = R([vmulq_u32(t220[0], vdupq_n_u32(176))]);
						let t222: R<1> = R([vmulhiq_u32(t220[0], vdupq_n_u32(176))]);
						let t223 = cat_w(lo(t221), lo(t222));
						let t224 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t223;
						let t225 = cat_w(lo(t224), hi(t224));
						t212 = ia4179af78b33d600(l, lid0, live, x1, t225, x15, x7, x8, x9);
					}
					let mut t226 = Z1;
					let t227: R<1> = R([vandq_u32(live[0], t212[0])]);
					let t228: R<1> = R([vbicq_u32(live[0], t212[0])]);
					{
						let t229 = splat(1u32);
						t226 = R([vbslq_u32(t227[0], t229[0], t226[0])]);
					}
					{
						t226 = R([vbslq_u32(t228[0], t32[0], t226[0])]);
					}
					x16 = t226;
				}
				let t230 = splat(1u32);
				let t231: R<1> = R([vceqq_u32(x16[0], t230[0])]);
				let t232 = ne64(x11, splat64(0u64));
				let t233: R<1> = R([vandq_u32(t231[0], t232[0])]);
				let t234: R<1> = R([vandq_u32(live[0], t233[0])]);
				{
					let t235 = bits(&t234);
					if t235.count_ones() <= 2 {
						let t236 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let t237 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t238 = t235;
						while t238 != 0 {
							let j = t238.trailing_zeros() as usize;
							t238 &= t238 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t236[16 + j] as u64) << 32 | t236[j] as u64) as usize as *const u8, t237[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t239 = splat64(x7 as usize as u64);
						let t240 = iota(x8);
						let t241 = splat(1i32 as u32);
						let t242 = splat(4294967295u32);
						i530c0a62a65041a1(l, lid0, t234, t239, t240, x11, x12, t241, t242, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ch_rows_ready`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i125cbfec9b65fd18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x10, mut x12] = [Z1; 2];
	let [mut x7, mut x8, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	x7 = ic7a29c5649eb8755(l, lid0, live, x0, x6);
	x8 = i23e7bf80acfcc569(l, lid0, live, x0, x6);
	x9 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x9 < 2u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat64((x9 as i64) as u64);
		x10 = i3c1f4fb54e7ed30e(l, lid0, t0, x0, x4, x5, x7, x8, t2);
		x11 = splat64(0i64 as u64);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vceqq_u32(x10[0], t3[0])]);
		let mut t5 = Z1;
		let t6: R<1> = R([vandq_u32(t0[0], t4[0])]);
		let t7: R<1> = R([vbicq_u32(t0[0], t4[0])]);
		{
			let t8 = Z1;
			t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
		}
		if any(&t7) {
			let t9 = cat_w(lo(x10), Z1);
			let t10 = i88963862ee3f2f85(l, lid0, t7, x0, x4, t9, &mut x11);
			t5 = R([vbslq_u32(t7[0], t10[0], t5[0])]);
		}
		x12 = t5;
		let t11 = splat(1u32);
		let t12: R<1> = R([vceqq_u32(x12[0], t11[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(t0[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(t0[0], t12[0])]);
		if any(&t14) {
			let t16: R<1>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t21 = [0u32; 16];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], ((t20[16 + j] as u64) << 32 | t20[j] as u64) as i64);
					t21[j] = t23;
				}
				t16 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				t16 = ib4ba6d4e10d9f135(l, lid0, t14, x1, x2, x3, x11);
			}
			let t24: R<1> = R([vceqq_u32(t16[0], t3[0])]);
			let t25: R<1> = R([vshrq_n_u32::<31>(t24[0])]);
			t13 = R([vbslq_u32(t14[0], t25[0], t13[0])]);
		}
		{
			let t26 = splat(4u32);
			let t27: R<1> = R([vcneq_u32(x12[0], t26[0])]);
			let t28 = splat(5u32);
			let t29: R<1> = R([vcneq_u32(x12[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vshrq_n_u32::<31>(t30[0])]);
			t13 = R([vbslq_u32(t15[0], t31[0], t13[0])]);
		}
		let t32: R<1> = R([vtstq_u32(t13[0], t13[0])]);
		let t33: R<1> = R([vandq_u32(t0[0], t32[0])]);
		{
			let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t33[0], t34[0], res[0])]);
			live = R([vbicq_u32(live[0], t33[0])]);
		}
		let t35: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t36 = x9;
		x9 = x9.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_atomic_add_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i126b40898dc693a6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i134b55065fae8a2a(l, lid0, live, x0, x1b, x1i);
	let t1 = splat(x2);
	res = i0ea53484ad1218db(l, lid0, live, t0, t1);
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1275d705c296c00b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = ix_on(t4, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8: R<1> = R([x2[0]]);
		let t9 = t7 + cat_w(t8, Z1);
		let t10 = lda_u8(t9, t4);
		let t11 = splat(123i32 as u32);
		let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
		t5 = R([vbslq_u32(t4[0], t12[0], t5[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t13) {
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(x2[0], t14[0])]);
		x3 = R([vbslq_u32(t13[0], t15[0], x3[0])]);
		x4 = R([vbslq_u32(t13[0], x3[0], x4[0])]);
		let mut t16 = t13;
		loop {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words1(x4);
					t22[j] = x4_j as u32;
					x4 = regs1(t22);
				}
				break;
			}
			let t23 = ix_on(t16, t0);
			let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 24);
			let t25: R<1> = R([vcltq_u32(x4[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t16[0], t25[0])]);
			let mut t27: R<1> = t25;
			if any(&t26) {
				let t28 = ix_on(t26, t0);
				let t29 = ld_u64(x0b as *const u8, t28, 24);
				let t30: R<1> = R([x4[0]]);
				let t31 = t29 + cat_w(t30, Z1);
				let t32 = lda_u8(t31, t26);
				let t33 = splat(125i32 as u32);
				let t34: R<1> = R([vcneq_u32(t32[0], t33[0])]);
				t27 = R([vbslq_u32(t26[0], t34[0], t27[0])]);
			}
			t16 = R([vandq_u32(t16[0], t27[0])]);
			if !any(&t16) { break; }
			let t35: R<1> = R([vandq_u32(t16[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t13, t0);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 24);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t13[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t13[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t14[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t13[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t0);
		let t46 = ld_u64(x0b as *const u8, t45, 24);
		let t47 = ix_on(t44, t0);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 24);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
			let mut t54 = [0u32; 16];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
		} else {
			t49 = i10dfb54ebaf6a1b2(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = R([vbslq_u32(t44[0], t49[0], x5[0])]);
		x4 = R([vbslq_u32(t44[0], t49[0], x4[0])]);
		let t57 = splat(4294967295u32);
		let t58: R<1> = R([vceqq_u32(x4[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t44[0], t58[0])]);
		{
			res = R([vbslq_u32(t59[0], t57[0], res[0])]);
			live = R([vbicq_u32(live[0], t59[0])]);
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t0);
		let t61 = ld_u64(x0b as *const u8, t60, 24);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t67 = [0u32; 16];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t62 = ibf118471dbc77c47(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t70 = splat(4294967295u32);
		let t71: R<1> = R([vceqq_u32(x6[0], t70[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			res = R([vbslq_u32(t72[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t72[0])]);
		}
		if any(&live) {
			let t73 = splat(55296u32);
			let t74: R<1> = R([vcgeq_u32(x6[0], t73[0])]);
			let t75 = splat(56320u32);
			let t76: R<1> = R([vcltq_u32(x6[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(t74[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(live[0], t77[0])]);
			let mut t79: R<1> = t77;
			if any(&t78) {
				let t80 = splat(1u32);
				let t81: R<1> = R([vaddq_u32(x5[0], t80[0])]);
				let t82 = ix_on(t78, t0);
				let t83 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t82, 24);
				let t84: R<1> = R([vcltq_u32(t81[0], t83[0])]);
				t79 = R([vbslq_u32(t78[0], t84[0], t79[0])]);
			}
			let t85: R<1> = R([vandq_u32(live[0], t79[0])]);
			let mut t86: R<1> = t79;
			if any(&t85) {
				let t87 = ix_on(t85, t0);
				let t88 = ld_u64(x0b as *const u8, t87, 24);
				let t89: R<1> = R([x5[0]]);
				let t90 = t88 + cat_w(t89, Z1);
				let t91 = lda_u8(t90, t85);
				let t92 = splat(92i32 as u32);
				let t93: R<1> = R([vceqq_u32(t91[0], t92[0])]);
				t86 = R([vbslq_u32(t85[0], t93[0], t86[0])]);
			}
			let t94: R<1> = R([vandq_u32(live[0], t86[0])]);
			let mut t95: R<1> = t86;
			if any(&t94) {
				let t96 = ix_on(t94, t0);
				let t97 = ld_u64(x0b as *const u8, t96, 24);
				let t98 = splat(1u32);
				let t99: R<1> = R([vaddq_u32(x5[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t97 + cat_w(t100, Z1);
				let t102 = lda_u8(t101, t94);
				let t103 = splat(117i32 as u32);
				let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
				t95 = R([vbslq_u32(t94[0], t104[0], t95[0])]);
			}
			let t105: R<1> = R([vandq_u32(live[0], t95[0])]);
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 24);
				let t108 = splat(2u32);
				let t109: R<1> = R([vaddq_u32(x5[0], t108[0])]);
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 24);
				let t112: R<1>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = core::mem::transmute::<R<2>, [u32; 32]>(t107);
					let t115 = core::mem::transmute::<R<1>, [u32; 16]>(t109);
					let t116 = core::mem::transmute::<R<1>, [u32; 16]>(t111);
					let mut t117 = [0u32; 16];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t114[16 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
						t117[j] = t119;
					}
					t112 = core::mem::transmute::<[u32; 16], R<1>>(t117);
				} else {
					t112 = i10dfb54ebaf6a1b2(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t120: R<1> = R([vceqq_u32(x7[0], t70[0])]);
				let mut t121 = Z1;
				let t122: R<1> = R([vandq_u32(t105[0], t120[0])]);
				let t123: R<1> = R([vbicq_u32(t105[0], t120[0])]);
				{
					t121 = R([vbslq_u32(t122[0], t70[0], t121[0])]);
				}
				if any(&t123) {
					let t124 = ix_on(t123, t0);
					let t125 = ld_u64(x0b as *const u8, t124, 24);
					let t126: R<1> = R([vaddq_u32(x5[0], t108[0])]);
					let t127: R<1>;
					let t128 = bits(&t123);
					if t128.count_ones() <= 2 {
						let t129 = core::mem::transmute::<R<2>, [u32; 32]>(t125);
						let t130 = core::mem::transmute::<R<1>, [u32; 16]>(t126);
						let t131 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t132 = [0u32; 16];
						let mut t133 = t128;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t129[16 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j], t131[j]);
							t132[j] = t134;
						}
						t127 = core::mem::transmute::<[u32; 16], R<1>>(t132);
					} else {
						t127 = ibf118471dbc77c47(l, lid0, t123, t125, t126, x7);
					}
					t121 = R([vbslq_u32(t123[0], t127[0], t121[0])]);
				}
				x8 = t121;
				let t135: R<1> = R([vcgeq_u32(x8[0], t75[0])]);
				let t136 = splat(57344u32);
				let t137: R<1> = R([vcltq_u32(x8[0], t136[0])]);
				let t138: R<1> = R([vandq_u32(t135[0], t137[0])]);
				let t139: R<1> = R([vandq_u32(t105[0], t138[0])]);
				if any(&t139) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t139[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t140: R<1> = R([vsubq_u32(x6[0], t73[0])]);
					let t141: R<1> = R([vshlq_u32(t140[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t142 = splat(65536u32);
					let t143: R<1> = R([vaddq_u32(t142[0], t141[0])]);
					let t144: R<1> = R([vsubq_u32(x8[0], t75[0])]);
					let t145: R<1> = R([vaddq_u32(t143[0], t144[0])]);
					res = R([vbslq_u32(t139[0], t145[0], res[0])]);
					live = R([vbicq_u32(live[0], t139[0])]);
				}
			}
			if any(&live) {
				let t146: R<1>;
				let t147 = bits(&live);
				if t147.count_ones() <= 2 {
					let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t149 = [0u32; 16];
					let mut t150 = t147;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t148[j]);
						t149[j] = if t151 { u32::MAX } else { 0 };
					}
					t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
				} else {
					t146 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t152 = Z1;
				let t153: R<1> = R([vandq_u32(live[0], t146[0])]);
				let t154: R<1> = R([vbicq_u32(live[0], t146[0])]);
				{
					t152 = R([vbslq_u32(t153[0], x6[0], t152[0])]);
				}
				{
					t152 = R([vbslq_u32(t154[0], t70[0], t152[0])]);
				}
				res = R([vbslq_u32(live[0], t152[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `cache_grows`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12904d9fceec0513(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = icdebbcf750390b4c(l, lid0, live, x0);
	res = 2u32.wrapping_mul(((x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) > t0;
	return res;
}

/// `sk_group_add_own_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12a4889f462eadd2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = i24ea38e103f52e09(l, lid0, live, x1, x5, x2);
		i47bcbb732c7b333d(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `po_drawn`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12e3a33a3a39847a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u64, x3: R<1>) {
	let mut x5: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	i552d74c646e1f3d0(l, lid0, live, x0, x1);
	let t0: R<1> = R([x3[0]]);
	let t1 = cat_w(t0, Z1) * splat64(11400714819323198485u64);
	x4 = splat64(x2) ^ t1;
	x5 = 63u32;
	loop {
		if !(x5 >= 1u32) { break; }
		x4 = x4 + splat64(11400714819323198485u64);
		x6 = x4;
		let t2 = shr64(x6, 30u64 as u32);
		let t3 = x6 ^ t2;
		x6 = t3 * splat64(13787848793156543929u64);
		let t4 = shr64(x6, 27u64 as u32);
		let t5 = x6 ^ t4;
		x6 = t5 * splat64(10723151780598845931u64);
		let t6 = shr64(x6, 31u64 as u32);
		x6 = x6 ^ t6;
		let t7: u64 = x5.wrapping_add(1u32) as u64;
		let t8 = splat(t7 as u32);
		let t9 = splat((t7 >> 32) as u32);
		let (mut t10xl, mut t10xh, mut t10yl, mut t10yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t10xl.as_mut_ptr().add(0), x6[0]); vst1q_u32(t10xh.as_mut_ptr().add(0), x6[1]); vst1q_u32(t10yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t10yh.as_mut_ptr().add(0), t9[0]);
		for j in 0..16 { let q = (((t10xh[j] as u64) << 32 | t10xl[j] as u64) as u64).checked_rem(((t10yh[j] as u64) << 32 | t10yl[j] as u64) as u64).unwrap_or(0) as u64; t10xl[j] = q as u32; t10xh[j] = (q >> 32) as u32; }
		let t11: R<1> = R([vld1q_u32(t10xl.as_ptr().add(0))]);
		let t12: R<1> = R([vld1q_u32(t10xh.as_ptr().add(0))]);
		let t13 = cat_w(t11, t12);
		x7 = R([t13[0]]);
		let t14 = splat(24u32);
		let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		let t16 = splat(x5);
		let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
		let t18 = ix_on(live, t17);
		x8 = ld_u8(x0 as *const u8, t18, 1);
		let t19: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		let t20: R<1> = R([vaddq_u32(t19[0], x7[0])]);
		let t21 = ix_on(live, t20);
		let t22 = ld_u8(x0 as *const u8, t21, 1);
		let t23: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		let t24 = splat(x5);
		let t25: R<1> = R([vaddq_u32(t23[0], t24[0])]);
		let t26 = words1(t25);
		stj_u8(live, t22, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
		let t27: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		let t28: R<1> = R([vaddq_u32(t27[0], x7[0])]);
		let t29 = words1(t28);
		stj_u8(live, x8, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = x5;
		x5 = x5.wrapping_sub(1u32);
	}
}

/// `clif_bloom_mask`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1338ada4d665977c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	x6 = x4.wrapping_shr(0u64 as u32) as u32;
	x7 = x6 & 63u32;
	x8 = 1u64;
	x9 = x8.wrapping_shl(((x7 & 63u32) as u64) as u32);
	x10 = x5 | x9;
	x11 = x4.wrapping_shr(6u64 as u32) as u32;
	x12 = x11 & 63u32;
	x13 = 1u64;
	x14 = x13.wrapping_shl(((x12 & 63u32) as u64) as u32);
	x15 = x10 | x14;
	x16 = x4.wrapping_shr(12u64 as u32) as u32;
	x17 = x16 & 63u32;
	x18 = 1u64;
	x19 = x18.wrapping_shl(((x17 & 63u32) as u64) as u32);
	x20 = x15 | x19;
	x21 = x4.wrapping_shr(18u64 as u32) as u32;
	x22 = x21 & 63u32;
	x23 = 1u64;
	x24 = x23.wrapping_shl(((x22 & 63u32) as u64) as u32);
	x25 = x20 | x24;
	x26 = x4.wrapping_shr(24u64 as u32) as u32;
	x27 = x26 & 63u32;
	x28 = 1u64;
	x29 = x28.wrapping_shl(((x27 & 63u32) as u64) as u32);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `consolidate_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1345a92e764646f6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8a736af0189a1ff8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8a736af0189a1ff8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_word_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i134b55065fae8a2a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1i[0]]);
	let t1 = splat64(x0.wrapping_add(x1b as usize) as usize as u64) + cat_w(t0, Z1);
	res = cat_w(lo(t1), hi(t1));
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i134db334b3d78469(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 312);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i319dbab33a37e43a(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 312);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 312);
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

