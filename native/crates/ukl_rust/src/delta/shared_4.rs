//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `semi_change_header_inner`.
pub(super) unsafe fn i148d731f91f8796d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(344usize) as *mut u32).write_unaligned(1u32);
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(392usize) as *mut u32).write_unaligned(0u32);
			let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t34 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t38 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t40 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t44 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t44.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t48 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t47, (t48.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wv_held_before`.
#[inline]
pub(super) unsafe fn i148f3f6f9b9f2cf3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	res = ic5fdeef9682d8e22(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i149db4536e109112(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `ix_rank`.
pub(super) unsafe fn i14b5bebec700f947(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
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
			let t14 = ief548923cab9670d(l, lid0, t12, x0b, x0i, x6, t0);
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

/// `ch_pv_waits_at`.
pub(super) unsafe fn i14ce50b5449b24fb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<4>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut x11 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x7 = ibf5c35ea65c5f29a(l, lid0, live, x0, t0, x2b, x2i, x3);
	let t1 = splat64(x1 as usize as u64);
	let t2 = i298280097249a5bc(l, lid0, live, x0, t1, x2b, x2i, x7);
	let t3 = !t2;
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = splat64(x1 as usize as u64);
		x8 = ia9a266d3c9bdcd5d(l, lid0, live, x0, t6, x2b, x2i, x7);
		x9 = 0u32;
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words2(x8);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t9[j], 12u32);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			let t13 = splat64(x1 as usize as u64);
			t7 = i1d6107b802806e0e(l, lid0, live, t13, x8, 12u32);
		}
		x10 = t7;
		let mut t14 = live;
		loop {
			let t15 = splat(x9);
			let t16 = clt_r(t15, x10);
			t14 = t14 & t16;
			if !any(&t14) { break; }
			let mut t17 = Z2;
			let t18: R<4>;
			let t19 = bits(&t14);
			if t19.count_ones() <= 2 {
				let t20 = words2(x8);
				let mut t21 = [0u32; 16];
				let mut t22 = t19;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t20[j], x9);
					let t24: u64 = t23 as u64;
					t21[j] = t24 as u32;
					t21[8 + j] = (t24 >> 32) as u32;
				}
				t18 = regs4(t21);
			} else {
				let t25 = splat64(x1 as usize as u64);
				let t26 = splat(x9);
				t18 = i500d08dd0fe91648(l, lid0, t14, t25, x8, t26);
			}
			x11 = t18;
			let t27: R<2>;
			let t28 = bits(&t14);
			if t28.count_ones() <= 2 {
				let t29 = words2(x5);
				let t30 = words2(x6);
				let t31 = words4(x11);
				let mut t32 = [0u32; 8];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t29[j], t30[j], ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
					t32[j] = t34;
				}
				t27 = regs2(t32);
			} else {
				t27 = i54bcb1da4862f156(l, lid0, t14, x1, x5, x6, x11);
			}
			let t35 = splat(4294967295u32);
			let t36 = cne_r(t27, t35);
			let t37 = t14 & t36;
			if any(&t37) {
				t17 = t17 | t37;
			}
			let t38: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t14[r], live[r]), t17[r])));
			if any(&t38) {
				x12 = 0u32;
				let mut t39 = t38;
				loop {
					let t40 = iota(x2i);
					let t41 = ix_on(t39, t40);
					let t42 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t41, 56);
					let t43 = splat(x12);
					let t44 = clt_r(t43, t42);
					t39 = t39 & t44;
					if !any(&t39) { break; }
					let t45 = splat(x12);
					let t46 = cne_r(t45, x3);
					let t47 = shr64(x4, (x12 as u64) as u32);
					let t48 = splat(1u32);
					let t49 = lo(t47) & t48;
					let t50 = eq64(cat_w(t49, Z2), splat64(0u64));
					let t51 = t46 & t50;
					let t52 = t39 & t51;
					let mut t53: R<2> = t51;
					if any(&t52) {
						let t54 = splat64(x1 as usize as u64);
						let t55 = splat(x12);
						let t56 = ibf5c35ea65c5f29a(l, lid0, t52, x0, t54, x2b, x2i, t55);
						let t57 = splat64(x1 as usize as u64);
						let t58 = if78d297236e2de4e(l, lid0, t52, x0, t57, x2b, x2i, t56, x11);
						t53 = bsl_r(t52, t58, t53);
					}
					let t59 = t39 & t53;
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t59, t60, res);
						live = live & !t59;
					}
					let t61 = t39 & live;
					let t62 = x12;
					x12 = x12.wrapping_add(1u32);
					t39 = t39 & live;
				}
			}
			let t63 = t14 & live;
			let t64 = x9;
			x9 = x9.wrapping_add(1u32);
			t14 = t14 & live;
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t65, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_scans`.
pub(super) unsafe fn i14e1b1f88298d9e3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 != 1u32;
	if t0 {
		t0 = x2 != 2u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		let t2 = ifb066e14d7cc12e7(l, lid0, live, x0, x1);
		t1 = t2 != 255u32;
	}
	let mut t3: bool = t1;
	if !t3 {
		let t4 = i0f1bf1c1546fc93c(l, lid0, live, x0, x1);
		t3 = t4 == 2u32;
	}
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	x3 = 0u32;
	x4 = i39bde8eeb991a296(l, lid0, live, x0, x1);
	't5: loop {
		if !(x3 < x4) { break; }
		let t6 = i810d499c41928af9(l, lid0, live, x1, x3);
		x5 = (x0.wrapping_add((t6 as u64) as usize) as *const u32).read_unaligned();
		let mut t7: bool = x5 == 2u32;
		if !t7 {
			t7 = x5 == 4u32;
		}
		let mut t8: bool = t7;
		if !t8 {
			t8 = x5 == 5u32;
		}
		if t8 {
			res = 0i32 != 0;
			return res;
		}
		let t9 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `po_waits`.
pub(super) unsafe fn i14ec30f4915d45be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	x4 = i9e51a5d49d9a1b7e(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, x2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i3b7461edbf4ad537(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x4);
	let t6 = !t5;
	let t7 = live & t6;
	{
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9 = ix_on(live, t0);
		let t10 = ld_u64(x1b as *const u8, t9, 128);
		x5 = i26eca7c2ab70914b(l, lid0, live, x0, t10, x1b.wrapping_add(72u64 as usize), x1i, x4);
		x6 = 0u32;
		let t11 = ix_on(live, t0);
		let t12 = ld_u64(x1b as *const u8, t11, 128);
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = words4(t12);
			let t16 = words2(x5);
			let mut t17 = [0u32; 8];
			let mut t18 = t14;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, t16[j], 12u32);
				t17[j] = t19;
			}
			t13 = regs2(t17);
		} else {
			t13 = i1d6107b802806e0e(l, lid0, live, t12, x5, 12u32);
		}
		x7 = t13;
		let mut t20 = live;
		loop {
			let t21 = splat(x6);
			let t22 = clt_r(t21, x7);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let mut t23 = Z2;
			let t24 = ix_on(t20, t0);
			let t25 = ld_u64(x1b as *const u8, t24, 128);
			let t26: R<4>;
			let t27 = bits(&t20);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x5);
				let mut t30 = [0u32; 16];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], x6);
					let t33: u64 = t32 as u64;
					t30[j] = t33 as u32;
					t30[8 + j] = (t33 >> 32) as u32;
				}
				t26 = regs4(t30);
			} else {
				let t34 = splat(x6);
				t26 = i500d08dd0fe91648(l, lid0, t20, t25, x5, t34);
			}
			x8 = t26;
			let t35 = i3a87ef452a22b6be(l, lid0, t20, x0, x1b, x1i, x8, x3);
			let t36 = t20 & t35;
			if any(&t36) {
				t23 = t23 | t36;
			}
			let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t23[r])));
			if any(&t37) {
				x9 = 0u32;
				let mut t38 = t37;
				loop {
					let t39 = ix_on(t38, t0);
					let t40 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t39, 128);
					let t41 = splat(x9);
					let t42 = clt_r(t41, t40);
					t38 = t38 & t42;
					if !any(&t38) { break; }
					let t43 = splat(x9);
					let t44 = cne_r(t43, x2);
					let t45 = shr64(x3, (x9 as u64) as u32);
					let t46 = splat(1u32);
					let t47 = lo(t45) & t46;
					let t48 = eq64(cat_w(t47, Z2), splat64(0u64));
					let t49 = t44 & t48;
					let t50 = t38 & t49;
					let mut t51: R<2> = t49;
					if any(&t50) {
						let t52 = ix_on(t50, t0);
						let t53 = ld_u64(x1b as *const u8, t52, 128);
						let t54 = ix_on(t50, t0);
						let t55 = ld_u64(x1b as *const u8, t54, 128);
						let t56 = splat(x9);
						let t57 = i9e51a5d49d9a1b7e(l, lid0, t50, x0, t55, x1b.wrapping_add(72u64 as usize), x1i, t56);
						let t58 = ib357e773596a2ea0(l, lid0, t50, x0, t53, x1b.wrapping_add(72u64 as usize), x1i, t57, x8);
						t51 = bsl_r(t50, t58, t51);
					}
					let t59 = t38 & t51;
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t59, t60, res);
						live = live & !t59;
					}
					let t61 = t38 & live;
					let t62 = x9;
					x9 = x9.wrapping_add(1u32);
					t38 = t38 & live;
				}
			}
			let t63 = t20 & live;
			let t64 = x6;
			x6 = x6.wrapping_add(1u32);
			t20 = t20 & live;
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t65, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_byte`.
pub(super) unsafe fn i1553032534d0b7f9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words2(t0);
		stj_u8(t6, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		let t9 = splat(0u8 as u32);
		res = bsl_r(t6, t9, res);
		live = live & !t6;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = t13;
		let t15 = splat(1u32);
		let t16 = t13 + t15;
		let t17 = words2(t0);
		stj_u32(live, t16, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t17[j] as usize * 24));
		let t18: R<2> = lo(t14);
		let t19 = t11 + cat_w(t18, Z2);
		let t20 = lda_u8(t19, live);
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn i155e2e3d3c310fd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `enc_dict_limit`.
pub(super) unsafe fn i15a3dc5b36c3c512(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if a0 {
		res = 0u64;
		return res;
	}
	x1 = 0u64;
	x2 = 1u32;
	't0: loop {
		let t1: u32;
		if ((a1) < (32u32)) {
			t1 = a1;
		} else {
			t1 = 32u32;
		}
		if !(x2 < t1) { break; }
		't2: {
			x3 = ic5274842bcb4f6c2(l, lid0, live, a2 as u64, x2);
			if ((x3) >= (a3)) {
				break 't2;
			}
			x4 = a3.wrapping_sub(x3).wrapping_sub(1u64).wrapping_mul(64u64).checked_div(a1 as u64).unwrap_or(0);
			x5 = 1u64.wrapping_shl((x2 as u64) as u32);
			let t3: u64;
			if ((x5) < (x4)) {
				t3 = x5;
			} else {
				t3 = x4;
			}
			x4 = t3;
			let t4: u64;
			if ((x4) > (x1)) {
				t4 = x4;
			} else {
				t4 = x1;
			}
			x1 = t4;
		}
		let t5 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `i128_sub`.
pub(super) unsafe fn i15aca34bda10e412(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x1 as *const u64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x2_0: u64 = 0;
	let mut x2_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x2_0 = a0.wrapping_sub(a1);
	let t0: u32;
	if ((a0) < (a1)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	x2_8 = (a2 as u64).wrapping_sub(a3 as u64).wrapping_sub(t0 as u64) as i64;
	let mut t1 = [0u8; 16];
	(t1.as_mut_ptr().add(0) as *mut u64).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut i64).write_unaligned(x2_8);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `src_cmp`.
pub(super) unsafe fn i15eea40582f20336(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 48);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = ie4a0f46a45b6f16d(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = ie4a0f46a45b6f16d(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = t0 & t7;
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				let t13 = splat((-1i32) as u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = live & !t8;
		}
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = bsl_r(live, t17, res);
		live = live & !live;
	}
	res
}

/// `ch_pv_arity`.
pub(super) unsafe fn i1611aeabf0d7eb8f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words2(t5);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 16u32);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = i1d6107b802806e0e(l, lid0, t2, x1, t5, 16u32);
		}
		let t13: R<2>;
		let t14 = bits(&t2);
		if t14.count_ones() <= 2 {
			let t15 = words2(t6);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = iad66f4e48ed3ecd0(l, lid0, splat(u32::MAX), t15[j]);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			t13 = i61ffaba85f7e2bd3(l, lid0, t2, t6);
		}
		res = bsl_r(t2, t13, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = i26eca7c2ab70914b(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x4, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x1);
				let t25 = words2(x4);
				let mut t26 = [0u32; 8];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], 12u32);
					t26[j] = t28;
				}
				t22 = regs2(t26);
			} else {
				t22 = i1d6107b802806e0e(l, lid0, t21, x1, x4, 12u32);
			}
			let t29 = splat(1u32);
			let t30 = t22 + t29;
			res = bsl_r(t21, t30, res);
			live = live & !t21;
		}
		if any(&live) {
			let t31 = iota(x2i);
			let t32 = ix_on(live, t31);
			let t33 = ld_u64(x2b as *const u8, t32, 128);
			let t34 = ix_on(live, t31);
			let t35 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t34, 128);
			let t36 = i13051206617fb895(l, lid0, live, x0, x3);
			let t37 = i01879d3765351561(l, lid0, live, x0, x3);
			let t38 = icfb3d2082cf714c9(l, lid0, live, x0, t33, t35, t36, t37);
			res = bsl_r(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_put`.
