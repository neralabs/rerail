//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `cache_hash`.
pub(super) unsafe fn i003ac92f097a3bac(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = splat64_n(0u64);
	x4 = 0u32;
	loop {
		let t0 = splat_n(x4);
		let t1 = clt_r(t0, x1);
		let t2 = t1 & live;
		if !any_n(&t2) { break; }
		let t3 = x2 + splat64_n((x4 as u64).wrapping_mul(4u64));
		let t4 = addrs_w_n(t3, live);
		let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
		let t6: R<2> = lo_n(t5);
		let t7 = shl64_n(cat_w_n(t6, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t7;
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t9: R<2> = lo_n(x1);
	let t10 = shl64_n(cat_w_n(t9, Z2), 40u64 as u32);
	let t11: R<2> = lo_n(x0);
	let t12 = cat_w_n(t11, Z2) ^ t10;
	x5 = t12 * splat64_n(11400714819323198485u64);
	let t13 = x3 * splat64_n(14029467366897019727u64);
	x5 = x5 ^ t13;
	let t14 = shr64_n(x5, 29u64 as u32);
	x5 = x5 ^ t14;
	let t15 = shr64_n(x5, 32u64 as u32);
	res = lo_n(t15);
	return res;
}

/// `intern_scan_items_inner`.
pub(super) unsafe fn i004329bf3ab6afcb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(i57ef14194d3e33ab(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i57ef14194d3e33ab(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i57ef14194d3e33ab(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i57ef14194d3e33ab(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `text_next`.
pub(super) unsafe fn i004f2ce6f62efcdd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = live & t1;
	{
		let t3 = Z2;
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t5 = splat_n(1u32);
		let t6 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t7 = ix_on_n(live, t4);
		x3 = ld_u8_n(a1 as *const u8, t7, 1);
		let t8 = splat_n(92u32);
		let t9 = cne_r(x3, t8);
		let t10: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[r])));
		let t11 = live & t10;
		if any_n(&t11) {
			let t12 = splat_n(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat_n(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = Z2;
				let t20 = t16 & t18;
				let t21 = t16 & !t18;
				{
					let t22 = splat_n(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat_n(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = Z2;
					let t26 = t21 & t24;
					let t27 = t21 & !t24;
					{
						let t28 = splat_n(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat_n(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat_n(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
				let t34 = t32 & t33;
				t30 = t30 & t34;
				if !any_n(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t36 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t37 = ix_on_n(t30, t35);
				let t38 = ld_u8_n(a1 as *const u8, t37, 1);
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t40 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t39;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t41 = t30 & live;
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = live & !t11;
		}
		if any_n(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
			let t44 = live & t43;
			if any_n(&t44) {
				let t45 = i53a5147b2a5802b8(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = live & !t44;
			}
			if any_n(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t48 = ix_on_n(live, t46);
				x6 = ld_u8_n(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r])));
				let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r])));
				let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r])));
				let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r])));
				let t54: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r])));
				let t55: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r])));
				let t56 = t55;
				't57: {
					let t58: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z))));
					if any_n(&t58) {
						let t59 = splat_n(34u32);
						let t60 = i53a5147b2a5802b8(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = live & !t58;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1)))));
					if any_n(&t61) {
						let t62 = i53a5147b2a5802b8(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = live & !t61;
					}
					let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2)))));
					if any_n(&t63) {
						let t64 = splat_n(10u32);
						let t65 = i53a5147b2a5802b8(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = live & !t63;
					}
					let t66: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3)))));
					if any_n(&t66) {
						let t67 = splat_n(9u32);
						let t68 = i53a5147b2a5802b8(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = live & !t66;
					}
					let t69: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4)))));
					if any_n(&t69) {
						let t70 = splat_n(13u32);
						let t71 = i53a5147b2a5802b8(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = live & !t69;
					}
					let t72: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5)))));
					if any_n(&t72) {
						let t73 = i3d2a7a8f78acc55d(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat_n(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = Z2;
						let t77 = t72 & t75;
						let t78 = t72 & !t75;
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any_n(&t78) {
							let t79 = i53a5147b2a5802b8(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = live & !t72;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6)))));
					if any_n(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t82 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t5;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t83 = i53a5147b2a5802b8(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = live & !t80;
					}
				}
			}
		}
	}
	res
}

