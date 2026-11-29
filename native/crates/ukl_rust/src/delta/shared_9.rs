//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `order_open_inner`.
pub(super) unsafe fn i8066a6af5dc0ffe0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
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
		let t10 = ic4934a6e03851c49(l, lid0, live, arg0, arg1, arg2);
		let t11 = words2(live);
		for j in 0..8 { if t11[j] != 0 { core::ptr::copy(((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 128); } }
		let t12 = splat64_n(arg0 as usize as u64);
		let t13 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifa34a76351e5b729(l, lid0, live, t12, t13);
		let t14 = addrs_w_n(x11, live);
		let t15 = iota_n(0u32);
		let t16 = ix_on_n(live, t15);
		let t17 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *const u8, t16, 128);
		let t18 = ix_on_n(live, t15);
		let t19 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t18, 128);
		let t20 = splat_n(4u32);
		let t21 = t20 * t19;
		let t22 = t17 + t21;
		let t23 = i9e268f55539027ac(l, lid0, live, x11);
		let t24 = t22 + t23;
		let t25 = cat_w_n(lo_n(t24), Z2);
		let t26 = i94690c4697a53d62(l, lid0, live, arg5, 1u32, t25);
		let t27 = !t26;
		let t28 = live & t27;
		{
			live = live & !t28;
		}
		if any_n(&live) {
			ic90e6685b1c9da39(l, lid0, live, x11);
			let t29 = ic4934a6e03851c49(l, lid0, live, arg0, arg1, arg2);
			let t30 = words2(live);
			for j in 0..8 { if t30[j] != 0 { core::ptr::copy(((t29.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 128); } }
			let t31 = ix_on_n(live, t15);
			let t32 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t31, 128);
			let t33 = ix_on_n(live, t15);
			let t34 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t33, 128);
			let t35: R<2> = lo_n(t34);
			let t36 = x11 + cat_w_n(t35, Z2);
			sta_u32_n(t36, live, t32);
			let t37 = ix_on_n(live, t15);
			let t38 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t37, 128);
			let t39 = ix_on_n(live, t15);
			let t40 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t39, 128);
			let t41 = t40 + t20;
			let t42: R<2> = lo_n(t41);
			let t43 = x11 + cat_w_n(t42, Z2);
			sta_u32_n(t43, live, t38);
			x12 = 0u32;
			loop {
				if !(x12 < 4u32) { break; }
				let t44 = ix_on_n(live, t15);
				let t45 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x12 as u64).wrapping_mul(4u64) as usize) as *const u8, t44, 128);
				let t46: R<2> = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(65535))));
				let t47 = ix_on_n(live, t15);
				let t48 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t47, 128);
				let t49: R<2> = lo_n(t48);
				let t50 = x11 + cat_w_n(t49, Z2);
				let t51 = t50 + splat64_n(8u64);
				let t52 = t51 + splat64_n(2u32.wrapping_mul(x12) as u64);
				sta_u16_n(t52, live, t46);
				let t53 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t54 = ix_on_n(live, t15);
			let t55 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t54, 128);
			let t56 = ix_on_n(live, t15);
			let t57 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t56, 128);
			let t58 = splat_n(24u32);
			let t59 = t57 + t58;
			let t60: R<2> = lo_n(t59);
			let t61 = x11 + cat_w_n(t60, Z2);
			sta_u32_n(t61, live, t55);
			let t62 = ix_on_n(live, t15);
			let t63 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t62, 128);
			let t64 = ix_on_n(live, t15);
			let t65 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t64, 128);
			let t66 = splat_n(28u32);
			let t67 = t65 + t66;
			let t68: R<2> = lo_n(t67);
			let t69 = x11 + cat_w_n(t68, Z2);
			sta_u32_n(t69, live, t63);
			let t70 = ix_on_n(live, t15);
			let t71 = ld_u32_n((x10.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t70, 128);
			ic66565b5efda0513(l, lid0, live, x11, t71);
		}
	}
}

/// `cache_index_one`.
pub(super) unsafe fn i80d8b1bcbe3525f0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [Z2; 4];
	let mut live = k;
	if !any_n(&live) { return; }
	x2 = i2e498b993849e592(l, lid0, live, x0);
	x3 = i7b205f68b77f993c(l, lid0, live, x0);
	let t0 = splat_n(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo_n(t1);
	let t3 = x0 + cat_w_n(t2, Z2);
	let t4 = addrs_w_n(t3, live);
	x4 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t5 = i8ac7905fbc8f6ba6(l, lid0, live, x0, x1, x6);
		let t6 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		x5[t6] = bsl_r(live, t5, x5[t6]);
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t8: R<2> = lo_n(x1);
	let t9 = x0 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	let t11 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t12 = i98b638a5495a07ea(l, lid0, live, t11, x4, &mut x5);
	let t13 = splat_n(1u32);
	let t14 = x2 - t13;
	x7 = t12 & t14;
	let mut t15 = live;
	loop {
		let t16 = bits_n(&t15);
		if t16.count_ones() <= 2 {
			let mut t17 = t16;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = words4(x0);
				let mut x0_j: *const u8 = ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8;
				let t19 = words2(x2);
				let mut x2_j: u32 = t19[j];
				let t20 = words2(x3);
				let mut x3_j: u32 = t20[j];
				let t21 = words2(x7);
				let mut x7_j: u32 = t21[j];
				loop {
					if !((x0_j.wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2_j.wrapping_sub(1u32);
				}
				let mut t22 = words2(x7);
				t22[j] = x7_j as u32;
				x7 = regs2(t22);
			}
			break;
		}
		let t23 = t0 * x7;
		let t24 = x3 + t23;
		let t25: R<2> = lo_n(t24);
		let t26 = x0 + cat_w_n(t25, Z2);
		let t27 = addrs_w_n(t26, t15);
		let t28 = ldj_u32_n(|j| (t27[j] as *const u8) as *const u8);
		let t29 = Z2;
		let t30 = cne_r(t28, t29);
		t15 = t15 & t30;
		if !any_n(&t15) { break; }
		let t31 = x7 + t13;
		let t32 = x2 - t13;
		let t33 = t31 & t32;
		x7 = bsl_r(t15, t33, x7);
	}
	let t34 = t0 * x7;
	let t35 = x3 + t34;
	let t36: R<2> = lo_n(t35);
	let t37 = x0 + cat_w_n(t36, Z2);
	sta_u32_n(t37, live, x1);
	let t38 = x0 + splat64_n(368u64);
	let t39 = addrs_w_n(t38, live);
	let t40 = ldj_u64_n(|j| (t39[j] as *const u8) as *const u8);
	let t41 = t40 + splat64_n(1u64);
	let t42 = x0 + splat64_n(368u64);
	sta_u64_n(t42, live, t41);
}

/// `ukl_word_at`.
#[inline]
pub(super) unsafe fn i810dc434f69899c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = x0 + x1;
	return res;
}

