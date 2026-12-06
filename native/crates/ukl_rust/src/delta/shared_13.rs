//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `semi_row`.
pub(super) unsafe fn i4b0214fedeb21da3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<2>, x4: &mut R<2>) -> R<2> {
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
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i3a6737fe9119ad83(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i3a6737fe9119ad83(l, lid0, live, t4, t5, x3);
	let t6 = !x9;
	let t7 = x8 & t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = if08e35f1cfba5c48(l, lid0, t8, t11, t12, x3, t13);
			let t15 = if7bc3311777c2e7e(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r])));
			let t17 = splat((x7 as i32) as u32);
			t10 = cne_r(t16, t17);
		}
		let mut t18 = Z2;
		let t19 = t8 & t10;
		let t20 = t8 & !t10;
		{
			let t21 = splat((-1i32) as u32);
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = bsl_r(t20, t22, t18);
		}
		res = bsl_r(t8, t18, res);
		live = live & !t8;
	}
	if any(&live) {
		let t23 = !x8;
		let t24 = x9 & t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = if08e35f1cfba5c48(l, lid0, t25, t28, t29, x3, t30);
				let t32 = if7bc3311777c2e7e(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
				let t34 = splat((x7 as i32) as u32);
				t27 = cne_r(t33, t34);
			}
			let mut t35 = Z2;
			let t36 = t25 & t27;
			let t37 = t25 & !t27;
			{
				let t38 = splat(1i32 as u32);
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = live & !t25;
		}
		if any(&live) {
			let t40 = !x8;
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42 = t40 | t41;
			let t43 = live & t42;
			{
				let t44 = splat(0i32 as u32);
				res = bsl_r(t43, t44, res);
				live = live & !t43;
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = if08e35f1cfba5c48(l, lid0, live, t46, t47, x3, t48);
				x11 = if7bc3311777c2e7e(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = if7bc3311777c2e7e(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
				let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r])));
				let t51 = ceq_r(t49, t50);
				let t52 = live & t51;
				{
					let t53 = splat(0i32 as u32);
					res = bsl_r(t52, t53, res);
					live = live & !t52;
				}
				if any(&live) {
					let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
					let t55 = splat((x7 as i32) as u32);
					let t56 = cne_r(t54, t55);
					let mut t57 = Z2;
					let t58 = live & t56;
					let t59 = live & !t56;
					{
						let t60 = splat(1i32 as u32);
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = bsl_r(t59, t61, t57);
					}
					res = bsl_r(live, t57, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `kctx`.
pub(super) unsafe fn i4b04de308366e025(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i4b09f1674e15d1ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 2])))))));
	return res;
}

/// `by_pos`.
#[inline]
pub(super) unsafe fn i4b30c8fc9936e08b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = t0 + x1;
	let t2 = iota(x2.wrapping_add(a0));
	res = i4826cab66bce2f14(l, lid0, live, x0, t1, t2);
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i4b62cc365a9eee01(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u64) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2.wrapping_shr(32u64 as u32) as u32;
	x8 = (x2 as u32) & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x9 = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u32).read_unaligned();
		if ((x9) == (0u32)) {
			let t3 = splat(4294967295u32);
			res = bsl_r(t1, t3, res);
			live = live & !t1;
		}
		let t4 = t1 & live;
		if any(&t4) {
			x10 = x9.wrapping_sub(1u32);
			let mut t5: bool = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x7;
			if t5 {
				t5 = x10 >= x3;
			}
			let mut t6: bool = t5;
			if t6 {
				t6 = x10 < x4;
			}
			let mut t7 = splat(if t6 { u32::MAX } else { 0 });
			if (t6) {
				let t8: R<2>;
				let t9 = bits(&t4);
				if t9.count_ones() <= 2 {
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, x10.wrapping_sub(x3), x1);
						t10[j] = vgetq_lane_u32::<0>(t12[0]);
					}
					t8 = regs2(t10);
				} else {
					t8 = i2bde88909a74ba64(l, lid0, t4, x0, x10.wrapping_sub(x3), x1);
				}
				t7 = t8;
			}
			let t13 = t4 & t7;
			{
				let t14 = splat(x10);
				res = bsl_r(t13, t14, res);
				live = live & !t13;
			}
		}
		let t15 = t1 & live;
		x8 = x8.wrapping_add(1u32) & x5;
		t1 = t1 & live;
	}
	res
}

