//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rel_claim_rows`.
pub(super) unsafe fn iaab5c49f3c4d3deb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(40u32);
	x5 = x3 + t0;
	let t1 = splat_n(8u32);
	let t2 = x5 + t1;
	let t3: R<2> = lo_n(t2);
	let t4 = x0 + cat_w_n(t3, Z2);
	let t5 = addrs_w_n(t4, live);
	x6 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
	let t6 = splat_n(20u32);
	let t7 = x5 + t6;
	let t8: R<2> = lo_n(t7);
	let t9 = x0 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	x7 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t11 = splat_n(24u32);
	let t12 = x5 + t11;
	x8 = ie7218ad1dca5d62b(l, lid0, live, x0, t12, 8u32);
	let t13 = splat_n(12u32);
	let t14 = x5 + t13;
	let t15: R<2> = lo_n(t14);
	let t16 = x0 + cat_w_n(t15, Z2);
	let t17 = addrs_w_n(t16, live);
	x9 = ldj_u32_n(|j| (t17[j] as *const u8) as *const u8);
	let mut t18 = live;
	loop {
		let t19 = i73f5155e7d1d4415(l, lid0, t18, x9, x6);
		let t20: R<2> = lo_n(x4);
		let t21 = lt64_n(t19, cat_w_n(t20, Z2));
		t18 = t18 & t21;
		if !any_n(&t18) { break; }
		let t22 = i2094f969ae46e035(l, lid0, t18, x9, x6);
		x10 = lo_n(t22);
		x11 = 0u32;
		let mut t23 = t18;
		loop {
			let t24 = splat_n(x11);
			let t25 = clt_r(t24, x7);
			t23 = t23 & t25;
			if !any_n(&t23) { break; }
			let t26 = splat_n(x11.wrapping_mul(776u32));
			x12 = x8 + t26;
			let t27 = Z2;
			let t28 = x12 + t27;
			let t29: R<2> = lo_n(t28);
			let t30 = x0 + cat_w_n(t29, Z2);
			let t31 = addrs_w_n(t30, t23);
			let t32 = ldj_u32_n(|j| (t31[j] as *const u8) as *const u8);
			x13 = x10 * t32;
			let t33 = splat_n(16384u32);
			let t34 = cge_r(x13, t33);
			let mut t35 = Z2;
			let t36 = t23 & t34;
			let t37 = t23 & !t34;
			{
				t35 = bsl_r(t36, t33, t35);
			}
			{
				let t38 = splat_n(64u32);
				t35 = bsl_r(t37, t38, t35);
			}
			x14 = ice3c2905909b07c4(l, lid0, t23, arg5, x2, x13, t35);
			let t39 = splat_n(4294967295u32);
			let t40 = ceq_r(x14, t39);
			let t41 = t23 & t40;
			{
				let t42 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t41, t42, res);
				live = live & !t41;
			}
			let t43 = t23 & live;
			if any_n(&t43) {
				let t44: R<2> = lo_n(x14);
				let t45: R<2> = lo_n(x12);
				let t46 = cat_w_n(t44, Z2) - cat_w_n(t45, Z2);
				let t47 = x12 + t1;
				let t48 = t1 * x9;
				let t49 = t47 + t48;
				let t50: R<2> = lo_n(t49);
				let t51 = x0 + cat_w_n(t50, Z2);
				sta_u64_n(t51, t43, t46);
			}
			let t52 = t23 & live;
			let t53 = x11;
			x11 = x11.wrapping_add(1u32);
			t23 = t23 & live;
		}
		let t54 = t18 & live;
		if any_n(&t54) {
			let t55 = splat_n(1u32);
			let t56 = x9 + t55;
			let t57 = x5 + t13;
			let t58: R<2> = lo_n(t57);
			let t59 = x0 + cat_w_n(t58, Z2);
			sta_u32_n(t59, t54, t56);
			let t60 = x9 + t55;
			let t61 = i73f5155e7d1d4415(l, lid0, t54, t60, x6);
			let t62: R<2> = lo_n(t61);
			let t63 = splat_n(4u32);
			let t64 = x5 + t63;
			let t65: R<2> = lo_n(t64);
			let t66 = x0 + cat_w_n(t65, Z2);
			sta_u32_n(t66, t54, t62);
		}
		let t67 = t18 & live;
		let t68 = splat_n(1u32);
		let t69 = x9 + t68;
		let t70 = x9;
		x9 = t69;
		t18 = t18 & live;
	}
	if any_n(&live) {
		let t71 = Z2;
		let t72 = x5 + t71;
		let t73: R<2> = lo_n(t72);
		let t74 = x0 + cat_w_n(t73, Z2);
		let t75 = addrs_w_n(t74, live);
		let t76 = ldj_u32_n(|j| (t75[j] as *const u8) as *const u8);
		let t77 = t76 + x4;
		sta_u32_n(t74, live, t77);
		let t78 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t78, res);
		live = live & !live;
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn iab38b58b73a394b0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x10 = Z2;
	let [mut x7, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = ib0009ebe6ac156ae(l, lid0, live, x0, 0u32);
	let t0 = ib0009ebe6ac156ae(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib0009ebe6ac156ae(l, lid0, live, x0, 48u32);
	x6 = i4a4d376b2ddc7300(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2 & splat64_n(18446744069414584320u64);
	x8 = x2 & splat64_n(x5);
	let mut t1 = live;
	loop {
		let t2 = splat_n(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any_n(&t1) { break; }
		let t3 = splat64_n(8u64) * x8;
		let t4 = splat64_n(x6) + t3;
		let t5 = cat_w_n(t1, t1);
		let t6 = t4 & t5;
		let t7 = splat64_n(a0 as usize as u64) + t6;
		let t8 = addrs_w_n(t7, t1);
		x9 = ldj_u64_n(|j| (t8[j] as *const u8) as *const u8);
		let t9 = eq64_n(x9, splat64_n(0u64));
		let t10 = t1 & t9;
		{
			let t11 = splat_n(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		if any_n(&t12) {
			let t13: R<2> = lo_n(x9);
			let t14 = splat_n(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64_n(18446744069414584320u64);
			let t16 = eq64_n(t15, x7);
			let t17: R<2> = lo_n(x10);
			let t18 = ge64_n(cat_w_n(t17, Z2), splat64_n(x3));
			let t19 = t16 & t18;
			let t20: R<2> = lo_n(x10);
			let t21 = lt64_n(cat_w_n(t20, Z2), splat64_n(x4));
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<2> = t22;
			if any_n(&t23) {
				let t25: R<2> = lo_n(x10);
				let t26 = cat_w_n(t25, Z2) - splat64_n(x3);
				let t27 = id9384323d3163d38(l, lid0, t23, x0, t26, x1);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = t12 & t24;
			{
				res = bsl_r(t28, x10, res);
				live = live & !t28;
			}
		}
		let t29 = t1 & live;
		let t30 = x8 + splat64_n(1u64);
		x8 = t30 & splat64_n(x5);
		t1 = t1 & live;
	}
	res
}

/// `k0_pass_keep_items_inner`.
pub(super) unsafe fn iab3a901209a82e9a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(i3acc2bfc51a32756(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i3acc2bfc51a32756(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i3acc2bfc51a32756(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i3acc2bfc51a32756(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `merge_segments_inner`.
pub(super) unsafe fn iab8912e4c7707bd6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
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
		ie2a4beb991e8a0cf(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `delta_stopped`.
#[inline]
pub(super) unsafe fn iac1e5aade7120a4a(l: &Launch, lid0: u32, k: R<8>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn iad9102e4d6355f23(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64_n(11400714819323198485u64);
	let t1 = shr64_n(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}

/// `kept_of`.
pub(super) unsafe fn iadd7ae75534e3a39(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: R<4>, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = if12dd258eb9f1f5e(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z2;
	let t1 = iota_n(0u32);
	let t2: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w_n(lo_n(t2), lo_n(t3));
	let t5 = splat64_n((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w_n(lo_n(t5), hi_n(t5));
	x13 = i33183f364c123fd5(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat_n(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = t7 & t9;
		if !any_n(&t7) { break; }
		let mut t10 = Z2;
		let t11 = i26a2ce5f3e60b2a6(l, lid0, t7, arg0, x1, x13);
		let t12 = !t11;
		let t13 = t7 & t12;
		if any_n(&t13) {
			t10 = t10 | t13;
		}
		let t14: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any_n(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = x7 + x12;
					let t16 = splat64_n(arg0 as usize as u64);
					let t17 = splat_n(a0);
					let t18 = splat_n(x14);
					let t19 = if0e0c479d421a846(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64_n(x6 as usize as u64);
					i653662af0ab7c172(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = x7 + x12;
				let t23 = splat64_n(x6 as usize as u64);
				i5096e9f8c9a4892e(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64_n(x8, splat64_n(0u64));
			let t25 = splat_n(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = t24 & t26;
			let t28 = t27 & t14;
			if any_n(&t28) {
				let t29 = x9 + x12;
				i1d47310ff8bf585e(l, lid0, t14, x8, t29, x4);
			}
			let t30 = x12;
			x12 = x12 - t14;
		}
		let t31 = t7 & live;
		let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
		let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
		let t34 = cat_w_n(lo_n(t32), lo_n(t33));
		let t35 = splat64_n((t0.as_ptr() as *const u8) as usize as u64) + t34;
		let t36 = cat_w_n(lo_n(t35), hi_n(t35));
		let t37 = i33183f364c123fd5(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn iadf6fa9a01377436(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(if71d5b67cf53d272(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(if71d5b67cf53d272(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(if71d5b67cf53d272(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(if71d5b67cf53d272(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `consolidate_rowsout_items_inner`.
pub(super) unsafe fn iae83618252ccb220(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i8a6c54c71fce13c5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `layer_get`.
pub(super) unsafe fn iaeae5219156e2431(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(56u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	i210ee14c8ba62c80(l, lid0, live, t2, 1u32);
	let t3 = addrs_w_n(x0, live);
	let t4 = ldj_u64_n(|j| (t3[j] as *const u8) as *const u8);
	res = ic3c3d5bf3f123ba8(l, lid0, live, t4, x1, x2);
	return res;
}

/// `layer_of`.
pub(super) unsafe fn iaf29fa530fc3ee75(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z2; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any_n(&live) { return res; }
	x2 = ifa34a76351e5b729(l, lid0, live, x0, x1);
	let t0 = addrs_w_n(x2, live);
	let t1 = x2 + splat64_n(336u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64_n(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w_n(x3_0, live);
	let t5 = x2 + splat64_n(344u64);
	let t6: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64_n(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w_n(x3_8, live);
	let t9 = x2 + splat64_n(352u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64_n(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w_n(x3_16, live);
	x3_32 = if7e9a9d8c599d6f9(l, lid0, live, x3_0);
	x3_36 = i4a26c4572c0c3451(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64_n(4u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32_n(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat_n(64u32);
	let t17 = t15 & t16;
	let t18 = Z2;
	let t19 = cne_r(t17, t18);
	let mut t20 = Z2;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		let t23 = x3_0 + splat64_n(208u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32_n(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat_n(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = x2 + splat64_n(424u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32_n(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64_n(428u64);
	let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32_n(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64_n(424u64);
	let t32: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64_n(48u64);
	let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w_n(x3_24, live);
	x3_56 = i3ea4c05cfd1f4bd7(l, lid0, live, x0);
	let t36 = addrs_w_n(x3_56, live);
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

/// `shape_ix_key`.
pub(super) unsafe fn iaf48b123a28c103f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32, x2: R<16>) -> R<8> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		let t3 = t2 & live;
		if !any(&t3) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, live);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, live, t5);
		let t7 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `side_b`.
pub(super) unsafe fn iaf8bcdaacbd8d65e(l: &Launch, lid0: u32, k: R<8>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `clif_f16_size`.
pub(super) unsafe fn iafa0e7272e655374(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = i4c296305b58340b9(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z8), splat64(0u64));
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<8> = lo(t6);
		let t8: R<8>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words8(t7);
			let mut t11 = [0u32; 32];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat(t10[j]);
				let t14 = i520caa401f923901(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs8(t11);
		} else {
			t8 = i520caa401f923901(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `atoms_word`.
#[inline]
pub(super) unsafe fn ib0009ebe6ac156ae(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any_n(&live) { return res; }
	res = (a0.wrapping_add(a1.wrapping_add(x1 as u64) as usize) as *const u64).read_unaligned();
	return res;
}

/// `merge_digests_items_n`.
pub(super) unsafe fn ib0af1c21bfeef0ca(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t15 = i52a33c8f4bf24118(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		let t16 = splat(64u32);
		let t17 = t15 + t16;
		let t18 = splat(1u32);
		let t19 = t17 - t18;
		let t20: R<8> = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6))));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn ib0ba069120a74766(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i2a9c15b9e860e4ec(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat_n(1023u32);
	let t3 = x2 & t2;
	let t4 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo_n(t4);
	x4 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any_n(&live) {
		let t7 = i9ef7f3f59158e0ea(l, lid0, live, x0, x1, 0u32, x2);
		x5 = lo_n(t7);
		let t8 = x3 - x4;
		let t9 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `cache_is_key`.
pub(super) unsafe fn ib115fda66721823d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0: R<2> = lo_n(x1);
	let t1 = x0 + cat_w_n(t0, Z2);
	let t2 = addrs_w_n(t1, live);
	let t3 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	let t4 = cne_r(t3, x2);
	let t5 = splat_n(4u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo_n(t6);
	let t8 = x0 + cat_w_n(t7, Z2);
	let t9 = addrs_w_n(t8, live);
	let t10 = ldj_u32_n(|j| (t9[j] as *const u8) as *const u8);
	let t11 = cne_r(t10, x3);
	let t12 = t4 | t11;
	let t13 = t12 & live;
	if any_n(&t13) {
		res = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x5 = 0u32;
	let mut t14 = live;
	loop {
		let t15 = splat_n(x5);
		let t16 = clt_r(t15, x3);
		t14 = t14 & t16;
		if !any_n(&t14) { break; }
		let t17 = i8ac7905fbc8f6ba6(l, lid0, t14, x0, x1, x5);
		let t18 = x4 + splat64_n((x5 as u64).wrapping_mul(4u64));
		let t19 = addrs_w_n(t18, t14);
		let t20 = ldj_u32_n(|j| (t19[j] as *const u8) as *const u8);
		let t21 = cne_r(t17, t20);
		let t22 = t21 & t14;
		if any_n(&t22) {
			let t23 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t14, t23, res);
			live = live & !t14;
		}
		let t24 = t14 & live;
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
		t14 = t14 & live;
	}
	if any_n(&live) {
		let t26 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t26, res);
		return res;
	}
	res
}

/// `rr_entry`.
pub(super) unsafe fn ib158490b28c2bd72(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i7739fb52b77b7fc1(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(336u32);
	let t5 = t4 + t3;
	let t6: R<8> = lo(t5);
	let t7 = (*x0)[3] + cat_w(t6, Z8);
	res = lda_u32(t7, live);
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn ib16d8e7ba418c146(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iccb433f8e3c5766b(l, lid0, live, x0, x1);
	let t1 = splat_n(65535u32);
	res = t0 & t1;
	return res;
}

/// `room_of_room_of_items_inner`.
pub(super) unsafe fn ib1c9b28e86615582(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(i6043c0ce46caf38a(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i6043c0ce46caf38a(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i6043c0ce46caf38a(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i6043c0ce46caf38a(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `ord_place_pass`.
pub(super) unsafe fn ib24e71e0c685f9ff(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any_n(&live) { return; }
	x8 = i0902f18352205842(l, lid0, live, x1, x2, x4, x5);
	x9 = i397e4d1c91686893(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat_n(4u32);
	let t1 = t0 * x7;
	let t2 = x8 + t1;
	let t3: R<2> = lo_n(t2);
	let t4 = x3 + cat_w_n(t3, Z2);
	let t5 = addrs_w_n(t4, live);
	let t6 = ldj_u32_n(|j| (t5[j] as *const u8) as *const u8);
	let t7: R<2> = lo_n(x2);
	let t8 = x1 + cat_w_n(t7, Z2);
	let t9 = addrs_w_n(t8, live);
	let t10 = ldj_u32_n(|j| (t9[j] as *const u8) as *const u8);
	let t11 = id8f0e64ffad984cf(l, lid0, live, x0b, x0i, x3, x8, x6, t10, x7);
	let t12 = t0 * t11;
	let t13 = x9 + t12;
	let t14: R<2> = lo_n(t13);
	let t15 = x3 + cat_w_n(t14, Z2);
	sta_u32_n(t15, live, t6);
}

/// `phase_seal`.
pub(super) unsafe fn ib2b2628c4c66fd6c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<4>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x1i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x1b as *const u8, t1, 64);
	let t3 = t2 + splat64_n(8u64);
	let t4 = addrs_w_n(t3, live);
	x4 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t5 = Z2;
	x5 = t5;
	x6 = t5;
	let t6 = ceq_r(x4, t5);
	let t7 = live & t6;
	if any_n(&t7) {
		let t8 = icb5ef88dc7db2250(l, lid0, t7, x2);
		let t9 = id636453c870f835d(l, lid0, t7, x2, t8);
		x5 = bsl_r(t7, t9, x5);
		let t10 = i271e05f276ffb34c(l, lid0, t7, x2);
		let t11 = id636453c870f835d(l, lid0, t7, x2, t10);
		x6 = bsl_r(t7, t11, x6);
		let t12 = x2 + splat64_n(360u64);
		sta_u32_n(t12, t7, x5);
		let t13 = x2 + splat64_n(364u64);
		sta_u32_n(t13, t7, x6);
		let t14 = i68e51a3a3fe798a6(l, lid0, t7, x2);
		let t15 = id636453c870f835d(l, lid0, t7, x2, t14);
		let t16 = x2 + splat64_n(368u64);
		sta_u32_n(t16, t7, t15);
		let t17 = ix_on_n(t7, t0);
		let t18 = ld_u64_n(x1b as *const u8, t17, 64);
		let t19 = t18 + splat64_n(40u64);
		let t20 = addrs_w_n(t19, t7);
		let t21 = ldj_u64_n(|j| (t20[j] as *const u8) as *const u8);
		let t22 = x2 + splat64_n(376u64);
		sta_u64_n(t22, t7, t21);
		let t23 = x2 + splat64_n(332u64);
		let t24 = splat_n(2u32);
		sta_u32_n(t23, t7, t24);
	}
	let t25 = eq64_n(x3, splat64_n(0u64));
	let t26 = t25 & live;
	if any_n(&t26) {
		return;
	}
	let t27 = x3 + splat64_n(320u64);
	let t28 = splat64_n(48u64);
	sta_u64_n(t27, live, t28);
	let t29 = x3 + splat64_n(328u64);
	let t30 = cat_w_n(lo_n(x4), Z2);
	sta_u64_n(t29, live, t30);
	let t31 = i664ac232a0ea22b6(l, lid0, live, x1b, x1i);
	let t32 = x3 + splat64_n(336u64);
	let t33 = cat_w_n(lo_n(t31), Z2);
	sta_u64_n(t32, live, t33);
	let t34 = x3 + splat64_n(344u64);
	let t35 = cat_w_n(lo_n(x5), Z2);
	sta_u64_n(t34, live, t35);
	let t36 = x3 + splat64_n(352u64);
	let t37 = cat_w_n(lo_n(x6), Z2);
	sta_u64_n(t36, live, t37);
	let t38 = ceq_r(x4, t5);
	let mut t39 = Z4;
	let t40 = live & t38;
	let t41 = live & !t38;
	if any_n(&t40) {
		let t42 = iota_n(x0i);
		let t43 = ix_on_n(t40, t42);
		let t44 = ld_u64_n(x0b as *const u8, t43, 40);
		let t45 = ix_on_n(t40, t42);
		let t46 = ld_u32_n(x0b.wrapping_add(32u64 as usize) as *const u8, t45, 40);
		let t47: R<2> = lo_n(x5);
		let t48: R<2> = lo_n(x6);
		let t49 = cat_w_n(t47, Z2) + cat_w_n(t48, Z2);
		let t50: R<4>;
		let t51 = bits_n(&t40);
		if t51.count_ones() <= 2 {
			let t52 = words4(t44);
			let t53 = words2(t46);
			let t54 = words4(t49);
			let mut t55 = [0u32; 16];
			let mut t56 = t51;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = splat64_n((((t52[8 + j] as u64) << 32 | t52[j] as u64) as usize as *const u8) as usize as u64);
				let t58 = splat_n(t53[j]);
				let t59 = splat64_n((t54[8 + j] as u64) << 32 | t54[j] as u64);
				let t60 = i36d709deb2d90c18(l, lid0, splat_n(u32::MAX), t57, t58, t59);
				t55[j] = vgetq_lane_u32::<0>(t60[0]);
				t55[8 + j] = vgetq_lane_u32::<0>(t60[2]);
			}
			t50 = regs4(t55);
		} else {
			t50 = i36d709deb2d90c18(l, lid0, t40, t44, t46, t49);
		}
		t39 = bsl_w_n(t40, t50, t39);
	}
	{
		let t61 = splat64_n(0u64);
		t39 = bsl_w_n(t41, t61, t39);
	}
	let t62 = x3 + splat64_n(360u64);
	sta_u64_n(t62, live, t39);
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn ib306dcff0f8faf30(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(iea504be7be73463c(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(iea504be7be73463c(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(iea504be7be73463c(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(iea504be7be73463c(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ib41dfc87a221e6a4(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = ib158490b28c2bd72(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z8;
	res = cne_r(t2, t3);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ib4558ec497a9ba51(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ieb2ecfc5108f8295(l, lid0, live, x0, x1, x2);
	let t1 = i3a4260c62a87aafa(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `phase_scan`.
pub(super) unsafe fn ib509071126ef2f90(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = splat(u32::MAX);
	let t0 = iota(x0i);
	let t1 = ld_u64(x0b as *const u8, t0, 64);
	let t2 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t0, 64);
	x4 = i79fa667414701705(l, lid0, t1, t2, t3, x1, x2, arg8);
	let t4 = ld_u64(x0b as *const u8, t0, 64);
	let t5 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t6 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t0, 64);
	x5 = i79fa667414701705(l, lid0, t4, t5, t6, x1, x2, arg8);
	if (((x1) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 31))) {
		return;
	} else {
		let t7 = iota(x1);
		let t8 = Z8;
		let t9 = cne_r(t7, t8);
		let t10 = live & t9;
		{
			live = live & !t10;
		}
		if any(&live) {
			let t11 = ix_on(live, t0);
			let t12 = ld_u64(x0b as *const u8, t11, 64);
			let t13 = ix_on(live, t0);
			let t14 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t13, 64);
			let t15 = ix_on(live, t0);
			let t16 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t15, 64);
			let t17 = splat(4u32);
			let t18 = t17 * t16;
			let t19 = t14 + t18;
			let t20: R<8> = lo(t19);
			let t21 = t12 + cat_w(t20, Z8);
			sta_u32(t21, live, x4);
			let t22 = ix_on(live, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 64);
			let t24 = ix_on(live, t0);
			let t25 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t24, 64);
			let t26 = ix_on(live, t0);
			let t27 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t26, 64);
			let t28 = t17 * t27;
			let t29 = t25 + t28;
			let t30: R<8> = lo(t29);
			let t31 = t23 + cat_w(t30, Z8);
			sta_u32(t31, live, x5);
			let t32 = ix_on(live, t0);
			let t33 = ld_u64(x0b as *const u8, t32, 64);
			let t34 = t33 + splat64(0u64);
			sta_u32(t34, live, x4);
			let t35 = ix_on(live, t0);
			let t36 = ld_u64(x0b as *const u8, t35, 64);
			let t37 = t36 + splat64(4u64);
			sta_u32(t37, live, x5);
			let t38 = ix_on(live, t0);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(live, t0);
			let t41 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t40, 64);
			let t42 = t17 * x4;
			let t43 = t41 + t42;
			let t44: R<8> = lo(t43);
			let t45 = t39 + cat_w(t44, Z8);
			sta_u32(t45, live, x5);
		}
	}
}

/// `atoms_end`.
pub(super) unsafe fn ib52cbb4a81ccb343(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 64u32, 8u32);
	let t4 = splat64(8u64) * x1;
	let t5 = t3 + t4;
	let t6 = t2 + t5;
	res = lda_u64(t6, live);
	return res;
}

/// `rr_sym_at`.
pub(super) unsafe fn ib58998512709c447(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(16u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = t2 + splat64_n(344u64);
	let t4 = addrs_w_n(t3, live);
	let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t6 = x0 + splat64_n(16u64);
	let t7 = addrs_w_n(t6, live);
	let t8 = ldj_u64_n(|j| (t7[j] as *const u8) as *const u8);
	let t9 = t8 + splat64_n(348u64);
	let t10 = addrs_w_n(t9, live);
	let t11 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t12 = t5 + t11;
	let t13 = splat_n(7u32);
	let t14 = t12 + t13;
	let t15 = splat_n(!7u32);
	let t16 = t14 & t15;
	let t17 = splat_n(488u32);
	let t18 = t17 + t16;
	let t19 = splat_n(8u32);
	let t20 = t19 * x1;
	let t21 = t18 + t20;
	res = cat_w_n(lo_n(t21), Z2);
	return res;
}

/// `syms_n`.
#[inline]
pub(super) unsafe fn ib5a69d77eab126c2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `consolidate_xpasses_items_inner`.
pub(super) unsafe fn ib5e8bdc085c52841(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i165b518729c8f046(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `runs_set`.
pub(super) unsafe fn ib675ea44b080267e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = x0 + splat64_n(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	let t1 = addrs_w_n(t0, live);
	x4 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t2 = x0 + splat64_n(376u32.wrapping_add(x2) as u64);
	let t3 = addrs_w_n(t2, live);
	let t4 = ldj_u8_n(|j| (t3[j] as *const u8) as *const u8);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	{
		let t8 = splat_n(8u32);
		let t9 = t8 * x1;
		let t10: R<2> = lo_n(t9);
		let t11 = x4 + cat_w_n(t10, Z2);
		let t12 = x0 + t11;
		sta_u64_n(t12, t7, x3);
	}
	let t13 = live & !t6;
	{
		let t14: R<2> = lo_n(x3);
		let t15 = splat_n(4u32);
		let t16 = t15 * x1;
		let t17: R<2> = lo_n(t16);
		let t18 = x4 + cat_w_n(t17, Z2);
		let t19 = x0 + t18;
		sta_u32_n(t19, t13, t14);
	}
}

/// `atom_hash`.
pub(super) unsafe fn ib76838b2758a46a9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x1 = splat64_n(2611923443488327891u64);
	let t0 = splat64_n(0u64);
	x2 = t0;
	let t1 = iota_n(x0i);
	let t2 = ix_on_n(live, t1);
	x3 = ld_u32_n(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i388042f0d523f79c(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat_n(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any_n(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat_n(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any_n(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat_n(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat_n(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo_n(t15);
			let t20: R<2> = lo_n(t18);
			let t21 = shlv64_n(cat_w_n(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w_n(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat_n(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27 = iad9102e4d6355f23(l, lid0, t26, x1, x2);
				x1 = bsl_w_n(t26, t27, x1);
				x2 = bsl_w_n(t26, t0, x2);
			}
			let t28 = t10 & live;
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = x6 - t28;
		}
	}
	let t31: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t32 = cne_r(t31, t3);
	let t33 = live & t32;
	{
		let t34 = iad9102e4d6355f23(l, lid0, t33, x1, x2);
		x1 = bsl_w_n(t33, t34, x1);
	}
	let t35 = cat_w_n(lo_n(x6), Z2);
	res = iad9102e4d6355f23(l, lid0, live, x1, t35);
	return res;
}

/// `consolidate_sketch_inner`.
pub(super) unsafe fn ib7ef3b50233655f3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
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
	i24af1159cbc081bc(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `layer_part_of`.
pub(super) unsafe fn ib81baa8222201241(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = splat_n(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64_n(0i64 as u64);
		t5 = bsl_w_n(t6, t8, t5);
	}
	if any_n(&t7) {
		let t9 = ix_on_n(t7, t0);
		let t10 = ld_u32_n(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = i78532fe597dd0a72(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w_n(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn ib8570f6411ba0096(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `intern_hash_inner`.
pub(super) unsafe fn ib8d9159128b31166(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9, mut x13, mut x14] = [Z2; 4];
	let [mut x15, mut x16] = [Z4; 2];
	let mut live = splat_n(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat_n(32u32);
	let t3 = x7 * t2;
	let t4 = iota_n(gid0);
	x9 = t4 - t3;
	let t5 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any_n(&t7) {
		let t9 = i5fa2641f06b4ba65(l, lid0, t7, arg5);
		let t10 = splat_n(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any_n(&live) {
		let t11 = i96e5f21a570fdd25(l, lid0, live, arg0, arg1, arg2);
		let t12 = splat64_n(arg0 as usize as u64);
		let t13 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ifa34a76351e5b729(l, lid0, live, t12, t13);
		let t15 = i84e0213af4163bf1(l, lid0, live, t14);
		let t16 = iota_n(0u32);
		let t17: R<2> = R(core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168))));
		let t18: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168))));
		let t19 = cat_w_n(lo_n(t17), lo_n(t18));
		let t20 = splat64_n((t11.as_ptr() as *const u8) as usize as u64) + t19;
		let t21 = cat_w_n(lo_n(t20), hi_n(t20));
		let t22 = ice139db1868f9928(l, lid0, live, t21, x9);
		x13 = t0;
		x14 = t0;
		let t23 = ix_on_n(live, t16);
		let t24 = ld_u8_n((t22.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t23, 56);
		let t25 = tst_r(t24, t24);
		let t26 = live & t25;
		if any_n(&t26) {
			let t27 = ib76838b2758a46a9(l, lid0, t26, t22.as_ptr() as *const u8, 0u32);
			let t28 = i77fccbe397483885(l, lid0, t26, t15.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t27);
			x13 = bsl_r(t26, t28, x13);
			let t29 = splat_n(4294967295u32);
			let t30 = ceq_r(x13, t29);
			let t31 = t26 & t30;
			if any_n(&t31) {
				let t32 = ix_on_n(t31, t16);
				let t33 = ld_u8_n((t22.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t32, 56);
				let t34 = tst_r(t33, t33);
				let mut t35 = Z2;
				let t36 = t31 & t34;
				let t37 = t31 & !t34;
				{
					t35 = bsl_r(t36, t29, t35);
				}
				{
					let t38 = splat_n(4294967294u32);
					t35 = bsl_r(t37, t38, t35);
				}
				x13 = bsl_r(t31, t35, x13);
			}
		}
		let t39 = ix_on_n(live, t16);
		let t40 = ld_u8_n((t22.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t39, 56);
		let t41 = tst_r(t40, t40);
		let t42 = live & t41;
		if any_n(&t42) {
			let t43 = ib76838b2758a46a9(l, lid0, t42, (t22.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			let t44 = i77fccbe397483885(l, lid0, t42, t15.as_ptr() as *const u8, 0u32, (t22.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t43);
			x14 = bsl_r(t42, t44, x14);
			let t45 = splat_n(4294967295u32);
			let t46 = ceq_r(x14, t45);
			let t47 = t42 & t46;
			{
				x14 = bsl_r(t47, t45, x14);
			}
		}
		let t48 = splat64_n(arg0 as usize as u64);
		let t49 = splat_n((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = ifa34a76351e5b729(l, lid0, live, t48, t49);
		let t50 = addrs_w_n(x15, live);
		let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168))));
		let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168))));
		let t53 = cat_w_n(lo_n(t51), lo_n(t52));
		let t54 = splat64_n((t11.as_ptr() as *const u8) as usize as u64) + t53;
		let t55 = cat_w_n(lo_n(t54), hi_n(t54));
		x16 = ib58998512709c447(l, lid0, live, t55, x9);
		let t56 = x15 + x16;
		sta_u32_n(t56, live, x13);
		let t57 = x16 + splat64_n(4u64);
		let t58 = x15 + t57;
		sta_u32_n(t58, live, x14);
	}
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn ib8fa665a5a6f0b4e(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat(1u32);
	let t2 = t0 + t1;
	let t3 = splat(24u32);
	res = t3 * t2;
	return res;
}

/// `src_item`.
pub(super) unsafe fn ib9ca377d109d2ecc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 64]; 8] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z2; 16];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 40);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u32_n(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 40);
	let t5 = iaf29fa530fc3ee75(l, lid0, live, t2, t4);
	let t6 = iota_n(0u32);
	let t7 = ix_on_n(live, t6);
	x4_0 = ld_u32_n((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = ix_on_n(live, t6);
	x4_4 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
	let t9 = ix_on_n(live, t6);
	x4_8 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
	let t10 = ix_on_n(live, t6);
	x4_12 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
	let t11 = ix_on_n(live, t6);
	x4_16 = ld_u64_n((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
	let t12 = addrs_w_n(x4_16, live);
	let t13 = ix_on_n(live, t6);
	x4_24 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
	let t14 = ix_on_n(live, t6);
	x4_28 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
	let t15 = ix_on_n(live, t6);
	x4_32 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
	let t16 = ix_on_n(live, t6);
	x4_36 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
	let t17 = ix_on_n(live, t6);
	x4_40 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
	let t18 = ix_on_n(live, t6);
	x4_44 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
	let t19 = ix_on_n(live, t6);
	x4_48 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
	let t20 = ix_on_n(live, t6);
	x4_52 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
	let t21 = ix_on_n(live, t6);
	x4_56 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
	let t22 = ix_on_n(live, t6);
	x4_60 = ld_u32_n((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
	x5 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = splat_n(if true { u32::MAX } else { 0 });
		t23 = t23 & t24;
		if !any_n(&t23) { break; }
		x6 = x4_36 - x4_32;
		let mut t25 = [[0u8; 64]; 8];
		let t26 = words2(x4_0);
		let t27 = words2(x4_4);
		let t28 = words2(x4_8);
		let t29 = words2(x4_12);
		let t30 = words4(x4_16);
		let t31 = words2(x4_24);
		let t32 = words2(x4_28);
		let t33 = words2(x4_32);
		let t34 = words2(x4_36);
		let t35 = words2(x4_40);
		let t36 = words2(x4_44);
		let t37 = words2(x4_48);
		let t38 = words2(x4_52);
		let t39 = words2(x4_56);
		let t40 = words2(x4_60);
		for j in 0..8 { (t25[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t26[j]); (t25[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t34[j]); (t25[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t35[j]); (t25[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t36[j]); (t25[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t37[j]); (t25[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t38[j]); (t25[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t39[j]); (t25[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t40[j]); }
		x7 = i39bd1bf0a8ae12a4(l, lid0, t23, t25.as_ptr() as *const u8, 0u32);
		let t41 = x6 + x7;
		let t42 = clt_r(x1, t41);
		let t43 = ix_on_n(t23, t0);
		let t44 = ld_u32_n(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 40);
		let t45 = splat_n(x5.wrapping_add(1u32));
		let t46 = ceq_r(t45, t44);
		let t47 = t42 | t46;
		let t48 = t23 & t47;
		if any_n(&t48) {
			let t49 = cge_r(x1, x6);
			(*x3) = bsl_r(t48, t49, *x3);
			let mut t50 = Z2;
			let t51 = t48 & (*x3);
			let t52 = t48 & !(*x3);
			if any_n(&t51) {
				let t53 = if7e9a9d8c599d6f9(l, lid0, t51, x4_16);
				let t54 = t53 + x1;
				let t55 = t54 - x6;
				let t56 = splat_n(1u32);
				let t57 = ic3c3d5bf3f123ba8(l, lid0, t51, x4_16, t55, t56);
				let t58: R<2> = lo_n(t57);
				t50 = bsl_r(t51, t58, t50);
			}
			{
				let t59 = x4_32 + x1;
				t50 = bsl_r(t52, t59, t50);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t48, t50, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let mut t60 = [[0u8; 64]; 8];
			let t61 = words2(x4_0);
			let t62 = words2(x4_4);
			let t63 = words2(x4_8);
			let t64 = words2(x4_12);
			let t65 = words4(x4_16);
			let t66 = words2(x4_24);
			let t67 = words2(x4_28);
			let t68 = words2(x4_32);
			let t69 = words2(x4_36);
			let t70 = words2(x4_40);
			let t71 = words2(x4_44);
			let t72 = words2(x4_48);
			let t73 = words2(x4_52);
			let t74 = words2(x4_56);
			let t75 = words2(x4_60);
			for j in 0..8 { (t60[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t61[j]); (t60[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t62[j]); (t60[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t63[j]); (t60[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t64[j]); (t60[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8); (t60[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t66[j]); (t60[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t67[j]); (t60[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t68[j]); (t60[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t69[j]); (t60[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t70[j]); (t60[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t71[j]); (t60[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t72[j]); (t60[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t73[j]); (t60[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t74[j]); (t60[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t75[j]); }
			let t76 = words2(t48);
			for j in 0..8 { if t76[j] != 0 { res[j] = (((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = live & !t48;
		}
		let t77 = t23 & live;
		if any_n(&t77) {
			let t78 = x6 + x7;
			x1 = x1 - t78;
			let t79 = ix_on_n(t77, t0);
			let t80 = ld_u64_n(x0b as *const u8, t79, 40);
			let t81 = iaf29fa530fc3ee75(l, lid0, t77, t80, x4_40);
			let t82 = ix_on_n(t77, t6);
			x4_0 = ld_u32_n((t81.as_ptr() as *const u8) as *const u8, t82, 64);
			let t83 = ix_on_n(t77, t6);
			x4_4 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t83, 64);
			let t84 = ix_on_n(t77, t6);
			x4_8 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(8) as *const u8, t84, 64);
			let t85 = ix_on_n(t77, t6);
			x4_12 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(12) as *const u8, t85, 64);
			let t86 = ix_on_n(t77, t6);
			x4_16 = ld_u64_n((t81.as_ptr() as *const u8).wrapping_add(16) as *const u8, t86, 64);
			let t87 = addrs_w_n(x4_16, t77);
			let t88 = ix_on_n(t77, t6);
			x4_24 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(24) as *const u8, t88, 64);
			let t89 = ix_on_n(t77, t6);
			x4_28 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(28) as *const u8, t89, 64);
			let t90 = ix_on_n(t77, t6);
			x4_32 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(32) as *const u8, t90, 64);
			let t91 = ix_on_n(t77, t6);
			x4_36 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(36) as *const u8, t91, 64);
			let t92 = ix_on_n(t77, t6);
			x4_40 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(40) as *const u8, t92, 64);
			let t93 = ix_on_n(t77, t6);
			x4_44 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(44) as *const u8, t93, 64);
			let t94 = ix_on_n(t77, t6);
			x4_48 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(48) as *const u8, t94, 64);
			let t95 = ix_on_n(t77, t6);
			x4_52 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(52) as *const u8, t95, 64);
			let t96 = ix_on_n(t77, t6);
			x4_56 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(56) as *const u8, t96, 64);
			let t97 = ix_on_n(t77, t6);
			x4_60 = ld_u32_n((t81.as_ptr() as *const u8).wrapping_add(60) as *const u8, t97, 64);
		}
		let t98 = t23 & live;
		let t99 = x5;
		x5 = x5.wrapping_add(1u32);
		t23 = t23 & live;
	}
	res
}

/// `clif_rows_put`.
pub(super) unsafe fn ib9d2de1b3b83fd6c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: u32, x4: R<4>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x24, mut x27] = [Z2; 13];
	let [mut x5, mut x8, mut x10, mut x25] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat64_n(0u64);
	x5 = t0;
	let t1 = Z2;
	x6 = t1;
	x7 = 0u32;
	x8 = t0;
	x9 = t1;
	x10 = t0;
	x11 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = x5 + splat64_n(4u64);
	let t3 = x0 + t2;
	let t4 = addrs_w_n(t3, live);
	x12 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t5 = x5 + splat64_n(20u64);
	let t6 = x0 + t5;
	let t7 = addrs_w_n(t6, live);
	x13 = ldj_u32_n(|j| (t7[j] as *const u8) as *const u8);
	let t8 = clt_r(x6, x12);
	x14 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r])));
	let t9 = splat_n(x7);
	let t10 = clt_r(t9, x13);
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t10[r])));
	let t11 = x14 & x15;
	x16 = R(core::array::from_fn(|r| vandq_u32(t11[r], vdupq_n_u32(255))));
	let t12 = splat_n(0i32 as u32);
	let t13 = cne_r(x16, t12);
	let t14 = live & t13;
	{
		x10 = i829078b6d3fdf0d0(l, lid0, t14, x0, x5, x6, x7);
		x17 = icf89752611189fbc(l, lid0, t14, x0, x5, x7);
		let t15 = splat_n(4u32);
		let t16 = ceq_r(x17, t15);
		x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r])));
		let t17 = cne_r(x18, t12);
		let t18 = t14 & t17;
		{
			x19 = lo_n(x8);
			let t19 = cat_w_n(lo_n(x19), Z2);
			i1acec1bcf7b43948(l, lid0, t18, x0, x10, t19);
			x20 = 1u32;
			x21 = x20;
			let t20 = splat_n(x21);
			x11 = bsl_r(t18, t20, x11);
		}
		let t21 = t14 & !t17;
		{
			id209931de3e56fec(l, lid0, t21, x0, x10, x8);
			x22 = 1u32;
			x23 = x22;
			let t22 = splat_n(x23);
			x11 = bsl_r(t21, t22, x11);
		}
		x24 = x11;
		x9 = bsl_r(t14, x24, x9);
	}
	let t23 = live & !t13;
	{
		x25 = x5 + splat64_n(16u64);
		x26 = 1u32;
		x27 = i8df7e8a7a34e5d63(l, lid0, t23, x0, x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t24 = splat_n(x29);
		x9 = bsl_r(t23, t24, x9);
	}
	res = x9;
	return res;
}

/// `desc_row`.
pub(super) unsafe fn ibae9190203e8b5dd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = addrs_w_n(x0, live);
	x2 = ldj_u64_n(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64_n(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w_n(x3, live);
	let t4 = splat64_n(0u64);
	x4 = t4;
	x5 = x2;
	let mut t5 = live;
	loop {
		let t6 = bits_n(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words2(x1);
				let mut x1_j: u32 = t8[j];
				let t9 = words4(x3);
				let mut x3_j: *const u8 = ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8;
				let t10 = words4(x4);
				let mut x4_j: u64 = (t10[8 + j] as u64) << 32 | t10[j] as u64;
				let t11 = words4(x5);
				let mut x5_j: u64 = (t11[8 + j] as u64) << 32 | t11[j] as u64;
				let t12 = words4(x6);
				let mut x6_j: u64 = (t12[8 + j] as u64) << 32 | t12[j] as u64;
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u64).unwrap_or(0);
					if (((x3_j.wrapping_add((x6_j).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u64);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t13 = words4(x4);
				t13[j] = x4_j as u32;
				t13[8 + j] = (x4_j as u64 >> 32) as u32;
				x4 = regs4(t13);
				let mut t14 = words4(x5);
				t14[j] = x5_j as u32;
				t14[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t14);
				let mut t15 = words4(x6);
				t15[j] = x6_j as u32;
				t15[8 + j] = (x6_j as u64 >> 32) as u32;
				x6 = regs4(t15);
			}
			break;
		}
		let t16 = lt64_n(x4, x5);
		t5 = t5 & t16;
		if !any_n(&t5) { break; }
		let t17 = x4 + x5;
		let t18 = splat_n(2u32);
		let (mut t19xl, mut t19xh, mut t19yl, mut t19yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t19xl.as_mut_ptr().add(0), t17[0]); vst1q_u32(t19xh.as_mut_ptr().add(0), t17[2]); vst1q_u32(t19yl.as_mut_ptr().add(0), t18[0]); vst1q_u32(t19yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(4), t17[1]); vst1q_u32(t19xh.as_mut_ptr().add(4), t17[3]); vst1q_u32(t19yl.as_mut_ptr().add(4), t18[1]); vst1q_u32(t19yh.as_mut_ptr().add(4), Z);
		for j in 0..8 { let q = (((t19xh[j] as u64) << 32 | t19xl[j] as u64) as u64).checked_div(((t19yh[j] as u64) << 32 | t19yl[j] as u64) as u64).unwrap_or(0) as u64; t19xl[j] = q as u32; t19xh[j] = (q >> 32) as u32; }
		let t20: R<2> = R([vld1q_u32(t19xl.as_ptr().add(0)), vld1q_u32(t19xl.as_ptr().add(4))]);
		let t21: R<2> = R([vld1q_u32(t19xh.as_ptr().add(0)), vld1q_u32(t19xh.as_ptr().add(4))]);
		x6 = cat_w_n(t20, t21);
		let t22 = x6 * splat64_n(32u64);
		let t23 = x3 + t22;
		let t24 = addrs_w_n(t23, t5);
		let t25 = ldj_u32_n(|j| (t24[j] as *const u8) as *const u8);
		let t26 = clt_r(t25, x1);
		let t27 = t5 & t26;
		{
			let t28 = x6 + splat64_n(1u64);
			x4 = bsl_w_n(t27, t28, x4);
		}
		let t29 = t5 & !t26;
		{
			x5 = bsl_w_n(t29, x6, x5);
		}
	}
	let t30 = lt64_n(x4, x2);
	let t31 = x4 * splat64_n(32u64);
	let t32 = x3 + t31;
	let t33 = addrs_w_n(t32, live);
	let t34 = ldj_u32_n(|j| (t33[j] as *const u8) as *const u8);
	let t35 = ceq_r(t34, x1);
	let t36 = t30 & t35;
	let mut t37 = Z4;
	let t38 = live & t36;
	let t39 = live & !t36;
	{
		let t40 = x4 * splat64_n(32u64);
		let t41 = x3 + t40;
		t37 = bsl_w_n(t38, t41, t37);
	}
	{
		t37 = bsl_w_n(t39, t4, t37);
	}
	res = t37;
	return res;
}

/// `merge_open_items_inner`.
pub(super) unsafe fn ibb368ab1e11da808(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(i4c4ae921d2e5a9dc(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i4c4ae921d2e5a9dc(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i4c4ae921d2e5a9dc(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i4c4ae921d2e5a9dc(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `rel_own`.
#[inline]
pub(super) unsafe fn ibb37ebc001671faf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat_n(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w_n(lo_n(t1), Z2);
	res = i4ef8f6e07e49c1a9(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn ibb399f5c8f3860c7(l: &Launch, lid0: u32, k: R<8>, arg5_x0: *const u8, x1: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<8> = R(core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z)));
	let t1 = vmaxvq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ibb7092969b331dbe(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(48u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = splat_n(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64_n(0i64 as u64);
		t5 = bsl_w_n(t6, t8, t5);
	}
	if any_n(&t7) {
		let t9 = x0 + splat64_n(48u64);
		let t10 = addrs_w_n(t9, t7);
		let t11 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
		let t12 = i89ef443c9b4d8e6a(l, lid0, t7, x0, x1, t11);
		t5 = bsl_w_n(t7, t12, t5);
	}
	res = t5;
	return res;
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn ibb8355b0eff67020(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat_n(1u32);
	let t2 = t0 + t1;
	let t3 = splat_n(24u32);
	res = t3 * t2;
	return res;
}

/// `sk_decode_in`.
pub(super) unsafe fn ibbc72a818cf49dcc(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>, x4: bool) -> R<8> {
	let mut x5 = [[0u8; 24]; 32];
	let mut x16 = [[0u8; 24]; 32];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u64 = 0;
	let mut x17: u64 = 0;
	let mut x19: u64 = 0;
	let mut x22: u64 = 0;
	let mut x6 = Z8;
	let [mut x9, mut x12, mut x14, mut x15, mut x18, mut x20, mut x21, mut x23] = [Z16; 8];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, x1, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words8(t1);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t3[j] as usize * 24));
	let t4 = words8(t1);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t4[j] as usize * 24));
	let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t6 = words8(t1);
	stj_u8(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t6[j] as usize * 24));
	let t7 = x5.as_mut_ptr() as *const u8;
	let t8 = n32(live, 0);
	let t9 = if any_n(&t8) { ia4a2341b7e860219(l, lid0, t8, t7, 0u32) } else { Z2 };
	let t10 = n32(live, 1);
	let t11 = if any_n(&t10) { ia4a2341b7e860219(l, lid0.wrapping_add(8u32), t10, t7, 0u32.wrapping_add(8u32)) } else { Z2 };
	let t12 = n32(live, 2);
	let t13 = if any_n(&t12) { ia4a2341b7e860219(l, lid0.wrapping_add(16u32), t12, t7, 0u32.wrapping_add(16u32)) } else { Z2 };
	let t14 = n32(live, 3);
	let t15 = if any_n(&t14) { ia4a2341b7e860219(l, lid0.wrapping_add(24u32), t14, t7, 0u32.wrapping_add(24u32)) } else { Z2 };
	let t16 = j32([t9, t11, t13, t15]);
	let t17 = splat(1u32);
	let t18 = cne_r(t16, t17);
	let t19 = t18 & live;
	if any(&t19) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t20 = x5.as_mut_ptr() as *const u8;
	let t21 = n32(live, 0);
	let t22 = if any_n(&t21) { ia4a2341b7e860219(l, lid0, t21, t20, 0u32) } else { Z2 };
	let t23 = n32(live, 1);
	let t24 = if any_n(&t23) { ia4a2341b7e860219(l, lid0.wrapping_add(8u32), t23, t20, 0u32.wrapping_add(8u32)) } else { Z2 };
	let t25 = n32(live, 2);
	let t26 = if any_n(&t25) { ia4a2341b7e860219(l, lid0.wrapping_add(16u32), t25, t20, 0u32.wrapping_add(16u32)) } else { Z2 };
	let t27 = n32(live, 3);
	let t28 = if any_n(&t27) { ia4a2341b7e860219(l, lid0.wrapping_add(24u32), t27, t20, 0u32.wrapping_add(24u32)) } else { Z2 };
	x6 = j32([t22, t24, t26, t28]);
	ie4ca7f581dc0d771(l, lid0, live, x0);
	let t29 = x5.as_mut_ptr() as *const u8;
	let t30 = n32(live, 0);
	let t31 = if any_n(&t30) { i5a3991a269e56272(l, lid0, t30, t29, 0u32) } else { Z4 };
	let t32 = n32(live, 1);
	let t33 = if any_n(&t32) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t32, t29, 0u32.wrapping_add(8u32)) } else { Z4 };
	let t34 = n32(live, 2);
	let t35 = if any_n(&t34) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t34, t29, 0u32.wrapping_add(16u32)) } else { Z4 };
	let t36 = n32(live, 3);
	let t37 = if any_n(&t36) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t36, t29, 0u32.wrapping_add(24u32)) } else { Z4 };
	let t38 = j64([t31, t33, t35, t37]);
	sta_u64(x0, live, t38);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t39 = x5.as_mut_ptr() as *const u8;
		let t40 = n32(live, 0);
		let t41 = if any_n(&t40) { ia4a2341b7e860219(l, lid0, t40, t39, 0u32) } else { Z2 };
		let t42 = n32(live, 1);
		let t43 = if any_n(&t42) { ia4a2341b7e860219(l, lid0.wrapping_add(8u32), t42, t39, 0u32.wrapping_add(8u32)) } else { Z2 };
		let t44 = n32(live, 2);
		let t45 = if any_n(&t44) { ia4a2341b7e860219(l, lid0.wrapping_add(16u32), t44, t39, 0u32.wrapping_add(16u32)) } else { Z2 };
		let t46 = n32(live, 3);
		let t47 = if any_n(&t46) { ia4a2341b7e860219(l, lid0.wrapping_add(24u32), t46, t39, 0u32.wrapping_add(24u32)) } else { Z2 };
		let t48 = j32([t41, t43, t45, t47]);
		let t49 = x0 + splat64(80u64);
		let t50 = t49 + splat64(x7 as u64);
		sta_u8(t50, live, t48);
		let t51 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t52 = x5.as_mut_ptr() as *const u8;
		let t53 = n32(live, 0);
		let t54 = if any_n(&t53) { i5a3991a269e56272(l, lid0, t53, t52, 0u32) } else { Z4 };
		let t55 = n32(live, 1);
		let t56 = if any_n(&t55) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t55, t52, 0u32.wrapping_add(8u32)) } else { Z4 };
		let t57 = n32(live, 2);
		let t58 = if any_n(&t57) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t57, t52, 0u32.wrapping_add(16u32)) } else { Z4 };
		let t59 = n32(live, 3);
		let t60 = if any_n(&t59) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t59, t52, 0u32.wrapping_add(24u32)) } else { Z4 };
		let t61 = j64([t54, t56, t58, t60]);
		let t62 = i7459d2a85eb4ec94(l, lid0, live, t61);
		let t63: R<8> = lo(t62);
		let t64 = x0 + splat64(336u64);
		let t65 = t64 + splat64((x8 as u64).wrapping_mul(4u64));
		sta_u32(t65, live, t63);
		let t66 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	let t67 = x5.as_mut_ptr() as *const u8;
	let t68 = n32(live, 0);
	let t69 = if any_n(&t68) { i5a3991a269e56272(l, lid0, t68, t67, 0u32) } else { Z4 };
	let t70 = n32(live, 1);
	let t71 = if any_n(&t70) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t70, t67, 0u32.wrapping_add(8u32)) } else { Z4 };
	let t72 = n32(live, 2);
	let t73 = if any_n(&t72) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t72, t67, 0u32.wrapping_add(16u32)) } else { Z4 };
	let t74 = n32(live, 3);
	let t75 = if any_n(&t74) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t74, t67, 0u32.wrapping_add(24u32)) } else { Z4 };
	x9 = j64([t69, t71, t73, t75]);
	let t76 = ix_on(live, t1);
	let t77 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t76, 24);
	let t78: R<8> = R(core::array::from_fn(|r| vceqzq_u32(t77[r])));
	let t79 = t78 & live;
	if any(&t79) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t80 = Z8;
	let t81 = ceq_r(x6, t80);
	let t82 = t81 & live;
	if any(&t82) {
		let t83 = lt64(splat64(64u64), x9);
		let t84 = t83 & live;
		if any(&t84) {
			res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			return res;
		}
		x10 = 0u32;
		loop {
			let t85 = lt64(splat64(x10 as u64), x9);
			let t86 = t85 & live;
			if !any(&t86) { break; }
			let t87 = x5.as_mut_ptr() as *const u8;
			let t88 = n32(live, 0);
			let t89 = if any_n(&t88) { i5a3991a269e56272(l, lid0, t88, t87, 0u32) } else { Z4 };
			let t90 = n32(live, 1);
			let t91 = if any_n(&t90) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t90, t87, 0u32.wrapping_add(8u32)) } else { Z4 };
			let t92 = n32(live, 2);
			let t93 = if any_n(&t92) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t92, t87, 0u32.wrapping_add(16u32)) } else { Z4 };
			let t94 = n32(live, 3);
			let t95 = if any_n(&t94) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t94, t87, 0u32.wrapping_add(24u32)) } else { Z4 };
			let t96 = j64([t89, t91, t93, t95]);
			let t97 = i7459d2a85eb4ec94(l, lid0, live, t96);
			let t98 = x0 + splat64(1360u64);
			let t99 = t98 + splat64((x10 as u64).wrapping_mul(16u64));
			let t100 = t99 + splat64(0u64.wrapping_mul(8u64));
			sta_u64(t100, live, t97);
			let t101 = x5.as_mut_ptr() as *const u8;
			let t102 = n32(live, 0);
			let t103 = if any_n(&t102) { i5a3991a269e56272(l, lid0, t102, t101, 0u32) } else { Z4 };
			let t104 = n32(live, 1);
			let t105 = if any_n(&t104) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t104, t101, 0u32.wrapping_add(8u32)) } else { Z4 };
			let t106 = n32(live, 2);
			let t107 = if any_n(&t106) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t106, t101, 0u32.wrapping_add(16u32)) } else { Z4 };
			let t108 = n32(live, 3);
			let t109 = if any_n(&t108) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t108, t101, 0u32.wrapping_add(24u32)) } else { Z4 };
			let t110 = j64([t103, t105, t107, t109]);
			let t111 = x0 + splat64(1360u64);
			let t112 = t111 + splat64((x10 as u64).wrapping_mul(16u64));
			let t113 = t112 + splat64(1u64.wrapping_mul(8u64));
			sta_u64(t113, live, t110);
			let t114 = x0 + splat64(16u64);
			let t115 = splat64(x10.wrapping_add(1u32) as u64);
			sta_u64(t114, live, t115);
			let t116 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		let t117 = ceq_r(x6, t17);
		let t118 = t117 & live;
		if any(&t118) {
			let t119 = x5.as_mut_ptr() as *const u8;
			let t120 = n32(live, 0);
			let t121 = if any_n(&t120) { i5a3991a269e56272(l, lid0, t120, t119, 0u32) } else { Z4 };
			let t122 = n32(live, 1);
			let t123 = if any_n(&t122) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t122, t119, 0u32.wrapping_add(8u32)) } else { Z4 };
			let t124 = n32(live, 2);
			let t125 = if any_n(&t124) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t124, t119, 0u32.wrapping_add(16u32)) } else { Z4 };
			let t126 = n32(live, 3);
			let t127 = if any_n(&t126) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t126, t119, 0u32.wrapping_add(24u32)) } else { Z4 };
			let t128 = j64([t121, t123, t125, t127]);
			let t129 = i7459d2a85eb4ec94(l, lid0, live, t128);
			let t130 = x0 + splat64(24u64);
			sta_u64(t130, live, t129);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					let t131 = x0 + splat64(2384u64);
					let t132 = t131 + splat64((x11 as u64).wrapping_mul(4u64));
					sta_u32(t132, live, t80);
					let t133 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			let t134 = x0 + splat64(40u64);
			let t135 = splat64(0u64);
			sta_u64(t134, live, t135);
			let t136 = x0 + splat64(32u64);
			sta_u64(t136, live, t135);
			x12 = t135;
			x13 = 0u64;
			let mut t137 = live;
			loop {
				let t138 = lt64(splat64(x13), x9);
				t137 = t137 & t138;
				if !any(&t137) { break; }
				let t139 = x5.as_mut_ptr() as *const u8;
				let t140 = n32(t137, 0);
				let t141 = if any_n(&t140) { i5a3991a269e56272(l, lid0, t140, t139, 0u32) } else { Z4 };
				let t142 = n32(t137, 1);
				let t143 = if any_n(&t142) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t142, t139, 0u32.wrapping_add(8u32)) } else { Z4 };
				let t144 = n32(t137, 2);
				let t145 = if any_n(&t144) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t144, t139, 0u32.wrapping_add(16u32)) } else { Z4 };
				let t146 = n32(t137, 3);
				let t147 = if any_n(&t146) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t146, t139, 0u32.wrapping_add(24u32)) } else { Z4 };
				x14 = j64([t141, t143, t145, t147]);
				x12 = x12 + x14;
				let t148 = eq64(x14, splat64(0u64));
				let t149: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 > 0u64 { u32::MAX } else { 0 }), t148[r])));
				let t150 = ge64(x12, splat64(4096u64));
				let t151 = t149 | t150;
				let t152 = t151 & t137;
				if any(&t152) {
					let t153 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t137, t153, res);
					live = live & !t137;
				}
				let t154 = t137 & live;
				if any(&t154) {
					let t155 = x5.as_mut_ptr() as *const u8;
					let t156 = n32(t137, 0);
					let t157 = if any_n(&t156) { i5a3991a269e56272(l, lid0, t156, t155, 0u32) } else { Z4 };
					let t158 = n32(t137, 1);
					let t159 = if any_n(&t158) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t158, t155, 0u32.wrapping_add(8u32)) } else { Z4 };
					let t160 = n32(t137, 2);
					let t161 = if any_n(&t160) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t160, t155, 0u32.wrapping_add(16u32)) } else { Z4 };
					let t162 = n32(t137, 3);
					let t163 = if any_n(&t162) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t162, t155, 0u32.wrapping_add(24u32)) } else { Z4 };
					x15 = j64([t157, t159, t161, t163]);
					let t164: R<8> = lo(x15);
					let t165 = x0 + splat64(2384u64);
					let t166 = x12 * splat64(4u64);
					let t167 = t165 + t166;
					sta_u32(t167, t137, t164);
					let t168 = x0 + splat64(32u64);
					let t169 = lda_u64(t168, t137);
					let t170 = t169;
					let t171 = t169 + splat64(1u64);
					sta_u64(t168, t137, t171);
					let t172 = x0 + splat64(40u64);
					let t173 = lda_u64(t172, t137);
					let t174 = x15 * x15;
					let t175 = t173 + t174;
					sta_u64(t172, t137, t175);
				}
				let t176 = t137 & live;
				let t177 = x13;
				x13 = x13.wrapping_add(1u64);
				t137 = t137 & live;
			}
			if any(&live) {
				let t178 = x0 + splat64(8u64);
				let t179 = splat64(1u64);
				sta_u64(t178, live, t179);
				let t180 = x0 + splat64(16u64);
				let t181 = splat64(18446744073709551615u64);
				sta_u64(t180, live, t181);
			}
		} else {
			let t182 = splat(2u32);
			let t183 = ceq_r(x6, t182);
			let t184 = t183 & live;
			if any(&t184) {
				let t185 = words8(live);
				for j in 0..32 { if t185[j] != 0 { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t186 = live;
				loop {
					let t187 = lt64(splat64(x17), x9);
					t186 = t186 & t187;
					if !any(&t186) { break; }
					let t188 = x5.as_mut_ptr() as *const u8;
					let t189 = n32(t186, 0);
					let t190 = if any_n(&t189) { i5a3991a269e56272(l, lid0, t189, t188, 0u32) } else { Z4 };
					let t191 = n32(t186, 1);
					let t192 = if any_n(&t191) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t191, t188, 0u32.wrapping_add(8u32)) } else { Z4 };
					let t193 = n32(t186, 2);
					let t194 = if any_n(&t193) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t193, t188, 0u32.wrapping_add(16u32)) } else { Z4 };
					let t195 = n32(t186, 3);
					let t196 = if any_n(&t195) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t195, t188, 0u32.wrapping_add(24u32)) } else { Z4 };
					x18 = j64([t190, t192, t194, t196]);
					let t197 = x5.as_mut_ptr() as *const u8;
					let t198 = n32(t186, 0);
					let t199 = if any_n(&t198) { i5a3991a269e56272(l, lid0, t198, t197, 0u32) } else { Z4 };
					let t200 = n32(t186, 1);
					let t201 = if any_n(&t200) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t200, t197, 0u32.wrapping_add(8u32)) } else { Z4 };
					let t202 = n32(t186, 2);
					let t203 = if any_n(&t202) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t202, t197, 0u32.wrapping_add(16u32)) } else { Z4 };
					let t204 = n32(t186, 3);
					let t205 = if any_n(&t204) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t204, t197, 0u32.wrapping_add(24u32)) } else { Z4 };
					let t206 = j64([t199, t201, t203, t205]);
					let t207 = i49c910f5b3ad1f9e(l, lid0, t186, x18);
					let t208 = !t207;
					let t209 = t208 & t186;
					if any(&t209) {
						let t210 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t186, t210, res);
						live = live & !t186;
					}
					let t211 = t186 & live;
					let t212 = x17;
					x17 = x17.wrapping_add(1u64);
					t186 = t186 & live;
				}
				if any(&live) {
					let t213 = lt64(splat64(1024u64), x9);
					let t214 = ix_on(live, t1);
					let t215 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t214, 24);
					let t216: R<8> = R(core::array::from_fn(|r| vceqzq_u32(t215[r])));
					let t217 = t213 | t216;
					let t218 = t217 & live;
					if any(&t218) {
						let t219 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t219, res);
						return res;
					}
					i03b0e80c1ba447e1(l, lid0, live, x0);
					x19 = 0u64;
					loop {
						let t220 = lt64(splat64(x19), x9);
						let t221 = t220 & live;
						if !any(&t221) { break; }
						let t222 = x16.as_mut_ptr() as *const u8;
						let t223 = n32(live, 0);
						let t224 = if any_n(&t223) { i5a3991a269e56272(l, lid0, t223, t222, 0u32) } else { Z4 };
						let t225 = n32(live, 1);
						let t226 = if any_n(&t225) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t225, t222, 0u32.wrapping_add(8u32)) } else { Z4 };
						let t227 = n32(live, 2);
						let t228 = if any_n(&t227) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t227, t222, 0u32.wrapping_add(16u32)) } else { Z4 };
						let t229 = n32(live, 3);
						let t230 = if any_n(&t229) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t229, t222, 0u32.wrapping_add(24u32)) } else { Z4 };
						x20 = j64([t224, t226, t228, t230]);
						let t231 = x16.as_mut_ptr() as *const u8;
						let t232 = n32(live, 0);
						let t233 = if any_n(&t232) { i5a3991a269e56272(l, lid0, t232, t231, 0u32) } else { Z4 };
						let t234 = n32(live, 1);
						let t235 = if any_n(&t234) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t234, t231, 0u32.wrapping_add(8u32)) } else { Z4 };
						let t236 = n32(live, 2);
						let t237 = if any_n(&t236) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t236, t231, 0u32.wrapping_add(16u32)) } else { Z4 };
						let t238 = n32(live, 3);
						let t239 = if any_n(&t238) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t238, t231, 0u32.wrapping_add(24u32)) } else { Z4 };
						let t240 = j64([t233, t235, t237, t239]);
						i76d9df8845de5692(l, lid0, live, x0, x20, t240);
						let t241 = x19;
						x19 = x19.wrapping_add(1u64);
					}
				}
			} else {
				let t242 = splat(3u32);
				let t243 = ceq_r(x6, t242);
				let t244 = t243 & live;
				if any(&t244) {
					if !(x4) {
						i0413707e344e4ec6(l, lid0, live, x0);
					}
					x21 = splat64(0u64);
					x22 = 0u64;
					let mut t245 = live;
					loop {
						let t246 = lt64(splat64(x22), x9);
						t245 = t245 & t246;
						if !any(&t245) { break; }
						let t247 = x5.as_mut_ptr() as *const u8;
						let t248 = n32(t245, 0);
						let t249 = if any_n(&t248) { i5a3991a269e56272(l, lid0, t248, t247, 0u32) } else { Z4 };
						let t250 = n32(t245, 1);
						let t251 = if any_n(&t250) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t250, t247, 0u32.wrapping_add(8u32)) } else { Z4 };
						let t252 = n32(t245, 2);
						let t253 = if any_n(&t252) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t252, t247, 0u32.wrapping_add(16u32)) } else { Z4 };
						let t254 = n32(t245, 3);
						let t255 = if any_n(&t254) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t254, t247, 0u32.wrapping_add(24u32)) } else { Z4 };
						x23 = j64([t249, t251, t253, t255]);
						x21 = x21 + x23;
						let t256 = eq64(x23, splat64(0u64));
						let t257: R<8> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x22 > 0u64 { u32::MAX } else { 0 }), t256[r])));
						let t258 = ge64(x21, splat64(8192u64));
						let t259 = t257 | t258;
						let t260 = t259 & t245;
						if any(&t260) {
							let t261 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t245, t261, res);
							live = live & !t245;
						}
						let t262 = t245 & live;
						if any(&t262) {
							let t263 = x5.as_mut_ptr() as *const u8;
							let t264 = n32(t245, 0);
							let t265 = if any_n(&t264) { i5a3991a269e56272(l, lid0, t264, t263, 0u32) } else { Z4 };
							let t266 = n32(t245, 1);
							let t267 = if any_n(&t266) { i5a3991a269e56272(l, lid0.wrapping_add(8u32), t266, t263, 0u32.wrapping_add(8u32)) } else { Z4 };
							let t268 = n32(t245, 2);
							let t269 = if any_n(&t268) { i5a3991a269e56272(l, lid0.wrapping_add(16u32), t268, t263, 0u32.wrapping_add(16u32)) } else { Z4 };
							let t270 = n32(t245, 3);
							let t271 = if any_n(&t270) { i5a3991a269e56272(l, lid0.wrapping_add(24u32), t270, t263, 0u32.wrapping_add(24u32)) } else { Z4 };
							let t272 = j64([t265, t267, t269, t271]);
							let t273: R<8> = lo(t272);
							let t274 = x0 + splat64(51536u64);
							let t275 = x21 * splat64(4u64);
							let t276 = t274 + t275;
							sta_u32(t276, t245, t273);
						}
						let t277 = t245 & live;
						let t278 = x22;
						x22 = x22.wrapping_add(1u64);
						t245 = t245 & live;
					}
					if any(&live) {
						let t279 = x0 + splat64(8u64);
						let t280 = splat64(3u64);
						sta_u64(t279, live, t280);
						let t281 = x0 + splat64(16u64);
						let t282 = splat64(18446744073709551615u64);
						sta_u64(t281, live, t282);
					}
				} else {
					let t283 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t283, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t284 = ix_on(live, t1);
		let t285 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t284, 24);
		let t286 = ix_on(live, t1);
		let t287 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t286, 24);
		let t288 = ceq_r(t287, x3);
		let t289 = tst_r(t285, t285);
		let t290 = t289 & t288;
		res = bsl_r(live, t290, res);
		return res;
	}
	res
}

