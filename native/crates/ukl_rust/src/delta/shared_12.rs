//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_varint`.
pub(super) unsafe fn ice679be720a752cd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut x1 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	't1: loop {
		if !(x2 < 64u32) { break; }
		x3 = ib13bbd315701ff0b(l, lid0, live, x0b, x0i);
		let t2 = splat(127u32);
		let t3 = and_r(x3, t2);
		let t4: [uint32x4_t; 8] = lo(t3);
		let t5 = shl64(cat_w(t4, [Z; 8]), (x2 as u64) as u32);
		x1 = orr_r(x1, t5);
		let t6 = splat(128u32);
		let t7 = and_r(x3, t6);
		let t8 = [Z; 8];
		let t9 = ceq_r(t7, t8);
		let t10 = and_r(t9, live);
		if any(&t10) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	let t11 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t12 = iota(x0i);
	let t13 = words8(t12);
	stj_u8(live, t11, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t13[j] as usize * 24));
	res = t0;
	return res;
}

/// `rel_create`.
pub(super) unsafe fn icf3c648912ed998b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = add_r(x4, t0);
	let t2 = splat(776u32);
	let t3 = mul_r(t1, t2);
	let t4 = splat(256u32);
	x7 = add_r(t4, t3);
	let t5 = splat(64u32);
	x8 = i92cca15f55f027e8(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, t6, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = and_r(t10, live);
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = add_r(x8, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = [Z; 8];
		let t18 = add_r(x8, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = add_r(x8, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = [Z; 8];
		let t27 = and_r(live, t25);
		let t28 = bic_r(live, t25);
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535)));
		let t30: [uint32x4_t; 8] = lo(x8);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = add64(t31, splat64(16u64));
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = [Z; 8];
		let t35 = and_r(live, t33);
		let t36 = bic_r(live, t33);
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = add_r(x8, t37);
		let t39: [uint32x4_t; 8] = lo(t38);
		let t40 = add64(x0, cat_w(t39, [Z; 8]));
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = add_r(x8, t41);
		let t43 = add_r(x8, t4);
		let t44 = i05f5b4209411b6f6(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(24)));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(24)));
		let t48 = cat_w(lo(t46), lo(t47));
		let t49 = add64(splat64(x3b as usize as u64), t48);
		let t50 = cat_w(lo(t49), hi(t49));
		if32a6dfe7a8f5db0(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = add_r(x8, t51);
		let t53 = add_r(x8, t4);
		let t54 = mul_r(x4, t2);
		let t55 = add_r(t53, t54);
		i499d22d86f10ce9d(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_mask64`.
#[inline]
pub(super) unsafe fn icf6c2ef9342757d1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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

/// `merge_digests_inner`.
pub(super) unsafe fn icf90a6d3f1d1776d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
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
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8d9c649eff7b3de5(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = ifbe08c4a43bfefb1(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = ib0396d47fde2d2b9(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = if446697f461d4b94(l, lid0, splat(u32::MAX), t28, t29, t33);
	i7f5e63dc2327286a(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `rr_sym_text`.
pub(super) unsafe fn id04f458bfe6d6a03(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64(x0b as usize as u64), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = i5103b4c9a40ad0c8(l, lid0, live, t7, x1);
	let t9 = add64(t2, t8);
	res = lda_u32(t9, live);
	return res;
}

/// `own_hash`.
pub(super) unsafe fn id0daf3a3045c7a27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x6: u32 = 0;
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = add64(x3, splat64((x6 as u64).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, t0);
		let t5 = ic97564159a1e90f2(l, lid0, t0, x0, x1, x2, t4);
		let t6 = iac6e7531e691d6ee(l, lid0, t0, x0, 0u64, x5, t5);
		x5 = bsl_w(t0, t6, x5);
		let t7 = and_r(t0, live);
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn id115269095b89136(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(32u64));
	x3 = i1f1f51dc612740e1(l, lid0, live, t1, t2, x2);
	let t3 = add64(x0, splat64(8u64));
	let t4 = lda_u64(t3, live);
	let t5 = add64(x0, splat64(32u64));
	let t6 = i1f1f51dc612740e1(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `square_map_items_inner`.
pub(super) unsafe fn id1770cbef439ffef(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = i7cc2649181249acd(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn id185868556eb3e45(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					t6 = i1be100a12c925e85(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `desc_row`.
pub(super) unsafe fn id1cf4743df14896b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [[Z; 16]; 5];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		let t5 = lt64(x4, x5);
		let t6 = and_r(t5, live);
		if !any(&t6) { break; }
		let t7 = add64(x4, x5);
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
		let t10: [uint32x4_t; 8] = [vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4)), vld1q_u32(t9xl.as_ptr().add(8)), vld1q_u32(t9xl.as_ptr().add(12)), vld1q_u32(t9xl.as_ptr().add(16)), vld1q_u32(t9xl.as_ptr().add(20)), vld1q_u32(t9xl.as_ptr().add(24)), vld1q_u32(t9xl.as_ptr().add(28))];
		let t11: [uint32x4_t; 8] = [vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4)), vld1q_u32(t9xh.as_ptr().add(8)), vld1q_u32(t9xh.as_ptr().add(12)), vld1q_u32(t9xh.as_ptr().add(16)), vld1q_u32(t9xh.as_ptr().add(20)), vld1q_u32(t9xh.as_ptr().add(24)), vld1q_u32(t9xh.as_ptr().add(28))];
		x6 = cat_w(t10, t11);
		let t12 = mul64(x6, splat64(32u64));
		let t13 = add64(x3, t12);
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = and_r(t15, live);
		if any(&t16) {
			x4 = add64(x6, splat64(1u64));
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = mul64(x4, splat64(32u64));
	let t19 = add64(x3, t18);
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = and_r(t17, t21);
	let mut t23 = [Z; 16];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		let t26 = mul64(x4, splat64(32u64));
		let t27 = add64(x3, t26);
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn id2ba2a872d71a4dc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ia5c8524c2ea906c3(l, lid0, live, &mut (*x0), x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = i68e6939da381c09b(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn id3009ad437822de7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = id1cf4743df14896b(l, lid0, live, x0, x1);
	let t1 = add64(t0, splat64(16u64));
	res = lda_u64(t1, live);
	return res;
}

/// `sk_labels_begin`.
pub(super) unsafe fn id312883e2c2eff39(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = splat64(128u64);
	sta_u64(t0, live, t1);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		let t2 = add64(x0, splat64(18768u64));
		let t3 = add64(t2, splat64((x1 as u64).wrapping_mul(16u64)));
		let t4 = add64(t3, splat64(0u64.wrapping_mul(8u64)));
		let t5 = splat64((-1i64) as u64);
		sta_u64(t4, live, t5);
		let t6 = add64(x0, splat64(18768u64));
		let t7 = add64(t6, splat64((x1 as u64).wrapping_mul(16u64)));
		let t8 = add64(t7, splat64(1u64.wrapping_mul(8u64)));
		let t9 = splat64(0i64 as u64);
		sta_u64(t8, live, t9);
		let t10 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t11 = add64(x0, splat64(72u64));
	let t12 = splat64(0u64);
	sta_u64(t11, live, t12);
	let t13 = add64(x0, splat64(64u64));
	sta_u64(t13, live, t12);
	let t14 = add64(x0, splat64(56u64));
	sta_u64(t14, live, t12);
	let t15 = add64(x0, splat64(8u64));
	let t16 = splat64(2u64);
	sta_u64(t15, live, t16);
	let t17 = add64(x0, splat64(16u64));
	let t18 = splat64(18446744073709551615u64);
	sta_u64(t17, live, t18);
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn id36c3e61f89a3aa1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = and_r(t0, t1);
	return res;
}

/// `layer_part`.
pub(super) unsafe fn id40ccba59a3915ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 64);
	x2 = i1078e0cef239de12(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 64);
	x3 = ic2b077ecb1c51c85(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = and_r(t5, t6);
		if !any(&t5) { break; }
		let t7 = add_r(x2, x3);
		x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1)));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = [Z; 8];
		let t11 = i24ece5afc9166e0f(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = and_r(t5, t12);
		{
			let t14 = splat(1u32);
			let t15 = add_r(x5, t14);
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = bic_r(t5, t12);
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = and_r(live, t17);
	let mut t19: [uint32x4_t; 8] = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 64);
		let t22 = [Z; 8];
		let t23 = i24ece5afc9166e0f(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = [Z; 8];
	let t26 = and_r(live, t19);
	let t27 = bic_r(live, t19);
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

/// `text_utf8`.
pub(super) unsafe fn id425ff3e4797edf5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = and_r(live, t5);
		if any(&t6) {
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
			let t8 = splat(192u32);
			let t9 = orr_r(t8, t7);
			let t10 = splat(63u32);
			let t11 = and_r(x0, t10);
			let t12 = orr_r(t0, t11);
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32)));
			let t14 = orr_r(t9, t13);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = and_r(live, t17);
			if any(&t18) {
				let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t20 = splat(224u32);
				let t21 = orr_r(t20, t19);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t23 = splat(63u32);
				let t24 = and_r(t22, t23);
				let t25 = orr_r(t0, t24);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t27 = orr_r(t21, t26);
				let t28 = and_r(x0, t23);
				let t29 = orr_r(t0, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t31 = orr_r(t27, t30);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = bic_r(live, t18);
			}
			if any(&live) {
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32))));
				let t34 = splat(240u32);
				let t35 = orr_r(t34, t33);
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t37 = splat(63u32);
				let t38 = and_r(t36, t37);
				let t39 = orr_r(t0, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t41 = orr_r(t35, t40);
				let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t43 = and_r(t42, t37);
				let t44 = orr_r(t0, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t46 = orr_r(t41, t45);
				let t47 = and_r(x0, t37);
				let t48 = orr_r(t0, t47);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32)));
				let t50 = orr_r(t46, t49);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `cache_open_open_items_n`.
#[inline]
pub(super) unsafe fn id4f6306ebd746a06(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `row_blob`.
pub(super) unsafe fn id571fa25592a09bb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5b: *const u8, x5i: u32) -> [uint32x4_t; 8] {
	let mut x6: [[uint32x4_t; 16]; 4] = [[Z; 16]; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat(x4.wrapping_add(x7));
		let t1 = i6f2b3e0d80838e58(l, lid0, live, x2, x3, t0);
		let t2 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t2] = bsl_w(live, t1, x6[t2]);
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = i4bf9d855e34b1234(l, lid0, live, arg0, x1, &mut x6, x5b, x5i);
	return res;
}

/// `text_same`.
pub(super) unsafe fn id5af8ed435b6aef8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i59eb00c77c54ba48(l, lid0, live, x0b, x0i);
	let t1 = i59eb00c77c54ba48(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = and_r(t2, t3);
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40)));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40)));
		let t7 = cat_w(lo(t5), lo(t6));
		let t8 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t7);
		let t9 = cat_w(lo(t8), hi(t8));
		x4 = i0ba29091e59265e8(l, lid0, t2, t9);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x5 = i0ba29091e59265e8(l, lid0, t2, t14);
		let t15 = cne_r(x4, x5);
		let t16 = and_r(t2, t15);
		{
			let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t17, res);
			live = bic_r(live, t16);
		}
		let t18 = and_r(t2, live);
		if any(&t18) {
			let t19 = splat(0i32 as u32);
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t19[r])));
			let t21 = and_r(t18, t20);
			{
				let t22 = splat((-1i32) as u32);
				let t23 = ceq_r(x4, t22);
				res = bsl_r(t21, t23, res);
				live = bic_r(live, t21);
			}
		}
		let t24 = and_r(t2, live);
		t2 = and_r(t2, live);
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn id5c57e3934a0d1aa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(56u64));
	let t1 = lda_u64(t0, live);
	i190b117db48276b6(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i24ece5afc9166e0f(l, lid0, live, t2, x1, x2);
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn id5fcfd5716d0cda2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	let t4 = lda_u32(t3, live);
	let t5 = [Z; 8];
	let t6 = cne_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	{
		t7 = bsl_r(t8, x2, t7);
	}
	{
		t7 = bsl_r(t9, x3, t7);
	}
	res = t7;
	return res;
}

/// `kill_rank`.
pub(super) unsafe fn id609ddfeaa538e23(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!63u32);
	x3 = and_r(x2, t0);
	let t1 = splat(64u32);
	let t2 = add_r(x3, t1);
	let t3 = clt_r(t2, x1);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = add_r(x3, t1);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = and_r(t8, t9);
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = i76359b6e8c467625(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = [Z; 8];
		let t15 = and_r(t8, t12);
		let t16 = bic_r(t8, t12);
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = [Z; 8];
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = add_r(x5, t14);
		x5 = bsl_r(t8, t19, x5);
		let t20 = and_r(t8, live);
		let t21 = splat(1u32);
		let t22 = add_r(x6, t21);
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn id65a773b41c5512f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i8d9c649eff7b3de5(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = if603fa5a2cbdef92(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i3aa3db96d2048988(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = i3aa3db96d2048988(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = if446697f461d4b94(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ie56fccb7fd9ac568(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t35 = splat(24u32);
		x14 = i586c31f8b5cdc305(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = and_r(live, t36);
		if any(&t37) {
			let t38 = i6ec95f82969cc5c1(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			let t39 = ix_on(t37, t14);
			let t40 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on(t37, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t37, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = ix_on(t37, t14);
			let t46 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t45, 64);
			let t47 = ie56fccb7fd9ac568(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			if20c5e367a162b43(l, lid0, t37, t38.as_ptr() as *const u8, 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = bic_r(live, t36);
		if any(&t48) {
			let t49 = i6ddc94641ac60ef4(l, lid0, t48, t10.as_ptr() as *const u8, 0u32, x12);
			let t50 = i4d752c00c001b9f6(l, lid0, t48, t31.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32);
			let t51 = ix_on(t48, t14);
			let t52 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t14);
			let t54 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on(t48, t14);
			let t56 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 40);
			let t57 = ix_on(t48, t14);
			let t58 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 40);
			let t59 = ifbe08c4a43bfefb1(l, lid0, t48, t10.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t14);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = ib0396d47fde2d2b9(l, lid0, t48, t17.as_ptr() as *const u8, 0u32);
			let t63 = mul_r(t61, t62);
			let t64 = sub_r(x9, x14);
			i9328c59da79d1038(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `state_live`.
pub(super) unsafe fn id6b20a3ee2236617(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ieff43c33fdf05b36(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = if51009644a07d42b(l, lid0, live, x0, x3);
		x4 = i139e32b692063a3f(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !any(&t5) { break; }
			let t7 = if51009644a07d42b(l, lid0, t5, x0, x5);
			let t8 = i00577bfb8f925d2e(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = and_r(t5, t8);
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = bic_r(live, t9);
			}
			let t11 = and_r(t5, live);
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = and_r(t5, live);
			t5 = and_r(t5, live);
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `order_open_items_n`.
pub(super) unsafe fn id84b89f2634d3dfb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_120 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i918684c39de6c31a(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id3009ad437822de7(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, x6_120);
	let t9 = bic_r(live, x6_120);
	{
		let t10 = [Z; 8];
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn id8a507a38d6c2586(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		sta_u32(x1, t2, x0);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = and_r(live, t5);
		if any(&t6) {
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
			let t8 = splat(192u32);
			let t9 = orr_r(t8, t7);
			let t10 = splat(63u32);
			let t11 = and_r(x0, t10);
			let t12 = orr_r(t0, t11);
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32)));
			let t14 = orr_r(t9, t13);
			sta_u32(x1, t6, t14);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = and_r(live, t17);
			if any(&t18) {
				let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t20 = splat(224u32);
				let t21 = orr_r(t20, t19);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t23 = splat(63u32);
				let t24 = and_r(t22, t23);
				let t25 = orr_r(t0, t24);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t27 = orr_r(t21, t26);
				let t28 = and_r(x0, t23);
				let t29 = orr_r(t0, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t31 = orr_r(t27, t30);
				sta_u32(x1, t18, t31);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = bic_r(live, t18);
			}
			if any(&live) {
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32))));
				let t34 = splat(240u32);
				let t35 = orr_r(t34, t33);
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t37 = splat(63u32);
				let t38 = and_r(t36, t37);
				let t39 = orr_r(t0, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t41 = orr_r(t35, t40);
				let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t43 = and_r(t42, t37);
				let t44 = orr_r(t0, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t46 = orr_r(t41, t45);
				let t47 = and_r(x0, t37);
				let t48 = orr_r(t0, t47);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32)));
				let t50 = orr_r(t46, t49);
				sta_u32(x1, live, t50);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `clif_f16_start`.
pub(super) unsafe fn id9bee89380294ba2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i4034fdef9a591e80(l, lid0, live, x0, x1, x2);
	let t1 = add64(x1, splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t2 = lda_u32(t1, live);
	res = idbca84e620c455c9(l, lid0, live, t0, t2);
	return res;
}

/// `rr_of`.
pub(super) unsafe fn id9fd9d4294b96504(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 16]) -> [[u8; 168]; 32] {
	let mut x6 = [[0u8; 168]; 32];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = add64(x0, x1);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = add64(x2, x3);
	let t4 = words8(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words8(t1);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = words8(t1);
	stj_u64(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t6[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t7 = add64(x4, splat64(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64));
		let t8 = lda_u32(t7, live);
		let t9 = words8(t1);
		stj_u32(live, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 168));
		let t10 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn ida05c874f38c309f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = splat64(arg0 as usize as u64);
		let t11 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = i3aa3db96d2048988(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = i3aa3db96d2048988(l, lid0, live, t13, t14);
		let t15 = addrs_w(x11, live);
		let t16 = add64(x10, splat64(328u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
		let t18 = mul64(splat64(8u64), x12);
		let t19 = add64(splat64(16u64), t18);
		let t20 = add64(x11, splat64(320u64));
		let t21: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(320u64 as u64 as usize));
		sta_u64(t20, live, t19);
		let t22 = add64(x11, splat64(328u64));
		let t23: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(328u64 as u64 as usize));
		sta_u64(t22, live, x12);
		let t24 = add64(x10, splat64(336u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t28 = cat_w(t26, t27);
		let t29 = add64(t24, t28);
		x13 = lda_u64(t29, live);
		let t30 = mul64(x13, x13);
		let t31 = add64(x11, splat64(336u64));
		let t32: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(336u64 as u64 as usize));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t35 = cat_w(t33, t34);
		let t36 = add64(t31, t35);
		sta_u64(t36, live, t30);
	}
}

/// `atoms_word`.
#[inline]
pub(super) unsafe fn ida6b89001df3deee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(a1.wrapping_add(x1 as u64) as usize) as *const u64).read_unaligned();
	return res;
}

/// `phase_place`.
pub(super) unsafe fn idab0f539f06cd61f(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [[Z; 8]; 12];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32);
	let t4 = mul_r(t3, x3);
	let t5 = add_r(t2, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(t1, cat_w(t6, [Z; 8]));
	x7 = lda_u32(t7, splat(u32::MAX));
	let t8 = ld_u64(x1b as *const u8, t0, 64);
	let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t10 = mul_r(t3, x3);
	let t11 = add_r(t9, t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13 = add64(t8, cat_w(t12, [Z; 8]));
	x8 = lda_u32(t13, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		let t14 = splat(64u32);
		let t15 = mul_r(x3, t14);
		let t16 = splat(x9);
		let t17 = add_r(t15, t16);
		let t18 = iota(x4);
		x10 = add_r(t17, t18);
		let t19 = iota(x0i);
		let t20 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = clt_r(x10, t20);
		let t22 = iota(x4.wrapping_add(x9));
		let t23 = clt_r(t22, t14);
		let t24 = and_r(t23, t21);
		let mut t25 = [Z; 8];
		let t26 = mvn_r(t24);
		if any(&t24) {
			let t27 = ix_on(t24, t0);
			let t28 = ld_u64(x1b as *const u8, t27, 64);
			let t29 = ix_on(t24, t0);
			let t30 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
			let t31 = mul_r(t3, x10);
			let t32 = add_r(t30, t31);
			let t33: [uint32x4_t; 8] = lo(t32);
			let t34 = add64(t28, cat_w(t33, [Z; 8]));
			let t35 = lda_u32(t34, t24);
			t25 = bsl_r(t24, t35, t25);
		}
		{
			let t36 = splat(0i32 as u32);
			t25 = bsl_r(t26, t36, t25);
		}
		x11 = t25;
		let t37 = splat(0i32 as u32);
		let t38 = cne_r(x11, t37);
		let mut t39 = [Z; 8];
		let t40 = mvn_r(t38);
		{
			let t41 = splat(1u32);
			t39 = bsl_r(t38, t41, t39);
		}
		{
			let t42 = [Z; 8];
			t39 = bsl_r(t40, t42, t39);
		}
		let t43 = if3c3d359972b271b(l, lid0, splat(u32::MAX), t39, x4, x5, arg8);
		let t44 = iota(0u32);
		x12_0 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t44, 8);
		x12_4 = ld_u32((t43.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
		let mut t46 = [Z; 8];
		let t47 = mvn_r(t45);
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			let t49 = [Z; 8];
			t46 = bsl_r(t47, t49, t46);
		}
		let t50 = if3c3d359972b271b(l, lid0, splat(u32::MAX), t46, x4, x5, arg8);
		x13_0 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t44, 8);
		x13_4 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t51 = cne_r(x11, t37);
		if any(&t51) {
			x14 = add_r(x7, x12_0);
			x15 = add_r(x8, x13_0);
			let t52 = ix_on(t51, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 64);
			let t54 = ix_on(t51, t0);
			let t55 = ld_u64(x1b as *const u8, t54, 64);
			let t56 = ix_on(t51, t0);
			let t57 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t56, 64);
			let t58 = ix_on(t51, t0);
			let t59 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t58, 64);
			let t60 = splat(12u32);
			let t61 = i6a38ceace40a3b1f(l, lid0, t51, t55, t60, t57, t59);
			let t62 = mul_r(t3, x10);
			let t63 = add_r(t61, t62);
			let t64: [uint32x4_t; 8] = lo(t63);
			let t65 = add64(t53, cat_w(t64, [Z; 8]));
			x16 = lda_u32(t65, t51);
			let t66 = ix_on(t51, t0);
			let t67 = ld_u64(x1b as *const u8, t66, 64);
			let t68 = ix_on(t51, t0);
			let t69 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t68, 64);
			let t70 = mul_r(t3, x14);
			let t71 = add_r(t69, t70);
			let t72: [uint32x4_t; 8] = lo(t71);
			let t73 = add64(t67, cat_w(t72, [Z; 8]));
			sta_u32(t73, t51, x16);
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
			let mut t75 = [Z; 8];
			let t76 = and_r(t51, t74);
			let t77 = bic_r(t51, t74);
			{
				let t78 = splat(1u32);
				t75 = bsl_r(t76, t78, t75);
			}
			{
				let t79 = splat(4294967295u32);
				t75 = bsl_r(t77, t79, t75);
			}
			let t80 = ix_on(t51, t0);
			let t81 = ld_u64(x1b as *const u8, t80, 64);
			let t82 = ix_on(t51, t0);
			let t83 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t82, 64);
			let t84 = mul_r(t3, x14);
			let t85 = add_r(t83, t84);
			let t86: [uint32x4_t; 8] = lo(t85);
			let t87 = add64(t81, cat_w(t86, [Z; 8]));
			sta_u32(t87, t51, t75);
			let t88 = ix_on(t51, t0);
			let t89 = ld_u64(x1b as *const u8, t88, 64);
			let t90 = ix_on(t51, t0);
			let t91 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t90, 64);
			let t92 = mul_r(t3, x14);
			let t93 = add_r(t91, t92);
			let t94: [uint32x4_t; 8] = lo(t93);
			let t95 = add64(t89, cat_w(t94, [Z; 8]));
			sta_u32(t95, t51, x15);
			let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
			let t97 = and_r(t51, t96);
			if any(&t97) {
				x17 = 0u32;
				x18 = i37147ea1b8c0618a(l, lid0, t97, x0b, x0i);
				let mut t98 = t97;
				loop {
					let t99 = splat(x17);
					let t100 = clt_r(t99, x18);
					t98 = and_r(t98, t100);
					if !any(&t98) { break; }
					let t101 = i4e4e6f6e3f5f1a18(l, lid0, t98, x2);
					let t102 = splat(x17);
					let t103 = i495297904a25fe2d(l, lid0, t98, x0b, x0i, x16, t102);
					ibd93bbbb58ddf3e7(l, lid0, t98, x2, t101, x15, x17, t103);
					let t104 = and_r(t98, live);
					let t105 = x17;
					x17 = x17.wrapping_add(1u32);
				}
			}
		}
		x7 = add_r(x7, x12_4);
		x8 = add_r(x8, x13_4);
		x9 = x9.wrapping_add(x5);
	}
}

/// `clif_rows_width`.
pub(super) unsafe fn idab1f123b88f6f46(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x6 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat(x4);
	x5 = if956984fe6f766a4(l, lid0, live, x0, x3, t0);
	let t1 = add64(x0, x5);
	x6 = lda_u32(t1, live);
	res = x6;
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn idb31b86ab5e4d384(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = ia1f79452d99a94fd(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn idba0e9366de6c1c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [[Z; 8]; 15];
	let [mut x4, mut x8, mut x14] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(x0b as usize as u64), t3);
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i5a83a96efe612c39(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t11 = splat(4u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
			t10 = and_r(t10, live);
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = and_r(t10, t12);
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = [Z; 8];
		x6 = t14;
		x7 = i6aac2da58406e423(l, lid0, live, x4, x2);
		let mut t15 = live;
		loop {
			let t16 = cne_r(x7, t13);
			t15 = and_r(t15, t16);
			if !any(&t15) { break; }
			let t17 = ic00602af01e8232f(l, lid0, t15, x4, x7);
			let t18 = splat(26u32);
			let t19 = ceq_r(t17, t18);
			let t20 = and_r(t15, t19);
			{
				let t21 = ceq_r(x6, t14);
				let mut t22 = [Z; 8];
				let t23 = and_r(t20, t21);
				let t24 = bic_r(t20, t21);
				{
					t22 = bsl_r(t23, x7, t22);
				}
				{
					t22 = bsl_r(t24, x5, t22);
				}
				x5 = bsl_r(t20, t22, x5);
				let t25 = x6;
				x6 = sub_r(x6, t20);
			}
			let t26 = and_r(t15, live);
			x7 = id115269095b89136(l, lid0, t26, x4, x2, x7);
		}
		let t27 = splat(1u32);
		let t28 = cne_r(x6, t27);
		let t29 = and_r(live, t28);
		if any(&t29) {
			let mut t30 = t29;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t31 = splat(5u32);
				res = bsl_r(t30, t31, res);
				live = bic_r(live, t30);
				t30 = and_r(t30, live);
				if any(&t30) {
					let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t30 = and_r(t30, t32);
				}
				if !any(&t30) { break; }
			}
		}
		if any(&live) {
			let t33 = ibf4b9647280c1141(l, lid0, live, x4, x5, 29u32);
			let t34 = cne_r(t33, t13);
			let t35 = and_r(live, t34);
			if any(&t35) {
				let mut t36 = t35;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t36, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t37 = splat(6u32);
					res = bsl_r(t36, t37, res);
					live = bic_r(live, t36);
					t36 = and_r(t36, live);
					if any(&t36) {
						let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t36 = and_r(t36, t38);
					}
					if !any(&t36) { break; }
				}
			}
			if any(&live) {
				let t39 = ibf4b9647280c1141(l, lid0, live, x4, x2, 28u32);
				let t40 = cne_r(t39, t13);
				let t41 = and_r(live, t40);
				if any(&t41) {
					let mut t42 = t41;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t42, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t43 = splat(7u32);
						res = bsl_r(t42, t43, res);
						live = bic_r(live, t42);
						t42 = and_r(t42, live);
						if any(&t42) {
							let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t42 = and_r(t42, t44);
						}
						if !any(&t42) { break; }
					}
				}
				if any(&live) {
					let mut t45 = live;
					loop {
						x9 = ic7527255a05b3484(l, lid0, t45, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t46 = cne_r(x9, t13);
						let t47 = and_r(t45, t46);
						{
							res = bsl_r(t47, x9, res);
							live = bic_r(live, t47);
						}
						t45 = and_r(t45, live);
						if any(&t45) {
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t45 = and_r(t45, t48);
						}
						if !any(&t45) { break; }
					}
					if any(&live) {
						loop {
							let t49 = words8(live);
							for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t50 = ix_on(live, t0);
							let t51 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t50, 200);
							let t52 = iota(0u32);
							let t53 = words8(t52);
							stj_u64(live, t51, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t53[j] as usize * 24));
							let t54 = cat_w(lo(x2), [Z; 8]);
							let t55 = words8(t52);
							stj_u64(live, t54, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t55[j] as usize * 24));
							let t56 = words8(t52);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t56[j] as usize * 24));
							let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t52[r], vdupq_n_u32(24)));
							let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t52[r], vdupq_n_u32(24)));
							let t59 = cat_w(lo(t57), lo(t58));
							let t60 = add64(splat64((x10.as_mut_ptr() as *const u8) as usize as u64), t59);
							let t61 = cat_w(lo(t60), hi(t60));
							i240b7065c10228f7(l, lid0, live, x1b, x1i, 0u32, t61);
							if !(0i32 != 0) { break; }
						}
						x11 = ibf4b9647280c1141(l, lid0, live, x4, x5, 30u32);
						let t62 = cne_r(x11, t13);
						let t63 = and_r(live, t62);
						if any(&t63) {
							let mut t64 = t63;
							loop {
								let t65 = splat64(((-1i32) as i64) as u64);
								x12 = i07e11dd88f2dcd56(l, lid0, t64, x0b, x0i, x1b, x1i, x2, t65, x11, &mut (*x3));
								let t66 = cne_r(x12, t13);
								let t67 = and_r(t64, t66);
								{
									res = bsl_r(t67, x12, res);
									live = bic_r(live, t67);
								}
								t64 = and_r(t64, live);
								if any(&t64) {
									let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t64 = and_r(t64, t68);
								}
								if !any(&t64) { break; }
							}
						}
						if any(&live) {
							x13 = ibf4b9647280c1141(l, lid0, live, x4, x2, 27u32);
							let t69 = ceq_r(x13, t13);
							let t70 = and_r(live, t69);
							{
								res = bsl_r(t70, t13, res);
								live = bic_r(live, t70);
							}
							if any(&live) {
								let t71 = i5a83a96efe612c39(l, lid0, live, x4, x13);
								let t72 = splat(23u32);
								let t73 = cne_r(t71, t72);
								let t74 = and_r(live, t73);
								if any(&t74) {
									let mut t75 = t74;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t75, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t76 = splat(8u32);
										res = bsl_r(t75, t76, res);
										live = bic_r(live, t75);
										t75 = and_r(t75, live);
										if any(&t75) {
											let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t75 = and_r(t75, t77);
										}
										if !any(&t75) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = i6aac2da58406e423(l, lid0, live, x4, x13);
									let mut t78 = live;
									loop {
										let t79 = cne_r(x15, t13);
										t78 = and_r(t78, t79);
										if !any(&t78) { break; }
										let mut t80 = [Z; 8];
										let t81 = i9983c5fbfd1f1898(l, lid0, t78, x4, x15);
										let t82 = mvn_r(t81);
										let t83 = and_r(t78, t82);
										if any(&t83) {
											t80 = orr_r(t80, t83);
										}
										let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t78[r], live[r]), t80[r]));
										if any(&t84) {
											x16 = i5a83a96efe612c39(l, lid0, t84, x4, x15);
											let t85 = splat(25u32);
											let t86 = ceq_r(x16, t85);
											let t87 = and_r(t84, t86);
											if any(&t87) {
												let mut t88 = t87;
												loop {
													let t89 = ix_on(t88, t0);
													let t90 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t89, 200);
													x17 = iafcba6ee3104507b(l, lid0, t88, x0b, x0i, x1b, x1i, x2, x14, t90, x15, &mut (*x3));
													let t91 = cne_r(x17, t13);
													let t92 = and_r(t88, t91);
													{
														res = bsl_r(t92, x17, res);
														live = bic_r(live, t92);
													}
													t88 = and_r(t88, live);
													if any(&t88) {
														let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t88 = and_r(t88, t93);
													}
													if !any(&t88) { break; }
												}
											}
											let t94 = bic_r(t84, t86);
											if any(&t94) {
												let t95 = splat(26u32);
												let t96 = ceq_r(x16, t95);
												let t97 = and_r(t94, t96);
												if any(&t97) {
													x18 = ibf4b9647280c1141(l, lid0, t97, x4, x15, 33u32);
													let t98 = ceq_r(x18, t13);
													let t99 = and_r(t97, t98);
													if any(&t99) {
														let mut t100 = t99;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t100, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t101 = splat(9u32);
															res = bsl_r(t100, t101, res);
															live = bic_r(live, t100);
															t100 = and_r(t100, live);
															if any(&t100) {
																let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t100 = and_r(t100, t102);
															}
															if !any(&t100) { break; }
														}
													}
													let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t97[r], live[r]), t80[r]));
													if any(&t103) {
														let t104 = i5a83a96efe612c39(l, lid0, t103, x4, x18);
														let t105 = cne_r(t104, t85);
														let t106 = and_r(t103, t105);
														if any(&t106) {
															let mut t107 = t106;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t107, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t108 = splat(10u32);
																res = bsl_r(t107, t108, res);
																live = bic_r(live, t107);
																t107 = and_r(t107, live);
																if any(&t107) {
																	let t109 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t107 = and_r(t107, t109);
																}
																if !any(&t107) { break; }
															}
														}
														let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t103[r], live[r]), t80[r]));
														if any(&t110) {
															let mut t111 = t110;
															loop {
																let t112 = ix_on(t111, t0);
																let t113 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t112, 200);
																x19 = iafcba6ee3104507b(l, lid0, t111, x0b, x0i, x1b, x1i, x2, x14, t113, x18, &mut (*x3));
																let t114 = cne_r(x19, t13);
																let t115 = and_r(t111, t114);
																{
																	res = bsl_r(t115, x19, res);
																	live = bic_r(live, t115);
																}
																t111 = and_r(t111, live);
																if any(&t111) {
																	let t116 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t111 = and_r(t111, t116);
																}
																if !any(&t111) { break; }
															}
														}
													}
												}
												let t117 = bic_r(t94, t96);
												if any(&t117) {
													let t118 = splat(27u32);
													let t119 = ceq_r(x16, t118);
													let t120 = and_r(t117, t119);
													if any(&t120) {
														x20 = ibf4b9647280c1141(l, lid0, t120, x4, x15, 35u32);
														let t121 = ceq_r(x20, t13);
														let t122 = and_r(t120, t121);
														if any(&t122) {
															let mut t123 = t122;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t123, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t124 = splat(11u32);
																res = bsl_r(t123, t124, res);
																live = bic_r(live, t123);
																t123 = and_r(t123, live);
																if any(&t123) {
																	let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t123 = and_r(t123, t125);
																}
																if !any(&t123) { break; }
															}
														}
														let t126: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t120[r], live[r]), t80[r]));
														if any(&t126) {
															loop {
																let t127 = words8(t126);
																for j in 0..32 { if t127[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t128 = ix_on(t126, t0);
																let t129 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t128, 200);
																let t130 = iota(0u32);
																let t131 = words8(t130);
																stj_u64(t126, t129, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t131[j] as usize * 48));
																let t132 = cat_w(lo(x2), [Z; 8]);
																let t133 = words8(t130);
																stj_u64(t126, t132, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t133[j] as usize * 48));
																let t134 = words8(t130);
																stj_u64(t126, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t134[j] as usize * 48));
																let t135 = splat64(((-1i32) as i64) as u64);
																let t136 = words8(t130);
																stj_u64(t126, t135, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t136[j] as usize * 48));
																let t137 = ix_on(t126, t0);
																let t138 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t137, 200);
																let t139 = words8(t130);
																stj_u64(t126, t138, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t139[j] as usize * 48));
																let t140 = i91ae04d7c2069ed5(l, lid0, t126, x0b, x0i, x20);
																let t141 = words8(t130);
																stj_u64(t126, t140, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t141[j] as usize * 48));
																let t142: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t130[r], vdupq_n_u32(48)));
																let t143: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t130[r], vdupq_n_u32(48)));
																let t144 = cat_w(lo(t142), lo(t143));
																let t145 = add64(splat64((x21.as_mut_ptr() as *const u8) as usize as u64), t144);
																let t146 = cat_w(lo(t145), hi(t145));
																i240b7065c10228f7(l, lid0, t126, x1b, x1i, 1u32, t146);
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t147 = t126;
															loop {
																let t148 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t147 = and_r(t147, t148);
																if !any(&t147) { break; }
																let t149: u32;
																if ((x22) == (0u32)) {
																	t149 = 34u32;
																} else {
																	t149 = 36u32;
																}
																x23 = ibf4b9647280c1141(l, lid0, t147, x4, x15, t149);
																let t150 = ceq_r(x23, t13);
																let t151 = and_r(t147, t150);
																if any(&t151) {
																	let mut t152 = t151;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t152, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t153 = splat(12u32);
																		res = bsl_r(t152, t153, res);
																		live = bic_r(live, t152);
																		t152 = and_r(t152, live);
																		if any(&t152) {
																			let t154 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t152 = and_r(t152, t154);
																		}
																		if !any(&t152) { break; }
																	}
																}
																let t155 = and_r(t147, live);
																if any(&t155) {
																	loop {
																		let t156 = words8(t155);
																		for j in 0..32 { if t156[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t157 = ix_on(t155, t0);
																		let t158 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t157, 200);
																		let t159 = iota(0u32);
																		let t160 = words8(t159);
																		stj_u64(t155, t158, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t160[j] as usize * 48));
																		let t161 = cat_w(lo(x2), [Z; 8]);
																		let t162 = words8(t159);
																		stj_u64(t155, t161, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t162[j] as usize * 48));
																		let t163 = words8(t159);
																		stj_u64(t155, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t163[j] as usize * 48));
																		let t164 = splat64(((-1i32) as i64) as u64);
																		let t165 = words8(t159);
																		stj_u64(t155, t164, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t165[j] as usize * 48));
																		let t166 = splat64((x22 as i64) as u64);
																		let t167 = words8(t159);
																		stj_u64(t155, t166, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t167[j] as usize * 48));
																		let t168 = cat_w(lo(x23), [Z; 8]);
																		let t169 = words8(t159);
																		stj_u64(t155, t168, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t169[j] as usize * 48));
																		let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t159[r], vdupq_n_u32(48)));
																		let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t159[r], vdupq_n_u32(48)));
																		let t172 = cat_w(lo(t170), lo(t171));
																		let t173 = add64(splat64((x24.as_mut_ptr() as *const u8) as usize as u64), t172);
																		let t174 = cat_w(lo(t173), hi(t173));
																		i240b7065c10228f7(l, lid0, t155, x1b, x1i, 2u32, t174);
																		if !(0i32 != 0) { break; }
																	}
																	let mut t175 = t155;
																	loop {
																		x25 = i95936137c3ffc7b7(l, lid0, t175, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		let t176 = cne_r(x25, t13);
																		let t177 = and_r(t175, t176);
																		{
																			res = bsl_r(t177, x25, res);
																			live = bic_r(live, t177);
																		}
																		t175 = and_r(t175, live);
																		if any(&t175) {
																			let t178 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t175 = and_r(t175, t178);
																		}
																		if !any(&t175) { break; }
																	}
																}
																let t179 = and_r(t147, live);
																let t180 = x22;
																x22 = x22.wrapping_add(1u32);
																t147 = and_r(t147, live);
															}
														}
													}
													let t181 = bic_r(t117, t119);
													if any(&t181) {
														let mut t182 = t181;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t182, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t183 = splat(13u32);
															res = bsl_r(t182, t183, res);
															live = bic_r(live, t182);
															t182 = and_r(t182, live);
															if any(&t182) {
																let t184 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t182 = and_r(t182, t184);
															}
															if !any(&t182) { break; }
														}
													}
												}
											}
											let t185: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t80[r]));
											if any(&t185) {
												let t186 = add64(x14, splat64(1i64 as u64));
												let t187 = x14;
												x14 = bsl_w(t185, t186, x14);
											}
										}
										let t188 = and_r(t78, live);
										let t189 = id115269095b89136(l, lid0, t188, x4, x13, x15);
										x15 = bsl_r(t188, t189, x15);
										t78 = and_r(t78, live);
									}
									if any(&live) {
										res = bsl_r(live, t13, res);
										live = bic_r(live, live);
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

/// `text_unicode`.
pub(super) unsafe fn idba5785277853834(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !any(&t15) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47 = i46b576eda9621f87(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 32);
		x6 = i44c78a2b52efb36c(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 32);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 32);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 32);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 32);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 32);
				x7 = i46b576eda9621f87(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 32);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i44c78a2b52efb36c(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i44c78a2b52efb36c(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = ib44fb10c6030d74e(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `ukl_min`.
pub(super) unsafe fn idbca84e620c455c9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `ukl_atomic_add_at`.
#[inline]
pub(super) unsafe fn idbe370f3b6c5d225(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ifce3895c75a55599(l, lid0, live, x0, x1);
	let t1 = splat(x2);
	res = i4d5a6c6a683752ed(l, lid0, live, t0, t1);
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn idce874f47629a28d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i46b7728c362f5ae5(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `atom_is`.
pub(super) unsafe fn ide66d25e81e85d28(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x3, mut x4, mut x5] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ic47ea85c887326d9(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = [Z; 16];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = sub64(x1, splat64(1u64));
		let t6: [uint32x4_t; 16];
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[32 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i7e7903407f1c4641(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = ib85fb53811211d6f(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = ib85fb53811211d6f(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = ie96371191be9633e(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = [Z; 8];
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = and_r(t18, t20);
		t15 = and_r(t15, t21);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = and_r(t22, t24);
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = add64(x3, x4);
			let t30 = add64(t28, t29);
			let t31 = lda_u8(t30, t22);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32))));
			let t33 = splat(255u32);
			let t34 = and_r(t32, t33);
			let t35 = cne_r(t31, t34);
			let t36 = orr_r(t25, t35);
			let t37 = and_r(t22, t36);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t22, live);
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = add64(x4, splat64(1u64));
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = and_r(t22, live);
		}
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t43 = [Z; 8];
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = and_r(t44, t45);
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_unicode`.
pub(super) unsafe fn ide90d29e6158533c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 56);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 56);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !any(&t15) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 56);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 56);
		let t47 = i46b576eda9621f87(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 56);
		x6 = i44c78a2b52efb36c(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 56);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 56);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 56);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 56);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 56);
				x7 = i46b576eda9621f87(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 56);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i44c78a2b52efb36c(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i44c78a2b52efb36c(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = ib44fb10c6030d74e(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `cache_grows`.
pub(super) unsafe fn idf8dd012b0d6444e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(368u64));
	let t1 = lda_u64(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = splat(1u32);
	let t4 = add_r(t2, t3);
	let t5 = splat(2u32);
	let t6 = mul_r(t5, t4);
	let t7 = ie69b0dc669609778(l, lid0, live, x0);
	res = cgt_r(t6, t7);
	return res;
}

/// `sk_page_remove`.
pub(super) unsafe fn idfcf6041fcaa1320(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i064ff276ff871e32(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		return;
	}
	let t3 = add64(x0, splat64(2384u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), [Z; 8]);
	let t9 = lt64(x2, x4);
	let mut t10 = [Z; 16];
	let t11 = and_r(live, t9);
	let t12 = bic_r(live, t9);
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = eq64(x2, splat64(0u64));
	let t14 = and_r(t13, live);
	if any(&t14) {
		return;
	}
	let t15 = add64(x0, splat64(40u64));
	let t16 = lda_u64(t15, live);
	let t17 = mul64(splat64(2u64), x4);
	let t18 = mul64(t17, x2);
	let t19 = mul64(x2, x2);
	let t20 = sub64(t18, t19);
	let t21 = sub64(t16, t20);
	sta_u64(t15, live, t21);
	let t22 = add64(x0, splat64(2384u64));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t25 = cat_w(t23, t24);
	let t26 = add64(t22, t25);
	let t27 = lda_u32(t26, live);
	let t28: [uint32x4_t; 8] = lo(x2);
	let t29 = sub_r(t27, t28);
	sta_u32(t26, live, t29);
	let t30 = add64(x0, splat64(2384u64));
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t33 = cat_w(t31, t32);
	let t34 = add64(t30, t33);
	let t35 = lda_u32(t34, live);
	let t36 = [Z; 8];
	let t37 = ceq_r(t35, t36);
	let t38 = and_r(t37, live);
	if any(&t38) {
		let t39 = add64(x0, splat64(32u64));
		let t40 = lda_u64(t39, live);
		let t41 = t40;
		let t42 = sub64(t40, splat64(1u64));
		sta_u64(t39, live, t42);
	}
}

/// `order_passes_inner`.
pub(super) unsafe fn ie0a8238c774dfdc1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i5890ccb7c6fb5a2c(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t15, 128);
		let t17 = i24fca516fd738b9c(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t18 = i3ed325de99a287d9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		i3f6f26e4a6c71144(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11, t16, x11, t17, t18, t20, x9);
	}
}

/// `layer_part_of`.
pub(super) unsafe fn ie15073ab74d9b474(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = i0d8f27951cfc1642(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ukl_tg_sum`.
pub(super) unsafe fn ie19aa9177d8b4751(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = ia19e86258948b264(l, lid0, live, x0);
		return res;
	}
	x7 = ia19e86258948b264(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	if0b0801aa195c8a5(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words8(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(32u32);
				}
				let mut t8 = words8(x8);
				t8[j] = x8_j as u32;
				x8 = regs8(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = and_r(t4, t11);
		if !any(&t4) { break; }
		let mut t12: [uint32x4_t; 8];
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = [vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4)), vld1q_u32(t13.add(8)), vld1q_u32(t13.add(12)), vld1q_u32(t13.add(16)), vld1q_u32(t13.add(20)), vld1q_u32(t13.add(24)), vld1q_u32(t13.add(28))];
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = [Z; 8];
			let t17 = words8(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = add_r(x8, t12);
		x8 = bsl_r(t4, t18, x8);
		let t19 = and_r(t4, live);
		x9 = x9.wrapping_add(32u32);
	}
	x10 = ia19e86258948b264(l, lid0, live, x8);
	if0b0801aa195c8a5(l, lid0, live);
	res = x10;
	return res;
}

/// `kept_of`.
pub(super) unsafe fn ie1e80e2d4babb3bc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: *const u8, x7: [uint32x4_t; 8], x8: [uint32x4_t; 16], x9: [uint32x4_t; 8], x10: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i2aa68c041d34e609(l, lid0, live, arg0, a0, x2, x4);
	x12 = [Z; 8];
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i5f21ac5516a41319(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = and_r(t7, t9);
		if !any(&t7) { break; }
		let mut t10 = [Z; 8];
		let t11 = ia97fc08ff9cf3070(l, lid0, t7, arg0, x1, x13);
		let t12 = mvn_r(t11);
		let t13 = and_r(t7, t12);
		if any(&t13) {
			t10 = orr_r(t10, t13);
		}
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r]));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = add_r(x7, x12);
					let t16 = splat64(arg0 as usize as u64);
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i1e74a478dc854853(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(x6 as usize as u64);
					i43f870b59a4c793c(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = add_r(x7, x12);
				let t23 = splat64(x6 as usize as u64);
				i9cf9a95a46b6e22b(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = and_r(t24, t26);
			let t28 = and_r(t14, t27);
			{
				let t29 = add_r(x9, x12);
				i05a361ffd1de3e45(l, lid0, t28, x8, t29, x4);
			}
			let t30 = x12;
			x12 = sub_r(x12, t14);
		}
		let t31 = and_r(t7, live);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t34);
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = i5f21ac5516a41319(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `order_passes_items_n`.
pub(super) unsafe fn ie220999b638a3a8b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_112, mut x6_120] = [[Z; 8]; 3];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i918684c39de6c31a(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = ix_on(live, t1);
	let t5 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t4, 128);
	x6_120 = tst_r(t5, t5);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id3009ad437822de7(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, x6_120);
	let t11 = bic_r(live, x6_120);
	{
		let t12 = [Z; 8];
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let t13: [uint32x4_t; 8];
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let t15 = words16(x7);
			let t16 = words8(x6_112);
			let t17 = words8(x6_92);
			let mut t18 = [0u32; 32];
			let mut t19 = t14;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = splat64((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = splat(t16[j]);
				let t22 = splat(t17[j]);
				let t23 = i586c31f8b5cdc305(l, lid0, splat(u32::MAX), t20, t21, t22);
				t18[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t13 = regs8(t18);
		} else {
			t13 = i586c31f8b5cdc305(l, lid0, t11, x7, x6_112, x6_92);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `clif_rows_at`.
pub(super) unsafe fn ie26f2a456880baa1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [[Z; 8]; 2];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = [Z; 8];
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t0 = add64(x4, splat64(8u64));
	let t1 = add64(x0, t0);
	x7 = lda_u32(t1, live);
	let t2 = splat(x6);
	x8 = if956984fe6f766a4(l, lid0, live, x0, x4, t2);
	x9 = i2ff0ce83733b14a3(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `part_of`.
pub(super) unsafe fn ie2bc5e7f57c4cffb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(4u64));
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = mul_r(t15, x2);
		let t17 = add_r(t14, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(t12, cat_w(t18, [Z; 8]));
		let t20 = lda_u32(t19, t8);
		let t21 = i8b71e643293adeae(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn ie32a17c0cf5855fb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = [Z; 8];
	let t4 = ceq_r(t2, t3);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r]));
	let t6 = and_r(live, t5);
	{
		let t7 = add64(x0, x1);
		sta_u64(t7, t6, x2);
	}
	let t8 = bic_r(live, t5);
	{
		i1d9c2e922cd5a70c(l, lid0, t8, x0, x1, x2, 64u32);
	}
}