/// `order_passes_items_inner`.
pub(super) unsafe fn i006b32bda169d728(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i46e6385abd62a547(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `text_char`.
pub(super) unsafe fn i013be842b569b9f4(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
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

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn i017b64c6f4629398(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i31231b97ab777833(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `src_less`.
pub(super) unsafe fn i01fe443dfaa5cc32(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i63da2edc37866ba4(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat_n(0i32 as u32);
	let t1: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t0[r]))));
	let t2 = ceq_r(x3, t0);
	let t3 = clt_r(x1, x2);
	let t4 = t2 & t3;
	res = t1 | t4;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i02be5776d551c538(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i91dea9df39a89793(l, lid0, live, x0, x1, x2);
	let t1 = iaf29fa530fc3ee75(l, lid0, live, x0, t0);
	res = i1921db462f009ac9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `sk_labels_begin`.
pub(super) unsafe fn i03b0e80c1ba447e1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(48u64);
	let t1 = splat64(128u64);
	sta_u64(t0, live, t1);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		let t2 = x0 + splat64(18768u64);
		let t3 = t2 + splat64((x1 as u64).wrapping_mul(16u64));
		let t4 = t3 + splat64(0u64.wrapping_mul(8u64));
		let t5 = splat64((-1i64) as u64);
		sta_u64(t4, live, t5);
		let t6 = x0 + splat64(18768u64);
		let t7 = t6 + splat64((x1 as u64).wrapping_mul(16u64));
		let t8 = t7 + splat64(1u64.wrapping_mul(8u64));
		let t9 = splat64(0i64 as u64);
		sta_u64(t8, live, t9);
		let t10 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t11 = x0 + splat64(72u64);
	let t12 = splat64(0u64);
	sta_u64(t11, live, t12);
	let t13 = x0 + splat64(64u64);
	sta_u64(t13, live, t12);
	let t14 = x0 + splat64(56u64);
	sta_u64(t14, live, t12);
	let t15 = x0 + splat64(8u64);
	let t16 = splat64(2u64);
	sta_u64(t15, live, t16);
	let t17 = x0 + splat64(16u64);
	let t18 = splat64(18446744073709551615u64);
	sta_u64(t17, live, t18);
}

/// `rel_create`.
pub(super) unsafe fn i03ed289d6134d853(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg5: *const u8, x2: u32, x3: &mut [R<8>; 16], x4: R<8>, x5: R<8>, x6: R<8>) -> R<8> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x4 + t0;
	let t2 = splat(776u32);
	let t3 = t1 * t2;
	let t4 = splat(256u32);
	x7 = t4 + t3;
	let t5 = splat(64u32);
	let t6 = n32(live, 0);
	let t7 = if any_n(&t6) { ice3c2905909b07c4(l, lid0, t6, arg5, x2, n32(x7, 0), n32(t5, 0)) } else { Z2 };
	let t8 = n32(live, 1);
	let t9 = if any_n(&t8) { ice3c2905909b07c4(l, lid0.wrapping_add(8u32), t8, arg5, x2, n32(x7, 1), n32(t5, 1)) } else { Z2 };
	let t10 = n32(live, 2);
	let t11 = if any_n(&t10) { ice3c2905909b07c4(l, lid0.wrapping_add(16u32), t10, arg5, x2, n32(x7, 2), n32(t5, 2)) } else { Z2 };
	let t12 = n32(live, 3);
	let t13 = if any_n(&t12) { ice3c2905909b07c4(l, lid0.wrapping_add(24u32), t12, arg5, x2, n32(x7, 3), n32(t5, 3)) } else { Z2 };
	x8 = j32([t7, t9, t11, t13]);
	let t14 = splat(4294967295u32);
	let t15 = ceq_r(x8, t14);
	let t16 = live & t15;
	{
		res = bsl_r(t16, t14, res);
		live = live & !t16;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t17 = splat(x9);
			let t18 = clt_r(t17, x7);
			let t19 = t18 & live;
			if !any(&t19) { break; }
			let t20 = splat(x9);
			let t21 = x8 + t20;
			let t22: R<8> = lo(t21);
			let t23 = x0 + cat_w(t22, Z8);
			let t24 = splat64(0u64);
			sta_u64(t23, live, t24);
			x9 = x9.wrapping_add(8u32);
		}
		let t25 = Z8;
		let t26 = x8 + t25;
		let t27: R<8> = lo(t26);
		let t28 = x0 + cat_w(t27, Z8);
		sta_u32(t28, live, x4);
		let t29 = splat(208u32);
		let t30 = x8 + t29;
		let t31: R<8> = lo(t30);
		let t32 = x0 + cat_w(t31, Z8);
		sta_u32(t32, live, t14);
		let t33 = ceq_r(x5, t14);
		let mut t34 = Z8;
		let t35 = live & t33;
		let t36 = live & !t33;
		{
			t34 = bsl_r(t35, t25, t34);
		}
		{
			t34 = bsl_r(t36, x5, t34);
		}
		let t37: R<8> = R(core::array::from_fn(|r| vandq_u32(t34[r], vdupq_n_u32(65535))));
		let t38: R<8> = lo(x8);
		let t39 = x0 + cat_w(t38, Z8);
		let t40 = t39 + splat64(16u64);
		sta_u16(t40, live, t37);
		let t41 = ceq_r(x5, t14);
		let mut t42 = Z8;
		let t43 = live & t41;
		let t44 = live & !t41;
		{
			t42 = bsl_r(t43, t25, t42);
		}
		{
			t42 = bsl_r(t44, t0, t42);
		}
		let t45 = splat(32u32);
		let t46 = x8 + t45;
		let t47: R<8> = lo(t46);
		let t48 = x0 + cat_w(t47, Z8);
		sta_u32(t48, live, t42);
		let t49 = splat(40u32);
		let t50 = x8 + t49;
		let t51 = x8 + t4;
		let t52 = i956762284a1247a8(l, lid0, live, x6);
		i3ce27ca4b857c9dd(l, lid0, live, x0, t50, t51, &mut (*x3), x4, t52);
		x10 = t25;
		x10 = splat(4u32);
		let t53 = splat(72u32);
		let t54 = x8 + t53;
		let t55 = x8 + t4;
		let t56 = x4 * t2;
		let t57 = t55 + t56;
		i9f8aedad9695dfc1(l, lid0, live, x0, t54, t57, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `sk_ranks_begin`.
pub(super) unsafe fn i0413707e344e4ec6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		let t0 = x0 + splat64(51536u64);
		let t1 = t0 + splat64((x1 as u64).wrapping_mul(4u64));
		let t2 = Z8;
		sta_u32(t1, live, t2);
		let t3 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i047d636c8588242a(l: &Launch, lid0: u32, x0: u32, mut x1: R<16>, x2: u32, x3: u32, arg8: *const u8) -> R<16> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = Z16;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	x5 = x2 & 31u32;
	x6 = x2 >> 5;
	x7 = x3.checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		let t0 = i88236bb6eb66468f(l, lid0, x1, x8);
		let t1 = idb70788c6567ea6f(l, lid0, x0, n64(x1, 0), n64(t0, 0));
		let t2 = idb70788c6567ea6f(l, lid0.wrapping_add(8u32), x0, n64(x1, 1), n64(t0, 1));
		let t3 = idb70788c6567ea6f(l, lid0.wrapping_add(16u32), x0, n64(x1, 2), n64(t0, 2));
		let t4 = idb70788c6567ea6f(l, lid0.wrapping_add(24u32), x0, n64(x1, 3), n64(t0, 3));
		x1 = j64([t1, t2, t3, t4]);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 31))) {
	} else {
		let t5 = iota(x5);
		let t6 = Z8;
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<8> = lo(x1);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t9)[j]);
			}
			let t11 = shr64(x1, 32u64 as u32);
			let t12: R<8> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t12)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t14: u64 = ((arg8.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t15 = splat64(t14);
		x9 = i0c1a991f3ed19ee8(l, lid0, x0, x9, t15);
		let t16 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `k0_pass_stmts_items_n`.
pub(super) unsafe fn i04afffa580980fd5(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x11: u32 = 0;
	let [mut x9, mut x10] = [Z8; 2];
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i6faf95624718c2a6(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	x10 = Z8;
	x11 = 0u32;
	loop {
		let t7 = splat(x11);
		let t8 = clt_r(t7, x9);
		let t9 = t8 & live;
		if !any(&t9) { break; }
		let t10 = x6 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64);
		let t11: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		x10 = x10 + t12;
		let t13 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t14 = splat(4u32);
	let t15 = t14 * x9;
	let t16 = splat(400u32);
	let t17 = t16 + t15;
	let t18: R<8> = lo(t17);
	let t19 = x6 + cat_w(t18, Z8);
	sta_u32(t19, live, x10);
	res = x9;
	return res;
}

/// `consolidate_sort_inner`.
pub(super) unsafe fn i0535c0256dac6079(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16] = [Z2; 3];
	let [mut x12, mut x11_0] = [Z4; 2];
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
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = ix_on_n(live, t14);
		x11_0 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w_n(x11_0, live);
		let t20 = ix_on_n(live, t14);
		x11_16 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t23 = addrs_w_n(x12, live);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = icf7bfadbfa04391e(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t25, x9);
		let t27 = splat_n(4u32);
		let t28 = t27 * t26;
		let t29 = x11_16 + t28;
		let t30: R<2> = lo_n(t29);
		let t31 = x11_0 + cat_w_n(t30, Z2);
		sta_u32_n(t31, live, x9);
	}
}

/// `cache_open_open_items_inner`.
pub(super) unsafe fn i053d8ffff4a3b8d3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(i36c058eb18e83913(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i36c058eb18e83913(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i36c058eb18e83913(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i36c058eb18e83913(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `runs_set`.
pub(super) unsafe fn i06021d0416643402(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: u32, x3: R<16>) {
	let mut x4 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z8;
	let t4 = cne_r(t2, t3);
	let t5 = t4 & live;
	if any(&t5) {
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<8> = lo(t7);
		let t9 = x4 + cat_w(t8, Z8);
		let t10 = x0 + t9;
		sta_u64(t10, live, x3);
	} else {
		let t11: R<8> = lo(x3);
		let t12 = splat(4u32);
		let t13 = t12 * x1;
		let t14: R<8> = lo(t13);
		let t15 = x4 + cat_w(t14, Z8);
		let t16 = x0 + t15;
		sta_u32(t16, live, t11);
	}
}

/// `merge_seal_inner`.
pub(super) unsafe fn i0762b6f1dceac74c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t21 = i5cfecb026ac751a9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = !t21;
		let t23 = live & t22;
		if any_n(&t23) {
			i400d96256180d047(l, lid0, t23, t10.as_ptr() as *const u8, 0u32, x12);
		}
		let t24 = splat64_n(0u64);
		ib2b2628c4c66fd6c(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, t24);
	}
}

/// `phase_open`.
pub(super) unsafe fn i07cb332edfcc78fe(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>, x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
	let mut x10: [R<8>; 16] = [Z8; 16];
	let mut x12 = [[0u8; 24]; 32];
	let mut x13 = [[0u8; 8]; 32];
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x14, mut x15, mut x16, mut x17_36] = [Z8; 8];
	let mut live = k;
	if !any(&live) { return; }
	x6 = id3e580d9edf3d164(l, lid0, live, x0b, x0i);
	x7 = i52a33c8f4bf24118(l, lid0, live, x1b, x1i);
	x8 = if641a39680684fdd(l, lid0, live, x1b, x1i);
	x9 = x7 - x8;
	x11 = 0u32;
	loop {
		let t0 = splat(x11);
		let t1 = clt_r(t0, x6);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64(32u32.wrapping_add(x11) as u64);
		let t7 = lda_u8(t6, live);
		let t8 = splat(1u32);
		let t9 = ceq_r(t7, t8);
		let mut t10 = Z8;
		let t11 = live & t9;
		let t12 = live & !t9;
		{
			let t13 = splat(8u32);
			t10 = bsl_r(t11, t13, t10);
		}
		{
			let t14 = splat(65540u32);
			t10 = bsl_r(t12, t14, t10);
		}
		let t15 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		x10[t15] = bsl_r(live, t10, x10[t15]);
		let t16 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t18 = splat(65540u32);
	let t19 = iota(0u32);
	let t20 = words8(t19);
	stj_u32(live, t18, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t20[j] as usize * 24));
	let t21 = splat(8u32);
	let t22 = words8(t19);
	stj_u32(live, t21, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t22[j] as usize * 24));
	let t23 = splat(4u32);
	let t24 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t24[j] as usize * 24));
	let t25 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t25[j] as usize * 24));
	let t26 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 24));
	let t27 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t27[j] as usize * 24));
	let t28 = words8(live);
	for j in 0..32 { if t28[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t29 = words8(t19);
	stj_u32(live, t18, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t29[j] as usize * 8));
	let t30 = words8(t19);
	stj_u32(live, t23, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t30[j] as usize * 8));
	let t31 = iota(x0i);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t32, 40);
	let t34 = t33 + splat64(48u64);
	let t35 = lda_u8(t34, live);
	x14 = i03ed289d6134d853(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t35, x8);
	let t36 = x12.as_mut_ptr() as *const u8;
	let t37 = splat(6u32);
	let t38 = Z8;
	let t39 = n32(live, 0);
	let t40 = if any_n(&t39) { i934d989e95bf014a(l, lid0, t39, n64(x2, 0), arg5, 1u32, t36, 0u32, n32(t37, 0), n32(t38, 0), n32(x7, 0)) } else { Z2 };
	let t41 = n32(live, 1);
	let t42 = if any_n(&t41) { i934d989e95bf014a(l, lid0.wrapping_add(8u32), t41, n64(x2, 1), arg5, 1u32, t36, 0u32.wrapping_add(8u32), n32(t37, 1), n32(t38, 1), n32(x7, 1)) } else { Z2 };
	let t43 = n32(live, 2);
	let t44 = if any_n(&t43) { i934d989e95bf014a(l, lid0.wrapping_add(16u32), t43, n64(x2, 2), arg5, 1u32, t36, 0u32.wrapping_add(16u32), n32(t37, 2), n32(t38, 2), n32(x7, 2)) } else { Z2 };
	let t45 = n32(live, 3);
	let t46 = if any_n(&t45) { i934d989e95bf014a(l, lid0.wrapping_add(24u32), t45, n64(x2, 3), arg5, 1u32, t36, 0u32.wrapping_add(24u32), n32(t37, 3), n32(t38, 3), n32(x7, 3)) } else { Z2 };
	x15 = j32([t40, t42, t44, t46]);
	let t47 = x13.as_mut_ptr() as *const u8;
	let t48 = splat(2u32);
	let t49 = n32(live, 0);
	let t50 = if any_n(&t49) { i28e7aefa6edbb2e7(l, lid0, t49, n64(x2, 0), arg5, 1u32, t47, 0u32, n32(t48, 0), n32(t38, 0), n32(x9, 0)) } else { Z2 };
	let t51 = n32(live, 1);
	let t52 = if any_n(&t51) { i28e7aefa6edbb2e7(l, lid0.wrapping_add(8u32), t51, n64(x2, 1), arg5, 1u32, t47, 0u32.wrapping_add(8u32), n32(t48, 1), n32(t38, 1), n32(x9, 1)) } else { Z2 };
	let t53 = n32(live, 2);
	let t54 = if any_n(&t53) { i28e7aefa6edbb2e7(l, lid0.wrapping_add(16u32), t53, n64(x2, 2), arg5, 1u32, t47, 0u32.wrapping_add(16u32), n32(t48, 2), n32(t38, 2), n32(x9, 2)) } else { Z2 };
	let t55 = n32(live, 3);
	let t56 = if any_n(&t55) { i28e7aefa6edbb2e7(l, lid0.wrapping_add(24u32), t55, n64(x2, 3), arg5, 1u32, t47, 0u32.wrapping_add(24u32), n32(t48, 3), n32(t38, 3), n32(x9, 3)) } else { Z2 };
	x16 = j32([t50, t52, t54, t56]);
	let t57 = splat(4294967295u32);
	let t58 = ceq_r(x14, t57);
	let t59 = ceq_r(x15, t57);
	let t60 = t58 | t59;
	let t61 = ceq_r(x16, t57);
	let t62 = t60 | t61;
	let t63 = live & t62;
	{
		live = live & !t63;
	}
	if any(&live) {
		let t64 = ix_on(live, t31);
		let t65 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t64, 40);
		let t66 = cne_r(t65, t57);
		let t67 = t66 & live;
		if any(&t67) {
			let t68 = ix_on(live, t31);
			let t69 = ld_u64(x0b as *const u8, t68, 40);
			let t70 = ix_on(live, t31);
			let t71 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t70, 40);
			let t72 = id5833010f269c4c7(l, lid0, live, t69, t71);
			let t73 = ix_on(live, t19);
			x17_36 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(36) as *const u8, t73, 64);
			let t74 = ix_on(live, t31);
			let t75 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t74, 40);
			let t76 = ix_on(live, t31);
			let t77 = ld_u64(x0b as *const u8, t76, 40);
			let t78 = ix_on(live, t31);
			let t79 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t78, 40);
			let t80 = i14dcb7a8e787edf1(l, lid0, live, t77, t79);
			let t81 = t80 + splat64(336u64);
			let t82 = lda_u64(t81, live);
			let t83: R<8> = lo(t82);
			i0fc864fbecaacd45(l, lid0, live, x2, x14, t75, t83, x17_36);
		}
		let t84 = i4beaff460365082e(l, lid0, live, x0b, x0i);
		let t85 = ix_on(live, t19);
		let t86 = ld_u32((t84.as_ptr() as *const u8) as *const u8, t85, 184);
		let t87 = 1i32 != 0;
		let t88 = n32(live, 0);
		let t89 = if any_n(&t88) { ic2abca77775f15fe(l, lid0, t88, n64(x2, 0), arg5, 1u32, n32(x14, 0), n32(t86, 0), t87) } else { Z2 };
		let t90 = n32(live, 1);
		let t91 = if any_n(&t90) { ic2abca77775f15fe(l, lid0.wrapping_add(8u32), t90, n64(x2, 1), arg5, 1u32, n32(x14, 1), n32(t86, 1), t87) } else { Z2 };
		let t92 = n32(live, 2);
		let t93 = if any_n(&t92) { ic2abca77775f15fe(l, lid0.wrapping_add(16u32), t92, n64(x2, 2), arg5, 1u32, n32(x14, 2), n32(t86, 2), t87) } else { Z2 };
		let t94 = n32(live, 3);
		let t95 = if any_n(&t94) { ic2abca77775f15fe(l, lid0.wrapping_add(24u32), t94, n64(x2, 3), arg5, 1u32, n32(x14, 3), n32(t86, 3), t87) } else { Z2 };
		let t96 = j32([t89, t91, t93, t95]);
		let t97 = !t96;
		let t98 = live & !t97;
		let mut t99: R<8> = t97;
		if any(&t98) {
			let t100 = 0i32 != 0;
			let t101 = n32(t98, 0);
			let t102 = if any_n(&t101) { ic2abca77775f15fe(l, lid0, t101, n64(x2, 0), arg5, 1u32, n32(x15, 0), n32(t38, 0), t100) } else { Z2 };
			let t103 = n32(t98, 1);
			let t104 = if any_n(&t103) { ic2abca77775f15fe(l, lid0.wrapping_add(8u32), t103, n64(x2, 1), arg5, 1u32, n32(x15, 1), n32(t38, 1), t100) } else { Z2 };
			let t105 = n32(t98, 2);
			let t106 = if any_n(&t105) { ic2abca77775f15fe(l, lid0.wrapping_add(16u32), t105, n64(x2, 2), arg5, 1u32, n32(x15, 2), n32(t38, 2), t100) } else { Z2 };
			let t107 = n32(t98, 3);
			let t108 = if any_n(&t107) { ic2abca77775f15fe(l, lid0.wrapping_add(24u32), t107, n64(x2, 3), arg5, 1u32, n32(x15, 3), n32(t38, 3), t100) } else { Z2 };
			let t109 = j32([t102, t104, t106, t108]);
			let t110 = !t109;
			t99 = bsl_r(t98, t110, t99);
		}
		let t111 = live & !t99;
		let mut t112: R<8> = t99;
		if any(&t111) {
			let t113 = 0i32 != 0;
			let t114 = n32(t111, 0);
			let t115 = if any_n(&t114) { ic2abca77775f15fe(l, lid0, t114, n64(x2, 0), arg5, 1u32, n32(x16, 0), n32(t38, 0), t113) } else { Z2 };
			let t116 = n32(t111, 1);
			let t117 = if any_n(&t116) { ic2abca77775f15fe(l, lid0.wrapping_add(8u32), t116, n64(x2, 1), arg5, 1u32, n32(x16, 1), n32(t38, 1), t113) } else { Z2 };
			let t118 = n32(t111, 2);
			let t119 = if any_n(&t118) { ic2abca77775f15fe(l, lid0.wrapping_add(16u32), t118, n64(x2, 2), arg5, 1u32, n32(x16, 2), n32(t38, 2), t113) } else { Z2 };
			let t120 = n32(t111, 3);
			let t121 = if any_n(&t120) { ic2abca77775f15fe(l, lid0.wrapping_add(24u32), t120, n64(x2, 3), arg5, 1u32, n32(x16, 3), n32(t38, 3), t113) } else { Z2 };
			let t122 = j32([t115, t117, t119, t121]);
			let t123 = !t122;
			t112 = bsl_r(t111, t123, t112);
		}
		let t124 = live & t112;
		{
			live = live & !t124;
		}
		if any(&live) {
			let t125 = n32(live, 0);
			let t126 = if any_n(&t125) { iaab5c49f3c4d3deb(l, lid0, t125, n64(x2, 0), arg5, 1u32, n32(x14, 0), n32(x8, 0)) } else { Z2 };
			let t127 = n32(live, 1);
			let t128 = if any_n(&t127) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(8u32), t127, n64(x2, 1), arg5, 1u32, n32(x14, 1), n32(x8, 1)) } else { Z2 };
			let t129 = n32(live, 2);
			let t130 = if any_n(&t129) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(16u32), t129, n64(x2, 2), arg5, 1u32, n32(x14, 2), n32(x8, 2)) } else { Z2 };
			let t131 = n32(live, 3);
			let t132 = if any_n(&t131) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(24u32), t131, n64(x2, 3), arg5, 1u32, n32(x14, 3), n32(x8, 3)) } else { Z2 };
			let t133 = j32([t126, t128, t130, t132]);
			let t134 = !t133;
			let t135 = live & !t134;
			let mut t136: R<8> = t134;
			if any(&t135) {
				let t137 = n32(t135, 0);
				let t138 = if any_n(&t137) { iaab5c49f3c4d3deb(l, lid0, t137, n64(x2, 0), arg5, 1u32, n32(x16, 0), n32(x9, 0)) } else { Z2 };
				let t139 = n32(t135, 1);
				let t140 = if any_n(&t139) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(8u32), t139, n64(x2, 1), arg5, 1u32, n32(x16, 1), n32(x9, 1)) } else { Z2 };
				let t141 = n32(t135, 2);
				let t142 = if any_n(&t141) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(16u32), t141, n64(x2, 2), arg5, 1u32, n32(x16, 2), n32(x9, 2)) } else { Z2 };
				let t143 = n32(t135, 3);
				let t144 = if any_n(&t143) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(24u32), t143, n64(x2, 3), arg5, 1u32, n32(x16, 3), n32(x9, 3)) } else { Z2 };
				let t145 = j32([t138, t140, t142, t144]);
				let t146 = !t145;
				t136 = bsl_r(t135, t146, t136);
			}
			let t147 = live & t136;
			{
				live = live & !t147;
			}
			if any(&live) {
				let t148 = x2 + splat64(320u64);
				let t149 = splat64(232u64);
				sta_u64(t148, live, t149);
				let t150 = x2 + splat64(328u64);
				let t151 = splat(811155788u32);
				sta_u32(t150, live, t151);
				let t152 = x2 + splat64(332u64);
				let t153 = splat(1u32);
				sta_u32(t152, live, t153);
				let t154 = x2 + splat64(336u64);
				let t155 = cat_w(lo(x14), Z8);
				sta_u64(t154, live, t155);
				let t156 = x2 + splat64(344u64);
				let t157 = cat_w(lo(x15), Z8);
				sta_u64(t156, live, t157);
				let t158 = x2 + splat64(352u64);
				let t159 = cat_w(lo(x16), Z8);
				sta_u64(t158, live, t159);
				x18 = 360u32;
				loop {
					if !(x18 < 424u32) { break; }
					let t160 = x2 + splat64(x18 as u64);
					sta_u32(t160, live, t38);
					x18 = x18.wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					if !(x19 < 128u32) { break; }
					let t161 = ix_on(live, t31);
					let t162 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t161, 40);
					let t163 = t162 + splat64(x19 as u64);
					let t164 = lda_u32(t163, live);
					let t165 = x2 + splat64(424u32.wrapping_add(x19) as u64);
					sta_u32(t165, live, t164);
					x19 = x19.wrapping_add(4u32);
				}
				let t166 = iota(x3i);
				let t167 = ix_on(live, t166);
				let t168 = ld_u32(x3b.wrapping_add(32u64 as usize) as *const u8, t167, 40);
				let t169 = cat_w(lo(t168), Z8);
				let t170 = i8f193d3a8e64f642(l, lid0, live, arg5, x4, t169);
			}
		}
	}
}

