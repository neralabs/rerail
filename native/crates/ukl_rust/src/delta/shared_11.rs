//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `st_arity`.
#[inline]
pub(super) unsafe fn i39bde8eeb991a296(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_char`.
pub(super) unsafe fn i39de85c81bc55f60(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = t3 & t5;
	res = t1 | t6;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn i39eb7ea86864fd13(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u64).write_unaligned(x2);
	} else {
		i4eeba803173490f2(l, lid0, live, x0, x1, x2, 64u32);
	}
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn i3a06763ae267fcc1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `ic_line`.
pub(super) unsafe fn i3a0e1f38775a9b72(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1: R<2> = lo(x0);
	let t2: R<2> = lo(t0);
	x2 = cat_w(t1, Z2) * cat_w(t2, Z2);
	let t3 = sar64(x1, 32i64 as u32);
	let t4: R<2> = lo(x0);
	x3 = cat_w(t4, Z2) * t3;
	let t5 = shl64(x3, 16u64 as u32);
	let t6 = shr64(x2, 16u64 as u32);
	res = t5 + t6;
	return res;
}

/// `delta_r64`.
pub(super) unsafe fn i3a52d9956e9e5791(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[2]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t2xl.as_mut_ptr().add(4), t0[1]); vst1q_u32(t2xh.as_mut_ptr().add(4), t0[3]); vst1q_u32(t2yl.as_mut_ptr().add(4), t1[1]); vst1q_u32(t2yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<2> = R([vld1q_u32(t2xl.as_ptr().add(0)), vld1q_u32(t2xl.as_ptr().add(4))]);
	let t4: R<2> = R([vld1q_u32(t2xh.as_ptr().add(0)), vld1q_u32(t2xh.as_ptr().add(4))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn i3a66735e65fecdee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = cne_r(t1, x2);
	let t3 = splat(4u32);
	let t4 = x1 + t3;
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x0 as *const u8, t5, 1);
	let t7 = splat(x3);
	let t8 = cne_r(t6, t7);
	let t9 = t2 | t8;
	let t10 = live & t9;
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		x5 = 0u32;
		let mut t12 = live;
		loop {
			let t13 = splat(if x5 < x3 { u32::MAX } else { 0 });
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14: R<2>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = words2(x1);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i94d9672ba2518313(l, lid0, splat(u32::MAX), x0, t16[j], x5);
					t17[j] = t19;
				}
				t14 = regs2(t17);
			} else {
				t14 = i28613eb775501e71(l, lid0, t12, x0, x1, x5);
			}
			let t20 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = cne_r(t14, t20);
			let t22 = t12 & t21;
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t22, t23, res);
				live = live & !t22;
			}
			let t24 = t12 & live;
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = t12 & live;
		}
		if any(&live) {
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t26, res);
			live = live & !live;
		}
	}
	res
}

/// `state_live`.
pub(super) unsafe fn i3a6737fe9119ad83(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ib18d3d1961d02e55(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = idff13c028d62abc8(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `src_get`.
pub(super) unsafe fn i3a8f2c5af5c87a47(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i6f40dc79b0e1cf37(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = ia1f97d2d16374ae5(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z4;
	let t4 = live & x4;
	let t5 = live & !x4;
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = iae61a24e5c3a5235(l, lid0, t4, t6, t7, x3, t8);
		t3 = bsl_w(t4, t9, t3);
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i957de59efc1e4729(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = bsl_w(t5, t11, t3);
	}
	res = t3;
	return res;
}

/// `clif_bloom_may`.
pub(super) unsafe fn i3a94647ffd1fbc72(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x25, mut x28, mut x29] = [Z2; 18];
	let [mut x4, mut x5, mut x22, mut x23, mut x24] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x3 = t0;
	let t1 = splat64(0u64);
	x4 = t1;
	x5 = t1;
	x6 = t0;
	x3 = x1;
	x4 = x2;
	let t2 = splat(4u32);
	let t3 = x3 + t2;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x7 = lda_u32(t5, live);
	x5 = cat_w(lo(x7), Z2);
	let t6 = eq64(x5, splat64(0u64));
	x8 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t7 = splat(0i32 as u32);
	let t8 = cne_r(x8, t7);
	let t9 = live & t8;
	{
		x9 = 1u32;
		x10 = x9;
		let t10 = splat(x10);
		x6 = bsl_r(t9, t10, x6);
	}
	let t11 = live & !t8;
	{
		let t12 = shr64(x4, 32u64 as u32);
		x11 = lo(t12);
		let t13: R<2> = lo(x5);
		let t14 = splat(18446744073709551615u64 as u32);
		x12 = t13 + t14;
		x13 = x11 & x12;
		let t15: R<2> = lo(x3);
		let t16 = x0 + cat_w(t15, Z2);
		x14 = lda_u32(t16, t11);
		x15 = x14;
		x16 = x3 + t0;
		let t17 = splat(18446744073709551608u64 as u32);
		x17 = x16 & t17;
		let t18 = splat(8u32);
		x18 = x15 * t18;
		x19 = x17 + x18;
		let t19: R<2>;
		if ((3u32) < (32u32)) {
			t19 = R(core::array::from_fn(|r| vshlq_u32(x13[r], vdupq_n_s32((3u32 & 31) as i32))));
		} else {
			t19 = t0;
		}
		x20 = t19;
		x21 = x19 + x20;
		let t20: R<2> = lo(x21);
		let t21 = x0 + cat_w(t20, Z2);
		x22 = lda_u64(t21, t11);
		let t22: R<4>;
		let t23 = bits(&t11);
		if t23.count_ones() <= 2 {
			let t24 = words4(x0);
			let t25 = words2(x3);
			let t26 = words4(x4);
			let mut t27 = [0u32; 16];
			let mut t28 = t23;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ibbfc0a44cf8a69a5(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], (t26[8 + j] as u64) << 32 | t26[j] as u64);
				let t30: u64 = t29;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t22 = regs4(t27);
		} else {
			t22 = ic8a967ae038bc584(l, lid0, t11, x0, x3, x4);
		}
		x23 = t22;
		x24 = x22 & x23;
		let t31 = eq64(x24, x23);
		x25 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r])));
		x26 = 1u32;
		x27 = 0u32;
		let t32 = cne_r(x25, t7);
		let mut t33 = Z2;
		let t34 = t11 & t32;
		let t35 = t11 & !t32;
		{
			let t36 = splat(x26);
			t33 = bsl_r(t34, t36, t33);
		}
		{
			let t37 = splat(x27);
			t33 = bsl_r(t35, t37, t33);
		}
		x28 = t33;
		x29 = x28;
		x6 = bsl_r(t11, x29, x6);
	}
	res = x6;
	return res;
}

/// `runs_sign`.
pub(super) unsafe fn i3a9a1e2bf6fa96be(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `wv_is_end`.
#[inline]
pub(super) unsafe fn i3abc32d4dd4c7f9e(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 8u32;
	}
	res = t0;
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
pub(super) unsafe fn i3acc2bfc51a32756(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `po_cols`.
pub(super) unsafe fn i3ad5e87615cef571(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: &mut R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13] = [Z2; 7];
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = i56d35e1a02ec3337(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(1u32);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x9);
		let t4 = clt_r(t3, x8);
		let t5 = splat(if x9 < 16u32 { u32::MAX } else { 0 });
		let t6 = t4 & t5;
		t2 = t2 & t6;
		if !any(&t2) { break; }
		x11 = ia4151bab9418d695(l, lid0, t2, x0, x1b, x1i, x2, x9, &mut x10);
		let t7 = splat(4u32);
		let t8 = ceq_r(x11, t7);
		let t9 = splat(5u32);
		let t10 = ceq_r(x11, t9);
		let t11 = t8 | t10;
		let t12 = t2 & t11;
		{
			let t13 = splat(1u32.wrapping_shl(x9 as u32));
			let t14 = x5 | t13;
			x5 = bsl_r(t12, t14, x5);
		}
		let t15 = t2 & !t11;
		if any(&t15) {
			let t16 = ceq_r(x11, t1);
			let t17 = t15 & t16;
			let mut t18: R<2> = t16;
			if any(&t17) {
				let t19 = ia0daabd5d1522c3f(l, lid0, t17, x0, x1b, x1i, x10, x3);
				t18 = bsl_r(t17, t19, t18);
			}
			let t20 = t15 & t18;
			{
				let t21 = splat(1u32.wrapping_shl(x9 as u32));
				let t22 = x5 | t21;
				x5 = bsl_r(t20, t22, x5);
			}
			let t23 = t15 & !t18;
			{
				let t24 = ceq_r(x11, t1);
				let t25 = t23 & t24;
				{
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t0, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				}
				let t26 = t23 & !t24;
				{
					let t27 = splat(6u32);
					let t28 = ceq_r(x11, t27);
					let t29 = t26 & t28;
					{
						let t30 = splat(1u32.wrapping_shl(x9 as u32));
						let t31 = x6 | t30;
						x6 = bsl_r(t29, t31, x6);
					}
					let t32 = t26 & !t28;
					{
						let t33 = ceq_r(x11, t0);
						let t34 = splat(x9.wrapping_add(1u32));
						let t35 = clt_r(t34, x8);
						let t36 = t33 & t35;
						let t37 = t32 & t36;
						{
							x7 = bsl_r(t37, t1, x7);
						}
					}
				}
			}
		}
		let t38 = t2 & live;
		let t39 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t40 = id6083e0096e6dcb3(l, lid0, live, x0, x1b, x1i, x2);
	let t41 = iota(x1i);
	let t42 = ix_on(live, t41);
	let t43 = ld_u64(x1b as *const u8, t42, 128);
	let t44 = i655228825d41843c(l, lid0, live, t43, 27u32);
	let t45 = eq64(t40, t44);
	let t46 = live & t45;
	if any(&t46) {
		let t47 = ceq_r(x7, t0);
		let t48 = t46 & t47;
		let mut t49: R<2> = t47;
		if any(&t48) {
			let t50 = ix_on(t48, t41);
			let t51 = ld_u64(x1b as *const u8, t50, 128);
			let t52 = iecaf5ad5d1874416(l, lid0, t48, x0, x1b, x1i, x2);
			let t53 = i29daff6d4536f9e5(l, lid0, t48, t51, t52, x8, x5, x6, &mut x12);
			let t54 = splat(4294967295u32);
			let t55 = cne_r(t53, t54);
			t49 = bsl_r(t48, t55, t49);
		}
		let mut t56 = Z2;
		let t57 = t46 & t49;
		let t58 = t46 & !t49;
		{
			t56 = bsl_r(t57, t1, t56);
		}
		{
			t56 = bsl_r(t58, t0, t56);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t46, t56, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	}
	x13 = i7736f6dab0564665(l, lid0, live, x0, x1b, x1i, x2, x3);
	let t59 = splat(2u32);
	let t60 = cne_r(x13, t59);
	let t61 = live & t60;
	{
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t61, x13, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	}
	res = x5;
	return res;
}

/// `house_header_items_inner`.
pub(super) unsafe fn i3b105768696aa451(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8fbfa98e84f40bab(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8fbfa98e84f40bab(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_reading`.
pub(super) unsafe fn i3b6dcec7d1957fdf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut [R<4>; 3]) -> R<2> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = i95b7b1a4dba09098(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 80);
		let t6 = id13ce6e0f4713fcd(l, lid0, t1, t5, x3, x4, &mut (*x2));
		t2 = bsl_r(t1, t6, t2);
	}
	res = t2;
	return res;
}

