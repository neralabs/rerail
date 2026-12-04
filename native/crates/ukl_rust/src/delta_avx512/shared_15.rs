//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_bloom_mask`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a2018214846db0e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<2> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x13: u64 = 0;
	let mut x18: u64 = 0;
	let mut x23: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x3, mut x6, mut x7, mut x11, mut x12, mut x16, mut x17, mut x21, mut x22, mut x26, mut x27] = [Z1; 11];
	let [mut x4, mut x9, mut x10, mut x14, mut x15, mut x19, mut x20, mut x24, mut x25, mut x29, mut x30] = [Z2; 11];
	let mut live = k;
	let mut res = Z2;
	x3 = Z1;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	let t0 = shr64(x4, 0u64 as u32);
	x6 = R([t0[0]]);
	let t1 = splat(63u32);
	x7 = R([vandq_u32(x6[0], t1[0])]);
	x8 = 1u64;
	let t2: R<1> = R([vandq_u32(x7[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	x9 = shlv64(splat64(x8), t3);
	x10 = splat64(x5) | x9;
	let t4 = shr64(x4, 6u64 as u32);
	x11 = R([t4[0]]);
	x12 = R([vandq_u32(x11[0], t1[0])]);
	x13 = 1u64;
	let t5: R<1> = R([vandq_u32(x12[0], t1[0])]);
	let t6: R<1> = R([t5[0]]);
	x14 = shlv64(splat64(x13), t6);
	x15 = x10 | x14;
	let t7 = shr64(x4, 12u64 as u32);
	x16 = R([t7[0]]);
	x17 = R([vandq_u32(x16[0], t1[0])]);
	x18 = 1u64;
	let t8: R<1> = R([vandq_u32(x17[0], t1[0])]);
	let t9: R<1> = R([t8[0]]);
	x19 = shlv64(splat64(x18), t9);
	x20 = x15 | x19;
	let t10 = shr64(x4, 18u64 as u32);
	x21 = R([t10[0]]);
	x22 = R([vandq_u32(x21[0], t1[0])]);
	x23 = 1u64;
	let t11: R<1> = R([vandq_u32(x22[0], t1[0])]);
	let t12: R<1> = R([t11[0]]);
	x24 = shlv64(splat64(x23), t12);
	x25 = x20 | x24;
	let t13 = shr64(x4, 24u64 as u32);
	x26 = R([t13[0]]);
	x27 = R([vandq_u32(x26[0], t1[0])]);
	x28 = 1u64;
	let t14: R<1> = R([vandq_u32(x27[0], t1[0])]);
	let t15: R<1> = R([t14[0]]);
	x29 = shlv64(splat64(x28), t15);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `wave_semi_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a55b97627a9cbaa(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a6f4be587adc416(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u64).write_unaligned(x2);
	} else {
		i61a0e71d612ff442(l, lid0, live, x0, x1, x2, 64u32);
	}
}

/// `merge_sketch_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a761deddae0d0ed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ib017c0bbc353321e(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `wave_semi_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a95e9a6969dccb9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4aec923015830e9b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [u8; 80] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = iccf92246b536d40a(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = iee711960cdf35c4e(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3: R<1> = R([vcltq_u32(x1[0], t2[0])]);
		let t4 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t6) {
			let t7 = splat(x6);
			let t8: R<1> = R([vcgeq_u32(x1[0], t7[0])]);
			(*x3) = t8;
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(live[0], (*x3)[0])]);
			let t11: R<1> = R([vbicq_u32(live[0], (*x3)[0])]);
			if any(&t10) {
				let t12: R<1>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 16];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = ie713fe6cb41d6eb5(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20: R<1> = R([vaddq_u32(t12[0], x1[0])]);
				let t21 = splat(x6);
				let t22: R<1> = R([vsubq_u32(t20[0], t21[0])]);
				let t23: R<2>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
					let mut t26 = [0u32; 32];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						t26[j] = vgetq_lane_u32::<0>(t29[0]);
						t26[16 + j] = vgetq_lane_u32::<0>(t29[1]);
					}
					t23 = core::mem::transmute::<[u32; 32], R<2>>(t26);
				} else {
					let t30: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t31 = splat64(t30 as usize as u64);
					let t32 = splat(1u32);
					t23 = ifcc406ae282bdf4e(l, lid0, t10, t31, t22, t32);
				}
				let t33: R<1> = R([t23[0]]);
				t9 = R([vbslq_u32(t10[0], t33[0], t9[0])]);
			}
			{
				let t34 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t35: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				t9 = R([vbslq_u32(t11[0], t35[0], t9[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t36 = splat(x6.wrapping_add(x7));
		x1 = R([vsubq_u32(x1[0], t36[0])]);
		let t37 = iccf92246b536d40a(l, lid0, live, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t37.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t38 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `sk_group_add_own_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4aed83168e9bdc00(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = i3a4e02407586ac3c(l, lid0, live, x1, x5, x2);
		i101fc97853361543(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `shape_ix_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b513513f7fb3c00(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3: R<1> = R([vcltq_u32(t2[0], x4[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `tot_a`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b515f2edafd1adb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 184);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t3, 184);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(128u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b6dd2b37eb7f785(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9d7d5c5c7e3eed44(l, lid0, live, x0, x1, x2);
	let t1 = iccf92246b536d40a(l, lid0, live, x0, t0);
	res = i457757166ace662b(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `is_delta`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7806d9e7fd4f05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = R([vceqq_u32(t1[0], t2[0])]);
	return res;
}

/// `wave_retract_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bc2dffff68b091b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iab1a8b86649e58bf(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iab1a8b86649e58bf(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_rows_width`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c0345905153113b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = icfa297f5b042d1cb(l, lid0, live, x0, x3, x4);
	x6 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned();
	res = x6;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c39b7ff97783366(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x3 = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x4 = ic57c785734ba70e1(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = R([vmulq_u32(x3[0], t0[0])]);
	x6 = R([vsubq_u32(x2[0], x5[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x6[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x4[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i6254dc6f3fd1a3f8(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t10 = i11147e2cfb25aaf0(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12: R<1> = R([vandq_u32(x5[0], t11[0])]);
			x7 = ic78b82b75579f94e(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14: R<1> = R([vsubq_u32(t13[0], x6[0])]);
			let t15: R<1> = R([vmulq_u32(t14[0], t0[0])]);
			let t16: R<1> = R([t15[0]]);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24: R<1> = R([vandq_u32(t8[0], t23[0])]);
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t28[r], x7[r])));
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t32[r], x7[r])));
				let t33 = splat(4294967295u32);
				let t34: R<1> = R([vandq_u32(x7[0], t33[0])]);
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z1) + t35;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t36[r], x7[r])));
				let t37 = x4 + x7;
				let t38: R<1> = R([t37[0]]);
				res = R([vbslq_u32(t24[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = R([vaddq_u32(x5[0], t6[0])]);
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcleq_u32(x12[0], x2[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41 = i097996eee91be24d(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t42[r], x11[r])));
				let t43: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t44: R<1> = R([vaddq_u32(x12[0], t6[0])]);
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<1> = R([x11[0]]);
			res = R([vbslq_u32(live[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_enckeys_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c63e6bc559bb054(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `k0_pass_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cb1ec191fedf8e5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic9b2a2b6cf15b18b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9b2a2b6cf15b18b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cc31d54e4656c4e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = Z1;
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t5 = splat(1u32);
		let t6: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t6[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9: R<1> = R([vcneq_u32(x3[0], t8[0])]);
		let t10: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t5[0], t14[0])]);
			}
			{
				let t17 = splat(224u32);
				let t18: R<1> = R([vcltq_u32(x3[0], t17[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t16[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t16[0], t18[0])]);
				{
					let t22 = splat(2u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					let t23 = splat(240u32);
					let t24: R<1> = R([vcltq_u32(x3[0], t23[0])]);
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(t21[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t21[0], t24[0])]);
					{
						let t28 = splat(3u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						let t29 = splat(4u32);
						t25 = R([vbslq_u32(t27[0], t29[0], t25[0])]);
					}
					t19 = R([vbslq_u32(t21[0], t25[0], t19[0])]);
				}
				t14 = R([vbslq_u32(t16[0], t19[0], t14[0])]);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t11[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32: R<1> = R([vcltq_u32(t31[0], x4[0])]);
				let t33: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
				let t34: R<1> = R([vandq_u32(t32[0], t33[0])]);
				t30 = R([vandq_u32(t30[0], t34[0])]);
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t36: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t36[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t40: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t39[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t40[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t41: R<1> = R([vandq_u32(t30[0], live[0])]);
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t11[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t43: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t44: R<1> = R([vandq_u32(live[0], t43[0])]);
			if any(&t44) {
				let t45 = i7d881ea48724f194(l, lid0, t44, t8, &mut (*x2));
				res = R([vbslq_u32(t44[0], t45[0], res[0])]);
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t47: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6)]);
				let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[0])]);
				let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[0])]);
				let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[0])]);
				let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[0])]);
				let t54: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[0])]);
				let t55: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t54[0])]);
				let t56 = t55;
				't57: {
					let t58: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], Z))]);
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i7d881ea48724f194(l, lid0, t58, t59, &mut (*x2));
						res = R([vbslq_u32(t58[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t58[0])]);
					}
					let t61: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(1)))]);
					if any(&t61) {
						let t62 = i7d881ea48724f194(l, lid0, t61, t8, &mut (*x2));
						res = R([vbslq_u32(t61[0], t62[0], res[0])]);
						live = R([vbicq_u32(live[0], t61[0])]);
					}
					let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(2)))]);
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i7d881ea48724f194(l, lid0, t63, t64, &mut (*x2));
						res = R([vbslq_u32(t63[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t63[0])]);
					}
					let t66: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(3)))]);
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i7d881ea48724f194(l, lid0, t66, t67, &mut (*x2));
						res = R([vbslq_u32(t66[0], t68[0], res[0])]);
						live = R([vbicq_u32(live[0], t66[0])]);
					}
					let t69: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(4)))]);
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i7d881ea48724f194(l, lid0, t69, t70, &mut (*x2));
						res = R([vbslq_u32(t69[0], t71[0], res[0])]);
						live = R([vbicq_u32(live[0], t69[0])]);
					}
					let t72: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(5)))]);
					if any(&t72) {
						let t73 = i1da042293aaab877(l, lid0, t72, x0, &mut (*x1));
						x7 = R([vbslq_u32(t72[0], t73[0], x7[0])]);
						let t74 = splat(4294967295u32);
						let t75: R<1> = R([vceqq_u32(x7[0], t74[0])]);
						let mut t76 = Z1;
						let t77: R<1> = R([vandq_u32(t72[0], t75[0])]);
						let t78: R<1> = R([vbicq_u32(t72[0], t75[0])]);
						{
							t76 = R([vbslq_u32(t77[0], t74[0], t76[0])]);
						}
						if any(&t78) {
							let t79 = i7d881ea48724f194(l, lid0, t78, x7, &mut (*x2));
							t76 = R([vbslq_u32(t78[0], t79[0], t76[0])]);
						}
						res = R([vbslq_u32(t72[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
					}
					let t80: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(6)))]);
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t82: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t80[0], t82[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t83 = i7d881ea48724f194(l, lid0, t80, t8, &mut (*x2));
						res = R([vbslq_u32(t80[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
				}
			}
		}
	}
	res
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cd57f57ba400b85(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i0ea53484ad1218db(l, lid0, live, t4, x1);
}

/// `ukl_sg_min_native`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce11e8ecc33cbf9(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let mut t2: u32 = u32::MAX;
	for j in 0..16 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.min(x); } }
	res = t2 as u32;
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8aae76d67fdb1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rl_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d161fe0eda8cb85(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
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
		let t3 = i35c2d45e0abb7129(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = i35c2d45e0abb7129(l, lid0, live, x0, x3, x4, t4);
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
		let t15 = id6f1e83777cd4bf5(l, lid0, live, x0, t8, &mut x7, &mut x9);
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

/// `rec_a`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fc0f9a8c091bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7abf1f3b9c786e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `clif_rows_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d811ae6bb673851(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z1; 11];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x5 = lda_u32(t4, live);
	x6 = x5;
	x7 = R([vaddq_u32(x3[0], t1[0])]);
	let t5 = splat(18446744073709551608u64 as u32);
	x8 = R([vandq_u32(x7[0], t5[0])]);
	let t6 = splat(8u32);
	x9 = R([vmulq_u32(x6[0], t6[0])]);
	x10 = R([vaddq_u32(x8[0], x9[0])]);
	x11 = x4;
	let t7 = splat(776u32);
	x12 = R([vmulq_u32(x11[0], t7[0])]);
	x13 = R([vaddq_u32(x10[0], x12[0])]);
	res = x13;
	return res;
}

/// `house_probe_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e08250c9b31b211(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_tg_reduce64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e10f74ab2c336b8(l: &Launch, lid0: u32, x0: u32, mut x1: R<2>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x5 = x2 & 15u32;
	x6 = x2 >> 4;
	x7 = x3.checked_div(16u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		let t0 = i662b0223043f9759(l, lid0, x1, x8);
		x1 = i0c8f0abfc36d3c6c(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 15))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let t5: R<1> = R([x1[0]]);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<1> = R([t7[0]]);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t8)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x9 = ((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		x9 = if46d1f2ab5c86547(l, lid0, x0, x9, t10);
		let t11 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `by_pos`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e465fa279c09936(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vaddq_u32(t0[0], x1[0])]);
	let t2 = iota(x2.wrapping_add(a0));
	res = i253e0dd0264d720e(l, lid0, live, x0, t1, t2);
	return res;
}