/// `rr_sym_at`.
pub(super) unsafe fn i07e93547c08fa5dd(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = t1 + splat64(344u64);
	let t3 = lda_u32(t2, live);
	let t4 = x0 + splat64(16u64);
	let t5 = lda_u64(t4, live);
	let t6 = t5 + splat64(348u64);
	let t7 = lda_u32(t6, live);
	let t8 = t3 + t7;
	let t9 = splat(7u32);
	let t10 = t8 + t9;
	let t11 = splat(!7u32);
	let t12 = t10 & t11;
	let t13 = splat(488u32);
	let t14 = t13 + t12;
	let t15 = splat(8u32);
	let t16 = t15 * x1;
	let t17 = t14 + t16;
	res = cat_w(lo(t17), Z8);
	return res;
}

/// `clif_f16_parent`.
pub(super) unsafe fn i0846c9302feaf3df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i2b1343e48406fe26(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64_n(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64_n(t1, splat64_n(0u64));
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3: R<2> = lo_n(x3);
		let t4 = i2b1343e48406fe26(l, lid0, t0, x0, x1, t3);
		x3 = bsl_w_n(t0, t4, x3);
	}
	res = lo_n(x3);
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn i0902f18352205842(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo_n(t1);
	let t3 = x0 + cat_w_n(t2, Z2);
	let t4 = addrs_w_n(t3, live);
	let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t6 = Z2;
	let t7 = cne_r(t5, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		t8 = bsl_r(t10, x2, t8);
	}
	res = t8;
	return res;
}

/// `cache_commit_commit_inner`.
pub(super) unsafe fn i0a4368090844df8d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x10 = Z4;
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
		let t10 = splat64_n(arg0 as usize as u64);
		let t11 = splat_n((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifa34a76351e5b729(l, lid0, live, t10, t11);
		let t12 = addrs_w_n(x10, live);
		let t13 = x10 + splat64_n(328u64);
		let t14: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		let t15 = splat64_n((arg2 as *const u64).read_unaligned());
		sta_u64_n(t13, live, t15);
		let t16 = x10 + splat64_n(336u64);
		let t17: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t18 = splat64_n(0u64);
		sta_u64_n(t16, live, t18);
	}
}

/// `merge_pscan_inner`.
pub(super) unsafe fn i0b12bc7bf2ea9e17(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	i1654ce327daaf6c1(l, lid0, t22.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	i96253a7312e72422(l, lid0, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `merge_sketch_items_inner`.
pub(super) unsafe fn i0b5950fff7eabf04(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i6e00656adfc2412e(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `span_set`.
pub(super) unsafe fn i0bd272bbcaad3414(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>, x4: u32) {
	let mut x5 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w(lo(t1), Z8);
	let t2 = Z8;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<8> = lo(x2);
		let t9 = cat_w(t8, Z8) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[8]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[9]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		vst1q_u32(t13xl.as_mut_ptr().add(8), t9[2]); vst1q_u32(t13xh.as_mut_ptr().add(8), t9[10]); vst1q_u32(t13yl.as_mut_ptr().add(8), t11[2]); vst1q_u32(t13yh.as_mut_ptr().add(8), t12[2]);
		vst1q_u32(t13xl.as_mut_ptr().add(12), t9[3]); vst1q_u32(t13xh.as_mut_ptr().add(12), t9[11]); vst1q_u32(t13yl.as_mut_ptr().add(12), t11[3]); vst1q_u32(t13yh.as_mut_ptr().add(12), t12[3]);
		vst1q_u32(t13xl.as_mut_ptr().add(16), t9[4]); vst1q_u32(t13xh.as_mut_ptr().add(16), t9[12]); vst1q_u32(t13yl.as_mut_ptr().add(16), t11[4]); vst1q_u32(t13yh.as_mut_ptr().add(16), t12[4]);
		vst1q_u32(t13xl.as_mut_ptr().add(20), t9[5]); vst1q_u32(t13xh.as_mut_ptr().add(20), t9[13]); vst1q_u32(t13yl.as_mut_ptr().add(20), t11[5]); vst1q_u32(t13yh.as_mut_ptr().add(20), t12[5]);
		vst1q_u32(t13xl.as_mut_ptr().add(24), t9[6]); vst1q_u32(t13xh.as_mut_ptr().add(24), t9[14]); vst1q_u32(t13yl.as_mut_ptr().add(24), t11[6]); vst1q_u32(t13yh.as_mut_ptr().add(24), t12[6]);
		vst1q_u32(t13xl.as_mut_ptr().add(28), t9[7]); vst1q_u32(t13xh.as_mut_ptr().add(28), t9[15]); vst1q_u32(t13yl.as_mut_ptr().add(28), t11[7]); vst1q_u32(t13yh.as_mut_ptr().add(28), t12[7]);
		for j in 0..32 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<8> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4)), vld1q_u32(t13xl.as_ptr().add(8)), vld1q_u32(t13xl.as_ptr().add(12)), vld1q_u32(t13xl.as_ptr().add(16)), vld1q_u32(t13xl.as_ptr().add(20)), vld1q_u32(t13xl.as_ptr().add(24)), vld1q_u32(t13xl.as_ptr().add(28))]);
		let t15: R<8> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4)), vld1q_u32(t13xh.as_ptr().add(8)), vld1q_u32(t13xh.as_ptr().add(12)), vld1q_u32(t13xh.as_ptr().add(16)), vld1q_u32(t13xh.as_ptr().add(20)), vld1q_u32(t13xh.as_ptr().add(24)), vld1q_u32(t13xh.as_ptr().add(28))]);
		let t16 = cat_w(t14, t15);
		let t17: R<8> = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18: R<8> = lo(x1);
	let t19 = x0 + cat_w(t18, Z8);
	sta_u32(t19, live, t4);
	let t20 = splat(4u32);
	let t21 = x1 + t20;
	let t22: R<8> = lo(t21);
	let t23 = x0 + cat_w(t22, Z8);
	sta_u32(t23, live, x3);
}

