//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_few_remove`.
pub(super) unsafe fn i264bff052c7e5ed0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) -> R<16> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(16u64);
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let mut t4 = Z8;
		let t5 = x0 + splat64(1360u64);
		let t6 = t5 + splat64((x3 as u64).wrapping_mul(16u64));
		let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
		let t8 = lda_u64(t7, t0);
		let t9 = ne64(t8, x1);
		let t10 = t9 & t0;
		if any(&t10) {
			t4 = t4 | t0;
		}
		let t11: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r])));
		if any(&t11) {
			let t12 = x0 + splat64(1360u64);
			let t13 = t12 + splat64((x3 as u64).wrapping_mul(16u64));
			let t14 = t13 + splat64(1u64.wrapping_mul(8u64));
			let t15 = lda_u64(t14, t0);
			let t16 = ge64s(splat64(0i64 as u64), t15);
			let t17 = t16 & t0;
			if any(&t17) {
				let t18 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t0, t18, res);
				live = live & !t0;
			}
			let t19: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r])));
			if any(&t19) {
				let t20 = x0 + splat64(1360u64);
				let t21 = t20 + splat64((x3 as u64).wrapping_mul(16u64));
				let t22 = t21 + splat64(1u64.wrapping_mul(8u64));
				let t23 = lda_u64(t22, t0);
				let t24 = t23 - x2;
				let t25 = lt64s(splat64(0i64 as u64), t24);
				let mut t26 = Z16;
				let t27 = t0 & t25;
				let t28 = t0 & !t25;
				{
					let t29 = x0 + splat64(1360u64);
					let t30 = t29 + splat64((x3 as u64).wrapping_mul(16u64));
					let t31 = t30 + splat64(1u64.wrapping_mul(8u64));
					let t32 = lda_u64(t31, t27);
					let t33 = t32 - x2;
					t26 = bsl_w(t27, t33, t26);
				}
				{
					let t34 = splat64(0i64 as u64);
					t26 = bsl_w(t28, t34, t26);
				}
				let t35 = x0 + splat64(1360u64);
				let t36 = t35 + splat64((x3 as u64).wrapping_mul(16u64));
				let t37 = t36 + splat64(1u64.wrapping_mul(8u64));
				sta_u64(t37, t0, t26);
				let t38 = x0 + splat64(1360u64);
				let t39 = t38 + splat64((x3 as u64).wrapping_mul(16u64));
				let t40 = t39 + splat64(1u64.wrapping_mul(8u64));
				let t41 = lda_u64(t40, t0);
				res = bsl_w(t0, t41, res);
				live = live & !t0;
			}
		}
		let t42 = t0 & live;
		let t43 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t44 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t44, res);
		return res;
	}
	res
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn i2672a3797d42e9b0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [Z8; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t22, t23);
	i3449e96f1db73b5d(l, lid0, arg0, arg2, 1i32 != 0, t18, t21, t24, x9, x10, arg8, arg8_x7);
}