/// `enc_end_field`.
pub(super) unsafe fn i4bc1bbeb77100948(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x0[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x0[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64((63u64 as usize as *const u8) as usize as u64) + t2;
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t3[2]); vst1q_u32(t4yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t4xl.as_mut_ptr().add(4), t3[1]); vst1q_u32(t4xh.as_mut_ptr().add(4), t3[3]); vst1q_u32(t4yl.as_mut_ptr().add(4), x1[1]); vst1q_u32(t4yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<2> = R([vld1q_u32(t4xl.as_ptr().add(0)), vld1q_u32(t4xl.as_ptr().add(4))]);
	let t6: R<2> = R([vld1q_u32(t4xh.as_ptr().add(0)), vld1q_u32(t4xh.as_ptr().add(4))]);
	let t7 = cat_w(t5, t6);
	x3 = t7 + splat64(1u64);
	let t8: R<2> = lo(x2);
	let t9 = lt64(x3, cat_w(t8, Z2));
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13: R<2> = lo(x3);
		t10 = bsl_r(t11, t13, t10);
	}
	{
		t10 = bsl_r(t12, x2, t10);
	}
	res = t10;
	return res;
}

/// `rec_a`.
pub(super) unsafe fn i4bda9d76e9432d3a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t3, 192);
	let t5 = x1 * t4;
	let t6 = t5 + x2;
	let t7 = splat(6u32);
	let t8 = t6 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i4c4ae921d2e5a9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_seal_inner`.
pub(super) unsafe fn i4c569f0060cac15a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x11_116: u32 = 0;
	let mut x11_128: u32 = 0;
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
		x11_116 = (t11.as_ptr().wrapping_add(116) as *const u32).read_unaligned();
		x11_128 = (t11.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x12.wrapping_add(352usize) as *mut u64).write_unaligned(x11_128.wrapping_sub(384u32) as u64);
		ie883873d3317f3e4(l, lid0, live, x12, x11_116);
	}
}

/// `sk_end_few`.
pub(super) unsafe fn i4cae126d0d30f3f4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ica40f2af5d38ade3(l, lid0, live, x1);
	x6 = ica40f2af5d38ade3(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1 = x5 & t0;
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = t1 & t3;
		let t4 = live & x6;
		let mut t5: R<2> = x6;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i19fcaa672e9c3893(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15 = live & x5;
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = words4(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<2> = lo(t20);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words2(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<2>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = words4(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ib6c1b771b1ad202b(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = regs2(t28);
		} else {
			t25 = i2aa2da3c20e2ba1b(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31 = live & !x5;
	if any(&t31) {
		let t32 = t31 & x6;
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id84be3b65dfadb76(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i86f4914f715e4109(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<2>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = words4(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ifa49ba47416eaa35(l, lid0, splat(u32::MAX), x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = regs2(t45);
			} else {
				t42 = i7d46a77c76a00f34(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48 = t31 & !x6;
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i7d8b1704d682291d(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					ibbc77d3b7a0c1334(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = words4(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				ia05117e733b86a7c(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i994006b7f41d1245(l, lid0, t48, x0);
			}
		}
	}
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i4cc41b728f0ef811(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ib71c8d8ca96837e1(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `rr_sym_value`.
#[inline]
pub(super) unsafe fn i4cc6d9b977b01ede(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `col_val`.
pub(super) unsafe fn i4cd05dd80ba711de(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = shl64(cat_w(t10, Z2), 32u64 as u32);
	let t12: R<2> = lo(t4);
	res = cat_w(t12, Z2) | t11;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4cdfbbebd37ec974(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = i8b0e142c3b13ecea(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = ib7152969f18dc84c(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `cd_n`.
#[inline]
pub(super) unsafe fn i4ced0396fb2023ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `wv_fits`.
pub(super) unsafe fn i4d3be5bbf05fa916(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x7 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	x8 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x0, x5);
	let t0 = ifc3c2b68abe4443a(l, lid0, splat(u32::MAX), x1, x7, x6);
	let t1 = !t0;
	{
		let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = splat(if x9 < x8 { u32::MAX } else { 0 });
			t3 = t3 & t4;
			if !any(&t3) { break; }
			let mut t5 = Z2;
			let t6: R<2>;
			let t7 = bits(&t3);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, x9);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i810d499c41928af9(l, lid0, t3, x5, x9);
				t6 = splat(t11);
			}
			x10 = t6;
			let t12 = ix_on(t3, x10);
			let t13 = ld_u32(x0 as *const u8, t12, 1);
			let t14 = splat(3u32);
			let t15 = ceq_r(t13, t14);
			let t16 = t3 & t15;
			if any(&t16) {
				let t17: R<4>;
				let t18 = bits(&t16);
				if t18.count_ones() <= 2 {
					let mut t19 = [0u32; 16];
					let mut t20 = t18;
					while t20 != 0 {
						let j = t20.trailing_zeros() as usize;
						t20 &= t20 - 1;
						let t21 = i9de3de5a2706427e(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
						t19[j] = vgetq_lane_u32::<0>(t21[0]);
						t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
					}
					t17 = regs4(t19);
				} else {
					t17 = i9de3de5a2706427e(l, lid0, t16, x0, x1, x2, x7, x6, x9);
				}
				let t22 = splat(4u32);
				let t23 = x10 + t22;
				let t24 = ix_on(t16, t23);
				let t25 = ld_u32(x0 as *const u8, t24, 1);
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t27 = splat(255u32);
				let t28 = t26 & t27;
				let t29: R<4>;
				let t30 = bits(&t16);
				if t30.count_ones() <= 2 {
					let t31 = words2(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i9de3de5a2706427e(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, t31[j]);
						t32[j] = vgetq_lane_u32::<0>(t34[0]);
						t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
					}
					t29 = regs4(t32);
				} else {
					let t35 = splat64(x1 as usize as u64);
					let t36 = splat64(x2 as u64);
					let t37 = splat(x7);
					let t38 = splat(x6);
					t29 = ie321a2a335227a88(l, lid0, t16, x0, t35, t36, t37, t38, t28);
				}
				let t39 = ne64(t17, t29);
				let t40 = t16 & t39;
				{
					let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t40, t41, res);
					live = live & !t40;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t5[r])));
				if any(&t42) {
					t5 = t5 | t42;
				}
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t5[r])));
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x10);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = if t49 { u32::MAX } else { 0 };
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i6fc59f1b4ef46230(l, lid0, t43, t50, x10);
				}
				let t51 = t43 & t44;
				let mut t52: R<2> = t44;
				if any(&t51) {
					let t53: R<4>;
					let t54 = bits(&t51);
					if t54.count_ones() <= 2 {
						let mut t55 = [0u32; 16];
						let mut t56 = t54;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i9de3de5a2706427e(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
							t55[8 + j] = vgetq_lane_u32::<0>(t57[2]);
						}
						t53 = regs4(t55);
					} else {
						t53 = i9de3de5a2706427e(l, lid0, t51, x0, x1, x2, x7, x6, x9);
					}
					let t58: R<4>;
					let t59 = bits(&t51);
					if t59.count_ones() <= 2 {
						let t60 = words2(x10);
						let mut t61 = [0u32; 16];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i983a4ece4e617adf(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t60[j]);
							t61[j] = vgetq_lane_u32::<0>(t63[0]);
							t61[8 + j] = vgetq_lane_u32::<0>(t63[2]);
						}
						t58 = regs4(t61);
					} else {
						let t64 = splat64(x1 as usize as u64);
						let t65 = splat64(x2 as u64);
						let t66 = splat(x4);
						t58 = i3533bf88eafc149e(l, lid0, t51, x0, t64, t65, x3, t66, x10);
					}
					let t67 = ne64(t53, t58);
					t52 = bsl_r(t51, t67, t52);
				}
				let t68 = t43 & t52;
				{
					let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t68, t69, res);
					live = live & !t68;
				}
			}
			let t70 = t3 & live;
			let t71 = x9;
			x9 = x9.wrapping_add(1u32);
			t3 = t3 & live;
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t72, res);
			live = live & !live;
		}
	}
	res
}

/// `probe_col`.
#[inline]
pub(super) unsafe fn i4d6c91b83dbac2f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(112usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i4d6d972c4caa7c28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i27dadecff22edf84(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `ic_data`.
#[inline]
pub(super) unsafe fn i4d701c88fb99c125(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `wave_head_size_inner`.
pub(super) unsafe fn i4d89276d51bbca87(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x15, mut x18] = [Z2; 2];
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = 0u32;
		x14 = 16u32;
		x15 = Z2;
		x16 = (arg2 as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t11 = live;
		loop {
			let t12: R<2>;
			let t13 = bits(&t11);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 8];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ib088d4c63183690b(l, lid0, splat(u32::MAX), x11);
					t14[j] = t16;
				}
				t12 = regs2(t14);
			} else {
				let t17 = ib088d4c63183690b(l, lid0, t11, x11);
				t12 = splat(t17);
			}
			let t18 = splat(x17);
			let t19 = clt_r(t18, t12);
			t11 = t11 & t19;
			if !any(&t11) { break; }
			let t20: R<2>;
			let t21 = bits(&t11);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x17, 3u32);
					t22[j] = t24;
				}
				t20 = regs2(t22);
			} else {
				let t25 = i42df9b8a8d868343(l, lid0, t11, x11, x17, 3u32);
				t20 = splat(t25);
			}
			let t26 = ix_on(t11, t20);
			let t27 = ld_u32(x11 as *const u8, t26, 1);
			let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t29 = splat(6u32);
			let t30 = ceq_r(t28, t29);
			let t31 = t30 & t11;
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t11);
				if t33.count_ones() <= 2 {
					let mut t34 = [0u32; 8];
					let mut t35 = t33;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x17, 0u32);
						t34[j] = t36;
					}
					t32 = regs2(t34);
				} else {
					let t37 = i42df9b8a8d868343(l, lid0, t11, x11, x17, 0u32);
					t32 = splat(t37);
				}
				let t38 = ix_on(t11, t32);
				let t39 = ld_u32(x11 as *const u8, t38, 1);
				let t40: R<2>;
				let t41 = bits(&t11);
				if t41.count_ones() <= 2 {
					let t42 = words2(t39);
					let mut t43 = [0u32; 8];
					let mut t44 = t41;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x12, t42[j], x16);
						t43[j] = t45;
					}
					t40 = regs2(t43);
				} else {
					let t46 = splat64(x12 as usize as u64);
					let t47 = splat(x16);
					t40 = ie16671381d69cfbf(l, lid0, t11, t46, t39, t47);
				}
				let t48: R<2>;
				let t49 = bits(&t11);
				if t49.count_ones() <= 2 {
					let t50 = words2(t40);
					let mut t51 = [0u32; 8];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x12, t50[j]);
						t51[j] = t53;
					}
					t48 = regs2(t51);
				} else {
					let t54 = splat64(x12 as usize as u64);
					t48 = icbe997ebadc373c4(l, lid0, t11, t54, t40);
				}
				x18 = t48;
				let t55 = x13;
				x13 = x13.wrapping_add(1u32);
				let t56 = cgt_r(x18, x15);
				let t57 = t56 & t11;
				if any(&t57) {
					x15 = bsl_r(t11, x18, x15);
				}
			}
			let t58 = t11 & live;
			let t59 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		loop {
			if !(x14 < 2u32.wrapping_mul(x13)) { break; }
			x14 = x14.wrapping_mul(2u32);
		}
		let t60 = splat(8u32);
		let t61 = t60 * x15;
		let t62 = splat(x14);
		let t63 = t61 * t62;
		let t64 = splat(384u32.wrapping_add(16u32.wrapping_mul(x14)));
		let t65 = t64 + t63;
		let t66 = cat_w(lo(t65), Z2);
		let t67 = ic39b5577d2f0ba3d(l, lid0, live, arg5, 4u32, t66);
		if !(t67) {
			return;
		}
		x19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x19.wrapping_add(320usize) as *mut u32).write_unaligned(x14);
		let t68 = bits(&live);
		if t68 != 0 {
		    let j = 31 - t68.leading_zeros() as usize;
		    (x19.wrapping_add(324usize) as *mut u32).write_unaligned(words2(x15)[j]);
		}
		x20 = 0u32;
		loop {
			if !(x20 < 4u32.wrapping_mul(x14)) { break; }
			(x19.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t69 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
}

/// `intern_place`.
pub(super) unsafe fn i4db7a8dd5bc3acdd(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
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
		ife88ce0fc75013cc(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 56u32, x4.wrapping_add(x3));
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 40u32, x5.wrapping_add(x6));
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 32u32, x2.wrapping_add(x3));
}

/// `atom_hash`.
pub(super) unsafe fn i4dba60c571212b6a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = Z2;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = idfd99ab8a85b85a5(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t2 = t2 & t7;
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t15 = splat(8u32);
			let t16 = t15 * t14;
			let t17: R<2> = lo(t13);
			let t18: R<2> = lo(t16);
			let t19 = shlv64(cat_w(t17, Z2), t18);
			let t20 = x2 | t19;
			x2 = bsl_w(t8, t20, x2);
			let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t22 = splat(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = t8 & t23;
			{
				let t25: R<4>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = words4(x1);
					let t28 = words4(x2);
					let mut t29 = [0u32; 16];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t27[8 + j] as u64) << 32 | t27[j] as u64, (t28[8 + j] as u64) << 32 | t28[j] as u64);
						let t32: u64 = t31;
						t29[j] = t32 as u32;
						t29[8 + j] = (t32 >> 32) as u32;
					}
					t25 = regs4(t29);
				} else {
					t25 = i0a4e63736ece0b4f(l, lid0, t24, x1, x2);
				}
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t33 = t8 & live;
			let t34 = x7;
			x7 = x7.wrapping_add(1u32);
			let t35 = x6;
			x6 = x6 - t33;
		}
	}
	let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t37 = cne_r(t36, t1);
	let t38 = live & t37;
	{
		let t39: R<4>;
		let t40 = bits(&t38);
		if t40.count_ones() <= 2 {
			let t41 = words4(x1);
			let t42 = words4(x2);
			let mut t43 = [0u32; 16];
			let mut t44 = t40;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64, (t42[8 + j] as u64) << 32 | t42[j] as u64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t39 = regs4(t43);
		} else {
			t39 = i0a4e63736ece0b4f(l, lid0, t38, x1, x2);
		}
		x1 = bsl_w(t38, t39, x1);
	}
	let t47 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t47);
	return res;
}

/// `one_level`.
pub(super) unsafe fn i4ddddbedc6a1e338(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
	let mut x9 = [[0u8; 200]; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z2; 8];
	let [mut x7, mut x11] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = t0 - t1;
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t4 + cat_w(t9, Z2);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 48);
	x7 = i7e57535812a06708(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z2;
		let t17 = cgt_r(x5, t16);
		let t18 = t15 & t17;
		let mut t19: R<2> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24 = x5 - t1;
			let t25 = splat(4u32);
			let t26 = t25 * t24;
			let t27 = t23 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t21 + cat_w(t28, Z2);
			let t30 = lda_u32(t29, t18);
			let t31 = i2e072b96e0843f13(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = bsl_r(t18, t31, t19);
		}
		t15 = t15 & t19;
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = x5 + t15;
	}
	let mut t33 = live;
	loop {
		let t34: R<2>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i09079509f58307b1(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = regs2(t36);
		} else {
			t34 = i64061235876550ca(l, lid0, t33, x1b, x1i);
		}
		let t39 = clt_r(x6, t34);
		let t40 = t33 & t39;
		let mut t41: R<2> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47 = t46 * x6;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, t40);
			let t52 = i2e072b96e0843f13(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = bsl_r(t40, t52, t41);
		}
		t33 = t33 & t41;
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = x6 - t33;
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55 = clt_r(x8, x6);
		t54 = t54 & t55;
		if !any(&t54) { break; }
		let t56 = cne_r(x8, t11);
		let t57 = ix_on(t54, t2);
		let t58 = ld_u64(x1b as *const u8, t57, 64);
		let t59 = ix_on(t54, t2);
		let t60 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t59, 64);
		let t61 = splat(4u32);
		let t62 = t61 * x8;
		let t63 = t60 + t62;
		let t64: R<2> = lo(t63);
		let t65 = t58 + cat_w(t64, Z2);
		let t66 = lda_u32(t65, t54);
		let t67 = ceq_r(t66, t1);
		let t68 = t56 & t67;
		let t69 = t54 & t68;
		{
			let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t69, t70, res);
			live = live & !t69;
		}
		let t71 = t54 & live;
		let t72 = x8 + t1;
		let t73 = x8;
		x8 = t72;
		t54 = t54 & live;
	}
	if any(&live) {
		let t74 = ix_on(live, t12);
		let t75 = ld_u64(x0b as *const u8, t74, 48);
		let t76 = ix_on(live, t12);
		let t77 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t76, 48);
		let t78 = ix_on(live, t12);
		let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 48);
		let t80 = icb6a1a6b7f22f2eb(l, lid0, live, t75, t77, t79, x4, x7, x3);
		let t81 = words2(live);
		for j in 0..8 { if t81[j] != 0 { core::ptr::copy(((t80.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		x10 = i5c84ccaafcb193ce(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t82 = live;
		loop {
			let t83 = splat(4294967295u32);
			let t84 = cne_r(x10, t83);
			t82 = t82 & t84;
			if !any(&t82) { break; }
			let t85 = ix_on(t82, t12);
			let t86 = ld_u64(x0b as *const u8, t85, 48);
			let t87 = ix_on(t82, t12);
			let t88 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t87, 48);
			x11 = ib22974c45b223b2c(l, lid0, t82, t86, t88, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t89 = t82;
			loop {
				let t90 = clt_r(x13, x6);
				let t91 = !x12;
				let t92 = t90 & t91;
				t89 = t89 & t92;
				if !any(&t89) { break; }
				let t93 = ix_on(t89, t2);
				let t94 = ld_u64(x1b as *const u8, t93, 64);
				let t95 = ix_on(t89, t2);
				let t96 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t95, 64);
				let t97 = splat(4u32);
				let t98 = t97 * x13;
				let t99 = t96 + t98;
				let t100: R<2> = lo(t99);
				let t101 = t94 + cat_w(t100, Z2);
				let t102 = lda_u32(t101, t89);
				let t103 = cne_r(t102, t1);
				let t104 = t89 & t103;
				let mut t105: R<2> = t103;
				if any(&t104) {
					let t106 = ix_on(t104, t2);
					let t107 = ld_u64(x1b as *const u8, t106, 64);
					let t108 = ix_on(t104, t2);
					let t109 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t108, 64);
					let t110 = t97 * x13;
					let t111 = t109 + t110;
					let t112: R<2> = lo(t111);
					let t113 = t107 + cat_w(t112, Z2);
					let t114 = lda_u32(t113, t104);
					let t115 = ie4a0f46a45b6f16d(l, lid0, t104, x0b, x0i, t114, x3);
					let t116 = eq64(t115, x11);
					t105 = bsl_r(t104, t116, t105);
				}
				x12 = bsl_r(t89, t105, x12);
				let t117 = t89 & live;
				let t118 = x13;
				x13 = x13 - t117;
			}
			let t119 = !x12;
			let t120 = t82 & t119;
			{
				let t121 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t120, t121, res);
				live = live & !t120;
			}
			let t122 = t82 & live;
			x10 = i5c84ccaafcb193ce(l, lid0, t122, x9.as_mut_ptr() as *const u8, 0u32);
			t82 = t82 & live;
		}
		if any(&live) {
			let t123 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t123, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_down`.
