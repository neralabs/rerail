//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_known`.
pub(super) unsafe fn ib45829c242896b34(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 2u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		t1 = x2 == 5u32;
	}
	res = t1;
	return res;
}

/// `enc_sizes`.
pub(super) unsafe fn ib4940f469f105292(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 248] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(40usize) as *const u64).read_unaligned();
    let a4: i64 = (x0.wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned();
    let a5: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a6: i64 = (x0.wrapping_add(16usize) as *const i64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
	let mut x2 = [0u8; 248];
	let mut x3: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x4_0: u64 = 0;
	let mut x4_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 248] = [0u8; 248];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 88); }
	let mut t0: bool = a0 == 0u32;
	if !t0 {
		t0 = a1 == a2;
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut bool).write_unaligned(t0);
	let t1: i64;
	if ((a0) == (0u32)) {
		t1 = 0i64;
	} else {
		t1 = a1;
	}
	let t2 = i1c37e5db077bc1a4(l, lid0, live, a0, t1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u8, 64); }
	if ((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const bool).read_unaligned() {
		res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
		return res;
	}
	x3 = a0;
	let t3 = i15aca34bda10e412(l, lid0, live, x0.wrapping_add(56usize), x0.wrapping_add(40usize));
	x4_0 = (t3.as_ptr() as *const u64).read_unaligned();
	x4_8 = (t3.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = (a3 as i64).wrapping_shr(63i64 as u32) == a4;
	((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(!0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(64u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(0i64);
	let mut t4: bool = x4_8 == 0i64;
	if t4 {
		t4 = x5;
	}
	if t4 {
		let t5 = i5dff316fc1db7073(l, lid0, live, x4_0);
		((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(t5);
		let t6 = ic5274842bcb4f6c2(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const u32).read_unaligned());
		((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(t6);
		((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(a3 as i64);
	}
	let t7 = i5dff316fc1db7073(l, lid0, live, (a2 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(t7);
	let t8 = ic5274842bcb4f6c2(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u64).write_unaligned(t8);
	let t9 = i5dff316fc1db7073(l, lid0, live, x3 as u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(t9);
	let t10: u64;
	if ((a5) > (x1)) {
		t10 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t10 = ic5274842bcb4f6c2(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u64).write_unaligned(t10);
	let t11: u64;
	if ((a5) > (x1)) {
		t11 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t11 = ic5274842bcb4f6c2(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *mut u64).write_unaligned(t11);
	x6 = x3.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
	let t12 = i5dff316fc1db7073(l, lid0, live, (a6 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(t12);
	let t13 = i5dff316fc1db7073(l, lid0, live, a7);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(7u32.wrapping_add(t13));
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u64).write_unaligned(a7.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
	let t14 = ic5274842bcb4f6c2(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *const u32).read_unaligned());
	let t15 = ic5274842bcb4f6c2(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u64).write_unaligned(t14.wrapping_add(t15));
	x7 = ((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *const u64).read_unaligned();
	let t16: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned())) < (x7)) {
		t16 = ((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned());
	} else {
		t16 = x7;
	}
	x7 = t16;
	let t17: u64;
	if ((((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned()) < (x7)) {
		t17 = ((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned();
	} else {
		t17 = x7;
	}
	x7 = t17;
	let t18: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned())) < (x7)) {
		t18 = ((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned());
	} else {
		t18 = x7;
	}
	x7 = t18;
	((x2.as_mut_ptr() as *const u8).wrapping_add(240usize) as *mut u64).write_unaligned(x7);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
	return res;
}

/// `ch_pv_joins`.
pub(super) unsafe fn ib529c0c554a33167(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	let t1 = ibf5c35ea65c5f29a(l, lid0, live, x0, t0, x2b, x2i, x3);
	let t2 = splat64(x1 as usize as u64);
	x4 = if5b8ea083169c527(l, lid0, live, x0, t2, x2b, x2i, t1);
	let t3 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
	let t4 = ne64(x4, splat64(t3 as u64));
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7: R<4>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t12: u64 = t11 as u64;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t7 = regs4(t9);
		} else {
			let t13 = i2d811dd0d40d6ed8(l, lid0, t5, x1, 25u32);
			t7 = splat64(t13 as u64);
		}
		let t14 = ne64(x4, t7);
		t6 = bsl_r(t5, t14, t6);
	}
	let t15 = live & t6;
	let mut t16: R<2> = t6;
	if any(&t15) {
		let t17: R<4>;
		let t18 = bits(&t15);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, t15, x1, 27u32);
			t17 = splat64(t23 as u64);
		}
		let t24 = ne64(x4, t17);
		t16 = bsl_r(t15, t24, t16);
	}
	res = t16;
	return res;
}

/// `enc_field_bits`.
pub(super) unsafe fn ib55ed740cc84e7d3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x3[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x3[r])));
	x4 = cat_w(t0, t1);
	let t2 = x4 + splat64(64u64);
	let t3 = ge64(x0, t2);
	let t4: R<2> = lo(x1);
	let t5 = x0 + cat_w(t4, Z2);
	let t6 = ge64(x4, t5);
	let t7 = t3 | t6;
	let t8 = live & t7;
	{
		let t9 = splat64(0u64);
		res = bsl_w(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ge64(x0, x4);
		let mut t11 = Z4;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = x0 - x4;
			let t15: R<2> = lo(t14);
			let t16: R<2> = lo(t15);
			let t17 = shlv64(x2, t16);
			t11 = bsl_w(t12, t17, t11);
		}
		{
			let t18 = x4 - x0;
			let t19: R<2> = lo(t18);
			let t20: R<2> = lo(t19);
			let t21 = shrv64(x2, t20);
			t11 = bsl_w(t13, t21, t11);
		}
		res = bsl_w(live, t11, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn ib57f0828891081c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ie952ef4b7529861b(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `text_len`.
pub(super) unsafe fn ib58654d8057fb913(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = idfd99ab8a85b85a5(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `consolidate_open_inner`.
pub(super) unsafe fn ib5987e32bcad2235(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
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
		let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i414dac7ff152dbf2(l, lid0, live, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t29, (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), x17.wrapping_add(432usize));
		if !(t30) {
			iac92274433ecaf80(l, lid0, live, t17.as_ptr(), 6u32);
			return;
		}
		let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i5530df9743aa1ba0(l, lid0, live, t17.as_ptr());
		let t33 = i7f6576c8cc8f6078(l, lid0, live, t31, t15.as_ptr(), t32);
		i17ae5b67f67d7b6e(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t33.as_ptr(), 3u32, arg5);
		let t34 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t34) {
			let t35 = ib06c396f4e9470e4(l, lid0, live, t15.as_ptr(), x17);
			iedc95c3f66dd6381(l, lid0, live, x17, t35.as_ptr(), arg5);
		}
		let t36 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t36) {
			let t37 = ib06c396f4e9470e4(l, lid0, live, t15.as_ptr(), x17);
			i68316b089353d6af(l, lid0, live, t15.as_ptr(), x17, t37.as_ptr(), arg5);
		}
	}
}

/// `probe_of_key`.
pub(super) unsafe fn ib5b139fb4f22a02d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>) -> [[u8; 208]; 8] {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	x5 = splat64(0u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x4);
				let mut x4_j: u32 = t3[j];
				let t4 = words4(x5);
				let mut x5_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let mut x6_j: u32 = x6;
				loop {
					if !(x6_j < x4_j) { break; }
					x5_j = x5_j | (x6_j as u64).wrapping_shl((4u32.wrapping_mul(x6_j) as u64) as u32);
					let t5 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t6 = words4(x5);
				t6[j] = x5_j as u32;
				t6[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t6);
			}
			break;
		}
		let t7 = splat(x6);
		let t8 = clt_r(t7, x4);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x5 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		x5 = bsl_w(t0, t9, x5);
		let t10 = t0 & live;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12 = i6ee0a3cce9d92274(l, lid0, live, x0, x1, x2, x3, x5, x4);
	for j in 0..8 { { res[j] = (((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `k0_lit`.
pub(super) unsafe fn ib5b9a0cb4b629e5a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: &mut R<2>, x7: &mut R<2>) -> R<2> {
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 15];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x8 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x8, live);
	x9 = icd83627117990083(l, lid0, live, x8, x5);
	let t6 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
	let t7 = splat(25u32);
	let t8 = ceq_r(x9, t7);
	let t9 = live & t8;
	if any(&t9) {
		let t10 = ix_on(t9, t0);
		let t11 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t10, 288);
		let t12 = i717269a01fee105b(l, lid0, t9, x0b, x0i, x1b, x1i, x2, x3, x4, t11, x5, &mut (*x7));
		res = bsl_r(t9, t12, res);
		live = live & !t9;
	}
	if any(&live) {
		let t13 = splat(26u32);
		let t14 = ceq_r(x9, t13);
		let t15 = live & t14;
		if any(&t15) {
			let t16: R<2>;
			let t17 = bits(&t15);
			if t17.count_ones() <= 2 {
				let t18 = words4(x8);
				let t19 = words2(x5);
				let mut t20 = [0u32; 8];
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 33u32);
					t20[j] = vgetq_lane_u32::<0>(t22[0]);
				}
				t16 = regs2(t20);
			} else {
				t16 = i52a52a764aff6ca5(l, lid0, t15, x8, x5, 33u32);
			}
			x10 = t16;
			let t23 = ceq_r(x10, t6);
			let t24 = t15 & t23;
			if any(&t24) {
				let mut t25 = t24;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t25, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t26 = splat(9u32);
					res = bsl_r(t25, t26, res);
					live = live & !t25;
					t25 = t25 & live;
					if any(&t25) {
						let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t25 = t25 & t27;
					}
					if !any(&t25) { break; }
				}
			}
			let t28 = t15 & live;
			if any(&t28) {
				let t29: R<2>;
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = words4(x8);
					let t32 = words2(x10);
					let mut t33 = [0u32; 8];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = vgetq_lane_u32::<0>(t35[0]);
					}
					t29 = regs2(t33);
				} else {
					t29 = icd83627117990083(l, lid0, t28, x8, x10);
				}
				let t36 = cne_r(t29, t7);
				let t37 = t28 & t36;
				if any(&t37) {
					let mut t38 = t37;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t38, x10, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t39 = splat(10u32);
						res = bsl_r(t38, t39, res);
						live = live & !t38;
						t38 = t38 & live;
						if any(&t38) {
							let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t38 = t38 & t40;
						}
						if !any(&t38) { break; }
					}
				}
				let t41 = t28 & live;
				if any(&t41) {
					let t42 = ix_on(t41, t0);
					let t43 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t42, 288);
					let t44 = i717269a01fee105b(l, lid0, t41, x0b, x0i, x1b, x1i, x2, x3, x4, t43, x10, &mut (*x7));
					res = bsl_r(t41, t44, res);
					live = live & !t41;
				}
			}
		}
		if any(&live) {
			let t45 = splat(27u32);
			let t46 = cne_r(x9, t45);
			let t47 = live & t46;
			if any(&t47) {
				let mut t48 = t47;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t48, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t49 = splat(13u32);
					res = bsl_r(t48, t49, res);
					live = live & !t48;
					t48 = t48 & live;
					if any(&t48) {
						let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t48 = t48 & t50;
					}
					if !any(&t48) { break; }
				}
			}
			if any(&live) {
				let t51: R<2>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = words4(x8);
					let t54 = words2(x5);
					let mut t55 = [0u32; 8];
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], 35u32);
						t55[j] = vgetq_lane_u32::<0>(t57[0]);
					}
					t51 = regs2(t55);
				} else {
					t51 = i52a52a764aff6ca5(l, lid0, live, x8, x5, 35u32);
				}
				x11 = t51;
				let t58 = ceq_r(x11, t6);
				let t59 = live & t58;
				if any(&t59) {
					let mut t60 = t59;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t60, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t61 = splat(11u32);
						res = bsl_r(t60, t61, res);
						live = live & !t60;
						t60 = t60 & live;
						if any(&t60) {
							let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t60 = t60 & t62;
						}
						if !any(&t60) { break; }
					}
				}
				if any(&live) {
					let t63: R<2>;
					let t64 = bits(&live);
					if t64.count_ones() <= 2 {
						let t65 = words4(x8);
						let t66 = words2(x5);
						let mut t67 = [0u32; 8];
						let mut t68 = t64;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 34u32);
							t67[j] = vgetq_lane_u32::<0>(t69[0]);
						}
						t63 = regs2(t67);
					} else {
						t63 = i52a52a764aff6ca5(l, lid0, live, x8, x5, 34u32);
					}
					x12 = t63;
					let t70: R<2>;
					let t71 = bits(&live);
					if t71.count_ones() <= 2 {
						let t72 = words4(x8);
						let t73 = words2(x5);
						let mut t74 = [0u32; 8];
						let mut t75 = t71;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], 36u32);
							t74[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t70 = regs2(t74);
					} else {
						t70 = i52a52a764aff6ca5(l, lid0, live, x8, x5, 36u32);
					}
					x13 = t70;
					let t77 = ceq_r(x13, t6);
					let mut t78 = Z2;
					let t79 = live & t77;
					let t80 = live & !t77;
					{
						let t81 = Z2;
						t78 = bsl_r(t79, t81, t78);
					}
					if any(&t80) {
						let t82: R<2>;
						let t83 = bits(&t80);
						if t83.count_ones() <= 2 {
							let t84 = words4(x8);
							let t85 = words2(x13);
							let mut t86 = [0u32; 8];
							let mut t87 = t83;
							while t87 != 0 {
								let j = t87.trailing_zeros() as usize;
								t87 &= t87 - 1;
								let t88 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j]);
								t86[j] = vgetq_lane_u32::<0>(t88[0]);
							}
							t82 = regs2(t86);
						} else {
							t82 = icd83627117990083(l, lid0, t80, x8, x13);
						}
						t78 = bsl_r(t80, t82, t78);
					}
					x14 = t78;
					let t89 = ceq_r(x12, t6);
					let mut t90 = Z2;
					let t91 = live & t89;
					let t92 = live & !t89;
					{
						let t93 = Z2;
						t90 = bsl_r(t91, t93, t90);
					}
					if any(&t92) {
						let t94: R<2>;
						let t95 = bits(&t92);
						if t95.count_ones() <= 2 {
							let t96 = words4(x8);
							let t97 = words2(x12);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = vgetq_lane_u32::<0>(t100[0]);
							}
							t94 = regs2(t98);
						} else {
							t94 = icd83627117990083(l, lid0, t92, x8, x12);
						}
						t90 = bsl_r(t92, t94, t90);
					}
					x15 = t90;
					let t101 = splat(35u32);
					let t102 = ceq_r(x14, t101);
					let t103 = ceq_r(x15, t101);
					let t104 = t102 | t103;
					let t105 = live & t104;
					if any(&t105) {
						let t106: R<4>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = words2(x11);
							let mut t109 = [0u32; 16];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t108[j]);
								let t112: u64 = t111 as u64;
								t109[j] = t112 as u32;
								t109[8 + j] = (t112 >> 32) as u32;
							}
							t106 = regs4(t109);
						} else {
							let t113: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
							let t114: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
							let t115 = cat_w(lo(t113), lo(t114));
							let t116 = splat64(x0b as usize as u64) + t115;
							let t117 = cat_w(lo(t116), hi(t116));
							t106 = i1191676f798a88c6(l, lid0, t105, t117, x11);
						}
						let t118 = ix_on(t105, t0);
						let t119 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t118, 288);
						let t120 = ne64(t106, t119);
						let t121 = t105 & t120;
						if any(&t121) {
							let mut t122 = t121;
							loop {
								let t123 = ceq_r(x14, t101);
								let mut t124 = Z2;
								let t125 = t122 & t123;
								let t126 = t122 & !t123;
								{
									t124 = bsl_r(t125, x13, t124);
								}
								{
									t124 = bsl_r(t126, x12, t124);
								}
								(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t122, t124, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
								let t127 = splat(20u32);
								res = bsl_r(t122, t127, res);
								live = live & !t122;
								t122 = t122 & live;
								if any(&t122) {
									let t128 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t122 = t122 & t128;
								}
								if !any(&t122) { break; }
							}
						}
						let t129 = t105 & live;
						if any(&t129) {
							(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(t129, x5, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
							res = bsl_r(t129, t6, res);
							live = live & !t129;
						}
					}
					if any(&live) {
						let t130 = splat(31u32);
						let t131 = ceq_r(x14, t130);
						let t132 = splat(32u32);
						let t133 = ceq_r(x14, t132);
						let t134 = t131 | t133;
						let t135 = live & t134;
						let mut t136: R<2> = t134;
						if any(&t135) {
							let t137: R<4>;
							let t138 = bits(&t135);
							if t138.count_ones() <= 2 {
								let t139 = words2(x11);
								let mut t140 = [0u32; 16];
								let mut t141 = t138;
								while t141 != 0 {
									let j = t141.trailing_zeros() as usize;
									t141 &= t141 - 1;
									let t142 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t139[j]);
									let t143: u64 = t142 as u64;
									t140[j] = t143 as u32;
									t140[8 + j] = (t143 >> 32) as u32;
								}
								t137 = regs4(t140);
							} else {
								let t144: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
								let t145: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
								let t146 = cat_w(lo(t144), lo(t145));
								let t147 = splat64(x0b as usize as u64) + t146;
								let t148 = cat_w(lo(t147), hi(t147));
								t137 = i1191676f798a88c6(l, lid0, t135, t148, x11);
							}
							let t149 = ix_on(t135, t0);
							let t150 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t149, 288);
							let t151 = eq64(t137, t150);
							t136 = bsl_r(t135, t151, t136);
						}
						let t152 = live & t136;
						if any(&t152) {
							let t153 = ceq_r(x12, t6);
							let t154 = t152 & t153;
							if any(&t154) {
								let mut t155 = t154;
								loop {
									(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t155, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
									let t156 = splat(12u32);
									res = bsl_r(t155, t156, res);
									live = live & !t155;
									t155 = t155 & live;
									if any(&t155) {
										let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t155 = t155 & t157;
									}
									if !any(&t155) { break; }
								}
							}
							let t158 = t152 & live;
							if any(&t158) {
								let t159 = ceq_r(x14, t130);
								let t160 = t158 & t159;
								if any(&t160) {
									let t161: R<2>;
									let t162 = bits(&t160);
									if t162.count_ones() <= 2 {
										let t163 = words4(x8);
										let t164 = words2(x13);
										let mut t165 = [0u32; 8];
										let mut t166 = t162;
										while t166 != 0 {
											let j = t166.trailing_zeros() as usize;
											t166 &= t166 - 1;
											let t167 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j], 39u32);
											t165[j] = vgetq_lane_u32::<0>(t167[0]);
										}
										t161 = regs2(t165);
									} else {
										t161 = i52a52a764aff6ca5(l, lid0, t160, x8, x13, 39u32);
									}
									x16 = t161;
									let t168 = ceq_r(x16, t6);
									let t169 = t160 & t168;
									if any(&t169) {
										let mut t170 = t169;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t170, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t171 = splat(16u32);
											res = bsl_r(t170, t171, res);
											live = live & !t170;
											t170 = t170 & live;
											if any(&t170) {
												let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t170 = t170 & t172;
											}
											if !any(&t170) { break; }
										}
									}
									let t173 = t160 & live;
									if any(&t173) {
										let t174 = ix_on(t173, t0);
										let t175 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t174, 288);
										let t176 = sx64(x3);
										let t177 = sx64(x4);
										let t178 = ix_on(t173, t0);
										let t179 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t178, 288);
										let t180: R<4>;
										let t181 = bits(&t173);
										if t181.count_ones() <= 2 {
											let t182 = words2(x16);
											let mut t183 = [0u32; 16];
											let mut t184 = t181;
											while t184 != 0 {
												let j = t184.trailing_zeros() as usize;
												t184 &= t184 - 1;
												let t185 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t182[j]);
												let t186: u64 = t185 as u64;
												t183[j] = t186 as u32;
												t183[8 + j] = (t186 >> 32) as u32;
											}
											t180 = regs4(t183);
										} else {
											let t187: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
											let t188: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
											let t189 = cat_w(lo(t187), lo(t188));
											let t190 = splat64(x0b as usize as u64) + t189;
											let t191 = cat_w(lo(t190), hi(t190));
											t180 = i1191676f798a88c6(l, lid0, t173, t191, x16);
										}
										let t192 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t173, x1b, x1i, 1u32, t175, t192, t176, t177, t179, t180);
										let t193: R<2>;
										let t194 = bits(&t173);
										if t194.count_ones() <= 2 {
											let t195 = words4(x8);
											let t196 = words2(x13);
											let mut t197 = [0u32; 8];
											let mut t198 = t194;
											while t198 != 0 {
												let j = t198.trailing_zeros() as usize;
												t198 &= t198 - 1;
												let t199 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t196[j], 30u32);
												t197[j] = vgetq_lane_u32::<0>(t199[0]);
											}
											t193 = regs2(t197);
										} else {
											t193 = i52a52a764aff6ca5(l, lid0, t173, x8, x13, 30u32);
										}
										x17 = t193;
										let t200 = cne_r(x17, t6);
										let t201 = t173 & t200;
										if any(&t201) {
											let mut t202 = t201;
											loop {
												x18 = idc628bba28151cda(l, lid0, t202, x0b, x0i, x1b, x1i, x2, x3, x4, x17, &mut (*x7));
												let t203 = cne_r(x18, t6);
												let t204 = t202 & t203;
												{
													res = bsl_r(t204, x18, res);
													live = live & !t204;
												}
												t202 = t202 & live;
												if any(&t202) {
													let t205 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t202 = t202 & t205;
												}
												if !any(&t202) { break; }
											}
										}
									}
								}
								let t206 = t158 & !t159;
								if any(&t206) {
									let t207: R<2>;
									let t208 = bits(&t206);
									if t208.count_ones() <= 2 {
										let t209 = words4(x8);
										let t210 = words2(x13);
										let mut t211 = [0u32; 8];
										let mut t212 = t208;
										while t212 != 0 {
											let j = t212.trailing_zeros() as usize;
											t212 &= t212 - 1;
											let t213 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t209[8 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
											t211[j] = vgetq_lane_u32::<0>(t213[0]);
										}
										t207 = regs2(t211);
									} else {
										t207 = i52a52a764aff6ca5(l, lid0, t206, x8, x13, 35u32);
									}
									x19 = t207;
									let t214 = ceq_r(x19, t6);
									let t215 = t206 & t214;
									if any(&t215) {
										let mut t216 = t215;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t216, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t217 = splat(17u32);
											res = bsl_r(t216, t217, res);
											live = live & !t216;
											t216 = t216 & live;
											if any(&t216) {
												let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t216 = t216 & t218;
											}
											if !any(&t216) { break; }
										}
									}
									let t219 = t206 & live;
									if any(&t219) {
										let t220 = ix_on(t219, t0);
										let t221 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t220, 288);
										let t222 = sx64(x3);
										let t223 = sx64(x4);
										let t224 = ix_on(t219, t0);
										let t225 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t224, 288);
										let t226: R<4>;
										let t227 = bits(&t219);
										if t227.count_ones() <= 2 {
											let t228 = words2(x19);
											let mut t229 = [0u32; 16];
											let mut t230 = t227;
											while t230 != 0 {
												let j = t230.trailing_zeros() as usize;
												t230 &= t230 - 1;
												let t231 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t228[j]);
												let t232: u64 = t231 as u64;
												t229[j] = t232 as u32;
												t229[8 + j] = (t232 >> 32) as u32;
											}
											t226 = regs4(t229);
										} else {
											let t233: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
											let t234: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
											let t235 = cat_w(lo(t233), lo(t234));
											let t236 = splat64(x0b as usize as u64) + t235;
											let t237 = cat_w(lo(t236), hi(t236));
											t226 = i1191676f798a88c6(l, lid0, t219, t237, x19);
										}
										let t238 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t219, x1b, x1i, 1u32, t221, t238, t222, t223, t225, t226);
										x20 = 0u32;
										let mut t239 = t219;
										loop {
											let t240 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
											t239 = t239 & t240;
											if !any(&t239) { break; }
											let t241: u32;
											if ((x20) == (0u32)) {
												t241 = 34u32;
											} else {
												t241 = 36u32;
											}
											let t242: R<2>;
											let t243 = bits(&t239);
											if t243.count_ones() <= 2 {
												let t244 = words4(x8);
												let t245 = words2(x13);
												let mut t246 = [0u32; 8];
												let mut t247 = t243;
												while t247 != 0 {
													let j = t247.trailing_zeros() as usize;
													t247 &= t247 - 1;
													let t248 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t244[8 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8, t245[j], t241);
													t246[j] = vgetq_lane_u32::<0>(t248[0]);
												}
												t242 = regs2(t246);
											} else {
												t242 = i52a52a764aff6ca5(l, lid0, t239, x8, x13, t241);
											}
											x21 = t242;
											let t249 = ceq_r(x21, t6);
											let t250 = t239 & t249;
											if any(&t250) {
												let mut t251 = t250;
												loop {
													(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t251, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
													let t252 = splat(18u32);
													res = bsl_r(t251, t252, res);
													live = live & !t251;
													t251 = t251 & live;
													if any(&t251) {
														let t253 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t251 = t251 & t253;
													}
													if !any(&t251) { break; }
												}
											}
											let t254 = t239 & live;
											if any(&t254) {
												let t255 = ix_on(t254, t0);
												let t256 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t255, 288);
												let t257 = sx64(x3);
												let t258 = sx64(x4);
												let t259 = cat_w(lo(x2), Z2);
												let t260 = splat64((x20 as i64) as u64);
												let t261 = cat_w(lo(x21), Z2);
												i291dc1c62342b9aa(l, lid0, t254, x1b, x1i, 2u32, t256, t259, t257, t258, t260, t261);
												let mut t262 = t254;
												loop {
													x22 = i0575b8974204a40c(l, lid0, t262, x0b, x0i, x1b, x1i, x21, &mut (*x7));
													let t263 = cne_r(x22, t6);
													let t264 = t262 & t263;
													{
														res = bsl_r(t264, x22, res);
														live = live & !t264;
													}
													t262 = t262 & live;
													if any(&t262) {
														let t265 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t262 = t262 & t265;
													}
													if !any(&t262) { break; }
												}
											}
											let t266 = t239 & live;
											let t267 = x20;
											x20 = x20.wrapping_add(1u32);
											t239 = t239 & live;
										}
									}
								}
								let t268 = t158 & live;
								if any(&t268) {
									let t269 = ix_on(t268, t0);
									let t270 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t269, 288);
									let t271 = sx64(x3);
									let t272 = sx64(x4);
									let t273 = cat_w(lo(x2), Z2);
									let t274 = splat64(((-1i32) as i64) as u64);
									let t275 = cat_w(lo(x12), Z2);
									i291dc1c62342b9aa(l, lid0, t268, x1b, x1i, 2u32, t270, t273, t271, t272, t274, t275);
									let t276 = i0575b8974204a40c(l, lid0, t268, x0b, x0i, x1b, x1i, x12, &mut (*x7));
									res = bsl_r(t268, t276, res);
									live = live & !t268;
								}
							}
						}
						if any(&live) {
							let t277 = ix_on(live, t0);
							let t278 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t277, 288);
							let t279 = sx64(x3);
							let t280 = sx64(x4);
							let t281 = ix_on(live, t0);
							let t282 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t281, 288);
							let t283: R<4>;
							let t284 = bits(&live);
							if t284.count_ones() <= 2 {
								let t285 = words2(x11);
								let mut t286 = [0u32; 16];
								let mut t287 = t284;
								while t287 != 0 {
									let j = t287.trailing_zeros() as usize;
									t287 &= t287 - 1;
									let t288 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t285[j]);
									let t289: u64 = t288 as u64;
									t286[j] = t289 as u32;
									t286[8 + j] = (t289 >> 32) as u32;
								}
								t283 = regs4(t286);
							} else {
								let t290: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
								let t291: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
								let t292 = cat_w(lo(t290), lo(t291));
								let t293 = splat64(x0b as usize as u64) + t292;
								let t294 = cat_w(lo(t293), hi(t293));
								t283 = i1191676f798a88c6(l, lid0, live, t294, x11);
							}
							let t295 = cat_w(lo(x2), Z2);
							i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, t278, t295, t279, t280, t282, t283);
							x23 = 0u32;
							let mut t296 = live;
							loop {
								let t297 = splat(if x23 < 2u32 { u32::MAX } else { 0 });
								t296 = t296 & t297;
								if !any(&t296) { break; }
								let t298: R<2>;
								if ((x23) == (0u32)) {
									t298 = x12;
								} else {
									t298 = x13;
								}
								x24 = t298;
								let t299 = ceq_r(x24, t6);
								let t300 = t296 & t299;
								if any(&t300) {
									let mut t301 = t300;
									loop {
										(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t301, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
										let t302 = splat(12u32);
										res = bsl_r(t301, t302, res);
										live = live & !t301;
										t301 = t301 & live;
										if any(&t301) {
											let t303 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t301 = t301 & t303;
										}
										if !any(&t301) { break; }
									}
								}
								let t304 = t296 & live;
								if any(&t304) {
									let t305 = ix_on(t304, t0);
									let t306 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t305, 288);
									let t307 = sx64(x3);
									let t308 = sx64(x4);
									let t309 = cat_w(lo(x2), Z2);
									let t310 = splat64((x23 as i64) as u64);
									let t311 = cat_w(lo(x24), Z2);
									i291dc1c62342b9aa(l, lid0, t304, x1b, x1i, 2u32, t306, t309, t307, t308, t310, t311);
									let mut t312 = t304;
									loop {
										x25 = i0575b8974204a40c(l, lid0, t312, x0b, x0i, x1b, x1i, x24, &mut (*x7));
										let t313 = cne_r(x25, t6);
										let t314 = t312 & t313;
										{
											res = bsl_r(t314, x25, res);
											live = live & !t314;
										}
										t312 = t312 & live;
										if any(&t312) {
											let t315 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t312 = t312 & t315;
										}
										if !any(&t312) { break; }
									}
								}
								let t316 = t296 & live;
								let t317 = x23;
								x23 = x23.wrapping_add(1u32);
								t296 = t296 & live;
							}
							if any(&live) {
								res = bsl_r(live, t6, res);
								live = live & !live;
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `ch_pv_head_term`.
pub(super) unsafe fn ib5bfc82c45654d49(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32, x4: &mut R<4>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t0, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
	let t1 = iota(x2i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t2, 56);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t1);
		let t8 = ld_u64(x2b as *const u8, t7, 56);
		let t9 = ix_on(t6, t1);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 56);
		let t11 = splat64(((-1i32) as i64) as u64);
		let t12 = splat64(((-1i32) as i64) as u64);
		let t13 = splat64((x3 as i64) as u64);
		x5 = ie1c1eedb49888e82(l, lid0, t6, x0, t8, t10, t11, t12, t13);
		let t14 = splat(4294967295u32);
		let t15 = ceq_r(x5, t14);
		let mut t16 = Z2;
		let t17 = t6 & t15;
		let t18 = t6 & !t15;
		{
			t16 = bsl_r(t17, t4, t16);
		}
		if any(&t18) {
			let t19 = ix_on(t18, t1);
			let t20 = ld_u64(x2b as *const u8, t19, 56);
			let t21 = cat_w(lo(x5), Z2);
			let t22 = ic09a6fd44be45b2f(l, lid0, t18, x0, t20, t21, &mut (*x4));
			t16 = bsl_r(t18, t22, t16);
		}
		res = bsl_r(t6, t16, res);
		live = live & !t6;
	}
	if any(&live) {
		let t23 = ix_on(live, t1);
		let t24 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t23, 56);
		let t25 = splat(1u32);
		let t26 = ceq_r(t24, t25);
		let t27 = live & t26;
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t28, 56);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(t29);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i98363c20b1f87b0f(l, lid0, splat(u32::MAX), x1, t32[j], x3);
					let t36: u64 = t35 as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t30 = regs4(t33);
			} else {
				let t37 = splat64(x1 as usize as u64);
				let t38 = splat(x3);
				t30 = ifba3bb829c85bc00(l, lid0, t27, t37, t29, t38);
			}
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t27, t30, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
			res = bsl_r(t27, t25, res);
			live = live & !t27;
		}
		if any(&live) {
			let t39 = ix_on(live, t1);
			let t40 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t39, 56);
			let t41: R<2>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = words2(t40);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t43[j], 12u32);
					t44[j] = t46;
				}
				t41 = regs2(t44);
			} else {
				let t47 = splat64(x1 as usize as u64);
				t41 = i1d6107b802806e0e(l, lid0, live, t47, t40, 12u32);
			}
			let t48 = splat(x3);
			let t49 = clt_r(t48, t41);
			let t50 = live & t49;
			if any(&t50) {
				let t51 = ix_on(t50, t1);
				let t52 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t51, 56);
				let t53: R<4>;
				let t54 = bits(&t50);
				if t54.count_ones() <= 2 {
					let t55 = words2(t52);
					let mut t56 = [0u32; 16];
					let mut t57 = t54;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t55[j], x3);
						let t59: u64 = t58 as u64;
						t56[j] = t59 as u32;
						t56[8 + j] = (t59 >> 32) as u32;
					}
					t53 = regs4(t56);
				} else {
					let t60 = splat64(x1 as usize as u64);
					let t61 = splat(x3);
					t53 = i7210498683b14960(l, lid0, t50, t60, t52, t61);
				}
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t50, t53, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
				res = bsl_r(t50, t25, res);
				live = live & !t50;
			}
			if any(&live) {
				let t62 = ix_on(live, t1);
				let t63 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t62, 56);
				let t64: R<2>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = words2(t63);
					let mut t67 = [0u32; 8];
					let mut t68 = t65;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t66[j], 4u32);
						t67[j] = t69;
					}
					t64 = regs2(t67);
				} else {
					let t70 = splat64(x1 as usize as u64);
					t64 = i1d6107b802806e0e(l, lid0, live, t70, t63, 4u32);
				}
				let t71 = ceq_r(t64, t25);
				let t72 = live & t71;
				if any(&t72) {
					let t73 = splat64(1i64 as u64);
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t72, t73, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
					let t74 = splat(5u32);
					res = bsl_r(t72, t74, res);
					live = live & !t72;
				}
				if any(&live) {
					let t75 = ix_on(live, t1);
					let t76 = ld_u64(x2b as *const u8, t75, 56);
					let t77 = ix_on(live, t1);
					let t78 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t77, 56);
					let t79 = ix_on(live, t1);
					let t80 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t79, 56);
					let t81: R<4>;
					let t82 = bits(&live);
					if t82.count_ones() <= 2 {
						let t83 = words2(t80);
						let mut t84 = [0u32; 16];
						let mut t85 = t82;
						while t85 != 0 {
							let j = t85.trailing_zeros() as usize;
							t85 &= t85 - 1;
							let t86 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), x1, t83[j]);
							let t87: u64 = t86 as u64;
							t84[j] = t87 as u32;
							t84[8 + j] = (t87 >> 32) as u32;
						}
						t81 = regs4(t84);
					} else {
						let t88 = splat64(x1 as usize as u64);
						t81 = i1e933406717761bf(l, lid0, live, t88, t80);
					}
					let t89 = splat64(((-1i32) as i64) as u64);
					x6 = ie1c1eedb49888e82(l, lid0, live, x0, t76, t78, t81, t89, t0);
					let t90 = splat(4294967295u32);
					let t91 = ceq_r(x6, t90);
					let mut t92 = Z2;
					let t93 = live & t91;
					let t94 = live & !t91;
					{
						t92 = bsl_r(t93, t4, t92);
					}
					if any(&t94) {
						let t95 = ix_on(t94, t1);
						let t96 = ld_u64(x2b as *const u8, t95, 56);
						let t97 = cat_w(lo(x6), Z2);
						let t98 = ic09a6fd44be45b2f(l, lid0, t94, x0, t96, t97, &mut (*x4));
						t92 = bsl_r(t94, t98, t92);
					}
					res = bsl_r(live, t92, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `wv_row_hash`.
pub(super) unsafe fn ib5f8b7ba1e626067(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x10 = t0 ^ x9;
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<2>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = words2(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = regs2(t5);
		} else {
			t2 = i6ef72e7722b16952(l, lid0, t1, x1, x8);
		}
		let t8 = splat(x11);
		let t9 = clt_r(t8, t2);
		t1 = t1 & t9;
		if !any(&t1) { break; }
		let t10 = splat(x11);
		x12 = iccc7e3299bf42a52(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t10);
		let t11: R<2> = lo(x12);
		let t12 = x10 ^ t11;
		let t13 = splat(2246822519u32);
		let t14 = t12 * t13;
		x10 = bsl_r(t1, t14, x10);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<2> = lo(t15);
		let t17 = x10 ^ t16;
		let t18 = splat(3266489917u32);
		let t19 = t17 * t18;
		x10 = bsl_r(t1, t19, x10);
		let t20 = t1 & live;
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x10 ^ t22;
	return res;
}

/// `order_passes_inner`.
pub(super) unsafe fn ib5fcba6deeec45a2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i8bdebdaeceff3e6f(l, lid0, live, t11.as_ptr());
		let t13 = ic4e8741f44147df2(l, lid0, live, t11.as_ptr());
		icfd54ded0cd01f50(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
	}
}

