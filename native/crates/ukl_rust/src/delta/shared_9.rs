//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
pub(super) unsafe fn ia50c3f816e6aca9e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>, x2: &mut R<8>) -> R<8> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z8;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t11: R<8> = lo(t8);
		let t12 = t7 + cat_w(t11, Z8);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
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
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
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
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = i55193ebbd98c819e(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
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
						let t91 = i9c107f23591d418a(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn ia50f8f01f1558ab1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = R(core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[r + 8]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[r + 8]))));
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
pub(super) unsafe fn ia631391f33384d74(l: &Launch, lid0: u32, x0: R<8>, x1: u32) -> R<8> {
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = words8(x0);
	let t1 = splat(x1 & 31u32);
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some((j ^ t2[j] as usize) & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs8(t3);
	return res;
}

/// `order_passes_items_inner`.
pub(super) unsafe fn ia696aa3fd6af8423(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ie06fb9201616d5a8(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `atoms_word`.
#[inline]
pub(super) unsafe fn ia6ba1a02ead2eaf3(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(a1.wrapping_add(x1 as u64) as usize) as *const u64).read_unaligned();
	return res;
}

/// `phase_ixopen`.
pub(super) unsafe fn ia6c20c89db116092(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8] = [Z8; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b as *const u8, t2, 200);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let mut t6 = Z8;
		let t7 = splat(x3);
		x4 = i009f935663b809d0(l, lid0, t0, x0, x1b, x1i, t7);
		let t8 = ix_on(t0, t1);
		x5 = ld_u32(x1b.wrapping_add(4u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 200);
		let t9 = Z8;
		let t10 = x4 + t9;
		let t11: R<8> = lo(t10);
		let t12 = x0 + cat_w(t11, Z8);
		sta_u32(t12, t0, x5);
		x6 = 0u32;
		loop {
			let t13 = splat(x6);
			let t14 = clt_r(t13, x5);
			let t15 = t14 & t0;
			if !any(&t15) { break; }
			let t16 = ix_on(t0, t1);
			let t17 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 200);
			let t18: R<8> = R(core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(65535))));
			let t19: R<8> = lo(x4);
			let t20 = x0 + cat_w(t19, Z8);
			let t21 = t20 + splat64(8u64);
			let t22 = t21 + splat64(2u32.wrapping_mul(x6) as u64);
			sta_u16(t22, t0, t18);
			let t23 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t24 = splat(1u32);
		let t25 = ceq_r(x5, t24);
		let t26 = ix_on(t0, t1);
		let t27 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t26, 200);
		let t28 = splat(32u32);
		let t29 = t27 + t28;
		let t30: R<8> = lo(t29);
		let t31 = x0 + cat_w(t30, Z8);
		let t32 = lda_u32(t31, t0);
		let t33 = ceq_r(t32, t24);
		let t34 = t25 & t33;
		let t35 = ix_on(t0, t1);
		let t36 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t35, 200);
		let t37: R<8> = lo(t36);
		let t38 = x0 + cat_w(t37, Z8);
		let t39 = t38 + splat64(16u64);
		let t40 = lda_u16(t39, t0);
		let t41 = ix_on(t0, t1);
		let t42 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t41, 200);
		let t43 = ceq_r(t40, t42);
		let t44 = t34 & t43;
		let t45 = t44 & t0;
		if any(&t45) {
			let t46 = splat(4u32);
			let t47 = x4 + t46;
			let t48: R<8> = lo(t47);
			let t49 = x0 + cat_w(t48, Z8);
			sta_u32(t49, t0, t24);
			t6 = t6 | t0;
		}
		let t50: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
		if any(&t50) {
			let t51 = ix_on(t0, t1);
			let t52 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t51, 200);
			let t53 = t52 + t24;
			let t54 = splat(4u32);
			let t55 = t54 * t53;
			let t56 = splat(8u32);
			x7 = i2eae0f7f2024913d(l, lid0, t0, arg5, 1u32, t55, t56);
			let t57 = ix_on(t0, t1);
			let t58 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t57, 200);
			let t59 = cgt_r(t58, t24);
			let mut t60 = Z8;
			let t61 = t0 & t59;
			let t62 = t0 & !t59;
			if any(&t61) {
				let t63 = ix_on(t61, t1);
				let t64 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t63, 200);
				t60 = bsl_r(t61, t64, t60);
			}
			{
				t60 = bsl_r(t62, t24, t60);
			}
			let t65 = t56 * t60;
			x8 = i2eae0f7f2024913d(l, lid0, t0, arg5, 1u32, t65, t56);
			let t66 = splat(4294967295u32);
			let t67 = ceq_r(x7, t66);
			let t68 = ceq_r(x8, t66);
			let t69 = t67 | t68;
			let t70 = t0 & t69;
			{
				live = live & !t70;
			}
			let t71: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
			if any(&t71) {
				let t72 = ix_on(t71, t1);
				let t73 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t72, 200);
				let t74 = t73 - t24;
				let t75 = splat(24u32);
				let t76 = x4 + t75;
				let t77: R<8> = lo(t76);
				let t78 = x0 + cat_w(t77, Z8);
				let t79 = cat_w(lo(t74), Z8);
				sta_u64(t78, t71, t79);
				let t80 = x4 + t28;
				let t81 = ix_on(t71, t1);
				let t82 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t81, 200);
				let t83 = t82 + t24;
				i0bd272bbcaad3414(l, lid0, t71, x0, t80, x7, t83, 4u32);
				let t84 = splat(40u32);
				let t85 = x4 + t84;
				let t86 = ix_on(t71, t1);
				let t87 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t86, 200);
				i0bd272bbcaad3414(l, lid0, t71, x0, t85, x8, t87, 4u32);
				let t88 = splat(48u32);
				let t89 = x4 + t88;
				let t90 = ix_on(t71, t1);
				let t91 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t90, 200);
				let t92 = t54 * t91;
				let t93 = x8 + t92;
				let t94 = ix_on(t71, t1);
				let t95 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t94, 200);
				i0bd272bbcaad3414(l, lid0, t71, x0, t89, t93, t95, 4u32);
			}
		}
		let t96 = t0 & live;
		let t97 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `consolidate_segments_inner`.