#[inline]
pub(super) unsafe fn i4de9470dc72e4c0a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	res = x0 != 6u32;
	return res;
}

/// `enc_region`.
pub(super) unsafe fn i4e0b5e16c8068612(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(x1);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x6);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2));
}

/// `rl`.
#[inline]
pub(super) unsafe fn i4e5e03d51a50f3d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn i4e86f360fea9c0f6(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i9fb51323be0dcd70(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `part_at`.
pub(super) unsafe fn i4e95350f6e635b18(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 24]; 8] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = x1 + t14;
	let t16 = t5 * t15;
	let t17 = t13 + t16;
	let t18: R<2> = lo(t17);
	let t19 = t11 + cat_w(t18, Z2);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24 = t5 * x2_0;
	let t25 = t23 + t24;
	let t26: R<2> = lo(t25);
	let t27 = t21 + cat_w(t26, Z2);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32 = t5 * x2_4;
	let t33 = t31 + t32;
	let t34: R<2> = lo(t33);
	let t35 = t29 + cat_w(t34, Z2);
	let t36 = lda_u32(t35, live);
	x2_12 = t36 - x2_8;
	let t37 = x2_4 - x2_0;
	x2_16 = t37 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t38 = [[0u8; 24]; 8];
	let t39 = words2(x2_0);
	let t40 = words2(x2_4);
	let t41 = words2(x2_8);
	let t42 = words2(x2_12);
	let t43 = words2(x2_16);
	let t44 = words2(x2_20);
	for j in 0..8 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..8 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `i128_line`.
pub(super) unsafe fn i4e9a4694a0dd4863(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> [[u8; 16]; 8] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z4; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0: R<2> = lo(x0);
	x2 = cat_w(t0, Z2) * x1;
	let t1 = cat_w(lo(x0), Z2);
	let t2 = i384f727807f98c14(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = cat_w(lo(x0), Z2);
		t4 = bsl_w(t5, t7, t4);
	}
	{
		let t8 = splat64(0u64);
		t4 = bsl_w(t6, t8, t4);
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 8];
	let t12 = words4(x4_0);
	let t13 = words4(x4_8);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `probe_bound`.
pub(super) unsafe fn i4eb89168789320d9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z2; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 200);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x2, t4);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ief9a5e5d927dcf60(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = t12 - t14;
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = bsl_r(t3, t16, x2);
		let t17 = words2(t3);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
		let t18 = ceq_r(x5, t0);
		let t19 = t3 & t18;
		if any(&t19) {
			t6 = t6 | t19;
		}
		let t20: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23 = tst_r(t22, t22);
			let t24 = t20 & t23;
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
				let t27 = cne_r(t26, t0);
				let mut t28 = Z4;
				let t29 = t24 & t27;
				let t30 = t24 & !t27;
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<2>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = regs2(t35);
					} else {
						let t38: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t39: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = icf0024cbfeca44f8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44 = t43 * t33;
					let t45 = splat(648u32);
					let t46 = t45 + t44;
					let t47: R<2> = lo(t46);
					let t48 = t32 + cat_w(t47, Z2);
					let t49 = lda_u64(t48, t29);
					t28 = bsl_w(t29, t49, t28);
				}
				{
					let t50 = splat64(0u64);
					t28 = bsl_w(t30, t50, t28);
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52 = t24 & t51;
				if any(&t52) {
					let t53 = x1 + x5;
					x1 = bsl_r(t52, t53, x1);
					t6 = t6 | t52;
				}
				let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t24[r], live[r]), t6[r])));
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<4>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = words4(x6);
						let t61 = words2(x7);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[8 + j] = (t65 >> 32) as u32;
						}
						t58 = regs4(t62);
					} else {
						t58 = ib9319917d47ffa77(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<4>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 16];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[8 + j] = (t73 >> 32) as u32;
						}
						t68 = regs4(t70);
					} else {
						let t74: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t75: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = i67f0783701390ef3(l, lid0, t54, t78, 0u32);
					}
					let t79: R<2>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = words4(t68);
						let t82 = words2(x7);
						let mut t83 = [0u32; 8];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = regs2(t83);
					} else {
						t79 = i6d69a71eb8b38c81(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87 = t86 * t79;
					let t88: R<2> = lo(t87);
					let t89 = x6 + cat_w(t88, Z2);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92 = cne_r(x9, t0);
						t91 = t91 & t92;
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95 = t94 + x9;
						let t96 = splat(1u32);
						let t97 = t95 - t96;
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 200);
						let t100: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t101: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = ifc126db09d5a6d0f(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107 = ceq_r(t105, t106);
						let t108 = t91 & t107;
						let mut t109: R<2> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112 = t111 + x9;
							let t113 = t112 - t96;
							let t114: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
							let t115: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = iad4a8e556baae0a9(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120 = !t119;
							t109 = bsl_r(t108, t120, t109);
						}
						let t121 = t91 & t109;
						{
							let t122 = x1;
							x1 = x1 - t121;
						}
						let t123 = t91 & live;
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126 = x9 - t96;
							let t127 = t86 * t126;
							let t128: R<2> = lo(t127);
							let t129 = x8 + cat_w(t128, Z2);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = bsl_r(t123, t131, x9);
						}
					}
					t6 = t6 | t54;
				}
			}
			let t132: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t6[r])));
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 200);
				let t135 = cne_r(t134, t0);
				let t136 = t132 & t135;
				let mut t137: R<2> = t135;
				if any(&t136) {
					let t138: R<2>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = words2(x4);
						let mut t141 = [0u32; 8];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = regs2(t141);
					} else {
						t138 = id2f1b4138becb5c4(l, lid0, t136, x0b, x0i, x4);
					}
					let t144 = !t138;
					t137 = bsl_r(t136, t144, t137);
				}
				let t145 = t132 & t137;
				if any(&t145) {
					t6 = t6 | t145;
				}
				let t146: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t132[r], live[r]), t6[r])));
				if any(&t146) {
					let t147 = i52109012f3547e4f(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
					let t148 = t146 & t147;
					if any(&t148) {
						let t149 = ix_on(t148, t1);
						let t150 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t149, 200);
						let t151 = ix_on(t148, t1);
						let t152 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t151, 200);
						let t153 = t150 - t152;
						let t154 = x1 + t153;
						x1 = bsl_r(t148, t154, x1);
						t6 = t6 | t148;
					}
					let t155: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t146[r], live[r]), t6[r])));
					if any(&t155) {
						let t156 = ix_on(t155, t1);
						let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 200);
						let t158 = ceq_r(t157, t0);
						let t159 = t155 & t158;
						if any(&t159) {
							let t160 = x1 + x5;
							x1 = bsl_r(t159, t160, x1);
							t6 = t6 | t159;
						}
						let t161: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t155[r], live[r]), t6[r])));
						if any(&t161) {
							x10 = t0;
							let mut t162 = t161;
							loop {
								let t163 = ix_on(t162, t1);
								let t164 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t163, 200);
								let t165 = clt_r(x10, t164);
								let t166 = ix_on(t162, t10);
								let t167 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t166, 80);
								let t168 = clt_r(x10, t167);
								let t169 = t165 & t168;
								let t170 = t162 & t169;
								let mut t171: R<2> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t10);
									let t173 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t172, 80);
									let t174: R<2> = lo(x10);
									let t175 = t173 + cat_w(t174, Z2);
									let t176 = lda_u8(t175, t170);
									let t177: R<2>;
									let t178 = bits(&t170);
									if t178.count_ones() <= 2 {
										let t179 = words2(x10);
										let mut t180 = [0u32; 8];
										let mut t181 = t178;
										while t181 != 0 {
											let j = t181.trailing_zeros() as usize;
											t181 &= t181 - 1;
											let t182 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t179[j]);
											t180[j] = t182;
										}
										t177 = regs2(t180);
									} else {
										let t183: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t184: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t185 = cat_w(lo(t183), lo(t184));
										let t186 = splat64(x0b as usize as u64) + t185;
										let t187 = cat_w(lo(t186), hi(t186));
										t177 = icf0024cbfeca44f8(l, lid0, t170, t187, x10);
									}
									let t188 = ceq_r(t176, t177);
									t171 = bsl_r(t170, t188, t171);
								}
								t162 = t162 & t171;
								if !any(&t162) { break; }
								let t189 = x10;
								x10 = x10 - t162;
							}
							let t190 = ix_on(t161, t1);
							let t191 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t190, 200);
							let t192 = ceq_r(x10, t191);
							let t193 = t161 & t192;
							if any(&t193) {
								let t194 = ix_on(t193, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t194, 80);
								let t195 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t195, 80);
								let mut t196 = t193;
								loop {
									let t197 = clt_r(x11, x12);
									t196 = t196 & t197;
									if !any(&t196) { break; }
									let t198 = x11 + x12;
									x13 = R(core::array::from_fn(|r| vshlq_u32(t198[r], vdupq_n_s32(-1))));
									let t199: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t200: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t201 = cat_w(lo(t199), lo(t200));
									let t202 = splat64(x0b as usize as u64) + t201;
									let t203 = cat_w(lo(t202), hi(t202));
									let t204 = ifc126db09d5a6d0f(l, lid0, t196, t203, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t205 = splat(0i32 as u32);
									let t206: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t204[r]), vreinterpretq_s32_u32(t205[r]))));
									let t207 = t196 & t206;
									{
										let t208 = splat(1u32);
										let t209 = x13 + t208;
										x11 = bsl_r(t207, t209, x11);
									}
									let t210 = t196 & !t206;
									{
										x12 = bsl_r(t210, x13, x12);
									}
								}
								x14 = x11;
								let t211 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t211, 80);
								let mut t212 = t193;
								loop {
									let t213 = clt_r(x11, x12);
									t212 = t212 & t213;
									if !any(&t212) { break; }
									let t214 = x11 + x12;
									x15 = R(core::array::from_fn(|r| vshlq_u32(t214[r], vdupq_n_s32(-1))));
									let t215: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t216: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t217 = cat_w(lo(t215), lo(t216));
									let t218 = splat64(x0b as usize as u64) + t217;
									let t219 = cat_w(lo(t218), hi(t218));
									let t220 = ifc126db09d5a6d0f(l, lid0, t212, t219, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t221 = splat(0i32 as u32);
									let t222: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t220[r]), vreinterpretq_s32_u32(t221[r]))));
									let t223 = t212 & t222;
									{
										let t224 = splat(1u32);
										let t225 = x15 + t224;
										x11 = bsl_r(t223, t225, x11);
									}
									let t226 = t212 & !t222;
									{
										x12 = bsl_r(t226, x15, x12);
									}
								}
								let t227 = x11 - x14;
								let t228 = x1 + t227;
								x1 = bsl_r(t193, t228, x1);
								t6 = t6 | t193;
							}
							let t229: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t6[r])));
							if any(&t229) {
								x16 = t4;
								x17 = 0u32;
								let t230: R<2>;
								let t231 = bits(&t229);
								if t231.count_ones() <= 2 {
									let mut t232 = [0u32; 8];
									let mut t233 = t231;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t235 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t234);
										t232[j] = t235;
									}
									t230 = regs2(t232);
								} else {
									t230 = if0d8b5b59f0be40f(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t230;
								let mut t236 = t229;
								loop {
									let t237 = splat(x17);
									let t238 = clt_r(t237, x18);
									let t239 = ceq_r(x16, t4);
									let t240 = t238 & t239;
									t236 = t236 & t240;
									if !any(&t236) { break; }
									let mut t241 = Z2;
									let t242: R<4>;
									let t243 = bits(&t236);
									if t243.count_ones() <= 2 {
										let mut t244 = [0u32; 16];
										let mut t245 = t243;
										while t245 != 0 {
											let j = t245.trailing_zeros() as usize;
											t245 &= t245 - 1;
											let t246: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t247 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t246, x17);
											let t248: u64 = t247 as usize as u64;
											t244[j] = t248 as u32;
											t244[8 + j] = (t248 >> 32) as u32;
										}
										t242 = regs4(t244);
									} else {
										t242 = ia40b53429d39a233(l, lid0, t236, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t242;
									let t249 = addrs_w(x19, t236);
									let t250 = x19 + splat64(4u64);
									let t251: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add(4u64 as u64 as usize));
									let t252 = ldj_u32(|j| (t251[j] as *const u8) as *const u8);
									let t253 = splat(2u32);
									let t254 = ceq_r(t252, t253);
									let t255 = x19 + splat64(0u64);
									let t256: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add(0u64 as u64 as usize));
									let t257 = ldj_u32(|j| (t256[j] as *const u8) as *const u8);
									let t258 = ix_on(t236, t1);
									let t259 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t258, 200);
									let t260 = cge_r(t257, t259);
									x20 = t254 & t260;
									x21 = 0u32;
									let mut t261 = t236;
									loop {
										let t262 = ix_on(t261, t1);
										let t263 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t262, 200);
										let t264 = splat(x21);
										let t265 = clt_r(t264, t263);
										let t266 = t265 & x20;
										t261 = t261 & t266;
										if !any(&t261) { break; }
										let t267: R<2>;
										let t268 = bits(&t261);
										if t268.count_ones() <= 2 {
											let t269 = words4(x19);
											let mut t270 = [0u32; 8];
											let mut t271 = t268;
											while t271 != 0 {
												let j = t271.trailing_zeros() as usize;
												t271 &= t271 - 1;
												let t272 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t269[8 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, x21);
												t270[j] = t272;
											}
											t267 = regs2(t270);
										} else {
											let t273 = splat(x21);
											t267 = ifb0d6a70d95b3f3a(l, lid0, t261, x19, t273);
										}
										let t274: R<2>;
										let t275 = bits(&t261);
										if t275.count_ones() <= 2 {
											let mut t276 = [0u32; 8];
											let mut t277 = t275;
											while t277 != 0 {
												let j = t277.trailing_zeros() as usize;
												t277 &= t277 - 1;
												let t278 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t276[j] = t278;
											}
											t274 = regs2(t276);
										} else {
											let t279: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t280: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t281 = cat_w(lo(t279), lo(t280));
											let t282 = splat64(x0b as usize as u64) + t281;
											let t283 = cat_w(lo(t282), hi(t282));
											let t284 = splat(x21);
											t274 = icf0024cbfeca44f8(l, lid0, t261, t283, t284);
										}
										let t285 = ceq_r(t267, t274);
										x20 = bsl_r(t261, t285, x20);
										let t286 = t261 & live;
										let t287 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t288 = !x20;
									let t289 = t236 & t288;
									if any(&t289) {
										t241 = t241 | t289;
									}
									let t290: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t236[r], live[r]), t241[r])));
									if any(&t290) {
										let t291: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t292: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t293 = cat_w(lo(t291), lo(t292));
										let t294 = splat64(x0b as usize as u64) + t293;
										let t295 = cat_w(lo(t294), hi(t294));
										i861a343857d6449d(l, lid0, t290, t295, x19);
										let t296 = ix_on(t290, t1);
										let t297 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t296, 200);
										let t298 = ix_on(t290, t1);
										let t299 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t298, 200);
										let t300 = t297 - t299;
										x16 = bsl_r(t290, t300, x16);
									}
									let t301 = t236 & live;
									let t302 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t303 = ceq_r(x16, t4);
								let t304 = ix_on(t229, t1);
								let t305 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t304, 200);
								let t306 = splat(1u32);
								let t307 = ceq_r(t305, t306);
								let t308 = t303 & t307;
								let t309 = ix_on(t229, t10);
								let t310 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t309, 80);
								let t311 = ne64(t310, splat64(0u64));
								let t312 = t308 & t311;
								let t313 = ix_on(t229, t10);
								let t314 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t313, 80);
								let t315 = splat(2u32);
								let t316 = cne_r(t314, t315);
								let t317 = t312 & t316;
								let t318 = t229 & t317;
								if any(&t318) {
									let t319 = ix_on(t318, t10);
									let t320 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t319, 80);
									let t321: R<2>;
									let t322 = bits(&t318);
									if t322.count_ones() <= 2 {
										let mut t323 = [0u32; 8];
										let mut t324 = t322;
										while t324 != 0 {
											let j = t324.trailing_zeros() as usize;
											t324 &= t324 - 1;
											let t325 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t323[j] = t325;
										}
										t321 = regs2(t323);
									} else {
										let t326: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t327: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t328 = cat_w(lo(t326), lo(t327));
										let t329 = splat64(x0b as usize as u64) + t328;
										let t330 = cat_w(lo(t329), hi(t329));
										t321 = icf0024cbfeca44f8(l, lid0, t318, t330, t0);
									}
									let t331: R<4>;
									let t332 = bits(&t318);
									if t332.count_ones() <= 2 {
										let t333 = words4(t320);
										let t334 = words2(t321);
										let mut t335 = [0u32; 16];
										let mut t336 = t332;
										while t336 != 0 {
											let j = t336.trailing_zeros() as usize;
											t336 &= t336 - 1;
											let t337 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t333[8 + j] as u64) << 32 | t333[j] as u64) as usize as *const u8, t334[j]);
											let t338: u64 = t337 as usize as u64;
											t335[j] = t338 as u32;
											t335[8 + j] = (t338 >> 32) as u32;
										}
										t331 = regs4(t335);
									} else {
										t331 = i36d67f34075042e9(l, lid0, t318, t320, t321);
									}
									x22 = t331;
									let t339 = addrs_w(x22, t318);
									let t340 = ne64(x22, splat64(0u64));
									let t341 = t318 & t340;
									if any(&t341) {
										let t342: R<4>;
										let t343 = bits(&t341);
										if t343.count_ones() <= 2 {
											let mut t344 = [0u32; 16];
											let mut t345 = t343;
											while t345 != 0 {
												let j = t345.trailing_zeros() as usize;
												t345 &= t345 - 1;
												let t346 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t347: u64 = t346 as u64;
												t344[j] = t347 as u32;
												t344[8 + j] = (t347 >> 32) as u32;
											}
											t342 = regs4(t344);
										} else {
											let t348: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t349: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t350 = cat_w(lo(t348), lo(t349));
											let t351 = splat64(x0b as usize as u64) + t350;
											let t352 = cat_w(lo(t351), hi(t351));
											t342 = i67f0783701390ef3(l, lid0, t341, t352, 0u32);
										}
										let t353 = i581794477f5ef7a3(l, lid0, t341, x22, t342);
										let t354 = ix_on(t341, t10);
										let t355 = ld_u32((t353.as_ptr() as *const u8) as *const u8, t354, 8);
										x23_0 = bsl_r(t341, t355, x23_0);
										let t356 = ix_on(t341, t10);
										let t357 = ld_u32((t353.as_ptr() as *const u8).wrapping_add(4) as *const u8, t356, 8);
										x23_4 = bsl_r(t341, t357, x23_4);
										let t358 = x23_4 - x23_0;
										x16 = bsl_r(t341, t358, x16);
									}
								}
								x24 = 0u32;
								let t359: R<2>;
								let t360 = bits(&t229);
								if t360.count_ones() <= 2 {
									let mut t361 = [0u32; 8];
									let mut t362 = t360;
									while t362 != 0 {
										let j = t362.trailing_zeros() as usize;
										t362 &= t362 - 1;
										let t363: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t364 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t363);
										t361[j] = t364;
									}
									t359 = regs2(t361);
								} else {
									t359 = if0d8b5b59f0be40f(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t359;
								let mut t365 = t229;
								loop {
									let t366 = splat(x24);
									let t367 = clt_r(t366, x25);
									let t368 = ceq_r(x16, t4);
									let t369 = t367 & t368;
									t365 = t365 & t369;
									if !any(&t365) { break; }
									let mut t370 = Z2;
									let t371: R<4>;
									let t372 = bits(&t365);
									if t372.count_ones() <= 2 {
										let mut t373 = [0u32; 16];
										let mut t374 = t372;
										while t374 != 0 {
											let j = t374.trailing_zeros() as usize;
											t374 &= t374 - 1;
											let t375: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t376 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t375, x24);
											let t377: u64 = t376 as usize as u64;
											t373[j] = t377 as u32;
											t373[8 + j] = (t377 >> 32) as u32;
										}
										t371 = regs4(t373);
									} else {
										t371 = ia40b53429d39a233(l, lid0, t365, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t371;
									let t378 = addrs_w(x26, t365);
									let t379 = x26 + splat64(4u64);
									let t380: [usize; 8] = core::array::from_fn(|j| t378[j].wrapping_add(4u64 as u64 as usize));
									let t381 = ldj_u32(|j| (t380[j] as *const u8) as *const u8);
									let t382 = ceq_r(t381, t0);
									let t383 = x26 + splat64(0u64);
									let t384: [usize; 8] = core::array::from_fn(|j| t378[j].wrapping_add(0u64 as u64 as usize));
									let t385 = ldj_u32(|j| (t384[j] as *const u8) as *const u8);
									let t386 = ix_on(t365, t1);
									let t387 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t386, 200);
									let t388 = ceq_r(t385, t387);
									x27 = t382 & t388;
									x28 = 0u32;
									let mut t389 = t365;
									loop {
										let t390 = ix_on(t389, t1);
										let t391 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t390, 200);
										let t392 = splat(x28);
										let t393 = clt_r(t392, t391);
										let t394 = t393 & x27;
										t389 = t389 & t394;
										if !any(&t389) { break; }
										let t395: R<2>;
										let t396 = bits(&t389);
										if t396.count_ones() <= 2 {
											let t397 = words4(x26);
											let mut t398 = [0u32; 8];
											let mut t399 = t396;
											while t399 != 0 {
												let j = t399.trailing_zeros() as usize;
												t399 &= t399 - 1;
												let t400 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t397[8 + j] as u64) << 32 | t397[j] as u64) as usize as *const u8, x28);
												t398[j] = t400;
											}
											t395 = regs2(t398);
										} else {
											let t401 = splat(x28);
											t395 = ifb0d6a70d95b3f3a(l, lid0, t389, x26, t401);
										}
										let t402: R<2>;
										let t403 = bits(&t389);
										if t403.count_ones() <= 2 {
											let mut t404 = [0u32; 8];
											let mut t405 = t403;
											while t405 != 0 {
												let j = t405.trailing_zeros() as usize;
												t405 &= t405 - 1;
												let t406 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t404[j] = t406;
											}
											t402 = regs2(t404);
										} else {
											let t407: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t408: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t409 = cat_w(lo(t407), lo(t408));
											let t410 = splat64(x0b as usize as u64) + t409;
											let t411 = cat_w(lo(t410), hi(t410));
											let t412 = splat(x28);
											t402 = icf0024cbfeca44f8(l, lid0, t389, t411, t412);
										}
										let t413 = ceq_r(t395, t402);
										x27 = bsl_r(t389, t413, x27);
										let t414 = t389 & live;
										let t415 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t416 = !x27;
									let t417 = t365 & t416;
									if any(&t417) {
										t370 = t370 | t417;
									}
									let t418: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t365[r], live[r]), t370[r])));
									if any(&t418) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t419 = t418;
										loop {
											let t420 = ix_on(t419, t1);
											let t421 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t420, 200);
											let t422 = splat(x30);
											let t423 = clt_r(t422, t421);
											t419 = t419 & t423;
											if !any(&t419) { break; }
											let t424 = ix_on(t419, t10);
											let t425 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t424, 80);
											let t426: R<4>;
											let t427 = bits(&t419);
											if t427.count_ones() <= 2 {
												let mut t428 = [0u32; 16];
												let mut t429 = t427;
												while t429 != 0 {
													let j = t429.trailing_zeros() as usize;
													t429 &= t429 - 1;
													let t430 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t431: u64 = t430 as u64;
													t428[j] = t431 as u32;
													t428[8 + j] = (t431 >> 32) as u32;
												}
												t426 = regs4(t428);
											} else {
												let t432: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
												let t433: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
												let t434 = cat_w(lo(t432), lo(t433));
												let t435 = splat64(x0b as usize as u64) + t434;
												let t436 = cat_w(lo(t435), hi(t435));
												t426 = i67f0783701390ef3(l, lid0, t419, t436, x30);
											}
											let t437: R<4>;
											let t438 = bits(&t419);
											if t438.count_ones() <= 2 {
												let t439 = words4(t425);
												let t440 = words4(x29);
												let t441 = words4(t426);
												let mut t442 = [0u32; 16];
												let mut t443 = t438;
												while t443 != 0 {
													let j = t443.trailing_zeros() as usize;
													t443 &= t443 - 1;
													let t444 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t439[8 + j] as u64) << 32 | t439[j] as u64) as usize as *const u8, 0u32, (t440[8 + j] as u64) << 32 | t440[j] as u64, (t441[8 + j] as u64) << 32 | t441[j] as u64);
													let t445: u64 = t444;
													t442[j] = t445 as u32;
													t442[8 + j] = (t445 >> 32) as u32;
												}
												t437 = regs4(t442);
											} else {
												t437 = icc0936314fd6ce59(l, lid0, t419, t425, 0u32, x29, t426);
											}
											x29 = bsl_w(t419, t437, x29);
											let t446 = t419 & live;
											let t447 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t448 = ix_on(t418, t10);
										let t449 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t448, 80);
										let t450: R<4>;
										let t451 = bits(&t418);
										if t451.count_ones() <= 2 {
											let t452 = words4(t449);
											let t453 = words4(x29);
											let mut t454 = [0u32; 16];
											let mut t455 = t451;
											while t455 != 0 {
												let j = t455.trailing_zeros() as usize;
												t455 &= t455 - 1;
												let t456 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t452[8 + j] as u64) << 32 | t452[j] as u64) as usize as *const u8, 0u32, x24, (t453[8 + j] as u64) << 32 | t453[j] as u64);
												let t457: u64 = t456;
												t454[j] = t457 as u32;
												t454[8 + j] = (t457 >> 32) as u32;
											}
											t450 = regs4(t454);
										} else {
											t450 = i121ee0d20bc50bf1(l, lid0, t418, t449, 0u32, x24, x29);
										}
										let t458: R<2> = lo(t450);
										x16 = bsl_r(t418, t458, x16);
									}
									let t459 = t365 & live;
									let t460 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t461 = ceq_r(x16, t4);
								let mut t462 = Z2;
								let t463 = t229 & t461;
								let t464 = t229 & !t461;
								{
									t462 = bsl_r(t463, x5, t462);
								}
								{
									t462 = bsl_r(t464, x16, t462);
								}
								let t465 = x1 + t462;
								x1 = bsl_r(t229, t465, x1);
							}
						}
					}
				}
			}
		}
		let t466 = t3 & live;
	}
	res = x1;
	return res;
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i4ec1fb4bc2bd3e9d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 29], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = icdbd63afadd22b3e(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `ukl_stc_window`.
pub(super) unsafe fn i4eeba803173490f2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `wv_counts`.
pub(super) unsafe fn i4f49256f8d20c8e1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = i76649c5a99dbdd2d(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x5, t0);
	let t2 = live & !t1;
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
				let t8 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3, 0u32);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i42df9b8a8d868343(l, lid0, t2, x2, x3, 0u32);
			t4 = splat(t9);
		}
		let t10 = ix_on(t2, t4);
		let t11 = ld_u32(x2 as *const u8, t10, 1);
		let t12: R<2>;
		let t13 = bits(&t2);
		if t13.count_ones() <= 2 {
			let t14 = words2(t11);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x0, t14[j], x4);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			let t19 = splat(x4);
			t12 = i72803df6c5acb82f(l, lid0, t2, t18, t11, t19);
		}
		let t20: R<2>;
		let t21 = bits(&t2);
		if t21.count_ones() <= 2 {
			let t22 = words2(t12);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t22[j]);
				t23[j] = if t25 { u32::MAX } else { 0 };
			}
			t20 = regs2(t23);
		} else {
			let t26 = splat64(x0 as usize as u64);
			t20 = ib20786128e90e4c4(l, lid0, t2, t26, t12);
		}
		let t27 = !t20;
		t3 = bsl_r(t2, t27, t3);
	}
	let t28 = live & t3;
	{
		res = bsl_r(t28, t0, res);
		live = live & !t28;
	}
	if any(&live) {
		let t29: R<2>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = words2(x5);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t31[j], 7u32);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			t29 = iac98e9ce7091c25a(l, lid0, live, t35, x5, 7u32);
		}
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `rec_a`.
#[inline]
pub(super) unsafe fn i4fb2673becf516c2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i4fb7f6b3b6655369(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ibddd6bdb488dd3d3(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `intern_hash_inner`.
pub(super) unsafe fn i4fd944972e1602cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x16: *const u8 = core::ptr::null();
	let [mut x14, mut x15] = [Z2; 2];
	let mut x17 = Z4;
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
		let t11 = i7f4ccdb4c2987d5b(l, lid0, live, arg0, arg1, arg2);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifcad5b58eb78c146(l, lid0, live, t12);
		let t14 = i32298452a094d025(l, lid0, live, t11.as_ptr(), t0);
		let t15 = Z2;
		x14 = t15;
		x15 = t15;
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t17, 56);
		let t19 = tst_r(t18, t18);
		let t20 = live & t19;
		if any(&t20) {
			let t21: R<4>;
			let t22 = bits(&t20);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 16];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t26 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t25);
					t23[j] = vgetq_lane_u32::<0>(t26[0]);
					t23[8 + j] = vgetq_lane_u32::<0>(t26[2]);
				}
				t21 = regs4(t23);
			} else {
				t21 = if13bdf5cd46a871b(l, lid0, t20, t14.as_ptr() as *const u8, 0u32);
			}
			let t27: R<2>;
			let t28 = bits(&t20);
			if t28.count_ones() <= 2 {
				let t29 = words4(t21);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t33 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t32, (t29[8 + j] as u64) << 32 | t29[j] as u64);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t27 = regs2(t30);
			} else {
				t27 = i3c61aab5cc6e7272(l, lid0, t20, t13.as_ptr(), t14.as_ptr() as *const u8, 0u32, t21);
			}
			x14 = bsl_r(t20, t27, x14);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(x14, t34);
			let t36 = t20 & t35;
			if any(&t36) {
				let t37 = ix_on(t36, t16);
				let t38 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t37, 56);
				let t39 = tst_r(t38, t38);
				let mut t40 = Z2;
				let t41 = t36 & t39;
				let t42 = t36 & !t39;
				{
					t40 = bsl_r(t41, t34, t40);
				}
				{
					let t43 = splat(4294967294u32);
					t40 = bsl_r(t42, t43, t40);
				}
				x14 = bsl_r(t36, t40, x14);
			}
		}
		let t44 = ix_on(live, t16);
		let t45 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t44, 56);
		let t46 = tst_r(t45, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48: R<4>;
			let t49 = bits(&t47);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t53 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t52);
					t50[j] = vgetq_lane_u32::<0>(t53[0]);
					t50[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t50);
			} else {
				t48 = if13bdf5cd46a871b(l, lid0, t47, (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			}
			let t54: R<2>;
			let t55 = bits(&t47);
			if t55.count_ones() <= 2 {
				let t56 = words4(t48);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t60 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t13.as_ptr(), t59, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = regs2(t57);
			} else {
				t54 = i3c61aab5cc6e7272(l, lid0, t47, t13.as_ptr(), (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t48);
			}
			x15 = bsl_r(t47, t54, x15);
			let t61 = splat(4294967295u32);
			let t62 = ceq_r(x15, t61);
			let t63 = t47 & t62;
			{
				x15 = bsl_r(t63, t61, x15);
			}
		}
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t64 = splat64(t11.as_ptr() as usize as u64);
		x17 = icfb064eb423a1332(l, lid0, live, t64, t0);
		let t65 = cat_w(live, live);
		let t66 = x17 & t65;
		let t67 = splat64(x16 as usize as u64) + t66;
		sta_u32(t67, live, x14);
		let t68 = x17 + splat64(4u64);
		let t69 = cat_w(live, live);
		let t70 = t68 & t69;
		let t71 = splat64(x16 as usize as u64) + t70;
		sta_u32(t71, live, x15);
	}
}

/// `own_live`.
pub(super) unsafe fn i4ffa883fc754e496(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i456c95713523fd2f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ib73db6aaa2da783c(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = if1ec18b7a096dad7(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i4ffaa5eee5fc2c74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4 = words2(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `clif_rows_at`.
pub(super) unsafe fn i5017dbf7737d8b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i20806e5a1a1214f9(l, lid0, live, t4, x4, t5);
	x9 = id08793eb1f8b5ee0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