/// `bi_kept`.
pub(super) unsafe fn i26a2ce5f3e60b2a6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat64_n(arg0 as usize as u64);
	let t1 = splat_n(a0);
	let t2 = i657c78f6584def85(l, lid0, live, t0, t1, x2);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any_n(&t3) {
		let t5 = splat64_n(arg0 as usize as u64);
		let t6 = splat_n(a1);
		let t7 = i657c78f6584def85(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `sk_reg`.
#[inline]
pub(super) unsafe fn i26b8899bbd894cbb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = shr64(x0, 56u64 as u32);
	res = lo(t0);
	return res;
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn i271e05f276ffb34c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(352u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	res = lo_n(t2);
	return res;
}

/// `consolidate_open_inner`.
pub(super) unsafe fn i27cf8c251dd6a6c2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	ib509071126ef2f90(l, lid0, t22.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = !t27;
	let mut t29: R<8> = t27;
	if any(&t28) {
		let t30 = i3a9ca5f6474f16e3(l, lid0, t28, t22.as_ptr() as *const u8, 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat64(arg0 as usize as u64);
		let t32 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i14dcb7a8e787edf1(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = i4beaff460365082e(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = if641a39680684fdd(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = t38 * t39;
		let t41 = i23ab1fbdaf8fc6fa(l, lid0, live, t33, t35, t40);
		i07cb332edfcc78fe(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 3u32, arg5);
		let t42 = iac1e5aade7120a4a(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i1defd55ba1c63eef(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			i45940d78d953d26a(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `phase_pstarts`.
pub(super) unsafe fn i27e8ba0737ec0c14(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & !t1;
	let mut t3: R<2> = t1;
	if any_n(&t2) {
		let t4 = i61081bbe9af63b42(l, lid0, t2, x0b, x0i, x1b, x1i, x2);
		let t5 = splat_n(1u32);
		let t6 = x2 - t5;
		let t7 = i61081bbe9af63b42(l, lid0, t2, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64_n(t4, t7);
		t3 = bsl_r(t2, t8, t3);
	}
	let mut t9 = Z2;
	let t10 = live & t3;
	let t11 = live & !t3;
	{
		let t12 = splat_n(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	let t13 = iota_n(x1i);
	let t14 = ix_on_n(live, t13);
	let t15 = ld_u64_n(x1b as *const u8, t14, 64);
	let t16 = ix_on_n(live, t13);
	let t17 = ld_u32_n(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18 = splat_n(4u32);
	let t19 = t18 * x2;
	let t20 = t17 + t19;
	let t21: R<2> = lo_n(t20);
	let t22 = t15 + cat_w_n(t21, Z2);
	sta_u32_n(t22, live, t9);
}

/// `same_cols`.
pub(super) unsafe fn i286350d43f8adefe(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<2>, x3: R<4>, x4: R<2>, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat_n(if x6 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any_n(&t0) { break; }
		let t2 = splat64_n(arg0 as usize as u64);
		let t3 = splat_n(x1);
		let t4 = splat_n(x6);
		let t5 = ie6d83da4ca3fb487(l, lid0, t0, t2, t3, x2, t4);
		let t6 = splat_n(x6);
		let t7 = i64ca4bf1e36de82e(l, lid0, t0, x3, x4, t6);
		let t8 = ne64_n(t5, t7);
		let t9 = t0 & t8;
		{
			let t10 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t0 & live;
		let t12 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t13 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = live & !live;
	}
	res
}

/// `rr_string`.
pub(super) unsafe fn i2889471a1aa42940(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = i386889471733000c(l, lid0, live, x0, x1);
	let t1 = iota_n(0u32);
	let t2 = ix_on_n(live, t1);
	x3_0 = ld_u64_n((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w_n(x3_0, live);
	let t4 = ix_on_n(live, t1);
	x3_8 = ld_u32_n((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on_n(live, t1);
	x3_12 = ld_u32_n((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ib16d8e7ba418c146(l, lid0, live, x0, x1);
	let t7 = splat_n(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat_n(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo_n(x3_8);
	let t14 = x3_0 + cat_w_n(t13, Z2);
	let t15 = addrs_w_n(t14, live);
	let t16 = ldj_u8_n(|j| (t15[j] as *const u8) as *const u8);
	let t17 = splat_n(34i32 as u32);
	let t18 = cne_r(t16, t17);
	let t19 = t12 | t18;
	let t20 = splat_n(1u32);
	let t21 = x3_12 - t20;
	let t22: R<2> = lo_n(t21);
	let t23 = x3_0 + cat_w_n(t22, Z2);
	let t24 = addrs_w_n(t23, live);
	let t25 = ldj_u8_n(|j| (t24[j] as *const u8) as *const u8);
	let t26 = cne_r(t25, t17);
	let t27 = t19 | t26;
	let t28 = live & t27;
	{
		let t29 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t28, t29, res);
		live = live & !t28;
	}
	if any_n(&live) {
		x4_0 = splat64_n((0usize as *const u8) as usize as u64);
		let t30 = addrs_w_n(x4_0, live);
		let t31 = Z2;
		x4_8 = t31;
		x4_12 = t31;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t32 = addrs_w_n(x4_0, live);
		x4_8 = x3_8 + t20;
		x4_12 = x3_12 - t20;
		x4_16 = 1i32 != 0;
		let t33 = iota_n(x2i);
		let t34 = words2(t33);
		stj_u64_n(live, x4_0, |j| (x2b as *mut u8).add(t34[j] as usize * 56));
		let t35 = words2(t33);
		stj_u32_n(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t35[j] as usize * 56));
		let t36 = words2(t33);
		stj_u32_n(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat_n(if x4_16 { 1 } else { 0 });
		let t38 = words2(t33);
		stj_u8_n(live, t37, |j| (x2b.wrapping_add(16) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat_n(x4_17 as u32);
		let t40 = words2(t33);
		stj_u8_n(live, t39, |j| (x2b.wrapping_add(17) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat_n(x4_18 as u32);
		let t42 = words2(t33);
		stj_u16_n(live, t41, |j| (x2b.wrapping_add(18) as *mut u8).add(t42[j] as usize * 56));
		let t43 = splat_n(x4_20);
		let t44 = words2(t33);
		stj_u32_n(live, t43, |j| (x2b.wrapping_add(20) as *mut u8).add(t44[j] as usize * 56));
		let mut t45 = [[0u8; 24]; 8];
		let t46 = words4(x4_0);
		let t47 = words2(x4_8);
		let t48 = words2(x4_12);
		for j in 0..8 { (t45[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8); (t45[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t47[j]); (t45[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t48[j]); (t45[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t45[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t45[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t45[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t49 = i9d542d4e99be6826(l, lid0, live, t45.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t49, res);
		live = live & !live;
	}
	res
}

/// `rel_create`.
pub(super) unsafe fn i28e7aefa6edbb2e7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(1u32);
	let t1 = x4 + t0;
	let t2 = splat_n(776u32);
	let t3 = t1 * t2;
	let t4 = splat_n(256u32);
	x7 = t4 + t3;
	let t5 = splat_n(64u32);
	x8 = ice3c2905909b07c4(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat_n(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any_n(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat_n(x9);
			let t10 = clt_r(t9, x7);
			let t11 = t10 & live;
			if !any_n(&t11) { break; }
			let t12 = splat_n(x9);
			let t13 = x8 + t12;
			let t14: R<2> = lo_n(t13);
			let t15 = x0 + cat_w_n(t14, Z2);
			let t16 = splat64_n(0u64);
			sta_u64_n(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z2;
		let t18 = x8 + t17;
		let t19: R<2> = lo_n(t18);
		let t20 = x0 + cat_w_n(t19, Z2);
		sta_u32_n(t20, live, x4);
		let t21 = splat_n(208u32);
		let t22 = x8 + t21;
		let t23: R<2> = lo_n(t22);
		let t24 = x0 + cat_w_n(t23, Z2);
		sta_u32_n(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<2> = lo_n(x8);
		let t31 = x0 + cat_w_n(t30, Z2);
		let t32 = t31 + splat64_n(16u64);
		sta_u16_n(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z2;
		let t35 = live & t33;
		let t36 = live & !t33;
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat_n(32u32);
		let t38 = x8 + t37;
		let t39: R<2> = lo_n(t38);
		let t40 = x0 + cat_w_n(t39, Z2);
		sta_u32_n(t40, live, t34);
		let t41 = splat_n(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44 = ic129d84c0ab7bd9b(l, lid0, live, x6);
		let t45 = iota_n(x3i);
		let t46: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(t45[r])));
		let t47: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(t45[r])));
		let t48 = cat_w_n(t46, t47);
		let t49 = splat64_n(x3b as usize as u64) + t48;
		let t50 = cat_w_n(lo_n(t49), hi_n(t49));
		i11ff91d71adb1d81(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat_n(4u32);
		let t51 = splat_n(72u32);
		let t52 = x8 + t51;
		let t53 = x8 + t4;
		let t54 = x4 * t2;
		let t55 = t53 + t54;
		ie4f4213e3f6c0188(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `layer_part_of`.
pub(super) unsafe fn i2948cbf1e1ae8891(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(48u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = splat_n(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64_n(0i64 as u64);
		t5 = bsl_w_n(t6, t8, t5);
	}
	if any_n(&t7) {
		let t9 = x0 + splat64_n(48u64);
		let t10 = addrs_w_n(t9, t7);
		let t11 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
		let t12 = iaeae5219156e2431(l, lid0, t7, x0, x1, t11);
		t5 = bsl_w_n(t7, t12, t5);
	}
	res = t5;
	return res;
}

/// `sk_label_slot`.
pub(super) unsafe fn i2949c9afe1bb9537(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>) -> R<8> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u64(t0, live);
	let t2: R<8> = lo(t1);
	let t3 = splat(1u32);
	x2 = t2 - t3;
	let t4 = ie470f66fecb60874(l, lid0, live, x1);
	let t5: R<8> = lo(t4);
	x3 = t5 & x2;
	loop {
		let t6 = x0 + splat64(18768u64);
		let t7: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t8: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t9 = cat_w(t7, t8);
		let t10 = t6 + t9;
		let t11 = t10 + splat64(0u64.wrapping_mul(8u64));
		let t12 = lda_u64(t11, live);
		let t13 = ne64(t12, splat64((-1i64) as u64));
		let t14 = x0 + splat64(18768u64);
		let t15: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t16: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = t18 + splat64(0u64.wrapping_mul(8u64));
		let t20 = lda_u64(t19, live);
		let t21 = ne64(t20, x1);
		let t22 = t13 & t21;
		let t23 = t22 & live;
		if !any(&t23) { break; }
		let t24 = x3 + t3;
		x3 = t24 & x2;
	}
	res = x3;
	return res;
}

/// `ukl_tg_exclusive_max`.
pub(super) unsafe fn i2a1babb70acd0c91(l: &Launch, lid0: u32, x0: R<8>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z8; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		x9 = i8ad9ca34aaa548ae(l, lid0, splat(u32::MAX), x7, x8);
		let t0 = cgt_r(x9, x7);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3 = cge_r(t1, t2);
		let t4 = t3 & t0;
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = i8ad9ca34aaa548ae(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z8;
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			x10 = bsl_r(t8, t6, x10);
		}
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(31u32);
		let t11 = ceq_r(t9, t10);
		let t12 = live & t11;
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x7)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (arg8.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17 = cgt_r(t16, x10);
	let mut t18 = Z8;
	let t19 = !t17;
	{
		let t20 = splat(x11);
		t18 = bsl_r(t17, t20, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 32];
	let t22 = words8(x15_0);
	for j in 0..32 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..32 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i2a9c15b9e860e4ec(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 40u32);
	let t1 = x3 * t0;
	let t2 = ib8570f6411ba0096(l, lid0, live, x0, x1, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat_n(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = ib8570f6411ba0096(l, lid0, live, x0, x1, x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `rr_of`.
pub(super) unsafe fn i2ad3b7e3ae7bf60a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>) -> [[u8; 168]; 8] {
	let mut x6 = [[0u8; 168]; 8];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any_n(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota_n(0u32);
	let t2 = words2(t1);
	stj_u64_n(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words2(t1);
	stj_u64_n(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words2(t1);
	stj_u64_n(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = words2(t1);
	stj_u64_n(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t6[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t7 = x4 + splat64_n(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64);
		let t8 = addrs_w_n(t7, live);
		let t9 = ldj_u32_n(|j| (t8[j] as *const u8) as *const u8);
		let t10 = words2(t1);
		stj_u32_n(live, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t10[j] as usize * 168));
		let t11 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i2ad8ce84b6a27182(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = i4406fdc793b5f108(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z8);
	return res;
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn i2b1343e48406fe26(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64_n(4294967295u64);
		res = bsl_w_n(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = splat_n(1u32);
		x3 = x2 - t4;
		x4 = i65b5a0c1d9d3e275(l, lid0, live, x0, x1, x3);
		let t5 = lo_n(x4) & t4;
		let t6 = eq64_n(cat_w_n(t5, Z2), splat64_n(0u64));
		let t7 = live & t6;
		{
			let t8 = cat_w_n(lo_n(x3), Z2);
			res = bsl_w_n(t7, t8, res);
			live = live & !t7;
		}
		if any_n(&live) {
			let t9 = shr64_n(x4, 2u64 as u32);
			x5 = lo_n(t9);
			let t10 = x5 - t4;
			let t11 = cge_r(t10, x2);
			let t12 = live & t11;
			{
				let t13 = splat64_n(4294967295u64);
				res = bsl_w_n(t12, t13, res);
				live = live & !t12;
			}
			if any_n(&live) {
				x6 = x2 - x5;
				let t14 = splat_n(2u32);
				let t15 = lo_n(x4) & t14;
				let t16 = ne64_n(cat_w_n(t15, Z2), splat64_n(0u64));
				let t17 = live & t16;
				{
					let t18 = cat_w_n(lo_n(x6), Z2);
					res = bsl_w_n(t17, t18, res);
					live = live & !t17;
				}
				if any_n(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = live & t19;
					{
						let t21 = splat64_n(4294967295u64);
						res = bsl_w_n(t20, t21, res);
						live = live & !t20;
					}
					if any_n(&live) {
						let t22: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t23 = splat_n(t22 as u32);
						let t24 = splat_n((t22 >> 32) as u32);
						let t25 = t23 | x6;
						let t26 = cat_w_n(t25, lo_n(t24));
						res = bsl_w_n(live, t26, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn i2c0bac028ddc62eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i3021422fab473a0a(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `runs_len`.
pub(super) unsafe fn i2c980dc5553c8aba(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(336u64);
	let t1 = addrs_w_n(t0, live);
	x1 = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	let t2 = x0 + splat64_n(332u64);
	let t3 = addrs_w_n(t2, live);
	x2 = ldj_u32_n(|j| (t3[j] as *const u8) as *const u8);
	let t4 = clt_r(x1, x2);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		t5 = bsl_r(t6, x1, t5);
	}
	{
		t5 = bsl_r(t7, x2, t5);
	}
	res = t5;
	return res;
}

/// `merge_stats_items_inner`.
pub(super) unsafe fn i2d6a55603a220c8d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i595cc01f1126dbf6(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i2e07af6cd76c9d65(l: &Launch, lid0: u32, x0: u32, mut x1: R<16>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = Z16;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	x5 = x2 & 31u32;
	x6 = x2 >> 5;
	x7 = x3.checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		let t0 = i88236bb6eb66468f(l, lid0, x1, x8);
		let t1 = idb70788c6567ea6f(l, lid0, x0, n64(x1, 0), n64(t0, 0));
		let t2 = idb70788c6567ea6f(l, lid0.wrapping_add(8u32), x0, n64(x1, 1), n64(t0, 1));
		let t3 = idb70788c6567ea6f(l, lid0.wrapping_add(16u32), x0, n64(x1, 2), n64(t0, 2));
		let t4 = idb70788c6567ea6f(l, lid0.wrapping_add(24u32), x0, n64(x1, 3), n64(t0, 3));
		x1 = j64([t1, t2, t3, t4]);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 31))) {
	} else {
		let t5 = iota(x5);
		let t6 = Z8;
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<8> = lo(x1);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t9)[j]);
			}
			let t11 = shr64(x1, 32u64 as u32);
			let t12: R<8> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t12)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t14: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t15 = splat64(t14);
		x9 = i0c1a991f3ed19ee8(l, lid0, x0, x9, t15);
		let t16 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `ix_entry`.
pub(super) unsafe fn i2e2f7a30dd16443e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: u32, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4 = t2 + t3;
	let t5 = n32(live, 0);
	let t6 = if any_n(&t5) { ie7218ad1dca5d62b(l, lid0, t5, n64(x0, 0), n32(t4, 0), 8u32) } else { Z2 };
	let t7 = n32(live, 1);
	let t8 = if any_n(&t7) { ie7218ad1dca5d62b(l, lid0.wrapping_add(8u32), t7, n64(x0, 1), n32(t4, 1), 8u32) } else { Z2 };
	let t9 = n32(live, 2);
	let t10 = if any_n(&t9) { ie7218ad1dca5d62b(l, lid0.wrapping_add(16u32), t9, n64(x0, 2), n32(t4, 2), 8u32) } else { Z2 };
	let t11 = n32(live, 3);
	let t12 = if any_n(&t11) { ie7218ad1dca5d62b(l, lid0.wrapping_add(24u32), t11, n64(x0, 3), n32(t4, 3), 8u32) } else { Z2 };
	let t13 = j32([t6, t8, t10, t12]);
	let t14 = splat(120u32);
	let t15 = x2 * t14;
	res = t13 + t15;
	return res;
}

/// `cache_slots`.
pub(super) unsafe fn i2e498b993849e592(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(360u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	x1 = lo_n(t2);
	let t3 = Z2;
	let t4 = ceq_r(x1, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		t5 = bsl_r(t6, t3, t5);
	}
	{
		let t8 = splat_n(24u32);
		let t9 = x1 + t8;
		let t10: R<2> = lo_n(t9);
		let t11 = x0 + cat_w_n(t10, Z2);
		let t12 = addrs_w_n(t11, t7);
		let t13 = ldj_u32_n(|j| (t12[j] as *const u8) as *const u8);
		t5 = bsl_r(t7, t13, t5);
	}
	res = t5;
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn i2e6e3deea1f06701(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(1u32);
	let t1 = x0 + t0;
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(400u32);
	res = t4 + t3;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i2eb4cecb1cf74690(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat_n(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = ia468854036d71917(l, lid0, t0, x0, x3);
		let t4 = iota_n(0u32);
		let t5 = ix_on_n(t0, t4);
		x4_32 = ld_u32_n((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on_n(t0, t4);
		x4_36 = ld_u32_n((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on_n(t0, t4);
		x4_40 = ld_u32_n((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = Z2;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any_n(&t14) {
			x3 = x4_40;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t16 = splat_n(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn i2f0d7d0c9d692a1e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x22, mut x24, mut x25] = [Z8; 6];
	let [mut x15, mut x16, mut x17] = [Z16; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i6faf95624718c2a6(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = i5666b9a2c516bdc8(l, lid0, splat(u32::MAX), x16);
	let t23 = i2e6e3deea1f06701(l, lid0, splat(u32::MAX), x18);
	let t24 = cat_w(lo(t23), Z8);
	let t25 = ida023589e87e34fb(l, lid0, splat(u32::MAX), arg5, 2u32, t24);
	if !(t25) {
		return;
	}
	let t26 = ceq_r(x13, t0);
	let t27 = iota(x9);
	let t28 = ceq_r(t27, t0);
	let t29 = t26 & t28;
	if any(&t29) {
		let t30 = splat64(arg0 as usize as u64);
		let t31 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i14dcb7a8e787edf1(l, lid0, t29, t30, t31);
		let t33 = ia9128b6d8edd236c(l, lid0, t29, t32);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t34 = ifbb8f552ae6be899(l, lid0, t29, x17);
			let t35 = splat(3u32);
			let t36 = t34 - t35;
			let t37 = splat(x20);
			let t38 = t36 + t37;
			let t39 = i686cc659cedf39ca(l, lid0, t29, x17, t38);
			let t40 = iea200951c49cb80f(l, lid0, t29, t39.as_ptr() as *const u8, 0u32);
			x22 = ibe07b04a4b602632(l, lid0, t29, t33.as_ptr() as *const u8, 0u32, t39.as_ptr() as *const u8, 0u32, t40);
			let t41 = splat(4294967295u32);
			let t42 = ceq_r(x22, t41);
			let mut t43 = Z8;
			let t44 = t29 & t42;
			let t45 = t29 & !t42;
			{
				t43 = bsl_r(t44, t0, t43);
			}
			{
				t43 = bsl_r(t45, x22, t43);
			}
			let t46 = x15 + splat64(384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64);
			let t47: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
			sta_u32(t46, t29, t43);
			let t48 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t49 = i593ba73f8ced2c7b(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = i89857f9d7f93f602(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t50 = live;
	loop {
		let t51 = iota(x26);
		let t52 = clt_r(t51, x25);
		t50 = t50 & t52;
		if !any(&t50) { break; }
		let t53 = iota(0u32);
		let t54: R<8> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(168))));
		let t55: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(168))));
		let t56 = cat_w(lo(t54), lo(t55));
		let t57 = splat64((t49.as_ptr() as *const u8) as usize as u64) + t56;
		let t58 = cat_w(lo(t57), hi(t57));
		let t59 = n32(t50, 0);
		let t60 = if any_n(&t59) { i19d57182bb0b1155(l, lid0, t59, n64(t58, 0), n32(t51, 0)) } else { Z2 };
		let t61 = n32(t50, 1);
		let t62 = if any_n(&t61) { i19d57182bb0b1155(l, lid0.wrapping_add(8u32), t61, n64(t58, 1), n32(t51, 1)) } else { Z2 };
		let t63 = n32(t50, 2);
		let t64 = if any_n(&t63) { i19d57182bb0b1155(l, lid0.wrapping_add(16u32), t63, n64(t58, 2), n32(t51, 2)) } else { Z2 };
		let t65 = n32(t50, 3);
		let t66 = if any_n(&t65) { i19d57182bb0b1155(l, lid0.wrapping_add(24u32), t65, n64(t58, 3), n32(t51, 3)) } else { Z2 };
		let t67 = j32([t60, t62, t64, t66]);
		let mut t68 = Z8;
		let t69 = t50 & t67;
		let t70 = t50 & !t67;
		{
			let t71 = splat(1u32);
			t68 = bsl_r(t69, t71, t68);
		}
		{
			t68 = bsl_r(t70, t0, t68);
		}
		let t72 = x24 + t68;
		x24 = bsl_r(t50, t72, x24);
		let t73 = t50 & live;
		x26 = x26.wrapping_add(x10);
	}
	let t74 = i72356638ef934b81(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t74);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t75 = ceq_r(t27, t0);
		let t76 = live & t75;
		{
			let t77 = splat(4u32);
			let t78 = t77 * x13;
			let t79 = splat(400u32);
			let t80 = t79 + t78;
			let t81: R<8> = lo(t80);
			let t82 = x15 + cat_w(t81, Z8);
			sta_u32(t82, t76, x24);
		}
	}
}

/// `k0_pass_place_items_n`.
pub(super) unsafe fn i2f612c3872f74583(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x9 = Z8;
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i6faf95624718c2a6(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	let t7 = x6 + splat64(320u64);
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(320u64 as u64 as usize));
	let t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10 = ne64(t9, splat64(18446744073709551615u64));
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15: R<8>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words16(x6);
			let t18 = words8(x9);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as usize as u64);
				let t22 = splat(t18[j]);
				let t23 = i59e26fd0a64bf471(l, lid0, splat(u32::MAX), t21, t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t15 = regs8(t19);
		} else {
			t15 = i59e26fd0a64bf471(l, lid0, t13, x6, x9);
		}
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i3003d336025dee1a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat_n(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w_n(lo_n(t1), Z2);
	res = i14bfea601b9fee85(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `merge_sort_items_n`.
pub(super) unsafe fn i3021422fab473a0a(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = idafc51b2bb995be7(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i3030b5bb4997407d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<16> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<8> = lo(t7);
	let t9 = x0 + cat_w(t8, Z8);
	let t10 = lda_u8(t9, live);
	let t11 = Z8;
	let t12 = cne_r(t10, t11);
	let mut t13 = Z16;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		let t16 = t0 * x1;
		let t17: R<8> = lo(t16);
		let t18 = x3 + cat_w(t17, Z8);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = t21 * x1;
		let t23: R<8> = lo(t22);
		let t24 = x3 + cat_w(t23, Z8);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i30393d867bff4f74(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z16; 5];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		let t5 = lt64(x4, x5);
		let t6 = t5 & live;
		if !any(&t6) { break; }
		let t7 = x4 + x5;
		let t8 = splat(2u32);
		let (mut t9xl, mut t9xh, mut t9yl, mut t9yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t9xl.as_mut_ptr().add(0), t7[0]); vst1q_u32(t9xh.as_mut_ptr().add(0), t7[8]); vst1q_u32(t9yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t9yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(4), t7[1]); vst1q_u32(t9xh.as_mut_ptr().add(4), t7[9]); vst1q_u32(t9yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t9yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(8), t7[2]); vst1q_u32(t9xh.as_mut_ptr().add(8), t7[10]); vst1q_u32(t9yl.as_mut_ptr().add(8), t8[2]); vst1q_u32(t9yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(12), t7[3]); vst1q_u32(t9xh.as_mut_ptr().add(12), t7[11]); vst1q_u32(t9yl.as_mut_ptr().add(12), t8[3]); vst1q_u32(t9yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(16), t7[4]); vst1q_u32(t9xh.as_mut_ptr().add(16), t7[12]); vst1q_u32(t9yl.as_mut_ptr().add(16), t8[4]); vst1q_u32(t9yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(20), t7[5]); vst1q_u32(t9xh.as_mut_ptr().add(20), t7[13]); vst1q_u32(t9yl.as_mut_ptr().add(20), t8[5]); vst1q_u32(t9yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(24), t7[6]); vst1q_u32(t9xh.as_mut_ptr().add(24), t7[14]); vst1q_u32(t9yl.as_mut_ptr().add(24), t8[6]); vst1q_u32(t9yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(28), t7[7]); vst1q_u32(t9xh.as_mut_ptr().add(28), t7[15]); vst1q_u32(t9yl.as_mut_ptr().add(28), t8[7]); vst1q_u32(t9yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t9xh[j] as u64) << 32 | t9xl[j] as u64) as u64).checked_div(((t9yh[j] as u64) << 32 | t9yl[j] as u64) as u64).unwrap_or(0) as u64; t9xl[j] = q as u32; t9xh[j] = (q >> 32) as u32; }
		let t10: R<8> = R([vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4)), vld1q_u32(t9xl.as_ptr().add(8)), vld1q_u32(t9xl.as_ptr().add(12)), vld1q_u32(t9xl.as_ptr().add(16)), vld1q_u32(t9xl.as_ptr().add(20)), vld1q_u32(t9xl.as_ptr().add(24)), vld1q_u32(t9xl.as_ptr().add(28))]);
		let t11: R<8> = R([vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4)), vld1q_u32(t9xh.as_ptr().add(8)), vld1q_u32(t9xh.as_ptr().add(12)), vld1q_u32(t9xh.as_ptr().add(16)), vld1q_u32(t9xh.as_ptr().add(20)), vld1q_u32(t9xh.as_ptr().add(24)), vld1q_u32(t9xh.as_ptr().add(28))]);
		x6 = cat_w(t10, t11);
		let t12 = x6 * splat64(32u64);
		let t13 = x3 + t12;
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = t15 & live;
		if any(&t16) {
			x4 = x6 + splat64(1u64);
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = x4 * splat64(32u64);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t17 & t21;
	let mut t23 = Z16;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26 = x4 * splat64(32u64);
		let t27 = x3 + t26;
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `own_same`.
pub(super) unsafe fn i31062641076cfc29(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat_n(x6);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = x4 + splat64_n((x6 as u64).wrapping_mul(4u64));
		let t4 = addrs_w_n(t3, t0);
		let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
		let t6 = i3003d336025dee1a(l, lid0, t0, x0, x1, x2, t5);
		let t7 = x4 + splat64_n((x6 as u64).wrapping_mul(4u64));
		let t8 = addrs_w_n(t7, t0);
		let t9 = ldj_u32_n(|j| (t8[j] as *const u8) as *const u8);
		let t10 = i3003d336025dee1a(l, lid0, t0, x0, x1, x3, t9);
		let t11 = ne64_n(t6, t10);
		let t12 = t0 & t11;
		{
			let t13 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		let t15 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t16 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_count_items_n`.
pub(super) unsafe fn i31231b97ab777833(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x9 = Z8;
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i6faf95624718c2a6(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	res = i59e26fd0a64bf471(l, lid0, live, x6, x9);
	return res;
}

/// `stat_items`.
pub(super) unsafe fn i315b21c8ed3259c4(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t1, 36);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t3, 36);
	let t5 = t2 * t4;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t6, 36);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t8, 36);
	let t10 = t7 * t9;
	let t11 = t5 + t10;
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t12, 36);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t14, 36);
	let t16 = t13 * t15;
	res = t11 + t16;
	return res;
}

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn i3178496b69a16f39(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z8;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = iac1e5aade7120a4a(l, lid0, live, x9);
					}
					if t6 {
						i9d87fe6f1590986e(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = ie085129e4fb6e3a7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z8;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z8;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<8>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i729803cf1fbf4178(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i729803cf1fbf4178(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i9d87fe6f1590986e(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `semi_change_semi_items_inner`.
pub(super) unsafe fn i31a4d7a3cbc363c1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = n32(live, 0);
					let t12 = if any_n(&t11) { Some(ifbc28ab93f782049(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(ifbc28ab93f782049(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(ifbc28ab93f782049(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(ifbc28ab93f782049(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
					t6 = t12.or(t14).or(t16).or(t18).unwrap();
				} else {
					t6 = 0u32;
				}
				let t19 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t19);
				let t20 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_sort_start`.
pub(super) unsafe fn i32d7399e96adb9dd(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<8> = lo(x1);
	let t1 = x0 + cat_w(t0, Z8);
	let t2 = splat(64u32);
	sta_u32(t1, live, t2);
	let t3 = splat(4u32);
	let t4 = x1 + t3;
	let t5: R<8> = lo(t4);
	let t6 = x0 + cat_w(t5, Z8);
	let t7 = Z8;
	sta_u32(t6, live, t7);
}

/// `layer_of`.
pub(super) unsafe fn i33174a2a31ccf5ee(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z8; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z16; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = n32(live, 0);
	let t1 = if any_n(&t0) { ifa34a76351e5b729(l, lid0, t0, n64(x0, 0), n32(x1, 0)) } else { Z4 };
	let t2 = n32(live, 1);
	let t3 = if any_n(&t2) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t2, n64(x0, 1), n32(x1, 1)) } else { Z4 };
	let t4 = n32(live, 2);
	let t5 = if any_n(&t4) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t4, n64(x0, 2), n32(x1, 2)) } else { Z4 };
	let t6 = n32(live, 3);
	let t7 = if any_n(&t6) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t6, n64(x0, 3), n32(x1, 3)) } else { Z4 };
	x2 = j64([t1, t3, t5, t7]);
	let t8 = addrs_w(x2, live);
	let t9 = x2 + splat64(336u64);
	let t10: [usize; 32] = core::array::from_fn(|j| t8[j].wrapping_add(336u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_0 = x2 + t11;
	let t12 = addrs_w(x3_0, live);
	let t13 = x2 + splat64(344u64);
	let t14: [usize; 32] = core::array::from_fn(|j| t8[j].wrapping_add(344u64 as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	x3_8 = x2 + t15;
	let t16 = addrs_w(x3_8, live);
	let t17 = x2 + splat64(352u64);
	let t18: [usize; 32] = core::array::from_fn(|j| t8[j].wrapping_add(352u64 as u64 as usize));
	let t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	x3_16 = x2 + t19;
	let t20 = addrs_w(x3_16, live);
	x3_32 = if47e88e206054137(l, lid0, live, x3_0);
	x3_36 = i5c582d5f67deb08d(l, lid0, live, x3_0);
	let t21 = x3_0 + splat64(4u64);
	let t22: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(4u64 as u64 as usize));
	let t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
	let t24 = splat(64u32);
	let t25 = t23 & t24;
	let t26 = Z8;
	let t27 = cne_r(t25, t26);
	let mut t28 = Z8;
	let t29 = live & t27;
	let t30 = live & !t27;
	{
		let t31 = x3_0 + splat64(208u64);
		let t32: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(208u64 as u64 as usize));
		let t33 = ldj_u32(|j| (t32[j] as *const u8) as *const u8);
		t28 = bsl_r(t29, t33, t28);
	}
	{
		let t34 = splat(4294967295u32);
		t28 = bsl_r(t30, t34, t28);
	}
	x3_40 = t28;
	let t35 = x2 + splat64(424u64);
	let t36: [usize; 32] = core::array::from_fn(|j| t8[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
	let t37 = x2 + splat64(428u64);
	let t38: [usize; 32] = core::array::from_fn(|j| t8[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
	let t39 = x2 + splat64(424u64);
	let t40: [usize; 32] = core::array::from_fn(|j| t8[j].wrapping_add(424u64 as u64 as usize));
	let t41 = t39 + splat64(48u64);
	let t42: [usize; 32] = core::array::from_fn(|j| t40[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t41;
	let t43 = addrs_w(x3_24, live);
	x3_56 = id92fc9a4024f45f1(l, lid0, live, x0);
	let t44 = addrs_w(x3_56, live);
	let mut t45 = [[0u8; 64]; 32];
	let t46 = words16(x3_0);
	let t47 = words16(x3_8);
	let t48 = words16(x3_16);
	let t49 = words16(x3_24);
	let t50 = words8(x3_32);
	let t51 = words8(x3_36);
	let t52 = words8(x3_40);
	let t53 = words8(x3_44);
	let t54 = words8(x3_48);
	let t55 = words16(x3_56);
	for j in 0..32 { (t45[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t46[32 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8); (t45[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); (t45[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t48[32 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8); (t45[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t49[32 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8); (t45[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t50[j]); (t45[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t51[j]); (t45[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t52[j]); (t45[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t53[j]); (t45[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t54[j]); (t45[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t45[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t55[32 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8); }
	for j in 0..32 { { res[j] = (((t45.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i33183f364c123fd5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat_n(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any_n(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = x0 + splat64_n(104u64);
			let t5 = addrs_w_n(t4, t3);
			let t6 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
			let t7 = x0 + splat64_n(108u64);
			let t8 = addrs_w_n(t7, t3);
			let t9 = ldj_u32_n(|j| (t8[j] as *const u8) as *const u8);
			let t10 = clt_r(t6, t9);
			t3 = t3 & t10;
			if !any_n(&t3) { break; }
			let mut t11 = Z2;
			let t12 = x0 + splat64_n(96u64);
			let t13 = addrs_w_n(t12, t3);
			let t14 = ldj_u32_n(|j| (t13[j] as *const u8) as *const u8);
			let t15 = splat_n(1u32);
			let t16 = ceq_r(t14, t15);
			let mut t17 = Z2;
			let t18 = t3 & t16;
			let t19 = t3 & !t16;
			if any_n(&t18) {
				let t20 = x0 + splat64_n(8u64);
				let t21 = addrs_w_n(t20, t18);
				let t22 = ldj_u64_n(|j| (t21[j] as *const u8) as *const u8);
				let t23 = x0 + splat64_n(100u64);
				let t24 = addrs_w_n(t23, t18);
				let t25 = ldj_u32_n(|j| (t24[j] as *const u8) as *const u8);
				let t26 = x0 + splat64_n(104u64);
				let t27 = addrs_w_n(t26, t18);
				let t28 = ldj_u32_n(|j| (t27[j] as *const u8) as *const u8);
				let t29: R<2>;
				let t30 = bits_n(&t18);
				if t30.count_ones() <= 2 {
					let t31 = words4(t22);
					let t32 = words2(t25);
					let t33 = words2(t28);
					let mut t34 = [0u32; 8];
					let mut t35 = t30;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = splat64_n((((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8) as usize as u64);
						let t37 = splat_n(t32[j]);
						let t38 = splat_n(t33[j]);
						let t39 = i90ef5dd32c47773f(l, lid0, splat_n(u32::MAX), t36, 0u64, t37, t38);
						t34[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t29 = regs2(t34);
				} else {
					t29 = i90ef5dd32c47773f(l, lid0, t18, t22, 0u64, t25, t28);
				}
				t17 = bsl_r(t18, t29, t17);
			}
			{
				let t40 = x0 + splat64_n(104u64);
				let t41 = addrs_w_n(t40, t19);
				let t42 = ldj_u32_n(|j| (t41[j] as *const u8) as *const u8);
				t17 = bsl_r(t19, t42, t17);
			}
			x1 = t17;
			let t43 = x0 + splat64_n(104u64);
			let t44 = addrs_w_n(t43, t3);
			let t45 = ldj_u32_n(|j| (t44[j] as *const u8) as *const u8);
			let t46 = t45;
			let t47 = t45 + t15;
			sta_u32_n(t43, t3, t47);
			let t48 = x0 + splat64_n(8u64);
			let t49 = t48 + splat64_n(32u64);
			let t50 = addrs_w_n(t49, t3);
			let t51 = ldj_u32_n(|j| (t50[j] as *const u8) as *const u8);
			let t52 = clt_r(x1, t51);
			let t53 = x0 + splat64_n(8u64);
			let t54 = t53 + splat64_n(36u64);
			let t55 = addrs_w_n(t54, t3);
			let t56 = ldj_u32_n(|j| (t55[j] as *const u8) as *const u8);
			let t57 = cge_r(x1, t56);
			let t58 = t52 | t57;
			let t59 = t3 & t58;
			if any_n(&t59) {
				t11 = t11 | t59;
			}
			let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t11[r])));
			if any_n(&t60) {
				let t61 = x0 + splat64_n(8u64);
				let t62 = x0 + splat64_n(92u64);
				let t63 = addrs_w_n(t62, t60);
				let t64 = ldj_u32_n(|j| (t63[j] as *const u8) as *const u8);
				let t65 = iaeae5219156e2431(l, lid0, t60, t61, x1, t64);
				let t66 = x0 + splat64_n(72u64);
				let t67 = addrs_w_n(t66, t60);
				let t68 = ldj_u64_n(|j| (t67[j] as *const u8) as *const u8);
				let t69 = ne64_n(t65, t68);
				let t70 = t60 & t69;
				if any_n(&t70) {
					let t71 = x0 + splat64_n(96u64);
					let t72 = addrs_w_n(t71, t70);
					let t73 = ldj_u32_n(|j| (t72[j] as *const u8) as *const u8);
					let t74 = Z2;
					let t75 = ceq_r(t73, t74);
					let t76 = t70 & t75;
					{
						let t77 = x0 + splat64_n(108u64);
						let t78 = addrs_w_n(t77, t76);
						let t79 = ldj_u32_n(|j| (t78[j] as *const u8) as *const u8);
						let t80 = x0 + splat64_n(104u64);
						sta_u32_n(t80, t76, t79);
					}
					t11 = t11 | t70;
				}
				let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t60[r], live[r]), t11[r])));
				if any_n(&t81) {
					let t82 = addrs_w_n(x0, t81);
					let t83 = ldj_u64_n(|j| (t82[j] as *const u8) as *const u8);
					let t84 = x0 + splat64_n(80u64);
					let t85: [usize; 8] = core::array::from_fn(|j| t82[j].wrapping_add(80u64 as u64 as usize));
					let t86 = ldj_u32_n(|j| (t85[j] as *const u8) as *const u8);
					let t87 = x0 + splat64_n(84u64);
					let t88: [usize; 8] = core::array::from_fn(|j| t82[j].wrapping_add(84u64 as u64 as usize));
					let t89 = ldj_u32_n(|j| (t88[j] as *const u8) as *const u8);
					let t90 = x0 + splat64_n(8u64);
					let t91: [usize; 8] = core::array::from_fn(|j| t82[j].wrapping_add(8u64 as u64 as usize));
					let t92 = i930582f1e0431420(l, lid0, t81, t83, t86, t89, t90, x1);
					let t93 = t81 & t92;
					{
						res = bsl_r(t93, x1, res);
						live = live & !t93;
					}
				}
			}
			t3 = t3 & live;
		}
		let t94: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any_n(&t94) {
			let t95 = x0 + splat64_n(88u64);
			let t96 = addrs_w_n(t95, t94);
			let t97 = ldj_u32_n(|j| (t96[j] as *const u8) as *const u8);
			let t98 = splat_n(4294967295u32);
			let t99 = ceq_r(t97, t98);
			let t100 = t94 & t99;
			{
				res = bsl_r(t100, t98, res);
				live = live & !t100;
			}
			let t101: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t2[r])));
			if any_n(&t101) {
				let t102 = x0 + splat64_n(88u64);
				let t103 = addrs_w_n(t102, t101);
				let t104 = ldj_u32_n(|j| (t103[j] as *const u8) as *const u8);
				ie2f227238df9ad8a(l, lid0, t101, x0, t104);
			}
		}
		let t105 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `merge_ranges_inner`.
pub(super) unsafe fn i338ef69020e694b9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on_n(live, t14);
		let t28 = ld_u32_n((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iec4d307925780fa8(l, lid0, live, t23, t25, t30);
		let t32 = if42ccfb65eb1e3be(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = splat_n(8u32);
		let t34 = t32 + t33;
		let t35 = clt_r(x9, t34);
		let t36 = live & t35;
		if any_n(&t36) {
			let t37 = if42ccfb65eb1e3be(l, lid0, t36, t10.as_ptr() as *const u8, 0u32);
			let t38 = i5f653a978684a4c4(l, lid0, t36, x12, t37);
			i52b87b294cfb1a52(l, lid0, t36, x12, t31.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t40 = ix_on_n(live, t14);
		let t41 = ld_u32_n((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t43 = t41 * t42;
		let t44 = clt_r(x9, t43);
		let t45 = live & t44;
		if any_n(&t45) {
			let t46 = ic54027f278cd81cb(l, lid0, t45, t10.as_ptr() as *const u8, 0u32, x12);
			let t47 = ix_on_n(t45, t14);
			let t48 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on_n(t45, t14);
			let t50 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t49, 40);
			let t51 = ix_on_n(t45, t14);
			let t52 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t51, 40);
			let t53 = i0902f18352205842(l, lid0, t45, t48, t1, t50, t52);
			i99281ff9dc12412f(l, lid0, t45, x12, t31.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `k0_doc`.
pub(super) unsafe fn i33de5162e36263d2(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: R<16>, x2: R<16>, x3: R<8>) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<8> = lo(t6);
	let t8 = x1 + cat_w(t7, Z8);
	let t9 = lda_u64(t8, live);
	let t10: R<8> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = n32(live, 0);
	let t13 = if any_n(&t12) { ifa34a76351e5b729(l, lid0, t12, n64(t11, 0), n32(t10, 0)) } else { Z4 };
	let t14 = n32(live, 1);
	let t15 = if any_n(&t14) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t14, n64(t11, 1), n32(t10, 1)) } else { Z4 };
	let t16 = n32(live, 2);
	let t17 = if any_n(&t16) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t16, n64(t11, 2), n32(t10, 2)) } else { Z4 };
	let t18 = n32(live, 3);
	let t19 = if any_n(&t18) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t18, n64(t11, 3), n32(t10, 3)) } else { Z4 };
	let t20 = j64([t13, t15, t17, t19]);
	let t21 = t0 * x3;
	let t22 = splat(4u32);
	let t23 = t21 + t22;
	let t24 = t0 * t23;
	let t25 = t5 + t24;
	let t26: R<8> = lo(t25);
	let t27 = x1 + cat_w(t26, Z8);
	let t28 = lda_u64(t27, live);
	let t29 = t0 * x3;
	let t30 = splat(2u32);
	let t31 = t29 + t30;
	let t32 = t0 * t31;
	let t33 = t5 + t32;
	let t34: R<8> = lo(t33);
	let t35 = x1 + cat_w(t34, Z8);
	let t36 = lda_u64(t35, live);
	let t37: R<8> = lo(t36);
	let t38 = splat64(arg0 as usize as u64);
	let t39 = n32(live, 0);
	let t40 = if any_n(&t39) { ifa34a76351e5b729(l, lid0, t39, n64(t38, 0), n32(t37, 0)) } else { Z4 };
	let t41 = n32(live, 1);
	let t42 = if any_n(&t41) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t41, n64(t38, 1), n32(t37, 1)) } else { Z4 };
	let t43 = n32(live, 2);
	let t44 = if any_n(&t43) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t43, n64(t38, 2), n32(t37, 2)) } else { Z4 };
	let t45 = n32(live, 3);
	let t46 = if any_n(&t45) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t45, n64(t38, 3), n32(t37, 3)) } else { Z4 };
	let t47 = j64([t40, t42, t44, t46]);
	let t48 = t0 * x3;
	let t49 = splat(6u32);
	let t50 = t48 + t49;
	let t51 = t0 * t50;
	let t52 = t5 + t51;
	let t53: R<8> = lo(t52);
	let t54 = x1 + cat_w(t53, Z8);
	let t55 = lda_u64(t54, live);
	let t56 = t0 * x3;
	let t57 = splat(3u32);
	let t58 = t56 + t57;
	let t59 = t0 * t58;
	let t60 = t5 + t59;
	let t61: R<8> = lo(t60);
	let t62 = x1 + cat_w(t61, Z8);
	let t63 = lda_u64(t62, live);
	let t64: R<8> = lo(t63);
	let t65 = splat64(arg0 as usize as u64);
	let t66 = n32(live, 0);
	let t67 = if any_n(&t66) { ifa34a76351e5b729(l, lid0, t66, n64(t65, 0), n32(t64, 0)) } else { Z4 };
	let t68 = n32(live, 1);
	let t69 = if any_n(&t68) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t68, n64(t65, 1), n32(t64, 1)) } else { Z4 };
	let t70 = n32(live, 2);
	let t71 = if any_n(&t70) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t70, n64(t65, 2), n32(t64, 2)) } else { Z4 };
	let t72 = n32(live, 3);
	let t73 = if any_n(&t72) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t72, n64(t65, 3), n32(t64, 3)) } else { Z4 };
	let t74 = j64([t67, t69, t71, t73]);
	let t75 = id8ae0fef815d7d2c(l, lid0, live, t20, t28, t47, t55, t74, x2);
	for j in 0..32 { { res[j] = (((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `semi_group`.
pub(super) unsafe fn i3449e96f1db73b5d(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<16>, x4: R<16>, x5: R<16>, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x13, mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z8; 28];
	let [mut x26, mut x42] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = i1342fd8d5b74d6d7(l, lid0, splat(u32::MAX), arg2);
	let t1 = iaf8bcdaacbd8d65e(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let t4 = ne64(x5, splat64(0u64));
	let t5 = splat(if (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
	x13 = t4 & t5;
	let t6 = i103b69312cabe75e(l, lid0, arg0, t0.as_ptr());
	let t7 = i103b69312cabe75e(l, lid0, arg0, t1.as_ptr());
	let t8: u32;
	if x12 {
		let t9 = iota(0u32);
		let t10 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t9, 24);
		let t11 = words8(t10);
		t8 = { let j = 0usize; t11[j] };
	} else {
		t8 = 0u32;
	}
	x16 = t8;
	let mut t12 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t13 = splat(if x12 { u32::MAX } else { 0 });
		if (x12) {
			let t14 = iota(0u32);
			let t15 = ld_u8((t6.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t14, 24);
			t13 = R(core::array::from_fn(|r| vceqzq_u32(t15[r])));
		}
		t12 = x13 | t13;
	}
	let mut t16 = Z8;
	let t17 = !t12;
	if any(&t12) {
		let t18 = iota(0u32);
		let t19 = ix_on(t12, t18);
		let t20 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t19, 24);
		t16 = bsl_r(t12, t20, t16);
	}
	{
		let t21 = Z8;
		t16 = bsl_r(t17, t21, t16);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8((t6.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t24, 24);
		t23 = R(core::array::from_fn(|r| vceqzq_u32(t25[r])));
	}
	x18 = t23;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t26 = Z8;
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29 = clt_r(t27, t28);
		if !all(&t29) { break; }
		x24 = i110b124c469ace19(l, lid0, splat(u32::MAX), arg0, t6.as_ptr() as *const u8, 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: R<8> = t31;
		if any(&t31) {
			let t33 = i515cd1d13949677c(l, lid0, t31, arg0, arg2, x2, x24, &mut x23);
			let t34 = splat(0i32 as u32);
			let t35 = cne_r(t33, t34);
			t32 = bsl_r(t31, t35, t32);
		}
		let mut t36 = Z8;
		let t37 = !t32;
		{
			let t38 = splat(1u32);
			t36 = bsl_r(t32, t38, t36);
		}
		{
			t36 = bsl_r(t37, t26, t36);
		}
		x20 = x20 + t36;
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42 = clt_r(t40, t41);
		t39 = t39 & t42;
		if !any(&t39) { break; }
		x24 = i110b124c469ace19(l, lid0, t39, arg0, t6.as_ptr() as *const u8, 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44 = cne_r(x24, t43);
		let t45 = t39 & t44;
		let mut t46: R<8> = t44;
		if any(&t45) {
			let t47 = i515cd1d13949677c(l, lid0, t45, arg0, arg2, x2, x24, &mut x23);
			let t48 = splat(0i32 as u32);
			let t49 = cne_r(t47, t48);
			t46 = bsl_r(t45, t49, t46);
		}
		let mut t50 = Z8;
		let t51 = t39 & t46;
		let t52 = t39 & !t46;
		{
			let t53 = splat(1u32);
			t50 = bsl_r(t51, t53, t50);
		}
		{
			t50 = bsl_r(t52, t26, t50);
		}
		let t54 = x20 + t50;
		x20 = bsl_r(t39, t54, x20);
		let t55 = t39 & live;
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		let t58 = clt_r(x25, x17);
		t57 = t57 & t58;
		if !any(&t57) { break; }
		let mut t59 = Z8;
		let t60 = t7.as_ptr() as *const u8;
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = id4b3d436643af27f(l, lid0, t57, arg0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(0i32 as u32);
		let t64 = ceq_r(x27, t63);
		let t65 = t57 & t64;
		if any(&t65) {
			t59 = t59 | t65;
		}
		let t66: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t59[r])));
		if any(&t66) {
			let mut t67 = Z8;
			let t68 = t66 & x13;
			let t69 = t66 & !x13;
			{
				let t70 = splat(1u32);
				t67 = bsl_r(t68, t70, t67);
			}
			{
				t67 = bsl_r(t69, t26, t67);
			}
			let t71 = x21 + t67;
			x21 = bsl_r(t66, t71, x21);
			let t72 = x18 & t66;
			if any(&t72) {
				let t73 = t0.as_ptr();
				let t74 = (arg2.wrapping_add(40usize) as *const u32).read_unaligned();
				let t75 = (arg2.wrapping_add(32usize) as *const u32).read_unaligned();
				let t76 = 0u64 as u64 as usize as *const u8;
				let t77 = splat64(0u64);
				let t78 = n32(t66, 0);
				let t79 = if any_n(&t78) { iadd7ae75534e3a39(l, lid0, t78, arg0, t73, t74, t75, n64(x26, 0), n32(t63, 0), t76, n32(t26, 0), n64(t77, 0), n32(t26, 0), x19) } else { Z2 };
				let t80 = n32(t66, 1);
				let t81 = if any_n(&t80) { iadd7ae75534e3a39(l, lid0.wrapping_add(8u32), t80, arg0, t73, t74, t75, n64(x26, 1), n32(t63, 1), t76, n32(t26, 1), n64(t77, 1), n32(t26, 1), x19) } else { Z2 };
				let t82 = n32(t66, 2);
				let t83 = if any_n(&t82) { iadd7ae75534e3a39(l, lid0.wrapping_add(16u32), t82, arg0, t73, t74, t75, n64(x26, 2), n32(t63, 2), t76, n32(t26, 2), n64(t77, 2), n32(t26, 2), x19) } else { Z2 };
				let t84 = n32(t66, 3);
				let t85 = if any_n(&t84) { iadd7ae75534e3a39(l, lid0.wrapping_add(24u32), t84, arg0, t73, t74, t75, n64(x26, 3), n32(t63, 3), t76, n32(t26, 3), n64(t77, 3), n32(t26, 3), x19) } else { Z2 };
				let t86 = j32([t79, t81, t83, t85]);
				let t87 = x20 + t86;
				x20 = bsl_r(t66, t87, x20);
			}
		}
		let t88 = t57 & live;
		let t89 = splat(x7);
		let t90 = x25 + t89;
		x25 = bsl_r(t88, t90, x25);
	}
	let t91 = i72356638ef934b81(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t91);
	let t92 = i72356638ef934b81(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t92);
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		let t93 = ceq_r(t56, t26);
		let t94 = live & t93;
		{
			let t95: R<8>;
			if x12 {
				t95 = ic48c7e3fafdc96e4(l, lid0, t94, x3, x20);
			} else {
				t95 = splat(4294967295u32);
			}
			let t96 = bits(&t94);
			if t96 != 0 {
			    let j = 31 - t96.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t95)[j]);
			}
			let mut t97 = Z8;
			let t98 = t94 & x13;
			let t99 = t94 & !x13;
			if any(&t98) {
				let t100 = ic48c7e3fafdc96e4(l, lid0, t98, x5, x21);
				t97 = bsl_r(t98, t100, t97);
			}
			{
				let t101 = splat(4294967295u32);
				t97 = bsl_r(t99, t101, t97);
			}
			let t102 = bits(&t94);
			if t102 != 0 {
			    let j = 31 - t102.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t97)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t103 = splat(4294967295u32);
		x35 = t103;
		let t104 = iota(x34);
		let t105 = splat(x16);
		let t106 = clt_r(t104, t105);
		let mut t107 = Z8;
		let t108 = !t106;
		if any(&t106) {
			let t109: R<8>;
			let t110 = bits(&t106);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 32];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t114 = splat(x34.wrapping_add(j as u32));
					let t115 = splat(u32::MAX);
					let t116 = n32(t115, 0);
					let t117 = if any_n(&t116) { i133367126ecd6967(l, lid0, t116, arg0, t113, n32(t114, 0)) } else { Z2 };
					let t118 = n32(t115, 1);
					let t119 = if any_n(&t118) { i133367126ecd6967(l, lid0.wrapping_add(8u32), t118, arg0, t113, n32(t114, 1)) } else { Z2 };
					let t120 = n32(t115, 2);
					let t121 = if any_n(&t120) { i133367126ecd6967(l, lid0.wrapping_add(16u32), t120, arg0, t113, n32(t114, 2)) } else { Z2 };
					let t122 = n32(t115, 3);
					let t123 = if any_n(&t122) { i133367126ecd6967(l, lid0.wrapping_add(24u32), t122, arg0, t113, n32(t114, 3)) } else { Z2 };
					let t124 = j32([t117, t119, t121, t123]);
					t111[j] = vgetq_lane_u32::<0>(t124[0]);
				}
				t109 = regs8(t111);
			} else {
				t109 = i110b124c469ace19(l, lid0, t106, arg0, t6.as_ptr() as *const u8, 0u32, t104);
			}
			t107 = bsl_r(t106, t109, t107);
		}
		{
			t107 = bsl_r(t108, t103, t107);
		}
		x36 = t107;
		let t125 = cne_r(x36, t103);
		let mut t126 = Z8;
		let t127 = !t125;
		if any(&t125) {
			let t128 = i515cd1d13949677c(l, lid0, t125, arg0, arg2, x2, x36, &mut x35);
			t126 = bsl_r(t125, t128, t126);
		}
		{
			let t129 = splat(0i32 as u32);
			t126 = bsl_r(t127, t129, t126);
		}
		x37 = t126;
		let t130 = splat(0i32 as u32);
		let t131 = cne_r(x37, t130);
		let mut t132 = Z8;
		let t133 = !t131;
		{
			let t134 = splat(1u32);
			t132 = bsl_r(t131, t134, t132);
		}
		{
			t132 = bsl_r(t133, t26, t132);
		}
		let t135 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t132, x6, x7, arg8);
		let t136 = iota(0u32);
		x38_0 = ld_u32((t135.as_ptr() as *const u8) as *const u8, t136, 8);
		x38_4 = ld_u32((t135.as_ptr() as *const u8).wrapping_add(4) as *const u8, t136, 8);
		let t137 = cne_r(x37, t130);
		let t138 = splat(x19);
		let t139 = ceq_r(x37, t138);
		let t140 = t137 & t139;
		let mut t141 = Z8;
		let t142 = !t140;
		{
			let t143 = splat(1u32);
			t141 = bsl_r(t140, t143, t141);
		}
		{
			t141 = bsl_r(t142, t26, t141);
		}
		let t144 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t141, x6, x7, arg8);
		x39_0 = ld_u32((t144.as_ptr() as *const u8) as *const u8, t136, 8);
		x39_4 = ld_u32((t144.as_ptr() as *const u8).wrapping_add(4) as *const u8, t136, 8);
		let t145 = cne_r(x37, t130);
		let t146 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t147 = t145 & t146;
		if any(&t147) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t148 = splat(x28);
				let t149 = t148 + x30;
				let t150 = t149 + x38_0;
				let t151 = splat64(arg0 as usize as u64);
				let t152 = splat(x40);
				let t153 = n32(t147, 0);
				let t154 = if any_n(&t153) { i02be5776d551c538(l, lid0, t153, n64(t151, 0), n32(x35, 0), n32(x36, 0), n32(t152, 0)) } else { Z4 };
				let t155 = n32(t147, 1);
				let t156 = if any_n(&t155) { i02be5776d551c538(l, lid0.wrapping_add(8u32), t155, n64(t151, 1), n32(x35, 1), n32(x36, 1), n32(t152, 1)) } else { Z4 };
				let t157 = n32(t147, 2);
				let t158 = if any_n(&t157) { i02be5776d551c538(l, lid0.wrapping_add(16u32), t157, n64(t151, 2), n32(x35, 2), n32(x36, 2), n32(t152, 2)) } else { Z4 };
				let t159 = n32(t147, 3);
				let t160 = if any_n(&t159) { i02be5776d551c538(l, lid0.wrapping_add(24u32), t159, n64(t151, 3), n32(x35, 3), n32(x36, 3), n32(t152, 3)) } else { Z4 };
				let t161 = j64([t154, t156, t158, t160]);
				i06021d0416643402(l, lid0, t147, x3, t150, x40, t161);
				let t162 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t163 = splat(x28);
			let t164 = t163 + x30;
			let t165 = t164 + x38_0;
			i60a6117cd69cc18e(l, lid0, t147, x3, t165, x37);
		}
		let t166 = cne_r(x37, t130);
		let t167 = splat(x19);
		let t168 = ceq_r(x37, t167);
		let t169 = t166 & t168;
		if any(&t169) {
			let t170 = x31 + x39_0;
			let t171 = splat64(arg0 as usize as u64);
			let t172 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t173 = n32(t169, 0);
			let t174 = if any_n(&t173) { i02be5776d551c538(l, lid0, t173, n64(t171, 0), n32(x35, 0), n32(x36, 0), n32(t172, 0)) } else { Z4 };
			let t175 = n32(t169, 1);
			let t176 = if any_n(&t175) { i02be5776d551c538(l, lid0.wrapping_add(8u32), t175, n64(t171, 1), n32(x35, 1), n32(x36, 1), n32(t172, 1)) } else { Z4 };
			let t177 = n32(t169, 2);
			let t178 = if any_n(&t177) { i02be5776d551c538(l, lid0.wrapping_add(16u32), t177, n64(t171, 2), n32(x35, 2), n32(x36, 2), n32(t172, 2)) } else { Z4 };
			let t179 = n32(t169, 3);
			let t180 = if any_n(&t179) { i02be5776d551c538(l, lid0.wrapping_add(24u32), t179, n64(t171, 3), n32(x35, 3), n32(x36, 3), n32(t172, 3)) } else { Z4 };
			let t181 = j64([t174, t176, t178, t180]);
			let t182 = n32(t169, 0);
			if any_n(&t182) { i1d47310ff8bf585e(l, lid0, t182, n64(x4, 0), n32(t170, 0), n64(t181, 0)); }
			let t183 = n32(t169, 1);
			if any_n(&t183) { i1d47310ff8bf585e(l, lid0.wrapping_add(8u32), t183, n64(x4, 1), n32(t170, 1), n64(t181, 1)); }
			let t184 = n32(t169, 2);
			if any_n(&t184) { i1d47310ff8bf585e(l, lid0.wrapping_add(16u32), t184, n64(x4, 2), n32(t170, 2), n64(t181, 2)); }
			let t185 = n32(t169, 3);
			if any_n(&t185) { i1d47310ff8bf585e(l, lid0.wrapping_add(24u32), t185, n64(x4, 3), n32(t170, 3), n64(t181, 3)); }
		}
		x30 = x30 + x38_4;
		x31 = x31 + x39_4;
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		let t186 = splat(x41);
		let t187 = clt_r(t186, x17);
		if !any(&t187) { break; }
		x42 = splat64(0i64 as u64);
		let t188 = iota(x6.wrapping_add(x41));
		let t189 = splat(u32::MAX);
		let t190 = t7.as_ptr() as *const u8;
		let t191 = t1.as_ptr();
		let t192 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = id4b3d436643af27f(l, lid0, t189, arg0, t190, 0u32, t191, t192, t188, &mut x42);
		let t193 = splat(1i32 as u32);
		let t194 = ceq_r(x43, t193);
		let t195: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t194[r])));
		let t196 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t197 = cne_r(t195, t196);
		let mut t198 = Z8;
		let t199 = !t197;
		{
			t198 = bsl_r(t197, t193, t198);
		}
		{
			let t200 = splat((-1i32) as u32);
			t198 = bsl_r(t199, t200, t198);
		}
		x44 = t198;
		let t201 = splat(0i32 as u32);
		let t202 = cne_r(x43, t201);
		let t203 = x18 & t202;
		let mut t204 = Z8;
		let t205 = !t203;
		if any(&t203) {
			let t206 = t0.as_ptr();
			let t207 = (arg2.wrapping_add(40usize) as *const u32).read_unaligned();
			let t208 = (arg2.wrapping_add(32usize) as *const u32).read_unaligned();
			let t209 = 0u64 as u64 as usize as *const u8;
			let t210 = splat64(0u64);
			let t211 = n32(t203, 0);
			let t212 = if any_n(&t211) { ie0c5cc7ba64c2df1(l, lid0, t211, arg0, t206, t207, t208, n64(x42, 0), n32(x44, 0), t209, n32(t26, 0), n64(t210, 0), n32(t26, 0), x19) } else { Z2 };
			let t213 = n32(t203, 1);
			let t214 = if any_n(&t213) { ie0c5cc7ba64c2df1(l, lid0.wrapping_add(8u32), t213, arg0, t206, t207, t208, n64(x42, 1), n32(x44, 1), t209, n32(t26, 1), n64(t210, 1), n32(t26, 1), x19) } else { Z2 };
			let t215 = n32(t203, 2);
			let t216 = if any_n(&t215) { ie0c5cc7ba64c2df1(l, lid0.wrapping_add(16u32), t215, arg0, t206, t207, t208, n64(x42, 2), n32(x44, 2), t209, n32(t26, 2), n64(t210, 2), n32(t26, 2), x19) } else { Z2 };
			let t217 = n32(t203, 3);
			let t218 = if any_n(&t217) { ie0c5cc7ba64c2df1(l, lid0.wrapping_add(24u32), t217, arg0, t206, t207, t208, n64(x42, 3), n32(x44, 3), t209, n32(t26, 3), n64(t210, 3), n32(t26, 3), x19) } else { Z2 };
			let t219 = j32([t212, t214, t216, t218]);
			t204 = bsl_r(t203, t219, t204);
		}
		{
			t204 = bsl_r(t205, t26, t204);
		}
		x45 = t204;
		let t220 = cne_r(x43, t201);
		let t221 = x13 & t220;
		let mut t222 = Z8;
		let t223 = !t221;
		{
			let t224 = splat(1u32);
			t222 = bsl_r(t221, t224, t222);
		}
		{
			t222 = bsl_r(t223, t26, t222);
		}
		let t225 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t222, x6, x7, arg8);
		let t226 = iota(0u32);
		x46_0 = ld_u32((t225.as_ptr() as *const u8) as *const u8, t226, 8);
		x46_4 = ld_u32((t225.as_ptr() as *const u8).wrapping_add(4) as *const u8, t226, 8);
		let t227 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t227.as_ptr() as *const u8) as *const u8, t226, 8);
		x47_4 = ld_u32((t227.as_ptr() as *const u8).wrapping_add(4) as *const u8, t226, 8);
		let t228 = splat(x19);
		let t229 = ceq_r(x44, t228);
		let mut t230 = Z8;
		let t231 = !t229;
		{
			t230 = bsl_r(t229, x45, t230);
		}
		{
			t230 = bsl_r(t231, t26, t230);
		}
		let t232 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t230, x6, x7, arg8);
		x48_0 = ld_u32((t232.as_ptr() as *const u8) as *const u8, t226, 8);
		x48_4 = ld_u32((t232.as_ptr() as *const u8).wrapping_add(4) as *const u8, t226, 8);
		let t233 = cne_r(x43, t201);
		let t234 = x13 & t233;
		let t235 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t236 = t234 & t235;
		{
			let t237 = splat(x29);
			let t238 = t237 + x32;
			let t239 = t238 + x46_0;
			i06021d0416643402(l, lid0, t236, x5, t239, 0u32, x42);
			let t240 = splat(x29);
			let t241 = t240 + x32;
			let t242 = t241 + x46_0;
			i60a6117cd69cc18e(l, lid0, t236, x5, t242, x43);
		}
		let t243 = cne_r(x45, t26);
		if any(&t243) {
			let t244: *const u8;
			if ((x28) != (4294967295u32)) {
				let t245 = (bits(&t243).trailing_zeros() as usize).min(31);
				let t246 = words16(x3);
				t244 = { let j = t245; (((t246[32 + j] as u64) << 32 | t246[j] as u64) as usize as *const u8) };
			} else {
				t244 = 0u64 as u64 as usize as *const u8;
			}
			let t247 = splat(x28);
			let t248 = t247 + x30;
			let t249 = t248 + x47_0;
			let t250 = x31 + x48_0;
			let t251 = t0.as_ptr();
			let t252 = (arg2.wrapping_add(40usize) as *const u32).read_unaligned();
			let t253 = (arg2.wrapping_add(32usize) as *const u32).read_unaligned();
			let t254 = n32(t243, 0);
			let t255 = if any_n(&t254) { ie0c5cc7ba64c2df1(l, lid0, t254, arg0, t251, t252, t253, n64(x42, 0), n32(x44, 0), t244, n32(t249, 0), n64(x4, 0), n32(t250, 0), x19) } else { Z2 };
			let t256 = n32(t243, 1);
			let t257 = if any_n(&t256) { ie0c5cc7ba64c2df1(l, lid0.wrapping_add(8u32), t256, arg0, t251, t252, t253, n64(x42, 1), n32(x44, 1), t244, n32(t249, 1), n64(x4, 1), n32(t250, 1), x19) } else { Z2 };
			let t258 = n32(t243, 2);
			let t259 = if any_n(&t258) { ie0c5cc7ba64c2df1(l, lid0.wrapping_add(16u32), t258, arg0, t251, t252, t253, n64(x42, 2), n32(x44, 2), t244, n32(t249, 2), n64(x4, 2), n32(t250, 2), x19) } else { Z2 };
			let t260 = n32(t243, 3);
			let t261 = if any_n(&t260) { ie0c5cc7ba64c2df1(l, lid0.wrapping_add(24u32), t260, arg0, t251, t252, t253, n64(x42, 3), n32(x44, 3), t244, n32(t249, 3), n64(x4, 3), n32(t250, 3), x19) } else { Z2 };
			let t262 = j32([t255, t257, t259, t261]);
		}
		x32 = x32 + x46_4;
		x30 = x30 + x47_4;
		x31 = x31 + x48_4;
		x41 = x41.wrapping_add(x7);
	}
	ibee3cd598e607d4b(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		let t263 = ceq_r(t56, t26);
		let t264 = live & t263;
		{
			let t265 = i37bd73fb32ab1aa1(l, lid0, t264, x4, x31);
		}
	}
}

/// `ukl_mask64`.
#[inline]
pub(super) unsafe fn i344bf3fe82f86c8c(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i34ab38ff44790e81(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i4f1180b8dbf5e2c0(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t2 = *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 8) as *mut R<8>);
	let t3 = n32(live, 0);
	let t4 = if any_n(&t3) { if09668606600aa7b(l, lid0, t3, n32(t0, 0), n32(t2, 0)) } else { Z2 };
	let t5 = n32(live, 1);
	let t6 = if any_n(&t5) { if09668606600aa7b(l, lid0.wrapping_add(8u32), t5, n32(t0, 1), n32(t2, 1)) } else { Z2 };
	let t7 = n32(live, 2);
	let t8 = if any_n(&t7) { if09668606600aa7b(l, lid0.wrapping_add(16u32), t7, n32(t0, 2), n32(t2, 2)) } else { Z2 };
	let t9 = n32(live, 3);
	let t10 = if any_n(&t9) { if09668606600aa7b(l, lid0.wrapping_add(24u32), t9, n32(t0, 3), n32(t2, 3)) } else { Z2 };
	res = j32([t4, t6, t8, t10]);
	return res;
}

/// `sk_count`.
pub(super) unsafe fn i363ca48f3b8439de(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) {
	let mut x3 = Z8;
	let mut live = k;
	if !any(&live) { return; }
	x3 = iec9625c22b56c515(l, lid0, live, x1);
	let t0 = x0 + splat64(336u64);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t2: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	let t5 = lda_u32(t4, live);
	let t6 = i2283e16197af4ab3(l, lid0, live, x1);
	let t7: R<8> = lo(x2);
	let t8 = t6 * t7;
	let t9 = t5 + t8;
	let t10 = x0 + splat64(336u64);
	let t11: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t12: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t13 = cat_w(t11, t12);
	let t14 = t10 + t13;
	sta_u32(t14, live, t9);
}

/// `k0_nodes`.
pub(super) unsafe fn i364e2885827d9ea9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(8u32);
	let t1 = t0 * x2;
	let t2 = splat_n(3u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat_n(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo_n(t6);
	let t8 = x1 + cat_w_n(t7, Z2);
	let t9 = addrs_w_n(t8, live);
	let t10 = ldj_u64_n(|j| (t9[j] as *const u8) as *const u8);
	let t11: R<2> = lo_n(t10);
	let t12 = splat64_n(arg0 as usize as u64);
	let t13 = ifa34a76351e5b729(l, lid0, live, t12, t11);
	let t14 = t13 + splat64_n(328u64);
	let t15 = addrs_w_n(t14, live);
	let t16 = ldj_u64_n(|j| (t15[j] as *const u8) as *const u8);
	res = lo_n(t16);
	return res;
}

/// `cache_open_open_items_n`.
#[inline]
pub(super) unsafe fn i36c058eb18e83913(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `due_to_merge`.
pub(super) unsafe fn i36d709deb2d90c18(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<4> {
	let mut x5 = Z2;
	let [mut x3, mut x4, mut x6, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x3 = x2;
	x4 = splat64_n(1u64);
	x5 = x1;
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		let t2 = splat_n(4294967295u32);
		let t3 = cne_r(x5, t2);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r])));
		if !any_n(&t0) { break; }
		x6 = ifa34a76351e5b729(l, lid0, t0, x0, x5);
		let t4 = addrs_w_n(x6, t0);
		let t5 = x6 + splat64_n(360u64);
		let t6: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(360u64 as u64 as usize));
		let t7 = ldj_u32_n(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x6 + splat64_n(364u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(364u64 as u64 as usize));
		let t10 = ldj_u32_n(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<2> = lo_n(t7);
		let t12: R<2> = lo_n(t10);
		x7 = cat_w_n(t11, Z2) + cat_w_n(t12, Z2);
		let t13 = splat64_n(2u64) * x3;
		let t14 = ge64_n(x7, t13);
		let t15 = t0 & t14;
		if any_n(&t15) {
			t1 = t1 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any_n(&t16) {
			x3 = x3 + x7;
			let t17 = x4 + splat64_n(1u64);
			let t18 = x4;
			x4 = bsl_w_n(t16, t17, x4);
			let t19 = iaf29fa530fc3ee75(l, lid0, t16, x0, x5);
			let t20 = iota_n(0u32);
			let t21 = ix_on_n(t16, t20);
			x5 = ld_u32_n((t19.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t21, 64);
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
	}
	res = x4;
	return res;
}

/// `ord_passes`.
pub(super) unsafe fn i378756935f602115(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut x2: u64 = 0;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	x1 = Z2;
	x2 = 64u64;
	let mut t0 = live;
	loop {
		let t1 = bits_n(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x0);
				let mut x0_j: u32 = t3[j];
				let t4 = words2(x1);
				let mut x1_j: u32 = t4[j];
				let mut x2_j: u64 = x2;
				loop {
					if !(x2_j < (x0_j as u64)) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x2_j = x2_j.wrapping_mul(16u64);
				}
				let mut t6 = words2(x1);
				t6[j] = x1_j as u32;
				x1 = regs2(t6);
			}
			break;
		}
		let t7: R<2> = lo_n(x0);
		let t8 = lt64_n(splat64_n(x2), cat_w_n(t7, Z2));
		t0 = t0 & t8;
		if !any_n(&t0) { break; }
		let t9 = x1;
		x1 = x1 - t0;
		let t10 = t0 & live;
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