pub(super) unsafe fn ia6e0149ce2959f09(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		id8587fb2a02ca10e(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn ia6f162907a62499a(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = i0774cfecc8e4cc2c(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	return res;
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn ia7b2768d9569428b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `merge_open_inner`.
pub(super) unsafe fn ia7bc5daead7e2cb6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	ib509071126ef2f90(l, lid0, t22.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = !t27;
	let mut t29: R<8> = t27;
	if any(&t28) {
		let t30 = i3a9ca5f6474f16e3(l, lid0, t28, t22.as_ptr() as *const u8, 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat64(arg0 as usize as u64);
		let t32 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i14dcb7a8e787edf1(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = i4beaff460365082e(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = if641a39680684fdd(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = t38 * t39;
		let t41 = i23ab1fbdaf8fc6fa(l, lid0, live, t33, t35, t40);
		i6bdb2167b1017e1d(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 2u32, arg5);
		let t42 = iac1e5aade7120a4a(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i1defd55ba1c63eef(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			ia6c20c89db116092(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `consolidate_place_items_inner`.
pub(super) unsafe fn ia8313ed06519ec5c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i85aae68047f43187(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `delta_sort_items`.
pub(super) unsafe fn ia844d1631f17b13c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0: R<8> = lo(x1);
	let t1 = x0 + cat_w(t0, Z8);
	let t2 = lda_u32(t1, live);
	let t3 = clt_r(t2, x2);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x2, t4);
	}
	{
		let t7 = Z8;
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `rr_number`.
pub(super) unsafe fn ia8f65ed5b95490f7(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>, x2: &mut R<16>) -> R<8> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z8; 5];
	let [mut x6, mut x7, mut x3_0] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ied54200dad0485e4(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i4dc21dd08e7b6653(l, lid0, live, &mut (*x0), x1);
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

/// `atoms_of`.
pub(super) unsafe fn ia9128b6d8edd236c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> [[u8; 16]; 32] {
	let [mut x1_0, mut x1_8] = [Z16; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = splat64(0u64);
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u64(t2, live);
	let mut t3 = [[0u8; 16]; 32];
	let t4 = words16(x1_0);
	let t5 = words16(x1_8);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t5[32 + j] as u64) << 32 | t5[j] as u64); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `sk_group_steps`.
pub(super) unsafe fn ia99ea16a09bc1683(l: &Launch, lid0: u32, x0: R<16>, x1: R<8>, x2: R<16>, x3: u32, mut x4: R<8>, x5: u32, x6: u32, arg8: *const u8) -> R<8> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z8; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = Z8;
	x8 = t0;
	x9 = 0u32;
	loop {
		let t1 = splat(x9);
		let t2 = clt_r(t1, x1);
		if !any(&t2) { break; }
		x10 = x5.wrapping_add(x9);
		let t3 = iota(x10);
		let t4 = clt_r(t3, x1);
		let mut t5 = Z8;
		let t6 = !t4;
		{
			let t7: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r])));
			let t8: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r])));
			let t9 = cat_w(t7, t8);
			let t10 = x0 + t9;
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x11 = t5;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z8;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i2a1babb70acd0c91(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z8;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z8;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t3 - x13;
			let t27 = cat_w(lo(t26), Z8);
			let t28 = ie7c9ed67ddbd27fe(l, lid0, t23, t27);
			let t29 = cat_w(lo(x11), Z8);
			let t30 = ie7c9ed67ddbd27fe(l, lid0, t23, t29);
			let t31 = t28 + t30;
			t24 = bsl_r(t23, t31, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t32 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t32.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t32.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t33 = ne64(x2, splat64(0u64));
		let t34 = cne_r(x11, t0);
		let t35 = t33 & t34;
		{
			let t36 = splat(x3);
			let t37 = t36 + x4;
			let t38 = t37 + x14_0;
			let t39 = t3 - x13;
			let t40 = cat_w(lo(t39), Z8);
			let t41 = i78af36a2b5e79b49(l, lid0, t35, x2, t38, t40);
			let t42 = cat_w(lo(x11), Z8);
			let t43 = i78af36a2b5e79b49(l, lid0, t35, x2, t41, t42);
		}
		x4 = x4 + x14_4;
		let t44 = cne_r(x12_4, t0);
		if any(&t44) {
			let t45 = splat(1u32);
			x8 = x12_4 - t45;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `merge_rowsout_items_inner`.
pub(super) unsafe fn ia9b06fd44052ced6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i403e458849d648b1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `item_digest`.
pub(super) unsafe fn ia9d437af8c63e0d2(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<16> {
	let mut x3: u32 = 0;
	let mut x4 = Z8;
	let mut x2 = Z16;
	let mut live = k;
	let mut res = Z16;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = id3e580d9edf3d164(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = i235fa5ae86875cdc(l, lid0, t0, x0b, x0i, x1, t3);
		let t5 = splat64(0u64);
		let t6 = i693936ebc1b6e442(l, lid0, t0, t5, 0u64, x2, t4);
		x2 = bsl_w(t0, t6, x2);
		let t7 = t0 & live;
		let t8 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t9 = splat64(0u64);
	let t10 = splat64(24301u64);
	res = i693936ebc1b6e442(l, lid0, live, t9, 0u64, x2, t10);
	return res;
}

/// `consolidate_seal_inner`.
pub(super) unsafe fn ia9d9c781816d28a4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = i3a9ca5f6474f16e3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = !t21;
		let t23 = live & t22;
		if any(&t23) {
			i67f4ae80ef405d75(l, lid0, t23, t10.as_ptr() as *const u8, 0u32, x12);
		}
		let t24 = splat64(arg0 as usize as u64);
		let t25 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t26 = id82e3f7ba45cd0d0(l, lid0, live, t24, t25);
		i23cbd72a58bb4bea(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, t26);
	}
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn iaa1668bb12602838(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [Z8; 2];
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
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t22, t23);
	idda208f2ecf87e7f(l, lid0, arg0, arg2, 1i32 != 0, t18, t21, t24, x9, x10, arg8, arg8_x7);
}

/// `cache_next`.
pub(super) unsafe fn iaa79c0ff84bf0fde(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = x1 + t0;
	let t2: R<8> = lo(t1);
	let t3 = x0 + cat_w(t2, Z8);
	x2 = lda_u32(t3, live);
	let t4 = splat(28u32);
	let t5 = x1 + t4;
	let t6: R<8> = lo(t5);
	let t7 = x0 + cat_w(t6, Z8);
	x3 = lda_u32(t7, live);
	let t8 = splat(32u32);
	let t9 = x1 + t8;
	let t10 = splat(4u32);
	let t11 = t10 * x2;
	let t12 = splat(7u32);
	let t13 = t11 + t12;
	let t14 = splat(!7u32);
	let t15 = t13 & t14;
	let t16 = t9 + t15;
	let t17 = splat(8u32);
	let t18 = t17 * x3;
	res = t16 + t18;
	return res;
}

/// `layer_part_rows`.
pub(super) unsafe fn iaaf47c46b11719f8(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>) -> [[u8; 8]; 32] {
	let [mut x3, mut x2_0, mut x2_4] = [Z8; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	let t0 = Z8;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t2, 4160);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t3, 4160);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t4, 4160);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = t7 & live;
	if any(&t8) {
		let mut t9 = [[0u8; 8]; 32];
		let t10 = words8(x2_0);
		let t11 = words8(x2_4);
		for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		for j in 0..32 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = i466992e238c0aa9e(l, lid0, live, x0b, x0i, x1);
	let t12 = ceq_r(x3, t6);
	let t13 = live & t12;
	if any(&t13) {
		x2_4 = bsl_r(t13, x2_0, x2_4);
		let mut t14 = [[0u8; 8]; 32];
		let t15 = words8(x2_0);
		let t16 = words8(x2_4);
		for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t15[j]); (t14[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words8(t13);
		for j in 0..32 { if t17[j] != 0 { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !t13;
	}
	if any(&live) {
		let t18 = ix_on(live, t1);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t18, 4160);
		let t20 = ix_on(live, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22 = splat(4u32);
		let t23 = i9f4b759c72a7bdff(l, lid0, live, t21, x3, t22);
		let t24: R<8> = lo(t23);
		x2_0 = t19 + t24;
		let t25 = ix_on(live, t1);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 4160);
		let t27 = splat(2u32);
		let t28 = i9f4b759c72a7bdff(l, lid0, live, t26, x3, t27);
		let t29: R<8> = lo(t28);
		x2_4 = x2_0 + t29;
		let mut t30 = [[0u8; 8]; 32];
		let t31 = words8(x2_0);
		let t32 = words8(x2_4);
		for j in 0..32 { (t30[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t31[j]); (t30[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t32[j]); }
		let t33 = words8(live);
		for j in 0..32 { if t33[j] != 0 { res[j] = (((t30.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `cache_grows`.
pub(super) unsafe fn iab384722e5c0d392(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(368u64);
	let t1 = lda_u64(t0, live);
	let t2: R<8> = lo(t1);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let t5 = splat(2u32);
	let t6 = t5 * t4;
	let t7 = iffcfced099be1765(l, lid0, live, x0);
	res = cgt_r(t6, t7);
	return res;
}

/// `kill_place`.
pub(super) unsafe fn iab54913b046fee00(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<8>, x3: R<8>, x4: R<8>, x5: R<8>) -> R<8> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z8; 10];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<8> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<8> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<8> = lo(t7);
	let t9 = x1 + cat_w(t8, Z8);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z8;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z8;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z8;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<8> = lo(t33);
				let t35 = x1 + cat_w(t34, Z8);
				let t36 = lda_u32(t35, t29);
				let t37 = ib6e45fe6506ea5c8(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = t29 & t37;
				{
					let t39 = splat(1u32);
					let t40 = x15 + t39;
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = t29 & !t37;
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = x13 - x12;
			let t43 = x10 + t42;
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = t17 & live;
		let t45 = x12 + x4;
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `doc_of`.
pub(super) unsafe fn iabc8901102be4afc(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = id82e3f7ba45cd0d0(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id82e3f7ba45cd0d0(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = id82e3f7ba45cd0d0(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = id82e3f7ba45cd0d0(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = id8ae0fef815d7d2c(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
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

/// `clif_t_hop`.
pub(super) unsafe fn iad48fcfe16132e61(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i520caa401f923901(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = i564707fa4b421b4f(l, lid0, live, t3, t5);
	let t7 = x2 + t1;
	res = i520caa401f923901(l, lid0, live, t6, t7);
	return res;
}

/// `ord_place_pass`.
pub(super) unsafe fn iadb1507136022832(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<8>, x3: R<16>, x4: R<8>, x5: R<8>, x6: R<8>, x7: R<8>) {
	let [mut x8, mut x9] = [Z8; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ifcdb611415f47ad9(l, lid0, live, x1, x2, x4, x5);
	x9 = icc0bded01d26610c(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = t0 * x7;
	let t2 = x8 + t1;
	let t3: R<8> = lo(t2);
	let t4 = x3 + cat_w(t3, Z8);
	let t5 = lda_u32(t4, live);
	let t6: R<8> = lo(x2);
	let t7 = x1 + cat_w(t6, Z8);
	let t8 = lda_u32(t7, live);
	let t9 = i1a4a5d774eda604e(l, lid0, live, x0b, x0i, x3, x8, x6, t8, x7);
	let t10 = t0 * t9;
	let t11 = x9 + t10;
	let t12: R<8> = lo(t11);
	let t13 = x3 + cat_w(t12, Z8);
	sta_u32(t13, live, t5);
}

/// `part_of`.
pub(super) unsafe fn iae75badfc732159c(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>) -> R<16> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = Z16;
	let t7 = live & t5;
	let t8 = live & !t5;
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
		let t16 = t15 * x2;
		let t17 = t14 + t16;
		let t18: R<8> = lo(t17);
		let t19 = t12 + cat_w(t18, Z8);
		let t20 = lda_u32(t19, t8);
		let t21 = i1354f93001c4d358(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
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

/// `rr_field`.
#[inline]
pub(super) unsafe fn iaeb29051183d50ed(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i620bef5450aaa834(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `probe_next`.
pub(super) unsafe fn iaf24b82921555732(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut x1 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z8;
		let mut t3 = t0;
		loop {
			let t4 = x0 + splat64(104u64);
			let t5 = lda_u32(t4, t3);
			let t6 = x0 + splat64(108u64);
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = t3 & t8;
			if !any(&t3) { break; }
			let mut t9 = Z8;
			let t10 = x0 + splat64(96u64);
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = Z8;
			let t15 = t3 & t13;
			let t16 = t3 & !t13;
			if any(&t15) {
				let t17 = x0 + splat64(8u64);
				let t18 = lda_u64(t17, t15);
				let t19 = x0 + splat64(100u64);
				let t20 = lda_u32(t19, t15);
				let t21 = x0 + splat64(104u64);
				let t22 = lda_u32(t21, t15);
				let t23: R<8>;
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words16(t18);
					let t26 = words8(t20);
					let t27 = words8(t22);
					let mut t28 = [0u32; 32];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((t25[32 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = ib97f38fcfe0ec8a0(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = ib97f38fcfe0ec8a0(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = x0 + splat64(104u64);
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = x0 + splat64(104u64);
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = t37 + t12;
			sta_u32(t36, t3, t39);
			let t40 = x0 + splat64(8u64);
			let t41 = t40 + splat64(32u64);
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = x0 + splat64(8u64);
			let t45 = t44 + splat64(36u64);
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = t43 | t47;
			let t49 = t3 & t48;
			if any(&t49) {
				t9 = t9 | t49;
			}
			let t50: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r])));
			if any(&t50) {
				let t51 = x0 + splat64(8u64);
				let t52 = x0 + splat64(92u64);
				let t53 = lda_u32(t52, t50);
				let t54 = i6f87f41d98fb1ad6(l, lid0, t50, t51, x1, t53);
				let t55 = x0 + splat64(72u64);
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = t50 & t57;
				if any(&t58) {
					let t59 = x0 + splat64(96u64);
					let t60 = lda_u32(t59, t58);
					let t61 = Z8;
					let t62 = ceq_r(t60, t61);
					let t63 = t58 & t62;
					{
						let t64 = x0 + splat64(108u64);
						let t65 = lda_u32(t64, t63);
						let t66 = x0 + splat64(104u64);
						sta_u32(t66, t63, t65);
					}
					t9 = t9 | t58;
				}
				let t67: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r])));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = x0 + splat64(80u64);
					let t71: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(80u64 as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = x0 + splat64(84u64);
					let t74: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(84u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = x0 + splat64(8u64);
					let t77: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(8u64 as u64 as usize));
					let t78 = icfac5fb0bc5fdcdb(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = t67 & t78;
					{
						res = bsl_r(t79, x1, res);
						live = live & !t79;
					}
				}
			}
			t3 = t3 & live;
		}
		let t80: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t80) {
			let t81 = x0 + splat64(88u64);
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = t80 & t84;
			{
				res = bsl_r(t85, t83, res);
				live = live & !t85;
			}
			let t86: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r])));
			if any(&t86) {
				let t87 = x0 + splat64(88u64);
				let t88 = lda_u32(t87, t86);
				i1a89d5314b215124(l, lid0, t86, x0, t88);
			}
		}
		let t89 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `cache_is_key`.
pub(super) unsafe fn iaf2b7f756e0eeed2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>, x4: R<16>) -> R<8> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0: R<8> = lo(x1);
	let t1 = x0 + cat_w(t0, Z8);
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = x1 + t4;
	let t6: R<8> = lo(t5);
	let t7 = x0 + cat_w(t6, Z8);
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = t3 | t9;
	let t11 = live & t10;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		x5 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x5);
			let t15 = clt_r(t14, x3);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16 = ic2937619303d0943(l, lid0, t13, x0, x1, x5);
			let t17 = x4 + splat64((x5 as u64).wrapping_mul(4u64));
			let t18 = lda_u32(t17, t13);
			let t19 = cne_r(t16, t18);
			let t20 = t13 & t19;
			{
				let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t20, t21, res);
				live = live & !t20;
			}
			let t22 = t13 & live;
			let t23 = x5;
			x5 = x5.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t24, res);
			live = live & !live;
		}
	}
	res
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

/// `k0_nodes`.
pub(super) unsafe fn iafc81fcee4180d9b(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: R<16>, x2: R<8>) -> R<8> {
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
	let t12 = id82e3f7ba45cd0d0(l, lid0, live, t11, t10);
	let t13 = t12 + splat64(328u64);
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn iafd807fc8ad06a93(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z8);
	res = i076ff3975af3242f(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `merge_sketch_items_n`.
pub(super) unsafe fn ib057e0f51055c6c6(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t16: R<8>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 32];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = i71ffb251c0d53f84(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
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

/// `consolidate_places_inner`.
pub(super) unsafe fn ib194bb151dc6e167(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z8; 3];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = i23ab1fbdaf8fc6fa(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ix_on(live, t14);
		let t35 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t36, 40);
		x14 = ifcdb611415f47ad9(l, lid0, live, t33, t1, t35, t37);
		let t38 = i52a33c8f4bf24118(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = live & t39;
		if any(&t40) {
			i1a83d36922262ef7(l, lid0, t40, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t41 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(x9, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = i208733703cf6c2c5(l, lid0, t47, t10.as_ptr() as *const u8, 0u32, x12);
			if0772efa71be940b(l, lid0, t47, x12, t31.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x14, x9);
		}
		let t49 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i208733703cf6c2c5(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x12);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(x9, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = i208733703cf6c2c5(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			i8d2110f3a8477de6(l, lid0, t59, x12, t31.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x14, x9);
		}
	}
}

/// `scan_item`.
pub(super) unsafe fn ib1c754098395e628(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, mut x3: R<8>) -> [[u8; 32]; 32] {
	let mut x11 = [[0u8; 56]; 32];
	let mut x4_26: u16 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [Z8; 15];
	let mut live = k;
	let mut res: [[u8; 32]; 32] = [[0u8; 32]; 32];
	if !any(&live) { return res; }
	x4_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x4_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1 = clt_r(x3, x2);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = x0 + splat64(24u64);
		let t4 = lda_u64(t3, t2);
		let t5 = i686cc659cedf39ca(l, lid0, t2, t4, x3);
		let t6 = iota(0u32);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		x4_0 = bsl_r(t2, t8, x4_0);
		let t9 = ix_on(t2, t6);
		let t10 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t9, 24);
		x4_4 = bsl_r(t2, t10, x4_4);
		let t11 = ix_on(t2, t6);
		let t12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t11, 24);
		x4_8 = bsl_r(t2, t12, x4_8);
		let t13 = ix_on(t2, t6);
		let t14 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t13, 24);
		x4_12 = bsl_r(t2, t14, x4_12);
		let t15 = ix_on(t2, t6);
		let t16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 24);
		x4_16 = bsl_r(t2, t16, x4_16);
		let t17 = ix_on(t2, t6);
		let t18 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t17, 24);
		x4_20 = bsl_r(t2, t18, x4_20);
		let mut t19 = [[0u8; 32]; 32];
		let t20 = words8(x4_0);
		let t21 = words8(x4_4);
		let t22 = words8(x4_8);
		let t23 = words8(x4_12);
		let t24 = words8(x4_16);
		let t25 = words8(x4_20);
		let t26 = words8(x4_24);
		let t27 = words8(x4_25);
		let t28 = words8(x4_28);
		for j in 0..32 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t26[j] != 0); (t19[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t27[j] != 0); (t19[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words8(t2);
		for j in 0..32 { if t29[j] != 0 { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = live & !t2;
	}
	if any(&live) {
		x3 = x3 - x2;
		let t30 = x1 + splat64(344u64);
		x5 = lda_u32(t30, live);
		let t31 = x1 + splat64(348u64);
		x6 = lda_u32(t31, live);
		let t32 = Z8;
		let t33 = ceq_r(x3, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = splat(488u32);
			let t36 = t35 + x5;
			let t37 = ia11d80a9c3b6acfe(l, lid0, t34, x1, t35, t36);
			let t38 = iota(0u32);
			let t39 = ix_on(t34, t38);
			let t40 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t39, 24);
			x4_0 = bsl_r(t34, t40, x4_0);
			let t41 = ix_on(t34, t38);
			let t42 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 24);
			x4_4 = bsl_r(t34, t42, x4_4);
			let t43 = ix_on(t34, t38);
			let t44 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(8) as *const u8, t43, 24);
			x4_8 = bsl_r(t34, t44, x4_8);
			let t45 = ix_on(t34, t38);
			let t46 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(12) as *const u8, t45, 24);
			x4_12 = bsl_r(t34, t46, x4_12);
			let t47 = ix_on(t34, t38);
			let t48 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(16) as *const u8, t47, 24);
			x4_16 = bsl_r(t34, t48, x4_16);
			let t49 = ix_on(t34, t38);
			let t50 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(20) as *const u8, t49, 24);
			x4_20 = bsl_r(t34, t50, x4_20);
			let t51 = splat(336u32);
			x4_28 = bsl_r(t34, t51, x4_28);
			let mut t52 = [[0u8; 32]; 32];
			let t53 = words8(x4_0);
			let t54 = words8(x4_4);
			let t55 = words8(x4_8);
			let t56 = words8(x4_12);
			let t57 = words8(x4_16);
			let t58 = words8(x4_20);
			let t59 = words8(x4_24);
			let t60 = words8(x4_25);
			let t61 = words8(x4_28);
			for j in 0..32 { (t52[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t53[j]); (t52[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t54[j]); (t52[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t55[j]); (t52[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t56[j]); (t52[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t57[j]); (t52[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t58[j]); (t52[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t59[j] != 0); (t52[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t60[j] != 0); (t52[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t52[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t61[j]); }
			let t62 = words8(t34);
			for j in 0..32 { if t62[j] != 0 { res[j] = (((t52.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = live & !t34;
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64 = ceq_r(x3, t63);
			let t65 = live & t64;
			if any(&t65) {
				let t66 = splat(488u32);
				let t67 = t66 + x5;
				let t68 = t66 + x5;
				let t69 = t68 + x6;
				let t70 = ia11d80a9c3b6acfe(l, lid0, t65, x1, t67, t69);
				let t71 = iota(0u32);
				let t72 = ix_on(t65, t71);
				let t73 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t72, 24);
				x4_0 = bsl_r(t65, t73, x4_0);
				let t74 = ix_on(t65, t71);
				let t75 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(4) as *const u8, t74, 24);
				x4_4 = bsl_r(t65, t75, x4_4);
				let t76 = ix_on(t65, t71);
				let t77 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(8) as *const u8, t76, 24);
				x4_8 = bsl_r(t65, t77, x4_8);
				let t78 = ix_on(t65, t71);
				let t79 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(12) as *const u8, t78, 24);
				x4_12 = bsl_r(t65, t79, x4_12);
				let t80 = ix_on(t65, t71);
				let t81 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(16) as *const u8, t80, 24);
				x4_16 = bsl_r(t65, t81, x4_16);
				let t82 = ix_on(t65, t71);
				let t83 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(20) as *const u8, t82, 24);
				x4_20 = bsl_r(t65, t83, x4_20);
				let t84 = splat(340u32);
				x4_28 = bsl_r(t65, t84, x4_28);
				let mut t85 = [[0u8; 32]; 32];
				let t86 = words8(x4_0);
				let t87 = words8(x4_4);
				let t88 = words8(x4_8);
				let t89 = words8(x4_12);
				let t90 = words8(x4_16);
				let t91 = words8(x4_20);
				let t92 = words8(x4_24);
				let t93 = words8(x4_25);
				let t94 = words8(x4_28);
				for j in 0..32 { (t85[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t86[j]); (t85[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t87[j]); (t85[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t88[j]); (t85[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t89[j]); (t85[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t90[j]); (t85[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t91[j]); (t85[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t92[j] != 0); (t85[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t93[j] != 0); (t85[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t85[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
				let t95 = words8(t65);
				for j in 0..32 { if t95[j] != 0 { res[j] = (((t85.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = live & !t65;
			}
			if any(&live) {
				let t96 = splat(2u32);
				let t97 = x3 - t96;
				x7 = R(core::array::from_fn(|r| vshlq_u32(t97[r], vdupq_n_s32(-1))));
				let t98 = i07e93547c08fa5dd(l, lid0, live, x0, x7);
				x8 = lo(t98);
				let t99 = x3 - t96;
				let t100: R<8> = R(core::array::from_fn(|r| vandq_u32(t99[r], vdupq_n_u32(1u32))));
				let t101 = splat(4u32);
				let t102 = t101 * t100;
				let t103 = x8 + t102;
				let t104: R<8> = lo(t103);
				let t105 = x1 + cat_w(t104, Z8);
				x9 = lda_u32(t105, live);
				let t106 = x3 - t96;
				let t107: R<8> = R(core::array::from_fn(|r| vandq_u32(t106[r], vdupq_n_u32(1u32))));
				x10 = ceq_r(t107, t63);
				let mut t108 = Z8;
				let t109 = live & x10;
				let t110 = live & !x10;
				{
					t108 = bsl_r(t109, t101, t108);
				}
				{
					t108 = bsl_r(t110, t32, t108);
				}
				x4_28 = x8 + t108;
				let mut t111 = Z8;
				let t112 = live & x10;
				let t113 = live & !x10;
				{
					let t114 = ceq_r(x9, t0);
					let t115: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r])));
					t111 = bsl_r(t112, t115, t111);
				}
				{
					let t116 = ceq_r(x9, t0);
					let t117 = splat(4294967294u32);
					let t118 = ceq_r(x9, t117);
					let t119 = t116 | t118;
					let t120: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t119[r])));
					t111 = bsl_r(t113, t120, t111);
				}
				x4_24 = tst_r(t111, t111);
				let t121 = !x4_24;
				let t122 = live & t121;
				if any(&t122) {
					let t123 = ia11d80a9c3b6acfe(l, lid0, t122, x1, t32, t32);
					let t124 = iota(0u32);
					let t125 = ix_on(t122, t124);
					let t126 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t125, 24);
					x4_0 = bsl_r(t122, t126, x4_0);
					let t127 = ix_on(t122, t124);
					let t128 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t127, 24);
					x4_4 = bsl_r(t122, t128, x4_4);
					let t129 = ix_on(t122, t124);
					let t130 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(8) as *const u8, t129, 24);
					x4_8 = bsl_r(t122, t130, x4_8);
					let t131 = ix_on(t122, t124);
					let t132 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(12) as *const u8, t131, 24);
					x4_12 = bsl_r(t122, t132, x4_12);
					let t133 = ix_on(t122, t124);
					let t134 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(16) as *const u8, t133, 24);
					x4_16 = bsl_r(t122, t134, x4_16);
					let t135 = ix_on(t122, t124);
					let t136 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(20) as *const u8, t135, 24);
					x4_20 = bsl_r(t122, t136, x4_20);
					let mut t137 = [[0u8; 32]; 32];
					let t138 = words8(x4_0);
					let t139 = words8(x4_4);
					let t140 = words8(x4_8);
					let t141 = words8(x4_12);
					let t142 = words8(x4_16);
					let t143 = words8(x4_20);
					let t144 = words8(x4_24);
					let t145 = words8(x4_25);
					let t146 = words8(x4_28);
					for j in 0..32 { (t137[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t138[j]); (t137[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t139[j]); (t137[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t140[j]); (t137[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t141[j]); (t137[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t142[j]); (t137[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t143[j]); (t137[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t144[j] != 0); (t137[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t145[j] != 0); (t137[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t137[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t146[j]); }
					let t147 = words8(t122);
					for j in 0..32 { if t147[j] != 0 { res[j] = (((t137.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !t122;
				}
				if any(&live) {
					let t148 = i7521bab7a73da253(l, lid0, live, x0, x7);
					let t149 = words8(live);
					for j in 0..32 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t150 = Z8;
					let t151 = live & x10;
					let t152 = live & !x10;
					if any(&t151) {
						let t153 = iota(0u32);
						let t154 = ix_on(t151, t153);
						let t155 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t154, 56);
						t150 = bsl_r(t151, t155, t150);
					}
					if any(&t152) {
						let t156 = iota(0u32);
						let t157 = ix_on(t152, t156);
						let t158 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t157, 56);
						t150 = bsl_r(t152, t158, t150);
					}
					x4_24 = tst_r(t150, t150);
					let t159 = ceq_r(x9, t0);
					x4_25 = x10 | t159;
					let mut t160 = Z16;
					let t161 = live & x10;
					let t162 = live & !x10;
					{
						let t163 = iota(0u32);
						let t164: R<8> = R(core::array::from_fn(|r| vmulq_u32(t163[r], vdupq_n_u32(56))));
						let t165: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t163[r], vdupq_n_u32(56))));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64((x11.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						t160 = bsl_w(t161, t168, t160);
					}
					{
						let t169 = iota(0u32);
						let t170: R<8> = R(core::array::from_fn(|r| vmulq_u32(t169[r], vdupq_n_u32(56))));
						let t171: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t169[r], vdupq_n_u32(56))));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = splat64((x11.as_mut_ptr() as *const u8) as usize as u64) + t172;
						let t174 = cat_w(lo(t173), hi(t173));
						t160 = bsl_w(t162, t174, t160);
					}
					x4_0 = lda_u32(t160, live);
					let t175 = t160 + splat64(4u64);
					x4_4 = lda_u32(t175, live);
					let t176 = t160 + splat64(8u64);
					x4_8 = lda_u32(t176, live);
					let t177 = t160 + splat64(12u64);
					x4_12 = lda_u32(t177, live);
					let t178 = t160 + splat64(16u64);
					x4_16 = lda_u32(t178, live);
					let t179 = t160 + splat64(20u64);
					x4_20 = lda_u32(t179, live);
					let mut t180 = [[0u8; 32]; 32];
					let t181 = words8(x4_0);
					let t182 = words8(x4_4);
					let t183 = words8(x4_8);
					let t184 = words8(x4_12);
					let t185 = words8(x4_16);
					let t186 = words8(x4_20);
					let t187 = words8(x4_24);
					let t188 = words8(x4_25);
					let t189 = words8(x4_28);
					for j in 0..32 { (t180[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t181[j]); (t180[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t182[j]); (t180[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t183[j]); (t180[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t184[j]); (t180[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t185[j]); (t180[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t186[j]); (t180[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t187[j] != 0); (t180[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t188[j] != 0); (t180[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t180[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
					let t190 = words8(live);
					for j in 0..32 { if t190[j] != 0 { res[j] = (((t180.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `rel_create`.
pub(super) unsafe fn ib1ec464f49873547(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: R<8>, x5: R<8>, x6: R<8>) -> R<8> {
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
	x8 = i2eae0f7f2024913d(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = t10 & live;
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = x8 + t12;
			let t14: R<8> = lo(t13);
			let t15 = x0 + cat_w(t14, Z8);
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z8;
		let t18 = x8 + t17;
		let t19: R<8> = lo(t18);
		let t20 = x0 + cat_w(t19, Z8);
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = x8 + t21;
		let t23: R<8> = lo(t22);
		let t24 = x0 + cat_w(t23, Z8);
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z8;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<8> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<8> = lo(x8);
		let t31 = x0 + cat_w(t30, Z8);
		let t32 = t31 + splat64(16u64);
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z8;
		let t35 = live & t33;
		let t36 = live & !t33;
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = x8 + t37;
		let t39: R<8> = lo(t38);
		let t40 = x0 + cat_w(t39, Z8);
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44 = i956762284a1247a8(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: R<8> = R(core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(24))));
		let t47: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(24))));
		let t48 = cat_w(lo(t46), lo(t47));
		let t49 = splat64(x3b as usize as u64) + t48;
		let t50 = cat_w(lo(t49), hi(t49));
		i31f7ecf9f658f00d(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = x8 + t51;
		let t53 = x8 + t4;
		let t54 = x4 * t2;
		let t55 = t53 + t54;
		i02e087f98f40882c(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `cache_open_open_items_inner`.
pub(super) unsafe fn ib2164f3daac9365e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i49beebd03a201b1d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_fences_items_n`.
pub(super) unsafe fn ib22ed4803fc78e2b(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x6_96, mut x6_120] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i55fcc1d4b616d76b(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = Z8;
	let t9 = live & x6_120;
	let t10 = live & !x6_120;
	{
		let t11 = Z8;
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_96, t8);
	}
	res = t8;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn ib25d7ffc2e59c4c2(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>) -> R<8> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: R<8> = lo(x2);
	let t7 = t5 + cat_w(t6, Z8);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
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
			let t27: R<8> = lo(x4);
			let t28 = t26 + cat_w(t27, Z8);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 56);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z8;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 56);
		let t47 = i6338a85874ec2438(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = t42 & t49;
		{
			res = bsl_r(t50, t48, res);
			live = live & !t50;
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 56);
		x6 = icf91308ea8f8bc07(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = live & t54;
		{
			res = bsl_r(t55, t53, res);
			live = live & !t55;
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = t57 & t59;
			let t61 = splat(1u32);
			let t62 = x5 + t61;
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 56);
			let t65 = clt_r(t62, t64);
			let t66 = t60 & t65;
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 56);
			let t69: R<8> = lo(x5);
			let t70 = t68 + cat_w(t69, Z8);
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = t66 & t73;
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 56);
			let t77 = x5 + t61;
			let t78: R<8> = lo(t77);
			let t79 = t76 + cat_w(t78, Z8);
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = t74 & t82;
			let t84 = live & t83;
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 56);
				let t87 = splat(2u32);
				let t88 = x5 + t87;
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 56);
				x7 = i6338a85874ec2438(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = Z8;
				let t93 = t84 & t91;
				let t94 = t84 & !t91;
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 56);
					let t97 = x5 + t87;
					let t98: R<8>;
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
							let t108 = icf91308ea8f8bc07(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = icf91308ea8f8bc07(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = t109 & t111;
				let t113 = t84 & t112;
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
					let t114 = x6 - t56;
					let t115: R<8> = R(core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t116 = splat(65536u32);
					let t117 = t116 + t115;
					let t118 = x8 - t58;
					let t119 = t117 + t118;
					res = bsl_r(t113, t119, res);
					live = live & !t113;
				}
			}
			if any(&live) {
				let t120 = i013be842b569b9f4(l, lid0, live, x6);
				let mut t121 = Z8;
				let t122 = live & t120;
				let t123 = live & !t120;
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ib2cc596476c05895(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i620bef5450aaa834(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z8;
	res = cne_r(t2, t3);
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn ib4bdd4627174fc5d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<16> {
	let [mut x3, mut x4] = [Z8; 2];
	let mut live = k;
	let mut res = Z16;
	x3 = i4d19d0b713370abe(l, lid0, live, x0, x1, 3u32);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i9d629a2c63ae4274(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = icd6e635f34d0715f(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i3da65023e93e3119(l, lid0, live, x3);
	res = t4 & t5;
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

/// `kill_less`.
pub(super) unsafe fn ib6e45fe6506ea5c8(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<8> = lo(t7);
	let t9 = t2 + cat_w(t8, Z8);
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14 = t5 * x2;
	let t15 = t13 + t14;
	let t16: R<8> = lo(t15);
	let t17 = t11 + cat_w(t16, Z8);
	x4 = lda_u32(t17, live);
	let t18 = cne_r(x3, x4);
	let t19 = live & t18;
	{
		let t20 = clt_r(x3, x4);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25 = t5 * x1;
		let t26 = t24 + t25;
		let t27: R<8> = lo(t26);
		let t28 = t22 + cat_w(t27, Z8);
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33 = t5 * x2;
		let t34 = t32 + t33;
		let t35: R<8> = lo(t34);
		let t36 = t30 + cat_w(t35, Z8);
		x6 = lda_u32(t36, live);
		let t37 = cne_r(x5, x6);
		let t38 = live & t37;
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		if any(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = live & !live;
		}
	}
	res
}