/// `pcol_whole`.
pub(super) unsafe fn i3bde4c6953c78b3b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i9429ea1a8ac414d9(l, lid0, live, t1, x1);
	let t2 = Z2;
	let t3 = ceq_r(x2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x3, t4);
	}
	if any(&t6) {
		let t7: R<2> = lo(x2);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<4>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = regs4(t14);
		} else {
			t10 = i9429ea1a8ac414d9(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = bsl_w(t6, t18, t4);
	}
	res = t4;
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
pub(super) unsafe fn i3beb80533c0f0d14(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_compare`.
pub(super) unsafe fn i3c463b17d7d43b4e(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = live & t1;
	{
		let t3 = eq64(x1, x2);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		let t5 = ceq_r(x0, t4);
		let t6 = live & t5;
		{
			let t7 = ne64(x1, x2);
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		if any(&live) {
			let t8 = splat(2u32);
			let t9 = ceq_r(x0, t8);
			let t10 = live & t9;
			{
				let t11 = lt64s(x1, x2);
				res = bsl_r(t10, t11, res);
				live = live & !t10;
			}
			if any(&live) {
				let t12 = splat(3u32);
				let t13 = ceq_r(x0, t12);
				let t14 = live & t13;
				{
					let t15 = ge64s(x2, x1);
					res = bsl_r(t14, t15, res);
					live = live & !t14;
				}
				if any(&live) {
					let t16 = splat(4u32);
					let t17 = ceq_r(x0, t16);
					let t18 = live & t17;
					{
						let t19 = lt64s(x2, x1);
						res = bsl_r(t18, t19, res);
						live = live & !t18;
					}
					if any(&live) {
						let t20 = ge64s(x1, x2);
						res = bsl_r(live, t20, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `ch_pv_binds`.
pub(super) unsafe fn i3c50722fd4bc3c81(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ia0f9e7cde2b8dff1(l, lid0, t2, x0, x1, x2b, x2i, x3);
		let t5 = splat(4294967295u32);
		let t6 = ceq_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	let t7 = live & t3;
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b as *const u8, t9, 56);
		let t11 = ix_on(t7, t8);
		let t12 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t13 = i6f846ffac2ebf84d(l, lid0, t7, x0, x1, t10, t12, x3, x4);
		res = bsl_r(t7, t13, res);
		live = live & !t7;
	}
	if any(&live) {
		x5 = 0u32;
		x6 = i35a848111d7b979d(l, lid0, live, x0, x1, x2b, x2i, x3);
		let mut t14 = live;
		loop {
			let t15 = splat(x5);
			let t16 = clt_r(t15, x6);
			t14 = t14 & t16;
			if !any(&t14) { break; }
			let t17 = splat(x5);
			let t18 = i9b13e915ac44866c(l, lid0, t14, x0, x1, x2b, x2i, x3, t17, &mut x7);
			let t19 = splat(1u32);
			let t20 = ceq_r(t18, t19);
			let t21 = eq64(x7, x4);
			let t22 = t20 & t21;
			let t23 = t14 & t22;
			{
				let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t23, t24, res);
				live = live & !t23;
			}
			let t25 = t14 & live;
			let t26 = x5;
			x5 = x5.wrapping_add(1u32);
			t14 = t14 & live;
		}
		if any(&live) {
			let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t27, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn i3c61aab5cc6e7272(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(56)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = i4abd0f1cd393db9f(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

/// `runs_net`.
#[inline]
pub(super) unsafe fn i3cb15ad2945a3dbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7cb0a6d71b7d99ed(l, lid0, live, x0, x1);
	res = i52b2d9e8950f5c65(l, lid0, live, x0, t0);
	return res;
}

/// `wn_vadd`.
pub(super) unsafe fn i3cb5c22d1b40162e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<4>, x6: R<2>) {
	let mut x7 = [[0u8; 136]; 8];
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64);
	x8 = i341be2a7d728cccc(l, lid0, live, t0, x1, x2, x4, 1i32 != 0, x5, x7.as_mut_ptr() as *const u8, 0u32);
	x9 = ib27756f799afaf3c(l, lid0, live, x0, 1u32, x3, x7.as_mut_ptr() as *const u8, 0u32, x8);
	let t1 = splat(8u32);
	let t2 = x9 + t1;
	let t3 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t4 = splat(8u32.wrapping_mul(t3.wrapping_add(1u32)));
	let t5 = t2 + t4;
	let t6 = words2(t5);
	stj_u32(live, x6, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
}

/// `state_count`.
pub(super) unsafe fn i3cc65493a606480b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: R<4>, x4: &mut R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x5, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x5);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t7[r])));
		let t9 = t0 & t8;
		if any(&t9) {
			let t10 = t4.as_ptr() as *const u8;
			let t11 = i95b7b1a4dba09098(l, lid0, t9, t10, 0u32, x2, &mut x7, &mut x8);
			let t12 = t9 & t11;
			let mut t13: R<2> = t11;
			if any(&t12) {
				let t14 = ix_on(t12, t5);
				let t15 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t14, 80);
				let t16 = iece433800b9eb6e9(l, lid0, t12, t15, x7, x8, x3, &mut (*x4));
				t13 = bsl_r(t12, t16, t13);
			}
			res = bsl_r(t9, t13, res);
			live = live & !t9;
		}
		let t17 = t0 & live;
		if any(&t17) {
			let t18 = ix_on(t17, t5);
			x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		}
		let t19 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `layer_part_of`.
pub(super) unsafe fn i3ce62223eb65716c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = id32b86ce211559fa(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ch_range_candidate`.
pub(super) unsafe fn i3d1f530a7b38cab8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25dfb0cd1e3e9af8(l, lid0, live, x0, x1);
	if !(t0) {
		res = 0u32;
		return res;
	}
	x3 = ib9586f6cc7133904(l, lid0, live, x0, x1);
	x6 = 1u32;
	't1: loop {
		let mut t2: bool = x6 <= x2;
		if t2 {
			t2 = x6 <= 7u32;
		}
		if !t2 { break; }
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) != (5u32)) {
			res = 0u32;
			return res;
		}
		let t3 = splat64(x0 as usize as u64);
		let t4 = splat(x1);
		let t5 = splat(x3);
		let t6 = i3da48f1230a6f698(l, lid0, live, t3, t4, t5, &mut x4, &mut x5);
		if t6 {
			res = x6;
			return res;
		}
		x3 = ib9586f6cc7133904(l, lid0, live, x0, x3);
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0u32;
	return res;
}