/// `wv_run_walk`.
pub(super) unsafe fn ib61e9bba2cb4dd33(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: bool, x4: R<4>, x5: R<2>, mut x6: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z2; 6];
	let [mut x9, mut x10, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i70938383b8ec30c3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		res = bsl_r(t1, x6, res);
		live = live & !t1;
	}
	if any(&live) {
		let t2 = Z2;
		x7 = t2;
		x8 = i1742e9d0fcc5f965(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
		let t3 = splat(4294967295u32);
		let t4 = ceq_r(x8, t3);
		let t5 = live & t4;
		{
			res = bsl_r(t5, x6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 144);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 144);
			let t11: R<4>;
			let t12 = bits(&live);
			if t12.count_ones() <= 2 {
				let t13 = words4(t10);
				let t14 = words2(x2);
				let mut t15 = [0u32; 16];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t18 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[8 + j] = (t19 >> 32) as u32;
				}
				t11 = regs4(t15);
			} else {
				t11 = i9931b0c52996f4ab(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x10 = t11;
			let t20 = addrs_w(x10, live);
			let t21: R<2>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = words4(x10);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8);
					t24[j] = t26;
				}
				t21 = regs2(t24);
			} else {
				t21 = i61236e0dd72aa90f(l, lid0, live, x10);
			}
			let t27 = splat(1u32);
			x11 = t21 - t27;
			let t28 = ix_on(live, t6);
			let t29 = ld_u64(x0b as *const u8, t28, 144);
			let t30: R<4>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let t32 = words4(t29);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t30 = regs4(t33);
			} else {
				t30 = i2f5f39f1efc582e8(l, lid0, live, t29);
			}
			x12 = t30;
			let t37 = addrs_w(x12, live);
			let t38: R<2> = lo(x8);
			let t39 = x9 + cat_w(t38, Z2);
			x13 = lda_u32(t39, live);
			let mut t40 = live;
			loop {
				let t41 = cne_r(x13, t2);
				t40 = t40 & t41;
				if !any(&t40) { break; }
				let mut t42 = Z2;
				x14 = x13 - t27;
				x15 = i4f2a082e17a55502(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43 = t40 & x15;
				{
					i2d4adda9c378ce6a(l, lid0, t43, x12, 1u32);
				}
				let t44: R<2>;
				let t45 = bits(&t40);
				if t45.count_ones() <= 2 {
					let t46 = words4(x10);
					let t47 = words2(x14);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j]);
						t48[j] = t50 as u32;
					}
					t44 = regs2(t48);
				} else {
					t44 = i3a9a1e2bf6fa96be(l, lid0, t40, x10, x14);
				}
				let t51 = splat(0i32 as u32);
				let t52: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t44[r]), vreinterpretq_s32_u32(t51[r]))));
				let t53 = t40 & t52;
				if any(&t53) {
					t42 = t42 | t53;
				}
				let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t40[r], live[r]), t42[r])));
				if any(&t54) {
					let t55: R<2>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let mut t57 = [0u32; 8];
						let mut t58 = t56;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t60 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = regs2(t57);
					} else {
						t55 = i9c8c0c548fd9c880(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t61 = t54 & t55;
					let mut t62: R<2> = t55;
					if any(&t61) {
						let t63: R<4>;
						let t64 = bits(&t61);
						if t64.count_ones() <= 2 {
							let t65 = words4(x10);
							let t66 = words2(x14);
							let t67 = words2(x11);
							let mut t68 = [0u32; 16];
							let mut t69 = t64;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], t67[j]);
								let t71: u64 = t70 as u64;
								t68[j] = t71 as u32;
								t68[8 + j] = (t71 >> 32) as u32;
							}
							t63 = regs4(t68);
						} else {
							t63 = i1c5ec8f209decd30(l, lid0, t61, x10, x14, x11);
						}
						let t72 = ix_on(t61, t6);
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t72, 144);
						let t74: R<2> = lo(t73);
						let t75 = lt64s(cat_w(t74, Z2), t63);
						t62 = bsl_r(t61, t75, t62);
					}
					let t76 = t54 & t62;
					if any(&t76) {
						t42 = t42 | t76;
					}
					let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t54[r], live[r]), t42[r])));
					if any(&t77) {
						let t78 = i5ac976e5f0350087(l, lid0, t77, x0b, x0i, x1, x10, x14);
						let t79 = !t78;
						let t80 = t77 & t79;
						if any(&t80) {
							t42 = t42 | t80;
						}
						let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t42[r])));
						if any(&t81) {
							let t82 = splat(2147483648u32);
							let t83 = x14 | t82;
							let t84: R<2>;
							let t85 = bits(&t81);
							if t85.count_ones() <= 2 {
								let t86 = words2(x1);
								let t87 = words2(t83);
								let t88 = words4(x4);
								let t89 = words2(x5);
								let t90 = words2(x6);
								let mut t91 = [0u32; 8];
								let mut t92 = t85;
								while t92 != 0 {
									let j = t92.trailing_zeros() as usize;
									t92 &= t92 - 1;
									let t93 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t86[j], t87[j], 1i32, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = regs2(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = i6df27a93120f790b(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
							}
							x6 = bsl_r(t81, t84, x6);
							if x3 {
								res = bsl_r(t81, x6, res);
								live = live & !t81;
							}
						}
					}
				}
				let t95 = t40 & live;
				if any(&t95) {
					let t96 = x13 - t27;
					let t97 = splat(4u32);
					let t98 = t97 * t96;
					let t99 = x7 + t98;
					let t100: R<2> = lo(t99);
					let t101 = x9 + cat_w(t100, Z2);
					let t102 = lda_u32(t101, t95);
					x13 = bsl_r(t95, t102, x13);
				}
				t40 = t40 & live;
			}
			if any(&live) {
				res = bsl_r(live, x6, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `fx_capped`.
pub(super) unsafe fn ib6294ed1fdc3a1aa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 4u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	res = t0;
	return res;
}

/// `merge_pscan_items_n`.
pub(super) unsafe fn ib63be0e191b3096d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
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

/// `wv_gsum`.
#[inline]
pub(super) unsafe fn ib6414780d23e81f7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `seq_b`.
pub(super) unsafe fn ib6441c6d05f1949b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> [u8; 32] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(68usize) as *const u32).read_unaligned();
	let mut x3_0: u32 = 0;
	let mut x3_4: u32 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut live = k;
	let mut res: [u8; 32] = [0u8; 32];
	if !any(&live) { return res; }
	let t0: u32;
	if ((x2) == (0u32)) {
		t0 = 3u32;
	} else {
		t0 = 4u32;
	}
	x3_0 = t0;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t1 = ic93a6a85e86a1c42(l, lid0, live, x0, a1.wrapping_add(x1), 0u32, 0u32);
	x3_20 = (a0.wrapping_add((t1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2);
	x3_24 = ifd164391b4825da7(l, lid0, live, x0, x1, x2, 0u32);
	x3_28 = 64u32;
	let mut t2 = [0u8; 32];
	(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x3_4);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	res = (t2.as_ptr() as *const [u8; 32]).read_unaligned();
	return res;
}

/// `merge_count_inner`.
pub(super) unsafe fn ib692263e2367d2eb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x22 = Z2;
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	x15_44 = (t15.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, x15_44);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20 = clt_r(t18, t19);
		let t21 = iota(x21);
		let t22 = splat(x15_44);
		let t23 = clt_r(t21, t22);
		let t24 = t20 & t23;
		let mut t25 = Z2;
		let t26 = !t24;
		if any(&t24) {
			let t27: R<2>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = bsl_r(t24, t27, t25);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = bsl_r(t26, t34, t25);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36 = cne_r(x22, t35);
		let mut t37 = Z2;
		let t38 = !t36;
		{
			let t39 = splat(1u32);
			t37 = bsl_r(t36, t39, t37);
		}
		{
			let t40 = Z2;
			t37 = bsl_r(t38, t40, t37);
		}
		let t41 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t35[r]))));
		let mut t43 = Z2;
		let t44 = !t42;
		{
			let t45 = splat(1u32);
			t43 = bsl_r(t42, t45, t43);
		}
		{
			let t46 = Z2;
			t43 = bsl_r(t44, t46, t43);
		}
		let t47 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z2;
		let t50 = ceq_r(t48, t49);
		let t51 = live & t50;
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `sk_page_add`.
pub(super) unsafe fn ib6c1b771b1ad202b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i5bb967b4933df6de(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `ukl_atomic_load`.
#[inline]
pub(super) unsafe fn ib6e985dd9d3ad122(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	res = lda_u32(x0, live);
	return res;
}

/// `delta_key_col`.
pub(super) unsafe fn ib70510015526e4e2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `wave_head_window_inner`.
pub(super) unsafe fn ib71392ed3d8c1d77(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x22: [R<2>; 6] = [Z2; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x37: u64 = 0;
	let [mut x23, mut x24, mut x25, mut x26, mut x34, mut x35, mut x36, mut x38, mut x39, mut x42, mut x44, mut x45] = [Z2; 12];
	let [mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x40, mut x41, mut x43, mut x46, mut x47] = [Z4; 12];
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x20 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ibd9704073a446717(l, lid0, live, arg1, t11, t12, 5u32, x19, 2u32, t13);
		let t15 = t14.as_ptr();
		x23 = i175ce45ddd11eeee(l, lid0, live, arg0, x11, x12, x13, x14, t15, x15, x16, t0, x18, x19, &mut x22);
		let t16 = splat(4294967295u32);
		let t17 = ceq_r(x23, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			x24 = x22[1];
			x25 = x22[0];
			x26 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t19 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t20 = splat(1u32);
			let t21 = x24 + t20;
			let t22 = splat(8u32);
			let t23 = t22 * t21;
			let t24 = t19 + t23;
			let t25 = ix_on(live, t24);
			x27 = ld_u64(x16 as *const u8, t25, 1);
			let t26: R<2> = lo(x27);
			let t27 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 1u32);
			let t28 = ix_on(live, t27);
			let t29 = ld_u32(x16 as *const u8, t28, 1);
			let t30 = sx64(t29);
			let t31: R<2> = lo(t26);
			x28 = cat_w(t31, Z2) + t30;
			let t32 = shr64(x27, 32u64 as u32);
			let t33: R<2> = lo(t32);
			let t34 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 2u32);
			let t35 = ix_on(live, t34);
			let t36 = ld_u32(x16 as *const u8, t35, 1);
			let t37 = sx64(t36);
			let t38: R<2> = lo(t33);
			x29 = cat_w(t38, Z2) + t37;
			let t39 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t40 = splat(5u32);
			let t41 = x24 + t40;
			let t42 = t22 * t41;
			let t43 = t39 + t42;
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x16 as *const u8, t44, 1);
			let t46: R<2> = lo(t45);
			x30 = cat_w(lo(t46), Z2);
			let t47 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t48 = splat(2u32);
			let t49 = x24 + t48;
			let t50 = t22 * t49;
			let t51 = t47 + t50;
			let t52 = ix_on(live, t51);
			x31 = ld_u64(x16 as *const u8, t52, 1);
			let t53 = splat64(0i64 as u64);
			x33 = t53;
			let t54 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 3u32);
			let t55 = ix_on(live, t54);
			let t56 = ld_u32(x16 as *const u8, t55, 1);
			x34 = i5544309823fde919(l, lid0, live, x16, t56, x24, x25);
			let t57 = Z2;
			x35 = t57;
			let t58 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 3u32);
			let t59 = words2(t58);
			stj_u32(live, x34, |j| (x16 as *mut u8).add(t59[j] as usize * 1));
			let t60 = i6a166fea354a0ab7(l, lid0, live, x20);
			if !(t60) {
				x32 = x28;
				x33 = i68dc6404d0003d94(l, lid0, live, x16, x34, x24);
			} else {
				x36 = idcfd39f9d63f5e45(l, lid0, live, x17, x16, x26, x22[2], x24);
				let t61 = cne_r(x36, t16);
				let t62 = splat(if x20 == 5u32 { u32::MAX } else { 0 });
				let t63 = t61 & t62;
				let t64 = live & t63;
				if any(&t64) {
					let t65: R<2> = lo(x31);
					i6117ef3f77b5edc8(l, lid0, t64, x17, x36, t65);
				}
				let t66 = ceq_r(x36, t16);
				let t67 = live & t66;
				if any(&t67) {
					let t68: R<2> = lo(x31);
					let t69 = i6894f63751cb6378(l, lid0, t67, x17, x16, x26, x22[2], x24, t68);
					x36 = bsl_r(t67, t69, x36);
				}
				let t70 = i73a7a1d54d197ea5(l, lid0, live, x17, x36, x25);
				let t71 = x36 + t22;
				let t72 = i100028daf032426a(l, lid0, live, x17, 0u32);
				let t73 = splat(8u32.wrapping_mul(t72));
				let t74 = t71 + t73;
				let t75 = splat(20u32);
				let t76 = t74 + t75;
				let t77 = ix_on(live, t76);
				x38 = ld_u32(x17 as *const u8, t77, 1);
				x32 = x28 - x30;
				let t78: R<2> = lo(x38);
				let t79 = cat_w(t78, Z2) - x32;
				let t80 = lt64s(x32, t79);
				let t81 = live & t80;
				if any(&t81) {
					let t82 = i01a7690358b827be(l, lid0, t81, x17, x16, x26, x36, x25, x22[2], x24);
					x38 = bsl_r(t81, t82, x38);
				}
				x39 = x34;
				let mut t83 = live;
				loop {
					let t84 = cne_r(x39, t57);
					t83 = t83 & t84;
					if !any(&t83) { break; }
					let t85: R<4>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = words2(x39);
						let t88 = words2(x24);
						let mut t89 = [0u32; 16];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i323320aff45667e8(l, lid0, x16, t87[j], t88[j]);
							let t92: u64 = t91 as u64;
							t89[j] = t92 as u32;
							t89[8 + j] = (t92 >> 32) as u32;
						}
						t85 = regs4(t89);
					} else {
						t85 = i68dc6404d0003d94(l, lid0, t83, x16, x39, x24);
					}
					x40 = t85;
					let t93 = x39 - t20;
					let t94 = splat(4u32);
					let t95 = t94 * t93;
					let t96 = t95 + t48;
					let t97 = t94 * t96;
					let t98 = splat(384u32);
					let t99 = t98 + t97;
					let t100 = ix_on(t83, t99);
					let t101 = ld_u32(x16 as *const u8, t100, 1);
					let t102 = x39 - t20;
					let t103 = t94 * t102;
					let t104 = t103 + t20;
					let t105 = t94 * t104;
					let t106 = t98 + t105;
					let t107 = ix_on(t83, t106);
					let t108 = ld_u32(x16 as *const u8, t107, 1);
					let t109 = sx64(t108);
					let t110: R<2> = lo(t101);
					x41 = cat_w(t110, Z2) + t109;
					let t111: R<2>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = words2(x39);
						let t114 = words2(x24);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i7332e7bc956a35f8(l, lid0, x16, t113[j], t114[j]);
							t115[j] = t117;
						}
						t111 = regs2(t115);
					} else {
						t111 = ie7cf34ec46e1595b(l, lid0, t83, x16, x39, x24);
					}
					x39 = t111;
					x42 = lt64s(x32, x31);
					let t118 = !x42;
					let t119 = t83 & t118;
					if any(&t119) {
						x43 = t53;
						let t120 = x22[2];
						let t121 = 0i32 != 0;
						let t122 = i84a494c415678a6c(l, lid0, t119, x17, x16, x26, x36, x25, t120, x24, t121, &mut x38, &mut x43);
						let t123: R<2>;
						let t124 = bits(&t119);
						if t124.count_ones() <= 2 {
							let t125 = words2(x25);
							let t126 = words4(x40);
							let t127 = words4(x43);
							let mut t128 = [0u32; 8];
							let mut t129 = t124;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i088676441a878bd2(l, lid0, splat(u32::MAX), t125[j], ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64, ((t127[8 + j] as u64) << 32 | t127[j] as u64) as i64);
								t128[j] = if t130 { u32::MAX } else { 0 };
							}
							t123 = regs2(t128);
						} else {
							t123 = i1a17f54535bbaa2f(l, lid0, t119, x25, x40, x43);
						}
						x42 = bsl_r(t119, t123, x42);
						let t131 = t119 & x42;
						if any(&t131) {
							let t132: R<2>;
							let t133 = bits(&t131);
							if t133.count_ones() <= 2 {
								let t134 = words2(x26);
								let t135 = words2(x22[2]);
								let t136 = words2(x24);
								let t137 = words4(x43);
								let mut t138 = [0u32; 8];
								let mut t139 = t133;
								while t139 != 0 {
									let j = t139.trailing_zeros() as usize;
									t139 &= t139 - 1;
									let t140 = i0e4acd4eb67f5bae(l, lid0, x17, x16, t134[j], t135[j], t136[j], ((t137[8 + j] as u64) << 32 | t137[j] as u64) as i64);
									t138[j] = vgetq_lane_u32::<0>(t140[0]);
								}
								t132 = regs2(t138);
							} else {
								let t141 = splat64(x17 as usize as u64);
								t132 = i2b96268a25a3f049(l, lid0, t131, t141, x16, x26, x22[2], x24, x43);
							}
							x44 = t132;
							let t142 = x44 + t22;
							let t143: R<2>;
							let t144 = bits(&t131);
							if t144.count_ones() <= 2 {
								let mut t145 = [0u32; 8];
								let mut t146 = t144;
								while t146 != 0 {
									let j = t146.trailing_zeros() as usize;
									t146 &= t146 - 1;
									let t147 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
									t145[j] = t147;
								}
								t143 = regs2(t145);
							} else {
								let t148 = i100028daf032426a(l, lid0, t131, x17, 0u32);
								t143 = splat(t148);
							}
							let t149 = t143 + t20;
							let t150 = t22 * t149;
							let t151 = t142 + t150;
							let t152 = ix_on(t131, t151);
							let t153 = ld_u32(x17 as *const u8, t152, 1);
							let t154: R<2> = lo(t153);
							let t155 = x29 + cat_w(t154, Z2);
							x29 = bsl_w(t131, t155, x29);
							if6d6d581bbf1a8ec(l, lid0, t131, x17, x44);
							let t156: R<2>;
							let t157 = bits(&t131);
							if t157.count_ones() <= 2 {
								let t158 = words2(x38);
								let mut t159 = [0u32; 8];
								let mut t160 = t157;
								while t160 != 0 {
									let j = t160.trailing_zeros() as usize;
									t160 &= t160 - 1;
									let t161: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t162 = if78b619232f3eb56(l, lid0, x17, t161, t158[j]);
									t159[j] = t162;
								}
								t156 = regs2(t159);
							} else {
								t156 = id3c7a03b4d4750bd(l, lid0, t131, x17, t70.as_ptr() as *const u8, 0u32, x38);
							}
							x38 = bsl_r(t131, t156, x38);
							let t163 = x32 - splat64(1i64 as u64);
							let t164 = x32;
							x32 = bsl_w(t131, t163, x32);
						}
					}
					let t165: R<2>;
					let t166 = bits(&t83);
					if t166.count_ones() <= 2 {
						let t167 = words2(x26);
						let t168 = words2(x22[2]);
						let t169 = words2(x24);
						let t170 = words4(x40);
						let mut t171 = [0u32; 8];
						let mut t172 = t166;
						while t172 != 0 {
							let j = t172.trailing_zeros() as usize;
							t172 &= t172 - 1;
							let t173 = i0e4acd4eb67f5bae(l, lid0, x17, x16, t167[j], t168[j], t169[j], ((t170[8 + j] as u64) << 32 | t170[j] as u64) as i64);
							t171[j] = vgetq_lane_u32::<0>(t173[0]);
						}
						t165 = regs2(t171);
					} else {
						let t174 = splat64(x17 as usize as u64);
						t165 = i2b96268a25a3f049(l, lid0, t83, t174, x16, x26, x22[2], x24, x40);
					}
					x45 = t165;
					let t175 = cne_r(x45, t16);
					let t176 = x42 & t175;
					let t177 = t83 & t176;
					{
						let t178: R<2> = lo(x41);
						let t179 = x45 + t22;
						let t180: R<2>;
						let t181 = bits(&t177);
						if t181.count_ones() <= 2 {
							let mut t182 = [0u32; 8];
							let mut t183 = t181;
							while t183 != 0 {
								let j = t183.trailing_zeros() as usize;
								t183 &= t183 - 1;
								let t184 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t182[j] = t184;
							}
							t180 = regs2(t182);
						} else {
							let t185 = i100028daf032426a(l, lid0, t177, x17, 0u32);
							t180 = splat(t185);
						}
						let t186 = t180 + t20;
						let t187 = t22 * t186;
						let t188 = t179 + t187;
						let t189 = words2(t188);
						stj_u32(t177, t178, |j| (x17 as *mut u8).add(t189[j] as usize * 1));
					}
					let t190 = t83 & !t176;
					if any(&t190) {
						let t191 = t190 & x42;
						if any(&t191) {
							let t192: R<2>;
							let t193 = bits(&t191);
							if t193.count_ones() <= 2 {
								let t194 = words2(x38);
								let t195 = words4(x40);
								let mut t196 = [0u32; 8];
								let mut t197 = t193;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t199 = i2f1932a4ca4a43a2(l, lid0, splat(u32::MAX), x17, t198, t194[j], ((t195[8 + j] as u64) << 32 | t195[j] as u64) as i64);
									t196[j] = t199;
								}
								t192 = regs2(t196);
							} else {
								t192 = i80065aea870f67a3(l, lid0, t191, x17, t70.as_ptr() as *const u8, 0u32, x38, x40);
							}
							x38 = bsl_r(t191, t192, x38);
							let t200: R<2> = lo(x41);
							i3cb5c22d1b40162e(l, lid0, t191, x17, x16, x26, x22[2], x24, x40, t200);
						}
						let t201 = t190 & !x42;
						{
							let t202 = x29 + x41;
							x29 = bsl_w(t201, t202, x29);
						}
					}
					let t203 = t83 & x42;
					{
						let t204 = x32 + splat64(1i64 as u64);
						let t205 = x32;
						x32 = bsl_w(t203, t204, x32);
					}
					let t206 = t83 & live;
				}
				let t207 = x36 + t22;
				let t208 = i100028daf032426a(l, lid0, live, x17, 0u32);
				let t209 = splat(8u32.wrapping_mul(t208));
				let t210 = t207 + t209;
				let t211 = t210 + t75;
				let t212 = words2(t211);
				stj_u32(live, x38, |j| (x17 as *mut u8).add(t212[j] as usize * 1));
				let t213 = eq64(x32, splat64(0i64 as u64));
				let t214 = live & t213;
				if any(&t214) {
					let t215 = eq64(x29, splat64(0i64 as u64));
					let mut t216 = Z2;
					let t217 = t214 & t215;
					let t218 = t214 & !t215;
					{
						t216 = bsl_r(t217, t20, t216);
					}
					{
						t216 = bsl_r(t218, t48, t216);
					}
					x35 = bsl_r(t214, t216, x35);
					i7aac297684e2c5be(l, lid0, t214, x17, x16, x26, x36, x25, x22[2], x24);
					let t219 = ceq_r(x35, t20);
					let t220 = t214 & t219;
					if any(&t220) {
						ic67af58c2a92bd6c(l, lid0, t220, x17, x36);
					}
					let t221 = t214 & !t219;
					{
						let t222 = x36 + t22;
						let t223: R<2>;
						let t224 = bits(&t221);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 8];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t225[j] = t227;
							}
							t223 = regs2(t225);
						} else {
							let t228 = i100028daf032426a(l, lid0, t221, x17, 0u32);
							t223 = splat(t228);
						}
						let t229 = t22 * t223;
						let t230 = t222 + t229;
						let t231 = t230 + t57;
						let t232 = words2(t231);
						stj_u32(t221, t57, |j| (x17 as *mut u8).add(t232[j] as usize * 1));
						let t233: R<2> = lo(x29);
						let t234 = x36 + t22;
						let t235: R<2>;
						let t236 = bits(&t221);
						if t236.count_ones() <= 2 {
							let mut t237 = [0u32; 8];
							let mut t238 = t236;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t237[j] = t239;
							}
							t235 = regs2(t237);
						} else {
							let t240 = i100028daf032426a(l, lid0, t221, x17, 0u32);
							t235 = splat(t240);
						}
						let t241 = t22 * t235;
						let t242 = t234 + t241;
						let t243 = splat(4u32);
						let t244 = t242 + t243;
						let t245 = words2(t244);
						stj_u32(t221, t233, |j| (x17 as *mut u8).add(t245[j] as usize * 1));
					}
				}
				let t246 = live & !t213;
				if any(&t246) {
					x46 = t53;
					x47 = t53;
					let t247 = x22[2];
					let t248 = 1i32 != 0;
					let t249 = i84a494c415678a6c(l, lid0, t246, x17, x16, x26, x36, x25, t247, x24, t248, &mut x38, &mut x46);
					let t250 = x22[2];
					let t251 = 0i32 != 0;
					let t252 = i84a494c415678a6c(l, lid0, t246, x17, x16, x26, x36, x25, t250, x24, t251, &mut x38, &mut x47);
					x33 = bsl_w(t246, x46, x33);
					let t253 = x36 + t22;
					let t254: R<2>;
					let t255 = bits(&t246);
					if t255.count_ones() <= 2 {
						let mut t256 = [0u32; 8];
						let mut t257 = t255;
						while t257 != 0 {
							let j = t257.trailing_zeros() as usize;
							t257 &= t257 - 1;
							let t258 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t256[j] = t258;
						}
						t254 = regs2(t256);
					} else {
						let t259 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t254 = splat(t259);
					}
					let t260 = t22 * t254;
					let t261 = t253 + t260;
					let t262 = t261 + t75;
					let t263 = words2(t262);
					stj_u32(t246, x38, |j| (x17 as *mut u8).add(t263[j] as usize * 1));
					let t264: R<2> = lo(x32);
					let t265 = x36 + t22;
					let t266: R<2>;
					let t267 = bits(&t246);
					if t267.count_ones() <= 2 {
						let mut t268 = [0u32; 8];
						let mut t269 = t267;
						while t269 != 0 {
							let j = t269.trailing_zeros() as usize;
							t269 &= t269 - 1;
							let t270 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t268[j] = t270;
						}
						t266 = regs2(t268);
					} else {
						let t271 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t266 = splat(t271);
					}
					let t272 = t22 * t266;
					let t273 = t265 + t272;
					let t274 = t273 + t57;
					let t275 = words2(t274);
					stj_u32(t246, t264, |j| (x17 as *mut u8).add(t275[j] as usize * 1));
					let t276: R<2> = lo(x29);
					let t277 = x36 + t22;
					let t278: R<2>;
					let t279 = bits(&t246);
					if t279.count_ones() <= 2 {
						let mut t280 = [0u32; 8];
						let mut t281 = t279;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t280[j] = t282;
						}
						t278 = regs2(t280);
					} else {
						let t283 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t278 = splat(t283);
					}
					let t284 = t22 * t278;
					let t285 = t277 + t284;
					let t286 = splat(4u32);
					let t287 = t285 + t286;
					let t288 = words2(t287);
					stj_u32(t246, t276, |j| (x17 as *mut u8).add(t288[j] as usize * 1));
					let t289 = x36 + t22;
					let t290: R<2>;
					let t291 = bits(&t246);
					if t291.count_ones() <= 2 {
						let mut t292 = [0u32; 8];
						let mut t293 = t291;
						while t293 != 0 {
							let j = t293.trailing_zeros() as usize;
							t293 &= t293 - 1;
							let t294 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t292[j] = t294;
						}
						t290 = regs2(t292);
					} else {
						let t295 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t290 = splat(t295);
					}
					let t296 = t22 * t290;
					let t297 = t289 + t296;
					let t298 = splat(32u32);
					let t299 = t297 + t298;
					let t300 = words2(t299);
					stj_u64(t246, x33, |j| (x17 as *mut u8).add(t300[j] as usize * 1));
					let t301 = x36 + t22;
					let t302: R<2>;
					let t303 = bits(&t246);
					if t303.count_ones() <= 2 {
						let mut t304 = [0u32; 8];
						let mut t305 = t303;
						while t305 != 0 {
							let j = t305.trailing_zeros() as usize;
							t305 &= t305 - 1;
							let t306 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t304[j] = t306;
						}
						t302 = regs2(t304);
					} else {
						let t307 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t302 = splat(t307);
					}
					let t308 = t22 * t302;
					let t309 = t301 + t308;
					let t310 = splat(40u32);
					let t311 = t309 + t310;
					let t312 = words2(t311);
					stj_u64(t246, x47, |j| (x17 as *mut u8).add(t312[j] as usize * 1));
					let t313 = x36 + t22;
					let t314: R<2>;
					let t315 = bits(&t246);
					if t315.count_ones() <= 2 {
						let mut t316 = [0u32; 8];
						let mut t317 = t315;
						while t317 != 0 {
							let j = t317.trailing_zeros() as usize;
							t317 &= t317 - 1;
							let t318 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t316[j] = t318;
						}
						t314 = regs2(t316);
					} else {
						let t319 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t314 = splat(t319);
					}
					let t320 = t22 * t314;
					let t321 = t313 + t320;
					let t322 = splat(24u32);
					let t323 = t321 + t322;
					let t324 = ix_on(t246, t323);
					let t325 = ld_u32(x17 as *const u8, t324, 1);
					let t326 = t325 | t20;
					let t327 = x36 + t22;
					let t328: R<2>;
					let t329 = bits(&t246);
					if t329.count_ones() <= 2 {
						let mut t330 = [0u32; 8];
						let mut t331 = t329;
						while t331 != 0 {
							let j = t331.trailing_zeros() as usize;
							t331 &= t331 - 1;
							let t332 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t330[j] = t332;
						}
						t328 = regs2(t330);
					} else {
						let t333 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t328 = splat(t333);
					}
					let t334 = t22 * t328;
					let t335 = t327 + t334;
					let t336 = t335 + t322;
					let t337 = words2(t336);
					stj_u32(t246, t326, |j| (x17 as *mut u8).add(t337[j] as usize * 1));
				}
			}
			let t338: R<2> = lo(x32);
			let t339: R<2> = lo(x29);
			let t340: R<2> = lo(t339);
			let t341 = shl64(cat_w(t340, Z2), 32u64 as u32);
			let t342: R<2> = lo(t338);
			let t343 = cat_w(t342, Z2) | t341;
			let t344 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t345 = splat(6u32);
			let t346 = x24 + t345;
			let t347 = t22 * t346;
			let t348 = t344 + t347;
			let t349 = words2(t348);
			stj_u64(live, t343, |j| (x16 as *mut u8).add(t349[j] as usize * 1));
			let t350 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t351 = splat(7u32);
			let t352 = x24 + t351;
			let t353 = t22 * t352;
			let t354 = t350 + t353;
			let t355 = words2(t354);
			stj_u64(live, x33, |j| (x16 as *mut u8).add(t355[j] as usize * 1));
			let t356 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t357 = x24 + t22;
			let t358 = t22 * t357;
			let t359 = t356 + t358;
			let t360 = cat_w(lo(x35), Z2);
			let t361 = words2(t359);
			stj_u64(live, t360, |j| (x16 as *mut u8).add(t361[j] as usize * 1));
		}
	}
}