/// `ukl_reduce64`.
pub(super) unsafe fn i0c1a991f3ed19ee8(l: &Launch, lid0: u32, x0: u32, x1: R<16>, x2: R<16>) -> R<16> {
	let mut x3 = Z8;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: u64;
	if ((x0) == (1u32)) {
		let mut t1 = Z16;
		let t2 = !x3;
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		let t3 = words16(t1);
		t0 = { let j = 0usize; ((t3[32 + j] as u64) << 32 | t3[j] as u64) };
	} else {
		let mut t4 = Z16;
		let t5 = !x3;
		{
			t4 = bsl_w(x3, x2, t4);
		}
		{
			t4 = bsl_w(t5, x1, t4);
		}
		let t6 = words16(t4);
		t0 = { let j = 0usize; ((t6[32 + j] as u64) << 32 | t6[j] as u64) };
	}
	res = splat64(t0);
	return res;
}

/// `text_next`.
pub(super) unsafe fn i0c98d4eda66cb0ea(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any_n(&live) {
		let t6 = ix_on_n(live, t0);
		let t7 = ld_u64_n(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat_n(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo_n(t8);
		let t12 = t7 + cat_w_n(t11, Z2);
		let t13 = addrs_w_n(t12, live);
		x3 = ldj_u8_n(|j| (t13[j] as *const u8) as *const u8);
		let t14 = ix_on_n(live, t0);
		let t15 = ld_u8_n(x0b.wrapping_add(16u64 as usize) as *const u8, t14, 24);
		let t16: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t15[r])));
		let t17 = splat_n(92u32);
		let t18 = cne_r(x3, t17);
		let t19 = t16 | t18;
		let t20 = live & t19;
		if any_n(&t20) {
			let t21 = splat_n(128u32);
			let t22 = clt_r(x3, t21);
			let mut t23 = Z2;
			let t24 = t20 & t22;
			let t25 = t20 & !t22;
			{
				t23 = bsl_r(t24, t9, t23);
			}
			{
				let t26 = splat_n(224u32);
				let t27 = clt_r(x3, t26);
				let mut t28 = Z2;
				let t29 = t25 & t27;
				let t30 = t25 & !t27;
				{
					let t31 = splat_n(2u32);
					t28 = bsl_r(t29, t31, t28);
				}
				{
					let t32 = splat_n(240u32);
					let t33 = clt_r(x3, t32);
					let mut t34 = Z2;
					let t35 = t30 & t33;
					let t36 = t30 & !t33;
					{
						let t37 = splat_n(3u32);
						t34 = bsl_r(t35, t37, t34);
					}
					{
						let t38 = splat_n(4u32);
						t34 = bsl_r(t36, t38, t34);
					}
					t28 = bsl_r(t30, t34, t28);
				}
				t23 = bsl_r(t25, t28, t23);
			}
			x4 = t23;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t20, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t39 = t20;
			loop {
				let t40 = splat_n(x5);
				let t41 = clt_r(t40, x4);
				let t42 = ix_on_n(t39, t0);
				let t43 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t42, 24);
				let t44 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t43);
				let t45 = t41 & t44;
				t39 = t39 & t45;
				if !any_n(&t39) { break; }
				let t46 = ix_on_n(t39, t0);
				let t47 = ld_u64_n(x0b as *const u8, t46, 24);
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t49 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t39, t49, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t50: R<2> = lo_n(t48);
				let t51 = t47 + cat_w_n(t50, Z2);
				let t52 = addrs_w_n(t51, t39);
				let t53 = ldj_u8_n(|j| (t52[j] as *const u8) as *const u8);
				let t54: R<2> = R(core::array::from_fn(|r| vshlq_u32(t53[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t55 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t54;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t39, t55, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t56 = t39 & live;
				let t57 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t20, x4, res);
			live = live & !t20;
		}
		if any_n(&live) {
			let t58 = ix_on_n(live, t0);
			let t59 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t58, 24);
			let t60 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t59);
			let t61 = live & t60;
			if any_n(&t61) {
				let t62 = i53a5147b2a5802b8(l, lid0, t61, t17, &mut (*x2));
				res = bsl_r(t61, t62, res);
				live = live & !t61;
			}
			if any_n(&live) {
				let t63 = ix_on_n(live, t0);
				let t64 = ld_u64_n(x0b as *const u8, t63, 24);
				let t65 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t66 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t66, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t67: R<2> = lo_n(t65);
				let t68 = t64 + cat_w_n(t67, Z2);
				let t69 = addrs_w_n(t68, live);
				x6 = ldj_u8_n(|j| (t69[j] as *const u8) as *const u8);
				let t70 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t72[r])));
				let t74: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t73[r])));
				let t75: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t74[r])));
				let t76: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t75[r])));
				let t77 = t76;
				't78: {
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], Z))));
					if any_n(&t79) {
						let t80 = splat_n(34u32);
						let t81 = i53a5147b2a5802b8(l, lid0, t79, t80, &mut (*x2));
						res = bsl_r(t79, t81, res);
						live = live & !t79;
					}
					let t82: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(1)))));
					if any_n(&t82) {
						let t83 = i53a5147b2a5802b8(l, lid0, t82, t17, &mut (*x2));
						res = bsl_r(t82, t83, res);
						live = live & !t82;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(2)))));
					if any_n(&t84) {
						let t85 = splat_n(10u32);
						let t86 = i53a5147b2a5802b8(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(3)))));
					if any_n(&t87) {
						let t88 = splat_n(9u32);
						let t89 = i53a5147b2a5802b8(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(4)))));
					if any_n(&t90) {
						let t91 = splat_n(13u32);
						let t92 = i53a5147b2a5802b8(l, lid0, t90, t91, &mut (*x2));
						res = bsl_r(t90, t92, res);
						live = live & !t90;
					}
					let t93: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(5)))));
					if any_n(&t93) {
						let t94 = i4852990d000d60e1(l, lid0, t93, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t93, t94, x7);
						let t95 = splat_n(4294967295u32);
						let t96 = ceq_r(x7, t95);
						let mut t97 = Z2;
						let t98 = t93 & t96;
						let t99 = t93 & !t96;
						{
							t97 = bsl_r(t98, t95, t97);
						}
						if any_n(&t99) {
							let t100 = i53a5147b2a5802b8(l, lid0, t99, x7, &mut (*x2));
							t97 = bsl_r(t99, t100, t97);
						}
						res = bsl_r(t93, t97, res);
						live = live & !t93;
					}
					let t101: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t77[r], vdupq_n_u32(6)))));
					if any_n(&t101) {
						let t102 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t103 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t101, t103, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t104 = i53a5147b2a5802b8(l, lid0, t101, t17, &mut (*x2));
						res = bsl_r(t101, t104, res);
						live = live & !t101;
					}
				}
			}
		}
	}
	res
}