/// `merge_enckeys_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e497f16890d8e53(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4c63e6bc559bb054(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4c63e6bc559bb054(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_pass_docs_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4e09772ec9ec45(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i57debe07090db760(l, lid0, live, arg0, x2);
	res = iedeb8262966b3b5c(l, lid0, live, t0);
	return res;
}

/// `enc_word`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7ae9276bf36931(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>, x5: R<1>, x6: R<1>) -> R<2> {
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
				let t51 = if713f41a201846b2(l, lid0, t49, x0b, x0i, x3b, x3i, x16);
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
				x22 = ie541cb1a28bf6dd7(l, lid0, t103, x0b, x0i, x3b, x3i, x20);
				let t105: R<1> = R([vceqq_u32(x4[0], t0[0])]);
				let mut t106 = Z2;
				let t107: R<1> = R([vandq_u32(t103[0], t105[0])]);
				let t108: R<1> = R([vbicq_u32(t103[0], t105[0])]);
				if any(&t107) {
					let t109 = if713f41a201846b2(l, lid0, t107, x0b, x0i, x3b, x3i, x22);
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
				x24 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t132, 184);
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
						let t139 = bits(&t138);
						if t139.count_ones() <= 2 {
							let mut t140 = t139;
							while t140 != 0 {
								let j = t140.trailing_zeros() as usize;
								t140 &= t140 - 1;
								let t141 = core::mem::transmute::<R<2>, [u32; 32]>(x24);
								let mut x24_j: *const u8 = ((t141[16 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8;
								let t142 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
								let mut x26_j: u64 = (t142[16 + j] as u64) << 32 | t142[j] as u64;
								let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
								let mut x27_j: u32 = t143[j];
								let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
								let mut x28_j: u32 = t144[j];
								let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
								let mut x29_j: u32 = t145[j];
								loop {
									if !(x28_j.wrapping_sub(x27_j) > 1u32) { break; }
									x29_j = x27_j.wrapping_add(x28_j).checked_div(2u32).unwrap_or(0);
									if (((x24_j.wrapping_add((((((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x29_j).wrapping_mul((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(48u32)) as u64) as usize) as *const u64).read_unaligned()) <= (x26_j)) {
										x27_j = x29_j;
									} else {
										x28_j = x29_j;
									}
								}
								let mut t146 = words1(x27);
								t146[j] = x27_j as u32;
								x27 = regs1(t146);
								let mut t147 = words1(x28);
								t147[j] = x28_j as u32;
								x28 = regs1(t147);
								let mut t148 = words1(x29);
								t148[j] = x29_j as u32;
								x29 = regs1(t148);
							}
							break;
						}
						let t149: R<1> = R([vsubq_u32(x28[0], x27[0])]);
						let t150: R<1> = R([vcgtq_u32(t149[0], t25[0])]);
						t138 = R([vandq_u32(t138[0], t150[0])]);
						if !any(&t138) { break; }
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
									let t197 = i8e8c8f05a0dfba13(l, lid0, splat(u32::MAX), (t194[16 + j] as u64) << 32 | t194[j] as u64);
									t195[j] = t197;
								}
								t192 = core::mem::transmute::<[u32; 16], R<1>>(t195);
							} else {
								t192 = i36ce1f07c91d220a(l, lid0, t184, t191);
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
									let t242 = if713f41a201846b2(l, lid0, t238, x0b, x0i, x3b, x3i, t241);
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
									let t371 = i8e8c8f05a0dfba13(l, lid0, splat(u32::MAX), (t368[16 + j] as u64) << 32 | t368[j] as u64);
									t369[j] = t371;
								}
								t366 = core::mem::transmute::<[u32; 16], R<1>>(t369);
							} else {
								t366 = i36ce1f07c91d220a(l, lid0, t350, t365);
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
					let t402 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t401, 184);
					let t403 = ix_on(t399, t400);
					let t404 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(56u64 as usize) as *const u8, t403, 184);
					let t405: R<1> = R([t404[0]]);
					let t406 = t402 + cat_w(t405, Z1);
					let t407: R<1> = R([vmulq_u32(t6[0], x5[0])]);
					let t408 = ix_on(t399, t400);
					let t409 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t408, 184);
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
							x55 = if713f41a201846b2(l, lid0, t470, x0b, x0i, x3b, x3i, x53);
							x56 = t0;
							x57 = x11;
							let mut t472 = t470;
							loop {
								let t473 = bits(&t472);
								if t473.count_ones() <= 2 {
									let mut t474 = t473;
									while t474 != 0 {
										let j = t474.trailing_zeros() as usize;
										t474 &= t474 - 1;
										let t475 = core::mem::transmute::<R<2>, [u32; 32]>(x50);
										let mut x50_j: *const u8 = ((t475[16 + j] as u64) << 32 | t475[j] as u64) as usize as *const u8;
										let t476 = core::mem::transmute::<R<2>, [u32; 32]>(x55);
										let mut x55_j: i64 = ((t476[16 + j] as u64) << 32 | t476[j] as u64) as i64;
										let t477 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
										let mut x56_j: u32 = t477[j];
										let t478 = core::mem::transmute::<R<1>, [u32; 16]>(x57);
										let mut x57_j: u32 = t478[j];
										let t479 = core::mem::transmute::<R<1>, [u32; 16]>(x58);
										let mut x58_j: u32 = t479[j];
										loop {
											if !(x56_j < x57_j) { break; }
											x58_j = x56_j.wrapping_add(x57_j).checked_div(2u32).unwrap_or(0);
											if (((x50_j.wrapping_add((((8u32).wrapping_mul(x58_j)) as u64) as usize) as *const i64).read_unaligned()) < (x55_j)) {
												x56_j = x58_j.wrapping_add(1u32);
											} else {
												x57_j = x58_j;
											}
										}
										let mut t480 = words1(x56);
										t480[j] = x56_j as u32;
										x56 = regs1(t480);
										let mut t481 = words1(x57);
										t481[j] = x57_j as u32;
										x57 = regs1(t481);
										let mut t482 = words1(x58);
										t482[j] = x58_j as u32;
										x58 = regs1(t482);
									}
									break;
								}
								let t483: R<1> = R([vcltq_u32(x56[0], x57[0])]);
								t472 = R([vandq_u32(t472[0], t483[0])]);
								if !any(&t472) { break; }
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

/// `st_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7f85ed6c92bde8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t6 = splat(255u32);
	res = R([vandq_u32(t5[0], t6[0])]);
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea0ba58beddf592(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i802454d4e888592b(l, lid0, live, x0);
	let t1 = i4fc4a558b1a67e64(l, lid0, live, x0, 0u32);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `sk_end_few`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea6c23c99a3b0f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & (!4096i64.wrapping_sub(1i64));
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = i0811a12302195364(l, lid0, live, x1);
	x6 = i0811a12302195364(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let mut t0: bool = x5;
		if t0 {
			t0 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() >= x3;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) < 4096i64;
		}
		x5 = t1;
		let mut t2: bool = x6;
		if t2 {
			let t3: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			t2 = i0811a12302195364(l, lid0, live, t3);
		}
		x6 = t2;
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	if x5 {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			(x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		(x0.wrapping_add(24usize) as *mut i64).write_unaligned(x3);
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
		(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t6: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t6 = 1u32;
			} else {
				t6 = 0u32;
			}
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t6 as u64));
			(x0.wrapping_add(2384usize).wrapping_add((((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) as u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64)));
			let t7 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t8 = i6872a027d986fbe8(l, lid0, live, x0, x1, x2);
		(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
		(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
	} else {
		if x6 {
			i81cd153d6211179d(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t9: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t10: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i35b2ba8b658743f1(l, lid0, live, x0, t9, t10);
				let t11 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t12 = id4f92de0a7d7b1fd(l, lid0, live, x0, x1, x2);
		} else {
			i799eab891560be4c(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t13: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t14: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i5762d2261d77eb42(l, lid0, live, x0, t13, t14);
				let t15 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			i5762d2261d77eb42(l, lid0, live, x0, x1, x2);
			id69a61805849c379(l, lid0, live, x0);
		}
	}
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eacd5e1499c754b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = splat(4u32);
		let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		t0 = ic39856a46d5322aa(l, lid0, live, x0.wrapping_add(32usize), t6, x2);
	} else {
		let t7 = splat64(a3 as usize as u64);
		let t8 = splat(a4);
		t0 = ic3bf9e2590c16834(l, lid0, live, t7, t8, x1, x2);
	}
	res = t0;
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eaf8151f7556cfb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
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
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i65bfa0175d23efec(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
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

/// `side_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecaf2ebb6448d25(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `change_rows_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ed785b49774c94f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `consolidate_passes_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4efd7cf50e1df04b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6564c6be76bafd7d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6564c6be76bafd7d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f183bad7316eb74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f31f119f8080060(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 200] {
	let mut x2 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `merge_xpasses_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f491c39f5c52c18(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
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

/// `enc_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fac18e7d22801c1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: bool) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3;
	if t0 {
		t0 = a0 == 0u32;
	}
	let t1: i64;
	if t0 {
		t1 = i374fc5cc2022dc77(l, lid0, live, x0, a1.wrapping_add(x2), 0u32);
	} else {
		t1 = 0i64;
	}
	res = t1;
	return res;
}

/// `clif_rel_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fc4a558b1a67e64(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = ia453644f7f2680f4(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `sk_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fcc8480e509d425(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3: R<1> = R([vmulq_u32(x1[0], t2[0])]);
		let t4 = splat(x2);
		let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
		let t6 = splat(1u32);
		let t7: R<1> = R([vsubq_u32(t5[0], t6[0])]);
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z1;
		let t11 = words1(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z1;
		let t13: R<1> = R([vcgtq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t0[0], t13[0])]);
		{
			let t15 = splat((x2 as u8) as u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

