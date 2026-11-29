//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `atoms_span`.
#[inline]
pub(super) unsafe fn i7cfc61b6699ca9a1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1 as u64);
	res = (x3 & (!(x2.wrapping_sub(1u32) as u64))).wrapping_add(((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64) as u64);
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn i7d05ca9545d9e625(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let mut x9 = [[0u8; 48]; 8];
	let [mut x8, mut x10] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i5e113edca4c137b7(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words2(live);
			for j in 0..8 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			let t8 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t7, 200);
			let t9 = iota(0u32);
			let t10 = words2(t9);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w(lo(x2), Z2);
			let t12 = words2(t9);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words2(t9);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64(((-1i32) as i64) as u64);
			let t15 = words2(t9);
			stj_u64(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words2(t9);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words2(t9);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48))));
			let t19: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48))));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t20;
			let t22 = cat_w(lo(t21), hi(t21));
			i3838b31b60c40d3d(l, lid0, live, x1b, x1i, 1u32, t22);
			if !(0i32 != 0) { break; }
		}
		let t23 = iota(x0i);
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(200))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(200))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x0b as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		x10 = id1b1ed470bca5153(l, lid0, live, t28, x5, 30u32);
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let mut t31 = Z2;
		let t32 = live & t30;
		let t33 = live & !t30;
		{
			t31 = bsl_r(t32, t29, t31);
		}
		if any(&t33) {
			let t34 = ic3ef000e4295c07e(l, lid0, t33, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t31 = bsl_r(t33, t34, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `consolidate_places_items_n`.
pub(super) unsafe fn i7d61fa3f58bbc676(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22 = i82ac3939e193989a(l, lid0, t14, t16, t21);
		let t23 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i64bbb9076a6f9d24(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = t28 + t29;
		let t31 = t25 * t30;
		let t32: R<2>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words2(t22);
			let t35 = words2(t31);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs2(t36);
		} else {
			t32 = i82ac3939e193989a(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn i7da03fe01ac64df7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		t7 = bsl_r(t8, x2, t7);
	}
	{
		t7 = bsl_r(t9, x3, t7);
	}
	res = t7;
	return res;
}

/// `merge_sketch_items_n`.
pub(super) unsafe fn i7e343eb2609bfc35(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs2(t18);
		} else {
			t16 = i44320737b8ba6a8a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `merge_ranks_items_inner`.
pub(super) unsafe fn i7e52ca7997e7b837(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = id465f69d47b75bc3(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rows_rel`.
#[inline]
pub(super) unsafe fn i7e9ddf756fd72bc6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `merge_count_items_inner`.
pub(super) unsafe fn i7f280c8feb9524e9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = i1af9861180c01ffd(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_scan_items_inner`.
pub(super) unsafe fn i7f36d1f0f11e4bcc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					t6 = i131cb315b1b13886(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_keep_items_inner`.
pub(super) unsafe fn i7fd47b5494b3ceb3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					t6 = i3acc2bfc51a32756(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `src_of`.
pub(super) unsafe fn i8054ef426f3d5374(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z2; 2];
	let [mut x4_8, mut x4_16] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = x4_8 + splat64(344u64);
		let t4: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = ibac6f3f262721009(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 8];
		let t7 = words4(x4_8);
		let t8 = words4(x4_16);
		let t9 = words2(x4_36);
		for j in 0..8 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..8 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(arg0 as usize as u64);
	let t12 = splat(x5_0);
	let t13 = i85bc70d2d1fc67db(l, lid0, live, t11, t12);
	x4_16 = t13 + splat64(424u64);
	let t14 = addrs_w(x4_16, live);
	x4_36 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = i863d58e2cddbc513(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = t19 - t21;
		let t23 = icead6929ba76b776(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 + t23;
		x4_36 = x4_36 + t24;
		let t25 = ix_on(live, t17);
		x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 8];
	let t28 = words4(x4_8);
	let t29 = words4(x4_16);
	let t30 = words2(x4_36);
	for j in 0..8 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..8 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `sk_label_add`.
pub(super) unsafe fn i8079b74d2a6c14ac(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u64) -> bool {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = x0 + splat64(56u64);
	let t4 = lda_u64(t3, live);
	let t5 = ge64(t4, splat64(1024u64));
	let t6 = live & t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = x0 + splat64(18768u64);
		let t9 = i1faac4a8ce5bb07b(l, lid0, t6, x0, x1);
		let t10: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t9[r])));
		let t11: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t9[r])));
		let t12 = cat_w(t10, t11);
		let t13 = t8 + t12;
		let t14 = t13 + splat64(0u64.wrapping_mul(8u64));
		let t15 = lda_u64(t14, t6);
		let t16 = eq64(t15, splat64((-1i64) as u64));
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = t7 & live;
	if any(&t17) {
		res = 0i32 != 0;
		return res;
	}
	i188178ebc98745e2(l, lid0, live, x0);
	x3 = i1faac4a8ce5bb07b(l, lid0, live, x0, x1);
	let t18 = x0 + splat64(18768u64);
	let t19: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t20: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t21 = cat_w(t19, t20);
	let t22 = t18 + t21;
	let t23 = t22 + splat64(0u64.wrapping_mul(8u64));
	let t24 = lda_u64(t23, live);
	let t25 = eq64(t24, splat64((-1i64) as u64));
	let t26 = t25 & live;
	if any(&t26) {
		let t27 = x0 + splat64(18768u64);
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = t31 + splat64(0u64.wrapping_mul(8u64));
		sta_u64(t32, live, x1);
		let t33 = x0 + splat64(18768u64);
		let t34: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t35: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t36 = cat_w(t34, t35);
		let t37 = t33 + t36;
		let t38 = t37 + splat64(1u64.wrapping_mul(8u64));
		let t39 = splat64(0i64 as u64);
		sta_u64(t38, live, t39);
		let t40 = x0 + splat64(56u64);
		let t41 = lda_u64(t40, live);
		let t42 = t41;
		let t43 = t41 + splat64(1u64);
		sta_u64(t40, live, t43);
	} else {
		let t44 = x0 + splat64(18768u64);
		let t45: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t46: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t47 = cat_w(t45, t46);
		let t48 = t44 + t47;
		let t49 = t48 + splat64(1u64.wrapping_mul(8u64));
		let t50 = lda_u64(t49, live);
		let t51 = eq64(t50, splat64(0i64 as u64));
		let t52 = t51 & live;
		if any(&t52) {
			let t53 = x0 + splat64(72u64);
			let t54 = lda_u64(t53, live);
			let t55 = t54;
			let t56 = t54 - splat64(1u64);
			sta_u64(t53, live, t56);
		}
	}
	let t57 = x0 + splat64(18768u64);
	let t58: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t59: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t60 = cat_w(t58, t59);
	let t61 = t57 + t60;
	let t62 = t61 + splat64(1u64.wrapping_mul(8u64));
	x4 = lda_u64(t62, live);
	let t63 = x0 + splat64(64u64);
	let t64 = lda_u64(t63, live);
	let t65 = splat64(2u64) * x4;
	let t66 = t65 * splat64(x2);
	let t67 = t66 + splat64(x2.wrapping_mul(x2));
	let t68 = t64 + t67;
	sta_u64(t63, live, t68);
	let t69 = x0 + splat64(18768u64);
	let t70: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t71: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t72 = cat_w(t70, t71);
	let t73 = t69 + t72;
	let t74 = t73 + splat64(1u64.wrapping_mul(8u64));
	let t75 = lda_u64(t74, live);
	let t76 = t75 + splat64((x2 as i64) as u64);
	sta_u64(t74, live, t76);
	res = 1i32 != 0;
	return res;
}

/// `ukl_word_at`.
#[inline]
pub(super) unsafe fn i810dc434f69899c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = x0 + x1;
	return res;
}

/// `own_same`.
pub(super) unsafe fn i81444174dc418634(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x4 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i860d51f7b15f5bed(l, lid0, t0, x0, x1, x2, t4);
		let t6 = x4 + splat64((x6 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i860d51f7b15f5bed(l, lid0, t0, x0, x1, x3, t7);
		let t9 = ne64(t5, t8);
		let t10 = t0 & t9;
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t0 & live;
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `consolidate_ranks_inner`.
pub(super) unsafe fn i815fc8e8750bdfb6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ia3e80698c8502d14(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iabc79fb61febd41e(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = t33 + splat64(20u64);
		let t35 = lda_u32(t34, live);
		let t36 = clt_r(x9, t35);
		let t37 = live & t36;
		if any(&t37) {
			ib3e1622282fc8001(l, lid0, t37, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t38 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = live & t39;
		if any(&t40) {
			let t41 = ix_on(t40, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t40, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = i4b04de308366e025(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t46 = i64061235876550ca(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t47 = iba247ead44889746(l, lid0, t40, t45.as_ptr() as *const u8, 0u32, t46, x9);
			let t48 = splat(4u32);
			let t49 = t48 * t47;
			let t50 = t44 + t49;
			let t51: R<2> = lo(t50);
			let t52 = t42 + cat_w(t51, Z2);
			sta_u32(t52, t40, x9);
		}
		let t53 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 184);
		let t56 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t57 = t55 * t56;
		let t58 = clt_r(x9, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = ix_on(t59, t14);
			let t61 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t60, 40);
			let t62 = ix_on(t59, t14);
			let t63 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t62, 40);
			let t64 = if095d4b4a46fb21a(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			let t65 = ibceab667c14e2703(l, lid0, t59, t31.as_ptr() as *const u8, 0u32, t64.as_ptr() as *const u8, 0u32);
			let t66 = ice2c6aa683adfae9(l, lid0, t59, t10.as_ptr() as *const u8, 0u32);
			let t67 = ix_on(t59, t14);
			let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
			let t69 = i85c279888c4e1613(l, lid0, t59, t17.as_ptr() as *const u8, 0u32);
			let t70 = t68 * t69;
			let t71 = i33dfc7045590d841(l, lid0, t59, t65.as_ptr() as *const u8, 0u32, t70, x9);
			let t72 = splat(4u32);
			let t73 = t72 * t71;
			let t74 = t63 + t73;
			let t75: R<2> = lo(t74);
			let t76 = t61 + cat_w(t75, Z2);
			sta_u32(t76, t59, x9);
		}
	}
}

/// `names_of`.
pub(super) unsafe fn i81816b1d63076b1b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	x2 = i3cf1675c2f2643a6(l, lid0, live, x0, x1);
	let t0 = ie3d34ad9004e7a4a(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t8 = iota(0u32);
	let t9 = words2(t8);
	stj_u8(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = live & !t12;
	let mut t14: R<2> = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = t13 & t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19 = i898261363f153483(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
	let t21 = words2(t8);
	stj_u8(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = if4d58f04a2202c0a(l, lid0, live, x0, x1, (x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
	let t23: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r])));
	let t24 = words2(t8);
	stj_u8(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i81d4b4ae07135b6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = iac9fa283c5a82b22(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `cand_id`.
pub(super) unsafe fn i82077a3a2d4258ca(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, mut x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [Z2; 5];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat(a2);
		let t4 = t3 + x2;
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = x2 - t5;
		x3 = splat(a3);
		let mut t6 = live;
		loop {
			let t7 = splat(a4);
			let t8 = cne_r(x3, t7);
			let t9 = splat(4294967295u32);
			let t10 = cne_r(x3, t9);
			let t11 = t8 & t10;
			t6 = t6 & t11;
			if !any(&t6) { break; }
			let t12 = splat64(arg0 as usize as u64);
			let t13 = i863d58e2cddbc513(l, lid0, t6, t12, x3);
			let t14 = iota(0u32);
			let t15 = ix_on(t6, t14);
			x4_16 = ld_u64((t13.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
			let t16 = addrs_w(x4_16, t6);
			let t17 = ix_on(t6, t14);
			x4_40 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
			x5 = ied1a1717c6a5b3c8(l, lid0, t6, x4_16);
			let t18 = i4a899bcd0288cc4e(l, lid0, t6, x4_16);
			x6 = t18 - x5;
			let t19 = clt_r(x2, x6);
			let t20 = t6 & t19;
			if any(&t20) {
				let t21 = x5 + x2;
				let t22 = splat(1u32);
				let t23 = i10bbd5460fca6469(l, lid0, t20, x4_16, t21, t22);
				x7 = lo(t23);
				let t24 = splat(a2);
				let t25 = clt_r(x7, t24);
				let mut t26 = Z2;
				let t27 = t20 & t25;
				let t28 = t20 & !t25;
				{
					t26 = bsl_r(t27, x7, t26);
				}
				{
					t26 = bsl_r(t28, t9, t26);
				}
				res = bsl_r(t20, t26, res);
				live = live & !t20;
			}
			let t29 = t6 & live;
			if any(&t29) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t30 = t6 & live;
			t6 = t6 & live;
		}
		if any(&live) {
			let t31 = splat(4294967295u32);
			res = bsl_r(live, t31, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_open_inner`.
pub(super) unsafe fn i82787f890ed0da44(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = ie013b1464237841f(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	i24c40516e951543a(l, lid0, t22.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = !t27;
	let mut t29: R<2> = t27;
	if any(&t28) {
		let t30 = ie237a1a96c1a4737(l, lid0, t28, t22.as_ptr() as *const u8, 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat64(arg0 as usize as u64);
		let t32 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i85bc70d2d1fc67db(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = i57cae44a7d4446b8(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = i85c279888c4e1613(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = t38 * t39;
		let t41 = iabc79fb61febd41e(l, lid0, live, t33, t35, t40);
		i1968e94feeefa134(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 2u32, arg5);
		let t42 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i64bbb9076a6f9d24(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			i21dcbf5c5cd9afd0(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `umax`.
pub(super) unsafe fn i82ac3939e193989a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = cgt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `clif_t_hop`.
pub(super) unsafe fn i82fb0a6a0a57f8c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = if09668606600aa7b(l, lid0, live, t3, t5);
	let t7 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t6, t7);
	return res;
}

/// `consolidate_sketch_inner`.
pub(super) unsafe fn i83b054d6218d85c9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = ie013b1464237841f(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t26, t27);
	i75b7de259bcf60c7(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn i83ca22b862da3da8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = i95d7b8db07c4bcf7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `intern_scan_inner`.
pub(super) unsafe fn i84b58917aea7cb52(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x42, mut x43, mut x45, mut x46, mut x47, mut x56, mut x57, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [Z2; 29];
	let [mut x17, mut x22, mut x23, mut x24, mut x25, mut x30, mut x39, mut x40, mut x41, mut x44, mut x51, mut x52, mut x53, mut x54, mut x55] = [Z4; 15];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = idec3918503443a98(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = if27bf974fa23f35c(l, lid0, splat(u32::MAX), t19);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t23 = addrs_w(x17, splat(u32::MAX));
	let t24 = iota(0u32);
	let t25 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	x18 = i0b3293532b113252(l, lid0, splat(u32::MAX), t25);
	let t26 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t24, 168);
	let t27 = splat(1u32);
	let t28 = x18 - t27;
	let t29 = ibef4860cc9073cb2(l, lid0, splat(u32::MAX), t26, t28);
	let t30 = i743a1e8653793b67(l, lid0, splat(u32::MAX), t29.as_ptr() as *const u8, 0u32);
	let t31 = i646115c296c02cf5(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, t29.as_ptr() as *const u8, 0u32, t30);
	let t32 = splat(4294967295u32);
	let t33 = ceq_r(t31, t32);
	let mut t34 = Z2;
	let t35 = !t33;
	{
		t34 = bsl_r(t33, x18, t34);
	}
	{
		t34 = bsl_r(t35, t0, t34);
	}
	x20 = t34;
	let t36 = splat(2u32);
	let t37 = x20 + t36;
	let t38 = ib4d4ea5f521330a7(l, lid0, splat(u32::MAX), x17);
	let t39 = t36 * t38;
	x21 = t37 + t39;
	x22 = i94742e32ad37e98d(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 0u32);
	x23 = i94742e32ad37e98d(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 16u32);
	x24 = i94742e32ad37e98d(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 24u32);
	let t40 = i94742e32ad37e98d(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32, 48u32);
	let t41 = t40 + splat64(1u64);
	let t42 = splat(4u32);
	let (mut t43xl, mut t43xh, mut t43yl, mut t43yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t43xl.as_mut_ptr().add(0), t41[0]); vst1q_u32(t43xh.as_mut_ptr().add(0), t41[2]); vst1q_u32(t43yl.as_mut_ptr().add(0), t42[0]); vst1q_u32(t43yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(4), t41[1]); vst1q_u32(t43xh.as_mut_ptr().add(4), t41[3]); vst1q_u32(t43yl.as_mut_ptr().add(4), t42[1]); vst1q_u32(t43yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t43xh[j] as u64) << 32 | t43xl[j] as u64) as u64).checked_div(((t43yh[j] as u64) << 32 | t43yl[j] as u64) as u64).unwrap_or(0) as u64; t43xl[j] = q as u32; t43xh[j] = (q >> 32) as u32; }
	let t44: R<2> = R([vld1q_u32(t43xl.as_ptr().add(0)), vld1q_u32(t43xl.as_ptr().add(4))]);
	let t45: R<2> = R([vld1q_u32(t43xh.as_ptr().add(0)), vld1q_u32(t43xh.as_ptr().add(4))]);
	let t46 = cat_w(t44, t45);
	x25 = t46 * splat64(3u64);
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x27);
		let t49 = clt_r(t48, x21);
		t47 = t47 & t49;
		if !any(&t47) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_28 = t32;
		let t50 = iota(x28);
		let t51 = clt_r(t50, x21);
		let t52 = t47 & t51;
		if any(&t52) {
			let t53: R<2> = R(core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168))));
			let t54: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168))));
			let t55 = cat_w(lo(t53), lo(t54));
			let t56 = splat64((t16.as_ptr() as *const u8) as usize as u64) + t55;
			let t57 = cat_w(lo(t56), hi(t56));
			let t58 = ia759d6444a574a24(l, lid0, t52, t57, x17, x20, t50);
			let t59 = ix_on(t52, t24);
			let t60 = ld_u32((t58.as_ptr() as *const u8) as *const u8, t59, 32);
			x29_0 = bsl_r(t52, t60, x29_0);
			let t61 = ix_on(t52, t24);
			let t62 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 32);
			x29_4 = bsl_r(t52, t62, x29_4);
			let t63 = ix_on(t52, t24);
			let t64 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(8) as *const u8, t63, 32);
			x29_8 = bsl_r(t52, t64, x29_8);
			let t65 = ix_on(t52, t24);
			let t66 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(12) as *const u8, t65, 32);
			x29_12 = bsl_r(t52, t66, x29_12);
			let t67 = ix_on(t52, t24);
			let t68 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(16) as *const u8, t67, 32);
			x29_16 = bsl_r(t52, t68, x29_16);
			let t69 = ix_on(t52, t24);
			let t70 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(20) as *const u8, t69, 32);
			x29_20 = bsl_r(t52, t70, x29_20);
			let t71 = ix_on(t52, t24);
			let t72 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(24) as *const u8, t71, 32);
			let t73 = tst_r(t72, t72);
			x29_24 = bsl_r(t52, t73, x29_24);
			let t74 = ix_on(t52, t24);
			let t75 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(25) as *const u8, t74, 32);
			let t76 = tst_r(t75, t75);
			x29_25 = bsl_r(t52, t76, x29_25);
			let t77 = ix_on(t52, t24);
			let t78 = ld_u16((t58.as_ptr() as *const u8).wrapping_add(26) as *const u8, t77, 32);
			x29_26 = bsl_r(t52, t78, x29_26);
			let t79 = ix_on(t52, t24);
			let t80 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(28) as *const u8, t79, 32);
			x29_28 = bsl_r(t52, t80, x29_28);
		}
		let mut t81 = Z4;
		let t82 = t47 & x29_24;
		let t83 = t47 & !x29_24;
		if any(&t82) {
			let mut t84 = [[0u8; 32]; 8];
			let t85 = words2(x29_0);
			let t86 = words2(x29_4);
			let t87 = words2(x29_8);
			let t88 = words2(x29_12);
			let t89 = words2(x29_16);
			let t90 = words2(x29_20);
			let t91 = words2(x29_24);
			let t92 = words2(x29_25);
			let t93 = words2(x29_26);
			let t94 = words2(x29_28);
			for j in 0..8 { (t84[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t85[j]); (t84[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t86[j]); (t84[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t87[j]); (t84[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t88[j]); (t84[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t89[j]); (t84[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t90[j]); (t84[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t91[j] != 0); (t84[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t92[j] != 0); (t84[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t93[j] as u16); (t84[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
			let t95: R<4>;
			let t96 = bits(&t82);
			if t96.count_ones() <= 2 {
				let mut t97 = [0u32; 16];
				let mut t98 = t96;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99: *const u8 = ((t84.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t100 = i03388faa8848b682(l, lid0, splat(u32::MAX), t99);
					t97[j] = vgetq_lane_u32::<0>(t100[0]);
					t97[8 + j] = vgetq_lane_u32::<0>(t100[2]);
				}
				t95 = regs4(t97);
			} else {
				t95 = iff7a477f82953ede(l, lid0, t82, t84.as_ptr() as *const u8, 0u32);
			}
			t81 = bsl_w(t82, t95, t81);
		}
		{
			let t101 = splat64(0u64);
			t81 = bsl_w(t83, t101, t81);
		}
		x30 = t81;
		let mut t102 = Z2;
		let t103 = t47 & x29_24;
		let t104 = t47 & !x29_24;
		if any(&t103) {
			let mut t105 = [[0u8; 32]; 8];
			let t106 = words2(x29_0);
			let t107 = words2(x29_4);
			let t108 = words2(x29_8);
			let t109 = words2(x29_12);
			let t110 = words2(x29_16);
			let t111 = words2(x29_20);
			let t112 = words2(x29_24);
			let t113 = words2(x29_25);
			let t114 = words2(x29_26);
			let t115 = words2(x29_28);
			for j in 0..8 { (t105[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t106[j]); (t105[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t107[j]); (t105[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t108[j]); (t105[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t109[j]); (t105[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t110[j]); (t105[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t111[j]); (t105[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t112[j] != 0); (t105[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t113[j] != 0); (t105[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t114[j] as u16); (t105[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t115[j]); }
			let t116: R<2>;
			let t117 = bits(&t103);
			if t117.count_ones() <= 2 {
				let t118 = words4(x30);
				let mut t119 = [0u32; 8];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t122: *const u8 = ((t105.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t123 = splat64((t118[8 + j] as u64) << 32 | t118[j] as u64);
					let t124 = i65d5e759a626dd35(l, lid0, splat(u32::MAX), t121, t122, t123);
					t119[j] = vgetq_lane_u32::<0>(t124[0]);
				}
				t116 = regs2(t119);
			} else {
				t116 = i47225e37c1fea961(l, lid0, t103, t20.as_ptr() as *const u8, 0u32, t105.as_ptr() as *const u8, 0u32, x30);
			}
			t102 = bsl_r(t103, t116, t102);
		}
		{
			t102 = bsl_r(t104, t32, t102);
		}
		x31 = t102;
		let t125 = x29_24 & x29_25;
		let t126 = ceq_r(x31, t32);
		x32 = t125 & t126;
		let mut t127 = Z2;
		let t128 = t47 & x32;
		let t129 = t47 & !x32;
		{
			t127 = bsl_r(t128, t50, t127);
		}
		{
			t127 = bsl_r(t129, t32, t127);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t130 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t131 = 2u32 as usize;
			stj_u32(t47, t127, |j| t130.add(j * t131) as *mut u8);
		} else {
			let t132: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t133 = words2(t132);
			stj_u32(t47, t127, |j| (arg8_x7 as *mut u32).add(t133[j] as usize) as *mut u8);
		}
		let t134: R<2> = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t135 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t136 = 2u32 as usize;
			stj_u32(t47, t134, |j| t135.add(j * t136) as *mut u8);
		} else {
			let t137: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t138 = words2(t137);
			stj_u32(t47, t134, |j| (arg8_x7 as *mut u32).add(t138[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t47);
		x33 = t32;
		x34 = 0u32;
		let mut t139 = t47;
		loop {
			let t140 = iota(x9);
			let t141 = splat(x34);
			let t142 = cgt_r(t140, t141);
			let t143 = x32 & t142;
			let t144 = ceq_r(x33, t32);
			let t145 = t143 & t144;
			t139 = t139 & t145;
			if !any(&t139) { break; }
			let mut t146 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t147: R<2> = lo(x30);
				let t148 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x34).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t146 = ceq_r(t148, t147);
			}
			let t149 = t139 & t146;
			let mut t150: R<2> = t146;
			if any(&t149) {
				let t151: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t152: R<2> = R(core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168))));
				let t153: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168))));
				let t154 = cat_w(lo(t152), lo(t153));
				let t155 = splat64((t16.as_ptr() as *const u8) as usize as u64) + t154;
				let t156 = cat_w(lo(t155), hi(t155));
				let t157 = splat(t151);
				let t158 = ia759d6444a574a24(l, lid0, t149, t156, x17, x20, t157);
				let mut t159 = [[0u8; 32]; 8];
				let t160 = words2(x29_0);
				let t161 = words2(x29_4);
				let t162 = words2(x29_8);
				let t163 = words2(x29_12);
				let t164 = words2(x29_16);
				let t165 = words2(x29_20);
				let t166 = words2(x29_24);
				let t167 = words2(x29_25);
				let t168 = words2(x29_26);
				let t169 = words2(x29_28);
				for j in 0..8 { (t159[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t160[j]); (t159[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t161[j]); (t159[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t162[j]); (t159[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t163[j]); (t159[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t164[j]); (t159[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t165[j]); (t159[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t166[j] != 0); (t159[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t167[j] != 0); (t159[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t168[j] as u16); (t159[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t169[j]); }
				let t170 = ibb58e5c31905d262(l, lid0, t149, t158.as_ptr() as *const u8, 0u32, t159.as_ptr() as *const u8, 0u32);
				t150 = bsl_r(t149, t170, t150);
			}
			let t171 = t139 & t150;
			{
				let t172 = splat(x34);
				x33 = bsl_r(t171, t172, x33);
			}
			let t173 = t139 & live;
			let t174 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		let t175 = ceq_r(x33, t32);
		x35 = x32 & t175;
		let mut t176 = Z2;
		let t177 = t47 & x35;
		let t178 = t47 & !x35;
		if any(&t177) {
			let mut t179 = [[0u8; 32]; 8];
			let t180 = words2(x29_0);
			let t181 = words2(x29_4);
			let t182 = words2(x29_8);
			let t183 = words2(x29_12);
			let t184 = words2(x29_16);
			let t185 = words2(x29_20);
			let t186 = words2(x29_24);
			let t187 = words2(x29_25);
			let t188 = words2(x29_26);
			let t189 = words2(x29_28);
			for j in 0..8 { (t179[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t180[j]); (t179[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t181[j]); (t179[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t182[j]); (t179[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t183[j]); (t179[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t184[j]); (t179[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t185[j]); (t179[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t186[j] != 0); (t179[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t187[j] != 0); (t179[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t188[j] as u16); (t179[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
			let t190: R<2>;
			let t191 = bits(&t177);
			if t191.count_ones() <= 2 {
				let mut t192 = [0u32; 8];
				let mut t193 = t191;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					let t194: *const u8 = ((t179.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t195 = i9b1778253d5b0ceb(l, lid0, splat(u32::MAX), t194);
					t192[j] = vgetq_lane_u32::<0>(t195[0]);
				}
				t190 = regs2(t192);
			} else {
				t190 = i5ec6a3c79a037ebd(l, lid0, t177, t179.as_ptr() as *const u8, 0u32);
			}
			t176 = bsl_r(t177, t190, t176);
		}
		{
			t176 = bsl_r(t178, t0, t176);
		}
		x36 = t176;
		let mut t196 = Z2;
		let t197 = t47 & x35;
		let t198 = t47 & !x35;
		{
			t196 = bsl_r(t197, t27, t196);
		}
		{
			t196 = bsl_r(t198, t0, t196);
		}
		let t199 = i0f499d605d2cc203(l, lid0, t47, t196, x9, x10, arg8);
		let t200 = ix_on(t47, t24);
		x37_0 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
		let t201 = i0f499d605d2cc203(l, lid0, t47, x36, x9, x10, arg8);
		let t202 = ix_on(t47, t24);
		x38_0 = ld_u32((t201.as_ptr() as *const u8) as *const u8, t202, 8);
		x39 = i94742e32ad37e98d(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 32u32);
		x40 = i94742e32ad37e98d(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 40u32);
		x41 = i94742e32ad37e98d(l, lid0, t47, t20.as_ptr() as *const u8, 0u32, 56u32);
		let t203: R<2> = lo(x37_0);
		let t204 = x39 + cat_w(t203, Z2);
		let t205 = lt64(t204, x23);
		let t206 = x35 & t205;
		let t207: R<2> = lo(x38_0);
		let t208 = x40 + cat_w(t207, Z2);
		let t209: R<2> = lo(x36);
		let t210 = t208 + cat_w(t209, Z2);
		let t211 = ge64(x24, t210);
		let t212 = t206 & t211;
		let t213: R<2> = lo(x37_0);
		let t214 = x41 + cat_w(t213, Z2);
		let t215 = lt64(t214, x25);
		x42 = t212 & t215;
		x43 = t32;
		let t216 = t47 & x42;
		if any(&t216) {
			let t217 = if0f44f51c8598e87(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 88u32, 1u32);
			let t218 = t217 + x40;
			let t219: R<2> = lo(x38_0);
			x44 = t218 + cat_w(t219, Z2);
			x45 = x29_8;
			let mut t220 = t216;
			loop {
				let mut t221 = [[0u8; 32]; 8];
				let t222 = words2(x29_0);
				let t223 = words2(x29_4);
				let t224 = words2(x29_8);
				let t225 = words2(x29_12);
				let t226 = words2(x29_16);
				let t227 = words2(x29_20);
				let t228 = words2(x29_24);
				let t229 = words2(x29_25);
				let t230 = words2(x29_26);
				let t231 = words2(x29_28);
				for j in 0..8 { (t221[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t222[j]); (t221[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t223[j]); (t221[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t224[j]); (t221[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t225[j]); (t221[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t226[j]); (t221[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t227[j]); (t221[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t228[j] != 0); (t221[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t229[j] != 0); (t221[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t230[j] as u16); (t221[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t231[j]); }
				let t232 = t221.as_ptr() as *const u8;
				let t233 = i1a4b3ee8b4ce57d1(l, lid0, t220, t232, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t220, t233, x47);
				let t234 = cne_r(t233, t0);
				let t235 = cne_r(x47, t32);
				let t236 = t234 & t235;
				t220 = t220 & t236;
				if !any(&t220) { break; }
				x48 = 0u32;
				let mut t237 = t220;
				loop {
					let t238 = splat(x48);
					let t239 = clt_r(t238, x47);
					t237 = t237 & t239;
					if !any(&t237) { break; }
					let t240: R<2> = R(core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x48) & 31) as i32)))));
					let t241: R<2> = R(core::array::from_fn(|r| vandq_u32(t240[r], vdupq_n_u32(255))));
					let t242 = ix_on(t237, t24);
					let t243 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t242, 16);
					let t244 = x44 + splat64(1u64);
					let t245 = x44;
					x44 = bsl_w(t237, t244, x44);
					let t246 = t243 + t245;
					sta_u8(t246, t237, t241);
					let t247 = t237 & live;
					let t248 = x48;
					x48 = x48.wrapping_add(1u32);
				}
			}
			let t249: R<2> = lo(x38_0);
			let t250 = x40 + cat_w(t249, Z2);
			let t251: R<2> = lo(x36);
			let t252 = t250 + cat_w(t251, Z2);
			let t253 = ix_on(t216, t24);
			let t254 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t253, 16);
			let t255 = if0f44f51c8598e87(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 64u32, 8u32);
			let t256: R<2> = lo(x37_0);
			let t257 = x39 + cat_w(t256, Z2);
			let t258 = splat64(8u64) * t257;
			let t259 = t255 + t258;
			let t260 = t254 + t259;
			sta_u64(t260, t216, t252);
			let t261 = ix_on(t216, t24);
			let t262 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t261, 16);
			let t263 = if0f44f51c8598e87(l, lid0, t216, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
			let t264: R<2> = lo(x37_0);
			let t265 = x39 + cat_w(t264, Z2);
			let t266 = splat64(8u64) * t265;
			let t267 = t263 + t266;
			let t268 = t262 + t267;
			sta_u64(t268, t216, x30);
			let t269 = x22 + x39;
			let t270: R<2> = lo(x37_0);
			let t271 = t269 + cat_w(t270, Z2);
			let t272: R<2> = lo(t271);
			x43 = bsl_r(t216, t272, x43);
		}
		let t273 = (x26 as *mut u32).add(x9 as usize);
		if all(&t47) {
			vst1q_u32(t273.add(0), x43[0]);
			vst1q_u32(t273.add(4), x43[1]);
		} else {
			stj_u32(t47, x43, |j| t273.add(j) as *mut u8);
		}
		let mut t274 = Z2;
		let t275 = t47 & x42;
		let t276 = t47 & !x42;
		{
			t274 = bsl_r(t275, t27, t274);
		}
		{
			t274 = bsl_r(t276, t0, t274);
		}
		x49 = i095ce40603a4dd25(l, lid0, t47, t274, x9, x10, arg8);
		let mut t277 = Z2;
		let t278 = t47 & x42;
		let t279 = t47 & !x42;
		{
			t277 = bsl_r(t278, x36, t277);
		}
		{
			t277 = bsl_r(t279, t0, t277);
		}
		x50 = i095ce40603a4dd25(l, lid0, t47, t277, x9, x10, arg8);
		i33c4e8cd5e2c45f5(l, lid0, t47);
		let t280 = iota(x9);
		let t281 = ceq_r(t280, t0);
		let t282 = splat(if x49 > 0u32 { u32::MAX } else { 0 });
		let t283 = t281 & t282;
		let t284 = t47 & t283;
		if any(&t284) {
			x51 = if0f44f51c8598e87(l, lid0, t284, t20.as_ptr() as *const u8, 0u32, 80u32, 8u32);
			x52 = i94742e32ad37e98d(l, lid0, t284, t20.as_ptr() as *const u8, 0u32, 48u32);
			x53 = x39;
			let mut t285 = t284;
			loop {
				let t286 = x39 + splat64(x49 as u64);
				let t287 = lt64(x53, t286);
				t285 = t285 & t287;
				if !any(&t285) { break; }
				let t288 = ix_on(t285, t24);
				let t289 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t288, 16);
				let t290 = if0f44f51c8598e87(l, lid0, t285, t20.as_ptr() as *const u8, 0u32, 72u32, 8u32);
				let t291 = splat64(8u64) * x53;
				let t292 = t290 + t291;
				let t293 = t289 + t292;
				x54 = lda_u64(t293, t285);
				x55 = x54 & x52;
				loop {
					let t294 = ix_on(t285, t24);
					let t295 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t294, 16);
					let t296 = splat64(8u64) * x55;
					let t297 = x51 + t296;
					let t298 = t295 + t297;
					let t299 = lda_u64(t298, t285);
					let t300 = ne64(t299, splat64(0u64));
					let t301 = t300 & t285;
					if !any(&t301) { break; }
					let t302 = x55 + splat64(1u64);
					x55 = t302 & x52;
				}
				let t303 = x54 & splat64(18446744069414584320u64);
				let t304 = x22 + x53;
				let t305 = t304 + splat64(1u64);
				let t306 = t303 | t305;
				let t307 = ix_on(t285, t24);
				let t308 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t307, 16);
				let t309 = splat64(8u64) * x55;
				let t310 = x51 + t309;
				let t311 = t308 + t310;
				sta_u64(t311, t285, t306);
				let t312 = t285 & live;
				let t313 = x53 + splat64(1u64);
				let t314 = x53;
				x53 = bsl_w(t312, t313, x53);
			}
			let t315 = x41 + splat64(x49 as u64);
			let t316 = ix_on(t284, t24);
			let t317 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t316, 16);
			let t318 = ix_on(t284, t24);
			let t319 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t318, 16);
			let t320 = t319 + splat64(56u64);
			let t321 = t317 + t320;
			sta_u64(t321, t284, t315);
			let t322 = x40 + splat64(x50 as u64);
			let t323 = ix_on(t284, t24);
			let t324 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t323, 16);
			let t325 = ix_on(t284, t24);
			let t326 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t325, 16);
			let t327 = t326 + splat64(40u64);
			let t328 = t324 + t327;
			sta_u64(t328, t284, t322);
			let t329 = x39 + splat64(x49 as u64);
			let t330 = ix_on(t284, t24);
			let t331 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t330, 16);
			let t332 = ix_on(t284, t24);
			let t333 = ld_u64((t20.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t332, 16);
			let t334 = t333 + splat64(32u64);
			let t335 = t331 + t334;
			sta_u64(t335, t284, t329);
		}
		i33c4e8cd5e2c45f5(l, lid0, t47);
		let t336 = cne_r(x29_28, t32);
		let t337 = x29_24 & t336;
		let t338 = t47 & t337;
		if any(&t338) {
			x56 = x31;
			let t339 = !x29_25;
			let t340 = ceq_r(x31, t32);
			let t341 = t339 & t340;
			let t342 = t338 & t341;
			if any(&t342) {
				let mut t343 = [[0u8; 32]; 8];
				let t344 = words2(x29_0);
				let t345 = words2(x29_4);
				let t346 = words2(x29_8);
				let t347 = words2(x29_12);
				let t348 = words2(x29_16);
				let t349 = words2(x29_20);
				let t350 = words2(x29_24);
				let t351 = words2(x29_25);
				let t352 = words2(x29_26);
				let t353 = words2(x29_28);
				for j in 0..8 { (t343[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t344[j]); (t343[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t345[j]); (t343[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t346[j]); (t343[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t347[j]); (t343[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t348[j]); (t343[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t349[j]); (t343[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t350[j] != 0); (t343[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t351[j] != 0); (t343[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t352[j] as u16); (t343[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t353[j]); }
				x57 = i47225e37c1fea961(l, lid0, t342, t20.as_ptr() as *const u8, 0u32, t343.as_ptr() as *const u8, 0u32, x30);
				let t354 = cne_r(x57, t32);
				let t355 = x22 + x39;
				let t356: R<2> = lo(x37_0);
				let t357 = t355 + cat_w(t356, Z2);
				let t358: R<2> = lo(x57);
				let t359 = lt64(cat_w(t358, Z2), t357);
				let t360 = t354 & t359;
				let mut t361 = Z2;
				let t362 = t342 & t360;
				let t363 = t342 & !t360;
				{
					t361 = bsl_r(t362, x57, t361);
				}
				{
					t361 = bsl_r(t363, t0, t361);
				}
				x56 = bsl_r(t342, t361, x56);
			}
			let t364 = t338 & !t341;
			if any(&t364) {
				let t365 = t364 & x35;
				{
					x56 = bsl_r(t365, x43, x56);
				}
				let t366 = t364 & !x35;
				if any(&t366) {
					let t367 = t366 & x32;
					if any(&t367) {
						let t368 = ix_on(t367, x33);
						let t369 = x26 as *const u32;
						let mut t370 = Z2;
						let t371 = words2(t368);
						t370 = ldj_u32(|j| t369.add(t371[j] as usize) as *const u8);
						x56 = bsl_r(t367, t370, x56);
					}
				}
			}
			let t372: R<2> = lo(x29_28);
			let t373 = x17 + cat_w(t372, Z2);
			sta_u32(t373, t338, x56);
		}
		i07563fa947a53de0(l, lid0, t47);
		let t374 = t47 & live;
		x27 = x27.wrapping_add(x10);
	}
}

/// `text_it`.
pub(super) unsafe fn i84e508317d5a7390(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn i85bc70d2d1fc67db(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ia1d78e6de763232e(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `n_add`.
pub(super) unsafe fn i85c279888c4e1613(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `sk_page_at`.
pub(super) unsafe fn i85ebb0e55aac623d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	x2 = x1 - t1;
	let t2 = x0 + splat64(24u64);
	let t3 = lda_u64(t2, live);
	let t4 = ge64s(x1, t3);
	let t5 = ge64s(x2, splat64(0i64 as u64));
	let t6 = t4 & t5;
	let t7 = lt64s(x2, splat64(4096i64 as u64));
	let t8 = t6 & t7;
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12: R<2> = lo(x2);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = splat(4294967295u32);
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i85ef11236ad2a918(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: &mut [R<4>; 4], x3b: *const u8, x3i: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i0e83d87207e7c1ea(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = t8 & t10;
		if !any(&t8) { break; }
		let mut t11 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14 = splat64(arg0 as usize as u64);
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i0c5bef5d659de285(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = t12 & live;
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = !x6;
		let t23 = t8 & t22;
		if any(&t23) {
			t11 = t11 | t23;
		}
		let t24: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r])));
		if any(&t24) {
			let t25 = splat64(arg0 as usize as u64);
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i0c5bef5d659de285(l, lid0, t24, t25, t26, x5, t27);
			let t29: R<2> = lo(t28);
			let t30 = iota(x3i);
			let t31 = words2(t30);
			stj_u32(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64(arg0 as usize as u64);
			let t33 = splat(x1);
			let t34 = splat(5u32);
			let t35 = i0c5bef5d659de285(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words2(t30);
			stj_u64(t24, t35, |j| (x3b.wrapping_add(8u64 as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64(arg0 as usize as u64);
			let t38 = splat(x1);
			let t39 = splat(6u32);
			let t40 = i0c5bef5d659de285(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words2(t30);
			stj_u64(t24, t40, |j| (x3b.wrapping_add(16u64 as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = live & !t24;
		}
		let t43 = t8 & live;
		let t44: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
		let t45: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t46;
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = i0e83d87207e7c1ea(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = t8 & live;
	}
	if any(&live) {
		let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i860d51f7b15f5bed(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z2);
	res = i735ffd71a8536684(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i863d58e2cddbc513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z2; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	x2 = i85bc70d2d1fc67db(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = ied1a1717c6a5b3c8(l, lid0, live, x3_0);
	x3_36 = i4a899bcd0288cc4e(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = t15 & t16;
	let t18 = Z2;
	let t19 = cne_r(t17, t18);
	let mut t20 = Z2;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i2f5f39f1efc582e8(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 8];
	let t38 = words4(x3_0);
	let t39 = words4(x3_8);
	let t40 = words4(x3_16);
	let t41 = words4(x3_24);
	let t42 = words2(x3_32);
	let t43 = words2(x3_36);
	let t44 = words2(x3_40);
	let t45 = words2(x3_44);
	let t46 = words2(x3_48);
	let t47 = words4(x3_56);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i86b8ac80dceb2f6e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i5cbfd4dd5ab2cbab(l, lid0, live, x0, x1, x2);
	let t0 = ia6e1bb3bf0e60c4e(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `ord_passes`.
pub(super) unsafe fn i8704a1b264fb0c73(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut x2: u64 = 0;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	x1 = Z2;
	x2 = 64u64;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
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
		let t7: R<2> = lo(x0);
		let t8 = lt64(splat64(x2), cat_w(t7, Z2));
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = x1 - t0;
		let t10 = t0 & live;
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i8770a32d51f0f9df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i8fdee2341814ff6e(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = ie0c6a0de968867c7(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn i880265c9929fb93b(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3d1da6b21d3d2044(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `cache_commit_commit_items_inner`.
pub(super) unsafe fn i8825caac3d2ed633(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					t6 = i66b001245f125e5d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_leaf`.
pub(super) unsafe fn i898261363f153483(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ifd904db136616135(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = x0 + splat64(8u64);
		let t5 = lda_u64(t4, t2);
		let t6 = x0 + splat64(32u64);
		let t7 = i4f27b34ba10b95d3(l, lid0, t2, t5, t6, x1);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `layer_part`.
pub(super) unsafe fn i89904d1d2b8365c3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 64);
	x2 = ied1a1717c6a5b3c8(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 64);
	x3 = i4a899bcd0288cc4e(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = Z2;
		let t11 = i10bbd5460fca6469(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = t5 & t12;
		{
			let t14 = splat(1u32);
			let t15 = x5 + t14;
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = t5 & !t12;
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = live & t17;
	let mut t19: R<2> = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 64);
		let t22 = Z2;
		let t23 = i10bbd5460fca6469(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = Z2;
	let t26 = live & t19;
	let t27 = live & !t19;
	{
		t25 = bsl_r(t26, x2, t25);
	}
	{
		let t28 = splat(4294967295u32);
		t25 = bsl_r(t27, t28, t25);
	}
	res = t25;
	return res;
}

/// `consolidate_segments_items_n`.
pub(super) unsafe fn i8a25f70f94ec4034(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	res = x6_36;
	return res;
}

/// `merge_segments_items_inner`.
pub(super) unsafe fn i8ad85a3dcf39cec3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = id46954d82b9ba446(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_string`.
pub(super) unsafe fn i8bf1b7ddf9acd3a8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iebcc70526bc6c21e(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i3cf1675c2f2643a6(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		let t31 = iota(x2i);
		let t32 = words2(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words2(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words2(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words2(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(x4_17 as u32);
		let t38 = words2(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words2(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words2(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 8];
		let t44 = words4(x4_0);
		let t45 = words2(x4_8);
		let t46 = words2(x4_12);
		for j in 0..8 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = i6ca2d50e1632541e(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `layer_part_of`.
pub(super) unsafe fn i8c2515eee98860c1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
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
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = i0caef8937fbe1bc5(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