/// `clif_rows_len`.
pub(super) unsafe fn ibbff54ff115a0baf(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64) -> R<8> {
	let mut x2: u64 = 0;
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = x0 + splat64(x2);
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn ibc600064cae05356(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	let t2 = n32(live, 0);
	let t3 = if any_n(&t2) { ic0e042378bb01f69(l, lid0, t2, n64(t1, 0), n32(x1, 0)) } else { Z2 };
	let t4 = n32(live, 1);
	let t5 = if any_n(&t4) { ic0e042378bb01f69(l, lid0.wrapping_add(8u32), t4, n64(t1, 1), n32(x1, 1)) } else { Z2 };
	let t6 = n32(live, 2);
	let t7 = if any_n(&t6) { ic0e042378bb01f69(l, lid0.wrapping_add(16u32), t6, n64(t1, 2), n32(x1, 2)) } else { Z2 };
	let t8 = n32(live, 3);
	let t9 = if any_n(&t8) { ic0e042378bb01f69(l, lid0.wrapping_add(24u32), t8, n64(t1, 3), n32(x1, 3)) } else { Z2 };
	x3 = j32([t3, t5, t7, t9]);
	let t10 = x3 + x1;
	let t11 = cgt_r(t10, x2);
	let t12 = live & t11;
	if any(&t12) {
		let t13 = x0 + splat64(340u64);
		let t14 = x3 + x1;
		let t15 = cgt_r(x3, x2);
		let mut t16 = Z8;
		let t17 = t12 & t15;
		let t18 = t12 & !t15;
		{
			t16 = bsl_r(t17, x3, t16);
		}
		{
			t16 = bsl_r(t18, x2, t16);
		}
		let t19 = t14 - t16;
		let t20 = n32(t12, 0);
		let t21 = if any_n(&t20) { ic0e042378bb01f69(l, lid0, t20, n64(t13, 0), n32(t19, 0)) } else { Z2 };
		let t22 = n32(t12, 1);
		let t23 = if any_n(&t22) { ic0e042378bb01f69(l, lid0.wrapping_add(8u32), t22, n64(t13, 1), n32(t19, 1)) } else { Z2 };
		let t24 = n32(t12, 2);
		let t25 = if any_n(&t24) { ic0e042378bb01f69(l, lid0.wrapping_add(16u32), t24, n64(t13, 2), n32(t19, 2)) } else { Z2 };
		let t26 = n32(t12, 3);
		let t27 = if any_n(&t26) { ic0e042378bb01f69(l, lid0.wrapping_add(24u32), t26, n64(t13, 3), n32(t19, 3)) } else { Z2 };
		let t28 = j32([t21, t23, t25, t27]);
		let t29 = splat(4294967295u32);
		res = bsl_r(t12, t29, res);
		live = live & !t12;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn ibcd2c080f3298244(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i1412dc82e41ce654(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = splat(u32::MAX);
	let t20 = n32(t19, 0);
	let t21 = if any_n(&t20) { ifa34a76351e5b729(l, lid0, t20, n64(t17, 0), n32(t18, 0)) } else { Z4 };
	let t22 = n32(t19, 1);
	let t23 = if any_n(&t22) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t22, n64(t17, 1), n32(t18, 1)) } else { Z4 };
	let t24 = n32(t19, 2);
	let t25 = if any_n(&t24) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t24, n64(t17, 2), n32(t18, 2)) } else { Z4 };
	let t26 = n32(t19, 3);
	let t27 = if any_n(&t26) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t26, n64(t17, 3), n32(t18, 3)) } else { Z4 };
	let t28 = j64([t21, t23, t25, t27]);
	let t29 = iota(0u32);
	let t30 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t29, 40);
	let t31 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t28, t30);
	let t32 = splat64(arg0 as usize as u64);
	let t33 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t34 = splat(u32::MAX);
	let t35 = n32(t34, 0);
	let t36 = if any_n(&t35) { ifa34a76351e5b729(l, lid0, t35, n64(t32, 0), n32(t33, 0)) } else { Z4 };
	let t37 = n32(t34, 1);
	let t38 = if any_n(&t37) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t37, n64(t32, 1), n32(t33, 1)) } else { Z4 };
	let t39 = n32(t34, 2);
	let t40 = if any_n(&t39) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t39, n64(t32, 2), n32(t33, 2)) } else { Z4 };
	let t41 = n32(t34, 3);
	let t42 = if any_n(&t41) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t41, n64(t32, 3), n32(t33, 3)) } else { Z4 };
	x17 = j64([t36, t38, t40, t42]);
	let t43 = addrs_w(x17, splat(u32::MAX));
	let t44 = splat64(arg0 as usize as u64);
	let t45 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t46 = splat(u32::MAX);
	let t47 = n32(t46, 0);
	let t48 = if any_n(&t47) { ifa34a76351e5b729(l, lid0, t47, n64(t44, 0), n32(t45, 0)) } else { Z4 };
	let t49 = n32(t46, 1);
	let t50 = if any_n(&t49) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t49, n64(t44, 1), n32(t45, 1)) } else { Z4 };
	let t51 = n32(t46, 2);
	let t52 = if any_n(&t51) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t51, n64(t44, 2), n32(t45, 2)) } else { Z4 };
	let t53 = n32(t46, 3);
	let t54 = if any_n(&t53) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t53, n64(t44, 3), n32(t45, 3)) } else { Z4 };
	let t55 = j64([t48, t50, t52, t54]);
	let t56 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t29, 40);
	let t57 = ia8fcfadca1b4d4e4(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t58 = ld_u32((t57.as_ptr() as *const u8) as *const u8, t29, 184);
	let t59 = if641a39680684fdd(l, lid0, splat(u32::MAX), t31.as_ptr() as *const u8, 0u32);
	let t60 = t58 * t59;
	let t61 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t55, t56, t60);
	if2c2ee0f06a04c7c(l, lid0, t16.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, t61.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_pscan_items_n`.
pub(super) unsafe fn ibd318c5885695941(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `k0_total`.
pub(super) unsafe fn ibda8ed340e892aac(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(4u32);
	let t1 = t0 * x1;
	let t2 = splat_n(400u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo_n(t3);
	let t5 = x0 + cat_w_n(t4, Z2);
	let t6 = addrs_w_n(t5, live);
	res = ldj_u32_n(|j| (t6[j] as *const u8) as *const u8);
	return res;
}