/// `consolidate_seal_items_inner`.
pub(super) unsafe fn i81a18a6f58ecac36(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(i45687c8a530cd5f2(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i45687c8a530cd5f2(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i45687c8a530cd5f2(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i45687c8a530cd5f2(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `clif_rows_at`.
pub(super) unsafe fn i829078b6d3fdf0d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: u32) -> R<4> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let [mut x4, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x4 = splat64_n(0u64);
	x5 = Z2;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t0 = x4 + splat64_n(8u64);
	let t1 = x0 + t0;
	let t2 = addrs_w_n(t1, live);
	x7 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	let t3 = splat_n(x6);
	x8 = i7dcf4d531fbced04(l, lid0, live, x0, x4, t3);
	x9 = i5dccb7c04b478c01(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
pub(super) unsafe fn i82db172713f8779d(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i6faf95624718c2a6(l, lid0, live, arg0, x2);
	res = i5666b9a2c516bdc8(l, lid0, live, t0);
	return res;
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn i82ed823815bc9df4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t32 = i664ac232a0ea22b6(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = live & t33;
		if any_n(&t34) {
			i8f4ac4d59dc4179b(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
			i27e8ba0737ec0c14(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
		}
		let t35 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t36 = ix_on_n(live, t14);
		let t37 = ld_u32_n((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = t37 * t38;
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any_n(&t41) {
			let t42 = ic54027f278cd81cb(l, lid0, t41, t10.as_ptr() as *const u8, 0u32, x12);
			i3aca6b5c7d672de9(l, lid0, t41, x12, t31.as_ptr() as *const u8, 0u32, t42.as_ptr() as *const u8, 0u32, x9);
		}
	}
}

/// `ukl_ld_window`.
pub(super) unsafe fn i8340bdf82868be66(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32) -> R<16> {
	let mut x4 = Z8;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = x0 + x1;
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), Z8);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = x0 + x1;
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), Z8);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = x0 + x1;
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), Z8);
		return res;
	}
	let t7 = x0 + x1;
	let t8 = x0 + x1;
	let t9 = splat(7u32);
	let t10 = lo(t8) & t9;
	let t11: R<8> = lo(t10);
	x3 = t7 - cat_w(t11, Z8);
	let t12 = addrs_w(x3, live);
	let t13 = x0 + x1;
	let t14 = lo(t13) & t9;
	let t15 = splat(8u32);
	x4 = t14 * t15;
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: R<8> = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = Z8;
	let t19 = cne_r(x4, t18);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21 = x4 + t20;
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = t19 & t23;
	let mut t25 = Z16;
	let t26 = live & t24;
	let t27 = live & !t24;
	{
		let t28 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t29: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = t22 - x4;
		let t32: R<8> = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = x5 | t33;
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `part_at`.
pub(super) unsafe fn i849609501dece698(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 24]; 8] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 64);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u32_n(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat_n(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo_n(t7);
	let t9 = t2 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	x2_0 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t11 = ix_on_n(live, t0);
	let t12 = ld_u64_n(x0b as *const u8, t11, 64);
	let t13 = ix_on_n(live, t0);
	let t14 = ld_u32_n(x0b.wrapping_add(56u64 as usize) as *const u8, t13, 64);
	let t15 = splat_n(1u32);
	let t16 = x1 + t15;
	let t17 = t5 * t16;
	let t18 = t14 + t17;
	let t19: R<2> = lo_n(t18);
	let t20 = t12 + cat_w_n(t19, Z2);
	let t21 = addrs_w_n(t20, live);
	x2_4 = ldj_u32_n(|j| (t21[j] as *const u8) as *const u8);
	let t22 = ix_on_n(live, t0);
	let t23 = ld_u64_n(x0b as *const u8, t22, 64);
	let t24 = ix_on_n(live, t0);
	let t25 = ld_u32_n(x0b.wrapping_add(48u64 as usize) as *const u8, t24, 64);
	let t26 = t5 * x2_0;
	let t27 = t25 + t26;
	let t28: R<2> = lo_n(t27);
	let t29 = t23 + cat_w_n(t28, Z2);
	let t30 = addrs_w_n(t29, live);
	x2_8 = ldj_u32_n(|j| (t30[j] as *const u8) as *const u8);
	let t31 = ix_on_n(live, t0);
	let t32 = ld_u64_n(x0b as *const u8, t31, 64);
	let t33 = ix_on_n(live, t0);
	let t34 = ld_u32_n(x0b.wrapping_add(48u64 as usize) as *const u8, t33, 64);
	let t35 = t5 * x2_4;
	let t36 = t34 + t35;
	let t37: R<2> = lo_n(t36);
	let t38 = t32 + cat_w_n(t37, Z2);
	let t39 = addrs_w_n(t38, live);
	let t40 = ldj_u32_n(|j| (t39[j] as *const u8) as *const u8);
	x2_12 = t40 - x2_8;
	let t41 = x2_4 - x2_0;
	x2_16 = t41 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t42 = [[0u8; 24]; 8];
	let t43 = words2(x2_0);
	let t44 = words2(x2_4);
	let t45 = words2(x2_8);
	let t46 = words2(x2_12);
	let t47 = words2(x2_16);
	let t48 = words2(x2_20);
	for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t43[j]); (t42[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t42[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t47[j]); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t48[j]); }
	for j in 0..8 { { res[j] = (((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `atoms_of`.
pub(super) unsafe fn i84e0213af4163bf1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any_n(&live) { return res; }
	x1_0 = splat64_n((0usize as *const u8) as usize as u64);
	let t0 = addrs_w_n(x1_0, live);
	x1_8 = splat64_n(0u64);
	x1_0 = x0;
	let t1 = addrs_w_n(x1_0, live);
	let t2 = x0 + splat64_n(40u64);
	let t3 = addrs_w_n(t2, live);
	x1_8 = ldj_u64_n(|j| (t3[j] as *const u8) as *const u8);
	let mut t4 = [[0u8; 16]; 8];
	let t5 = words4(x1_0);
	let t6 = words4(x1_8);
	for j in 0..8 { (t4[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8); (t4[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t6[8 + j] as u64) << 32 | t6[j] as u64); }
	for j in 0..8 { { res[j] = (((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `consolidate_pscan_items_inner`.
pub(super) unsafe fn i84ffc786cf0923e4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i4f7c4e0b70535807(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i85332921cb7fad76(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32, x3: R<8>) -> R<16> {
	let [mut x4, mut x5] = [Z8; 2];
	let [mut x6, mut x7] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	x4 = i22b455d85a3bd4a2(l, lid0, live, x0, &mut (*x1), x2);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = 1u32.wrapping_add(x2);
	x5 = i113c7bc341762bfa(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = i3da65023e93e3119(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = t3 * x4;
	let t5 = i4d44ce1c9aa06ea5(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = t5 & x6;
	let t6 = eq64(x7, x6);
	let mut t7 = Z16;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = x2.wrapping_add(1u32);
		let t11 = if72cbdec4342f6e2(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `ukl_sg_shuffle`.
pub(super) unsafe fn i8576257fb07856a1(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(31u32);
	let t1 = x1 & t0;
	let t2 = bits(&live);
	let t3 = words8(x0);
	let t4 = words8(t1);
	let mut t5 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some(t4[j] as usize & 31) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs8(t5);
	return res;
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn i85aae68047f43187(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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

/// `order_open_items_n`.
pub(super) unsafe fn i85bfa35a41566860(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_120 = Z8;
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ifc746e9a957ed636(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = Z8;
	let t8 = live & x6_120;
	let t9 = live & !x6_120;
	{
		let t10 = Z8;
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i86af7edfb500cca5(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = id5833010f269c4c7(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = t8 & t0;
		if any(&t9) {
			let t10 = clt_r(x2, x4_36);
			let mut t11 = Z8;
			let t12 = t0 & t10;
			let t13 = t0 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t0, t11, res);
			live = live & !t0;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		return res;
	}
	res
}

/// `by_pos`.
pub(super) unsafe fn i87376362935a1048(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 128);
	let t3 = t2 + x1;
	let t4 = ix_on_n(live, t0);
	let t5 = ld_u32_n(x0b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
	let t6 = t5 + x2;
	res = i1be564b96e8c1777(l, lid0, live, x0b, x0i, t3, t6);
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i877cf677516adb12(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = icc7e918b5a64ed6d(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = icc7e918b5a64ed6d(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	let t3 = clt_r(x3, t2);
	let mut t4 = Z8;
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

/// `clif_rel_group`.
pub(super) unsafe fn i879f1d31f6048760(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<4>) -> R<4> {
	let mut x4: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x9, mut x17, mut x19, mut x24, mut x32, mut x33, mut x34] = [Z2; 8];
	let [mut x6, mut x7, mut x8, mut x10, mut x13, mut x14, mut x15, mut x16, mut x18, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 23];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x4 = 0u64;
	x5 = Z2;
	let t0 = splat64_n(0u64);
	x6 = t0;
	x7 = t0;
	x8 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64_n(x4.wrapping_add(112u64));
	let t2 = addrs_w_n(t1, live);
	x9 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	x10 = sx64_n(x9);
	x11 = x4.wrapping_add(112u64);
	x12 = x11 & 18446744073709551608u64;
	x13 = x10 * splat64_n(8u64);
	x14 = splat64_n(x12) + x13;
	x15 = cat_w_n(lo_n(x5), Z2);
	x16 = x15 * splat64_n(120u64);
	x7 = x14 + x16;
	let t3 = x7 + splat64_n(36u64);
	let t4 = x0 + t3;
	let t5 = addrs_w_n(t4, live);
	x17 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
	x18 = cat_w_n(lo_n(x17), Z2);
	let t6 = eq64_n(x18, splat64_n(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t7 = splat_n(0i32 as u32);
	let t8 = cne_r(x19, t7);
	let t9 = live & t8;
	{
		x20 = 0u64;
		x21 = x20;
		let t10 = splat64_n(x21);
		x8 = bsl_w_n(t9, t10, x8);
	}
	let t11 = live & !t8;
	{
		let t12 = x7 + splat64_n(24u64);
		let t13 = x0 + t12;
		let t14 = addrs_w_n(t13, t11);
		x22 = ldj_u64_n(|j| (t14[j] as *const u8) as *const u8);
		x23 = x6 & x22;
		let t15 = x7 + splat64_n(32u64);
		let t16 = x0 + t15;
		let t17 = addrs_w_n(t16, t11);
		x24 = ldj_u32_n(|j| (t17[j] as *const u8) as *const u8);
		x25 = sx64_n(x24);
		x26 = x7 + splat64_n(32u64);
		x27 = x26 & splat64_n(18446744073709551612u64);
		x28 = x25 * splat64_n(4u64);
		x29 = x27 + x28;
		x30 = shl64_n(x23, 2u64 as u32);
		x31 = x29 + x30;
		let t18 = x0 + x31;
		let t19 = addrs_w_n(t18, t11);
		x32 = ldj_u32_n(|j| (t19[j] as *const u8) as *const u8);
		let t20 = x31 + splat64_n(4u64);
		let t21 = x0 + t20;
		let t22 = addrs_w_n(t21, t11);
		x33 = ldj_u32_n(|j| (t22[j] as *const u8) as *const u8);
		x34 = x33 - x32;
		x35 = cat_w_n(lo_n(x32), Z2);
		x36 = shl64_n(x35, 32u64 as u32);
		x37 = cat_w_n(lo_n(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w_n(t11, x39, x8);
	}
	res = x8;
	return res;
}

/// `text_char`.
pub(super) unsafe fn i87c4c6a6821a6a4b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat_n(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat_n(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat_n(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = t3 & t5;
	res = t1 | t6;
	return res;
}

/// `order_rank_inner`.
pub(super) unsafe fn i87c4f2dd596bede1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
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
		let t10 = ic4934a6e03851c49(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t13 = addrs_w_n(x11, live);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t15, 128);
		let t17 = t16 + x9;
		let t18 = i8eb59d8a3491a9ea(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on_n(live, t14);
		let t20 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		let t21 = i3ab52beb972f8ac7(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t20, x9);
		let t22 = splat_n(4u32);
		let t23 = t22 * t21;
		let t24 = t18 + t23;
		let t25: R<2> = lo_n(t24);
		let t26 = x11 + cat_w_n(t25, Z2);
		sta_u32_n(t26, live, t17);
	}
}

/// `merge_stats_inner`.
pub(super) unsafe fn i87d13902a0bf8c36(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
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
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i4beaff460365082e(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = if641a39680684fdd(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = id3e580d9edf3d164(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t36 = i95f354e845394004(l, lid0, splat(u32::MAX), x17, t35);
	i635451131549782f(l, lid0, x17, t34.as_ptr() as *const u8, 0u32, t36.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `clif_rel_get`.
pub(super) unsafe fn i87ea16f4e96fb778(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64, x2: R<8>, x3: R<8>, x4: u64) -> R<16> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [Z8; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [Z16; 17];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = Z8;
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = x0 + splat64(x5.wrapping_add(144u64));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = x10 + splat64(8u64);
				let t10 = x0 + t9;
				x17 = lda_u32(t10, live);
				let t11 = x10 + splat64(144u64);
				let t12 = x0 + t11;
				x13 = lda_u64(t12, live);
				let t13 = clt_r(x6, x17);
				x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t13[r])));
				let t14 = ne64(x13, splat64(0u64));
				x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
				let t15 = x18 & x19;
				x20 = R(core::array::from_fn(|r| vandq_u32(t15[r], vdupq_n_u32(255))));
				let t16 = cne_r(x20, t4);
				let t17 = t16 & live;
				if any(&t17) {
					let t18 = x10 + splat64(4u64);
					let t19 = x0 + t18;
					x21 = lda_u32(t19, live);
					let t20 = splat(64u32);
					x22 = x21 & t20;
					let t21 = cne_r(x22, t0);
					let mut t22 = Z16;
					let t23 = live & t21;
					let t24 = live & !t21;
					{
						let t25 = splat64(x8);
						t22 = bsl_w(t23, t25, t22);
					}
					{
						t22 = bsl_w(t24, x10, t22);
					}
					x23 = t22;
					x24 = x23 + x13;
					let t26 = x10 + splat64(152u64);
					let t27 = x0 + t26;
					x25 = lda_u64(t27, live);
					let t28 = x10 + splat64(160u64);
					let t29 = x0 + t28;
					x26 = lda_u32(t29, live);
					let t30 = ne64(x25, splat64(0u64));
					x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r])));
					let t31 = clt_r(x6, x26);
					x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r])));
					let t32 = x27 & x28;
					x29 = R(core::array::from_fn(|r| vandq_u32(t32[r], vdupq_n_u32(255))));
					x30 = x10 + x25;
					let t33 = cne_r(x29, t4);
					let mut t34 = Z16;
					let t35 = live & t33;
					let t36 = live & !t33;
					{
						t34 = bsl_w(t35, x30, t34);
					}
					{
						t34 = bsl_w(t36, x24, t34);
					}
					x31 = t34;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = x6 - x12;
		x36 = x11 + splat64(40u64);
		x37 = i591a85ba11140680(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t37 = x0 + splat64(x5.wrapping_add(8u64));
		x39 = lda_u32(t37, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u64);
		let t38 = splat64(x41);
		x42 = i591a85ba11140680(l, lid0, live, x0, t38, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
pub(super) unsafe fn i88236bb6eb66468f(l: &Launch, lid0: u32, x0: R<16>, x1: u32) -> R<16> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	let t0: R<8> = lo(x0);
	x2 = ia631391f33384d74(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<8> = lo(t1);
	x3 = ia631391f33384d74(l, lid0, t2, x1);
	let t3: R<8> = lo(x3);
	let t4 = shl64(cat_w(t3, Z8), 32u64 as u32);
	let t5: R<8> = lo(x2);
	res = t4 | cat_w(t5, Z8);
	return res;
}

/// `consolidate_count_items_inner`.
pub(super) unsafe fn i886a64aee19f9a65(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i7ef2ea5f7dabab54(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_nodes`.
pub(super) unsafe fn i89857f9d7f93f602(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: R<16>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(3u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<8> = lo(t6);
	let t8 = x1 + cat_w(t7, Z8);
	let t9 = lda_u64(t8, live);
	let t10: R<8> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = i14dcb7a8e787edf1(l, lid0, live, t11, t10);
	let t13 = t12 + splat64(328u64);
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i89ef443c9b4d8e6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(56u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	i1128ea1dabd7c2c5(l, lid0, live, t2, 1u32);
	let t3 = addrs_w_n(x0, live);
	let t4 = ldj_u64_n(|j| (t3[j] as *const u8) as *const u8);
	res = ic3c3d5bf3f123ba8(l, lid0, live, t4, x1, x2);
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn i8a56040dd0eb18c0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i13ddd3bb119ed685(l, lid0, live, x0b, x0i, x1);
	let t0 = splat_n(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = iota_n(x0i);
		let t5 = ix_on_n(live, t4);
		let t6 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = if7e9a9d8c599d6f9(l, lid0, live, t6);
		let t8 = ix_on_n(live, t4);
		let t9 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat_n(5u32);
		let t11 = ic3c3d5bf3f123ba8(l, lid0, live, t9, x3, t10);
		let t12: R<2> = lo_n(t11);
		x4 = t7 + t12;
		let t13 = ix_on_n(live, t4);
		let t14 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat_n(3u32);
		let t16 = ic3c3d5bf3f123ba8(l, lid0, live, t14, x3, t15);
		x5 = lo_n(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any_n(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on_n(t17, t4);
			let t21 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			iee2129524f52c3fd(l, lid0, t17, t21, 1u32);
			let t22 = ix_on_n(t17, t4);
			let t23 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat_n(1u32);
			let t25 = ic3c3d5bf3f123ba8(l, lid0, t17, t23, x8, t24);
			let t26: R<2> = lo_n(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<2> = t32;
		if any_n(&t33) {
			let t35 = ix_on_n(t33, t4);
			let t36 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat_n(1u32);
			let t38 = ic3c3d5bf3f123ba8(l, lid0, t33, t36, x6, t37);
			let t39: R<2> = lo_n(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `consolidate_rowsout_items_n`.
pub(super) unsafe fn i8a6c54c71fce13c5(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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
		let t16 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22: R<8>;
		let t23 = bits(&t14);
		if t23.count_ones() <= 2 {
			let t24 = words8(t16);
			let t25 = words8(t21);
			let mut t26 = [0u32; 32];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat(t24[j]);
				let t29 = splat(t25[j]);
				let t30 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs8(t26);
		} else {
			t22 = iec923a33b47f9a1a(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `merge_ranges_items_n`.
pub(super) unsafe fn i8ab3a22291c6548d(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = splat(8u32);
		let t18 = t16 + t17;
		let t19 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t23 = t21 * t22;
		let t24: R<8>;
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words8(t18);
			let t27 = words8(t23);
			let mut t28 = [0u32; 32];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = iec923a33b47f9a1a(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
}

/// `cache_col`.
pub(super) unsafe fn i8ac7905fbc8f6ba6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0: R<2> = lo_n(x1);
	let t1 = x0 + cat_w_n(t0, Z2);
	let t2 = t1 + splat64_n(8u64);
	let t3 = t2 + splat64_n(2u32.wrapping_mul(x2) as u64);
	let t4 = addrs_w_n(t3, live);
	res = ldj_u16_n(|j| (t4[j] as *const u8) as *const u8);
	return res;
}

/// `ukl_sg_shuffle_up`.
pub(super) unsafe fn i8ad9ca34aaa548ae(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32) -> R<8> {
	let mut x2 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let t2 = splat(x1);
	let t3 = words8(t2);
	let mut t4 = [0u32; 32];
	for j in 0..32 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs8(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = Z8;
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

/// `k0_start`.
pub(super) unsafe fn i8b69b5c4edb21ca1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = x0 + splat64_n(352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64);
		let t5 = addrs_w_n(t4, t2);
		let t6 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
		t1 = bsl_r(t2, t6, t1);
	}
	if any_n(&t3) {
		let t7 = i9ca2d59eba7ec6f2(l, lid0, t3, x1);
		let t8 = splat_n(8u32);
		let t9 = t8 * x3;
		let t10 = splat_n(x4);
		let t11 = t9 + t10;
		let t12 = splat_n(4u32);
		let t13 = t12 * t11;
		let t14 = t7 + t13;
		let t15: R<2> = lo_n(t14);
		let t16 = x0 + cat_w_n(t15, Z2);
		let t17 = addrs_w_n(t16, t3);
		let t18 = ldj_u32_n(|j| (t17[j] as *const u8) as *const u8);
		t1 = bsl_r(t3, t18, t1);
	}
	res = t1;
	return res;
}

/// `square_map_items_n`.
pub(super) unsafe fn i8b7c5e92f5398ab1(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t3 = t2 + splat64(328u64);
	let t4 = lda_u64(t3, live);
	res = lo(t4);
	return res;
}

/// `delta_instance`.
pub(super) unsafe fn i8bb35fefc50dc938(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut R<8>) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i138283625c5ea9fe(l, lid0, splat(u32::MAX), arg5, x1);
	x4 = t0.wrapping_add(3u64.wrapping_mul(4u64) as usize);
	if ((x2) >= ((x4.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x5 = 0u32;
	loop {
		if !((x4.wrapping_add((x5.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() <= x2) { break; }
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t2 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = t2;
	res = x5;
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i8bf2da3552bfbe91(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [Z2; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z4; 54];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = splat64_n(0u64);
	x4 = t0;
	let t1 = Z2;
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w_n(lo_n(x5), Z2);
	x22 = cat_w_n(lo_n(x6), Z2);
	let t2: R<2> = lo_n(x21);
	let t3 = splat_n(63u32);
	let t4 = t2 & t3;
	let t5: R<2> = lo_n(t4);
	x23 = shrv64_n(x22, t5);
	x24 = x23 + splat64_n(1u64);
	let t6 = i0cfeab65699c236e(l, lid0, live, x24);
	x25 = cat_w_n(lo_n(t6), Z2);
	x26 = splat64_n(63u64) - x25;
	x27 = 1u64;
	let t7: R<2> = lo_n(x26);
	let t8 = t7 & t3;
	let t9: R<2> = lo_n(t8);
	x28 = shlv64_n(splat64_n(x27), t9);
	x29 = x28 + splat64_n(18446744073709551615u64);
	let t10: R<2> = lo_n(x21);
	let t11 = t10 & t3;
	let t12: R<2> = lo_n(t11);
	x30 = shlv64_n(x29, t12);
	x31 = x22 - x30;
	x32 = x21 + x26;
	x33 = x32 + splat64_n(18446744073709551614u64);
	let t13: R<2> = lo_n(x33);
	let t14 = t13 & t3;
	let t15: R<2> = lo_n(t14);
	x34 = shrv64_n(x31, t15);
	x35 = shl64_n(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t16: R<2> = lo_n(x33);
	let t17 = t16 & t3;
	let t18: R<2> = lo_n(t17);
	x37 = shlv64_n(splat64_n(x27), t18);
	x38 = x37 + splat64_n(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64_n(x36, 3u64 as u32);
	x40 = x4 + x39;
	let t19 = x40 + splat64_n(8u64);
	let t20 = x0 + t19;
	let t21 = addrs_w_n(t20, live);
	x8 = ldj_u64_n(|j| (t21[j] as *const u8) as *const u8);
	let t22 = splat_n(1u32);
	let t23 = lo_n(x8) & t22;
	x41 = cat_w_n(lo_n(t23), Z2);
	let t24 = ne64_n(x41, splat64_n(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r])));
	let t25 = splat_n(0i32 as u32);
	let t26 = cne_r(x42, t25);
	let t27 = live & t26;
	if any_n(&t27) {
		x43 = x8 & splat64_n(18446744073709551614u64);
		x44 = x4 + x43;
		x45 = lo_n(x7);
		x46 = ic7d50dc09d957531(l, lid0, t27, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w_n(t27, x47, x9);
	}
	let t28 = live & !t26;
	if any_n(&t28) {
		let t29 = x0 + x4;
		let t30 = addrs_w_n(t29, t28);
		x48 = ldj_u32_n(|j| (t30[j] as *const u8) as *const u8);
		x10 = i5dccb7c04b478c01(l, lid0, t28, x0, x4, x5, x6);
		let t31 = splat_n(4u32);
		let t32 = ceq_r(x48, t31);
		x49 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
		let t33 = cne_r(x49, t25);
		let t34 = t33 & t28;
		if any_n(&t34) {
			let t35 = x0 + x10;
			let t36 = addrs_w_n(t35, t28);
			x12 = ldj_u32_n(|j| (t36[j] as *const u8) as *const u8);
			x13 = cat_w_n(lo_n(x12), Z2);
			let t37 = x4 + splat64_n(4u64);
			let t38 = x0 + t37;
			let t39 = addrs_w_n(t38, t28);
			x14 = ldj_u32_n(|j| (t39[j] as *const u8) as *const u8);
			let t40 = ceq_r(x14, t1);
			x50 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
			let t41 = cne_r(x50, t25);
			let t42 = t41 & t28;
			if any_n(&t42) {
				x51 = x13;
				x15 = x51;
			} else {
				let t43 = splat_n(18446744071562067968u64 as u32);
				let t44 = ceq_r(x14, t43);
				x52 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t44[r])));
				let t45 = cne_r(x52, t25);
				let t46 = t45 & t28;
				if any_n(&t46) {
					x53 = sx64_n(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64_n(x14);
					x56 = shl64_n(x55, 3u64 as u32);
					x17 = x4 + x56;
					let t47 = x0 + x17;
					let t48 = addrs_w_n(t47, t28);
					x57 = ldj_u32_n(|j| (t48[j] as *const u8) as *const u8);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat_n(x59);
					x19 = x60;
					let mut t49 = t28;
					let mut t50 = Z2;
					loop {
						let t51 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
						t49 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t49[r], t50[r]), t51[r])));
						if !any_n(&t49) { break; }
						let mut t52 = Z2;
						let t53 = clt_r(x18, x19);
						x61 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t53[r])));
						let t54 = cne_r(x61, t25);
						let t55 = t49 & t54;
						if any_n(&t55) {
							x62 = x19 - x18;
							x63 = R(core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
							x64 = x18 + x63;
							x65 = cat_w_n(lo_n(x64), Z2);
							x66 = shl64_n(x65, 3u64 as u32);
							x67 = x17 + x66;
							let t56 = x67 + splat64_n(8u64);
							let t57 = x0 + t56;
							let t58 = addrs_w_n(t57, t55);
							x68 = ldj_u32_n(|j| (t58[j] as *const u8) as *const u8);
							let t59 = cle_r(x68, x6);
							x69 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t59[r])));
							x70 = x64 + t22;
							let t60 = cne_r(x69, t25);
							let mut t61 = Z2;
							let t62 = t55 & t60;
							let t63 = t55 & !t60;
							{
								t61 = bsl_r(t62, x70, t61);
							}
							{
								t61 = bsl_r(t63, x18, t61);
							}
							x71 = t61;
							let t64 = cne_r(x69, t25);
							let mut t65 = Z2;
							let t66 = t55 & t64;
							let t67 = t55 & !t64;
							{
								t65 = bsl_r(t66, x19, t65);
							}
							{
								t65 = bsl_r(t67, x64, t65);
							}
							x72 = t65;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t55, x73, x18);
							x19 = bsl_r(t55, x74, x19);
							t52 = t52 | t55;
						}
						let t68 = t49 & !t54;
						if any_n(&t68) {
							x75 = x18;
							x20 = bsl_r(t68, x75, x20);
							t50 = t50 | t68;
						}
					}
					x76 = cat_w_n(lo_n(x20), Z2);
					x77 = shl64_n(x76, 3u64 as u32);
					x78 = x17 + x77;
					let t69 = x78 + splat64_n(4u64);
					let t70 = x0 + t69;
					let t71 = addrs_w_n(t70, t28);
					x79 = ldj_u32_n(|j| (t71[j] as *const u8) as *const u8);
					x80 = cat_w_n(lo_n(x79), Z2);
					x81 = shl64_n(x80, 32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t72 = x0 + x10;
			let t73 = addrs_w_n(t72, t28);
			x86 = ldj_u64_n(|j| (t73[j] as *const u8) as *const u8);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = bsl_w_n(t28, x88, x9);
	}
	res = x9;
	return res;
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn i8c1424e9e41cc096(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z2; 3];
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
		let t32 = ix_on_n(live, t14);
		let t33 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = i664ac232a0ea22b6(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t35 = splat_n(24u32);
		x14 = ie9ed637b859ec314(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = live & t36;
		if any_n(&t37) {
			let t38 = ic58ec1d10c6dd736(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			let t39 = ix_on_n(t37, t14);
			let t40 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on_n(t37, t14);
			let t42 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on_n(t37, t14);
			let t44 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = ix_on_n(t37, t14);
			let t46 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t45, 64);
			let t47 = i664ac232a0ea22b6(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			i6f8a915f5dd1c2d1(l, lid0, t37, t38.as_ptr() as *const u8, 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = live & !t36;
		if any_n(&t48) {
			let t49 = ic54027f278cd81cb(l, lid0, t48, t10.as_ptr() as *const u8, 0u32, x12);
			let t50 = i8cc825221030d972(l, lid0, t48, t31.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32);
			let t51 = ix_on_n(t48, t14);
			let t52 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on_n(t48, t14);
			let t54 = ld_u64_n((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on_n(t48, t14);
			let t56 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 40);
			let t57 = ix_on_n(t48, t14);
			let t58 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 40);
			let t59 = id058d267485aff29(l, lid0, t48, t10.as_ptr() as *const u8, 0u32);
			let t60 = ix_on_n(t48, t14);
			let t61 = ld_u32_n((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = if378b687cd2e3c0b(l, lid0, t48, t17.as_ptr() as *const u8, 0u32);
			let t63 = t61 * t62;
			let t64 = x9 - x14;
			i6a937f494cf012cd(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `atoms_span`.
pub(super) unsafe fn i8c46470551f491a2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	x3 = t2 + splat64_n(x1 as u64);
	let t3 = x3 & splat64_n(!(x2.wrapping_sub(1u32) as u64));
	let t4 = ix_on_n(live, t0);
	let t5 = ld_u64_n(x0b as *const u8, t4, 16);
	let t6 = t5 + x3;
	let t7 = addrs_w_n(t6, live);
	let t8 = ldj_u32_n(|j| (t7[j] as *const u8) as *const u8);
	let t9 = sx64_n(t8);
	let t10 = t9 * splat64_n((x2 as i64) as u64);
	res = t3 + t10;
	return res;
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn i8c5794eed8137f93(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(352u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `xctx`.
pub(super) unsafe fn i8cc825221030d972(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 24]; 8] {
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12, mut x2_16] = [Z2; 3];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	x2_0 = ld_u64_n(x0b as *const u8, t1, 40);
	let t2 = addrs_w_n(x2_0, live);
	let t3 = ix_on_n(live, t0);
	x2_8 = ld_u32_n(x0b.wrapping_add(20u64 as usize) as *const u8, t3, 40);
	let t4 = iota_n(x1i);
	let t5 = ix_on_n(live, t4);
	x2_12 = ld_u32_n(x1b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let t6 = ix_on_n(live, t4);
	let t7 = ld_u32_n(x1b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = splat_n(1u32);
	x2_16 = t7 - t8;
	let mut t9 = [[0u8; 24]; 8];
	let t10 = words4(x2_0);
	let t11 = words2(x2_8);
	let t12 = words2(x2_12);
	let t13 = words2(x2_16);
	for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `consolidate_ranges_items_inner`.
pub(super) unsafe fn i8d0721b00bb647f5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i575eddd02dc5e1bb(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_f16_start`.
pub(super) unsafe fn i8d982acb6dbc7538(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = ieb2ecfc5108f8295(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64_n((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = addrs_w_n(t1, live);
	let t3 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	res = if09668606600aa7b(l, lid0, live, t0, t3);
	return res;
}

/// `cache_grows`.
pub(super) unsafe fn i8dd717812c135b39(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(368u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t3: R<2> = lo_n(t2);
	let t4 = splat_n(1u32);
	let t5 = t3 + t4;
	let t6 = splat_n(2u32);
	let t7 = t6 * t5;
	let t8 = i2e498b993849e592(l, lid0, live, x0);
	res = cgt_r(t7, t8);
	return res;
}

/// `ukl_atomic_add_at`.
#[inline]
pub(super) unsafe fn i8df7e8a7a34e5d63(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i810dc434f69899c9(l, lid0, live, x0, x1);
	let t1 = splat_n(x2);
	res = ic0e042378bb01f69(l, lid0, live, t0, t1);
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline]
pub(super) unsafe fn i8e3e002bb8e55d99(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = i93542585bcca38ee(l, lid0, live, x0, x1);
	return res;
}

/// `drop_part`.
pub(super) unsafe fn i8e4f21f86a49ec35(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>, x3: R<4>, x4: R<2>, x5: i32) -> R<2> {
	let mut x6: [R<2>; 65] = [Z2; 65];
	let mut x7: [R<2>; 65] = [Z2; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x8 = Z2;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i242bcff34b70044f(l, lid0, live, x0b.wrapping_add((x9 as u64).wrapping_mul(64u64) as usize), x0i, x2);
		let t1 = iota_n(0u32);
		let t2 = ix_on_n(live, t1);
		x10_0 = ld_u32_n((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on_n(live, t1);
		x10_4 = ld_u32_n((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat_n(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any_n(&t7) { break; }
		let mut t9 = Z2;
		let t10 = splat_n(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = t7 & t13;
			let mut t15: R<2> = t13;
			if any_n(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = t14 & !t16;
				let mut t18: R<2> = t16;
				if any_n(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20 = iota_n(x0i);
					let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160))));
					let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160))));
					let t23 = cat_w_n(lo_n(t21), lo_n(t22));
					let t24 = splat64_n(x0b as usize as u64) + t23;
					let t25 = cat_w_n(lo_n(t24), hi_n(t24));
					let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
					let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
					let t28 = cat_w_n(t26, t27);
					let t29 = t25 + t28;
					let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t32 = cat_w_n(t30, t31);
					let t33: [u32; 8] = words2(t17);
					let t34: [u32; 8] = core::array::from_fn(|j| if t33[j] != 0 { let e = words2(lo_n(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t34[j] as usize * 8 + j)));
					let t36 = ia5b851ec39d8e138(l, lid0, t17, x0b.wrapping_add((x12 as u64).wrapping_mul(64u64) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = t7 & t15;
			{
				let t38 = splat_n(x12);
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
		if any_n(&t42) {
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t44: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t45 = cat_w_n(t43, t44);
			let t46: [u32; 8] = words2(t42);
			let t47: [u32; 8] = core::array::from_fn(|j| if t46[j] != 0 { let e = words2(lo_n(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t47[j] as usize * 8 + j)));
			let t49 = t48;
			let t50 = splat_n(1u32);
			let t51 = t48 + t50;
			let t52: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t53: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t54 = cat_w_n(t52, t53);
			let t55: [u32; 8] = words2(t42);
			let t56: [u32; 8] = core::array::from_fn(|j| if t55[j] != 0 { let e = words2(lo_n(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 8] = words2(t42);
			let t58 = words2(t51);
			for j in 0..8 { if t57[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t56[j] as usize * 8 + h * 8 + j) = t58[h * 8 + j]; } } }
			x13 = t49;
			let t59 = idf2d47f072041551(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = t42 & t59;
			if any_n(&t60) {
				t9 = t9 | t60;
			}
			let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r])));
			if any_n(&t61) {
				let t62 = ne64_n(x3, splat64_n(0u64));
				let t63 = t62 & t61;
				if any_n(&t63) {
					x14 = 0u32;
					let mut t64 = t61;
					loop {
						let t65 = iota_n(x0i);
						let t66: R<2> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160))));
						let t67: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160))));
						let t68 = cat_w_n(lo_n(t66), lo_n(t67));
						let t69 = splat64_n(x0b as usize as u64) + t68;
						let t70 = cat_w_n(lo_n(t69), hi_n(t69));
						let t71: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t72: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t73 = cat_w_n(t71, t72);
						let t74 = t70 + t73;
						let t75 = t74 + splat64_n(44u64);
						let t76 = addrs_w_n(t75, t64);
						let t77 = ldj_u32_n(|j| (t76[j] as *const u8) as *const u8);
						let t78 = splat_n(x14);
						let t79 = clt_r(t78, t77);
						t64 = t64 & t79;
						if !any_n(&t64) { break; }
						let t80 = x4 + x8;
						let t81: R<2> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160))));
						let t82: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160))));
						let t83 = cat_w_n(lo_n(t81), lo_n(t82));
						let t84 = splat64_n(x0b as usize as u64) + t83;
						let t85 = cat_w_n(lo_n(t84), hi_n(t84));
						let t86: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t87: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t88 = cat_w_n(t86, t87);
						let t89 = t85 + t88;
						let t90 = splat_n(x14);
						let t91 = i89ef443c9b4d8e6a(l, lid0, t64, t89, x13, t90);
						i653662af0ab7c172(l, lid0, t64, x3, t80, x14, t91);
						let t92 = t64 & live;
						let t93 = x14;
						x14 = x14.wrapping_add(1u32);
					}
					let t94 = x4 + x8;
					let t95 = splat_n(x5 as u32);
					i5096e9f8c9a4892e(l, lid0, t61, x3, t94, t95);
				}
				let t96 = x8;
				x8 = x8 - t61;
			}
		}
		let t97 = t7 & live;
		t7 = t7 & live;
	}
	res
}

/// `sk_rank_put`.
pub(super) unsafe fn i8e891b5dd652c2e4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) {
	let mut x3 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ie470f66fecb60874(l, lid0, live, x1);
	let t0 = x0 + splat64(51536u64);
	let t1 = i26b8899bbd894cbb(l, lid0, live, x3);
	let t2 = icdecb7ce71921e31(l, lid0, live, x3);
	let t3 = iddba0acdbad5ec7f(l, lid0, live, t1, t2);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t0 + t6;
	let t8 = lda_u32(t7, live);
	let t9: R<8> = lo(x2);
	let t10 = t8 + t9;
	sta_u32(t7, live, t10);
}

/// `ord_a0`.
pub(super) unsafe fn i8eb59d8a3491a9ea(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i378756935f602115(l, lid0, live, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32))));
	let t5 = Z2;
	let t6 = ceq_r(t4, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any_n(&t8) {
		let t10 = ix_on_n(t8, t0);
		let t11 = ld_u32_n(x0b.wrapping_add(104u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any_n(&t9) {
		let t12 = ix_on_n(t9, t0);
		let t13 = ld_u32_n(x0b.wrapping_add(116u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `rr_string`.
pub(super) unsafe fn i8edafe41eca90f80(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = i6f93927096f2b942(l, lid0, live, x0, x1);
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

/// `reach`.
pub(super) unsafe fn i8f193d3a8e64f642(l: &Launch, lid0: u32, k: R<8>, arg5: *const u8, x1: u32, x2: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = live & t0;
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = Z8;
		let t5 = live & t3;
		let t6 = live & !t3;
		{
			let t7 = splat(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: R<8> = lo(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = ibb399f5c8f3860c7(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `phase_kill`.
pub(super) unsafe fn i8f4ac4d59dc4179b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x1i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x1b as *const u8, t1, 64);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u32_n(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5 = splat_n(4u32);
	let t6 = t5 * x2;
	let t7 = t4 + t6;
	let t8: R<2> = lo_n(t7);
	let t9 = t2 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	x3 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t11 = iota_n(x0i);
	let t12 = ix_on_n(live, t11);
	let t13 = ld_u32_n(x0b.wrapping_add(32u64 as usize) as *const u8, t12, 40);
	x4 = ie3e54c00dcbb2f0c(l, lid0, live, x0b, x0i, t13, x3);
	let t14 = ix_on_n(live, t0);
	let t15 = ld_u64_n(x1b as *const u8, t14, 64);
	let t16 = ix_on_n(live, t0);
	let t17 = ld_u32_n(x1b.wrapping_add(40u64 as usize) as *const u8, t16, 64);
	let t18 = t5 * x2;
	let t19 = t17 + t18;
	let t20: R<2> = lo_n(t19);
	let t21 = t15 + cat_w_n(t20, Z2);
	let t22 = addrs_w_n(t21, live);
	let t23 = ldj_u32_n(|j| (t22[j] as *const u8) as *const u8);
	let t24 = splat_n(1u32);
	x5 = cne_r(t23, t24);
	let t25 = splat_n(4294967295u32);
	let t26 = ceq_r(x4, t25);
	let t27 = x5 & t26;
	let t28 = live & t27;
	if any_n(&t28) {
		i1c1a5e04cf61b78a(l, lid0, t28, x1b, x1i, 2u32);
	}
	let t29 = !x5;
	let t30 = cne_r(x4, t25);
	let t31 = t29 & t30;
	let t32 = live & t31;
	if any_n(&t32) {
		i1c1a5e04cf61b78a(l, lid0, t32, x1b, x1i, 3u32);
	}
	let mut t33 = Z2;
	let t34 = live & x5;
	let t35 = live & !x5;
	{
		t33 = bsl_r(t34, x4, t33);
	}
	{
		t33 = bsl_r(t35, t25, t33);
	}
	let t36 = ix_on_n(live, t0);
	let t37 = ld_u64_n(x1b as *const u8, t36, 64);
	let t38 = ix_on_n(live, t0);
	let t39 = ld_u32_n(x1b.wrapping_add(44u64 as usize) as *const u8, t38, 64);
	let t40 = t5 * x2;
	let t41 = t39 + t40;
	let t42: R<2> = lo_n(t41);
	let t43 = t37 + cat_w_n(t42, Z2);
	sta_u32_n(t43, live, t33);
}

/// `span_len`.
pub(super) unsafe fn i90a94aa711c726c2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<8> = lo(t1);
	let t3 = x0 + cat_w(t2, Z8);
	res = lda_u32(t3, live);
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn i90e54cbbdef1a689(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = i4a4d376b2ddc7300(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat64_n(8u64) * x1;
	let t2 = splat64_n(t0) + t1;
	let t3 = cat_w_n(live, live);
	let t4 = t2 & t3;
	let t5 = splat64_n(a0 as usize as u64) + t4;
	let t6 = addrs_w_n(t5, live);
	res = ldj_u64_n(|j| (t6[j] as *const u8) as *const u8);
	return res;
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i90ef5dd32c47773f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x16, mut x25] = [Z2; 5];
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z4; 14];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x4 = 0u64;
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64_n(x4.wrapping_add(112u64));
	let t2 = addrs_w_n(t1, live);
	x7 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	x8 = sx64_n(x7);
	x9 = x4.wrapping_add(112u64);
	x10 = x9 & 18446744073709551608u64;
	x11 = x8 * splat64_n(8u64);
	x12 = splat64_n(x10) + x11;
	x13 = cat_w_n(lo_n(x5), Z2);
	x14 = x13 * splat64_n(120u64);
	x15 = x12 + x14;
	let t3 = x15 + splat64_n(40u64);
	let t4 = x0 + t3;
	let t5 = addrs_w_n(t4, live);
	x16 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
	x17 = sx64_n(x16);
	x18 = x15 + splat64_n(40u64);
	x19 = x18 & splat64_n(18446744073709551612u64);
	x20 = x17 * splat64_n(4u64);
	x21 = x19 + x20;
	x22 = cat_w_n(lo_n(x6), Z2);
	x23 = x22 * splat64_n(4u64);
	x24 = x21 + x23;
	let t6 = x0 + x24;
	let t7 = addrs_w_n(t6, live);
	x25 = ldj_u32_n(|j| (t7[j] as *const u8) as *const u8);
	res = x25;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn i918e197befd47998(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: *const u8) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any_n(&t2) {
		let t3 = bits_n(&t2);
		if t3 != 0 {
		    let j = 31 - t3.leading_zeros() as usize;
		    (x1 as *mut u32).write_unaligned(words2(x0)[j]);
		}
		let t4 = splat_n(1u32);
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t5 = splat_n(2048u32);
		let t6 = clt_r(x0, t5);
		let t7 = live & t6;
		if any_n(&t7) {
			let t8: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t9 = splat_n(192u32);
			let t10 = t9 | t8;
			let t11 = splat_n(63u32);
			let t12 = x0 & t11;
			let t13 = t0 | t12;
			let t14: R<2> = R(core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t15 = t10 | t14;
			let t16 = bits_n(&t7);
			if t16 != 0 {
			    let j = 31 - t16.leading_zeros() as usize;
			    (x1 as *mut u32).write_unaligned(words2(t15)[j]);
			}
			let t17 = splat_n(2u32);
			res = bsl_r(t7, t17, res);
			live = live & !t7;
		}
		if any_n(&live) {
			let t18 = splat_n(65536u32);
			let t19 = clt_r(x0, t18);
			let t20 = live & t19;
			if any_n(&t20) {
				let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t22 = splat_n(224u32);
				let t23 = t22 | t21;
				let t24: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t25 = splat_n(63u32);
				let t26 = t24 & t25;
				let t27 = t0 | t26;
				let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t29 = t23 | t28;
				let t30 = x0 & t25;
				let t31 = t0 | t30;
				let t32: R<2> = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t33 = t29 | t32;
				let t34 = bits_n(&t20);
				if t34 != 0 {
				    let j = 31 - t34.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words2(t33)[j]);
				}
				let t35 = splat_n(3u32);
				res = bsl_r(t20, t35, res);
				live = live & !t20;
			}
			if any_n(&live) {
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t37 = splat_n(240u32);
				let t38 = t37 | t36;
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t40 = splat_n(63u32);
				let t41 = t39 & t40;
				let t42 = t0 | t41;
				let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t44 = t38 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t46 = t45 & t40;
				let t47 = t0 | t46;
				let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t49 = t44 | t48;
				let t50 = x0 & t40;
				let t51 = t0 | t50;
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t53 = t49 | t52;
				let t54 = bits_n(&live);
				if t54 != 0 {
				    let j = 31 - t54.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words2(t53)[j]);
				}
				let t55 = splat_n(4u32);
				res = bsl_r(live, t55, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn i91dea9df39a89793(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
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
		let t3 = iaf29fa530fc3ee75(l, lid0, t0, x0, x3);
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

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i92252c99fc7a4757(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any_n(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i92927a6d26b0b6ca(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i7a3a4b67293210a7(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = ie2bf8020e1cdb9cb(l, lid0, live, t4, x1, x2);
	return res;
}

/// `own_live`.
pub(super) unsafe fn i930582f1e0431420(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x5 = i2948cbf1e1ae8891(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any_n(&t0) { break; }
		let t2 = iaf29fa530fc3ee75(l, lid0, t0, x0, x6);
		let t3 = i1c37f4e3faea9d89(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = t0 & t3;
		{
			let t5 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		if any_n(&t6) {
			let t7 = iota_n(0u32);
			let t8 = ix_on_n(t6, t7);
			x6 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = t0 & live;
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t10 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i933f3ac571183a37(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i15206524237ec63b(l, lid0, t1, x0, t2);
	}
}

/// `rel_create`.
pub(super) unsafe fn i934d989e95bf014a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<2> {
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
		let t46: R<2> = R(core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(24))));
		let t47: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(24))));
		let t48 = cat_w_n(lo_n(t46), lo_n(t47));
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

/// `ukl_sg_inclusive_sum_ref`.
pub(super) unsafe fn i93542585bcca38ee(l: &Launch, lid0: u32, k: R<8>, mut x0: R<8>, x1: R<8>) -> R<8> {
	let mut x2: u32 = 0;
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x2 = 1u32;
	loop {
		if !(x2 < 32u32) { break; }
		x3 = i8ad9ca34aaa548ae(l, lid0, live, x0, x2);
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

/// `intern_hash_items_inner`.
pub(super) unsafe fn i9358997414855f18(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = id3f8289c6b3f1919(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `consolidate_pscan_inner`.
pub(super) unsafe fn i935a7345d45713d4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i4beaff460365082e(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = if641a39680684fdd(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t28, t29, t33);
	i1654ce327daaf6c1(l, lid0, t22.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	i96253a7312e72422(l, lid0, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `reach`.
pub(super) unsafe fn i94690c4697a53d62(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = ge64_n(splat64_n((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = live & t0;
	{
		let t2 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any_n(&live) {
		let t3 = lt64_n(splat64_n(4294967295u64), x2);
		let mut t4 = Z2;
		let t5 = live & t3;
		let t6 = live & !t3;
		{
			let t7 = splat_n(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: R<2> = lo_n(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = i19d67aab424610e9(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any_n(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `one_chunk`.
pub(super) unsafe fn i956762284a1247a8(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0 = splat(1u32);
		let t1 = cgt_r(x0, t0);
		let mut t2 = Z8;
		let t3 = live & t1;
		let t4 = live & !t1;
		{
			t2 = bsl_r(t3, x0, t2);
		}
		{
			t2 = bsl_r(t4, t0, t2);
		}
		let t5 = splat(1u32.wrapping_shl(x1 as u32));
		let t6 = clt_r(t5, t2);
		let t7 = t6 & live;
		if !any(&t7) { break; }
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

/// `src_get`.
pub(super) unsafe fn i95d9ed1b8264dd9e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z8; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = n32(t4, 0);
		let t8 = if any_n(&t7) { i64ca4bf1e36de82e(l, lid0, t7, n64(t6, 0), n32(x1, 0), n32(x2, 0)) } else { Z4 };
		let t9 = n32(t4, 1);
		let t10 = if any_n(&t9) { i64ca4bf1e36de82e(l, lid0.wrapping_add(8u32), t9, n64(t6, 1), n32(x1, 1), n32(x2, 1)) } else { Z4 };
		let t11 = n32(t4, 2);
		let t12 = if any_n(&t11) { i64ca4bf1e36de82e(l, lid0.wrapping_add(16u32), t11, n64(t6, 2), n32(x1, 2), n32(x2, 2)) } else { Z4 };
		let t13 = n32(t4, 3);
		let t14 = if any_n(&t13) { i64ca4bf1e36de82e(l, lid0.wrapping_add(24u32), t13, n64(t6, 3), n32(x1, 3), n32(x2, 3)) } else { Z4 };
		let t15 = j64([t8, t10, t12, t14]);
		res = bsl_w(t4, t15, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = ic54c3f27ca3c0b1a(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z16;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = n32(t18, 0);
			let t25 = if any_n(&t24) { idfcb48ff7d8e4552(l, lid0, t24, n64(t21, 0), n32(t23, 0), n32(x3, 0), n32(x2, 0)) } else { Z4 };
			let t26 = n32(t18, 1);
			let t27 = if any_n(&t26) { idfcb48ff7d8e4552(l, lid0.wrapping_add(8u32), t26, n64(t21, 1), n32(t23, 1), n32(x3, 1), n32(x2, 1)) } else { Z4 };
			let t28 = n32(t18, 2);
			let t29 = if any_n(&t28) { idfcb48ff7d8e4552(l, lid0.wrapping_add(16u32), t28, n64(t21, 2), n32(t23, 2), n32(x3, 2), n32(x2, 2)) } else { Z4 };
			let t30 = n32(t18, 3);
			let t31 = if any_n(&t30) { idfcb48ff7d8e4552(l, lid0.wrapping_add(24u32), t30, n64(t21, 3), n32(t23, 3), n32(x3, 3), n32(x2, 3)) } else { Z4 };
			let t32 = j64([t25, t27, t29, t31]);
			t17 = bsl_w(t18, t32, t17);
		}
		if any(&t19) {
			let t33 = i976a101638e8adb8(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t33, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