/// `enc_resid`.
pub(super) unsafe fn i3d2399c3f172273a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<4>) -> [[u8; 16]; 8] {
	let [mut x4_0, mut x5_0, mut x6_0, mut x4_8, mut x5_8, mut x6_8] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = i0caa3a6fe68377b0(l, lid0, live, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x4_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 16);
	let t3 = ix_on(live, t1);
	x4_8 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t3, 16);
	let t4 = i4e9a4694a0dd4863(l, lid0, live, x2, x3);
	let t5 = ix_on(live, t1);
	x5_0 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t5, 16);
	let t6 = ix_on(live, t1);
	x5_8 = ld_u64((t4.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 16);
	x6_0 = x4_0 + x5_0;
	let t7 = x4_8 + x5_8;
	let t8 = lt64(x6_0, x4_0);
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = Z2;
		t9 = bsl_r(t11, t13, t9);
	}
	let t14: R<2> = lo(t9);
	x6_8 = t7 + cat_w(t14, Z2);
	let t15 = i0caa3a6fe68377b0(l, lid0, live, x0);
	let mut t16 = [[0u8; 16]; 8];
	let t17 = words4(x6_0);
	let t18 = words4(x6_8);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t17[8 + j] as u64) << 32 | t17[j] as u64); (t16[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64); }
	let t19 = i7e40a0e4af61aa62(l, lid0, live, t15.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32);
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ch_lower`.
pub(super) unsafe fn i3d43b85d8c5bf4de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x32: u32 = 0;
	let mut x39: u32 = 0;
	let mut x42: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x63: u32 = 0;
	let mut x71: u32 = 0;
	let mut x84: u32 = 0;
	let mut x92: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x31, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x43, mut x44, mut x48, mut x50, mut x51, mut x56, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x65, mut x66, mut x67, mut x68, mut x69, mut x70, mut x72, mut x73, mut x74, mut x75, mut x76, mut x78, mut x79, mut x80, mut x81, mut x82, mut x83, mut x86, mut x87, mut x88, mut x89, mut x90, mut x91, mut x94, mut x95, mut x96, mut x97] = [Z2; 60];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x30, mut x33, mut x41, mut x52, mut x53, mut x54, mut x55, mut x64, mut x77, mut x85, mut x93] = [Z4; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(56))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(56))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i1c292bc388c3845a(l, lid0, live, x0, x1, x2, x3, t5);
	let t7 = !t6;
	let t8 = live & t7;
	{
		let t9 = Z2;
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		x9 = ld_u64((x8.as_mut_ptr() as *const u8) as *const u8, t10, 56);
		let t11 = ix_on(live, t0);
		x10 = ld_u64((x8.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t12 = ix_on(live, t0);
		x11 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t12, 56);
		x12 = ib360deddde8ce5f7(l, lid0, live, x0, x1, x9, x10);
		let t13: R<4>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 16];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t18 = ide2c36c4db0d1a54(l, lid0, x1, t17);
				let t19: u64 = t18 as u64;
				t15[j] = t19 as u32;
				t15[8 + j] = (t19 >> 32) as u32;
			}
			t13 = regs4(t15);
		} else {
			t13 = i51c9a20baecd7001(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t13;
		x14 = ie756332fb99b4538(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = i1faeeb107d76fb8c(l, lid0, x1, t24);
				t22[j] = t25;
			}
			t20 = regs2(t22);
		} else {
			t20 = i120fd7bd47484a35(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t20;
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t26 = regs4(t28);
		} else {
			let t32 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
			t26 = splat64(t32 as u64);
		}
		x16 = t26;
		let t33: R<4>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 16];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t33 = regs4(t35);
		} else {
			let t39 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
			t33 = splat64(t39 as u64);
		}
		x17 = t33;
		let t40: R<4>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[8 + j] = (t45 >> 32) as u32;
			}
			t40 = regs4(t42);
		} else {
			let t46 = i2d811dd0d40d6ed8(l, lid0, live, x1, 27u32);
			t40 = splat64(t46 as u64);
		}
		x18 = t40;
		let t47 = splat(4294967295u32);
		x19 = t47;
		let t48 = Z2;
		x20 = t48;
		x21 = 0u32;
		let mut t49 = live;
		loop {
			let t50 = splat(x21);
			let t51 = clt_r(t50, x11);
			t49 = t49 & t51;
			if !any(&t49) { break; }
			let t52 = splat64(x1 as usize as u64);
			let t53 = splat(x21);
			let t54 = ibf5c35ea65c5f29a(l, lid0, t49, x0, t52, x8.as_mut_ptr() as *const u8, 0u32, t53);
			let t55 = splat64(x1 as usize as u64);
			let t56 = if5b8ea083169c527(l, lid0, t49, x0, t55, x8.as_mut_ptr() as *const u8, 0u32, t54);
			let t57: R<2>;
			let t58 = bits(&t49);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let mut t60 = [0u32; 8];
				let mut t61 = t58;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64);
					t60[j] = if t62 { u32::MAX } else { 0 };
				}
				t57 = regs2(t60);
			} else {
				let t63 = splat64(x1 as usize as u64);
				t57 = i8b09ae887d7f6382(l, lid0, t49, t63, t56);
			}
			let t64 = !t57;
			let t65 = t49 & t64;
			if any(&t65) {
				let t66 = x20;
				x20 = x20 - t65;
				let t67 = ix_on(t65, t0);
				let t68 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t67, 56);
				let t69 = cgt_r(t68, t48);
				let t70 = ix_on(t65, t0);
				let t71 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t70, 56);
				let t72 = ceq_r(x20, t71);
				let t73 = t69 & t72;
				let t74 = t65 & t73;
				{
					let t75 = splat(x21);
					x19 = bsl_r(t74, t75, x19);
				}
			}
			let t76 = t49 & live;
			let t77 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t78 = ix_on(live, t0);
		let t79 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t78, 56);
		let t80 = ceq_r(t79, t48);
		let t81 = !x12;
		let t82 = t80 & t81;
		let t83 = ix_on(live, t0);
		let t84 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t83, 56);
		let t85 = splat(1u32);
		let t86 = x20 + t85;
		let t87 = ceq_r(t84, t86);
		x22 = t82 & t87;
		let t88 = ix_on(live, t0);
		let t89 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t88, 56);
		let t90 = splat(2u32);
		let t91 = ceq_r(t89, t90);
		let mut t92 = Z2;
		let t93 = live & t91;
		let t94 = live & !t91;
		if any(&t93) {
			let t95 = ix_on(t93, t0);
			let t96 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t95, 56);
			let t97: R<2>;
			let t98 = bits(&t93);
			if t98.count_ones() <= 2 {
				let t99 = words2(t96);
				let mut t100 = [0u32; 8];
				let mut t101 = t98;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t99[j], 4u32);
					t100[j] = t102;
				}
				t97 = regs2(t100);
			} else {
				let t103 = splat64(x1 as usize as u64);
				t97 = i1d6107b802806e0e(l, lid0, t93, t103, t96, 4u32);
			}
			t92 = bsl_r(t93, t97, t92);
		}
		{
			t92 = bsl_r(t94, t48, t92);
		}
		x23 = t92;
		let t104 = splat(3u32);
		let t105 = ceq_r(x23, t104);
		let t106 = splat(4u32);
		let t107 = ceq_r(x23, t106);
		let t108 = t105 | t107;
		let t109 = !x12;
		let t110 = t108 & t109;
		let t111 = ix_on(live, t0);
		let t112 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t111, 56);
		let t113 = x20 + t85;
		let t114 = ceq_r(t112, t113);
		x24 = t110 & t114;
		x25 = x22 | x24;
		let t115: R<2> = lo(x9);
		let t116 = x4 + t48;
		let t117 = words2(t116);
		stj_u32(live, t115, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
		let t118: R<2> = lo(x10);
		let t119 = x4 + t106;
		let t120 = words2(t119);
		stj_u32(live, t118, |j| (x1 as *mut u8).add(t120[j] as usize * 1));
		let t121: R<2> = lo(x13);
		let t122 = splat(8u32);
		let t123 = x4 + t122;
		let t124 = words2(t123);
		stj_u32(live, t121, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
		let t125 = i64f240ad09e85dbc(l, lid0, live, x0, x9);
		let t126 = splat(12u32);
		let t127 = x4 + t126;
		let t128 = words2(t127);
		stj_u32(live, t125, |j| (x1 as *mut u8).add(t128[j] as usize * 1));
		let t129 = splat(16u32);
		let t130 = x4 + t129;
		let t131 = words2(t130);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
		let mut t132 = Z2;
		let t133 = live & x12;
		let t134 = live & !x12;
		{
			t132 = bsl_r(t133, t48, t132);
		}
		{
			let mut t135 = Z2;
			let t136 = t134 & x22;
			let t137 = t134 & !x22;
			{
				t135 = bsl_r(t136, t90, t135);
			}
			{
				t135 = bsl_r(t137, t85, t135);
			}
			t132 = bsl_r(t134, t135, t132);
		}
		x26 = t132;
		let t138 = ix_on(live, t0);
		let t139 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t138, 56);
		let t140 = ceq_r(t139, t85);
		let t141 = live & t140;
		{
			let mut t142 = Z2;
			let t143 = t141 & x12;
			let t144 = t141 & !x12;
			{
				let t145 = splat(5u32);
				t142 = bsl_r(t143, t145, t142);
			}
			{
				t142 = bsl_r(t144, t104, t142);
			}
			x26 = bsl_r(t141, t142, x26);
		}
		let t146 = ix_on(live, t0);
		let t147 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t146, 56);
		let t148 = ceq_r(t147, t90);
		let t149 = live & t148;
		{
			let mut t150 = Z2;
			let t151 = t149 & x12;
			let t152 = t149 & !x12;
			{
				let t153 = splat(6u32);
				t150 = bsl_r(t151, t153, t150);
			}
			{
				let mut t154 = Z2;
				let t155 = t152 & x24;
				let t156 = t152 & !x24;
				{
					let t157 = splat(7u32);
					t154 = bsl_r(t155, t157, t154);
				}
				{
					t154 = bsl_r(t156, t106, t154);
				}
				t150 = bsl_r(t152, t154, t150);
			}
			x26 = bsl_r(t149, t150, x26);
		}
		let t158 = splat(20u32);
		let t159 = x4 + t158;
		let t160 = words2(t159);
		stj_u32(live, x26, |j| (x1 as *mut u8).add(t160[j] as usize * 1));
		let mut t161 = Z2;
		let t162 = live & x25;
		let t163 = live & !x25;
		{
			t161 = bsl_r(t162, t85, t161);
		}
		{
			t161 = bsl_r(t163, t48, t161);
		}
		let t164 = x11 + t161;
		let t165 = splat(24u32);
		let t166 = x4 + t165;
		let t167 = words2(t166);
		stj_u32(live, t164, |j| (x1 as *mut u8).add(t167[j] as usize * 1));
		let t168 = splat(28u32);
		let t169 = x4 + t168;
		let t170 = words2(t169);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t170[j] as usize * 1));
		let t171 = splat(32u32);
		let t172 = x4 + t171;
		let t173 = words2(t172);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t173[j] as usize * 1));
		let t174 = splat(36u32);
		let t175 = x4 + t174;
		let t176 = words2(t175);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t176[j] as usize * 1));
		let t177 = splat(40u32);
		let t178 = x4 + t177;
		let t179 = words2(t178);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t179[j] as usize * 1));
		let t180 = splat(44u32);
		let t181 = x4 + t180;
		let t182 = words2(t181);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t182[j] as usize * 1));
		x27 = t126;
		x28 = t48;
		x29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x30 = splat64(0u64);
		let t183 = live & x22;
		if any(&t183) {
			let t184 = t106 * x27;
			let t185 = x4 + t184;
			let t186 = splat(7u32);
			let t187 = words2(t185);
			stj_u32(t183, t186, |j| (x1 as *mut u8).add(t187[j] as usize * 1));
			let t188: R<2> = lo(x13);
			let t189 = x27 + t85;
			let t190 = t106 * t189;
			let t191 = x4 + t190;
			let t192 = words2(t191);
			stj_u32(t183, t188, |j| (x1 as *mut u8).add(t192[j] as usize * 1));
			let t193 = x27 + t90;
			let t194 = t106 * t193;
			let t195 = x4 + t194;
			let t196 = words2(t195);
			stj_u32(t183, x14, |j| (x1 as *mut u8).add(t196[j] as usize * 1));
			let t197 = x27 + t104;
			let t198 = t106 * t197;
			let t199 = x4 + t198;
			let t200 = splat(511u32);
			let t201 = words2(t199);
			stj_u32(t183, t200, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
			let t202 = x27 + t106;
			let t203 = t106 * t202;
			let t204 = x4 + t203;
			let t205 = words2(t204);
			stj_u32(t183, t47, |j| (x1 as *mut u8).add(t205[j] as usize * 1));
			let t206 = splat(5u32);
			let t207 = x27 + t206;
			let t208 = t106 * t207;
			let t209 = x4 + t208;
			let t210 = words2(t209);
			stj_u32(t183, t47, |j| (x1 as *mut u8).add(t210[j] as usize * 1));
			let t211 = splat(6u32);
			let t212 = x27 + t211;
			let t213 = t106 * t212;
			let t214 = x4 + t213;
			let t215 = words2(t214);
			stj_u32(t183, t48, |j| (x1 as *mut u8).add(t215[j] as usize * 1));
			x31 = t48;
			x32 = 0u32;
			let mut t216 = t183;
			loop {
				let t217 = splat(x32);
				let t218 = clt_r(t217, x14);
				t216 = t216 & t218;
				if !any(&t216) { break; }
				let t219 = x8.as_mut_ptr() as *const u8;
				x34 = ib5bfc82c45654d49(l, lid0, t216, x0, x1, t219, 0u32, x32, &mut x33);
				x35 = t48;
				let t220 = x27 + t122;
				let t221 = splat(4u32.wrapping_mul(x32));
				x36 = t220 + t221;
				let t222 = t106 * x36;
				let t223 = x4 + t222;
				let t224 = words2(t223);
				stj_u32(t216, t48, |j| (x1 as *mut u8).add(t224[j] as usize * 1));
				let t225 = ceq_r(x34, t85);
				let t226 = t216 & t225;
				if any(&t226) {
					let t227: R<2>;
					let t228 = bits(&t226);
					if t228.count_ones() <= 2 {
						let t229 = words2(x4);
						let t230 = words2(x36);
						let t231 = words4(x33);
						let mut t232 = [0u32; 8];
						let mut t233 = t228;
						while t233 != 0 {
							let j = t233.trailing_zeros() as usize;
							t233 &= t233 - 1;
							let t234 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t229[j], t230[j], ((t231[8 + j] as u64) << 32 | t231[j] as u64) as i64);
							t232[j] = t234;
						}
						t227 = regs2(t232);
					} else {
						t227 = i54bcb1da4862f156(l, lid0, t226, x1, x4, x36, x33);
					}
					x37 = t227;
					let t235 = cne_r(x37, t47);
					let t236 = t226 & t235;
					if any(&t236) {
						x34 = bsl_r(t236, t104, x34);
						let t237 = x37 + t85;
						let t238 = t106 * t237;
						let t239 = x4 + t238;
						let t240 = ix_on(t236, t239);
						let t241 = ld_u32(x1 as *const u8, t240, 1);
						x35 = bsl_r(t236, t241, x35);
					}
					let t242 = t226 & !t235;
					{
						let t243: R<2>;
						let t244 = bits(&t242);
						if t244.count_ones() <= 2 {
							let mut t245 = [0u32; 8];
							let mut t246 = t244;
							while t246 != 0 {
								let j = t246.trailing_zeros() as usize;
								t246 &= t246 - 1;
								let t247 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x32);
								t245[j] = t247;
							}
							t243 = regs2(t245);
						} else {
							let t248 = i1810c14a5cd977f1(l, lid0, t242, 0u32, 254u32, x32);
							t243 = splat(t248);
						}
						x35 = bsl_r(t242, t243, x35);
					}
				}
				let t249 = t216 & !t225;
				if any(&t249) {
					let t250 = ceq_r(x34, t211);
					let t251 = t249 & t250;
					{
						res = bsl_r(t251, t211, res);
						live = live & !t251;
					}
					let t252 = t249 & !t250;
					if any(&t252) {
						let t253 = ceq_r(x34, t48);
						let t254 = t252 & t253;
						{
							res = bsl_r(t254, t122, res);
							live = live & !t254;
						}
					}
				}
				let t255 = t216 & live;
				if any(&t255) {
					let t256 = ceq_r(x34, t106);
					let t257 = ceq_r(x34, t206);
					let t258 = t256 | t257;
					let t259 = t255 & t258;
					{
						let t260 = splat(1u32.wrapping_shl(x32 as u32));
						let t261 = x31 | t260;
						x31 = bsl_r(t259, t261, x31);
					}
					let t262 = t106 * x36;
					let t263 = x4 + t262;
					let t264 = words2(t263);
					stj_u32(t255, x34, |j| (x1 as *mut u8).add(t264[j] as usize * 1));
					let t265 = x36 + t85;
					let t266 = t106 * t265;
					let t267 = x4 + t266;
					let t268 = words2(t267);
					stj_u32(t255, x35, |j| (x1 as *mut u8).add(t268[j] as usize * 1));
					let t269: R<2> = lo(x33);
					let t270 = x36 + t90;
					let t271 = t106 * t270;
					let t272 = x4 + t271;
					let t273 = words2(t272);
					stj_u32(t255, t269, |j| (x1 as *mut u8).add(t273[j] as usize * 1));
					let t274 = shr64(x33, 32u64 as u32);
					let t275: R<2> = lo(t274);
					let t276 = x36 + t104;
					let t277 = t106 * t276;
					let t278 = x4 + t277;
					let t279 = words2(t278);
					stj_u32(t255, t275, |j| (x1 as *mut u8).add(t279[j] as usize * 1));
				}
				let t280 = t216 & live;
				let t281 = x32;
				x32 = x32.wrapping_add(1u32);
				t216 = t216 & live;
			}
			let t282 = t183 & live;
			if any(&t282) {
				let t283 = x27 + t186;
				let t284 = t106 * t283;
				let t285 = x4 + t284;
				let t286 = words2(t285);
				stj_u32(t282, x31, |j| (x1 as *mut u8).add(t286[j] as usize * 1));
				let t287 = t106 * x14;
				let t288 = t122 + t287;
				let t289 = x27 + t288;
				x27 = bsl_r(t282, t289, x27);
				x28 = bsl_r(t282, t85, x28);
				let t290 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x29 = bsl_r(t282, t290, x29);
			}
		}
		if any(&live) {
			let t291 = live & x24;
			if any(&t291) {
				let t292 = ix_on(t291, t0);
				let t293 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t292, 56);
				let t294: R<2>;
				let t295 = bits(&t291);
				if t295.count_ones() <= 2 {
					let t296 = words2(t293);
					let mut t297 = [0u32; 8];
					let mut t298 = t295;
					while t298 != 0 {
						let j = t298.trailing_zeros() as usize;
						t298 &= t298 - 1;
						let t299 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t296[j], 12u32);
						t297[j] = t299;
					}
					t294 = regs2(t297);
				} else {
					let t300 = splat64(x1 as usize as u64);
					t294 = i1d6107b802806e0e(l, lid0, t291, t300, t293, 12u32);
				}
				x38 = t294;
				let t301 = t106 * x27;
				let t302 = x4 + t301;
				let t303 = splat(7u32);
				let t304 = words2(t302);
				stj_u32(t291, t303, |j| (x1 as *mut u8).add(t304[j] as usize * 1));
				let t305 = ix_on(t291, t0);
				let t306 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t305, 56);
				let t307: R<2>;
				let t308 = bits(&t291);
				if t308.count_ones() <= 2 {
					let t309 = words2(t306);
					let mut t310 = [0u32; 8];
					let mut t311 = t308;
					while t311 != 0 {
						let j = t311.trailing_zeros() as usize;
						t311 &= t311 - 1;
						let t312 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t309[j], 8u32);
						t310[j] = t312;
					}
					t307 = regs2(t310);
				} else {
					let t313 = splat64(x1 as usize as u64);
					t307 = i1d6107b802806e0e(l, lid0, t291, t313, t306, 8u32);
				}
				let t314: R<2>;
				let t315 = bits(&t291);
				if t315.count_ones() <= 2 {
					let t316 = words2(x2);
					let t317 = words2(t307);
					let mut t318 = [0u32; 8];
					let mut t319 = t315;
					while t319 != 0 {
						let j = t319.trailing_zeros() as usize;
						t319 &= t319 - 1;
						let t320 = i71750972badcb608(l, lid0, splat(u32::MAX), t316[j], t317[j], 0u32);
						t318[j] = t320;
					}
					t314 = regs2(t318);
				} else {
					t314 = i2e54f17b03247c05(l, lid0, t291, x2, t307, t48);
				}
				let t321 = x27 + t85;
				let t322 = t106 * t321;
				let t323 = x4 + t322;
				let t324 = words2(t323);
				stj_u32(t291, t314, |j| (x1 as *mut u8).add(t324[j] as usize * 1));
				let t325 = x38 + t85;
				let t326 = x27 + t90;
				let t327 = t106 * t326;
				let t328 = x4 + t327;
				let t329 = words2(t328);
				stj_u32(t291, t325, |j| (x1 as *mut u8).add(t329[j] as usize * 1));
				let t330 = x27 + t104;
				let t331 = t106 * t330;
				let t332 = x4 + t331;
				let t333 = splat(511u32);
				let t334 = words2(t332);
				stj_u32(t291, t333, |j| (x1 as *mut u8).add(t334[j] as usize * 1));
				let t335 = ix_on(t291, t0);
				let t336 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t335, 56);
				let t337: R<2>;
				let t338 = bits(&t291);
				if t338.count_ones() <= 2 {
					let t339 = words2(t336);
					let mut t340 = [0u32; 8];
					let mut t341 = t338;
					while t341 != 0 {
						let j = t341.trailing_zeros() as usize;
						t341 &= t341 - 1;
						let t342 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t339[j], 0u32);
						t340[j] = t342;
					}
					t337 = regs2(t340);
				} else {
					let t343 = splat64(x1 as usize as u64);
					t337 = i1d6107b802806e0e(l, lid0, t291, t343, t336, 0u32);
				}
				let t344 = x27 + t106;
				let t345 = t106 * t344;
				let t346 = x4 + t345;
				let t347 = words2(t346);
				stj_u32(t291, t337, |j| (x1 as *mut u8).add(t347[j] as usize * 1));
				let t348 = splat(5u32);
				let t349 = x27 + t348;
				let t350 = t106 * t349;
				let t351 = x4 + t350;
				let t352 = splat(4294967293u32);
				let t353 = words2(t351);
				stj_u32(t291, t352, |j| (x1 as *mut u8).add(t353[j] as usize * 1));
				let t354 = splat(6u32);
				let t355 = x27 + t354;
				let t356 = t106 * t355;
				let t357 = x4 + t356;
				let t358 = words2(t357);
				stj_u32(t291, t48, |j| (x1 as *mut u8).add(t358[j] as usize * 1));
				let t359 = x27 + t303;
				let t360 = t106 * t359;
				let t361 = x4 + t360;
				let t362 = words2(t361);
				stj_u32(t291, t48, |j| (x1 as *mut u8).add(t362[j] as usize * 1));
				x39 = 0u32;
				let mut t363 = t291;
				loop {
					let t364 = splat(x39);
					let t365 = cle_r(t364, x38);
					t363 = t363 & t365;
					if !any(&t363) { break; }
					let t366 = x27 + t122;
					let t367 = splat(4u32.wrapping_mul(x39));
					x40 = t366 + t367;
					let t368 = splat(x39);
					let t369 = clt_r(t368, x38);
					let mut t370 = Z4;
					let t371 = t363 & t369;
					let t372 = t363 & !t369;
					if any(&t371) {
						let t373 = ix_on(t371, t0);
						let t374 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t373, 56);
						let t375: R<4>;
						let t376 = bits(&t371);
						if t376.count_ones() <= 2 {
							let t377 = words2(t374);
							let mut t378 = [0u32; 16];
							let mut t379 = t376;
							while t379 != 0 {
								let j = t379.trailing_zeros() as usize;
								t379 &= t379 - 1;
								let t380 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t377[j], x39);
								let t381: u64 = t380 as u64;
								t378[j] = t381 as u32;
								t378[8 + j] = (t381 >> 32) as u32;
							}
							t375 = regs4(t378);
						} else {
							let t382 = splat64(x1 as usize as u64);
							let t383 = splat(x39);
							t375 = i7210498683b14960(l, lid0, t371, t382, t374, t383);
						}
						t370 = bsl_w(t371, t375, t370);
					}
					{
						let t384 = splat64(0i64 as u64);
						t370 = bsl_w(t372, t384, t370);
					}
					x41 = t370;
					let t385 = splat(x39);
					let t386 = clt_r(t385, x38);
					let mut t387 = Z2;
					let t388 = t363 & t386;
					let t389 = t363 & !t386;
					{
						t387 = bsl_r(t388, t85, t387);
					}
					{
						t387 = bsl_r(t389, t354, t387);
					}
					let t390 = t106 * x40;
					let t391 = x4 + t390;
					let t392 = words2(t391);
					stj_u32(t363, t387, |j| (x1 as *mut u8).add(t392[j] as usize * 1));
					let t393 = splat(x39);
					let t394 = clt_r(t393, x38);
					let mut t395 = Z2;
					let t396 = t363 & t394;
					let t397 = t363 & !t394;
					if any(&t396) {
						let t398: R<2>;
						let t399 = bits(&t396);
						if t399.count_ones() <= 2 {
							let mut t400 = [0u32; 8];
							let mut t401 = t399;
							while t401 != 0 {
								let j = t401.trailing_zeros() as usize;
								t401 &= t401 - 1;
								let t402 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x39);
								t400[j] = t402;
							}
							t398 = regs2(t400);
						} else {
							let t403 = i1810c14a5cd977f1(l, lid0, t396, 0u32, 254u32, x39);
							t398 = splat(t403);
						}
						t395 = bsl_r(t396, t398, t395);
					}
					{
						t395 = bsl_r(t397, t48, t395);
					}
					let t404 = x40 + t85;
					let t405 = t106 * t404;
					let t406 = x4 + t405;
					let t407 = words2(t406);
					stj_u32(t363, t395, |j| (x1 as *mut u8).add(t407[j] as usize * 1));
					let t408: R<2> = lo(x41);
					let t409 = x40 + t90;
					let t410 = t106 * t409;
					let t411 = x4 + t410;
					let t412 = words2(t411);
					stj_u32(t363, t408, |j| (x1 as *mut u8).add(t412[j] as usize * 1));
					let t413 = shr64(x41, 32u64 as u32);
					let t414: R<2> = lo(t413);
					let t415 = x40 + t104;
					let t416 = t106 * t415;
					let t417 = x4 + t416;
					let t418 = words2(t417);
					stj_u32(t363, t414, |j| (x1 as *mut u8).add(t418[j] as usize * 1));
					let t419 = t363 & live;
					let t420 = x39;
					x39 = x39.wrapping_add(1u32);
				}
				let t421 = x38 + t85;
				let t422 = t106 * t421;
				let t423 = t122 + t422;
				let t424 = x27 + t423;
				x27 = bsl_r(t291, t424, x27);
				x28 = bsl_r(t291, t85, x28);
				let t425 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x29 = bsl_r(t291, t425, x29);
			}
			x42 = 0u32;
			let mut t426 = live;
			loop {
				let t427 = splat(x42);
				let t428 = clt_r(t427, x11);
				t426 = t426 & t428;
				if !any(&t426) { break; }
				let mut t429 = Z2;
				x43 = t47;
				let t430 = cne_r(x19, t47);
				let t431: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x42 == 0u32 { u32::MAX } else { 0 }), t430[r])));
				let t432 = t426 & t431;
				{
					x43 = bsl_r(t432, x19, x43);
				}
				let t433 = t426 & !t431;
				if any(&t433) {
					let t434 = cne_r(x19, t47);
					let t435: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x42 > 0u32 { u32::MAX } else { 0 }), t434[r])));
					x44 = t435 | x25;
					x45 = 0u32;
					let mut t436 = t433;
					loop {
						let t437 = splat(x45);
						let t438 = clt_r(t437, x11);
						let t439 = ceq_r(x43, t47);
						let t440 = t438 & t439;
						let t441 = t440 & x44;
						t436 = t436 & t441;
						if !any(&t436) { break; }
						let t442 = shr64(x30, (x45 as u64) as u32);
						let t443 = lo(t442) & t85;
						let t444 = eq64(cat_w(t443, Z2), splat64(0u64));
						let t445 = t436 & t444;
						let mut t446: R<2> = t444;
						if any(&t445) {
							let t447 = ia6f03fa5df39a33e(l, lid0, t445, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x27, x45, x12, x22, x13);
							t446 = bsl_r(t445, t447, t446);
						}
						let t448 = t436 & t446;
						{
							let t449 = splat(x45);
							x43 = bsl_r(t448, t449, x43);
						}
						let t450 = t436 & live;
						let t451 = x45;
						x45 = x45.wrapping_add(1u32);
					}
					let t452 = ceq_r(x43, t47);
					let t453 = t433 & t452;
					if any(&t453) {
						x46 = 0u32;
						let mut t454 = t453;
						loop {
							let t455 = splat(x46);
							let t456 = clt_r(t455, x11);
							let t457 = ceq_r(x43, t47);
							let t458 = t456 & t457;
							t454 = t454 & t458;
							if !any(&t454) { break; }
							let t459 = shr64(x30, (x46 as u64) as u32);
							let t460 = lo(t459) & t85;
							let t461 = eq64(cat_w(t460, Z2), splat64(0u64));
							let t462 = t454 & t461;
							let mut t463: R<2> = t461;
							if any(&t462) {
								let t464 = splat(x46);
								let t465 = i0cfe4cf0608929f3(l, lid0, t462, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t464, x30, x4, x27);
								let t466 = !t465;
								t463 = bsl_r(t462, t466, t463);
							}
							let t467 = t454 & t463;
							{
								let t468 = splat(x46);
								x43 = bsl_r(t467, t468, x43);
							}
							let t469 = t454 & live;
							let t470 = x46;
							x46 = x46.wrapping_add(1u32);
						}
						x47 = 0u32;
						let mut t471 = t453;
						loop {
							let t472 = bits(&t471);
							if t472.count_ones() <= 2 {
								let mut t473 = t472;
								while t473 != 0 {
									let j = t473.trailing_zeros() as usize;
									t473 &= t473 - 1;
									let t474 = words2(x11);
									let mut x11_j: u32 = t474[j];
									let t475 = words4(x30);
									let mut x30_j: u64 = (t475[8 + j] as u64) << 32 | t475[j] as u64;
									let t476 = words2(x43);
									let mut x43_j: u32 = t476[j];
									let mut x47_j: u32 = x47;
									loop {
										let mut t477: bool = x47_j < x11_j;
										if t477 {
											t477 = x43_j == 4294967295u32;
										}
										if !t477 { break; }
										if (((((x30_j).wrapping_shr((((x47_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x43_j = x47_j;
										}
										let t478 = x47_j;
										x47_j = x47_j.wrapping_add(1u32);
									}
									let mut t479 = words2(x43);
									t479[j] = x43_j as u32;
									x43 = regs2(t479);
								}
								break;
							}
							let t480 = splat(x47);
							let t481 = clt_r(t480, x11);
							let t482 = ceq_r(x43, t47);
							let t483 = t481 & t482;
							t471 = t471 & t483;
							if !any(&t471) { break; }
							let t484 = shr64(x30, (x47 as u64) as u32);
							let t485 = lo(t484) & t85;
							let t486 = eq64(cat_w(t485, Z2), splat64(0u64));
							let t487 = t471 & t486;
							{
								let t488 = splat(x47);
								x43 = bsl_r(t487, t488, x43);
							}
							let t489 = t471 & live;
							let t490 = x47;
							x47 = x47.wrapping_add(1u32);
						}
						let mut t491 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t491 = ib529c0c554a33167(l, lid0, t453, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43);
						}
						let t492 = t453 & t491;
						if any(&t492) {
							x48 = t47;
							x49 = 0u32;
							let mut t493 = t492;
							loop {
								let t494 = ceq_r(x48, t47);
								let t495: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x49 < 64u32 { u32::MAX } else { 0 }), t494[r])));
								t493 = t493 & t495;
								if !any(&t493) { break; }
								let t496 = splat(x49);
								let t497 = x6 + t496;
								let t498 = ix_on(t493, t497);
								x50 = ld_u8(x5 as *const u8, t498, 1);
								let t499 = clt_r(x50, x11);
								let t500: R<2> = lo(x50);
								let t501 = shrv64(x30, t500);
								let t502 = lo(t501) & t85;
								let t503 = eq64(cat_w(t502, Z2), splat64(0u64));
								let t504 = t499 & t503;
								let t505 = t493 & t504;
								let mut t506: R<2> = t504;
								if any(&t505) {
									let t507 = ib529c0c554a33167(l, lid0, t505, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x50);
									t506 = bsl_r(t505, t507, t506);
								}
								let t508 = t493 & t506;
								let mut t509: R<2> = t506;
								if any(&t508) {
									let t510 = i0cfe4cf0608929f3(l, lid0, t508, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x50, x30, x4, x27);
									let t511 = !t510;
									t509 = bsl_r(t508, t511, t509);
								}
								let t512 = t493 & t509;
								{
									x48 = bsl_r(t512, x50, x48);
								}
								let t513 = t493 & live;
								let t514 = x49;
								x49 = x49.wrapping_add(1u32);
							}
							let t515 = cne_r(x48, t47);
							let t516 = t492 & t515;
							{
								x43 = bsl_r(t516, x48, x43);
							}
						}
					}
				}
				let t517: R<2> = lo(x43);
				let t518 = shlv64(splat64(1u64), t517);
				let t519 = x30 | t518;
				x30 = bsl_w(t426, t519, x30);
				let t520 = splat64(x1 as usize as u64);
				x51 = ibf5c35ea65c5f29a(l, lid0, t426, x0, t520, x8.as_mut_ptr() as *const u8, 0u32, x43);
				let t521 = splat64(x1 as usize as u64);
				let t522 = x8.as_mut_ptr() as *const u8;
				ia60fcf037ffa9099(l, lid0, t426, x0, t521, t522, 0u32, x51, &mut x52, &mut x53);
				let t523 = splat64(x1 as usize as u64);
				x54 = if5b8ea083169c527(l, lid0, t426, x0, t523, x8.as_mut_ptr() as *const u8, 0u32, x51);
				let t524 = splat64(x1 as usize as u64);
				x55 = ib1a3f23dfb317c2f(l, lid0, t426, x0, t524, x8.as_mut_ptr() as *const u8, 0u32, x51);
				let t525 = splat64(x1 as usize as u64);
				x56 = i35a848111d7b979d(l, lid0, t426, x0, t525, x8.as_mut_ptr() as *const u8, 0u32, x51);
				let t526 = eq64(x54, x18);
				let t527 = t426 & t526;
				if any(&t527) {
					x57 = x27;
					x58 = idadfd8d37cdb6fff(l, lid0, t527, x0, x1, x4, x27, x9, x10, x51, &mut x28, &mut x57);
					let t528 = cne_r(x58, t48);
					let t529 = t527 & t528;
					{
						res = bsl_r(t529, x58, res);
						live = live & !t529;
					}
					let t530: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t527[r], live[r]), t429[r])));
					if any(&t530) {
						x27 = bsl_r(t530, x57, x27);
						t429 = t429 | t530;
					}
				}
				let t531: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t426[r], live[r]), t429[r])));
				if any(&t531) {
					let t532 = cne_r(x19, t47);
					x59 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x42 == 0u32 { u32::MAX } else { 0 }), t532[r])));
					let t533 = ceq_r(x19, t47);
					let t534 = eq64(x54, x16);
					let t535 = t533 | t534;
					let mut t536 = Z2;
					let t537 = t531 & t535;
					let t538 = t531 & !t535;
					{
						t536 = bsl_r(t537, t48, t536);
					}
					{
						let mut t539 = Z2;
						let t540 = t538 & x59;
						let t541 = t538 & !x59;
						{
							t539 = bsl_r(t540, t90, t539);
						}
						{
							let t542 = clt_r(x43, x19);
							let mut t543 = Z2;
							let t544 = t541 & t542;
							let t545 = t541 & !t542;
							{
								t543 = bsl_r(t544, t106, t543);
							}
							{
								t543 = bsl_r(t545, t104, t543);
							}
							t539 = bsl_r(t541, t543, t539);
						}
						t536 = bsl_r(t538, t539, t536);
					}
					x60 = t536;
					x61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x63 = 0u32;
					let mut t546 = t531;
					loop {
						let t547 = splat(x63);
						let t548 = clt_r(t547, x56);
						t546 = t546 & t548;
						if !any(&t546) { break; }
						let t549 = splat64(x1 as usize as u64);
						let t550 = splat(x63);
						let t551 = x8.as_mut_ptr() as *const u8;
						x65 = i9b13e915ac44866c(l, lid0, t546, x0, t549, t551, 0u32, x51, t550, &mut x64);
						let t552 = ceq_r(x65, t48);
						let t553 = t546 & t552;
						{
							res = bsl_r(t553, t122, res);
							live = live & !t553;
						}
						let t554 = t546 & live;
						if any(&t554) {
							let t555 = ceq_r(x65, t85);
							let t556 = t554 & t555;
							let mut t557: R<2> = t555;
							if any(&t556) {
								let t558: R<2>;
								let t559 = bits(&t556);
								if t559.count_ones() <= 2 {
									let t560 = words2(x4);
									let t561 = words2(x27);
									let t562 = words4(x64);
									let mut t563 = [0u32; 8];
									let mut t564 = t559;
									while t564 != 0 {
										let j = t564.trailing_zeros() as usize;
										t564 &= t564 - 1;
										let t565 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t560[j], t561[j], ((t562[8 + j] as u64) << 32 | t562[j] as u64) as i64);
										t563[j] = t565;
									}
									t558 = regs2(t563);
								} else {
									t558 = i54bcb1da4862f156(l, lid0, t556, x1, x4, x27, x64);
								}
								let t566 = ceq_r(t558, t47);
								t557 = bsl_r(t556, t566, t557);
							}
							let t567 = t554 & t557;
							{
								let t568 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x61 = bsl_r(t567, t568, x61);
							}
							let t569 = splat(6u32);
							let t570 = ceq_r(x65, t569);
							let t571 = t554 & t570;
							{
								let t572 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x62 = bsl_r(t571, t572, x62);
							}
						}
						let t573 = t546 & live;
						let t574 = x63;
						x63 = x63.wrapping_add(1u32);
						t546 = t546 & live;
					}
					let t575: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t531[r], live[r]), t429[r])));
					if any(&t575) {
						let t576 = eq64(x54, x16);
						let mut t577 = Z2;
						let t578 = t575 & t576;
						let t579 = t575 & !t576;
						{
							t577 = bsl_r(t578, t47, t577);
						}
						if any(&t579) {
							let t580: R<2>;
							let t581 = bits(&t579);
							if t581.count_ones() <= 2 {
								let t582 = words4(x55);
								let t583 = words2(x56);
								let mut t584 = [0u32; 8];
								let mut t585 = t581;
								while t585 != 0 {
									let j = t585.trailing_zeros() as usize;
									t585 &= t585 - 1;
									let t586 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t582[8 + j] as u64) << 32 | t582[j] as u64) as i64, t583[j]);
									t584[j] = t586;
								}
								t580 = regs2(t584);
							} else {
								let t587 = splat64(x1 as usize as u64);
								t580 = iec951196566f6949(l, lid0, t579, t587, x55, x56);
							}
							t577 = bsl_r(t579, t580, t577);
						}
						x66 = t577;
						x69 = t48;
						let t588 = eq64(x54, x16);
						let t589 = t575 & t588;
						if any(&t589) {
							x70 = t47;
							x71 = 0u32;
							let mut t590 = t589;
							loop {
								let t591 = ceq_r(x70, t47);
								let t592: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x71 < 6u32 { u32::MAX } else { 0 }), t591[r])));
								t590 = t590 & t592;
								if !any(&t590) { break; }
								let t593: R<4>;
								let t594 = bits(&t590);
								if t594.count_ones() <= 2 {
									let mut t595 = [0u32; 16];
									let mut t596 = t594;
									while t596 != 0 {
										let j = t596.trailing_zeros() as usize;
										t596 &= t596 - 1;
										let t597 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x71));
										let t598: u64 = t597 as u64;
										t595[j] = t598 as u32;
										t595[8 + j] = (t598 >> 32) as u32;
									}
									t593 = regs4(t595);
								} else {
									let t599 = i2d811dd0d40d6ed8(l, lid0, t590, x1, 7u32.wrapping_add(x71));
									t593 = splat64(t599 as u64);
								}
								let t600 = ne64(t593, splat64(0i64 as u64));
								let t601 = t590 & t600;
								let mut t602: R<2> = t600;
								if any(&t601) {
									let t603: R<4>;
									let t604 = bits(&t601);
									if t604.count_ones() <= 2 {
										let mut t605 = [0u32; 16];
										let mut t606 = t604;
										while t606 != 0 {
											let j = t606.trailing_zeros() as usize;
											t606 &= t606 - 1;
											let t607 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x71));
											let t608: u64 = t607 as u64;
											t605[j] = t608 as u32;
											t605[8 + j] = (t608 >> 32) as u32;
										}
										t603 = regs4(t605);
									} else {
										let t609 = i2d811dd0d40d6ed8(l, lid0, t601, x1, 7u32.wrapping_add(x71));
										t603 = splat64(t609 as u64);
									}
									let t610 = eq64(t603, x55);
									t602 = bsl_r(t601, t610, t602);
								}
								let t611 = t590 & t602;
								{
									let t612 = splat(x71);
									x70 = bsl_r(t611, t612, x70);
								}
								let t613 = t590 & live;
								let t614 = x71;
								x71 = x71.wrapping_add(1u32);
							}
							let t615 = ceq_r(x70, t47);
							let t616 = t589 & t615;
							{
								let t617 = splat(7u32);
								res = bsl_r(t616, t617, res);
								live = live & !t616;
							}
							let t618: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t589[r], live[r]), t429[r])));
							if any(&t618) {
								let t619 = x61 | x62;
								let t620 = t618 & t619;
								{
									let t621 = splat(5u32);
									res = bsl_r(t620, t621, res);
									live = live & !t620;
								}
								let t622: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t618[r], live[r]), t429[r])));
								if any(&t622) {
									let t623 = splat(5u32);
									x67 = bsl_r(t622, t623, x67);
									x68 = bsl_r(t622, x70, x68);
								}
							}
						}
						let t624 = t575 & !t588;
						if any(&t624) {
							let t625 = eq64(x54, x17);
							let t626 = t624 & t625;
							if any(&t626) {
								let t627 = !x59;
								let t628 = t627 & x61;
								let t629 = t626 & t628;
								{
									res = bsl_r(t629, t106, res);
									live = live & !t629;
								}
								let t630: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t626[r], live[r]), t429[r])));
								if any(&t630) {
									let mut t631 = Z2;
									let t632 = t630 & x59;
									let t633 = t630 & !x59;
									{
										t631 = bsl_r(t632, t85, t631);
									}
									{
										t631 = bsl_r(t633, t106, t631);
									}
									x67 = bsl_r(t630, t631, x67);
									let t634 = ceq_r(x66, t47);
									let mut t635 = Z2;
									let t636 = t630 & t634;
									let t637 = t630 & !t634;
									{
										let t638 = splat(255u32);
										t635 = bsl_r(t636, t638, t635);
									}
									{
										t635 = bsl_r(t637, x66, t635);
									}
									x68 = bsl_r(t630, t635, x68);
									x69 = bsl_r(t630, t85, x69);
								}
							}
							let t639 = t624 & !t625;
							if any(&t639) {
								let t640 = !x12;
								let t641 = x62 & t640;
								let t642 = !x22;
								let t643 = t641 & t642;
								let t644 = x61 | t643;
								let t645 = t639 & !t644;
								let mut t646: R<2> = t644;
								if any(&t645) {
									let t647 = !x12;
									let t648 = t645 & t647;
									let mut t649: R<2> = t647;
									if any(&t648) {
										let t650 = eq64(x55, x13);
										let t651 = t648 & !t650;
										let mut t652: R<2> = t650;
										if any(&t651) {
											let t653 = i716b424fdf467c2e(l, lid0, t651, x0, x55);
											t652 = bsl_r(t651, t653, t652);
										}
										t649 = bsl_r(t648, t652, t649);
									}
									t646 = bsl_r(t645, t649, t646);
								}
								x72 = t646;
								let t654 = x72 & x29;
								let t655 = x59 | t654;
								let mut t656 = Z2;
								let t657 = t639 & t655;
								let t658 = t639 & !t655;
								{
									t656 = bsl_r(t657, t85, t656);
								}
								{
									let mut t659 = Z2;
									let t660 = t658 & x72;
									let t661 = t658 & !x72;
									{
										t659 = bsl_r(t660, t90, t659);
									}
									{
										t659 = bsl_r(t661, t104, t659);
									}
									t656 = bsl_r(t658, t659, t656);
								}
								x67 = bsl_r(t639, t656, x67);
								let t662 = ceq_r(x66, t47);
								let mut t663 = Z2;
								let t664 = t639 & t662;
								let t665 = t639 & !t662;
								{
									let t666 = splat(255u32);
									t663 = bsl_r(t664, t666, t663);
								}
								{
									t663 = bsl_r(t665, x66, t663);
								}
								x68 = bsl_r(t639, t663, x68);
							}
						}
						let t667: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t575[r], live[r]), t429[r])));
						if any(&t667) {
							x73 = t47;
							x74 = splat(255u32);
							let t668 = ceq_r(x67, t85);
							let t669 = ceq_r(x67, t90);
							let t670 = t668 | t669;
							let t671 = t667 & t670;
							if any(&t671) {
								let t672 = ceq_r(x66, t47);
								let mut t673 = Z2;
								let t674 = t671 & t672;
								let t675 = t671 & !t672;
								{
									t673 = bsl_r(t674, t47, t673);
								}
								if any(&t675) {
									let t676: R<2>;
									let t677 = bits(&t675);
									if t677.count_ones() <= 2 {
										let t678 = words2(x66);
										let mut t679 = [0u32; 8];
										let mut t680 = t677;
										while t680 != 0 {
											let j = t680.trailing_zeros() as usize;
											t680 &= t680 - 1;
											let t681 = icf4397005e52595b(l, lid0, splat(u32::MAX), t678[j]);
											t679[j] = t681;
										}
										t676 = regs2(t679);
									} else {
										t676 = i85d1fdb37ae7eb81(l, lid0, t675, x66);
									}
									t673 = bsl_r(t675, t676, t673);
								}
								x75 = t673;
								x76 = t47;
								let t682 = cne_r(x75, t47);
								let t683 = t671 & t682;
								if any(&t683) {
									let t684 = splat64(x1 as usize as u64);
									let t685 = x8.as_mut_ptr() as *const u8;
									let t686 = i9b13e915ac44866c(l, lid0, t683, x0, t684, t685, 0u32, x51, x75, &mut x77);
									let t687 = ceq_r(t686, t85);
									let t688 = t683 & t687;
									if any(&t688) {
										let t689: R<2>;
										let t690 = bits(&t688);
										if t690.count_ones() <= 2 {
											let t691 = words2(x4);
											let t692 = words2(x27);
											let t693 = words4(x77);
											let mut t694 = [0u32; 8];
											let mut t695 = t690;
											while t695 != 0 {
												let j = t695.trailing_zeros() as usize;
												t695 &= t695 - 1;
												let t696 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t691[j], t692[j], ((t693[8 + j] as u64) << 32 | t693[j] as u64) as i64);
												t694[j] = t696;
											}
											t689 = regs2(t694);
										} else {
											t689 = i54bcb1da4862f156(l, lid0, t688, x1, x4, x27, x77);
										}
										x78 = t689;
										let t697 = cne_r(x78, t47);
										let t698 = t688 & t697;
										if any(&t698) {
											let t699 = x78 + t85;
											let t700 = t106 * t699;
											let t701 = x4 + t700;
											let t702 = ix_on(t698, t701);
											x79 = ld_u32(x1 as *const u8, t702, 1);
											let t703: R<2>;
											let t704 = bits(&t698);
											if t704.count_ones() <= 2 {
												let t705 = words2(x79);
												let mut t706 = [0u32; 8];
												let mut t707 = t704;
												while t707 != 0 {
													let j = t707.trailing_zeros() as usize;
													t707 &= t707 - 1;
													let t708 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t705[j]);
													t706[j] = t708;
												}
												t703 = regs2(t706);
											} else {
												t703 = i08a8dcbf66ebc119(l, lid0, t698, x79);
											}
											let t709 = splat(6u32);
											let t710 = clt_r(t703, t709);
											let t711 = t698 & t710;
											let mut t712: R<2> = t710;
											if any(&t711) {
												let t713: R<2>;
												let t714 = bits(&t711);
												if t714.count_ones() <= 2 {
													let t715 = words2(x79);
													let mut t716 = [0u32; 8];
													let mut t717 = t714;
													while t717 != 0 {
														let j = t717.trailing_zeros() as usize;
														t717 &= t717 - 1;
														let t718 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t715[j]);
														t716[j] = t718;
													}
													t713 = regs2(t716);
												} else {
													t713 = i573ef13bf854d876(l, lid0, t711, x79);
												}
												let t719: R<2>;
												let t720 = bits(&t711);
												if t720.count_ones() <= 2 {
													let t721 = words2(x79);
													let mut t722 = [0u32; 8];
													let mut t723 = t720;
													while t723 != 0 {
														let j = t723.trailing_zeros() as usize;
														t723 &= t723 - 1;
														let t724 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t721[j]);
														t722[j] = t724;
													}
													t719 = regs2(t722);
												} else {
													t719 = i08a8dcbf66ebc119(l, lid0, t711, x79);
												}
												let t725: R<2>;
												let t726 = bits(&t711);
												if t726.count_ones() <= 2 {
													let t727 = words2(t719);
													let mut t728 = [0u32; 8];
													let mut t729 = t726;
													while t729 != 0 {
														let j = t729.trailing_zeros() as usize;
														t729 &= t729 - 1;
														let t730 = icf4397005e52595b(l, lid0, splat(u32::MAX), t727[j]);
														t728[j] = t730;
													}
													t725 = regs2(t728);
												} else {
													t725 = i85d1fdb37ae7eb81(l, lid0, t711, t719);
												}
												let t731 = ceq_r(t713, t725);
												t712 = bsl_r(t711, t731, t712);
											}
											let t732 = t698 & t712;
											{
												x76 = bsl_r(t732, x79, x76);
											}
										}
									}
								}
								let t733 = cne_r(x76, t47);
								let t734 = t671 & t733;
								{
									let t735: R<2>;
									let t736 = bits(&t734);
									if t736.count_ones() <= 2 {
										let t737 = words2(x76);
										let mut t738 = [0u32; 8];
										let mut t739 = t736;
										while t739 != 0 {
											let j = t739.trailing_zeros() as usize;
											t739 &= t739 - 1;
											let t740 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t737[j]);
											t738[j] = t740;
										}
										t735 = regs2(t738);
									} else {
										t735 = ia483ae27748a776f(l, lid0, t734, x76);
									}
									x74 = bsl_r(t734, t735, x74);
								}
								let t741 = t671 & !t733;
								{
									let t742 = splat(6u32);
									let t743 = ceq_r(x66, t742);
									let t744 = x12 & t743;
									let t745 = !t744;
									let t746 = t745 | x59;
									let t747 = t741 & t746;
									{
										x73 = bsl_r(t747, x28, x73);
										x74 = bsl_r(t747, x28, x74);
										let t748 = x28;
										x28 = x28 - t747;
									}
								}
							}
							let t749 = splat64(x1 as usize as u64);
							x80 = ia0f9e7cde2b8dff1(l, lid0, t667, x0, t749, x8.as_mut_ptr() as *const u8, 0u32, x51);
							let t750 = ceq_r(x80, t47);
							let mut t751 = Z2;
							let t752 = t667 & t750;
							let t753 = t667 & !t750;
							{
								t751 = bsl_r(t752, t48, t751);
							}
							if any(&t753) {
								let t754: R<2>;
								let t755 = bits(&t753);
								if t755.count_ones() <= 2 {
									let t756 = words2(x80);
									let mut t757 = [0u32; 8];
									let mut t758 = t755;
									while t758 != 0 {
										let j = t758.trailing_zeros() as usize;
										t758 &= t758 - 1;
										let t759 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t756[j], 12u32);
										t757[j] = t759;
									}
									t754 = regs2(t757);
								} else {
									let t760 = splat64(x1 as usize as u64);
									t754 = i1d6107b802806e0e(l, lid0, t753, t760, x80, 12u32);
								}
								t751 = bsl_r(t753, t754, t751);
							}
							x81 = t751;
							let t761 = splat64(x1 as usize as u64);
							x82 = i9eb263c1bc3cbb2b(l, lid0, t667, x0, t761, x8.as_mut_ptr() as *const u8, 0u32, x51);
							let t762 = t106 * x27;
							let t763 = x4 + t762;
							let t764 = words2(t763);
							stj_u32(t667, x67, |j| (x1 as *mut u8).add(t764[j] as usize * 1));
							let t765: R<2> = lo(x55);
							let t766 = x27 + t85;
							let t767 = t106 * t766;
							let t768 = x4 + t767;
							let t769 = words2(t768);
							stj_u32(t667, t765, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
							let t770 = x27 + t90;
							let t771 = t106 * t770;
							let t772 = x4 + t771;
							let t773 = words2(t772);
							stj_u32(t667, x56, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
							let t774: R<2> = lo(x52);
							let t775 = x27 + t106;
							let t776 = t106 * t775;
							let t777 = x4 + t776;
							let t778 = words2(t777);
							stj_u32(t667, t774, |j| (x1 as *mut u8).add(t778[j] as usize * 1));
							let t779: R<2> = lo(x53);
							let t780 = splat(5u32);
							let t781 = x27 + t780;
							let t782 = t106 * t781;
							let t783 = x4 + t782;
							let t784 = words2(t783);
							stj_u32(t667, t779, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
							let t785 = splat(6u32);
							let t786 = x27 + t785;
							let t787 = t106 * t786;
							let t788 = x4 + t787;
							let t789 = words2(t788);
							stj_u32(t667, x73, |j| (x1 as *mut u8).add(t789[j] as usize * 1));
							x83 = t48;
							x84 = 0u32;
							let mut t790 = t667;
							loop {
								let t791 = splat(x84);
								let t792 = clt_r(t791, x56);
								t790 = t790 & t792;
								if !any(&t790) { break; }
								let t793 = splat64(x1 as usize as u64);
								let t794 = splat(x84);
								let t795 = x8.as_mut_ptr() as *const u8;
								x86 = i9b13e915ac44866c(l, lid0, t790, x0, t793, t795, 0u32, x51, t794, &mut x85);
								x87 = t48;
								let t796 = x27 + t122;
								let t797 = splat(4u32.wrapping_mul(x84));
								x88 = t796 + t797;
								let t798 = t106 * x88;
								let t799 = x4 + t798;
								let t800 = words2(t799);
								stj_u32(t790, t48, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
								let t801 = ceq_r(x86, t85);
								let t802 = t790 & t801;
								if any(&t802) {
									let t803: R<2>;
									let t804 = bits(&t802);
									if t804.count_ones() <= 2 {
										let t805 = words2(x4);
										let t806 = words2(x88);
										let t807 = words4(x85);
										let mut t808 = [0u32; 8];
										let mut t809 = t804;
										while t809 != 0 {
											let j = t809.trailing_zeros() as usize;
											t809 &= t809 - 1;
											let t810 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t805[j], t806[j], ((t807[8 + j] as u64) << 32 | t807[j] as u64) as i64);
											t808[j] = t810;
										}
										t803 = regs2(t808);
									} else {
										t803 = i54bcb1da4862f156(l, lid0, t802, x1, x4, x88, x85);
									}
									x89 = t803;
									let t811 = cne_r(x89, t47);
									let t812 = cge_r(x89, x27);
									let t813 = t811 & t812;
									let t814 = t802 & t813;
									if any(&t814) {
										x86 = bsl_r(t814, t104, x86);
										let t815 = x89 + t85;
										let t816 = t106 * t815;
										let t817 = x4 + t816;
										let t818 = ix_on(t814, t817);
										let t819 = ld_u32(x1 as *const u8, t818, 1);
										x87 = bsl_r(t814, t819, x87);
									}
									let t820 = t802 & !t813;
									if any(&t820) {
										let t821 = cne_r(x89, t47);
										let t822 = t820 & t821;
										if any(&t822) {
											x86 = bsl_r(t822, t90, x86);
											let t823 = x89 + t85;
											let t824 = t106 * t823;
											let t825 = x4 + t824;
											let t826 = ix_on(t822, t825);
											let t827 = ld_u32(x1 as *const u8, t826, 1);
											x87 = bsl_r(t822, t827, x87);
										}
										let t828 = t820 & !t821;
										{
											let t829 = cne_r(x66, t47);
											let t830 = x12 & t829;
											let t831 = splat(if x84 == 0u32 { u32::MAX } else { 0 });
											let t832 = t830 & t831;
											let t833 = t828 & t832;
											{
												let t834: R<2>;
												let t835 = bits(&t833);
												if t835.count_ones() <= 2 {
													let mut t836 = [0u32; 8];
													let mut t837 = t835;
													while t837 != 0 {
														let j = t837.trailing_zeros() as usize;
														t837 &= t837 - 1;
														let t838 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t836[j] = t838;
													}
													t834 = regs2(t836);
												} else {
													let t839 = i1810c14a5cd977f1(l, lid0, t833, 255u32, 255u32, 0u32);
													t834 = splat(t839);
												}
												x87 = bsl_r(t833, t834, x87);
											}
											let t840 = t828 & !t832;
											{
												let t841 = ceq_r(x66, t47);
												let mut t842 = Z2;
												let t843 = t840 & t841;
												let t844 = t840 & !t841;
												{
													let t845 = splat(254u32);
													t842 = bsl_r(t843, t845, t842);
												}
												{
													t842 = bsl_r(t844, x66, t842);
												}
												let t846: R<2>;
												let t847 = bits(&t840);
												if t847.count_ones() <= 2 {
													let t848 = words2(x74);
													let t849 = words2(t842);
													let mut t850 = [0u32; 8];
													let mut t851 = t847;
													while t851 != 0 {
														let j = t851.trailing_zeros() as usize;
														t851 &= t851 - 1;
														let t852 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t848[j], t849[j], x84);
														t850[j] = t852;
													}
													t846 = regs2(t850);
												} else {
													t846 = ice59b9c68fba87dd(l, lid0, t840, x74, t842, x84);
												}
												x87 = bsl_r(t840, t846, x87);
											}
										}
									}
								}
								let t853 = ceq_r(x86, t90);
								let t854 = ceq_r(x86, t106);
								let t855 = t853 | t854;
								let t856 = ceq_r(x86, t780);
								let t857 = t855 | t856;
								let t858 = t790 & t857;
								{
									let t859 = splat(1u32.wrapping_shl(x84 as u32));
									let t860 = x83 | t859;
									x83 = bsl_r(t858, t860, x83);
								}
								let t861 = t106 * x88;
								let t862 = x4 + t861;
								let t863 = words2(t862);
								stj_u32(t790, x86, |j| (x1 as *mut u8).add(t863[j] as usize * 1));
								let t864 = x88 + t85;
								let t865 = t106 * t864;
								let t866 = x4 + t865;
								let t867 = words2(t866);
								stj_u32(t790, x87, |j| (x1 as *mut u8).add(t867[j] as usize * 1));
								let t868: R<2> = lo(x85);
								let t869 = x88 + t90;
								let t870 = t106 * t869;
								let t871 = x4 + t870;
								let t872 = words2(t871);
								stj_u32(t790, t868, |j| (x1 as *mut u8).add(t872[j] as usize * 1));
								let t873 = shr64(x85, 32u64 as u32);
								let t874: R<2> = lo(t873);
								let t875 = x88 + t104;
								let t876 = t106 * t875;
								let t877 = x4 + t876;
								let t878 = words2(t877);
								stj_u32(t790, t874, |j| (x1 as *mut u8).add(t878[j] as usize * 1));
								let t879 = t790 & live;
								let t880 = x84;
								x84 = x84.wrapping_add(1u32);
							}
							let t881: R<2> = R(core::array::from_fn(|r| vshlq_u32(t85[r], vreinterpretq_s32_u32(vandq_u32(x81[r], vdupq_n_u32(31))))));
							x90 = t881 - t85;
							let t882: R<2> = R(core::array::from_fn(|r| vshlq_u32(x60[r], vdupq_n_s32((8u32 & 31) as i32))));
							let t883 = x68 | t882;
							let t884: R<2> = R(core::array::from_fn(|r| vshlq_u32(x69[r], vdupq_n_s32((16u32 & 31) as i32))));
							let t885 = t883 | t884;
							let t886 = x83 & x90;
							let t887 = ceq_r(t886, x90);
							let t888 = ceq_r(x60, t90);
							let t889 = t887 | t888;
							let t890 = x82 & t889;
							let mut t891 = Z2;
							let t892 = t667 & t890;
							let t893 = t667 & !t890;
							{
								let t894 = splat(536870912u32);
								t891 = bsl_r(t892, t894, t891);
							}
							{
								t891 = bsl_r(t893, t48, t891);
							}
							let t895 = t885 | t891;
							let t896 = x27 + t104;
							let t897 = t106 * t896;
							let t898 = x4 + t897;
							let t899 = words2(t898);
							stj_u32(t667, t895, |j| (x1 as *mut u8).add(t899[j] as usize * 1));
							let t900 = splat(7u32);
							let t901 = x27 + t900;
							let t902 = t106 * t901;
							let t903 = x4 + t902;
							let t904 = words2(t903);
							stj_u32(t667, x83, |j| (x1 as *mut u8).add(t904[j] as usize * 1));
							let t905 = t106 * x56;
							let t906 = t122 + t905;
							let t907 = x27 + t906;
							x27 = bsl_r(t667, t907, x27);
							let t908 = ne64(x54, x16);
							let t909 = t667 & t908;
							{
								let t910 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x29 = bsl_r(t909, t910, x29);
							}
						}
					}
				}
				let t911 = t426 & live;
				let t912 = x42;
				x42 = x42.wrapping_add(1u32);
				t426 = t426 & live;
			}
			if any(&live) {
				let t913 = live & x22;
				if any(&t913) {
					let t914 = t106 * x27;
					let t915 = x4 + t914;
					let t916 = words2(t915);
					stj_u32(t913, t122, |j| (x1 as *mut u8).add(t916[j] as usize * 1));
					let t917: R<2> = lo(x13);
					let t918 = x27 + t85;
					let t919 = t106 * t918;
					let t920 = x4 + t919;
					let t921 = words2(t920);
					stj_u32(t913, t917, |j| (x1 as *mut u8).add(t921[j] as usize * 1));
					let t922 = x27 + t90;
					let t923 = t106 * t922;
					let t924 = x4 + t923;
					let t925 = words2(t924);
					stj_u32(t913, t48, |j| (x1 as *mut u8).add(t925[j] as usize * 1));
					let t926 = x27 + t104;
					let t927 = t106 * t926;
					let t928 = x4 + t927;
					let t929 = splat(255u32);
					let t930 = words2(t928);
					stj_u32(t913, t929, |j| (x1 as *mut u8).add(t930[j] as usize * 1));
					let t931 = x27 + t106;
					let t932 = t106 * t931;
					let t933 = x4 + t932;
					let t934 = words2(t933);
					stj_u32(t913, t47, |j| (x1 as *mut u8).add(t934[j] as usize * 1));
					let t935 = splat(5u32);
					let t936 = x27 + t935;
					let t937 = t106 * t936;
					let t938 = x4 + t937;
					let t939 = words2(t938);
					stj_u32(t913, t47, |j| (x1 as *mut u8).add(t939[j] as usize * 1));
					let t940 = splat(6u32);
					let t941 = x27 + t940;
					let t942 = t106 * t941;
					let t943 = x4 + t942;
					let t944 = words2(t943);
					stj_u32(t913, t47, |j| (x1 as *mut u8).add(t944[j] as usize * 1));
					let t945 = splat(7u32);
					let t946 = x27 + t945;
					let t947 = t106 * t946;
					let t948 = x4 + t947;
					let t949 = words2(t948);
					stj_u32(t913, t48, |j| (x1 as *mut u8).add(t949[j] as usize * 1));
					let t950 = x4 + t168;
					let t951 = words2(t950);
					stj_u32(t913, x28, |j| (x1 as *mut u8).add(t951[j] as usize * 1));
					res = bsl_r(t913, t48, res);
					live = live & !t913;
				}
				if any(&live) {
					let t952 = t106 * x27;
					let t953 = x4 + t952;
					let t954 = splat(6u32);
					let t955 = words2(t953);
					stj_u32(live, t954, |j| (x1 as *mut u8).add(t955[j] as usize * 1));
					let t956: R<2> = lo(x13);
					let t957 = x27 + t85;
					let t958 = t106 * t957;
					let t959 = x4 + t958;
					let t960 = words2(t959);
					stj_u32(live, t956, |j| (x1 as *mut u8).add(t960[j] as usize * 1));
					let t961 = x27 + t90;
					let t962 = t106 * t961;
					let t963 = x4 + t962;
					let t964 = words2(t963);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t964[j] as usize * 1));
					let t965 = splat(255u32);
					let t966 = t965 | x15;
					let t967 = x27 + t104;
					let t968 = t106 * t967;
					let t969 = x4 + t968;
					let t970 = words2(t969);
					stj_u32(live, t966, |j| (x1 as *mut u8).add(t970[j] as usize * 1));
					let t971 = x27 + t106;
					let t972 = t106 * t971;
					let t973 = x4 + t972;
					let t974 = words2(t973);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t974[j] as usize * 1));
					let t975 = splat(5u32);
					let t976 = x27 + t975;
					let t977 = t106 * t976;
					let t978 = x4 + t977;
					let t979 = words2(t978);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t979[j] as usize * 1));
					let t980 = x27 + t954;
					let t981 = t106 * t980;
					let t982 = x4 + t981;
					let t983 = words2(t982);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t983[j] as usize * 1));
					x91 = bsl_r(live, t48, x91);
					x92 = 0u32;
					let mut t984 = live;
					loop {
						let t985 = splat(x92);
						let t986 = clt_r(t985, x14);
						t984 = t984 & t986;
						if !any(&t984) { break; }
						let t987 = x8.as_mut_ptr() as *const u8;
						x94 = ib5bfc82c45654d49(l, lid0, t984, x0, x1, t987, 0u32, x92, &mut x93);
						x95 = t48;
						let t988 = x27 + t122;
						let t989 = splat(4u32.wrapping_mul(x92));
						x96 = t988 + t989;
						let t990 = ceq_r(x94, t85);
						let t991 = t984 & t990;
						if any(&t991) {
							let t992: R<2>;
							let t993 = bits(&t991);
							if t993.count_ones() <= 2 {
								let t994 = words2(x4);
								let t995 = words2(x27);
								let t996 = words4(x93);
								let mut t997 = [0u32; 8];
								let mut t998 = t993;
								while t998 != 0 {
									let j = t998.trailing_zeros() as usize;
									t998 &= t998 - 1;
									let t999 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t994[j], t995[j], ((t996[8 + j] as u64) << 32 | t996[j] as u64) as i64);
									t997[j] = t999;
								}
								t992 = regs2(t997);
							} else {
								t992 = i54bcb1da4862f156(l, lid0, t991, x1, x4, x27, x93);
							}
							x97 = t992;
							let t1000 = ceq_r(x97, t47);
							let t1001 = t991 & t1000;
							{
								res = bsl_r(t1001, t954, res);
								live = live & !t1001;
							}
							let t1002 = t991 & live;
							if any(&t1002) {
								x94 = bsl_r(t1002, t90, x94);
								let t1003 = x97 + t85;
								let t1004 = t106 * t1003;
								let t1005 = x4 + t1004;
								let t1006 = ix_on(t1002, t1005);
								let t1007 = ld_u32(x1 as *const u8, t1006, 1);
								x95 = bsl_r(t1002, t1007, x95);
							}
						}
						let t1008 = t984 & !t990;
						if any(&t1008) {
							let t1009 = ceq_r(x94, t954);
							let t1010 = t1008 & t1009;
							{
								res = bsl_r(t1010, t954, res);
								live = live & !t1010;
							}
							let t1011 = t1008 & !t1009;
							if any(&t1011) {
								let t1012 = ceq_r(x94, t48);
								let t1013 = t1011 & t1012;
								{
									res = bsl_r(t1013, t122, res);
									live = live & !t1013;
								}
							}
						}
						let t1014 = t984 & live;
						if any(&t1014) {
							let t1015 = splat(1u32.wrapping_shl(x92 as u32));
							let t1016 = x91 | t1015;
							x91 = bsl_r(t1014, t1016, x91);
							let t1017 = t106 * x96;
							let t1018 = x4 + t1017;
							let t1019 = words2(t1018);
							stj_u32(t1014, x94, |j| (x1 as *mut u8).add(t1019[j] as usize * 1));
							let t1020 = x96 + t85;
							let t1021 = t106 * t1020;
							let t1022 = x4 + t1021;
							let t1023 = words2(t1022);
							stj_u32(t1014, x95, |j| (x1 as *mut u8).add(t1023[j] as usize * 1));
							let t1024: R<2> = lo(x93);
							let t1025 = x96 + t90;
							let t1026 = t106 * t1025;
							let t1027 = x4 + t1026;
							let t1028 = words2(t1027);
							stj_u32(t1014, t1024, |j| (x1 as *mut u8).add(t1028[j] as usize * 1));
							let t1029 = shr64(x93, 32u64 as u32);
							let t1030: R<2> = lo(t1029);
							let t1031 = x96 + t104;
							let t1032 = t106 * t1031;
							let t1033 = x4 + t1032;
							let t1034 = words2(t1033);
							stj_u32(t1014, t1030, |j| (x1 as *mut u8).add(t1034[j] as usize * 1));
						}
						let t1035 = t984 & live;
						let t1036 = x92;
						x92 = x92.wrapping_add(1u32);
						t984 = t984 & live;
					}
					if any(&live) {
						let t1037 = splat(7u32);
						let t1038 = x27 + t1037;
						let t1039 = t106 * t1038;
						let t1040 = x4 + t1039;
						let t1041 = words2(t1040);
						stj_u32(live, x91, |j| (x1 as *mut u8).add(t1041[j] as usize * 1));
						let t1042 = x4 + t168;
						let t1043 = words2(t1042);
						stj_u32(live, x28, |j| (x1 as *mut u8).add(t1043[j] as usize * 1));
						res = bsl_r(live, t48, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn i3d775659f50567f1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x22, mut x24, mut x26, mut x28] = [Z2; 4];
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
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	let t15 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
	let t16 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z2;
	let t19 = ceq_r(t17, t18);
	let t20: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[r])));
	if any(&t20) {
		let t21: R<4>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = regs4(t23);
		let t27 = i617288eb7810a06e(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t28: R<2>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = regs2(t30);
			let t33 = splat(4u32);
			let t34 = t28 - t33;
			let t35 = splat(8u32);
			let t36 = t34 - t35;
			let t37 = splat(x20);
			let t38 = t36 + t37;
			let t39 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t38);
			let t40: R<4>;
			let t41 = bits(&t20);
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t45 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t44);
				t42[j] = vgetq_lane_u32::<0>(t45[0]);
				t42[8 + j] = vgetq_lane_u32::<0>(t45[2]);
			}
			t40 = regs4(t42);
			let t46: R<2>;
			let t47 = bits(&t20);
			let t48 = words4(t40);
			let mut t49 = [0u32; 8];
			let mut t50 = t47;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t52: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t53 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t51, t52, (t48[8 + j] as u64) << 32 | t48[j] as u64);
				t49[j] = vgetq_lane_u32::<0>(t53[0]);
			}
			t46 = regs2(t49);
			x22 = t46;
			let t54 = splat(4294967295u32);
			let t55 = ceq_r(x22, t54);
			let mut t56 = Z2;
			let t57 = t20 & t55;
			let t58 = t20 & !t55;
			{
				t56 = bsl_r(t57, t18, t56);
			}
			{
				t56 = bsl_r(t58, x22, t56);
			}
			let t59: u32;
			if ((x20) == (7u32)) {
				t59 = 8u32;
			} else {
				let t60: u32;
				if ((x20) == (6u32)) {
					t60 = 6u32;
				} else {
					t60 = x20.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
				}
				t59 = t60;
			}
			let t61 = bits(&t20);
			if t61 != 0 {
			    let j = 31 - t61.leading_zeros() as usize;
			    (x15.wrapping_add((388u32.wrapping_add(4u32.wrapping_mul(t59)) as u64) as usize) as *mut u32).write_unaligned(words2(t56)[j]);
			}
			let t62 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t63 = ib316ba7b47acd3cf(l, lid0, t20, x17, 104u32);
		let t64: R<4>;
		let t65 = bits(&t20);
		let mut t66 = [0u32; 16];
		let mut t67 = t65;
		while t67 != 0 {
			let j = t67.trailing_zeros() as usize;
			t67 &= t67 - 1;
			let t68 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t63.as_ptr());
			t66[j] = vgetq_lane_u32::<0>(t68[0]);
			t66[8 + j] = vgetq_lane_u32::<0>(t68[2]);
		}
		t64 = regs4(t66);
		let t69: R<2>;
		let t70 = bits(&t20);
		let t71 = words4(t64);
		let mut t72 = [0u32; 8];
		let mut t73 = t70;
		while t73 != 0 {
			let j = t73.trailing_zeros() as usize;
			t73 &= t73 - 1;
			let t74: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t75 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t74, t63.as_ptr(), (t71[8 + j] as u64) << 32 | t71[j] as u64);
			t72[j] = vgetq_lane_u32::<0>(t75[0]);
		}
		t69 = regs2(t72);
		x24 = t69;
		let t76 = splat(4294967295u32);
		let t77 = ceq_r(x24, t76);
		let mut t78 = Z2;
		let t79 = t20 & t77;
		let t80 = t20 & !t77;
		{
			t78 = bsl_r(t79, t18, t78);
		}
		{
			t78 = bsl_r(t80, x24, t78);
		}
		let t81 = bits(&t20);
		if t81 != 0 {
		    let j = 31 - t81.leading_zeros() as usize;
		    (x15.wrapping_add(424usize) as *mut u32).write_unaligned(words2(t78)[j]);
		}
		let t82: R<2>;
		let t83 = bits(&t20);
		let mut t84 = [0u32; 8];
		let mut t85 = t83;
		while t85 != 0 {
			let j = t85.trailing_zeros() as usize;
			t85 &= t85 - 1;
			let t86 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
			t84[j] = t86;
		}
		t82 = regs2(t84);
		let t87 = splat(33u32);
		let t88 = t82 - t87;
		let t89 = splat(7u32);
		let t90 = t88 + t89;
		let t91 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t90);
		let t92: R<4>;
		let t93 = bits(&t20);
		let mut t94 = [0u32; 16];
		let mut t95 = t93;
		while t95 != 0 {
			let j = t95.trailing_zeros() as usize;
			t95 &= t95 - 1;
			let t96: *const u8 = ((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t97 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t96);
			t94[j] = vgetq_lane_u32::<0>(t97[0]);
			t94[8 + j] = vgetq_lane_u32::<0>(t97[2]);
		}
		t92 = regs4(t94);
		let t98: R<2>;
		let t99 = bits(&t20);
		let t100 = words4(t92);
		let mut t101 = [0u32; 8];
		let mut t102 = t99;
		while t102 != 0 {
			let j = t102.trailing_zeros() as usize;
			t102 &= t102 - 1;
			let t103: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t104: *const u8 = ((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t105 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t103, t104, (t100[8 + j] as u64) << 32 | t100[j] as u64);
			t101[j] = vgetq_lane_u32::<0>(t105[0]);
		}
		t98 = regs2(t101);
		x26 = t98;
		let t106 = ceq_r(x26, t76);
		let mut t107 = Z2;
		let t108 = t20 & t106;
		let t109 = t20 & !t106;
		{
			t107 = bsl_r(t108, t18, t107);
		}
		{
			t107 = bsl_r(t109, x26, t107);
		}
		let t110 = bits(&t20);
		if t110 != 0 {
		    let j = 31 - t110.leading_zeros() as usize;
		    (x15.wrapping_add(416usize) as *mut u32).write_unaligned(words2(t107)[j]);
		}
	}
	let t111 = ib28306d6ee9446db(l, lid0, arg0, x16, x17, x13);
	x28 = t18;
	x29 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x30 = x9;
	loop {
		let t112 = iota(x30);
		let t113 = splat(x29);
		let t114 = clt_r(t112, t113);
		if !all(&t114) { break; }
		let t115 = i741d2d3e57ad0b95(l, lid0, splat(u32::MAX), t111.as_ptr(), x30);
		let mut t116 = Z2;
		let t117 = !t115;
		{
			let t118 = splat(1u32);
			t116 = bsl_r(t115, t118, t116);
		}
		{
			t116 = bsl_r(t117, t18, t116);
		}
		x28 = x28 + t116;
		x30 = x30.wrapping_add(x10);
	}
	let mut t119 = live;
	loop {
		let t120 = iota(x30);
		let t121 = splat(x29);
		let t122 = clt_r(t120, t121);
		t119 = t119 & t122;
		if !any(&t119) { break; }
		let t123: R<2>;
		let t124 = bits(&t119);
		if t124.count_ones() <= 2 {
			let mut t125 = [0u32; 8];
			let mut t126 = t124;
			while t126 != 0 {
				let j = t126.trailing_zeros() as usize;
				t126 &= t126 - 1;
				let t127 = iec229073dafd6695(l, lid0, t111.as_ptr(), x30.wrapping_add(j as u32));
				t125[j] = vgetq_lane_u32::<0>(t127[0]);
			}
			t123 = regs2(t125);
		} else {
			t123 = i741d2d3e57ad0b95(l, lid0, t119, t111.as_ptr(), x30);
		}
		let mut t128 = Z2;
		let t129 = t119 & t123;
		let t130 = t119 & !t123;
		{
			let t131 = splat(1u32);
			t128 = bsl_r(t129, t131, t128);
		}
		{
			t128 = bsl_r(t130, t18, t128);
		}
		let t132 = x28 + t128;
		x28 = bsl_r(t119, t132, x28);
		let t133 = t119 & live;
		x30 = x30.wrapping_add(x10);
	}
	let t134 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x28, x9, x10, arg8);
	x28 = splat(t134);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t135 = ceq_r(t17, t18);
		let t136 = live & t135;
		{
			let t137 = bits(&t136);
			if t137 != 0 {
			    let j = 31 - t137.leading_zeros() as usize;
			    (x15.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(words2(x28)[j]);
			}
		}
	}
}

/// `blk`.
#[inline]
pub(super) unsafe fn i3d841357b9cedabc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = i851c09288cf0ff52(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `rg_read`.
pub(super) unsafe fn i3da48f1230a6f698(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: &mut R<2>) -> bool {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z2; 10];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x5 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x5, t4);
	let t6: R<2> = lo(x2);
	let t7 = x0 + cat_w(t6, Z2);
	let t8 = lda_u32(t7, live);
	let t9 = splat(5u32);
	let t10 = cne_r(t8, t9);
	let t11 = t5 | t10;
	let t12 = live & !t11;
	let mut t13: R<2> = t11;
	if any(&t12) {
		let t14 = splat(12u32);
		let t15 = x2 + t14;
		let t16: R<2> = lo(t15);
		let t17 = x0 + cat_w(t16, Z2);
		let t18 = lda_u32(t17, t12);
		let t19 = splat(255u32);
		let t20 = t18 & t19;
		let t21: R<2>;
		let t22 = bits(&t12);
		if t22.count_ones() <= 2 {
			let t23 = words2(t20);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i0ef2788898beeb2c(l, lid0, splat(u32::MAX), t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = regs2(t24);
		} else {
			t21 = i5b6a124eac26a4bf(l, lid0, t12, t20);
		}
		let t27 = !t21;
		t13 = bsl_r(t12, t27, t13);
	}
	let t28 = t13 & live;
	if any(&t28) {
		res = 0i32 != 0;
		return res;
	}
	let t29 = splat(32u32);
	x6 = x2 + t29;
	let t30 = splat(16u32);
	x7 = x6 + t30;
	let t31: R<2> = lo(x6);
	let t32 = x0 + cat_w(t31, Z2);
	let t33 = lda_u32(t32, live);
	let t34 = splat(2u32);
	let t35 = ceq_r(t33, t34);
	let t36 = splat(4u32);
	let t37 = x6 + t36;
	let t38: R<2> = lo(t37);
	let t39 = x0 + cat_w(t38, Z2);
	let t40 = lda_u32(t39, live);
	let t41 = splat(255u32);
	let t42 = t40 & t41;
	let t43 = ceq_r(t42, x5);
	x8 = t35 & t43;
	let t44: R<2> = lo(x7);
	let t45 = x0 + cat_w(t44, Z2);
	let t46 = lda_u32(t45, live);
	let t47 = ceq_r(t46, t34);
	let t48 = x7 + t36;
	let t49: R<2> = lo(t48);
	let t50 = x0 + cat_w(t49, Z2);
	let t51 = lda_u32(t50, live);
	let t52 = t51 & t41;
	let t53 = ceq_r(t52, x5);
	x9 = t47 & t53;
	let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x8[r])));
	let t55: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x9[r])));
	let t56 = ceq_r(t54, t55);
	let t57 = t56 & live;
	if any(&t57) {
		res = 0i32 != 0;
		return res;
	}
	let mut t58 = Z2;
	let t59 = live & x8;
	let t60 = live & !x8;
	{
		t58 = bsl_r(t59, x6, t58);
	}
	{
		t58 = bsl_r(t60, x7, t58);
	}
	x10 = t58;
	let mut t61 = Z2;
	let t62 = live & x8;
	let t63 = live & !x8;
	{
		t61 = bsl_r(t62, x7, t61);
	}
	{
		t61 = bsl_r(t63, x6, t61);
	}
	x11 = t61;
	let t64: R<2> = lo(x11);
	let t65 = x0 + cat_w(t64, Z2);
	x12 = lda_u32(t65, live);
	let t66 = ceq_r(x12, t36);
	let t67 = ceq_r(x12, t9);
	let t68 = t66 | t67;
	let t69 = ceq_r(x12, t34);
	let t70 = x11 + t36;
	let t71: R<2> = lo(t70);
	let t72 = x0 + cat_w(t71, Z2);
	let t73 = lda_u32(t72, live);
	let t74 = t73 & t41;
	let t75 = cne_r(t74, x5);
	let t76 = t69 & t75;
	x13 = t68 | t76;
	let t77 = x10 + t36;
	let t78: R<2> = lo(t77);
	let t79 = x0 + cat_w(t78, Z2);
	let t80 = lda_u32(t79, live);
	let t81: R<2> = R(core::array::from_fn(|r| vshlq_u32(t80[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x14 = t81 & t41;
	let t82 = !x13;
	let t83 = splat(8u32);
	let t84 = x1 + t83;
	let t85: R<2> = lo(t84);
	let t86 = x0 + cat_w(t85, Z2);
	let t87 = lda_u32(t86, live);
	let t88 = cge_r(x14, t87);
	let t89 = t82 | t88;
	let t90 = t89 & live;
	if any(&t90) {
		res = 0i32 != 0;
		return res;
	}
	let t91 = t36 * x14;
	let t92 = t83 + t91;
	let t93 = t36 * t92;
	let t94 = x1 + t93;
	let t95: R<2> = lo(t94);
	let t96 = x0 + cat_w(t95, Z2);
	let t97 = lda_u32(t96, live);
	let t98 = splat(1u32);
	let t99 = cne_r(t97, t98);
	let t100 = splat(28u32);
	let t101 = x1 + t100;
	let t102: R<2> = lo(t101);
	let t103 = x0 + cat_w(t102, Z2);
	let t104 = lda_u32(t103, live);
	let t105: R<2> = R(core::array::from_fn(|r| vshlq_u32(t104[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x14[r], vdupq_n_u32(31)))))));
	let t106 = t105 & t98;
	let t107 = Z2;
	let t108 = cne_r(t106, t107);
	let t109 = t99 | t108;
	let t110 = t109 & live;
	if any(&t110) {
		res = 0i32 != 0;
		return res;
	}
	let mut t111 = Z2;
	let t112 = live & x8;
	let t113 = live & !x8;
	{
		t111 = bsl_r(t112, t107, t111);
	}
	{
		t111 = bsl_r(t113, t98, t111);
	}
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t111, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, x14, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	res = 1i32 != 0;
	return res;
}

/// `probe_outside`.
pub(super) unsafe fn i3e0103b4f7f30eb7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = i28cd41d04e698da9(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14 = t10 | t13;
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