pub(super) unsafe fn i1614eca7a3f59555(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> R<2> {
	let mut x3 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = i783b7f0ee032e565(l, lid0, live, x1);
	x3 = ie69e4b38b9e0f029(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, x3, t2);
	}
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words4(x2);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = if4409d89f9b2ca6d(l, lid0, splat(u32::MAX), x0, x1, (t7[8 + j] as u64) << 32 | t7[j] as u64);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			let t11 = ic0f93e5dca216696(l, lid0, t4, x0, x1, x2);
			t5 = splat(t11);
		}
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `consolidate_ranks_inner`.
pub(super) unsafe fn i168296a607aeaeb3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24 = clt_r(t0, t23);
		let t25 = live & t24;
		if any(&t25) {
			id21142a358a56325(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27 = clt_r(t0, t26);
		let t28 = live & t27;
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i4b04de308366e025(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<2>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<2>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = words2(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i60602e4611bc1d82(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = regs2(t43);
			} else {
				t40 = i8e4fe1c72b7f27c6(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48 = t47 * t40;
			let t49 = t32 + t48;
			let t50: R<2> = lo(t49);
			let t51 = t30 + cat_w(t50, Z2);
			sta_u32(t51, t28, t0);
		}
		let t52 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58 = t54 + t57;
		let t59 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60 = t58 * t59;
		let t61 = clt_r(t0, t60);
		let t62 = live & t61;
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = i4367f4c19bc20b8b(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = if794bd387916a327(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = if71359aadf1d9fd1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = if71359aadf1d9fd1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75 = t71 + t74;
			let t76: R<2>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = regs2(t78);
			} else {
				t76 = i85c279888c4e1613(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82 = t75 * t76;
			let t83 = i14b5bebec700f947(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85 = t84 * t83;
			let t86 = t66 + t85;
			let t87: R<2> = lo(t86);
			let t88 = t64 + cat_w(t87, Z2);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `square_map_items_inner`.
pub(super) unsafe fn i168de03560d97eb3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9914edf5b12eebbf(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9914edf5b12eebbf(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_map_entry`.
pub(super) unsafe fn i168e28a083ff6039(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: &mut [R<4>; 16], x5: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x6 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x6, t4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, t4, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = splat(1u32);
		x7 = x6 - t7;
		let t8 = i9092d42e56992cec(l, lid0, live, x3, &mut (*x4), x5);
		x8 = t8 & x7;
		x9 = 0u32;
		let mut t9 = live;
		loop {
			let t10 = splat(x9);
			let t11 = cle_r(t10, x7);
			t9 = t9 & t11;
			if !any(&t9) { break; }
			let t12 = ix_on(t9, t0);
			let t13 = ld_u64(x2b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
			let t14 = splat(4u32);
			let t15 = t14 * x8;
			let t16 = splat(328u32);
			let t17 = t16 + t15;
			let t18: R<2> = lo(t17);
			let t19 = t13 + cat_w(t18, Z2);
			x10 = lda_u32(t19, t9);
			let t20 = ceq_r(x10, t4);
			let t21 = t9 & t20;
			{
				res = bsl_r(t21, t4, res);
				live = live & !t21;
			}
			let t22 = t9 & live;
			if any(&t22) {
				let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
				let t24 = splat(7u32);
				let t25 = t23 & t24;
				let t26 = ceq_r(t25, x3);
				let t27 = t22 & t26;
				let mut t28: R<2> = t26;
				if any(&t27) {
					let t29 = ie5be04454fa57d12(l, lid0, t27, x0, x1, x2b, x2i, x3, x10, &mut (*x4), x5);
					t28 = bsl_r(t27, t29, t28);
				}
				let t30 = t22 & t28;
				{
					res = bsl_r(t30, x10, res);
					live = live & !t30;
				}
				let t31 = t22 & live;
				if any(&t31) {
					let t32 = x8 + t7;
					x8 = t32 & x7;
				}
			}
			let t33 = t9 & live;
			let t34 = x9;
			x9 = x9.wrapping_add(1u32);
			t9 = t9 & live;
		}
		if any(&live) {
			res = bsl_r(live, t4, res);
			live = live & !live;
		}
	}
	res
}

/// `src_get`.
pub(super) unsafe fn i16b62ff72a2e68b5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 312);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 312);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = i60b7cd42badab747(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
			let t24 = ib22974c45b223b2c(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = id32b86ce211559fa(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `delta_wide`.
#[inline]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `live_row`.
pub(super) unsafe fn i1744a54ee659c3b4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 48);
		let t6 = ief9a5e5d927dcf60(l, lid0, t0, t5, x3);
		x5 = i0844feb087392b53(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = t0 & t7;
		let mut t9: R<2> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 48);
			let t12 = ifb4fe82a4a368ba3(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = t0 & t9;
		{
			res = bsl_r(t13, x5, res);
			live = live & !t13;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `phase_open`.
pub(super) unsafe fn i17ae5b67f67d7b6e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x3.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x10: [R<2>; 16] = [Z2; 16];
	let mut x12 = [0u8; 24];
	let mut x13 = [0u8; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x17_48: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x20] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x6 = i20fd5c7dce12d036(l, lid0, live, x0);
	x7 = i09079509f58307b1(l, lid0, live, x1);
	x8 = i5530df9743aa1ba0(l, lid0, live, x1);
	x9 = x7.wrapping_sub(x8);
	x11 = 0u32;
	loop {
		if !(x11 < x6) { break; }
		let t0: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 65540u32;
		}
		let t1 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x10[t1] = bsl_r(live, t2, x10[t1]);
		let t3 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	if any(&live) { core::ptr::write_bytes((x12.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x12.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(8u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(4u32);
	if any(&live) { core::ptr::write_bytes((x13.as_mut_ptr() as *const u8) as *mut u8, 0, 8); }
	((x13.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32);
	let t4 = (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32;
	x14 = ia5437d59422c5b55(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t4, x8);
	x15 = i5ee4cb4d69e8beb0(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 6u32, 0u32, x7);
	x16 = i5ee4cb4d69e8beb0(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 2u32, 0u32, x9);
	let t5 = splat(4294967295u32);
	let t6 = ceq_r(x14, t5);
	let t7 = ceq_r(x15, t5);
	let t8 = t6 | t7;
	let t9 = ceq_r(x16, t5);
	let t10 = t8 | t9;
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t12 = i73e42819266dde6d(l, lid0, live, a2, a1);
			x17_48 = (t12.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			let t13 = if760e5411abc21d8(l, lid0, live, a2, a1);
			ieb6d1902bf2cca7e(l, lid0, live, x2, x14, a1, (t13.wrapping_add(336usize) as *const u64).read_unaligned() as u32, x17_48);
		}
		let t14 = i506ec0c0a150216d(l, lid0, live, x0);
		let t15 = i8a5a805716a06496(l, lid0, live, x2, arg5, 1u32, x14, (t14.as_ptr() as *const u32).read_unaligned(), 1i32 != 0);
		let t16 = !t15;
		let t17 = live & !t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19 = i8a5a805716a06496(l, lid0, t17, x2, arg5, 1u32, x15, 0u32, 0i32 != 0);
			let t20 = !t19;
			t18 = bsl_r(t17, t20, t18);
		}
		let t21 = live & !t18;
		let mut t22: R<2> = t18;
		if any(&t21) {
			let t23 = i8a5a805716a06496(l, lid0, t21, x2, arg5, 1u32, x16, 0u32, 0i32 != 0);
			let t24 = !t23;
			t22 = bsl_r(t21, t24, t22);
		}
		let t25 = live & t22;
		{
			live = live & !t25;
		}
		if any(&live) {
			x18 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
			let mut t26 = splat(if !x18 { u32::MAX } else { 0 });
			if (!(x18)) {
				let t27 = splat(x8);
				let t28 = ia6eaced31a0ae74d(l, lid0, live, x2, arg5, 1u32, x14, t27);
				t26 = !t28;
			}
			let t29 = live & !t26;
			let mut t30: R<2> = t26;
			if any(&t29) {
				let t31 = splat(x9);
				let t32 = ia6eaced31a0ae74d(l, lid0, t29, x2, arg5, 1u32, x16, t31);
				let t33 = !t32;
				t30 = bsl_r(t29, t33, t30);
			}
			let t34 = live & t30;
			{
				live = live & !t34;
			}
			if any(&live) {
				(x2.wrapping_add(320usize) as *mut u64).write_unaligned(240u64);
				(x2.wrapping_add(328usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332usize) as *mut u32).write_unaligned(1u32);
				let t35 = words2(x14);
				let t36 = bits(&live);
				if t36 != 0 { let j = 31 - t36.leading_zeros() as usize; (x2.wrapping_add(336usize) as *mut u64).write_unaligned((t35[j] as usize).wrapping_mul(1) as u64); }
				let t37 = words2(x15);
				let t38 = bits(&live);
				if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; (x2.wrapping_add(344usize) as *mut u64).write_unaligned((t37[j] as usize).wrapping_mul(1) as u64); }
				let t39 = words2(x16);
				let t40 = bits(&live);
				if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; (x2.wrapping_add(352usize) as *mut u64).write_unaligned((t39[j] as usize).wrapping_mul(1) as u64); }
				x19 = 360u32;
				loop {
					if !(x19 < 432u32) { break; }
					(x2.wrapping_add((x19 as u64) as usize) as *mut u32).write_unaligned(0u32);
					x19 = x19.wrapping_add(4u32);
				}
				if x18 {
					x20 = ib360c80d6a32a7e3(l, lid0, live, x0, x2, x8, arg5);
					let t41 = ceq_r(x20, t5);
					let t42 = live & t41;
					{
						live = live & !t42;
					}
					if any(&live) {
						let t43 = words2(x20);
						let t44 = bits(&live);
						if t44 != 0 { let j = 31 - t44.leading_zeros() as usize; (x2.wrapping_add(392usize) as *mut u64).write_unaligned((t43[j] as usize).wrapping_mul(1) as u64); }
					}
				}
				if any(&live) {
					let t45 = i8e0c80718530827d(l, lid0, live, arg5, x4, a3 as u64);
				}
			}
		}
	}
}

/// `refs_header_items_n`.
#[inline]
pub(super) unsafe fn i17c745d6183412e9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_owner`.
pub(super) unsafe fn i17e9c53fa921bb74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x1);
	let t2 = i9bf1d2051ef4eca5(l, lid0, live, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(5u32);
		t3 = bsl_r(t4, t6, t3);
	}
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t7 = i57573a10148c7564(l, lid0, t5, t13, x1);
		}
		let t14: R<2>;
		let t15 = bits(&t5);
		if t15.count_ones() <= 2 {
			let t16 = words2(t7);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = if32a785b3af23fd0(l, lid0, splat(u32::MAX), t16[j]);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			t14 = i082896c51fd76e0a(l, lid0, t5, t7);
		}
		t3 = bsl_r(t5, t14, t3);
	}
	res = t3;
	return res;
}

/// `po_line_of`.
pub(super) unsafe fn i17f20183937eb8dd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<2>, x5: R<2>) -> [[u8; 128]; 8] {
	let mut x6 = [[0u8; 128]; 8];
	let mut live = k;
	let mut res: [[u8; 128]; 8] = [[0u8; 128]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 128));
	let t3 = splat64(x2 as usize as u64);
	let t4 = words2(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 128));
	let t5 = splat64(x3 as usize as u64);
	let t6 = words2(t1);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t6[j] as usize * 128));
	let t7 = ix_on(live, x5);
	let t8 = ld_u32(x1 as *const u8, t7, 1);
	let t9 = sx64(t8);
	let t10 = words2(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t10[j] as usize * 128));
	let t11 = splat(4u32);
	let t12 = x5 + t11;
	let t13 = ix_on(live, t12);
	let t14 = ld_u32(x1 as *const u8, t13, 1);
	let t15 = sx64(t14);
	let t16 = words2(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t16[j] as usize * 128));
	let t17 = splat(20u32);
	let t18 = x5 + t17;
	let t19 = ix_on(live, t18);
	let t20 = ld_u32(x1 as *const u8, t19, 1);
	let t21 = splat(2u32);
	let t22 = ceq_r(t20, t21);
	let mut t23 = Z2;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26 = splat(1u32);
		t23 = bsl_r(t24, t26, t23);
	}
	{
		let t27 = Z2;
		t23 = bsl_r(t25, t27, t23);
	}
	let t28 = words2(t1);
	stj_u32(live, t23, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 128));
	let t29 = splat(1704u32);
	let t30 = t29 * x4;
	let t31 = splat(336u32);
	let t32 = t31 + t30;
	let t33 = words2(t1);
	stj_u32(live, t32, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t33[j] as usize * 128));
	let t34 = words2(t1);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = splat(36u32);
	let t36 = x5 + t35;
	let t37 = ix_on(live, t36);
	let t38 = ld_u32(x1 as *const u8, t37, 1);
	let t39 = splat(40u32);
	let t40 = x5 + t39;
	let t41 = ix_on(live, t40);
	let t42 = ld_u32(x1 as *const u8, t41, 1);
	let t43: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t1[r])));
	let t44: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t1[r])));
	let t45 = cat_w(t43, t44);
	let t46 = splat64((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as usize as u64) + t45;
	let t47 = cat_w(lo(t46), hi(t46));
	let t48 = id9aed9c14c9db3ca(l, lid0, live, x0, x1, t38, t42, t47);
	let mut t49 = Z2;
	let t50 = live & t48;
	let t51 = live & !t48;
	{
		let t52 = splat(1u32);
		t49 = bsl_r(t50, t52, t49);
	}
	{
		let t53 = Z2;
		t49 = bsl_r(t51, t53, t49);
	}
	let t54 = words2(t1);
	stj_u32(live, t49, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t54[j] as usize * 128));
	let t55 = ix_on(live, t1);
	let t56 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t55, 128);
	let t57 = Z2;
	let t58 = cne_r(t56, t57);
	let mut t59 = Z2;
	let t60 = live & t58;
	let t61 = live & !t58;
	if any(&t60) {
		let t62 = ix_on(t60, t1);
		let t63 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize).wrapping_add(48u64 as usize) as *const u8, t62, 128);
		t59 = bsl_r(t60, t63, t59);
	}
	{
		t59 = bsl_r(t61, t57, t59);
	}
	let t64 = words2(t1);
	stj_u32(live, t59, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t64[j] as usize * 128));
	let t65 = ix_on(live, t1);
	let t66 = ld_u32((x6.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t65, 128);
	let t67 = cne_r(t66, t57);
	let mut t68 = Z4;
	let t69 = live & t67;
	let t70 = live & !t67;
	if any(&t69) {
		let t71: R<4>;
		let t72 = bits(&t69);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 16];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75: *const u8 = ((x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128));
				let t76 = i2d6e256cceacb57e(l, lid0, x1, t75);
				let t77: u64 = t76 as u64;
				t73[j] = t77 as u32;
				t73[8 + j] = (t77 >> 32) as u32;
			}
			t71 = regs4(t73);
		} else {
			t71 = i85821e166e0294cb(l, lid0, t69, x1, (x6.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32);
		}
		t68 = bsl_w(t69, t71, t68);
	}
	{
		let t78 = splat64(0i64 as u64);
		t68 = bsl_w(t70, t78, t68);
	}
	let t79 = words2(t1);
	stj_u64(live, t68, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t79[j] as usize * 128));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `merge_encsum_items_inner`.
