//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `semi_flipped`.
pub(super) unsafe fn ibdf613a692fd58f2(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<8>, x5: &mut R<16>) -> R<8> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x6);
	let t4 = n32(live, 0);
	let t5 = if any_n(&t4) { i657c78f6584def85(l, lid0, t4, n64(t2, 0), n32(t3, 0), n32(x4, 0)) } else { Z2 };
	let t6 = n32(live, 1);
	let t7 = if any_n(&t6) { i657c78f6584def85(l, lid0.wrapping_add(8u32), t6, n64(t2, 1), n32(t3, 1), n32(x4, 1)) } else { Z2 };
	let t8 = n32(live, 2);
	let t9 = if any_n(&t8) { i657c78f6584def85(l, lid0.wrapping_add(16u32), t8, n64(t2, 2), n32(t3, 2), n32(x4, 2)) } else { Z2 };
	let t10 = n32(live, 3);
	let t11 = if any_n(&t10) { i657c78f6584def85(l, lid0.wrapping_add(24u32), t10, n64(t2, 3), n32(t3, 3), n32(x4, 3)) } else { Z2 };
	let t12 = j32([t5, t7, t9, t11]);
	let t13 = !t12;
	let t14 = live & !t13;
	let mut t15: R<8> = t13;
	if any(&t14) {
		let t16 = splat64(arg0 as usize as u64);
		let t17 = splat(x7);
		let t18 = n32(t14, 0);
		let t19 = if any_n(&t18) { i657c78f6584def85(l, lid0, t18, n64(t16, 0), n32(t17, 0), n32(x4, 0)) } else { Z2 };
		let t20 = n32(t14, 1);
		let t21 = if any_n(&t20) { i657c78f6584def85(l, lid0.wrapping_add(8u32), t20, n64(t16, 1), n32(t17, 1), n32(x4, 1)) } else { Z2 };
		let t22 = n32(t14, 2);
		let t23 = if any_n(&t22) { i657c78f6584def85(l, lid0.wrapping_add(16u32), t22, n64(t16, 2), n32(t17, 2), n32(x4, 2)) } else { Z2 };
		let t24 = n32(t14, 3);
		let t25 = if any_n(&t24) { i657c78f6584def85(l, lid0.wrapping_add(24u32), t24, n64(t16, 3), n32(t17, 3), n32(x4, 3)) } else { Z2 };
		let t26 = j32([t19, t21, t23, t25]);
		t15 = bsl_r(t14, t26, t15);
	}
	let t27 = live & t15;
	{
		let t28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t27, t28, res);
		live = live & !t27;
	}
	if any(&live) {
		let t29 = splat64(arg0 as usize as u64);
		let t30 = splat(x6);
		let t31 = splat(x2);
		let t32 = n32(live, 0);
		let t33 = if any_n(&t32) { if0e0c479d421a846(l, lid0, t32, n64(t29, 0), n32(t30, 0), n32(x4, 0), n32(t31, 0)) } else { Z4 };
		let t34 = n32(live, 1);
		let t35 = if any_n(&t34) { if0e0c479d421a846(l, lid0.wrapping_add(8u32), t34, n64(t29, 1), n32(t30, 1), n32(x4, 1), n32(t31, 1)) } else { Z4 };
		let t36 = n32(live, 2);
		let t37 = if any_n(&t36) { if0e0c479d421a846(l, lid0.wrapping_add(16u32), t36, n64(t29, 2), n32(t30, 2), n32(x4, 2), n32(t31, 2)) } else { Z4 };
		let t38 = n32(live, 3);
		let t39 = if any_n(&t38) { if0e0c479d421a846(l, lid0.wrapping_add(24u32), t38, n64(t29, 3), n32(t30, 3), n32(x4, 3), n32(t31, 3)) } else { Z4 };
		let t40 = j64([t33, t35, t37, t39]);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<16>; 1]))[0] = bsl_w(live, t40, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<16>; 1]))[0]);
		let t41 = (*(core::ptr::addr_of_mut!(*x5) as *mut [R<16>; 1]))[0];
		let t42 = n32(live, 0);
		let t43 = if any_n(&t42) { i7f36748dfdf393d9(l, lid0, t42, arg0, x7, x2, n64(t41, 0)) } else { Z2 };
		let t44 = n32(live, 1);
		let t45 = if any_n(&t44) { i7f36748dfdf393d9(l, lid0.wrapping_add(8u32), t44, arg0, x7, x2, n64(t41, 1)) } else { Z2 };
		let t46 = n32(live, 2);
		let t47 = if any_n(&t46) { i7f36748dfdf393d9(l, lid0.wrapping_add(16u32), t46, arg0, x7, x2, n64(t41, 2)) } else { Z2 };
		let t48 = n32(live, 3);
		let t49 = if any_n(&t48) { i7f36748dfdf393d9(l, lid0.wrapping_add(24u32), t48, arg0, x7, x2, n64(t41, 3)) } else { Z2 };
		let t50 = j32([t43, t45, t47, t49]);
		let t51 = !t50;
		let t52 = live & t51;
		let mut t53: R<8> = t51;
		if any(&t52) {
			let t54 = (*(core::ptr::addr_of_mut!(*x5) as *mut [R<16>; 1]))[0];
			let t55 = n32(t52, 0);
			let t56 = if any_n(&t55) { i736cf565ddd64d34(l, lid0, t55, arg0, x6, x2, n64(t54, 0)) } else { Z2 };
			let t57 = n32(t52, 1);
			let t58 = if any_n(&t57) { i736cf565ddd64d34(l, lid0.wrapping_add(8u32), t57, arg0, x6, x2, n64(t54, 1)) } else { Z2 };
			let t59 = n32(t52, 2);
			let t60 = if any_n(&t59) { i736cf565ddd64d34(l, lid0.wrapping_add(16u32), t59, arg0, x6, x2, n64(t54, 2)) } else { Z2 };
			let t61 = n32(t52, 3);
			let t62 = if any_n(&t61) { i736cf565ddd64d34(l, lid0.wrapping_add(24u32), t61, arg0, x6, x2, n64(t54, 3)) } else { Z2 };
			let t63 = j32([t56, t58, t60, t62]);
			let t64 = ceq_r(t63, x4);
			t53 = bsl_r(t52, t64, t53);
		}
		res = bsl_r(live, t53, res);
		live = live & !live;
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn ibe07b04a4b602632(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>) -> R<8> {
	let mut x10 = Z8;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z16; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i5dd8f9e2a914685b(l, lid0, live, x0b, x0i, 48u32);
	x6 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = splat64(8u64) * x8;
		let t7 = x6 + t6;
		let t8 = t5 + t7;
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = t1 & t9;
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		if any(&t12) {
			let t13: R<8> = lo(x9);
			let t14 = splat(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64(18446744069414584320u64);
			let t16 = eq64(t15, x7);
			let t17: R<8> = lo(x10);
			let t18 = ge64(cat_w(t17, Z8), x3);
			let t19 = t16 & t18;
			let t20: R<8> = lo(x10);
			let t21 = lt64(cat_w(t20, Z8), x4);
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<8> = t22;
			if any(&t23) {
				let t25: R<8> = lo(x10);
				let t26 = cat_w(t25, Z8) - x3;
				let t27 = i0e4b55d812e892bc(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = t12 & t24;
			{
				res = bsl_r(t28, x10, res);
				live = live & !t28;
			}
		}
		let t29 = t1 & live;
		let t30 = x8 + splat64(1u64);
		x8 = t30 & x5;
		t1 = t1 & live;
	}
	res
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ibe7cd9bdc936780a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = iafa0e7272e655374(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z8;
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

/// `ukl_tg_barrier_device`.
#[inline]
pub(super) unsafe fn ibee3cd598e607d4b(l: &Launch, lid0: u32, k: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `atom_hash`.
pub(super) unsafe fn ibf23fc32de7e719f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x1 = splat64_n(2611923443488327891u64);
	let t0 = splat64_n(0u64);
	x2 = t0;
	x3 = splat_n(a0);
	let t1 = Z2;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = i004f2ce6f62efcdd(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat_n(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t2 = t2 & t7;
		if !any_n(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat_n(x7);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any_n(&t8) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat_n(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t15 = splat_n(8u32);
			let t16 = t15 * t14;
			let t17: R<2> = lo_n(t13);
			let t18: R<2> = lo_n(t16);
			let t19 = shlv64_n(cat_w_n(t17, Z2), t18);
			let t20 = x2 | t19;
			x2 = bsl_w_n(t8, t20, x2);
			let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t22 = splat_n(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = t8 & t23;
			{
				let t25 = iad9102e4d6355f23(l, lid0, t24, x1, x2);
				x1 = bsl_w_n(t24, t25, x1);
				x2 = bsl_w_n(t24, t0, x2);
			}
			let t26 = t8 & live;
			let t27 = x7;
			x7 = x7.wrapping_add(1u32);
			let t28 = x6;
			x6 = x6 - t26;
		}
	}
	let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t30 = cne_r(t29, t1);
	let t31 = live & t30;
	{
		let t32 = iad9102e4d6355f23(l, lid0, t31, x1, x2);
		x1 = bsl_w_n(t31, t32, x1);
	}
	let t33 = cat_w_n(lo_n(x6), Z2);
	res = iad9102e4d6355f23(l, lid0, live, x1, t33);
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn ic0778d64833c1562(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(332u64);
	let t1 = addrs_w_n(t0, live);
	x2 = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	let t2 = x0 + splat64_n(336u64);
	x3 = ic0e042378bb01f69(l, lid0, live, t2, x1);
	let t3 = x3 + x1;
	let t4 = cgt_r(t3, x2);
	let t5 = live & t4;
	if any_n(&t5) {
		let t6 = x0 + splat64_n(340u64);
		let t7 = x3 + x1;
		let t8 = cgt_r(x3, x2);
		let mut t9 = Z2;
		let t10 = t5 & t8;
		let t11 = t5 & !t8;
		{
			t9 = bsl_r(t10, x3, t9);
		}
		{
			t9 = bsl_r(t11, x2, t9);
		}
		let t12 = t7 - t9;
		let t13 = ic0e042378bb01f69(l, lid0, t5, t6, t12);
		let t14 = splat_n(4294967295u32);
		res = bsl_r(t5, t14, res);
		live = live & !t5;
	}
	if any_n(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `ukl_atomic_add`.
pub(super) unsafe fn ic0e042378bb01f69(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4))]);
	return res;
}

/// `one_chunk`.
pub(super) unsafe fn ic129d84c0ab7bd9b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0 = splat_n(1u32);
		let t1 = cgt_r(x0, t0);
		let mut t2 = Z2;
		let t3 = live & t1;
		let t4 = live & !t1;
		{
			t2 = bsl_r(t3, x0, t2);
		}
		{
			t2 = bsl_r(t4, t0, t2);
		}
		let t5 = splat_n(1u32.wrapping_shl(x1 as u32));
		let t6 = clt_r(t5, t2);
		let t7 = t6 & live;
		if !any_n(&t7) { break; }
		let t8 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t9: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t9 = x1.wrapping_add(2u32);
	} else {
		t9 = 4u32;
	}
	res = t9;
	return res;
}

/// `merge_passes_again_inner`.
pub(super) unsafe fn ic12b2c41945ffffb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x10 = i0ce59cbd39efebcb(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
								let t28 = if92cded19cb8c3f2(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = if92cded19cb8c3f2(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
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

/// `merge_place_items_n`.
pub(super) unsafe fn ic206532513ab0535(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i3a9ca5f6474f16e3(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `rel_open`.
pub(super) unsafe fn ic2abca77775f15fe(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>, x5: bool) -> R<2> {
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x13] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = Z2;
	let t1 = x3 + t0;
	let t2: R<2> = lo_n(t1);
	let t3 = x0 + cat_w_n(t2, Z2);
	let t4 = addrs_w_n(t3, live);
	x6 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t5 = splat_n(1u32);
	let t6 = cgt_r(x6, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		t7 = bsl_r(t8, x6, t7);
	}
	{
		t7 = bsl_r(t9, t5, t7);
	}
	x7 = t7;
	let t10 = splat_n(16u32);
	let t11 = cgt_r(x4, t10);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		t12 = bsl_r(t13, x4, t12);
	}
	{
		t12 = bsl_r(t14, t10, t12);
	}
	x8 = t12;
	let t15 = t10 * x7;
	let t16 = splat_n(8u32);
	x9 = ice3c2905909b07c4(l, lid0, live, arg5, x2, t15, t16);
	let t17 = splat_n(120u32);
	let t18 = t17 * x8;
	x10 = ice3c2905909b07c4(l, lid0, live, arg5, x2, t18, t16);
	let t19 = splat_n(4294967295u32);
	let t20 = ceq_r(x9, t19);
	let t21 = ceq_r(x10, t19);
	let t22 = t20 | t21;
	let t23 = live & t22;
	{
		let t24 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t23, t24, res);
		live = live & !t23;
	}
	if any_n(&live) {
		x11 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat_n(x11);
			let t27 = clt_r(t26, x6);
			t25 = t25 & t27;
			if !any_n(&t25) { break; }
			let t28 = splat_n(16u32.wrapping_mul(x11));
			let t29 = x9 + t28;
			let t30: R<2> = lo_n(t29);
			let t31 = x0 + cat_w_n(t30, Z2);
			let t32 = splat64_n(9223372036854775807i64 as u64);
			sta_u64_n(t31, t25, t32);
			let t33 = splat_n(16u32.wrapping_mul(x11));
			let t34 = x9 + t33;
			let t35 = t34 + t16;
			let t36: R<2> = lo_n(t35);
			let t37 = x0 + cat_w_n(t36, Z2);
			let t38 = splat64_n((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			sta_u64_n(t37, t25, t38);
			let t39 = t25 & live;
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			let t41 = t17 * x8;
			let t42 = splat_n(x12);
			let t43 = clt_r(t42, t41);
			let t44 = t43 & live;
			if !any_n(&t44) { break; }
			let t45 = splat_n(x12);
			let t46 = x10 + t45;
			let t47: R<2> = lo_n(t46);
			let t48 = x0 + cat_w_n(t47, Z2);
			let t49 = splat64_n(0u64);
			sta_u64_n(t48, live, t49);
			x12 = x12.wrapping_add(8u32);
		}
		let t50 = x3 + t17;
		i6501d1d3d2655951(l, lid0, live, x0, t50, x9, x6, 8u32);
		let t51 = splat_n(112u32);
		let t52 = x3 + t51;
		i6501d1d3d2655951(l, lid0, live, x0, t52, x10, x8, 8u32);
		if x5 {
			let t53 = t16 * x7;
			x13 = ice3c2905909b07c4(l, lid0, live, arg5, x2, t53, t16);
			let t54 = ceq_r(x13, t19);
			let t55 = live & t54;
			{
				let t56 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t55, t56, res);
				live = live & !t55;
			}
			if any_n(&live) {
				x14 = 0u32;
				let mut t57 = live;
				loop {
					let t58 = splat_n(x14);
					let t59 = clt_r(t58, x7);
					t57 = t57 & t59;
					if !any_n(&t57) { break; }
					let t60 = splat_n(8u32.wrapping_mul(x14));
					let t61 = x13 + t60;
					let t62: R<2> = lo_n(t61);
					let t63 = x0 + cat_w_n(t62, Z2);
					let t64 = splat64_n(0u64);
					sta_u64_n(t63, t57, t64);
					let t65 = t57 & live;
					let t66 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t67 = splat_n(216u32);
				let t68 = x3 + t67;
				let t69 = t16 * x6;
				i6501d1d3d2655951(l, lid0, live, x0, t68, x13, t69, 1u32);
			}
		}
		if any_n(&live) {
			let t70 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t70, res);
			live = live & !live;
		}
	}
	res
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn ic3c3d5bf3f123ba8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i670d1083a5f14bd0(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `merge_ranks_items_n`.
pub(super) unsafe fn ic42f13d8aca9f609(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = t17 + splat64(20u64);
		let t19 = lda_u32(t18, t14);
		let t20 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = iec923a33b47f9a1a(l, lid0, t14, t19, t20);
		let t22 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t26 = t24 * t25;
		let t27: R<8>;
		let t28 = bits(&t14);
		if t28.count_ones() <= 2 {
			let t29 = words8(t21);
			let t30 = words8(t26);
			let mut t31 = [0u32; 32];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = splat(t29[j]);
				let t34 = splat(t30[j]);
				let t35 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t33, t34);
				t31[j] = vgetq_lane_u32::<0>(t35[0]);
			}
			t27 = regs8(t31);
		} else {
			t27 = iec923a33b47f9a1a(l, lid0, t14, t21, t26);
		}
		t12 = bsl_r(t14, t27, t12);
	}
	res = t12;
	return res;
}

/// `layer_kills_n`.
pub(super) unsafe fn ic464e8e9a76a3c88(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 64);
	let t3 = i5c582d5f67deb08d(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 64);
	let t6 = if47e88e206054137(l, lid0, live, t5);
	res = t3 - t6;
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn ic48c7e3fafdc96e4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i15206524237ec63b(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z8;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i18264efa02b95c6b(l, lid0, t4, t5, t11);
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

/// `ord_of`.
pub(super) unsafe fn ic4934a6e03851c49(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 8] {
	let mut x5 = [[0u8; 128]; 8];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res: [[u8; 128]; 8] = [[0u8; 128]; 8];
	if !any_n(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64_n(arg0 as usize as u64);
	let t1 = splat_n((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = ifa34a76351e5b729(l, lid0, live, t0, t1);
	let t2 = addrs_w_n(x4, live);
	let t3 = splat64_n(arg0 as usize as u64);
	let t4 = splat_n((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = iaf29fa530fc3ee75(l, lid0, live, t3, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat_n(x3_8);
	let t8 = iota_n(0u32);
	let t9 = words2(t8);
	stj_u32_n(live, t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t10 = 0u32;
		}
		let t11 = splat_n(t10);
		let t12 = words2(t8);
		stj_u32_n(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat_n(x3_12);
	let t15 = words2(t8);
	stj_u32_n(live, t14, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = i255fc98e43811115(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
	let t17 = splat_n(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t20 = words2(t8);
	stj_u8_n(live, t19, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on_n(live, t8);
	let t22 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 128);
	let t23 = ix_on_n(live, t8);
	let t24 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t23, 128);
	let t25 = t22 - t24;
	let t26 = words2(t8);
	stj_u32_n(live, t25, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on_n(live, t8);
	let t28 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t27, 128);
	let t29 = splat_n(64u32);
	let t30 = t28 + t29;
	let t31 = splat_n(1u32);
	let t32 = t30 - t31;
	let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6))));
	let t34 = words2(t8);
	stj_u32_n(live, t33, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = x4 + splat64_n(352u64);
	let t36: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(352u64 as u64 as usize));
	let t37 = ldj_u64_n(|j| (t36[j] as *const u8) as *const u8);
	let t38: R<2> = lo_n(t37);
	let t39 = splat_n(384u32);
	let t40 = t39 + t38;
	let t41 = words2(t8);
	stj_u32_n(live, t40, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on_n(live, t8);
	let t43 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t42, 128);
	let t44 = splat_n(32u32);
	let t45 = t43 + t44;
	let t46 = words2(t8);
	stj_u32_n(live, t45, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on_n(live, t8);
	let t48 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t47, 128);
	let t49 = ix_on_n(live, t8);
	let t50 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t49, 128);
	let t51 = splat_n(4u32);
	let t52 = t51 * t50;
	let t53 = splat_n(7u32);
	let t54 = t52 + t53;
	let t55 = splat_n(!7u32);
	let t56 = t54 & t55;
	let t57 = t48 + t56;
	let t58 = words2(t8);
	stj_u32_n(live, t57, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on_n(live, t8);
	let t60 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t59, 128);
	let t61 = ix_on_n(live, t8);
	let t62 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t61, 128);
	let t63 = splat_n(8u32);
	let t64 = t63 * t62;
	let t65 = t60 + t64;
	let t66 = words2(t8);
	stj_u32_n(live, t65, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on_n(live, t8);
	let t68 = ld_u32_n((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t67, 128);
	let t69 = splat_n(16u32);
	let t70 = t68 + t69;
	let t71 = words2(t8);
	stj_u32_n(live, t70, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..8 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn ic4a71c728c8a0bee(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i520104b3bed38d0f(l, lid0, live, x0, x1, x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = i2a9c15b9e860e4ec(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = ifa9cf8877dd303da(l, lid0, live, x4);
	let t1 = splat_n(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64_n(x7, x6);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any_n(&t7) {
		let t9: R<4>;
		let t10 = bits_n(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words4(x1);
			let t13 = words2(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64_n((((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8) as usize as u64);
				let t17 = splat64_n((((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8) as usize as u64);
				let t18 = splat_n(t13[j]);
				let t19 = i9ef7f3f59158e0ea(l, lid0, splat_n(u32::MAX), t16, t17, x2.wrapping_add(1u32), t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[8 + j] = vgetq_lane_u32::<0>(t19[2]);
			}
			t9 = regs4(t14);
		} else {
			t9 = i9ef7f3f59158e0ea(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w_n(t7, t9, t6);
	}
	{
		t6 = bsl_w_n(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `k0_term`.
pub(super) unsafe fn ic51719a5c245ba23(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1b: *const u8, x1i: u32, x2: R<8>, x3: &mut R<8>) -> R<8> {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = Z8;
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = ifec192ab083c911d(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		loop {
			let t3 = words8(t2);
			for j in 0..32 { if t3[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t4 = iota(0u32);
			let t5 = words8(t4);
			stj_u64(t2, (*x0)[21], |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 24));
			let t6 = cat_w(lo(x2), Z8);
			let t7 = words8(t4);
			stj_u64(t2, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 24));
			let t8 = i2ad8ce84b6a27182(l, lid0, t2, &mut (*x0), x2);
			let t9 = words8(t4);
			stj_u64(t2, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t9[j] as usize * 24));
			let t10: R<8> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(24))));
			let t11: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(24))));
			let t12 = cat_w(lo(t10), lo(t11));
			let t13 = splat64((x6.as_mut_ptr() as *const u8) as usize as u64) + t12;
			let t14 = cat_w(lo(t13), hi(t13));
			let t15 = n32(t2, 0);
			if any_n(&t15) { iddf877c58dfc0a21(l, lid0, t15, x1b, x1i, 3u32, n64(t14, 0)); }
			let t16 = n32(t2, 1);
			if any_n(&t16) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t16, x1b, x1i.wrapping_add(8u32), 3u32, n64(t14, 1)); }
			let t17 = n32(t2, 2);
			if any_n(&t17) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t17, x1b, x1i.wrapping_add(16u32), 3u32, n64(t14, 2)); }
			let t18 = n32(t2, 3);
			if any_n(&t18) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t18, x1b, x1i.wrapping_add(24u32), 3u32, n64(t14, 3)); }
			if !(0i32 != 0) { break; }
		}
	}
	let t19 = live & !t1;
	if any(&t19) {
		let t20 = splat(46u32);
		let t21 = ceq_r(x4, t20);
		let t22 = t19 & t21;
		if any(&t22) {
			let t23 = id26fd233f99b83e9(l, lid0, t22, &mut (*x0), x2);
			let t24 = Z8;
			let t25 = ceq_r(t23, t24);
			let t26 = t22 & t25;
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t27, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
					res = bsl_r(t27, t24, res);
					live = live & !t27;
					t27 = t27 & live;
					if any(&t27) {
						let t28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t27 = t27 & t28;
					}
					if !any(&t27) { break; }
				}
			}
			let t29 = t22 & live;
			if any(&t29) {
				loop {
					let t30 = words8(t29);
					for j in 0..32 { if t30[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t31 = iota(0u32);
					let t32 = words8(t31);
					stj_u64(t29, (*x0)[21], |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t32[j] as usize * 24));
					let t33 = cat_w(lo(x2), Z8);
					let t34 = words8(t31);
					stj_u64(t29, t33, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 24));
					let t35 = id26fd233f99b83e9(l, lid0, t29, &mut (*x0), x2);
					let t36 = cat_w(lo(t35), Z8);
					let t37 = words8(t31);
					stj_u64(t29, t36, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t37[j] as usize * 24));
					let t38: R<8> = R(core::array::from_fn(|r| vmulq_u32(t31[r], vdupq_n_u32(24))));
					let t39: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t31[r], vdupq_n_u32(24))));
					let t40 = cat_w(lo(t38), lo(t39));
					let t41 = splat64((x7.as_mut_ptr() as *const u8) as usize as u64) + t40;
					let t42 = cat_w(lo(t41), hi(t41));
					let t43 = n32(t29, 0);
					if any_n(&t43) { iddf877c58dfc0a21(l, lid0, t43, x1b, x1i, 4u32, n64(t42, 0)); }
					let t44 = n32(t29, 1);
					if any_n(&t44) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t44, x1b, x1i.wrapping_add(8u32), 4u32, n64(t42, 1)); }
					let t45 = n32(t29, 2);
					if any_n(&t45) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t45, x1b, x1i.wrapping_add(16u32), 4u32, n64(t42, 2)); }
					let t46 = n32(t29, 3);
					if any_n(&t46) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t46, x1b, x1i.wrapping_add(24u32), 4u32, n64(t42, 3)); }
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t47 = t19 & !t21;
		if any(&t47) {
			let t48 = splat(44u32);
			let t49 = ceq_r(x4, t48);
			let t50 = t47 & t49;
			if any(&t50) {
				let t51 = ic594090ec885811f(l, lid0, t50, &mut (*x0), x2, &mut x5);
				let t52 = !t51;
				let t53 = t50 & t52;
				if any(&t53) {
					let mut t54 = t53;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t54, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t55 = splat(1u32);
						res = bsl_r(t54, t55, res);
						live = live & !t54;
						t54 = t54 & live;
						if any(&t54) {
							let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t54 = t54 & t56;
						}
						if !any(&t54) { break; }
					}
				}
				let t57 = t50 & live;
				if any(&t57) {
					loop {
						let t58 = words8(t57);
						for j in 0..32 { if t58[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t59 = iota(0u32);
						let t60 = words8(t59);
						stj_u64(t57, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t60[j] as usize * 24));
						let t61 = cat_w(lo(x2), Z8);
						let t62 = words8(t59);
						stj_u64(t57, t61, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t62[j] as usize * 24));
						let t63 = words8(t59);
						stj_u64(t57, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t63[j] as usize * 24));
						let t64: R<8> = R(core::array::from_fn(|r| vmulq_u32(t59[r], vdupq_n_u32(24))));
						let t65: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t59[r], vdupq_n_u32(24))));
						let t66 = cat_w(lo(t64), lo(t65));
						let t67 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t66;
						let t68 = cat_w(lo(t67), hi(t67));
						let t69 = n32(t57, 0);
						if any_n(&t69) { iddf877c58dfc0a21(l, lid0, t69, x1b, x1i, 5u32, n64(t68, 0)); }
						let t70 = n32(t57, 1);
						if any_n(&t70) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t70, x1b, x1i.wrapping_add(8u32), 5u32, n64(t68, 1)); }
						let t71 = n32(t57, 2);
						if any_n(&t71) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t71, x1b, x1i.wrapping_add(16u32), 5u32, n64(t68, 2)); }
						let t72 = n32(t57, 3);
						if any_n(&t72) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t72, x1b, x1i.wrapping_add(24u32), 5u32, n64(t68, 3)); }
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t73 = t47 & !t49;
			if any(&t73) {
				let t74 = splat(43u32);
				let t75 = ceq_r(x4, t74);
				let t76 = t73 & t75;
				if any(&t76) {
					loop {
						let t77 = words8(t76);
						for j in 0..32 { if t77[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t78 = iota(0u32);
						let t79 = words8(t78);
						stj_u64(t76, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t79[j] as usize * 16));
						let t80 = cat_w(lo(x2), Z8);
						let t81 = words8(t78);
						stj_u64(t76, t80, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t81[j] as usize * 16));
						let t82: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t78[r])));
						let t83: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t78[r])));
						let t84 = cat_w(t82, t83);
						let t85 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t84;
						let t86 = cat_w(lo(t85), hi(t85));
						let t87 = n32(t76, 0);
						if any_n(&t87) { iddf877c58dfc0a21(l, lid0, t87, x1b, x1i, 6u32, n64(t86, 0)); }
						let t88 = n32(t76, 1);
						if any_n(&t88) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t88, x1b, x1i.wrapping_add(8u32), 6u32, n64(t86, 1)); }
						let t89 = n32(t76, 2);
						if any_n(&t89) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t89, x1b, x1i.wrapping_add(16u32), 6u32, n64(t86, 2)); }
						let t90 = n32(t76, 3);
						if any_n(&t90) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t90, x1b, x1i.wrapping_add(24u32), 6u32, n64(t86, 3)); }
						if !(0i32 != 0) { break; }
					}
				}
				let t91 = t73 & !t75;
				if any(&t91) {
					let mut t92 = t91;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t92, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t93 = splat(2u32);
						res = bsl_r(t92, t93, res);
						live = live & !t92;
						t92 = t92 & live;
						if any(&t92) {
							let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t92 = t92 & t94;
						}
						if !any(&t92) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t95 = splat(4294967295u32);
		res = bsl_r(live, t95, res);
		live = live & !live;
	}
	res
}

