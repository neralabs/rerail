//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_item`.
pub(super) unsafe fn if5fc9e76e87563f5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: &mut R<2>) -> R<2> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	let t0 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t1 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3 = t2 * x3;
	let t4 = Z2;
	let t5 = t3 + t4;
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9 = t8 + t7;
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t11, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t12 = i4083ba1e28798da7(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t13 = words2(live);
	for j in 0..8 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t14 = i0f38248479890c42(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words2(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words2(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let t19 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words2(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words2(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t24 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t25 = t2 * x3;
	let t26 = splat(1u32);
	let t27 = t25 + t26;
	let t28 = t6 * t27;
	let t29 = splat(t23.wrapping_add(32u32.wrapping_mul(t24)));
	let t30 = t29 + t28;
	let t31 = ix_on(live, t30);
	res = ld_u32(x6 as *const u8, t31, 1);
	return res;
}

/// `ukl_sg_shuffle_up`.
pub(super) unsafe fn if6a0d53e184e9146(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let t2 = splat(x1);
	let t3 = words2(t2);
	let mut t4 = [0u32; 8];
	for j in 0..8 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs2(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

/// `ix_less`.
pub(super) unsafe fn if6b0efdaa00da465(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = x1.checked_div(a0).unwrap_or(0);
	x4 = x2.checked_div(a0).unwrap_or(0);
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = ((a1.wrapping_add((a2.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u64).read_unaligned() as u32) & a3;
	x6 = ((a1.wrapping_add((a2.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned() as u32) & a3;
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

/// `cache_slots`.
pub(super) unsafe fn if6cfa2182ee8fe25(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline]
pub(super) unsafe fn if71d5b67cf53d272(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn if760e5411abc21d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = idfa1a83c27d7ed48(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `layer_get`.
pub(super) unsafe fn if76c7838275c193a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(52usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	i2dbb1acd05ccc691(l, lid0, live, a0, 1u32);
	let t0: R<4>;
	if a1 {
		let t1 = splat(a3);
		let t2 = x1 - t1;
		let t3 = splat64(a2 as usize as u64);
		t0 = i1c5ec8f209decd30(l, lid0, live, t3, t2, x2);
	} else {
		let t4 = splat64(a2 as usize as u64);
		t0 = i67a59793b4c671ae(l, lid0, live, t4, x1, x2);
	}
	res = t0;
	return res;
}

/// `delta_set_grid`.
pub(super) unsafe fn if86a1b14a932516f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `rr_view`.
pub(super) unsafe fn if90ce4306912dfb4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
	x4 = (x0.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
	x5 = (x0.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
	x6 = ((x3 | x4.wrapping_shl(4u32 as u32)) | x5.wrapping_shl(8u32 as u32)) | ((x0.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		x6 = x6 | ((x0.wrapping_add((32u32.wrapping_add(x7) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x7)) as u32);
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i020a41f1fc91f3cf(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		(x2.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t1 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t2 = i020a41f1fc91f3cf(l, lid0, live, x0, 24u64);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(16u32);
	(x2.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
	let t3 = i020a41f1fc91f3cf(l, lid0, live, x0, 44u64);
	(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3));
	(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4));
	(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4).wrapping_add(x5));
	let t4 = i020a41f1fc91f3cf(l, lid0, live, x0, 40u64);
	(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t5 = i020a41f1fc91f3cf(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		(x2.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t5);
		let t6 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	(x2.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(255u32);
	(x2.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(14641u32);
	let t7 = i020a41f1fc91f3cf(l, lid0, live, x0, 16u64);
	(x2.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t7);
	let t8 = i020a41f1fc91f3cf(l, lid0, live, x0, 80u64);
	(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t8);
	let t9 = i020a41f1fc91f3cf(l, lid0, live, x0, 12u64);
	(x2.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t9.wrapping_add(1u32));
	let t10: u32;
	if ((x1) > (((x8) as u64))) {
		t10 = x8.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
	} else {
		t10 = 0u32;
	}
	(x2.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t10);
}

/// `merge_rowsout_items_inner`.
pub(super) unsafe fn if91f560d22837175(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = icf046827280eaf1c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icf046827280eaf1c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_end`.
pub(super) unsafe fn ifa6978d87cfeec8a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i5c3fec8d65256663(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = icd3c7d28c75e8845(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ifae9b95e5cbf8944(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>);
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ifaea727c6e91740c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia061ef9dd1b68524(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `runs_net`.
#[inline]
pub(super) unsafe fn ifb57c48b9450edad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = i324276ec227befc0(l, lid0, live, x0, t0);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ifb6a8560145846ad(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 136);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 136);
		let t11 = i845fbbd23b7bd51a(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn ifb775c7899067a58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i6480e056465cad7e(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i6480e056465cad7e(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn ifbc41171c29c1bf0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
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
	let t15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ie6e1a724fd82861e(l, lid0, arg0, arg2, 1i32 != 0, t15, t16, t17, x9, x10, arg8, arg8_x7);
}

/// `sk_page_remove`.
pub(super) unsafe fn ifbf9035fa4b2c381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z4;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_w(t10, x2_w, t9);
		}
		{
			t9 = bsl_w(t11, x4, t9);
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = words4(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z2;
			let t24 = words2(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<2> = lo(x2_w);
			let t26 = t23 - t25;
			let t27 = words2(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z2;
			let t31 = words2(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z2;
			let t33 = ceq_r(t30, t32);
			let t34 = live & t33;
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn ifc533426ad26d96d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z2; 5];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = ie00fa92b9e4224f9(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z2;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i2a1f35ebb6f1a898(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = x21 + t20;
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24 = clt_r(t22, t23);
		t21 = t21 & t24;
		if !any(&t21) { break; }
		let t25: R<4>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = regs4(t27);
		} else {
			t25 = i5b44927bd5e820af(l, lid0, t21, x16, x22);
		}
		let t31 = i2a1f35ebb6f1a898(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32 = x21 + t31;
		x21 = bsl_r(t21, t32, x21);
		let t33 = t21 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36 = ceq_r(t35, t15);
		let t37 = live & t36;
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = ifdd8b38b53c3bef1(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t39)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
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
		let t43 = clt_r(t41, t42);
		let mut t44 = Z2;
		let t45 = !t43;
		if any(&t43) {
			let t46: R<4>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = regs4(t48);
			} else {
				t46 = i5b44927bd5e820af(l, lid0, t43, x16, x26);
			}
			let t52 = i2a1f35ebb6f1a898(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = bsl_r(t43, t52, t44);
		}
		{
			t44 = bsl_r(t45, t15, t44);
		}
		x27 = t44;
		let t53 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55 = cne_r(x27, t15);
		if any(&t55) {
			let t56: R<4>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = regs4(t58);
			} else {
				t56 = i5b44927bd5e820af(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63 = t62 + x24;
			let t64 = t63 + x28_0;
			let t65 = i2a1f35ebb6f1a898(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `atoms_of`.
pub(super) unsafe fn ifcad5b58eb78c146(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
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

/// `atoms_set`.
#[inline]
pub(super) unsafe fn ifd980862627f80c9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) {
	let mut live = splat(u32::MAX);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `row_is`.
pub(super) unsafe fn ifdd3b44fe891a51d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	x5 = i20fd5c7dce12d036(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(x4);
		let t3 = i5fe50528f7c072cb(l, lid0, t0, x1, x2, t2);
		let t4 = splat(x4);
		let t5 = iffcc4acc9643f229(l, lid0, t0, x0, x3, t4);
		let t6 = ne64(t3, t5);
		let t7 = t0 & t6;
		{
			let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `runs_claim`.
pub(super) unsafe fn ifdd8b38b53c3bef1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i1e5b5188ef48fa5e(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i1e5b5188ef48fa5e(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `part_of`.
pub(super) unsafe fn ife1ffd3d174220a4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	let t0: R<4>;
	if ((x3) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(4u32);
		let t2 = t1 * x2;
		let t3 = splat(a2);
		let t4 = t3 + t2;
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = i9201e873a24612f4(l, lid0, live, x0, t6, t7);
	}
	res = t0;
	return res;
}

/// `ukl_atomic_cas`.
pub(super) unsafe fn ife9d57c6dc79fc4e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4))]);
	return res;
}

/// `kill_place`.
pub(super) unsafe fn ifea1c13c539d0861(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x6 = x4.wrapping_mul(16u32);
	x7 = x5.checked_div(x6).unwrap_or(0).wrapping_mul(x6);
	x8 = x5.checked_div(x4).unwrap_or(0).wrapping_mul(x4);
	x9 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned();
	x10 = x7.wrapping_add(x5.wrapping_sub(x8));
	let t0: u32;
	if (((x3).wrapping_sub(x7)) < (x6)) {
		t0 = x3;
	} else {
		t0 = x7.wrapping_add(x6);
	}
	x11 = t0;
	x12 = x7;
	't1: loop {
		if !(x12 < x11) { break; }
		't2: {
			if ((x12) == (x8)) {
				break 't2;
			}
			x13 = x12;
			let t3: u32;
			if (((x11).wrapping_sub(x12)) < (x4)) {
				t3 = x11;
			} else {
				t3 = x12.wrapping_add(x4);
			}
			x14 = t3;
			loop {
				if !(x13 < x14) { break; }
				x15 = x13.wrapping_add(x14).checked_div(2u32).unwrap_or(0);
				let t4: u32 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x15)) as u64) as usize) as *const u32).read_unaligned();
				let t5 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, t4, x9);
				if t5 {
					x13 = x15.wrapping_add(1u32);
				} else {
					x14 = x15;
				}
			}
			x10 = x10.wrapping_add(x13.wrapping_sub(x12));
		}
		x12 = x12.wrapping_add(x4);
	}
	res = x10;
	return res;
}

/// `phase_parts`.
pub(super) unsafe fn ifedfd206b2f88b53(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: *const u8, x4: u32) {
	let mut x6 = [[0u8; 48]; 8];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x4);
	let t1 = i9fefa95a0a4b3b71(l, lid0, live, x1, t0);
	let t2 = iota(0u32);
	let t3 = ix_on(live, t2);
	x5_0 = ld_u32((t1.as_ptr() as *const u8) as *const u8, t3, 24);
	let t4 = ix_on(live, t2);
	x5_4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(4) as *const u8, t4, 24);
	let t5 = ix_on(live, t2);
	x5_8 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 24);
	let t6 = ix_on(live, t2);
	x5_12 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 24);
	let t7 = ix_on(live, t2);
	x5_16 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 24);
	let t8 = ix_on(live, t2);
	x5_20 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(20) as *const u8, t8, 24);
	let t9 = words2(live);
	for j in 0..8 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t10 = ife1ffd3d174220a4(l, lid0, live, x0, x1, x5_0);
	let t11 = words2(t2);
	stj_u64(live, t10, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t11[j] as usize * 48));
	let t12 = i301ac5d2f95c53ef(l, lid0, live, x1, x2b, x2i, x5_4);
	let t13 = i301ac5d2f95c53ef(l, lid0, live, x1, x2b, x2i, x5_0);
	let t14 = t12 - t13;
	let t15 = words2(t2);
	stj_u64(live, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 48));
	let t16 = cat_w(lo(x5_12), Z2);
	let t17 = words2(t2);
	stj_u64(live, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 48));
	let t18 = cat_w(lo(x5_16), Z2);
	let t19 = words2(t2);
	stj_u64(live, t18, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t19[j] as usize * 48));
	let t20 = cat_w(lo(x5_8), Z2);
	let t21 = words2(t2);
	stj_u64(live, t20, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t21[j] as usize * 48));
	let t22 = cat_w(lo(x5_20), Z2);
	let t23 = words2(t2);
	stj_u64(live, t22, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t23[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t24 = i9d514009506246fc(l, lid0, live, x3);
		let t25 = ix_on(live, t2);
		let t26 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t25, 48);
		let t27 = splat(t24);
		icebc6bd4484b74ed(l, lid0, live, x3, t27, t0, x7, t26);
		let t28 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `k0_pass_scan_inner`.
pub(super) unsafe fn iff09b76190f460bf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<4>; 25] = [Z4; 25];
	let mut x28 = [[0u8; 136]; 8];
	let mut x29: [R<2>; 8] = [Z2; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z2; 8];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
	x20 = 4294967295u32;
	x21 = 0u32;
	loop {
		if !(x21 < x19) { break; }
		x22 = x9.wrapping_add(x21);
		let t15 = iota(x22);
		let t16 = splat(x19);
		let t17 = clt_r(t15, t16);
		let mut t18: R<2> = t17;
		if any(&t17) {
			let t19: R<2>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 8];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
					t21[j] = t23;
				}
				t19 = regs2(t21);
			} else {
				let t24 = ia4ac07dfdbc72a06(l, lid0, t17, x18);
				t19 = splat(t24);
			}
			let t25: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t26 = t19 + t25;
			let t27 = ix_on(t17, t26);
			let t28 = ld_u32(x15 as *const u8, t27, 1);
			let t29 = splat(4294967295u32);
			let t30 = ceq_r(t28, t29);
			t18 = bsl_r(t17, t30, t18);
		}
		let mut t31 = Z2;
		let t32 = !t18;
		{
			t31 = bsl_r(t18, t15, t31);
		}
		{
			let t33 = splat(4294967295u32);
			t31 = bsl_r(t32, t33, t31);
		}
		x23 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t34: u32;
		if ((x23) < (x20)) {
			t34 = x23;
		} else {
			t34 = x20;
		}
		x20 = t34;
		x21 = x21.wrapping_add(x10);
	}
	if ((x20) != (4294967295u32)) {
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
			return;
		} else {
			let t35 = iota(x9);
			let t36 = Z2;
			let t37 = cne_r(t35, t36);
			let t38 = live & t37;
			{
				live = live & !t38;
			}
			if any(&live) {
				x26 = splat(4294967295u32);
				let t39 = splat(x20);
				x27 = i62c0f5c96a482c4c(l, lid0, live, arg0, arg1, arg2, t39, &mut x24, &mut x25);
				let t40 = words2(live);
				for j in 0..8 { if t40[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
				let t41 = words2(live);
				for j in 0..8 { if t41[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
				let t42 = iota(0u32);
				let t43 = words2(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t43[j] as usize * 136));
				let t44 = words2(live);
				for j in 0..8 { if t44[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
				let t45 = words2(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t45[j] as usize * 136));
				let t46 = words2(live);
				for j in 0..8 { if t46[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
				let t47 = splat64(0u64);
				let t48 = words2(t42);
				stj_u64(live, t47, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t48[j] as usize * 136));
				let t49 = splat(if 0i32 != 0 { 1 } else { 0 });
				let t50 = words2(t42);
				stj_u8(live, t49, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t50[j] as usize * 136));
				let t51 = splat(0i32 as u32);
				let t52 = words2(t42);
				stj_u32(live, t51, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t52[j] as usize * 136));
				let t53 = x28.as_mut_ptr() as *const u8;
				let t54 = i3c65fd88b64cf95a(l, lid0, live, &mut x24, t53, 0u32, x27, &mut x26);
				let t55 = bits(&live);
				if t55 != 0 {
				    let j = 31 - t55.leading_zeros() as usize;
				    (x15.wrapping_add(328usize) as *mut u32).write_unaligned(words2(t54)[j]);
				}
				let t56 = words2(x26);
				let t57 = bits(&live);
				if t57 != 0 { let j = 31 - t57.leading_zeros() as usize; (x15.wrapping_add(320usize) as *mut u64).write_unaligned((t56[j] as usize).wrapping_mul(1) as u64); }
				let t58 = bits(&live);
				if t58 != 0 {
				    let j = 31 - t58.leading_zeros() as usize;
				    (x15.wrapping_add(332usize) as *mut u32).write_unaligned(words2(x25)[j]);
				}
				let t59 = words4(x24[21]);
				let t60 = bits(&live);
				if t60 != 0 { let j = 31 - t60.leading_zeros() as usize; (x15.wrapping_add(344usize) as *mut i64).write_unaligned(((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64); }
				(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32);
				return;
			}
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 8u32) { break; }
			let t61 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			let t62 = Z2;
			x29[t61] = bsl_r(live, t62, x29[t61]);
			let t63 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			if !(x31 < x19) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 8u32) { break; }
				let t64 = iota(x32);
				let t65 = splat(x19);
				let t66 = clt_r(t64, t65);
				let mut t67 = Z2;
				let t68 = live & t66;
				let t69 = live & !t66;
				if any(&t68) {
					let t70: R<2>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 8];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
							t72[j] = t74;
						}
						t70 = regs2(t72);
					} else {
						let t75 = ia4ac07dfdbc72a06(l, lid0, t68, x18);
						t70 = splat(t75);
					}
					let t76: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t77 = t70 + t76;
					let t78 = ix_on(t68, t77);
					let t79 = ld_u32(x15 as *const u8, t78, 1);
					t67 = bsl_r(t68, t79, t67);
				}
				{
					let t80 = Z2;
					t67 = bsl_r(t69, t80, t67);
				}
				x34 = t67;
				let t81 = i0f499d605d2cc203(l, lid0, live, x34, x9, x10, arg8);
				let t82 = iota(0u32);
				let t83 = ix_on(live, t82);
				x35_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t83, 8);
				let t84 = ix_on(live, t82);
				x35_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t84, 8);
				let t85 = splat(x19);
				let t86 = clt_r(t64, t85);
				let t87 = live & t86;
				{
					let t88 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t89 = x29[t88] + x35_0;
					let t90: R<2>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let mut t92 = [0u32; 8];
						let mut t93 = t91;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
							t92[j] = t94;
						}
						t90 = regs2(t92);
					} else {
						let t95 = ia4ac07dfdbc72a06(l, lid0, t87, x18);
						t90 = splat(t95);
					}
					let t96: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t97 = t90 + t96;
					let t98 = words2(t97);
					stj_u32(t87, t89, |j| (x15 as *mut u8).add(t98[j] as usize * 1));
				}
				let t99 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t100 = x29[t99] + x35_4;
				x29[t99] = bsl_r(live, t100, x29[t99]);
				let t101 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t102 = iota(x9);
		let t103 = Z2;
		let t104 = ceq_r(t102, t103);
		let t105 = live & t104;
		{
			x36 = t103;
			x37 = 0u32;
			loop {
				if !(x37 < 8u32) { break; }
				let t106 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t107 = ceq_r(x29[t106], t103);
				let mut t108 = Z2;
				let t109 = t105 & t107;
				let t110 = t105 & !t107;
				{
					t108 = bsl_r(t109, t103, t108);
				}
				if any(&t110) {
					let t111: R<4>;
					let t112 = bits(&t110);
					let mut t113 = [0u32; 16];
					let mut t114 = t112;
					while t114 != 0 {
						let j = t114.trailing_zeros() as usize;
						t114 &= t114 - 1;
						let t115: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t116 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t115);
						let t117: u64 = t116 as usize as u64;
						t113[j] = t117 as u32;
						t113[8 + j] = (t117 >> 32) as u32;
					}
					t111 = regs4(t113);
					let t118 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t119 = ifdd8b38b53c3bef1(l, lid0, t110, t111, x29[t118]);
					t108 = bsl_r(t110, t119, t108);
				}
				x38 = t108;
				let t120 = bits(&t105);
				if t120 != 0 {
				    let j = 31 - t120.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x38)[j]);
				}
				let t121 = splat(4294967295u32);
				let t122 = ceq_r(x38, t121);
				let mut t123 = Z2;
				let t124 = t105 & t122;
				let t125 = t105 & !t122;
				{
					t123 = bsl_r(t124, t121, t123);
				}
				{
					let t126 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t127 = x38 + x29[t126];
					t123 = bsl_r(t125, t127, t123);
				}
				let t128 = bits(&t105);
				if t128 != 0 {
				    let j = 31 - t128.leading_zeros() as usize;
				    (x15.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as usize) as *mut u32).write_unaligned(words2(t123)[j]);
				}
				let t129 = ceq_r(x38, t121);
				let mut t130 = Z2;
				let t131 = t105 & t129;
				let t132 = t105 & !t129;
				{
					t130 = bsl_r(t131, t103, t130);
				}
				{
					let t133 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t130 = bsl_r(t132, x29[t133], t130);
				}
				x36 = x36 + t130;
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = words2(x36);
			let t136 = bits(&t105);
			if t136 != 0 { let j = 31 - t136.leading_zeros() as usize; (x15.wrapping_add(336usize) as *mut u64).write_unaligned((t135[j] as usize).wrapping_mul(1) as u64); }
		}
		i07563fa947a53de0(l, lid0, live);
		x39 = x9;
		let mut t137 = live;
		loop {
			let t138 = iota(x39);
			let t139 = splat(x19);
			let t140 = clt_r(t138, t139);
			t137 = t137 & t140;
			if !any(&t137) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 8u32) { break; }
				let t141: R<2>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142: R<2>;
					let t143 = bits(&t137);
					if t143.count_ones() <= 2 {
						let mut t144 = [0u32; 8];
						let mut t145 = t143;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
							t144[j] = t146;
						}
						t142 = regs2(t144);
					} else {
						let t147 = ia4ac07dfdbc72a06(l, lid0, t137, x18);
						t142 = splat(t147);
					}
					let t148: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t149 = t142 + t148;
					let t150 = ix_on(t137, t149);
					let t151 = ld_u32(x15 as *const u8, t150, 1);
					let t152 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = t152 + t151;
				}
				let t153: R<2>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 8];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
						t155[j] = t157;
					}
					t153 = regs2(t155);
				} else {
					let t158 = ia4ac07dfdbc72a06(l, lid0, t137, x18);
					t153 = splat(t158);
				}
				let t159: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t160 = t153 + t159;
				let t161 = words2(t160);
				stj_u32(t137, t141, |j| (x15 as *mut u8).add(t161[j] as usize * 1));
				let t162 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t163 = t137 & live;
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `src_get`.
pub(super) unsafe fn iffcc4acc9643f229(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = splat64(a0 as usize as u64);
		res = i1c5ec8f209decd30(l, lid0, live, t0, x1, x2);
		return res;
	}
	let t1 = i82bd31abe919918e(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t2 = Z4;
	let t3 = live & x4;
	let t4 = live & !x4;
	if any(&t3) {
		let t5 = splat(a2);
		let t6 = i7441cfdcfd0f9d7b(l, lid0, t3, a1, t5, x3, x2);
		t2 = bsl_w(t3, t6, t2);
	}
	if any(&t4) {
		let t7 = iac5b5141c10e8571(l, lid0, t4, t1.as_ptr() as *const u8, 0u32, x3, x2);
		t2 = bsl_w(t4, t7, t2);
	}
	res = t2;
	return res;
}