/// `cache_is_key`.
pub(super) unsafe fn ib7152969f18dc84c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = i94d9672ba2518313(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `fx_runs`.
pub(super) unsafe fn ib71c8d8ca96837e1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	let t5 = t4 + x2;
	let t6: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t5[r])));
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t5[r])));
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i09ae6b003498f218(l, lid0, live, x0, t10);
	return res;
}

/// `member_kills`.
pub(super) unsafe fn ib725cf0252bc0c4d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = i28fec99b5698d5c6(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t1[r]), vreinterpretq_s32_u32(t2[r]))));
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	} else {
		let t4 = i1a23bb16be0aab74(l, lid0, live, x0, x2, x3);
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	}
	res = tst_r(t0, t0);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ib7298bf03358176c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(a0);
		t0 = iafd14c18336caf38(l, lid0, live, x0, x1, t1);
	}
	res = t0;
	return res;
}

/// `pl_kf`.
pub(super) unsafe fn ib749dab2528b49a1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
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
	x2_8 = i0ae0b7a31a7cd734(l, lid0, live, a0);
	x2_12 = i0ae0b7a31a7cd734(l, lid0, live, a1);
	x2_16 = i0ae0b7a31a7cd734(l, lid0, live, a2);
	x2_20 = i0ae0b7a31a7cd734(l, lid0, live, a3);
	x2_24 = i0ae0b7a31a7cd734(l, lid0, live, a4);
	x2_28 = i0ae0b7a31a7cd734(l, lid0, live, a5);
	x2_32 = i0ae0b7a31a7cd734(l, lid0, live, a6);
	x2_36 = i0ae0b7a31a7cd734(l, lid0, live, a7);
	x2_40 = i0ae0b7a31a7cd734(l, lid0, live, a8);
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