/// `consolidate_ranks_items_n`.
pub(super) unsafe fn i0cad3b0b1138c931(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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

/// `merge_passes_more`.
pub(super) unsafe fn i0ce59cbd39efebcb(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_36 = Z8;
	let [mut x8, mut x7_0] = [Z16; 2];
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
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = id97c268fb67d6501(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn i0cfeab65699c236e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[r + 2]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[r + 2]))));
	return res;
}

/// `k0_item`.
pub(super) unsafe fn i0d4ba4153be7d948(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: &mut R<2>) -> R<2> {
	let mut x9 = Z2;
	let [mut x6, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat64_n(arg0 as usize as u64);
	let t1 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = ifa34a76351e5b729(l, lid0, live, t0, t1);
	let t2 = addrs_w_n(x6, live);
	x7 = ia9b7177a178b9517(l, lid0, live, arg0, arg2);
	let t3 = addrs_w_n(x7, live);
	let t4 = splat64_n(arg0 as usize as u64);
	let t5 = splat_n((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ifa34a76351e5b729(l, lid0, live, t4, t5);
	let t6 = addrs_w_n(x8, live);
	x9 = ie2bfa20544aba04b(l, lid0, live, x7);
	let t7 = i9ca2d59eba7ec6f2(l, lid0, live, x9);
	let t8 = ibda8ed340e892aac(l, lid0, live, x6, x9);
	let t9 = splat_n(32u32);
	let t10 = t9 * t8;
	let t11 = t7 + t10;
	let t12 = splat_n(2u32);
	let t13 = t12 * x3;
	let t14 = Z2;
	let t15 = t13 + t14;
	let t16 = splat_n(4u32);
	let t17 = t16 * t15;
	let t18 = t11 + t17;
	let t19: R<2> = lo_n(t18);
	let t20 = x6 + cat_w_n(t19, Z2);
	let t21 = addrs_w_n(t20, live);
	let t22 = ldj_u32_n(|j| (t21[j] as *const u8) as *const u8);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t22, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t23 = i68b20e9d318132f0(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t24 = words2(live);
	for j in 0..8 { if t24[j] != 0 { core::ptr::copy(((t23.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t25 = id27f7cc91fe2d4b8(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t26 = iota_n(x4i);
	let t27 = words2(t26);
	stj_u64_n(live, t25, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t27[j] as usize * 200));
	let t28 = x6 + splat64_n(384u64);
	let t29: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t30 = ldj_u32_n(|j| (t29[j] as *const u8) as *const u8);
	let t31 = cat_w_n(lo_n(t30), Z2);
	let t32 = words2(t26);
	stj_u64_n(live, t31, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t32[j] as usize * 200));
	let t33 = x6 + splat64_n(388u64);
	let t34: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t35 = ldj_u32_n(|j| (t34[j] as *const u8) as *const u8);
	let t36 = cat_w_n(lo_n(t35), Z2);
	let t37 = words2(t26);
	stj_u64_n(live, t36, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t37[j] as usize * 200));
	let t38 = x6 + splat64_n(392u64);
	let t39: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t40 = ldj_u32_n(|j| (t39[j] as *const u8) as *const u8);
	let t41 = cat_w_n(lo_n(t40), Z2);
	let t42 = words2(t26);
	stj_u64_n(live, t41, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t42[j] as usize * 200));
	let t43 = i9ca2d59eba7ec6f2(l, lid0, live, x9);
	let t44 = ibda8ed340e892aac(l, lid0, live, x6, x9);
	let t45 = t9 * t44;
	let t46 = t43 + t45;
	let t47 = t12 * x3;
	let t48 = splat_n(1u32);
	let t49 = t47 + t48;
	let t50 = t16 * t49;
	let t51 = t46 + t50;
	let t52: R<2> = lo_n(t51);
	let t53 = x6 + cat_w_n(t52, Z2);
	let t54 = addrs_w_n(t53, live);
	res = ldj_u32_n(|j| (t54[j] as *const u8) as *const u8);
	return res;
}

/// `cache_commit_commit_items_inner`.
pub(super) unsafe fn i0d5dee4549826c29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t12 = if any_n(&t11) { Some(i66b001245f125e5d(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i66b001245f125e5d(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i66b001245f125e5d(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i66b001245f125e5d(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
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

/// `atom_is`.
pub(super) unsafe fn i0e4b55d812e892bc(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2b: *const u8, x2i: u32) -> R<8> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z8; 3];
	let [mut x3, mut x4, mut x5] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = ie2300e61e20da63e(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z16;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<16>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t12 = splat64((t8[32 + j] as u64) << 32 | t8[j] as u64);
				let t13 = splat(u32::MAX);
				let t14 = n32(t13, 0);
				let t15 = if any_n(&t14) { i90e54cbbdef1a689(l, lid0, t14, t11, n64(t12, 0)) } else { Z4 };
				let t16 = n32(t13, 1);
				let t17 = if any_n(&t16) { i90e54cbbdef1a689(l, lid0.wrapping_add(8u32), t16, t11, n64(t12, 1)) } else { Z4 };
				let t18 = n32(t13, 2);
				let t19 = if any_n(&t18) { i90e54cbbdef1a689(l, lid0.wrapping_add(16u32), t18, t11, n64(t12, 2)) } else { Z4 };
				let t20 = n32(t13, 3);
				let t21 = if any_n(&t20) { i90e54cbbdef1a689(l, lid0.wrapping_add(24u32), t20, t11, n64(t12, 3)) } else { Z4 };
				let t22 = j64([t15, t17, t19, t21]);
				t9[j] = vgetq_lane_u32::<0>(t22[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t22[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = ib52cbb4a81ccb343(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = ib52cbb4a81ccb343(l, lid0, live, x0b, x0i, x1);
	let t23 = iota(x2i);
	let t24 = ix_on(live, t23);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t24, 24);
	let mut t25 = live;
	loop {
		let t26 = i10d3742a93d8e7d5(l, lid0, t25, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t25, t26, x8);
		let t27 = Z8;
		let t28 = cne_r(t26, t27);
		let t29 = splat(4294967295u32);
		let t30 = cne_r(x8, t29);
		let t31 = t28 & t30;
		t25 = t25 & t31;
		if !any(&t25) { break; }
		x9 = 0u32;
		let mut t32 = t25;
		loop {
			let t33 = splat(x9);
			let t34 = clt_r(t33, x8);
			t32 = t32 & t34;
			if !any(&t32) { break; }
			let t35 = ge64(x4, x5);
			let t36 = iota(x0i);
			let t37 = ix_on(t32, t36);
			let t38 = ld_u64(x0b as *const u8, t37, 16);
			let t39 = x3 + x4;
			let t40 = t38 + t39;
			let t41 = lda_u8(t40, t32);
			let t42: R<8> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t43 = splat(255u32);
			let t44 = t42 & t43;
			let t45 = cne_r(t41, t44);
			let t46 = t35 | t45;
			let t47 = t32 & t46;
			{
				let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t47, t48, res);
				live = live & !t47;
			}
			let t49 = t32 & live;
			let t50 = x9;
			x9 = x9.wrapping_add(1u32);
			let t51 = x4 + splat64(1u64);
			let t52 = x4;
			x4 = bsl_w(t49, t51, x4);
			t32 = t32 & live;
		}
		t25 = t25 & live;
	}
	if any(&live) {
		let t53 = Z8;
		let t54 = ceq_r(x8, t53);
		let t55 = eq64(x4, x5);
		let t56 = t54 & t55;
		res = bsl_r(live, t56, res);
		live = live & !live;
	}
	res
}

/// `merge_place_inner`.
pub(super) unsafe fn i0e67152a3f6647a0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i1412dc82e41ce654(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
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
	i38662cfbacf5580e(l, lid0, t16.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `consolidate_rowsout_inner`.
pub(super) unsafe fn i0e866c9b16b623e1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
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
		let t22 = splat_n((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `layer_get`.
pub(super) unsafe fn i0f3ad1da58333ab9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 4160);
	i1128ea1dabd7c2c5(l, lid0, live, t2, 1u32);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x0b as *const u8, t3, 4160);
	res = ic3c3d5bf3f123ba8(l, lid0, live, t4, x1, x2);
	return res;
}

/// `replace_rows_replace_items_n`.
#[inline]
pub(super) unsafe fn i0f7d46afe00846ee(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_continue_far`.
pub(super) unsafe fn i0fc864fbecaacd45(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>, x4: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<8> = lo(t1);
	let t3 = x0 + cat_w(t2, Z8);
	sta_u32(t3, live, x4);
	let t4 = splat(208u32);
	let t5 = x1 + t4;
	let t6: R<8> = lo(t5);
	let t7 = x0 + cat_w(t6, Z8);
	sta_u32(t7, live, x2);
	let t8 = splat(144u32);
	let t9 = x1 + t8;
	let t10: R<8> = lo(t9);
	let t11 = x0 + cat_w(t10, Z8);
	let t12 = cat_w(lo(x3), Z8);
	sta_u64(t11, live, t12);
	let t13 = splat(4u32);
	let t14 = x1 + t13;
	let t15: R<8> = lo(t14);
	let t16 = x0 + cat_w(t15, Z8);
	let t17 = lda_u32(t16, live);
	let t18 = splat(82u32);
	let t19 = t17 | t18;
	sta_u32(t16, live, t19);
}

/// `square_map_inner`.
pub(super) unsafe fn i102d958e3626b7a7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [Z4; 4];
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
		let t10 = splat64_n(arg0 as usize as u64);
		let t11 = splat_n((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifa34a76351e5b729(l, lid0, live, t10, t11);
		let t12 = addrs_w_n(x10, live);
		let t13 = splat64_n(arg0 as usize as u64);
		let t14 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifa34a76351e5b729(l, lid0, live, t13, t14);
		let t15 = addrs_w_n(x11, live);
		let t16 = x10 + splat64_n(328u64);
		let t17: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64_n(|j| (t17[j] as *const u8) as *const u8);
		let t18 = splat64_n(8u64) * x12;
		let t19 = splat64_n(16u64) + t18;
		let t20 = x11 + splat64_n(320u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(320u64 as u64 as usize));
		sta_u64_n(t20, live, t19);
		let t22 = x11 + splat64_n(328u64);
		let t23: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(328u64 as u64 as usize));
		sta_u64_n(t22, live, x12);
		let t24 = x10 + splat64_n(336u64);
		let t25: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t28 = cat_w_n(t26, t27);
		let t29 = t24 + t28;
		let t30 = addrs_w_n(t29, live);
		x13 = ldj_u64_n(|j| (t30[j] as *const u8) as *const u8);
		let t31 = x13 * x13;
		let t32 = t31 * x13;
		let t33 = x11 + splat64_n(336u64);
		let t34: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(336u64 as u64 as usize));
		let t35: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t36: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t37 = cat_w_n(t35, t36);
		let t38 = t33 + t37;
		sta_u64_n(t38, live, t32);
	}
}

/// `cands_of`.
pub(super) unsafe fn i103b69312cabe75e(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [[u8; 24]; 32] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20, mut x5_40] = [Z8; 5];
	let mut x5_16 = Z16;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i106ac38462bc3f5f(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i106ac38462bc3f5f(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = splat(a1);
	x4 = Z8;
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x3, t0);
		let t2 = splat(a0);
		let t3 = cne_r(x3, t2);
		let t4 = t1 & t3;
		if !any(&t4) { break; }
		let t5 = splat64(arg0 as usize as u64);
		let t6 = id5833010f269c4c7(l, lid0, splat(u32::MAX), t5, x3);
		let t7 = iota(0u32);
		x5_16 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 64);
		let t8 = addrs_w(x5_16, splat(u32::MAX));
		x5_40 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t9 = i5c582d5f67deb08d(l, lid0, splat(u32::MAX), x5_16);
		let t10 = if47e88e206054137(l, lid0, splat(u32::MAX), x5_16);
		let t11 = t9 - t10;
		x4 = x4 + t11;
		x3 = x5_40;
	}
	let t12 = splat(a0);
	let t13 = cne_r(x3, t12);
	x2_20 = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if a0 == 4294967295u32 { u32::MAX } else { 0 }), t13[r])));
	let mut t14 = Z8;
	let t15 = !x2_20;
	{
		let t16: u32;
		if ((x2_8) > (x2_12)) {
			t16 = x2_8;
		} else {
			t16 = x2_12;
		}
		let t17 = splat(t16);
		t14 = bsl_r(x2_20, t17, t14);
	}
	{
		let t18 = splat(x2_12.wrapping_sub(x2_8));
		let t19 = t18 + x4;
		t14 = bsl_r(t15, t19, t14);
	}
	x2_16 = t14;
	let mut t20 = [[0u8; 24]; 32];
	let t21 = words8(x2_16);
	let t22 = words8(x2_20);
	for j in 0..32 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t20[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(20) as *mut bool).write_unaligned(t22[j] != 0); (t20[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t20[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..32 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `state_end`.
pub(super) unsafe fn i106ac38462bc3f5f(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(arg0 as usize as u64);
		let t2 = splat(x1);
		let t3 = id5833010f269c4c7(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(31);
		let t8 = words8(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i10d3742a93d8e7d5(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>, x2: &mut R<8>) -> R<8> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z8;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t11: R<8> = lo(t8);
		let t12 = t7 + cat_w(t11, Z8);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<8> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z8;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z8;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z8;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t49: R<8> = lo(t47);
				let t50 = t46 + cat_w(t49, Z8);
				let t51 = lda_u8(t50, t38);
				let t52: R<8> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = i55193ebbd98c819e(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t65: R<8> = lo(t63);
				let t66 = t62 + cat_w(t65, Z8);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i55193ebbd98c819e(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = i55193ebbd98c819e(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i55193ebbd98c819e(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i55193ebbd98c819e(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i55193ebbd98c819e(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = i979816b13ea078a6(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z8;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i55193ebbd98c819e(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
						let t101 = i55193ebbd98c819e(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `cand_id`.
pub(super) unsafe fn i110b124c469ace19(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<8>) -> R<8> {
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [Z8; 5];
	let mut x4_16 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(20u64 as usize) as *const u8, t1, 24);
	let t3 = tst_r(t2, t2);
	let t4 = t3 & live;
	if any(&t4) {
		res = x2;
		return res;
	}
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 24);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t7, 24);
	let t9 = t6 - t8;
	let t10 = clt_r(x2, t9);
	let t11 = live & t10;
	if any(&t11) {
		let t12 = ix_on(t11, t0);
		let t13 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = t13 + x2;
		res = bsl_r(t11, t14, res);
		live = live & !t11;
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 24);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t17, 24);
		let t19 = t16 - t18;
		x2 = x2 - t19;
		let t20 = ix_on(live, t0);
		x3 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t20, 24);
		let mut t21 = live;
		loop {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u32(x1b as *const u8, t22, 24);
			let t24 = cne_r(x3, t23);
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x3, t25);
			let t27 = t24 & t26;
			t21 = t21 & t27;
			if !any(&t21) { break; }
			let t28 = splat64(arg0 as usize as u64);
			let t29 = id5833010f269c4c7(l, lid0, t21, t28, x3);
			let t30 = iota(0u32);
			let t31 = ix_on(t21, t30);
			x4_16 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(16) as *const u8, t31, 64);
			let t32 = addrs_w(x4_16, t21);
			let t33 = ix_on(t21, t30);
			x4_40 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(40) as *const u8, t33, 64);
			x5 = if47e88e206054137(l, lid0, t21, x4_16);
			let t34 = i5c582d5f67deb08d(l, lid0, t21, x4_16);
			x6 = t34 - x5;
			let t35 = clt_r(x2, x6);
			let t36 = t21 & t35;
			if any(&t36) {
				let t37 = x5 + x2;
				let t38 = splat(1u32);
				let t39 = n32(t36, 0);
				let t40 = if any_n(&t39) { ic3c3d5bf3f123ba8(l, lid0, t39, n64(x4_16, 0), n32(t37, 0), n32(t38, 0)) } else { Z4 };
				let t41 = n32(t36, 1);
				let t42 = if any_n(&t41) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(8u32), t41, n64(x4_16, 1), n32(t37, 1), n32(t38, 1)) } else { Z4 };
				let t43 = n32(t36, 2);
				let t44 = if any_n(&t43) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(16u32), t43, n64(x4_16, 2), n32(t37, 2), n32(t38, 2)) } else { Z4 };
				let t45 = n32(t36, 3);
				let t46 = if any_n(&t45) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(24u32), t45, n64(x4_16, 3), n32(t37, 3), n32(t38, 3)) } else { Z4 };
				let t47 = j64([t40, t42, t44, t46]);
				x7 = lo(t47);
				let t48 = ix_on(t36, t0);
				let t49 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t48, 24);
				let t50 = clt_r(x7, t49);
				let mut t51 = Z8;
				let t52 = t36 & t50;
				let t53 = t36 & !t50;
				{
					t51 = bsl_r(t52, x7, t51);
				}
				{
					t51 = bsl_r(t53, t25, t51);
				}
				res = bsl_r(t36, t51, res);
				live = live & !t36;
			}
			let t54 = t21 & live;
			if any(&t54) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t55 = t21 & live;
			t21 = t21 & live;
		}
		if any(&live) {
			let t56 = splat(4294967295u32);
			res = bsl_r(live, t56, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i1128ea1dabd7c2c5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64_n(x0, splat64_n(0u64));
	let t1 = live & t0;
	{
		let t2 = splat_n(x1);
		let t3 = ic0e042378bb01f69(l, lid0, t1, x0, t2);
	}
}

/// `runs_len`.
pub(super) unsafe fn i112ab5d1cad8a56e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let [mut x1, mut x2] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, x2, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i113c7bc341762bfa(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32, x3: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = x3 * t0;
	let t2 = i1f08edbabc1272e0(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = i564707fa4b421b4f(l, lid0, live, t5, t6);
	let t7 = i1f08edbabc1272e0(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i11ff91d71adb1d81(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any_n(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat_n(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any_n(&t2) { break; }
		let t3 = x3 + splat64_n((x6 as u64).wrapping_mul(4u64));
		let t4 = addrs_w_n(t3, live);
		let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
		let t6 = splat_n(255u32);
		let t7 = t5 & t6;
		let t8 = splat_n(x6.wrapping_mul(776u32));
		let t9 = x2 + t8;
		let t10 = Z2;
		let t11 = t9 + t10;
		let t12: R<2> = lo_n(t11);
		let t13 = x0 + cat_w_n(t12, Z2);
		sta_u32_n(t13, live, t7);
		let t14 = x3 + splat64_n((x6 as u64).wrapping_mul(4u64));
		let t15 = addrs_w_n(t14, live);
		let t16 = ldj_u32_n(|j| (t15[j] as *const u8) as *const u8);
		let t17 = splat_n(65540u32);
		let t18 = ceq_r(t16, t17);
		let mut t19 = Z2;
		let t20 = live & t18;
		let t21 = live & !t18;
		{
			let t22 = splat_n((-2147483648i32) as u32);
			t19 = bsl_r(t20, t22, t19);
		}
		{
			let t23 = splat_n(0i32 as u32);
			t19 = bsl_r(t21, t23, t19);
		}
		let t24 = splat_n(x6.wrapping_mul(776u32));
		let t25 = x2 + t24;
		let t26 = splat_n(4u32);
		let t27 = t25 + t26;
		let t28: R<2> = lo_n(t27);
		let t29 = x0 + cat_w_n(t28, Z2);
		sta_u32_n(t29, live, t19);
		let t30 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t31 = splat_n(8u32);
	let t32 = x1 + t31;
	let t33: R<2> = lo_n(t32);
	let t34 = x0 + cat_w_n(t33, Z2);
	let t35 = splat_n(x5);
	sta_u32_n(t34, live, t35);
	let t36 = splat_n(20u32);
	let t37 = x1 + t36;
	let t38: R<2> = lo_n(t37);
	let t39 = x0 + cat_w_n(t38, Z2);
	sta_u32_n(t39, live, x4);
	let t40 = splat_n(24u32);
	let t41 = x1 + t40;
	i6501d1d3d2655951(l, lid0, live, x0, t41, x2, x4, 8u32);
}

/// `clif_rel_len`.
pub(super) unsafe fn i12765e1ca4737461(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64) -> R<2> {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 0u64;
	x2 = x1;
	x3 = x2.wrapping_add(40u64);
	x4 = i969149035666a32b(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i131cb315b1b13886(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