/// `ix_of`.
pub(super) unsafe fn ic54027f278cd81cb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> [[u8; 200]; 8] {
	let mut x2 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any_n(&live) { return res; }
	let t0 = id058d267485aff29(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = icb5ef88dc7db2250(l, lid0, live, x1);
	let t3 = iota_n(0u32);
	let t4 = words2(t3);
	stj_u32_n(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on_n(live, t3);
	let t6 = ld_u32_n((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = id636453c870f835d(l, lid0, live, x1, t6);
	let t8 = words2(t3);
	stj_u32_n(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on_n(live, t3);
	let t10 = ld_u32_n((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat_n(8u32);
	let t12 = t10 + t11;
	let t13: R<2> = lo_n(t12);
	let t14 = x1 + cat_w_n(t13, Z2);
	let t15 = addrs_w_n(t14, live);
	let t16 = ldj_u32_n(|j| (t15[j] as *const u8) as *const u8);
	let t17 = words2(t3);
	stj_u32_n(live, t16, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = splat_n(1u32);
	let t19 = words2(t3);
	stj_u32_n(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t19[j] as usize * 200));
	let mut t20 = live;
	loop {
		let t21 = ix_on_n(t20, t3);
		let t22 = ld_u32_n((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t21, 200);
		let t23 = ix_on_n(t20, t3);
		let t24 = ld_u32_n((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t23, 200);
		let t25 = clt_r(t22, t24);
		t20 = t20 & t25;
		if !any_n(&t20) { break; }
		let t26 = ix_on_n(t20, t3);
		let t27 = ld_u32_n((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t26, 200);
		let t28 = splat_n(2u32);
		let t29 = t27 * t28;
		let t30 = words2(t3);
		stj_u32_n(t20, t29, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t30[j] as usize * 200));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `src_item`.
pub(super) unsafe fn ic54c3f27ca3c0b1a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, mut x1: R<8>, x2: &mut R<8>, x3: &mut R<8>) -> [[u8; 64]; 32] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z8; 16];
	let mut x4_16 = Z16;
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 40);
	let t5 = i33174a2a31ccf5ee(l, lid0, live, t2, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = ix_on(live, t6);
	x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
	let t9 = ix_on(live, t6);
	x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
	let t10 = ix_on(live, t6);
	x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
	let t11 = ix_on(live, t6);
	x4_16 = ld_u64((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
	let t12 = addrs_w(x4_16, live);
	let t13 = ix_on(live, t6);
	x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
	let t14 = ix_on(live, t6);
	x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
	let t15 = ix_on(live, t6);
	x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
	let t16 = ix_on(live, t6);
	x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
	let t17 = ix_on(live, t6);
	x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
	let t18 = ix_on(live, t6);
	x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
	let t19 = ix_on(live, t6);
	x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
	let t20 = ix_on(live, t6);
	x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
	let t21 = ix_on(live, t6);
	x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
	let t22 = ix_on(live, t6);
	x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
	x5 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = t23 & t24;
		if !any(&t23) { break; }
		x6 = x4_36 - x4_32;
		let mut t25 = [[0u8; 64]; 32];
		let t26 = words8(x4_0);
		let t27 = words8(x4_4);
		let t28 = words8(x4_8);
		let t29 = words8(x4_12);
		let t30 = words16(x4_16);
		let t31 = words8(x4_24);
		let t32 = words8(x4_28);
		let t33 = words8(x4_32);
		let t34 = words8(x4_36);
		let t35 = words8(x4_40);
		let t36 = words8(x4_44);
		let t37 = words8(x4_48);
		let t38 = words8(x4_52);
		let t39 = words8(x4_56);
		let t40 = words8(x4_60);
		for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t26[j]); (t25[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t30[32 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t34[j]); (t25[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t35[j]); (t25[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t36[j]); (t25[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t37[j]); (t25[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t38[j]); (t25[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t39[j]); (t25[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t40[j]); }
		x7 = ic464e8e9a76a3c88(l, lid0, t23, t25.as_ptr() as *const u8, 0u32);
		let t41 = x6 + x7;
		let t42 = clt_r(x1, t41);
		let t43 = ix_on(t23, t0);
		let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 40);
		let t45 = splat(x5.wrapping_add(1u32));
		let t46 = ceq_r(t45, t44);
		let t47 = t42 | t46;
		let t48 = t23 & t47;
		if any(&t48) {
			let t49 = cge_r(x1, x6);
			(*x3) = bsl_r(t48, t49, *x3);
			let mut t50 = Z8;
			let t51 = t48 & (*x3);
			let t52 = t48 & !(*x3);
			if any(&t51) {
				let t53 = if47e88e206054137(l, lid0, t51, x4_16);
				let t54 = t53 + x1;
				let t55 = t54 - x6;
				let t56 = splat(1u32);
				let t57 = n32(t51, 0);
				let t58 = if any_n(&t57) { ic3c3d5bf3f123ba8(l, lid0, t57, n64(x4_16, 0), n32(t55, 0), n32(t56, 0)) } else { Z4 };
				let t59 = n32(t51, 1);
				let t60 = if any_n(&t59) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(8u32), t59, n64(x4_16, 1), n32(t55, 1), n32(t56, 1)) } else { Z4 };
				let t61 = n32(t51, 2);
				let t62 = if any_n(&t61) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(16u32), t61, n64(x4_16, 2), n32(t55, 2), n32(t56, 2)) } else { Z4 };
				let t63 = n32(t51, 3);
				let t64 = if any_n(&t63) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(24u32), t63, n64(x4_16, 3), n32(t55, 3), n32(t56, 3)) } else { Z4 };
				let t65 = j64([t58, t60, t62, t64]);
				let t66: R<8> = lo(t65);
				t50 = bsl_r(t51, t66, t50);
			}
			{
				let t67 = x4_32 + x1;
				t50 = bsl_r(t52, t67, t50);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t48, t50, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
			let mut t68 = [[0u8; 64]; 32];
			let t69 = words8(x4_0);
			let t70 = words8(x4_4);
			let t71 = words8(x4_8);
			let t72 = words8(x4_12);
			let t73 = words16(x4_16);
			let t74 = words8(x4_24);
			let t75 = words8(x4_28);
			let t76 = words8(x4_32);
			let t77 = words8(x4_36);
			let t78 = words8(x4_40);
			let t79 = words8(x4_44);
			let t80 = words8(x4_48);
			let t81 = words8(x4_52);
			let t82 = words8(x4_56);
			let t83 = words8(x4_60);
			for j in 0..32 { (t68[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t69[j]); (t68[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t70[j]); (t68[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t71[j]); (t68[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t72[j]); (t68[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t73[32 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8); (t68[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t74[j]); (t68[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t75[j]); (t68[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t76[j]); (t68[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t77[j]); (t68[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t78[j]); (t68[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t79[j]); (t68[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t80[j]); (t68[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t81[j]); (t68[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t82[j]); (t68[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t83[j]); }
			let t84 = words8(t48);
			for j in 0..32 { if t84[j] != 0 { res[j] = (((t68.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = live & !t48;
		}
		let t85 = t23 & live;
		if any(&t85) {
			let t86 = x6 + x7;
			x1 = x1 - t86;
			let t87 = ix_on(t85, t0);
			let t88 = ld_u64(x0b as *const u8, t87, 40);
			let t89 = i33174a2a31ccf5ee(l, lid0, t85, t88, x4_40);
			let t90 = ix_on(t85, t6);
			x4_0 = ld_u32((t89.as_ptr() as *const u8) as *const u8, t90, 64);
			let t91 = ix_on(t85, t6);
			x4_4 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(4) as *const u8, t91, 64);
			let t92 = ix_on(t85, t6);
			x4_8 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(8) as *const u8, t92, 64);
			let t93 = ix_on(t85, t6);
			x4_12 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(12) as *const u8, t93, 64);
			let t94 = ix_on(t85, t6);
			x4_16 = ld_u64((t89.as_ptr() as *const u8).wrapping_add(16) as *const u8, t94, 64);
			let t95 = addrs_w(x4_16, t85);
			let t96 = ix_on(t85, t6);
			x4_24 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(24) as *const u8, t96, 64);
			let t97 = ix_on(t85, t6);
			x4_28 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(28) as *const u8, t97, 64);
			let t98 = ix_on(t85, t6);
			x4_32 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(32) as *const u8, t98, 64);
			let t99 = ix_on(t85, t6);
			x4_36 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(36) as *const u8, t99, 64);
			let t100 = ix_on(t85, t6);
			x4_40 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(40) as *const u8, t100, 64);
			let t101 = ix_on(t85, t6);
			x4_44 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(44) as *const u8, t101, 64);
			let t102 = ix_on(t85, t6);
			x4_48 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(48) as *const u8, t102, 64);
			let t103 = ix_on(t85, t6);
			x4_52 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(52) as *const u8, t103, 64);
			let t104 = ix_on(t85, t6);
			x4_56 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(56) as *const u8, t104, 64);
			let t105 = ix_on(t85, t6);
			x4_60 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(60) as *const u8, t105, 64);
		}
		let t106 = t23 & live;
		let t107 = x5;
		x5 = x5.wrapping_add(1u32);
		t23 = t23 & live;
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ic54daf24a686cd11(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i1962cd5b0546f09d(l, lid0, live, x0, x1, x2);
	let t1 = i3a4260c62a87aafa(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `kctx`.
pub(super) unsafe fn ic58ec1d10c6dd736(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	x1_0 = ld_u64_n(x0b as *const u8, t1, 64);
	let t2 = addrs_w_n(x1_0, live);
	let t3 = ix_on_n(live, t0);
	x1_8 = ld_u32_n(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on_n(live, t0);
	x1_12 = ld_u32_n(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rr_number`.
pub(super) unsafe fn ic594090ec885811f(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>, x2: &mut R<16>) -> R<8> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z8; 5];
	let [mut x6, mut x7, mut x3_0] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ifec192ab083c911d(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = ie7e76ed5278f4afa(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11 = clt_r(x4, x3_12);
		let t12: R<8> = lo(x4);
		let t13 = x3_0 + cat_w(t12, Z8);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16 = ceq_r(t14, t15);
		x5 = t11 & t16;
		let t17 = clt_r(x4, x3_12);
		let t18: R<8> = lo(x4);
		let t19 = x3_0 + cat_w(t18, Z8);
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: R<8> = lo(x4);
		let t23 = x3_0 + cat_w(t22, Z8);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t21 | t26;
		let t28 = t17 & t27;
		let t29 = live & t28;
		{
			let t30 = x4;
			x4 = x4 - t29;
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = live & t31;
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z16;
			let t35 = live & x5;
			let t36 = live & !x5;
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = bsl_w(t35, t37, t34);
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = bsl_w(t36, t38, t34);
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40 = clt_r(x4, x3_12);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41: R<8> = lo(x4);
				let t42 = x3_0 + cat_w(t41, Z8);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = t43 - t44;
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: R<8> = lo(x8);
				let t48 = x7 - cat_w(t47, Z8);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[8]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(4), t48[1]); vst1q_u32(t50xh.as_mut_ptr().add(4), t48[9]); vst1q_u32(t50yl.as_mut_ptr().add(4), t49[1]); vst1q_u32(t50yh.as_mut_ptr().add(4), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(8), t48[2]); vst1q_u32(t50xh.as_mut_ptr().add(8), t48[10]); vst1q_u32(t50yl.as_mut_ptr().add(8), t49[2]); vst1q_u32(t50yh.as_mut_ptr().add(8), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(12), t48[3]); vst1q_u32(t50xh.as_mut_ptr().add(12), t48[11]); vst1q_u32(t50yl.as_mut_ptr().add(12), t49[3]); vst1q_u32(t50yh.as_mut_ptr().add(12), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(16), t48[4]); vst1q_u32(t50xh.as_mut_ptr().add(16), t48[12]); vst1q_u32(t50yl.as_mut_ptr().add(16), t49[4]); vst1q_u32(t50yh.as_mut_ptr().add(16), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(20), t48[5]); vst1q_u32(t50xh.as_mut_ptr().add(20), t48[13]); vst1q_u32(t50yl.as_mut_ptr().add(20), t49[5]); vst1q_u32(t50yh.as_mut_ptr().add(20), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(24), t48[6]); vst1q_u32(t50xh.as_mut_ptr().add(24), t48[14]); vst1q_u32(t50yl.as_mut_ptr().add(24), t49[6]); vst1q_u32(t50yh.as_mut_ptr().add(24), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(28), t48[7]); vst1q_u32(t50xh.as_mut_ptr().add(28), t48[15]); vst1q_u32(t50yl.as_mut_ptr().add(28), t49[7]); vst1q_u32(t50yh.as_mut_ptr().add(28), Z);
				for j in 0..32 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<8> = R([vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4)), vld1q_u32(t50xl.as_ptr().add(8)), vld1q_u32(t50xl.as_ptr().add(12)), vld1q_u32(t50xl.as_ptr().add(16)), vld1q_u32(t50xl.as_ptr().add(20)), vld1q_u32(t50xl.as_ptr().add(24)), vld1q_u32(t50xl.as_ptr().add(28))]);
				let t52: R<8> = R([vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4)), vld1q_u32(t50xh.as_ptr().add(8)), vld1q_u32(t50xh.as_ptr().add(12)), vld1q_u32(t50xh.as_ptr().add(16)), vld1q_u32(t50xh.as_ptr().add(20)), vld1q_u32(t50xh.as_ptr().add(24)), vld1q_u32(t50xh.as_ptr().add(28))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = t46 | t54;
				let t56 = t39 & t55;
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = live & !t56;
				}
				let t58 = t39 & live;
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<8> = lo(x8);
					let t61 = t59 + cat_w(t60, Z8);
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = t39 & live;
				let t63 = splat(1u32);
				let t64 = x4 + t63;
				let t65 = x4;
				x4 = t64;
				t39 = t39 & live;
			}
			if any(&live) {
				let mut t66 = Z16;
				let t67 = live & x5;
				let t68 = live & !x5;
				{
					let t69 = splat64(0u64) - x6;
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<16>; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<16>; 1]))[0]);
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `layer_index_on`.
pub(super) unsafe fn ic61a55b50c7800de(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x2 = 112u32;
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64_n(x2 as u64);
	let t4 = addrs_w_n(t3, live);
	let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t6 = sx64_n(t5);
	let t7 = t6 * splat64_n(8i64 as u64);
	let t8 = splat64_n(((x2 & (!7u32)) as i64) as u64) + t7;
	x3 = lo_n(t8);
	x4 = 0u32;
	let t9 = ix_on_n(live, t0);
	let t10 = ld_u64_n(x0b as *const u8, t9, 64);
	let t11 = t10 + splat64_n(36u64);
	let t12 = addrs_w_n(t11, live);
	x5 = ldj_u32_n(|j| (t12[j] as *const u8) as *const u8);
	let mut t13 = live;
	loop {
		let t14 = splat_n(x4);
		let t15 = clt_r(t14, x5);
		t13 = t13 & t15;
		if !any_n(&t13) { break; }
		let t16 = ix_on_n(t13, t0);
		let t17 = ld_u64_n(x0b as *const u8, t16, 64);
		let t18: R<2> = lo_n(x3);
		let t19 = t17 + cat_w_n(t18, Z2);
		x6 = t19 + splat64_n(x4.wrapping_mul(120u32) as u64);
		let t20 = addrs_w_n(x6, t13);
		let t21 = x6 + splat64_n(0u64);
		let t22: [usize; 8] = core::array::from_fn(|j| t20[j].wrapping_add(0u64 as u64 as usize));
		let t23 = ldj_u32_n(|j| (t22[j] as *const u8) as *const u8);
		let t24 = splat_n(1u32);
		let t25 = ceq_r(t23, t24);
		let t26 = x6 + splat64_n(4u64);
		let t27: [usize; 8] = core::array::from_fn(|j| t20[j].wrapping_add(4u64 as u64 as usize));
		let t28 = ldj_u32_n(|j| (t27[j] as *const u8) as *const u8);
		let t29 = Z2;
		let t30 = ceq_r(t28, t29);
		let t31 = t25 & t30;
		let t32 = x6 + splat64_n(8u64);
		let t33: [usize; 8] = core::array::from_fn(|j| t20[j].wrapping_add(8u64 as u64 as usize));
		let t34 = ldj_u16_n(|j| (t33[j] as *const u8) as *const u8);
		let t35 = ceq_r(t34, x1);
		let t36 = t31 & t35;
		let t37 = t13 & t36;
		{
			let t38 = splat_n(x4);
			res = bsl_r(t37, t38, res);
			live = live & !t37;
		}
		let t39 = t13 & live;
		let t40 = x4;
		x4 = x4.wrapping_add(1u32);
		t13 = t13 & live;
	}
	if any_n(&live) {
		let t41 = splat_n(4294967295u32);
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `delta_sort_start`.
pub(super) unsafe fn ic66565b5efda0513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut live = k;
	if !any_n(&live) { return; }
	let t0: R<2> = lo_n(x1);
	let t1 = x0 + cat_w_n(t0, Z2);
	let t2 = splat_n(64u32);
	sta_u32_n(t1, live, t2);
	let t3 = splat_n(4u32);
	let t4 = x1 + t3;
	let t5: R<2> = lo_n(t4);
	let t6 = x0 + cat_w_n(t5, Z2);
	let t7 = Z2;
	sta_u32_n(t6, live, t7);
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn ic7d50dc09d957531(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut x28: u64 = 0;
	let mut x32: u64 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x85: u64 = 0;
	let mut x89: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x140: u64 = 0;
	let mut x144: u64 = 0;
	let mut x182: u64 = 0;
	let mut x186: u64 = 0;
	let mut x234: u64 = 0;
	let mut x238: u64 = 0;
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [Z2; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [Z4; 217];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = splat64_n(0u64);
	x3 = t0;
	let t1 = Z2;
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	x5 = cat_w_n(lo_n(x4), Z2);
	let t2 = x0 + x3;
	let t3 = addrs_w_n(t2, live);
	x6 = ldj_u32_n(|j| (t3[j] as *const u8) as *const u8);
	let t4 = x3 + splat64_n(4u64);
	let t5 = x0 + t4;
	let t6 = addrs_w_n(t5, live);
	x27 = ldj_u32_n(|j| (t6[j] as *const u8) as *const u8);
	x7 = cat_w_n(lo_n(x27), Z2);
	let t7 = x3 + splat64_n(24u64);
	let t8 = x0 + t7;
	let t9 = addrs_w_n(t8, live);
	x8 = ldj_u64_n(|j| (t9[j] as *const u8) as *const u8);
	x28 = 1u64;
	let t10: R<2> = lo_n(x7);
	let t11 = splat_n(63u32);
	let t12 = t10 & t11;
	let t13: R<2> = lo_n(t12);
	x29 = shlv64_n(splat64_n(x28), t13);
	x30 = x29 + splat64_n(18446744073709551615u64);
	let t14 = ge64_n(x7, splat64_n(64u64));
	x31 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
	x32 = 18446744073709551615u64;
	let t15 = splat_n(0i32 as u32);
	let t16 = cne_r(x31, t15);
	let mut t17 = Z4;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat64_n(x32);
		t17 = bsl_w_n(t18, t20, t17);
	}
	{
		t17 = bsl_w_n(t19, x30, t17);
	}
	x9 = t17;
	let t21 = ceq_r(x6, t1);
	x33 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t21[r])));
	let t22 = cne_r(x33, t15);
	let t23 = live & t22;
	if any_n(&t23) {
		x34 = x8;
		x10 = bsl_w_n(t23, x34, x10);
	}
	let t24 = live & !t22;
	if any_n(&t24) {
		let t25 = x3 + splat64_n(48u64);
		let t26 = x0 + t25;
		let t27 = addrs_w_n(t26, t24);
		x35 = ldj_u32_n(|j| (t27[j] as *const u8) as *const u8);
		x36 = sx64_n(x35);
		x37 = x3 + splat64_n(48u64);
		x38 = x37 & splat64_n(18446744073709551608u64);
		x39 = x36 * splat64_n(8u64);
		x11 = x38 + x39;
		let t28 = splat_n(1u32);
		let t29 = ceq_r(x6, t28);
		x40 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r])));
		let t30 = cne_r(x40, t15);
		let t31 = t24 & t30;
		if any_n(&t31) {
			x41 = x5 * x7;
			x42 = shr64_n(x41, 6u64 as u32);
			let t32 = lo_n(x41) & t11;
			x43 = cat_w_n(lo_n(t32), Z2);
			x44 = shl64_n(x42, 3u64 as u32);
			x45 = x11 + x44;
			let t33 = x0 + x45;
			let t34 = addrs_w_n(t33, t31);
			x46 = ldj_u64_n(|j| (t34[j] as *const u8) as *const u8);
			let t35 = x45 + splat64_n(8u64);
			let t36 = x0 + t35;
			let t37 = addrs_w_n(t36, t31);
			x47 = ldj_u64_n(|j| (t37[j] as *const u8) as *const u8);
			let t38: R<2> = lo_n(x43);
			let t39 = t38 & t11;
			let t40: R<2> = lo_n(t39);
			x48 = shrv64_n(x46, t40);
			x49 = shl64_n(x47, 1u64 as u32);
			x50 = splat64_n(63u64) - x43;
			let t41: R<2> = lo_n(x50);
			let t42 = t41 & t11;
			let t43: R<2> = lo_n(t42);
			x51 = shlv64_n(x49, t43);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8 + x53;
			x55 = x54;
			x12 = bsl_w_n(t31, x55, x12);
		}
		let t44 = t24 & !t30;
		if any_n(&t44) {
			let t45 = splat_n(3u32);
			let t46 = ceq_r(x6, t45);
			x56 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t46[r])));
			let t47 = cne_r(x56, t15);
			let t48 = t44 & t47;
			if any_n(&t48) {
				let t49 = x3 + splat64_n(32u64);
				let t50 = x0 + t49;
				let t51 = addrs_w_n(t50, t48);
				x57 = ldj_u64_n(|j| (t51[j] as *const u8) as *const u8);
				let t52 = x3 + splat64_n(40u64);
				let t53 = x0 + t52;
				let t54 = addrs_w_n(t53, t48);
				x14 = ldj_u64_n(|j| (t54[j] as *const u8) as *const u8);
				x58 = sar64_n(x57, 16i64 as u32);
				let t55 = splat_n(65535u32);
				let t56 = lo_n(x57) & t55;
				x59 = cat_w_n(lo_n(t56), Z2);
				x60 = x5 * x58;
				x61 = x5 * x59;
				x62 = shr64_n(x61, 16u64 as u32);
				x15 = x60 + x62;
				let t57 = eq64_n(x7, splat64_n(0u64));
				x63 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t57[r])));
				x16 = x5 * x7;
				let t58 = cne_r(x63, t15);
				let t59 = t48 & t58;
				{
					x64 = 0u64;
					x65 = x64;
					let t60 = splat64_n(x65);
					x17 = bsl_w_n(t59, t60, x17);
				}
				let t61 = t48 & !t58;
				{
					x66 = shr64_n(x16, 6u64 as u32);
					let t62 = lo_n(x16) & t11;
					x67 = cat_w_n(lo_n(t62), Z2);
					x68 = shl64_n(x66, 3u64 as u32);
					x69 = x11 + x68;
					let t63 = x0 + x69;
					let t64 = addrs_w_n(t63, t61);
					x70 = ldj_u64_n(|j| (t64[j] as *const u8) as *const u8);
					let t65 = x69 + splat64_n(8u64);
					let t66 = x0 + t65;
					let t67 = addrs_w_n(t66, t61);
					x71 = ldj_u64_n(|j| (t67[j] as *const u8) as *const u8);
					let t68: R<2> = lo_n(x67);
					let t69 = t68 & t11;
					let t70: R<2> = lo_n(t69);
					x72 = shrv64_n(x70, t70);
					x73 = shl64_n(x71, 1u64 as u32);
					x74 = splat64_n(63u64) - x67;
					let t71: R<2> = lo_n(x74);
					let t72 = t71 & t11;
					let t73: R<2> = lo_n(t72);
					x75 = shlv64_n(x73, t73);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = bsl_w_n(t61, x78, x17);
				}
				x79 = x8 + x15;
				x80 = x79 + x14;
				x81 = x80 + x17;
				x82 = x81;
				x13 = bsl_w_n(t48, x82, x13);
			}
			let t74 = t44 & !t47;
			if any_n(&t74) {
				let t75 = splat_n(2u32);
				let t76 = ceq_r(x6, t75);
				x83 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t76[r])));
				let t77 = cne_r(x83, t15);
				let t78 = t74 & t77;
				if any_n(&t78) {
					let t79 = x3 + splat64_n(12u64);
					let t80 = x0 + t79;
					let t81 = addrs_w_n(t80, t78);
					x84 = ldj_u32_n(|j| (t81[j] as *const u8) as *const u8);
					x19 = cat_w_n(lo_n(x84), Z2);
					x85 = 1u64;
					let t82: R<2> = lo_n(x19);
					let t83 = t82 & t11;
					let t84: R<2> = lo_n(t83);
					x86 = shlv64_n(splat64_n(x85), t84);
					x87 = x86 + splat64_n(18446744073709551615u64);
					let t85 = ge64_n(x19, splat64_n(64u64));
					x88 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t85[r])));
					x89 = 18446744073709551615u64;
					let t86 = cne_r(x88, t15);
					let mut t87 = Z4;
					let t88 = t78 & t86;
					let t89 = t78 & !t86;
					{
						let t90 = splat64_n(x89);
						t87 = bsl_w_n(t88, t90, t87);
					}
					{
						t87 = bsl_w_n(t89, x87, t87);
					}
					x20 = t87;
					let t91 = x3 + splat64_n(16u64);
					let t92 = x0 + t91;
					let t93 = addrs_w_n(t92, t78);
					x90 = ldj_u32_n(|j| (t93[j] as *const u8) as *const u8);
					x91 = cat_w_n(lo_n(x90), Z2);
					let t94 = x3 + splat64_n(56u64);
					let t95 = x0 + t94;
					let t96 = addrs_w_n(t95, t78);
					x92 = ldj_u32_n(|j| (t96[j] as *const u8) as *const u8);
					x93 = sx64_n(x92);
					x94 = x3 + splat64_n(56u64);
					x95 = x94 & splat64_n(18446744073709551608u64);
					x96 = x93 * splat64_n(8u64);
					x21 = x95 + x96;
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64_n(x98);
					x23 = x99;
					let mut t97 = t78;
					let mut t98 = Z2;
					loop {
						let t99 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
						t97 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t97[r], t98[r]), t99[r])));
						if !any_n(&t97) { break; }
						let mut t100 = Z2;
						x25 = x23 - x22;
						let t101 = lt64_n(splat64_n(1u64), x25);
						x100 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r])));
						let t102 = cne_r(x100, t15);
						let t103 = t97 & t102;
						if any_n(&t103) {
							x101 = shr64_n(x25, 1u64 as u32);
							x102 = x22 + x101;
							x103 = x102 * x19;
							x104 = shr64_n(x103, 6u64 as u32);
							let t104 = lo_n(x103) & t11;
							x105 = cat_w_n(lo_n(t104), Z2);
							x106 = shl64_n(x104, 3u64 as u32);
							x107 = x21 + x106;
							let t105 = x0 + x107;
							let t106 = addrs_w_n(t105, t103);
							x108 = ldj_u64_n(|j| (t106[j] as *const u8) as *const u8);
							let t107 = x107 + splat64_n(8u64);
							let t108 = x0 + t107;
							let t109 = addrs_w_n(t108, t103);
							x109 = ldj_u64_n(|j| (t109[j] as *const u8) as *const u8);
							let t110: R<2> = lo_n(x105);
							let t111 = t110 & t11;
							let t112: R<2> = lo_n(t111);
							x110 = shrv64_n(x108, t112);
							x111 = shl64_n(x109, 1u64 as u32);
							x112 = splat64_n(63u64) - x105;
							let t113: R<2> = lo_n(x112);
							let t114 = t113 & t11;
							let t115: R<2> = lo_n(t114);
							x113 = shlv64_n(x111, t115);
							x114 = x110 | x113;
							x115 = x114 & x20;
							let t116 = ge64_n(x5, x115);
							x116 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t116[r])));
							let t117 = cne_r(x116, t15);
							let mut t118 = Z4;
							let t119 = t103 & t117;
							let t120 = t103 & !t117;
							{
								t118 = bsl_w_n(t119, x102, t118);
							}
							{
								t118 = bsl_w_n(t120, x22, t118);
							}
							x117 = t118;
							let t121 = cne_r(x116, t15);
							let mut t122 = Z4;
							let t123 = t103 & t121;
							let t124 = t103 & !t121;
							{
								t122 = bsl_w_n(t123, x23, t122);
							}
							{
								t122 = bsl_w_n(t124, x102, t122);
							}
							x118 = t122;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w_n(t103, x119, x22);
							x23 = bsl_w_n(t103, x120, x23);
							t100 = t100 | t103;
						}
						let t125 = t97 & !t102;
						if any_n(&t125) {
							x121 = x22;
							x24 = bsl_w_n(t125, x121, x24);
							t98 = t98 | t125;
						}
					}
					x122 = x24 * x7;
					x123 = shr64_n(x122, 6u64 as u32);
					let t126 = lo_n(x122) & t11;
					x124 = cat_w_n(lo_n(t126), Z2);
					x125 = shl64_n(x123, 3u64 as u32);
					x126 = x11 + x125;
					let t127 = x0 + x126;
					let t128 = addrs_w_n(t127, t78);
					x127 = ldj_u64_n(|j| (t128[j] as *const u8) as *const u8);
					let t129 = x126 + splat64_n(8u64);
					let t130 = x0 + t129;
					let t131 = addrs_w_n(t130, t78);
					x128 = ldj_u64_n(|j| (t131[j] as *const u8) as *const u8);
					let t132: R<2> = lo_n(x124);
					let t133 = t132 & t11;
					let t134: R<2> = lo_n(t133);
					x129 = shrv64_n(x127, t134);
					x130 = shl64_n(x128, 1u64 as u32);
					x131 = splat64_n(63u64) - x124;
					let t135: R<2> = lo_n(x131);
					let t136 = t135 & t11;
					let t137: R<2> = lo_n(t136);
					x132 = shlv64_n(x130, t137);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8 + x134;
					x136 = x135;
					x18 = bsl_w_n(t78, x136, x18);
				}
				let t138 = t74 & !t77;
				if any_n(&t138) {
					let t139 = splat_n(5u32);
					let t140 = ceq_r(x6, t139);
					x137 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t140[r])));
					let t141 = cne_r(x137, t15);
					let t142 = t138 & t141;
					{
						let t143 = x3 + splat64_n(12u64);
						let t144 = x0 + t143;
						let t145 = addrs_w_n(t144, t142);
						x138 = ldj_u32_n(|j| (t145[j] as *const u8) as *const u8);
						x139 = cat_w_n(lo_n(x138), Z2);
						x140 = 1u64;
						let t146: R<2> = lo_n(x139);
						let t147 = t146 & t11;
						let t148: R<2> = lo_n(t147);
						x141 = shlv64_n(splat64_n(x140), t148);
						x142 = x141 + splat64_n(18446744073709551615u64);
						let t149 = ge64_n(x139, splat64_n(64u64));
						x143 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t149[r])));
						x144 = 18446744073709551615u64;
						let t150 = cne_r(x143, t15);
						let mut t151 = Z4;
						let t152 = t142 & t150;
						let t153 = t142 & !t150;
						{
							let t154 = splat64_n(x144);
							t151 = bsl_w_n(t152, t154, t151);
						}
						{
							t151 = bsl_w_n(t153, x142, t151);
						}
						x145 = t151;
						x146 = x5 * x139;
						x147 = shr64_n(x146, 6u64 as u32);
						let t155 = lo_n(x146) & t11;
						x148 = cat_w_n(lo_n(t155), Z2);
						x149 = shl64_n(x147, 3u64 as u32);
						x150 = x11 + x149;
						let t156 = x0 + x150;
						let t157 = addrs_w_n(t156, t142);
						x151 = ldj_u64_n(|j| (t157[j] as *const u8) as *const u8);
						let t158 = x150 + splat64_n(8u64);
						let t159 = x0 + t158;
						let t160 = addrs_w_n(t159, t142);
						x152 = ldj_u64_n(|j| (t160[j] as *const u8) as *const u8);
						let t161: R<2> = lo_n(x148);
						let t162 = t161 & t11;
						let t163: R<2> = lo_n(t162);
						x153 = shrv64_n(x151, t163);
						x154 = shl64_n(x152, 1u64 as u32);
						x155 = splat64_n(63u64) - x148;
						let t164: R<2> = lo_n(x155);
						let t165 = t164 & t11;
						let t166: R<2> = lo_n(t165);
						x156 = shlv64_n(x154, t166);
						x157 = x153 | x156;
						x158 = x157 & x145;
						let t167 = x3 + splat64_n(56u64);
						let t168 = x0 + t167;
						let t169 = addrs_w_n(t168, t142);
						x159 = ldj_u32_n(|j| (t169[j] as *const u8) as *const u8);
						x160 = sx64_n(x159);
						x161 = x3 + splat64_n(56u64);
						x162 = x161 & splat64_n(18446744073709551608u64);
						x163 = x160 * splat64_n(8u64);
						x164 = x162 + x163;
						x165 = x158 * x7;
						x166 = shr64_n(x165, 6u64 as u32);
						let t170 = lo_n(x165) & t11;
						x167 = cat_w_n(lo_n(t170), Z2);
						x168 = shl64_n(x166, 3u64 as u32);
						x169 = x164 + x168;
						let t171 = x0 + x169;
						let t172 = addrs_w_n(t171, t142);
						x170 = ldj_u64_n(|j| (t172[j] as *const u8) as *const u8);
						let t173 = x169 + splat64_n(8u64);
						let t174 = x0 + t173;
						let t175 = addrs_w_n(t174, t142);
						x171 = ldj_u64_n(|j| (t175[j] as *const u8) as *const u8);
						let t176: R<2> = lo_n(x167);
						let t177 = t176 & t11;
						let t178: R<2> = lo_n(t177);
						x172 = shrv64_n(x170, t178);
						x173 = shl64_n(x171, 1u64 as u32);
						x174 = splat64_n(63u64) - x167;
						let t179: R<2> = lo_n(x174);
						let t180 = t179 & t11;
						let t181: R<2> = lo_n(t180);
						x175 = shlv64_n(x173, t181);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8 + x177;
						x179 = x178;
						x26 = bsl_w_n(t142, x179, x26);
					}
					let t182 = t138 & !t141;
					{
						let t183 = x3 + splat64_n(12u64);
						let t184 = x0 + t183;
						let t185 = addrs_w_n(t184, t182);
						x180 = ldj_u32_n(|j| (t185[j] as *const u8) as *const u8);
						x181 = cat_w_n(lo_n(x180), Z2);
						x182 = 1u64;
						let t186: R<2> = lo_n(x181);
						let t187 = t186 & t11;
						let t188: R<2> = lo_n(t187);
						x183 = shlv64_n(splat64_n(x182), t188);
						x184 = x183 + splat64_n(18446744073709551615u64);
						let t189 = ge64_n(x181, splat64_n(64u64));
						x185 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t189[r])));
						x186 = 18446744073709551615u64;
						let t190 = cne_r(x185, t15);
						let mut t191 = Z4;
						let t192 = t182 & t190;
						let t193 = t182 & !t190;
						{
							let t194 = splat64_n(x186);
							t191 = bsl_w_n(t192, t194, t191);
						}
						{
							t191 = bsl_w_n(t193, x184, t191);
						}
						x187 = t191;
						let t195 = x3 + splat64_n(16u64);
						let t196 = x0 + t195;
						let t197 = addrs_w_n(t196, t182);
						x188 = ldj_u32_n(|j| (t197[j] as *const u8) as *const u8);
						x189 = cat_w_n(lo_n(x188), Z2);
						let t198 = x3 + splat64_n(56u64);
						let t199 = x0 + t198;
						let t200 = addrs_w_n(t199, t182);
						x190 = ldj_u32_n(|j| (t200[j] as *const u8) as *const u8);
						x191 = sx64_n(x190);
						x192 = x3 + splat64_n(56u64);
						x193 = x192 & splat64_n(18446744073709551608u64);
						x194 = x191 * splat64_n(8u64);
						x195 = x193 + x194;
						x196 = x189 * x7;
						x197 = x196 + splat64_n(63u64);
						x198 = shr64_n(x197, 6u64 as u32);
						x199 = x198 + splat64_n(1u64);
						x200 = shl64_n(x199, 6u64 as u32);
						x201 = shr64_n(x5, 7u64 as u32);
						x202 = x201 * x7;
						x203 = shr64_n(x202, 6u64 as u32);
						let t201 = lo_n(x202) & t11;
						x204 = cat_w_n(lo_n(t201), Z2);
						x205 = shl64_n(x203, 3u64 as u32);
						x206 = x195 + x205;
						let t202 = x0 + x206;
						let t203 = addrs_w_n(t202, t182);
						x207 = ldj_u64_n(|j| (t203[j] as *const u8) as *const u8);
						let t204 = x206 + splat64_n(8u64);
						let t205 = x0 + t204;
						let t206 = addrs_w_n(t205, t182);
						x208 = ldj_u64_n(|j| (t206[j] as *const u8) as *const u8);
						let t207: R<2> = lo_n(x204);
						let t208 = t207 & t11;
						let t209: R<2> = lo_n(t208);
						x209 = shrv64_n(x207, t209);
						x210 = shl64_n(x208, 1u64 as u32);
						x211 = splat64_n(63u64) - x204;
						let t210: R<2> = lo_n(x211);
						let t211 = t210 & t11;
						let t212: R<2> = lo_n(t211);
						x212 = shlv64_n(x210, t212);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201 * x181;
						x216 = x200 + x215;
						x217 = shr64_n(x216, 6u64 as u32);
						let t213 = lo_n(x216) & t11;
						x218 = cat_w_n(lo_n(t213), Z2);
						x219 = shl64_n(x217, 3u64 as u32);
						x220 = x195 + x219;
						let t214 = x0 + x220;
						let t215 = addrs_w_n(t214, t182);
						x221 = ldj_u64_n(|j| (t215[j] as *const u8) as *const u8);
						let t216 = x220 + splat64_n(8u64);
						let t217 = x0 + t216;
						let t218 = addrs_w_n(t217, t182);
						x222 = ldj_u64_n(|j| (t218[j] as *const u8) as *const u8);
						let t219: R<2> = lo_n(x218);
						let t220 = t219 & t11;
						let t221: R<2> = lo_n(t220);
						x223 = shrv64_n(x221, t221);
						x224 = shl64_n(x222, 1u64 as u32);
						x225 = splat64_n(63u64) - x218;
						let t222: R<2> = lo_n(x225);
						let t223 = t222 & t11;
						let t224: R<2> = lo_n(t223);
						x226 = shlv64_n(x224, t224);
						x227 = x223 | x226;
						x228 = x227 & x187;
						let t225 = splat_n(127u32);
						let t226 = lo_n(x228) & t225;
						x229 = cat_w_n(lo_n(t226), Z2);
						x230 = shr64_n(x228, 7u64 as u32);
						let t227 = lo_n(x5) & t225;
						x231 = cat_w_n(lo_n(t227), Z2);
						x232 = x231 * x229;
						x233 = x230 + x232;
						x234 = 1u64;
						let t228: R<2> = lo_n(x229);
						let t229 = t228 & t11;
						let t230: R<2> = lo_n(t229);
						x235 = shlv64_n(splat64_n(x234), t230);
						x236 = x235 + splat64_n(18446744073709551615u64);
						let t231 = ge64_n(x229, splat64_n(64u64));
						x237 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t231[r])));
						x238 = 18446744073709551615u64;
						let t232 = cne_r(x237, t15);
						let mut t233 = Z4;
						let t234 = t182 & t232;
						let t235 = t182 & !t232;
						{
							let t236 = splat64_n(x238);
							t233 = bsl_w_n(t234, t236, t233);
						}
						{
							t233 = bsl_w_n(t235, x236, t233);
						}
						x239 = t233;
						x240 = shr64_n(x233, 6u64 as u32);
						let t237 = lo_n(x233) & t11;
						x241 = cat_w_n(lo_n(t237), Z2);
						x242 = shl64_n(x240, 3u64 as u32);
						x243 = x11 + x242;
						let t238 = x0 + x243;
						let t239 = addrs_w_n(t238, t182);
						x244 = ldj_u64_n(|j| (t239[j] as *const u8) as *const u8);
						let t240 = x243 + splat64_n(8u64);
						let t241 = x0 + t240;
						let t242 = addrs_w_n(t241, t182);
						x245 = ldj_u64_n(|j| (t242[j] as *const u8) as *const u8);
						let t243: R<2> = lo_n(x241);
						let t244 = t243 & t11;
						let t245: R<2> = lo_n(t244);
						x246 = shrv64_n(x244, t245);
						x247 = shl64_n(x245, 1u64 as u32);
						x248 = splat64_n(63u64) - x241;
						let t246: R<2> = lo_n(x248);
						let t247 = t246 & t11;
						let t248: R<2> = lo_n(t247);
						x249 = shlv64_n(x247, t248);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8 + x214;
						x253 = x252 + x251;
						x254 = x253;
						x26 = bsl_w_n(t182, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w_n(t138, x255, x18);
				}
				x256 = x18;
				x13 = bsl_w_n(t74, x256, x13);
			}
			x257 = x13;
			x12 = bsl_w_n(t44, x257, x12);
		}
		x258 = x12;
		x10 = bsl_w_n(t24, x258, x10);
	}
	res = x10;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn ic8fc333cbd93e722(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = addrs_w_n(x1, live);
	x2 = ldj_u32_n(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64_n(12u64);
	let t2 = addrs_w_n(t1, live);
	let t3 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	let t4 = clt_r(x2, t3);
	let t5 = addrs_w_n(x0, live);
	let t6 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
	let t7: R<2> = lo_n(x2);
	let t8 = t6 + cat_w_n(t7, Z2);
	let t9 = addrs_w_n(t8, live);
	let t10 = ldj_u8_n(|j| (t9[j] as *const u8) as *const u8);
	let t11 = splat_n(123i32 as u32);
	let t12 = ceq_r(t10, t11);
	let t13 = t4 & t12;
	let t14 = live & t13;
	if any_n(&t14) {
		let t15 = splat_n(1u32);
		let t16 = x2 + t15;
		x3 = bsl_r(t14, t16, x3);
		x4 = bsl_r(t14, x3, x4);
		let mut t17 = t14;
		loop {
			let t18 = bits_n(&t17);
			if t18.count_ones() <= 2 {
				let mut t19 = t18;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = words4(x0);
					let t21 = words2(x4);
					let mut x4_j: u32 = t21[j];
					loop {
						let mut t22: bool = x4_j < ((((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8).wrapping_add(12usize) as *const u32).read_unaligned();
						if t22 {
							t22 = ((((((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t22 { break; }
						let t23 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t24 = words2(x4);
					t24[j] = x4_j as u32;
					x4 = regs2(t24);
				}
				break;
			}
			let t25 = x0 + splat64_n(12u64);
			let t26: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(12u64 as u64 as usize));
			let t27 = ldj_u32_n(|j| (t26[j] as *const u8) as *const u8);
			let t28 = clt_r(x4, t27);
			let t29 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
			let t30: R<2> = lo_n(x4);
			let t31 = t29 + cat_w_n(t30, Z2);
			let t32 = addrs_w_n(t31, t17);
			let t33 = ldj_u8_n(|j| (t32[j] as *const u8) as *const u8);
			let t34 = splat_n(125i32 as u32);
			let t35 = cne_r(t33, t34);
			let t36 = t28 & t35;
			t17 = t17 & t36;
			if !any_n(&t17) { break; }
			let t37 = t17 & live;
			let t38 = x4;
			x4 = x4 - t37;
		}
		let t39 = x0 + splat64_n(12u64);
		let t40: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(12u64 as u64 as usize));
		let t41 = ldj_u32_n(|j| (t40[j] as *const u8) as *const u8);
		let t42 = clt_r(x4, t41);
		let mut t43 = Z2;
		let t44 = t14 & t42;
		let t45 = t14 & !t42;
		{
			let t46 = x4 + t15;
			t43 = bsl_r(t44, t46, t43);
		}
		{
			t43 = bsl_r(t45, x4, t43);
		}
		x5 = bsl_r(t14, t43, x5);
	}
	let t47 = live & !t13;
	if any_n(&t47) {
		x3 = bsl_r(t47, x2, x3);
		let t48 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
		let t49 = x0 + splat64_n(12u64);
		let t50: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(12u64 as u64 as usize));
		let t51 = ldj_u32_n(|j| (t50[j] as *const u8) as *const u8);
		let t52 = i678da9e51b2a9f71(l, lid0, t47, t48, x2, t51, 4u32);
		x5 = bsl_r(t47, t52, x5);
		x4 = bsl_r(t47, t52, x4);
		let t53 = splat_n(4294967295u32);
		let t54 = ceq_r(x4, t53);
		let t55 = t47 & t54;
		{
			res = bsl_r(t55, t53, res);
			live = live & !t55;
		}
	}
	if any_n(&live) {
		let t56 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
		x6 = ia541472ef2e68ac1(l, lid0, live, t56, x3, x4);
		sta_u32_n(x1, live, x5);
		let t57 = splat_n(4294967295u32);
		let t58 = ceq_r(x6, t57);
		let t59 = live & t58;
		{
			res = bsl_r(t59, t57, res);
			live = live & !t59;
		}
		if any_n(&live) {
			let t60 = splat_n(55296u32);
			let t61 = cge_r(x6, t60);
			let t62 = splat_n(56320u32);
			let t63 = clt_r(x6, t62);
			let t64 = t61 & t63;
			let t65 = splat_n(1u32);
			let t66 = x5 + t65;
			let t67 = x0 + splat64_n(12u64);
			let t68: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(12u64 as u64 as usize));
			let t69 = ldj_u32_n(|j| (t68[j] as *const u8) as *const u8);
			let t70 = clt_r(t66, t69);
			let t71 = t64 & t70;
			let t72 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
			let t73: R<2> = lo_n(x5);
			let t74 = t72 + cat_w_n(t73, Z2);
			let t75 = addrs_w_n(t74, live);
			let t76 = ldj_u8_n(|j| (t75[j] as *const u8) as *const u8);
			let t77 = splat_n(92i32 as u32);
			let t78 = ceq_r(t76, t77);
			let t79 = t71 & t78;
			let t80 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
			let t81 = x5 + t65;
			let t82: R<2> = lo_n(t81);
			let t83 = t80 + cat_w_n(t82, Z2);
			let t84 = addrs_w_n(t83, live);
			let t85 = ldj_u8_n(|j| (t84[j] as *const u8) as *const u8);
			let t86 = splat_n(117i32 as u32);
			let t87 = ceq_r(t85, t86);
			let t88 = t79 & t87;
			let t89 = live & t88;
			if any_n(&t89) {
				let t90 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
				let t91 = splat_n(2u32);
				let t92 = x5 + t91;
				let t93 = x0 + splat64_n(12u64);
				let t94: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(12u64 as u64 as usize));
				let t95 = ldj_u32_n(|j| (t94[j] as *const u8) as *const u8);
				x7 = i678da9e51b2a9f71(l, lid0, t89, t90, t92, t95, 4u32);
				let t96 = ceq_r(x7, t57);
				let mut t97 = Z2;
				let t98 = t89 & t96;
				let t99 = t89 & !t96;
				{
					t97 = bsl_r(t98, t57, t97);
				}
				if any_n(&t99) {
					let t100 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
					let t101 = x5 + t91;
					let t102: R<2>;
					let t103 = bits_n(&t99);
					if t103.count_ones() <= 2 {
						let t104 = words4(t100);
						let t105 = words2(t101);
						let t106 = words2(x7);
						let mut t107 = [0u32; 8];
						let mut t108 = t103;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = splat64_n((((t104[8 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8) as usize as u64);
							let t110 = splat_n(t105[j]);
							let t111 = splat_n(t106[j]);
							let t112 = ia541472ef2e68ac1(l, lid0, splat_n(u32::MAX), t109, t110, t111);
							t107[j] = vgetq_lane_u32::<0>(t112[0]);
						}
						t102 = regs2(t107);
					} else {
						t102 = ia541472ef2e68ac1(l, lid0, t99, t100, t101, x7);
					}
					t97 = bsl_r(t99, t102, t97);
				}
				x8 = t97;
				let t113 = cge_r(x8, t62);
				let t114 = splat_n(57344u32);
				let t115 = clt_r(x8, t114);
				let t116 = t113 & t115;
				let t117 = t89 & t116;
				if any_n(&t117) {
					sta_u32_n(x1, t117, x7);
					let t118 = x6 - t60;
					let t119: R<2> = R(core::array::from_fn(|r| vshlq_u32(t118[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t120 = splat_n(65536u32);
					let t121 = t120 + t119;
					let t122 = x8 - t62;
					let t123 = t121 + t122;
					res = bsl_r(t117, t123, res);
					live = live & !t117;
				}
			}
			if any_n(&live) {
				let t124 = i87c4c6a6821a6a4b(l, lid0, live, x6);
				let mut t125 = Z2;
				let t126 = live & t124;
				let t127 = live & !t124;
				{
					t125 = bsl_r(t126, x6, t125);
				}
				{
					t125 = bsl_r(t127, t57, t125);
				}
				res = bsl_r(live, t125, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `cache_reindex`.
pub(super) unsafe fn ic90e6685b1c9da39(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x5] = [Z2; 3];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = i8dd717812c135b39(l, lid0, live, x0);
	let t1 = !t0;
	let t2 = live & t1;
	{
		live = live & !t2;
	}
	if any_n(&live) {
		let t3 = i2e498b993849e592(l, lid0, live, x0);
		let t4 = splat_n(2u32);
		x1 = t4 * t3;
		let t5 = x0 + splat64_n(352u64);
		let t6 = addrs_w_n(t5, live);
		let t7 = ldj_u64_n(|j| (t6[j] as *const u8) as *const u8);
		let t8: R<2> = lo_n(t7);
		let t9 = splat_n(384u32);
		x2 = t9 + t8;
		let t10 = splat_n(16u32);
		let t11 = cgt_r(x1, t10);
		let mut t12 = Z2;
		let t13 = live & t11;
		let t14 = live & !t11;
		{
			t12 = bsl_r(t13, x1, t12);
		}
		{
			t12 = bsl_r(t14, t10, t12);
		}
		x1 = t12;
		let t15: R<2> = lo_n(x2);
		let t16 = x0 + cat_w_n(t15, Z2);
		let t17 = Z2;
		sta_u32_n(t16, live, t17);
		let t18 = splat_n(4u32);
		let t19 = x2 + t18;
		let t20: R<2> = lo_n(t19);
		let t21 = x0 + cat_w_n(t20, Z2);
		let t22 = splat_n(5u32);
		sta_u32_n(t21, live, t22);
		x3 = 0u32;
		loop {
			if !(x3 < 4u32) { break; }
			let t23: R<2> = lo_n(x2);
			let t24 = x0 + cat_w_n(t23, Z2);
			let t25 = t24 + splat64_n(8u64);
			let t26 = t25 + splat64_n(2u32.wrapping_mul(x3) as u64);
			let t27 = splat_n(0u16 as u32);
			sta_u16_n(t26, live, t27);
			let t28 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t29 = splat_n(24u32);
		let t30 = x2 + t29;
		let t31: R<2> = lo_n(t30);
		let t32 = x0 + cat_w_n(t31, Z2);
		sta_u32_n(t32, live, x1);
		let t33 = splat_n(28u32);
		let t34 = x2 + t33;
		let t35: R<2> = lo_n(t34);
		let t36 = x0 + cat_w_n(t35, Z2);
		sta_u32_n(t36, live, t17);
		x4 = 0u32;
		let mut t37 = live;
		loop {
			let t38 = splat_n(x4);
			let t39 = clt_r(t38, x1);
			t37 = t37 & t39;
			if !any_n(&t37) { break; }
			let t40 = splat_n(32u32);
			let t41 = x2 + t40;
			let t42 = splat_n(4u32.wrapping_mul(x4));
			let t43 = t41 + t42;
			let t44: R<2> = lo_n(t43);
			let t45 = x0 + cat_w_n(t44, Z2);
			sta_u32_n(t45, t37, t17);
			let t46 = t37 & live;
			let t47 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t48 = splat_n(32u32);
		let t49 = x2 + t48;
		let t50 = t18 * x1;
		let t51 = t49 + t50;
		let t52 = t51 - t9;
		let t53 = x0 + splat64_n(352u64);
		let t54 = cat_w_n(lo_n(t52), Z2);
		sta_u64_n(t53, live, t54);
		let t55 = x0 + splat64_n(360u64);
		let t56 = cat_w_n(lo_n(x2), Z2);
		sta_u64_n(t55, live, t56);
		let t57 = x0 + splat64_n(368u64);
		let t58 = splat64_n(0u64);
		sta_u64_n(t57, live, t58);
		x5 = t9;
		let mut t59 = live;
		loop {
			let t60 = clt_r(x5, x2);
			t59 = t59 & t60;
			if !any_n(&t59) { break; }
			let t61 = x5 + t18;
			let t62: R<2> = lo_n(t61);
			let t63 = x0 + cat_w_n(t62, Z2);
			let t64 = addrs_w_n(t63, t59);
			let t65 = ldj_u32_n(|j| (t64[j] as *const u8) as *const u8);
			let t66 = cle_r(t65, t18);
			let t67: R<2> = lo_n(x5);
			let t68 = x0 + cat_w_n(t67, Z2);
			let t69 = addrs_w_n(t68, t59);
			let t70 = ldj_u32_n(|j| (t69[j] as *const u8) as *const u8);
			let t71 = splat_n(4294967295u32);
			let t72 = cne_r(t70, t71);
			let t73 = t66 & t72;
			let t74 = t59 & t73;
			{
				i80d8b1bcbe3525f0(l, lid0, t74, x0, x5);
			}
			let t75 = t59 & live;
			x5 = if7119c1da252f8a5(l, lid0, t75, x0, x5);
		}
	}
}

/// `text_len`.
pub(super) unsafe fn ic91e69e09c6de9ff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x1 = splat_n(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i004f2ce6f62efcdd(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat_n(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any_n(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `rows_rel`.
#[inline]
pub(super) unsafe fn icb5ef88dc7db2250(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(336u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	res = lo_n(t2);
	return res;
}

/// `sk_end_few`.
pub(super) unsafe fn icb8a892a71324a9e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u64) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z8; 3];
	let mut x3 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	x4 = lo(t1);
	x5 = i49c910f5b3ad1f9e(l, lid0, live, x1);
	x6 = i49c910f5b3ad1f9e(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		let t2 = splat(x7);
		let t3 = clt_r(t2, x4);
		let t4 = t3 & live;
		if !any(&t4) { break; }
		let t5 = x0 + splat64(1360u64);
		let t6 = t5 + splat64((x7 as u64).wrapping_mul(16u64));
		let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
		let t8 = lda_u64(t7, live);
		let t9 = ge64s(t8, x3);
		let t10 = x5 & t9;
		let t11 = x0 + splat64(1360u64);
		let t12 = t11 + splat64((x7 as u64).wrapping_mul(16u64));
		let t13 = t12 + splat64(0u64.wrapping_mul(8u64));
		let t14 = lda_u64(t13, live);
		let t15 = t14 - x3;
		let t16 = lt64s(t15, splat64(4096i64 as u64));
		x5 = t10 & t16;
		let t17 = live & x6;
		let mut t18: R<8> = x6;
		if any(&t17) {
			let t19 = x0 + splat64(1360u64);
			let t20 = t19 + splat64((x7 as u64).wrapping_mul(16u64));
			let t21 = t20 + splat64(0u64.wrapping_mul(8u64));
			let t22 = lda_u64(t21, t17);
			let t23 = i49c910f5b3ad1f9e(l, lid0, t17, t22);
			t18 = bsl_r(t17, t23, t18);
		}
		x6 = t18;
		let t24 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t25 = x5 & live;
	if any(&t25) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			let t26 = x0 + splat64(2384u64);
			let t27 = t26 + splat64((x8 as u64).wrapping_mul(4u64));
			let t28 = Z8;
			sta_u32(t27, live, t28);
			let t29 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t30 = x0 + splat64(24u64);
		sta_u64(t30, live, x3);
		let t31 = x0 + splat64(32u64);
		let t32 = splat64(0u64);
		sta_u64(t31, live, t32);
		let t33 = x0 + splat64(40u64);
		sta_u64(t33, live, t32);
		x9 = 0u32;
		loop {
			let t34 = splat(x9);
			let t35 = clt_r(t34, x4);
			let t36 = t35 & live;
			if !any(&t36) { break; }
			let t37 = x0 + splat64(32u64);
			let t38 = lda_u64(t37, live);
			let t39 = x0 + splat64(1360u64);
			let t40 = t39 + splat64((x9 as u64).wrapping_mul(16u64));
			let t41 = t40 + splat64(1u64.wrapping_mul(8u64));
			let t42 = lda_u64(t41, live);
			let t43 = lt64s(splat64(0i64 as u64), t42);
			let mut t44 = Z8;
			let t45 = live & t43;
			let t46 = live & !t43;
			{
				let t47 = splat(1u32);
				t44 = bsl_r(t45, t47, t44);
			}
			{
				let t48 = Z8;
				t44 = bsl_r(t46, t48, t44);
			}
			let t49: R<8> = lo(t44);
			let t50 = t38 + cat_w(t49, Z8);
			sta_u64(t37, live, t50);
			let t51 = x0 + splat64(1360u64);
			let t52 = t51 + splat64((x9 as u64).wrapping_mul(16u64));
			let t53 = t52 + splat64(1u64.wrapping_mul(8u64));
			let t54 = lda_u64(t53, live);
			let t55: R<8> = lo(t54);
			let t56 = x0 + splat64(2384u64);
			let t57 = x0 + splat64(1360u64);
			let t58 = t57 + splat64((x9 as u64).wrapping_mul(16u64));
			let t59 = t58 + splat64(0u64.wrapping_mul(8u64));
			let t60 = lda_u64(t59, live);
			let t61 = t60 - x3;
			let t62: R<8> = lo(t61);
			let t63: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t62[r])));
			let t64: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t62[r])));
			let t65 = cat_w(t63, t64);
			let t66 = t56 + t65;
			sta_u32(t66, live, t55);
			let t67 = x0 + splat64(40u64);
			let t68 = lda_u64(t67, live);
			let t69 = x0 + splat64(1360u64);
			let t70 = t69 + splat64((x9 as u64).wrapping_mul(16u64));
			let t71 = t70 + splat64(1u64.wrapping_mul(8u64));
			let t72 = lda_u64(t71, live);
			let t73 = x0 + splat64(1360u64);
			let t74 = t73 + splat64((x9 as u64).wrapping_mul(16u64));
			let t75 = t74 + splat64(1u64.wrapping_mul(8u64));
			let t76 = lda_u64(t75, live);
			let t77 = t72 * t76;
			let t78 = t68 + t77;
			sta_u64(t67, live, t78);
			let t79 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t80 = i24eb667f32a55013(l, lid0, live, x0, x1, x2);
		let t81 = x0 + splat64(8u64);
		let t82 = splat64(1u64);
		sta_u64(t81, live, t82);
		let t83 = x0 + splat64(16u64);
		let t84 = splat64(18446744073709551615u64);
		sta_u64(t83, live, t84);
	} else {
		let t85 = x6 & live;
		if any(&t85) {
			i03b0e80c1ba447e1(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				let t86 = splat(x10);
				let t87 = clt_r(t86, x4);
				let t88 = t87 & live;
				if !any(&t88) { break; }
				let t89 = x0 + splat64(1360u64);
				let t90 = t89 + splat64((x10 as u64).wrapping_mul(16u64));
				let t91 = t90 + splat64(0u64.wrapping_mul(8u64));
				let t92 = lda_u64(t91, live);
				let t93 = x0 + splat64(1360u64);
				let t94 = t93 + splat64((x10 as u64).wrapping_mul(16u64));
				let t95 = t94 + splat64(1u64.wrapping_mul(8u64));
				let t96 = lda_u64(t95, live);
				i76d9df8845de5692(l, lid0, live, x0, t92, t96);
				let t97 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t98 = iea88410a21df8653(l, lid0, live, x0, x1, x2);
		} else {
			i0413707e344e4ec6(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				let t99 = splat(x11);
				let t100 = clt_r(t99, x4);
				let t101 = t100 & live;
				if !any(&t101) { break; }
				let t102 = x0 + splat64(1360u64);
				let t103 = t102 + splat64((x11 as u64).wrapping_mul(16u64));
				let t104 = t103 + splat64(0u64.wrapping_mul(8u64));
				let t105 = lda_u64(t104, live);
				let t106 = x0 + splat64(1360u64);
				let t107 = t106 + splat64((x11 as u64).wrapping_mul(16u64));
				let t108 = t107 + splat64(1u64.wrapping_mul(8u64));
				let t109 = lda_u64(t108, live);
				i8e891b5dd652c2e4(l, lid0, live, x0, t105, t109);
				let t110 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t111 = splat64(x2);
			i8e891b5dd652c2e4(l, lid0, live, x0, x1, t111);
			id9d1d6a7dbdbe4aa(l, lid0, live, x0);
		}
	}
}

/// `replace_rows_replace_inner`.
pub(super) unsafe fn icb91d4d14c161b2e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x16: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [Z8; 8];
	let [mut x17, mut x18] = [Z16; 2];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x16 = x15_0 as u32;
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = splat(u32::MAX);
	let t19 = n32(t18, 0);
	let t20 = if any_n(&t19) { ifa34a76351e5b729(l, lid0, t19, n64(t16, 0), n32(t17, 0)) } else { Z4 };
	let t21 = n32(t18, 1);
	let t22 = if any_n(&t21) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t21, n64(t16, 1), n32(t17, 1)) } else { Z4 };
	let t23 = n32(t18, 2);
	let t24 = if any_n(&t23) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t23, n64(t16, 2), n32(t17, 2)) } else { Z4 };
	let t25 = n32(t18, 3);
	let t26 = if any_n(&t25) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t25, n64(t16, 3), n32(t17, 3)) } else { Z4 };
	x17 = j64([t20, t22, t24, t26]);
	let t27 = addrs_w(x17, splat(u32::MAX));
	let t28 = splat64(arg0 as usize as u64);
	let t29 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t30 = splat(u32::MAX);
	let t31 = n32(t30, 0);
	let t32 = if any_n(&t31) { ifa34a76351e5b729(l, lid0, t31, n64(t28, 0), n32(t29, 0)) } else { Z4 };
	let t33 = n32(t30, 1);
	let t34 = if any_n(&t33) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t33, n64(t28, 1), n32(t29, 1)) } else { Z4 };
	let t35 = n32(t30, 2);
	let t36 = if any_n(&t35) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t35, n64(t28, 2), n32(t29, 2)) } else { Z4 };
	let t37 = n32(t30, 3);
	let t38 = if any_n(&t37) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t37, n64(t28, 3), n32(t29, 3)) } else { Z4 };
	x18 = j64([t32, t34, t36, t38]);
	let t39 = addrs_w(x18, splat(u32::MAX));
	x19 = i112ab5d1cad8a56e(l, lid0, splat(u32::MAX), x17);
	x20 = t0;
	x21 = x9;
	let mut t40 = live;
	loop {
		let t41 = iota(x21);
		let t42 = clt_r(t41, x19);
		t40 = t40 & t42;
		if !any(&t40) { break; }
		let t43 = splat64(0u64);
		let t44 = n32(t40, 0);
		let t45 = if any_n(&t44) { i71d4a12f6383dcb0(l, lid0, t44, arg0, x16, n64(x17, 0), n32(t41, 0), x15_8, x15_12, n64(t43, 0), n32(t0, 0)) } else { Z2 };
		let t46 = n32(t40, 1);
		let t47 = if any_n(&t46) { i71d4a12f6383dcb0(l, lid0.wrapping_add(8u32), t46, arg0, x16, n64(x17, 1), n32(t41, 1), x15_8, x15_12, n64(t43, 1), n32(t0, 1)) } else { Z2 };
		let t48 = n32(t40, 2);
		let t49 = if any_n(&t48) { i71d4a12f6383dcb0(l, lid0.wrapping_add(16u32), t48, arg0, x16, n64(x17, 2), n32(t41, 2), x15_8, x15_12, n64(t43, 2), n32(t0, 2)) } else { Z2 };
		let t50 = n32(t40, 3);
		let t51 = if any_n(&t50) { i71d4a12f6383dcb0(l, lid0.wrapping_add(24u32), t50, arg0, x16, n64(x17, 3), n32(t41, 3), x15_8, x15_12, n64(t43, 3), n32(t0, 3)) } else { Z2 };
		let t52 = j32([t45, t47, t49, t51]);
		let t53 = x20 + t52;
		x20 = bsl_r(t40, t53, x20);
		let t54 = t40 & live;
		x21 = x21.wrapping_add(x10);
	}
	let t55 = i72356638ef934b81(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t55);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t56 = iota(x9);
		let t57 = ceq_r(t56, t0);
		let t58 = live & t57;
		{
			let t59 = n32(t58, 0);
			let t60 = if any_n(&t59) { ic0778d64833c1562(l, lid0, t59, n64(x18, 0), n32(x20, 0)) } else { Z2 };
			let t61 = n32(t58, 1);
			let t62 = if any_n(&t61) { ic0778d64833c1562(l, lid0.wrapping_add(8u32), t61, n64(x18, 1), n32(x20, 1)) } else { Z2 };
			let t63 = n32(t58, 2);
			let t64 = if any_n(&t63) { ic0778d64833c1562(l, lid0.wrapping_add(16u32), t63, n64(x18, 2), n32(x20, 2)) } else { Z2 };
			let t65 = n32(t58, 3);
			let t66 = if any_n(&t65) { ic0778d64833c1562(l, lid0.wrapping_add(24u32), t65, n64(x18, 3), n32(x20, 3)) } else { Z2 };
			let t67 = j32([t60, t62, t64, t66]);
			let t68 = bits(&t58);
			if t68 != 0 {
			    let j = 31 - t68.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t67)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x23 = t0;
	x24 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = splat(x24);
		let t71 = clt_r(t70, x19);
		t69 = t69 & t71;
		if !any(&t69) { break; }
		x25 = x9.wrapping_add(x24);
		let t72 = iota(x25);
		let t73 = clt_r(t72, x19);
		let mut t74 = Z8;
		let t75 = t69 & t73;
		let t76 = t69 & !t73;
		if any(&t75) {
			let t77 = splat64(0u64);
			let t78 = n32(t75, 0);
			let t79 = if any_n(&t78) { i71d4a12f6383dcb0(l, lid0, t78, arg0, x16, n64(x17, 0), n32(t72, 0), x15_8, x15_12, n64(t77, 0), n32(t0, 0)) } else { Z2 };
			let t80 = n32(t75, 1);
			let t81 = if any_n(&t80) { i71d4a12f6383dcb0(l, lid0.wrapping_add(8u32), t80, arg0, x16, n64(x17, 1), n32(t72, 1), x15_8, x15_12, n64(t77, 1), n32(t0, 1)) } else { Z2 };
			let t82 = n32(t75, 2);
			let t83 = if any_n(&t82) { i71d4a12f6383dcb0(l, lid0.wrapping_add(16u32), t82, arg0, x16, n64(x17, 2), n32(t72, 2), x15_8, x15_12, n64(t77, 2), n32(t0, 2)) } else { Z2 };
			let t84 = n32(t75, 3);
			let t85 = if any_n(&t84) { i71d4a12f6383dcb0(l, lid0.wrapping_add(24u32), t84, arg0, x16, n64(x17, 3), n32(t72, 3), x15_8, x15_12, n64(t77, 3), n32(t0, 3)) } else { Z2 };
			let t86 = j32([t79, t81, t83, t85]);
			t74 = bsl_r(t75, t86, t74);
		}
		{
			t74 = bsl_r(t76, t0, t74);
		}
		x26 = t74;
		let t87 = i3ebf1609fc7aaec5(l, lid0, t69, x26, x9, x10, arg8);
		let t88 = iota(0u32);
		let t89 = ix_on(t69, t88);
		x27_0 = ld_u32((t87.as_ptr() as *const u8) as *const u8, t89, 8);
		let t90 = ix_on(t69, t88);
		x27_4 = ld_u32((t87.as_ptr() as *const u8).wrapping_add(4) as *const u8, t90, 8);
		let t91 = cne_r(x26, t0);
		let t92 = splat(if x22 != 4294967295u32 { u32::MAX } else { 0 });
		let t93 = t91 & t92;
		let t94 = t69 & t93;
		if any(&t94) {
			let t95 = splat(x22);
			let t96 = t95 + x23;
			let t97 = t96 + x27_0;
			let t98 = n32(t94, 0);
			let t99 = if any_n(&t98) { i77df325e611dc04e(l, lid0, t98, arg0, x16, n64(x17, 0), n32(t72, 0), x15_8, x15_12, n64(x18, 0), n32(t97, 0)) } else { Z2 };
			let t100 = n32(t94, 1);
			let t101 = if any_n(&t100) { i77df325e611dc04e(l, lid0.wrapping_add(8u32), t100, arg0, x16, n64(x17, 1), n32(t72, 1), x15_8, x15_12, n64(x18, 1), n32(t97, 1)) } else { Z2 };
			let t102 = n32(t94, 2);
			let t103 = if any_n(&t102) { i77df325e611dc04e(l, lid0.wrapping_add(16u32), t102, arg0, x16, n64(x17, 2), n32(t72, 2), x15_8, x15_12, n64(x18, 2), n32(t97, 2)) } else { Z2 };
			let t104 = n32(t94, 3);
			let t105 = if any_n(&t104) { i77df325e611dc04e(l, lid0.wrapping_add(24u32), t104, arg0, x16, n64(x17, 3), n32(t72, 3), x15_8, x15_12, n64(x18, 3), n32(t97, 3)) } else { Z2 };
			let t106 = j32([t99, t101, t103, t105]);
		}
		x23 = x23 + x27_4;
		let t107 = t69 & live;
		x24 = x24.wrapping_add(x10);
	}
}

/// `work_of`.
pub(super) unsafe fn icbb0833934d4103a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 64]; 32] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [Z8; 14];
	let mut x2_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = splat(552u32);
	let t1 = ie4f5d4d282b5e53d(l, lid0, live, t0);
	let t2: R<8> = lo(t1);
	x2_0 = x0 + cat_w(t2, Z8);
	let t3 = addrs_w(x2_0, live);
	x2_8 = x1;
	let t4 = splat(64u32);
	let t5 = x1 + t4;
	let t6 = splat(1u32);
	let t7 = t5 - t6;
	x2_12 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat(4u32);
	let t9 = t8 * x1;
	let t10 = x3 + t9;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = t8 * x1;
	let t12 = x3 + t11;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = t8 * x1;
	let t14 = x3 + t13;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = x2_12 + t6;
	let t16 = t8 * t15;
	let t17 = x3 + t16;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = x2_12 + t6;
	let t19 = t8 * t18;
	let t20 = x3 + t19;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = t8 * x1;
	let t22 = x3 + t21;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = t8 * x1;
	let t24 = x3 + t23;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = t8 * x1;
	let t26 = x3 + t25;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = x1 + t6;
	let t28 = t8 * t27;
	let t29 = x3 + t28;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = t8 * x1;
	let t31 = x3 + t30;
	x3 = ie4f5d4d282b5e53d(l, lid0, live, t31);
	x2_56 = x3;
	let mut t32 = [[0u8; 64]; 32];
	let t33 = words16(x2_0);
	let t34 = words8(x2_8);
	let t35 = words8(x2_12);
	let t36 = words8(x2_16);
	let t37 = words8(x2_20);
	let t38 = words8(x2_24);
	let t39 = words8(x2_28);
	let t40 = words8(x2_32);
	let t41 = words8(x2_36);
	let t42 = words8(x2_40);
	let t43 = words8(x2_44);
	let t44 = words8(x2_48);
	let t45 = words8(x2_52);
	let t46 = words8(x2_56);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t33[32 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t46[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