pub(super) unsafe fn i17f4aeed03692bd9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibac807e69163c8c2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibac807e69163c8c2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `row_is`.
pub(super) unsafe fn i180df1d65b89d347(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	x5 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = ie4a0f46a45b6f16d(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8 = t0 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		let t10 = t0 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `ch_loc`.
#[inline]
pub(super) unsafe fn i1810c14a5cd977f1(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 | x1.wrapping_shl(8u32 as u32)) | x2.wrapping_shl(16u32 as u32);
	return res;
}

/// `ch_projects`.
pub(super) unsafe fn i188f16e2bc4f3c5b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = x3;
	x5 = 0u32;
	loop {
		if !(x5 < x2) { break; }
		x4 = x4.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x7 = 0u32;
	't1: loop {
		if !(x7 < x2) { break; }
		x8 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
		x9 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = 0u32;
		't2: loop {
			if !(x10 < x9) { break; }
			't3: {
				x11 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x10))));
				let mut t4: bool = (x0.wrapping_add((x11 as u64) as usize) as *const u32).read_unaligned() == 6u32;
				if t4 {
					let mut t5: bool = x8 == 1u32;
					if !t5 {
						t5 = x8 == 2u32;
					}
					t4 = t5;
				}
				if t4 {
					res = 1i32 != 0;
					return res;
				}
				let mut t6: bool = (x0.wrapping_add((x11 as u64) as usize) as *const u32).read_unaligned() != 1u32;
				if !t6 {
					t6 = x8 == 9u32;
				}
				if t6 {
					break 't3;
				}
				x12 = 0i32 != 0;
				x13 = 0u32;
				loop {
					let mut t7: bool = x13 < x6;
					if t7 {
						t7 = !x12;
					}
					if !t7 { break; }
					x14 = x4.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x13))));
					let mut t8: bool = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned() == 2u32;
					if t8 {
						t8 = (x0.wrapping_add((x14.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() == (x0.wrapping_add((x11.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
					}
					let mut t9: bool = t8;
					if t9 {
						t9 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == (x0.wrapping_add((x11.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					}
					x12 = t9;
					let t10 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				if !(x12) {
					res = 1i32 != 0;
					return res;
				}
			}
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x3 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x9))));
		let t12 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `sk_counter_add`.
pub(super) unsafe fn i1893de426340f050(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice2ec0769c6f4f4a(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z2;
	let t3 = words2(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i9d70ab63abee4082(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6 = t4 * t5;
	let t7 = t2 + t6;
	let t8 = words2(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `bloom_x`.
pub(super) unsafe fn i189b1b28db1003b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 16u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = x2;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `merge_ranks_inner`.
pub(super) unsafe fn i19132b0e8a26624e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24 = clt_r(t0, t23);
		let t25 = live & t24;
		if any(&t25) {
			id21142a358a56325(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27 = clt_r(t0, t26);
		let t28 = live & t27;
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i4b04de308366e025(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<2>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<2>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = words2(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i60602e4611bc1d82(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = regs2(t43);
			} else {
				t40 = i8e4fe1c72b7f27c6(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48 = t47 * t40;
			let t49 = t32 + t48;
			let t50: R<2> = lo(t49);
			let t51 = t30 + cat_w(t50, Z2);
			sta_u32(t51, t28, t0);
		}
		let t52 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58 = t54 + t57;
		let t59 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60 = t58 * t59;
		let t61 = clt_r(t0, t60);
		let t62 = live & t61;
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = i4367f4c19bc20b8b(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = if794bd387916a327(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = if71359aadf1d9fd1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = if71359aadf1d9fd1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75 = t71 + t74;
			let t76: R<2>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = regs2(t78);
			} else {
				t76 = i85c279888c4e1613(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82 = t75 * t76;
			let t83 = i14b5bebec700f947(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85 = t84 * t83;
			let t86 = t66 + t85;
			let t87: R<2> = lo(t86);
			let t88 = t64 + cat_w(t87, Z2);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `rl_col`.
pub(super) unsafe fn i193d88961943e24a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac98e9ce7091c25a(l, lid0, live, x0, x1, 5u32);
	let t1 = splat(1u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, x2, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = Z2;
		let t5 = ceq_r(x2, t4);
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			t6 = bsl_r(t7, t4, t6);
		}
		{
			let t9 = ceq_r(x2, t1);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				t10 = bsl_r(t11, t1, t10);
			}
			{
				let t13 = splat(4294967295u32);
				t10 = bsl_r(t12, t13, t10);
			}
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_stmts_items_n`.
pub(super) unsafe fn i1950c1a1ef5ec05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	x10 = 0u32;
	x11 = 0u32;
	loop {
		if !(x11 < x9) { break; }
		x10 = x10.wrapping_add((x6.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	(x6.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(x10);
	res = x9;
	return res;
}

/// `house_places`.
#[inline]
pub(super) unsafe fn i1985c62cc6a5e372(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg0: *const u8, x2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = t0.wrapping_add((x2 as *const u64).read_unaligned() as usize);
	return res;
}

/// `k0_start`.
pub(super) unsafe fn i199232165f3975d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = i447ab9bd3e9051b0(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(9u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `kill_place_pass`.
pub(super) unsafe fn i19ab2297ca75ab39(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t1 = x8 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x3 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = ic2e6caaa621da007(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t4);
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i19c8965c019fef68(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9bda76ae1cb2a1d6(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `text_byte`.
pub(super) unsafe fn i19d308f22aa905f3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 40);
	let t5 = ceq_r(t2, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11: *const u8 = (x0b.wrapping_add(24u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t12: *const u8 = (x0b.wrapping_add(28u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t13 = i274cd0016b877be9(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t11, t12);
				t9[j] = t13;
			}
			t7 = regs2(t9);
		} else {
			t7 = i96b558282f053098(l, lid0, t6, x0b, x0i, x0b.wrapping_add(24u64 as usize), x0i, x0b.wrapping_add(28u64 as usize), x0i);
		}
		let t14 = words2(t0);
		stj_u32(t6, t7, |j| (x0b.wrapping_add(32u64 as usize) as *mut u8).add(t14[j] as usize * 40));
		let t15 = Z2;
		let t16 = words2(t0);
		stj_u32(t6, t15, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t16[j] as usize * 40));
		let t17 = ix_on(t6, t0);
		let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 40);
		let t19 = ceq_r(t18, t15);
		let t20 = t6 & t19;
		{
			let t21 = splat((-1i32) as u32);
			res = bsl_r(t20, t21, res);
			live = live & !t20;
		}
		let t22 = t6 & live;
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t23, 40);
			let t25 = splat(4294967295u32);
			let t26 = ceq_r(t24, t25);
			let t27 = t22 & t26;
			{
				let t28 = splat((-2i32) as u32);
				res = bsl_r(t27, t28, res);
				live = live & !t27;
			}
		}
	}
	if any(&live) {
		let t29 = ix_on(live, t0);
		let t30 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t31, 40);
		let t33 = t32;
		let t34 = splat(1u32);
		let t35 = t32 + t34;
		let t36 = words2(t0);
		stj_u32(live, t35, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t36[j] as usize * 40));
		let t37 = splat(8u32);
		let t38 = t37 * t33;
		let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t30[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t38[r], vdupq_n_u32(31)))))));
		let t40 = splat(255u32);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i19d93625fe46e577(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ief9a5e5d927dcf60(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = id32b86ce211559fa(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `ukl_word_at`.
#[inline]
pub(super) unsafe fn i19f6ee631142a583(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1i);
	let t1 = splat64(x0.wrapping_add(x1b as usize) as usize as u64) + cat_w(t0, Z2);
	res = cat_w(lo(t1), hi(t1));
	return res;
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn i19fcaa672e9c3893(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `chains_names_items_inner`.
pub(super) unsafe fn i1a1f824f07bb4a0c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie72d2c5fae4a2480(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie72d2c5fae4a2480(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_kills`.
pub(super) unsafe fn i1a23bb16be0aab74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t10 = regs4(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = iafb2cfadabd7f763(l, lid0, live, t16, x3, t17);
		}
		let t18: R<2> = lo(t10);
		x4 = t4 + t18;
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t19 = regs4(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t26);
		}
		x5 = lo(t19);
		x6 = x4;
		x7 = x4 + x5;
		let mut t27 = live;
		loop {
			let t28 = clt_r(x6, x7);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			i2dbb1acd05ccc691(l, lid0, t27, a2, 1u32);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
				}
				t30 = regs4(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = iafb2cfadabd7f763(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<2> = lo(t30);
			let t39 = clt_r(t38, x2);
			let t40 = t27 & t39;
			{
				let t41 = splat(1u32);
				let t42 = x8 + t41;
				x6 = bsl_r(t40, t42, x6);
			}
			let t43 = t27 & !t39;
			{
				x7 = bsl_r(t43, x8, x7);
			}
		}
		let t44 = x4 + x5;
		let t45 = clt_r(x6, t44);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words2(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = iafb2cfadabd7f763(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<2> = lo(t48);
			let t57 = ceq_r(t56, x2);
			t47 = bsl_r(t46, t57, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `rl_find`.
pub(super) unsafe fn i1a46d011370c78c3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<2>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = words4(x0);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = regs2(t8);
			} else {
				t5 = i9edaac871c6884e8(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12 = clt_r(t11, t5);
			t4 = t4 & t12;
			if !any(&t4) { break; }
			let t13: R<2>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = words4(x0);
				let mut t16 = [0u32; 8];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = regs2(t16);
			} else {
				let t19 = splat(x2);
				t13 = iac98e9ce7091c25a(l, lid0, t4, x0, t19, 0u32);
			}
			let t20 = ceq_r(t13, x1);
			let t21 = t4 & t20;
			{
				let t22 = splat(x2);
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23 = t4 & live;
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_map_entry`.
pub(super) unsafe fn i1b18fbc7c7d4b1e1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z2;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = i61f6438d28732ad7(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = t0 & t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x8;
		let t6 = splat(328u32);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x10, t9);
		let t11 = t2 & t10;
		{
			res = bsl_r(t11, t9, res);
			live = live & !t11;
		}
		let t12 = t2 & live;
		if any(&t12) {
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t14 = splat(7u32);
			let t15 = t13 & t14;
			let t16 = ceq_r(t15, x3);
			let t17 = t12 & t16;
			let mut t18: R<2> = t16;
			if any(&t17) {
				let t19 = i71abc4c4e246f1bd(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = bsl_r(t17, t19, t18);
			}
			let t20 = t12 & t18;
			{
				res = bsl_r(t20, x10, res);
				live = live & !t20;
			}
			let t21 = t12 & live;
			if any(&t21) {
				let t22 = splat(1u32);
				let t23 = x8 + t22;
				let t24 = splat(x7);
				x8 = t23 & t24;
			}
		}
		let t25 = t2 & live;
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t27 = Z2;
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `merge_ranks_items_inner`.
pub(super) unsafe fn i1b5bdfd2a5dea401(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id0a9b459a338ba53(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id0a9b459a338ba53(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_clear`.
#[inline]
pub(super) unsafe fn i1b62d6e41644d4df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) {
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

/// `fr_stride`.
#[inline]
pub(super) unsafe fn i1b770397930c0f71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	res = lda_u32(t0, live);
	return res;
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn i1b7e3059078c7ced(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `wv_within`.
pub(super) unsafe fn i1bd40961e2ef5ccc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z2; 4];
	let [mut x9, mut x10] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x4, t0);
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
				let t8: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t9 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), t8);
				t6[j] = if t9 { u32::MAX } else { 0 };
			}
			t4 = regs2(t6);
		} else {
			t4 = i8c247c23cc22bd14(l, lid0, t2, x0b.wrapping_add(40u64 as usize), x0i);
		}
		t3 = bsl_r(t2, t4, t3);
	}
	let t10 = live & t3;
	if any(&t10) {
		let t11 = iota(x0i);
		let t12 = ix_on(t10, t11);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
		let t14: R<2>;
		let t15 = bits(&t10);
		if t15.count_ones() <= 2 {
			let t16 = words4(t13);
			let t17 = words2(x3);
			let mut t18 = [0u32; 8];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], 1u32);
				t18[j] = t20;
			}
			t14 = regs2(t18);
		} else {
			t14 = iac98e9ce7091c25a(l, lid0, t10, t13, x3, 1u32);
		}
		let t21 = splat(1u32);
		let t22 = t14 - t21;
		let t23 = ix_on(t10, t11);
		let t24 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t23, 120);
		let t25 = bits(&t10);
		if t25.count_ones() <= 2 {
			let t26 = words2(t22);
			let t27 = words2(t24);
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				i8c62707096ea8a73(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t26[j], 9223372036854775808u64 as i64, ((t27[j] as usize).wrapping_mul(1) as u64) as i64);
			}
		} else {
			let t29 = splat64((9223372036854775808u64 as i64) as u64);
			let t30 = cat_w(lo(t24), Z2);
			i5986303c5d69037e(l, lid0, t10, x1b, x1i, t22, t29, t30);
		}
		live = live & !t10;
	}
	if any(&live) {
		let t31 = iota(x0i);
		let t32 = ix_on(live, t31);
		let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 120);
		let t34 = i6d8422068c784585(l, lid0, live, t33, x2, &mut x5, &mut x6, &mut x7);
		let t35 = !t34;
		let t36 = live & t35;
		{
			live = live & !t36;
		}
		if any(&live) {
			let t37 = ix_on(live, t31);
			let t38 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t37, 120);
			x8 = i193d88961943e24a(l, lid0, live, t38, x3, x7);
			let t39 = ceq_r(x8, t0);
			let t40 = live & t39;
			{
				live = live & !t40;
			}
			if any(&live) {
				let t41 = ix_on(live, t31);
				let t42 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t41, 120);
				let t43 = splat(12u32);
				let t44 = x5 + t43;
				let t45: R<2> = lo(t44);
				let t46 = t42 + cat_w(t45, Z2);
				let t47 = lda_u32(t46, live);
				let t48 = splat(255u32);
				let t49 = t47 & t48;
				let t50 = Z2;
				let t51 = ceq_r(x6, t50);
				let t52 = splat(1u32);
				let t53 = t52 - x6;
				let t54 = ia1359a0fdae0f49b(l, lid0, live, x5, t53);
				let t55 = ic9b97e9d7f04a14e(l, lid0, live, x0b, x0i, t54);
				i4f5addee52ceceb1(l, lid0, live, t49, t51, t55, &mut x9, &mut x10);
				i5986303c5d69037e(l, lid0, live, x1b, x1i, x8, x9, x10);
			}
		}
	}
}

/// `ch_fn_entries`.
pub(super) unsafe fn i1c0c2feb7c8be98a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i23810e1cd5166f70(l, lid0, live, x0, x1, 1u32);
	x2 = t0.wrapping_shr(8u32 as u32) & 255u32;
	x3 = 1u32;
	loop {
		if !(x3 < 3u32) { break; }
		x4 = i23810e1cd5166f70(l, lid0, live, x0, x1, 1u32.wrapping_add(x3));
		let mut t1: bool = x4 != 0u32;
		if t1 {
			t1 = (x4.wrapping_shr(16u32 as u32) & 15u32) > x2;
		}
		if t1 {
			x2 = x4.wrapping_shr(16u32 as u32) & 15u32;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `choice_const`.
pub(super) unsafe fn i1c37e5db077bc1a4(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64) -> [u8; 64] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: i64 = 0;
	let mut x2_32: i64 = 0;
	let mut x2_40: i64 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2_0 = 0u32;
	x2_4 = 0u32;
	x2_8 = 0u32;
	x2_12 = 0u32;
	x2_16 = x0;
	x2_24 = x1;
	x2_32 = 0i64;
	x2_40 = 0i64;
	x2_48 = 1u64;
	x2_56 = 0u64;
	let mut t0 = [0u8; 64];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut i64).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(32) as *mut i64).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(40) as *mut i64).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t0.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t0.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `span_at`.
pub(super) unsafe fn i1c43e472eaa43ec5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1 = x1 & t0;
	let t2: R<2> = lo(x1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<2> = lo(t1);
	let t8 = cat_w(t7, Z2) + t6;
	res = lo(t8);
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i1c5ec8f209decd30(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let mut t13 = Z4;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		let t16 = t0 * x1;
		let t17: R<2> = lo(t16);
		let t18 = x3 + cat_w(t17, Z2);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = t21 * x1;
		let t23: R<2> = lo(t22);
		let t24 = x3 + cat_w(t23, Z2);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `wave_head_scan_items_inner`.
pub(super) unsafe fn i1c8a57e1aad2d779(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i001e3c11e64b38db(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i001e3c11e64b38db(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

