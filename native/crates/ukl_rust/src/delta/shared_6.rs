//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rel_seal`.
pub(super) unsafe fn i5593c94f1575f9de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iab27b13fd62717fc(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `merge_count_items_n`.
pub(super) unsafe fn i55a1a880b55e3e1e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9bfa8d0cce30756f(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_36);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `ord_rank`.
pub(super) unsafe fn i55bfc38f085ebdfd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = id6f083b0c7552939(l, lid0, t12, x0b, x0i, x6, x2);
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t15 = Z2;
		let t16 = t9 & t13;
		let t17 = t9 & !t13;
		{
			let t18 = splat(1u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = Z2;
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = x5 + t15;
		x5 = bsl_r(t9, t20, x5);
		let t21 = t9 & live;
		let t22 = splat(1u32);
		let t23 = x6 + t22;
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `ukl_sg_inclusive_sum_ref`.
pub(super) unsafe fn i55f9ebaafbad9858(l: &Launch, lid0: u32, k: R<2>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 1u32;
	loop {
		if !(x2 < 8u32) { break; }
		x3 = if6a0d53e184e9146(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = live & t1;
		{
			let t3 = x0 + x3;
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}

/// `span_set`.
pub(super) unsafe fn i56bee6919b727b41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) {
	let mut x5 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w(lo(t1), Z2);
	let t2 = Z2;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t8, Z2) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[2]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[3]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<2> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4))]);
		let t15: R<2> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4))]);
		let t16 = cat_w(t14, t15);
		let t17: R<2> = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18 = words2(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20 = x1 + t19;
	let t21 = words2(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `consolidate_open_inner`.
pub(super) unsafe fn i576429fa461ff6f7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i9bfa8d0cce30756f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = ia6023b791ea6df9c(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ia8da2ca4a706dc2d(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21 = !t20;
	let mut t22: R<2> = t20;
	if any(&t21) {
		let t23: R<2>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = regs2(t25);
		} else {
			let t28 = i736016fbe3cc6873(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = bsl_r(t21, t23, t22);
	}
	{
		live = live & !t22;
	}
	if any(&live) {
		let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i1a8c7119dcc409c5(l, lid0, live, t15.as_ptr());
		let t31 = iota(0u32);
		let t32 = ix_on(live, t31);
		let t33 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t32, 184);
		let t34 = i5530df9743aa1ba0(l, lid0, live, t17.as_ptr());
		let t35 = splat(t34);
		let t36 = t33 * t35;
		let t37 = ic7a7950f2e7b8bd6(l, lid0, live, t29, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t36);
		i8ae1b3611a1fd597(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t37.as_ptr() as *const u8, 0u32, 3u32, arg5);
		let t38 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t38) {
			let t39 = ib4de5374ed8f1630(l, lid0, live, t15.as_ptr(), x17);
			idbb3fdf5164e3a2d(l, lid0, live, x17, t39.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `consolidate_pscan_items_n`.
pub(super) unsafe fn i57c6dd991e0a0b5b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9bfa8d0cce30756f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `intern_scan_items_n`.
#[inline]
pub(super) unsafe fn i57ef14194d3e33ab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cache_order`.
pub(super) unsafe fn i581b0070f5cfe029(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r])));
	let t6 = cat_w(t4, t5);
	let t7 = splat64(x2b.wrapping_add(64u64 as usize) as usize as u64) + t6;
	let t8 = cat_w(lo(t7), hi(t7));
	res = i7ae34109fec57f58(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn i589d3f46f2521ae5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9bfa8d0cce30756f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `killed_above`.
pub(super) unsafe fn i5931b1c0302701fc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = ia0a47588c987b26c(l, lid0, t0, x0b.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x0i, x2, x3);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn i59d2daca6a742d06(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	for j in 0..8 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	return res;
}

/// `phase_dscan`.
pub(super) unsafe fn i5a0c0d5e6ffe5da1(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	x5 = t0.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4 = clt_r(t2, t3);
		let mut t5 = Z4;
		let t6 = !t4;
		if any(&t4) {
			let t7 = iota(x1i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x1b as *const u8, t8, 40);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t10, 40);
			let t12: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t13 = t11 + t12;
			let t14: R<2> = lo(t13);
			let t15 = t9 + cat_w(t14, Z2);
			let t16 = lda_u64(t15, t4);
			t5 = bsl_w(t4, t16, t5);
		}
		{
			t5 = bsl_w(t6, t1, t5);
		}
		x9 = t5;
		let t17 = i24f7515e5b43807d(l, lid0, x9, x2, x3, arg8_x4);
		let t18 = iota(0u32);
		x10_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 16);
		x10_8 = ld_u64((t17.as_ptr() as *const u8).wrapping_add(8) as *const u8, t18, 16);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 7) < ((x5) as u64) {
			let t19 = x6 + x10_0;
			let t20 = iota(x1i);
			let t21 = ld_u64(x1b as *const u8, t20, 40);
			let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t20, 40);
			let t23: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t24 = t22 + t23;
			let t25: R<2> = lo(t24);
			let t26 = t21 + cat_w(t25, Z2);
			staf_u64(t26, t19);
		} else {
			let t27 = splat(x5);
			let t28 = clt_r(t2, t27);
			let t29 = live & t28;
			if any(&t29) {
				let t30 = x6 + x10_0;
				let t31 = iota(x1i);
				let t32 = ix_on(t29, t31);
				let t33 = ld_u64(x1b as *const u8, t32, 40);
				let t34 = ix_on(t29, t31);
				let t35 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t34, 40);
				let t36: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t37 = t35 + t36;
				let t38: R<2> = lo(t37);
				let t39 = t33 + cat_w(t38, Z2);
				sta_u64(t39, t29, t30);
			}
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t40 = iota(x2);
		let t41 = Z2;
		let t42 = cne_r(t40, t41);
		let t43 = live & t42;
		{
			live = live & !t43;
		}
		if any(&live) {
			let t44 = iota(x1i);
			let t45 = ix_on(live, t44);
			let t46 = ld_u64(x1b as *const u8, t45, 40);
			let t47 = ix_on(live, t44);
			let t48 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
			let t49 = splat(8u32.wrapping_mul(x5));
			let t50 = t48 + t49;
			let t51: R<2> = lo(t50);
			let t52 = t46 + cat_w(t51, Z2);
			sta_u64(t52, live, x6);
			let t53 = words4(x6);
			let t54 = bits(&live);
			if t54 != 0 { let j = 31 - t54.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40usize) as *mut u64).write_unaligned((t53[8 + j] as u64) << 32 | t53[j] as u64); }
		}
	}
}

/// `rel_create`.
pub(super) unsafe fn i5a5ebbb92b891222(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i3ebe9c7c1011015f(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x8, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4 = x8 + t3;
			let t5 = splat64(0u64);
			let t6 = words2(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z2;
		let t8 = x8 + t7;
		let t9 = splat(x4);
		let t10 = words2(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12 = x8 + t11;
		let t13 = words2(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words2(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19 = x8 + t18;
		let t20 = splat(t17);
		let t21 = words2(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23 = x8 + t22;
		let t24 = splat(256u32);
		let t25 = x8 + t24;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i423a09ceaa830246(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = regs2(t28);
		} else {
			let t31 = i423a09ceaa830246(l, lid0, live, x6);
			t26 = splat(t31);
		}
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = words2(t23);
			let t34 = words2(t25);
			let t35 = words2(t26);
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				i6ee5a2a0770ddc53(l, lid0, x0, t33[j], t34[j], (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(8)), x4, t35[j]);
			}
		} else {
			let t37 = iota(x3i);
			let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(t37[r])));
			let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(t37[r])));
			let t40 = cat_w(t38, t39);
			let t41 = splat64(x3b as usize as u64) + t40;
			let t42 = cat_w(lo(t41), hi(t41));
			iae231129e1c0e6ad(l, lid0, live, x0, t23, t25, t42, x4, t26);
		}
		x10 = t7;
		x10 = splat(4u32);
		let t43 = splat(72u32);
		let t44 = x8 + t43;
		let t45 = x8 + t24;
		let t46 = splat(x4.wrapping_mul(776u32));
		let t47 = t45 + t46;
		let t48 = splat(6u32);
		i65137e85482f52db(l, lid0, live, x0, t44, t47, &mut x10, 1u32, t48);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `sk_varint`.
pub(super) unsafe fn i5ad7abb50c6bcaf2(l: &Launch, lid0: u32, x0: *const u8) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u8 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x1 = 0u64;
	x2 = 0u32;
	't0: loop {
		if !(x2 < 64u32) { break; }
		x3 = i0f21845251b93e01(l, lid0, x0);
		x1 = x1 | (((x3 as u32) & 127u32) as u64).wrapping_shl((x2 as u64) as u32);
		if ((((((x3) as u32)) & (128u32))) == (0u32)) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
	res = 0u64;
	return res;
}

/// `layer_part_rows`.
pub(super) unsafe fn i5b29b15f6be6f710(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> [[u8; 8]; 8] {
	let [mut x3, mut x2_0, mut x2_4] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t2, 4160);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t3, 4160);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t4, 4160);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = t7 & live;
	if any(&t8) {
		let mut t9 = [[0u8; 8]; 8];
		let t10 = words2(x2_0);
		let t11 = words2(x2_4);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		for j in 0..8 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = icd029352fa5e953b(l, lid0, live, x0b, x0i, x1);
	let t12 = ceq_r(x3, t6);
	let t13 = live & t12;
	if any(&t13) {
		x2_4 = bsl_r(t13, x2_0, x2_4);
		let mut t14 = [[0u8; 8]; 8];
		let t15 = words2(x2_0);
		let t16 = words2(x2_4);
		for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t15[j]); (t14[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words2(t13);
		for j in 0..8 { if t17[j] != 0 { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !t13;
	}
	if any(&live) {
		let t18 = ix_on(live, t1);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t18, 4160);
		let t20 = ix_on(live, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22: R<4>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = words4(t21);
			let t25 = words2(x3);
			let mut t26 = [0u32; 16];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i07b8ffcbb6a71b96(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], 4u32);
				t26[j] = vgetq_lane_u32::<0>(t28[0]);
				t26[8 + j] = vgetq_lane_u32::<0>(t28[2]);
			}
			t22 = regs4(t26);
		} else {
			let t29 = splat(4u32);
			t22 = i8ebaaca12c6c1cf4(l, lid0, live, t21, x3, t29);
		}
		let t30: R<2> = lo(t22);
		x2_0 = t19 + t30;
		let t31 = ix_on(live, t1);
		let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 4160);
		let t33: R<4>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let t35 = words4(t32);
			let t36 = words2(x3);
			let mut t37 = [0u32; 16];
			let mut t38 = t34;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i07b8ffcbb6a71b96(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], 2u32);
				t37[j] = vgetq_lane_u32::<0>(t39[0]);
				t37[8 + j] = vgetq_lane_u32::<0>(t39[2]);
			}
			t33 = regs4(t37);
		} else {
			let t40 = splat(2u32);
			t33 = i8ebaaca12c6c1cf4(l, lid0, live, t32, x3, t40);
		}
		let t41: R<2> = lo(t33);
		x2_4 = x2_0 + t41;
		let mut t42 = [[0u8; 8]; 8];
		let t43 = words2(x2_0);
		let t44 = words2(x2_4);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t43[j]); (t42[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t44[j]); }
		let t45 = words2(live);
		for j in 0..8 { if t45[j] != 0 { res[j] = (((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `parts_get`.
pub(super) unsafe fn i5b44927bd5e820af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		t0 = R([t2.0, t3.0, t2.1, t3.1]);
	} else {
		let mut t4 = Z4;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t5 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t6 = (8u32 as usize) * 1;
			t4 = ldj_u64(|j| t5.add(j * t6) as *const u8);
		} else {
			let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t8 = ix_on(live, t7);
			t4 = ld_u64(x0 as *const u8, t8, 1);
		}
		t0 = t4;
	}
	res = t0;
	return res;
}

/// `cache_sizes`.
pub(super) unsafe fn i5bb2e9a7eeefdfc3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = [[0u8; 16]; 8];
	let mut live = k;
	let mut res = Z2;
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = Z2;
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r])));
	let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r])));
	let t9 = cat_w(t7, t8);
	let t10 = splat64((x2.as_mut_ptr() as *const u8) as usize as u64) + t9;
	let t11 = cat_w(lo(t10), hi(t10));
	res = i543cfee281198584(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i5c3fec8d65256663(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia55bd3c1762dd6cb(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `sk_register`.
pub(super) unsafe fn i5d28c4e465bf9bf8(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u8 = 0;
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i5d43f91b8a0c5eca(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i5c3fec8d65256663(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = ifa6978d87cfeec8a(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 8];
	let t6 = words4(x2_0);
	let t7 = words2(x2_8);
	let t8 = words2(x2_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i5d7cf0e3e849ce2b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i8ebaaca12c6c1cf4(l, lid0, live, t4, x1, x2);
	return res;
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn i5e03ccff5a61fb20(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(40u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z2;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = x20 + t19;
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = i1fafb6ec2b0095e8(l, lid0, arg0, x16, x17, x13);
	x23 = i127fad33761c9f91(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24 = clt_r(t22, t23);
		let mut t25: R<2> = t24;
		if any(&t24) {
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
					let t31 = i31a3b546379dc089(l, lid0, t30, x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t31[0]);
				}
				t26 = regs2(t28);
			} else {
				let t32 = iota(0u32);
				let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t32[r], vdupq_n_u32(168))));
				let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t32[r], vdupq_n_u32(168))));
				let t35 = cat_w(lo(t33), lo(t34));
				let t36 = splat64((t21.as_ptr() as *const u8) as usize as u64) + t35;
				let t37 = cat_w(lo(t36), hi(t36));
				t26 = i1d74c30699e55e04(l, lid0, t24, t37, x25);
			}
			t25 = bsl_r(t24, t26, t25);
		}
		x26 = t25;
		let mut t38 = Z2;
		let t39 = !x26;
		{
			let t40 = splat(1u32);
			t38 = bsl_r(x26, t40, t38);
		}
		{
			t38 = bsl_r(t39, t18, t38);
		}
		let t41 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t38, x9, x10, arg8);
		let t42 = iota(0u32);
		x27_0 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 8);
		x27_4 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(4) as *const u8, t42, 8);
		{
			let t43: R<2>;
			let t44 = bits(&x26);
			if t44.count_ones() <= 2 {
				let mut t45 = [0u32; 8];
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
					t45[j] = t47;
				}
				t43 = regs2(t45);
			} else {
				let t48 = ia4ac07dfdbc72a06(l, lid0, x26, x18);
				t43 = splat(t48);
			}
			let t49: R<2>;
			let t50 = bits(&x26);
			if t50.count_ones() <= 2 {
				let mut t51 = [0u32; 8];
				let mut t52 = t50;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
					t51[j] = t53;
				}
				t49 = regs2(t51);
			} else {
				let t54 = i1bb0b02f9dad0f9f(l, lid0, x26, x15, x18);
				t49 = splat(t54);
			}
			let t55 = splat(32u32);
			let t56 = t55 * t49;
			let t57 = t43 + t56;
			let t58 = x20 + x27_0;
			let t59 = splat(2u32);
			let t60 = t59 * t58;
			let t61 = t60 + t18;
			let t62 = splat(4u32);
			let t63 = t62 * t61;
			let t64 = t57 + t63;
			let t65 = splat(x13);
			let t66 = words2(t64);
			stj_u32(x26, t65, |j| (x15 as *mut u8).add(t66[j] as usize * 1));
			let t67: R<2>;
			let t68 = bits(&x26);
			if t68.count_ones() <= 2 {
				let mut t69 = [0u32; 8];
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
					t69[j] = t71;
				}
				t67 = regs2(t69);
			} else {
				let t72 = ia4ac07dfdbc72a06(l, lid0, x26, x18);
				t67 = splat(t72);
			}
			let t73: R<2>;
			let t74 = bits(&x26);
			if t74.count_ones() <= 2 {
				let mut t75 = [0u32; 8];
				let mut t76 = t74;
				while t76 != 0 {
					let j = t76.trailing_zeros() as usize;
					t76 &= t76 - 1;
					let t77 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
					t75[j] = t77;
				}
				t73 = regs2(t75);
			} else {
				let t78 = i1bb0b02f9dad0f9f(l, lid0, x26, x15, x18);
				t73 = splat(t78);
			}
			let t79 = t55 * t73;
			let t80 = t67 + t79;
			let t81 = x20 + x27_0;
			let t82 = t59 * t81;
			let t83 = splat(1u32);
			let t84 = t82 + t83;
			let t85 = t62 * t84;
			let t86 = t80 + t85;
			let t87 = words2(t86);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t87[j] as usize * 1));
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `ukl_stc_u32`.
pub(super) unsafe fn i5e2abd9e06a7ee54(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = ((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) & 3u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u32).write_unaligned(x2 as u32);
	} else {
		i4eeba803173490f2(l, lid0, live, x0, x1, x2, 32u32);
	}
}

/// `ukl_max`.
pub(super) unsafe fn i5e81ecd502428075(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `merge_pscan_items_n`.
pub(super) unsafe fn i5ec848a17a8b8e75(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9bfa8d0cce30756f(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i5ee8e52ee30aef56(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i529b6981f76f2f69(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = i528abe2a7e6f0669(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let mut t3 = Z2;
	let t4 = live & x3;
	let t5 = live & !x3;
	{
		let t6 = splat((-1i32) as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(1i32 as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `ix_place_pass`.
pub(super) unsafe fn i5ef142f42601890e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = ic33f2daa860d4a89(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = ie1e68006c5577d2c(l, lid0, live, x1, t1, x4, x5);
	let t2: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t3 = x8 + t2;
	let t4: R<2> = lo(t3);
	let t5 = x3 + cat_w(t4, Z2);
	let t6 = lda_u32(t5, live);
	let t7 = i0a38065fa0c4664c(l, lid0, live, x0b, x0i, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t6);
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn i5f1e56ae717efa46(l: &Launch, lid0: u32, x0: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `consolidate_ranges_items_n`.
pub(super) unsafe fn i5fb2d08380ce74f5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9bfa8d0cce30756f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
		let t6 = i1a8c7119dcc409c5(l, lid0, live, t0.as_ptr());
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
		let t10 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t11 = splat(t10);
		let t12 = t9 * t11;
		let t13 = splat(t5.wrapping_add(8u32));
		let t14 = i82ac3939e193989a(l, lid0, live, t13, t12);
		let t15 = (bits(&live).trailing_zeros() as usize).min(7);
		let t16 = words2(t14);
		t4 = { let j = t15; t16[j] };
	}
	res = t4;
	return res;
}

/// `drop_part`.
pub(super) unsafe fn i6034c50a1fd61f39(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>, x3: *const u8, x4: R<2>, x5: i32) -> R<2> {
	let mut x6: [R<2>; 65] = [Z2; 65];
	let mut x7: [R<2>; 65] = [Z2; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x8 = Z2;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i5b29b15f6be6f710(l, lid0, live, x0b.wrapping_add((x9 as u64).wrapping_mul(64u64) as usize), x0i, x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let mut t9 = Z2;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = t7 & t13;
			let mut t15: R<2> = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = t14 & !t16;
				let mut t18: R<2> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20 = iota(x0i);
					let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160))));
					let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160))));
					let t23 = cat_w(lo(t21), lo(t22));
					let t24 = splat64(x0b as usize as u64) + t23;
					let t25 = cat_w(lo(t24), hi(t24));
					let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
					let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
					let t28 = cat_w(t26, t27);
					let t29 = t25 + t28;
					let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t32 = cat_w(t30, t31);
					let t33: [u32; 8] = words2(t17);
					let t34: [u32; 8] = core::array::from_fn(|j| if t33[j] != 0 { let e = words2(lo(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t34[j] as usize * 8 + j)));
					let t36 = i4456dee8ab72b0ff(l, lid0, t17, x0b.wrapping_add((x12 as u64).wrapping_mul(64u64) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = t7 & t15;
			{
				let t38 = splat(x12);
				x11 = bsl_r(t37, t38, x11);
			}
			let t39 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t40 = ceq_r(x11, t10);
		let t41 = t7 & t40;
		{
			res = bsl_r(t41, x8, res);
			live = live & !t41;
		}
		let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r])));
		if any(&t42) {
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t44: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t45 = cat_w(t43, t44);
			let t46: [u32; 8] = words2(t42);
			let t47: [u32; 8] = core::array::from_fn(|j| if t46[j] != 0 { let e = words2(lo(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t47[j] as usize * 8 + j)));
			let t49 = t48;
			let t50 = splat(1u32);
			let t51 = t48 + t50;
			let t52: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t53: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t54 = cat_w(t52, t53);
			let t55: [u32; 8] = words2(t42);
			let t56: [u32; 8] = core::array::from_fn(|j| if t55[j] != 0 { let e = words2(lo(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 8] = words2(t42);
			let t58 = words2(t51);
			for j in 0..8 { if t57[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t56[j] as usize * 8 + h * 8 + j) = t58[h * 8 + j]; } } }
			x13 = t49;
			let t59 = i5931b1c0302701fc(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = t42 & t59;
			if any(&t60) {
				t9 = t9 | t60;
			}
			let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r])));
			if any(&t61) {
				if ((x3) != (((0u64) as u64 as usize as *const u8))) {
					x14 = 0u32;
					let mut t62 = t61;
					loop {
						let t63 = iota(x0i);
						let t64: R<2> = R(core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(4160))));
						let t65: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(4160))));
						let t66 = cat_w(lo(t64), lo(t65));
						let t67 = splat64(x0b as usize as u64) + t66;
						let t68 = cat_w(lo(t67), hi(t67));
						let t69: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t70: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t71 = cat_w(t69, t70);
						let t72 = t68 + t71;
						let t73 = t72 + splat64(44u64);
						let t74 = lda_u32(t73, t62);
						let t75 = splat(x14);
						let t76 = clt_r(t75, t74);
						t62 = t62 & t76;
						if !any(&t62) { break; }
						let t77 = x4 + x8;
						let t78: R<2> = R(core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(4160))));
						let t79: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(4160))));
						let t80 = cat_w(lo(t78), lo(t79));
						let t81 = splat64(x0b as usize as u64) + t80;
						let t82 = cat_w(lo(t81), hi(t81));
						let t83: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t84: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t85 = cat_w(t83, t84);
						let t86 = t82 + t85;
						let t87 = splat(x14);
						let t88 = icb942ef4b342d565(l, lid0, t62, t86, x13, t87);
						let t89 = bits(&t62);
						if t89.count_ones() <= 2 {
							let t90 = words2(t77);
							let t91 = words4(t88);
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x3, t90[j], x14, ((t91[8 + j] as u64) << 32 | t91[j] as u64) as i64);
							}
						} else {
							let t93 = splat64(x3 as usize as u64);
							i38db9bbbc7b2a317(l, lid0, t62, t93, t77, x14, t88);
						}
						let t94 = t62 & live;
						let t95 = x14;
						x14 = x14.wrapping_add(1u32);
					}
					let t96 = x4 + x8;
					let t97 = bits(&t61);
					if t97.count_ones() <= 2 {
						let t98 = words2(t96);
						let mut t99 = t97;
						while t99 != 0 {
							let j = t99.trailing_zeros() as usize;
							t99 &= t99 - 1;
							i4a0bf9b1f8d6fa07(l, lid0, splat(u32::MAX), x3, t98[j], x5);
						}
					} else {
						let t100 = splat64(x3 as usize as u64);
						let t101 = splat(x5 as u32);
						ieb155301f9059575(l, lid0, t61, t100, t96, t101);
					}
				}
				let t102 = x8;
				x8 = x8 - t61;
			}
		}
		let t103 = t7 & live;
		t7 = t7 & live;
	}
	res
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i6043c0ce46caf38a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sort_items`.
pub(super) unsafe fn i6044151e8e36741c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic7577fa7d4c22765(l, lid0, live, x0);
	if !(t0) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = 0u32;
		return res;
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(8usize) as *mut u32).write_unaligned(0u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 24u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 32u32);
	res = a0;
	return res;
}

/// `kill_rank`.
pub(super) unsafe fn i60602e4611bc1d82(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `kill_place_pass`.
#[inline]
pub(super) unsafe fn i61293251d7a0c423(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ice860f928a9372d0(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = ifea1c13c539d0861(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `sk_end_few`.
pub(super) unsafe fn i61573c9ad16fa413(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = x1 & (!4096i64.wrapping_sub(1i64));
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ic86c2a1443783790(l, lid0, x1);
	x6 = ic86c2a1443783790(l, lid0, x1);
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
			t2 = ic86c2a1443783790(l, lid0, t3);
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
		let t8 = i545ee800de6e44c8(l, lid0, x0, x1, x2);
		(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
		(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
	} else {
		if x6 {
			i778dd23b3dfd986a(l, lid0, x0);
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t9: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t10: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i3423ff0def0698ee(l, lid0, x0, t9, t10);
				let t11 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t12 = i2f483cfb423c8784(l, lid0, x0, x1, x2);
		} else {
			i7dbe1676cdd622c1(l, lid0, x0);
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t13: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t14: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i85ed92e61b52f508(l, lid0, x0, t13, t14);
				let t15 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			i85ed92e61b52f508(l, lid0, x0, x1, x2);
			id9b348ae9f6c19a0(l, lid0, x0);
		}
	}
}

/// `atoms_of`.
pub(super) unsafe fn i617288eb7810a06e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z2;
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z2;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = words4(x1_0);
	let t5 = words2(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i634a554b1170625f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic5c78929f8acc955(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i9e044b8f013a640e(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10 = clt_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn i6369faedff0b71f3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9bfa8d0cce30756f(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i1a8c7119dcc409c5(l, lid0, live, t0.as_ptr());
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
		let t10 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t11 = splat(t10);
		let t12 = t9 * t11;
		let t13 = splat(t5);
		let t14 = i82ac3939e193989a(l, lid0, live, t13, t12);
		let t15 = (bits(&live).trailing_zeros() as usize).min(7);
		let t16 = words2(t14);
		t4 = { let j = t15; t16[j] };
	}
	res = t4;
	return res;
}

/// `docs_len`.
#[inline]
pub(super) unsafe fn i6416d751ff0676a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `consolidate_seal_inner`.
pub(super) unsafe fn i643749325934b552(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i9bfa8d0cce30756f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t14) {
			i0e82f592361053b3(l, lid0, live, t11.as_ptr(), x12);
		}
		let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i6c0407ee848156c2(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x12, t15);
	}
}

/// `merge_digests_items_inner`.
pub(super) unsafe fn i6482d2d5e9f86f3b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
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
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i1bf3249485c42257(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i1bf3249485c42257(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `rows_init`.
pub(super) unsafe fn i65137e85482f52db(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t0] & t1;
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4 = x2 + t3;
		let t5 = Z2;
		let t6 = t4 + t5;
		let t7 = words2(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t8], t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17 = x2 + t16;
		let t18 = splat(4u32);
		let t19 = t17 + t18;
		let t20 = words2(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = x1 + t22;
	let t24 = words2(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26 = x1 + t25;
	let t27 = splat(x4);
	let t28 = words2(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30 = x1 + t29;
	let t31 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `intern_place`.
pub(super) unsafe fn i6539dc1390e92472(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		i77a37cc8c881b22a(l, lid0, x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	ifd980862627f80c9(l, lid0, x0, 56u32, x4.wrapping_add(x3));
	ifd980862627f80c9(l, lid0, x0, 40u32, x5.wrapping_add(x6));
	ifd980862627f80c9(l, lid0, x0, 32u32, x2.wrapping_add(x3));
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i65bc2b0545fc8d99(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia061ef9dd1b68524(l, lid0, live, x0, &mut (*x1), x2);
	res = ibd647075d33c4e84(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `text_next`.
pub(super) unsafe fn i65d3f2a85b7d1d24(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ia54a9013a1cc19ff(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `rr_next`.
pub(super) unsafe fn i6626f76e0bd068db(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = i65bc2b0545fc8d99(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = i65bc2b0545fc8d99(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t3 = clt_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
pub(super) unsafe fn i66b001245f125e5d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_rank_items_inner`.
pub(super) unsafe fn i66d8686d2a088a7e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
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
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i1ee084dc6c8fcfcb(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = vgetq_lane_u32::<0>(t22[0]);
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						t14 = i1ee084dc6c8fcfcb(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t27 = bits(&live);
				let t28 = words2(t11);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t28[j]);
				}
				let t30 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t31 = bits(&live);
			let mut t32 = t31;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn i67078be42190dcf3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9bfa8d0cce30756f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i1a8c7119dcc409c5(l, lid0, live, t0.as_ptr());
		let t8 = iota(0u32);
		let t9 = ix_on(live, t8);
		let t10 = ld_u32((t7.as_ptr() as *const u8) as *const u8, t9, 184);
		let t11 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t12 = splat(t11);
		let t13 = t10 * t12;
		let t14 = splat(32u32);
		let t15 = idfd8465b50a0553e(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), t14, t13);
		let t16 = splat(t6);
		let t17 = t16 + t15;
		let t18 = (bits(&live).trailing_zeros() as usize).min(7);
		let t19 = words2(t17);
		t4 = { let j = t18; t19[j] };
	}
	res = t4;
	return res;
}

/// `ukl_sg_sum`.
#[inline]
pub(super) unsafe fn i67b9bdc4ea8e86ce(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i07894f43a3499c32(l, lid0, live, x0);
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn i67dc64ff8a09da86(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = x3.checked_div(a0).unwrap_or(0);
	let t0 = id89867702cc00b69(l, lid0, splat(u32::MAX), x0, x2, x4);
	let t1: R<4>;
	if t0 {
		t1 = splat64(0u64);
	} else {
		let t2: u32 = (x2.wrapping_add(4usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		t1 = i9d09ef9ca8b46569(l, lid0, x0, a1, x3.checked_rem(a0).unwrap_or(0), x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(32u64) as usize), t2);
	}
	let t3 = words4(t1);
	{ let j = 7; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(20usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t3[8 + j] as u64) << 32 | t3[j] as u64); }
}

/// `order_open_items_n`.
pub(super) unsafe fn i67e4181ce29c8916(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_120 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i45d995a6204f704d(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let mut t4 = Z2;
	let t5 = live & x6_120;
	let t6 = live & !x6_120;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8 = splat(1u32);
		t4 = bsl_r(t6, t8, t4);
	}
	res = t4;
	return res;
}

/// `semi_row`.
pub(super) unsafe fn i682add51e88782e1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<2>, x4: &mut R<2>) -> R<2> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z2; 4];
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i53473e6930dfeb65(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = ie0aca342e0e9e438(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	x8 = ic46d6ee0e728416d(l, lid0, live, arg0, x5_0, x3);
	x9 = ic46d6ee0e728416d(l, lid0, live, arg0, x5_4, x3);
	let t2 = !x9;
	let t3 = x8 & t2;
	let t4 = live & t3;
	if any(&t4) {
		let t5 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t4, t5, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
		let mut t6 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t7 = splat(x5_0);
			let t8 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t9 = i68e7ddf7343490c1(l, lid0, t4, arg0, t7, x3, t8);
			let t10 = i6c493d3f0904cdaa(l, lid0, t4, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t9);
			let t11: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t10[r])));
			let t12 = splat((x7 as i32) as u32);
			t6 = cne_r(t11, t12);
		}
		let mut t13 = Z2;
		let t14 = t4 & t6;
		let t15 = t4 & !t6;
		{
			let t16 = splat((-1i32) as u32);
			t13 = bsl_r(t14, t16, t13);
		}
		{
			let t17 = splat(0i32 as u32);
			t13 = bsl_r(t15, t17, t13);
		}
		res = bsl_r(t4, t13, res);
		live = live & !t4;
	}
	if any(&live) {
		let t18 = !x8;
		let t19 = x9 & t18;
		let t20 = live & t19;
		if any(&t20) {
			let t21 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t20, t21, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
			let mut t22 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t23 = splat(x5_4);
				let t24 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t25 = i68e7ddf7343490c1(l, lid0, t20, arg0, t23, x3, t24);
				let t26 = i6c493d3f0904cdaa(l, lid0, t20, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t25);
				let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t26[r])));
				let t28 = splat((x7 as i32) as u32);
				t22 = cne_r(t27, t28);
			}
			let mut t29 = Z2;
			let t30 = t20 & t22;
			let t31 = t20 & !t22;
			{
				let t32 = splat(1i32 as u32);
				t29 = bsl_r(t30, t32, t29);
			}
			{
				let t33 = splat(0i32 as u32);
				t29 = bsl_r(t31, t33, t29);
			}
			res = bsl_r(t20, t29, res);
			live = live & !t20;
		}
		if any(&live) {
			let t34 = !x8;
			let t35 = splat(if !x2 { u32::MAX } else { 0 });
			let t36 = t34 | t35;
			let t37 = live & t36;
			{
				let t38 = splat(0i32 as u32);
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			if any(&live) {
				let t39 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t39, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				let t40 = splat(x5_4);
				let t41 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = i68e7ddf7343490c1(l, lid0, live, arg0, t40, x3, t41);
				x11 = i6c493d3f0904cdaa(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = i6c493d3f0904cdaa(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t42: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
				let t43: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r])));
				let t44 = ceq_r(t42, t43);
				let t45 = live & t44;
				{
					let t46 = splat(0i32 as u32);
					res = bsl_r(t45, t46, res);
					live = live & !t45;
				}
				if any(&live) {
					let t47: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
					let t48 = splat((x7 as i32) as u32);
					let t49 = cne_r(t47, t48);
					let mut t50 = Z2;
					let t51 = live & t49;
					let t52 = live & !t49;
					{
						let t53 = splat(1i32 as u32);
						t50 = bsl_r(t51, t53, t50);
					}
					{
						let t54 = splat((-1i32) as u32);
						t50 = bsl_r(t52, t54, t50);
					}
					res = bsl_r(live, t50, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `k0_walk`.
pub(super) unsafe fn i68421ed6efc5de23(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x10 = [[0u8; 24]; 8];
	let mut x21 = [[0u8; 48]; 8];
	let mut x24 = [[0u8; 48]; 8];
	let mut x4: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z2; 15];
	let [mut x8, mut x14] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = live & !t4;
			t4 = t4 & live;
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = t4 & t6;
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z2;
		x6 = t8;
		x7 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = t9 & t10;
			if !any(&t9) { break; }
			let t11 = i9171fdd4555ea32a(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = t9 & t13;
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = Z2;
				let t17 = t14 & t15;
				let t18 = t14 & !t15;
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = x6 - t14;
			}
			let t20 = t9 & live;
			x7 = i6626f76e0bd068db(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = live & t22;
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = live & !t24;
				t24 = t24 & live;
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = t24 & t26;
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = live & t28;
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = live & !t30;
					t30 = t30 & live;
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = t30 & t32;
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = live & t34;
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = live & !t36;
						t36 = t36 & live;
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = t36 & t38;
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i17938a99af836020(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = t39 & t40;
						{
							res = bsl_r(t41, x9, res);
							live = live & !t41;
						}
						t39 = t39 & live;
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = t39 & t42;
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						loop {
							let t43 = words2(live);
							for j in 0..8 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t44 = iota(0u32);
							let t45 = words2(t44);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 24));
							let t46 = cat_w(lo(x2), Z2);
							let t47 = words2(t44);
							stj_u64(live, t46, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t47[j] as usize * 24));
							let t48 = words2(t44);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t48[j] as usize * 24));
							let t49 = bits(&live);
							if t49.count_ones() <= 2 {
								let mut t50 = t49;
								while t50 != 0 {
									let j = t50.trailing_zeros() as usize;
									t50 &= t50 - 1;
									let t51: *const u8 = ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									ic47b71d6db3ec875(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, t51);
								}
							} else {
								let t52: R<2> = R(core::array::from_fn(|r| vmulq_u32(t44[r], vdupq_n_u32(24))));
								let t53: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t44[r], vdupq_n_u32(24))));
								let t54 = cat_w(lo(t52), lo(t53));
								let t55 = splat64((x10.as_mut_ptr() as *const u8) as usize as u64) + t54;
								let t56 = cat_w(lo(t55), hi(t55));
								ic17e108458d4ec26(l, lid0, live, x1b, x1i, 0u32, t56);
							}
							if !(0i32 != 0) { break; }
						}
						x11 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x5, 30u32);
						let t57 = cne_r(x11, t7);
						let t58 = live & t57;
						if any(&t58) {
							let mut t59 = t58;
							loop {
								let t60 = splat64(((-1i32) as i64) as u64);
								x12 = ib1457252e17b9e39(l, lid0, t59, &mut (*x0), x1b, x1i, x2, t60, x11, &mut (*x3));
								let t61 = cne_r(x12, t7);
								let t62 = t59 & t61;
								{
									res = bsl_r(t62, x12, res);
									live = live & !t62;
								}
								t59 = t59 & live;
								if any(&t59) {
									let t63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t59 = t59 & t63;
								}
								if !any(&t59) { break; }
							}
						}
						if any(&live) {
							x13 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x2, 27u32);
							let t64 = ceq_r(x13, t7);
							let t65 = live & t64;
							{
								res = bsl_r(t65, t7, res);
								live = live & !t65;
							}
							if any(&live) {
								let t66 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x13);
								let t67 = splat(23u32);
								let t68 = cne_r(t66, t67);
								let t69 = live & t68;
								if any(&t69) {
									let mut t70 = t69;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t70, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t71 = splat(8u32);
										res = bsl_r(t70, t71, res);
										live = live & !t70;
										t70 = t70 & live;
										if any(&t70) {
											let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t70 = t70 & t72;
										}
										if !any(&t70) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = i3dfff2813db6595d(l, lid0, live, &mut (*x0), x13);
									let mut t73 = live;
									loop {
										let t74 = cne_r(x15, t7);
										t73 = t73 & t74;
										if !any(&t73) { break; }
										let mut t75 = Z2;
										let t76 = i8e84bd9ea86c3364(l, lid0, t73, &mut (*x0), x15);
										let t77 = !t76;
										let t78 = t73 & t77;
										if any(&t78) {
											t75 = t75 | t78;
										}
										let t79: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t73[r], live[r]), t75[r])));
										if any(&t79) {
											x16 = i26389103b56b3f6b(l, lid0, t79, &mut (*x0), x15);
											let t80 = splat(25u32);
											let t81 = ceq_r(x16, t80);
											let t82 = t79 & t81;
											if any(&t82) {
												let mut t83 = t82;
												loop {
													let t84 = (*x0)[22];
													x17 = ibc5fd31a9b23780a(l, lid0, t83, &mut (*x0), x1b, x1i, x2, x14, t84, x15, &mut (*x3));
													let t85 = cne_r(x17, t7);
													let t86 = t83 & t85;
													{
														res = bsl_r(t86, x17, res);
														live = live & !t86;
													}
													t83 = t83 & live;
													if any(&t83) {
														let t87 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t83 = t83 & t87;
													}
													if !any(&t83) { break; }
												}
											}
											let t88 = t79 & !t81;
											if any(&t88) {
												let t89 = splat(26u32);
												let t90 = ceq_r(x16, t89);
												let t91 = t88 & t90;
												if any(&t91) {
													x18 = ic314471a03fce3c3(l, lid0, t91, &mut (*x0), x15, 33u32);
													let t92 = ceq_r(x18, t7);
													let t93 = t91 & t92;
													if any(&t93) {
														let mut t94 = t93;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t94, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t95 = splat(9u32);
															res = bsl_r(t94, t95, res);
															live = live & !t94;
															t94 = t94 & live;
															if any(&t94) {
																let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t94 = t94 & t96;
															}
															if !any(&t94) { break; }
														}
													}
													let t97: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t91[r], live[r]), t75[r])));
													if any(&t97) {
														let t98 = i26389103b56b3f6b(l, lid0, t97, &mut (*x0), x18);
														let t99 = cne_r(t98, t80);
														let t100 = t97 & t99;
														if any(&t100) {
															let mut t101 = t100;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t101, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t102 = splat(10u32);
																res = bsl_r(t101, t102, res);
																live = live & !t101;
																t101 = t101 & live;
																if any(&t101) {
																	let t103 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t101 = t101 & t103;
																}
																if !any(&t101) { break; }
															}
														}
														let t104: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t97[r], live[r]), t75[r])));
														if any(&t104) {
															let mut t105 = t104;
															loop {
																let t106 = (*x0)[23];
																x19 = ibc5fd31a9b23780a(l, lid0, t105, &mut (*x0), x1b, x1i, x2, x14, t106, x18, &mut (*x3));
																let t107 = cne_r(x19, t7);
																let t108 = t105 & t107;
																{
																	res = bsl_r(t108, x19, res);
																	live = live & !t108;
																}
																t105 = t105 & live;
																if any(&t105) {
																	let t109 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t105 = t105 & t109;
																}
																if !any(&t105) { break; }
															}
														}
													}
												}
												let t110 = t88 & !t90;
												if any(&t110) {
													let t111 = splat(27u32);
													let t112 = ceq_r(x16, t111);
													let t113 = t110 & t112;
													if any(&t113) {
														x20 = ic314471a03fce3c3(l, lid0, t113, &mut (*x0), x15, 35u32);
														let t114 = ceq_r(x20, t7);
														let t115 = t113 & t114;
														if any(&t115) {
															let mut t116 = t115;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t116, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t117 = splat(11u32);
																res = bsl_r(t116, t117, res);
																live = live & !t116;
																t116 = t116 & live;
																if any(&t116) {
																	let t118 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t116 = t116 & t118;
																}
																if !any(&t116) { break; }
															}
														}
														let t119: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t113[r], live[r]), t75[r])));
														if any(&t119) {
															loop {
																let t120 = words2(t119);
																for j in 0..8 { if t120[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t121 = iota(0u32);
																let t122 = words2(t121);
																stj_u64(t119, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t122[j] as usize * 48));
																let t123 = cat_w(lo(x2), Z2);
																let t124 = words2(t121);
																stj_u64(t119, t123, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t124[j] as usize * 48));
																let t125 = words2(t121);
																stj_u64(t119, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t125[j] as usize * 48));
																let t126 = splat64(((-1i32) as i64) as u64);
																let t127 = words2(t121);
																stj_u64(t119, t126, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t127[j] as usize * 48));
																let t128 = words2(t121);
																stj_u64(t119, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t128[j] as usize * 48));
																let t129 = i232802f0db455027(l, lid0, t119, &mut (*x0), x20);
																let t130 = words2(t121);
																stj_u64(t119, t129, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t130[j] as usize * 48));
																let t131 = bits(&t119);
																if t131.count_ones() <= 2 {
																	let mut t132 = t131;
																	while t132 != 0 {
																		let j = t132.trailing_zeros() as usize;
																		t132 &= t132 - 1;
																		let t133: *const u8 = ((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
																		ic47b71d6db3ec875(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, t133);
																	}
																} else {
																	let t134: R<2> = R(core::array::from_fn(|r| vmulq_u32(t121[r], vdupq_n_u32(48))));
																	let t135: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t121[r], vdupq_n_u32(48))));
																	let t136 = cat_w(lo(t134), lo(t135));
																	let t137 = splat64((x21.as_mut_ptr() as *const u8) as usize as u64) + t136;
																	let t138 = cat_w(lo(t137), hi(t137));
																	ic17e108458d4ec26(l, lid0, t119, x1b, x1i, 1u32, t138);
																}
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t139 = t119;
															loop {
																let t140 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t139 = t139 & t140;
																if !any(&t139) { break; }
																let t141: u32;
																if ((x22) == (0u32)) {
																	t141 = 34u32;
																} else {
																	t141 = 36u32;
																}
																x23 = ic314471a03fce3c3(l, lid0, t139, &mut (*x0), x15, t141);
																let t142 = ceq_r(x23, t7);
																let t143 = t139 & t142;
																if any(&t143) {
																	let mut t144 = t143;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t144, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t145 = splat(12u32);
																		res = bsl_r(t144, t145, res);
																		live = live & !t144;
																		t144 = t144 & live;
																		if any(&t144) {
																			let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t144 = t144 & t146;
																		}
																		if !any(&t144) { break; }
																	}
																}
																let t147 = t139 & live;
																if any(&t147) {
																	loop {
																		let t148 = words2(t147);
																		for j in 0..8 { if t148[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t149 = iota(0u32);
																		let t150 = words2(t149);
																		stj_u64(t147, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t150[j] as usize * 48));
																		let t151 = cat_w(lo(x2), Z2);
																		let t152 = words2(t149);
																		stj_u64(t147, t151, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t152[j] as usize * 48));
																		let t153 = words2(t149);
																		stj_u64(t147, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t153[j] as usize * 48));
																		let t154 = splat64(((-1i32) as i64) as u64);
																		let t155 = words2(t149);
																		stj_u64(t147, t154, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t155[j] as usize * 48));
																		let t156 = splat64((x22 as i64) as u64);
																		let t157 = words2(t149);
																		stj_u64(t147, t156, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t157[j] as usize * 48));
																		let t158 = cat_w(lo(x23), Z2);
																		let t159 = words2(t149);
																		stj_u64(t147, t158, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t159[j] as usize * 48));
																		let t160 = bits(&t147);
																		if t160.count_ones() <= 2 {
																			let mut t161 = t160;
																			while t161 != 0 {
																				let j = t161.trailing_zeros() as usize;
																				t161 &= t161 - 1;
																				let t162: *const u8 = ((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
																				ic47b71d6db3ec875(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, t162);
																			}
																		} else {
																			let t163: R<2> = R(core::array::from_fn(|r| vmulq_u32(t149[r], vdupq_n_u32(48))));
																			let t164: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t149[r], vdupq_n_u32(48))));
																			let t165 = cat_w(lo(t163), lo(t164));
																			let t166 = splat64((x24.as_mut_ptr() as *const u8) as usize as u64) + t165;
																			let t167 = cat_w(lo(t166), hi(t166));
																			ic17e108458d4ec26(l, lid0, t147, x1b, x1i, 2u32, t167);
																		}
																		if !(0i32 != 0) { break; }
																	}
																	let mut t168 = t147;
																	loop {
																		x25 = i83cdb356c1c88725(l, lid0, t168, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t169 = cne_r(x25, t7);
																		let t170 = t168 & t169;
																		{
																			res = bsl_r(t170, x25, res);
																			live = live & !t170;
																		}
																		t168 = t168 & live;
																		if any(&t168) {
																			let t171 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t168 = t168 & t171;
																		}
																		if !any(&t168) { break; }
																	}
																}
																let t172 = t139 & live;
																let t173 = x22;
																x22 = x22.wrapping_add(1u32);
																t139 = t139 & live;
															}
														}
													}
													let t174 = t110 & !t112;
													if any(&t174) {
														let mut t175 = t174;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t175, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t176 = splat(13u32);
															res = bsl_r(t175, t176, res);
															live = live & !t175;
															t175 = t175 & live;
															if any(&t175) {
																let t177 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t175 = t175 & t177;
															}
															if !any(&t175) { break; }
														}
													}
												}
											}
											let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t79[r], live[r]), t75[r])));
											if any(&t178) {
												let t179 = x14 + splat64(1i64 as u64);
												let t180 = x14;
												x14 = bsl_w(t178, t179, x14);
											}
										}
										let t181 = t73 & live;
										let t182 = i6626f76e0bd068db(l, lid0, t181, &mut (*x0), x13, x15);
										x15 = bsl_r(t181, t182, x15);
										t73 = t73 & live;
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
										live = live & !live;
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

/// `k0_start`.
pub(super) unsafe fn i6845239a470c3bea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = ia4ac07dfdbc72a06(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i68e7ddf7343490c1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i349fe3093a3587e2(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i31095331b5f94de9(l, lid0, live, t1, t0);
	res = ic8df2838450cd9c1(l, lid0, live, t2.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `cache_next`.
#[inline]
pub(super) unsafe fn i691bc2074e04df60(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add((x1.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
	res = x1.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x2).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x3));
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i695da417670fcf18(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 112);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 112);
	res = i8ebaaca12c6c1cf4(l, lid0, live, t4, x1, x2);
	return res;
}