/// `ch_pv_agg`.
pub(super) unsafe fn ib7524483d4d3c9fb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(x3, t2);
	let t4 = t1 | t3;
	let t5 = live & !t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = i0384e824da11eec9(l, lid0, t5, x0, x1, x3);
		let t8 = !t7;
		t6 = bsl_r(t5, t8, t6);
	}
	let t9 = live & t6;
	{
		res = bsl_r(t9, t2, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = iota(x2i);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x2b.wrapping_add(36u64 as usize) as *const u8, t11, 128);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t13, 128);
		let t15 = i13051206617fb895(l, lid0, live, x0, x3);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(t12);
			let t20 = words2(t14);
			let t21 = words4(t15);
			let mut t22 = [0u32; 8];
			let mut t23 = t17;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i553c29d55e3e305d(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
				t22[j] = t24;
			}
			t16 = regs2(t22);
		} else {
			t16 = id7f353cc16ff7e75(l, lid0, live, x1, t12, t14, t15);
		}
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `wv_xany`.
pub(super) unsafe fn ib7802c3688061ba2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let mut x5 = [[0u8; 208]; 8];
	let [mut x3, mut x4, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & t7;
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 144);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 144);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 144);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i3440cf059c1b5924(l, lid0, live, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, live);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x3);
			let t30 = words2(t26);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = regs2(t31);
		} else {
			let t34 = splat(x2);
			t27 = ic02c97219e108ff5(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35 = ceq_r(x4, t6);
		let t36 = live & t35;
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t36, t37, res);
			live = live & !t36;
		}
		if any(&live) {
			let t38 = if9918bde454d8c68(l, lid0, live, x0b, x0i, x1, x3, x4);
			let t39 = words2(live);
			for j in 0..8 { if t39[j] != 0 { core::ptr::copy(((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x6 = i57f635dfcafdb72d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let mut t40 = live;
			loop {
				let t41 = cne_r(x6, t6);
				t40 = t40 & t41;
				if !any(&t40) { break; }
				let t42 = ic0e059bf118264b3(l, lid0, t40, x0b, x0i, x1, x3, x4, x6);
				let t43 = t40 & t42;
				{
					let t44 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t43, t44, res);
					live = live & !t43;
				}
				let t45 = t40 & live;
				x6 = i57f635dfcafdb72d(l, lid0, t45, x5.as_mut_ptr() as *const u8, 0u32);
				t40 = t40 & live;
			}
			if any(&live) {
				let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t46, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `wv_wave`.
#[inline]
pub(super) unsafe fn ib7c12dc98e9d51e0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i5360d3009e6c665d(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_encplan_items_inner`.
pub(super) unsafe fn ib7c968bd5a72b3af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i06b16ff2d7decda8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i06b16ff2d7decda8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `merge_ranges_items_n`.
pub(super) unsafe fn ib7ec651c79f235e7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i77d0fa05e70b412e(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

