//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `cache_hash`.
pub(super) unsafe fn i8e82bd6ab4307d1b(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>, x2: &mut [R<8>; 4]) -> R<8> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t4: R<8> = lo((*x2)[t3]);
		let t5 = shl64(cat_w(t4, Z8), (16u32.wrapping_mul(x4) as u64) as u32);
		let t6 = x3 | t5;
		x3 = bsl_w(t0, t6, x3);
		let t7 = t0 & live;
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t9: R<8> = lo(x1);
	let t10 = shl64(cat_w(t9, Z8), 40u64 as u32);
	let t11: R<8> = lo(x0);
	let t12 = cat_w(t11, Z8) ^ t10;
	x5 = t12 * splat64(11400714819323198485u64);
	let t13 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t13;
	let t14 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t14;
	let t15 = shr64(x5, 32u64 as u32);
	res = lo(t15);
	return res;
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

/// `text_unicode`.
pub(super) unsafe fn i90378d80124b05bb(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: &mut R<8>) -> R<8> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t1 & t5;
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x2 + t8;
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words8(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words8(x4);
					t16[j] = x4_j as u32;
					x4 = regs8(t16);
				}
				break;
			}
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21 = cne_r(t19, t20);
			let t22 = t17 & t21;
			t10 = t10 & t22;
			if !any(&t10) { break; }
			let t23 = t10 & live;
			let t24 = x4;
			x4 = x4 - t23;
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = Z8;
		let t27 = t7 & t25;
		let t28 = t7 & !t25;
		{
			let t29 = x4 + t8;
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = live & !t6;
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31 = splat64(a1 as usize as u64);
		let t32 = i6338a85874ec2438(l, lid0, t30, t31, x2, t0, 4u32);
		x5 = bsl_r(t30, t32, x5);
		x4 = bsl_r(t30, t32, x4);
		let t33 = splat(4294967295u32);
		let t34 = ceq_r(x4, t33);
		let t35 = t30 & t34;
		{
			res = bsl_r(t35, t33, res);
			live = live & !t35;
		}
	}
	if any(&live) {
		let t36 = splat64(a1 as usize as u64);
		x6 = icf91308ea8f8bc07(l, lid0, live, t36, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t37 = splat(4294967295u32);
		let t38 = ceq_r(x6, t37);
		let t39 = live & t38;
		{
			res = bsl_r(t39, t37, res);
			live = live & !t39;
		}
		if any(&live) {
			let t40 = splat(55296u32);
			let t41 = cge_r(x6, t40);
			let t42 = splat(56320u32);
			let t43 = clt_r(x6, t42);
			let t44 = t41 & t43;
			let t45 = splat(1u32);
			let t46 = x5 + t45;
			let t47 = clt_r(t46, t0);
			let t48 = t44 & t47;
			let t49 = ix_on(live, x5);
			let t50 = ld_u8(a1 as *const u8, t49, 1);
			let t51 = splat(92i32 as u32);
			let t52 = ceq_r(t50, t51);
			let t53 = t48 & t52;
			let t54 = x5 + t45;
			let t55 = ix_on(live, t54);
			let t56 = ld_u8(a1 as *const u8, t55, 1);
			let t57 = splat(117i32 as u32);
			let t58 = ceq_r(t56, t57);
			let t59 = t53 & t58;
			let t60 = live & t59;
			if any(&t60) {
				let t61 = splat(2u32);
				let t62 = x5 + t61;
				x7 = i6338a85874ec2438(l, lid0, t60, t36, t62, t0, 4u32);
				let t63 = ceq_r(x7, t37);
				let mut t64 = Z8;
				let t65 = t60 & t63;
				let t66 = t60 & !t63;
				{
					t64 = bsl_r(t65, t37, t64);
				}
				if any(&t66) {
					let t67 = x5 + t61;
					let t68: R<8>;
					let t69 = bits(&t66);
					if t69.count_ones() <= 2 {
						let t70 = words8(t67);
						let t71 = words8(x7);
						let mut t72 = [0u32; 32];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = splat(t70[j]);
							let t75 = splat(t71[j]);
							let t76 = icf91308ea8f8bc07(l, lid0, splat(u32::MAX), t36, t74, t75);
							t72[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t68 = regs8(t72);
					} else {
						t68 = icf91308ea8f8bc07(l, lid0, t66, t36, t67, x7);
					}
					t64 = bsl_r(t66, t68, t64);
				}
				x8 = t64;
				let t77 = cge_r(x8, t42);
				let t78 = splat(57344u32);
				let t79 = clt_r(x8, t78);
				let t80 = t77 & t79;
				let t81 = t60 & t80;
				if any(&t81) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t81, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
					let t82 = x6 - t40;
					let t83: R<8> = R(core::array::from_fn(|r| vshlq_u32(t82[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t84 = splat(65536u32);
					let t85 = t84 + t83;
					let t86 = x8 - t42;
					let t87 = t85 + t86;
					res = bsl_r(t81, t87, res);
					live = live & !t81;
				}
			}
			if any(&live) {
				let t88 = i013be842b569b9f4(l, lid0, live, x6);
				let mut t89 = Z8;
				let t90 = live & t88;
				let t91 = live & !t88;
				{
					t89 = bsl_r(t90, x6, t89);
				}
				{
					t89 = bsl_r(t91, t37, t89);
				}
				res = bsl_r(live, t89, res);
				live = live & !live;
			}
		}
	}
	res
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

/// `rr_counted`.
pub(super) unsafe fn i90ac1a6ee9ffe6d1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = ib2cc596476c05895(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<8> = t1;
	if any(&t2) {
		let t4 = ia06d7e7037d79df0(l, lid0, t2, x0, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i912705c792128080(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z8; 2];
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
		x3 = lda_u64(t3, t0);
		x4 = splat(x2);
		let mut t4 = t0;
		loop {
			let t5 = Z8;
			let t6 = cgt_r(x4, t5);
			let t7 = splat(1u32);
			let t8 = x4 - t7;
			let t9 = splat(8u32);
			let t10 = t9 * t8;
			let t11 = splat(336u32);
			let t12 = t11 + t10;
			let t13: R<8> = lo(t12);
			let t14 = x0 + cat_w(t13, Z8);
			let t15 = lda_u64(t14, t4);
			let t16 = lt64s(x3, t15);
			let t17 = t6 & t16;
			t4 = t4 & t17;
			if !any(&t4) { break; }
			let t18 = x4 - t7;
			let t19 = t9 * t18;
			let t20 = t11 + t19;
			let t21: R<8> = lo(t20);
			let t22 = x0 + cat_w(t21, Z8);
			let t23 = lda_u64(t22, t4);
			let t24 = t9 * x4;
			let t25 = t11 + t24;
			let t26: R<8> = lo(t25);
			let t27 = x0 + cat_w(t26, Z8);
			sta_u64(t27, t4, t23);
			let t28 = t4 & live;
			let t29 = x4;
			x4 = x4 + t28;
		}
		let t30 = splat(8u32);
		let t31 = t30 * x4;
		let t32 = splat(336u32);
		let t33 = t32 + t31;
		let t34: R<8> = lo(t33);
		let t35 = x0 + cat_w(t34, Z8);
		sta_u64(t35, t0, x3);
		let t36 = t0 & live;
		let t37 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t38 = Z8;
	x5 = t38;
	x6 = 0u32;
	let mut t39 = live;
	loop {
		let t40 = splat(x6);
		let t41 = clt_r(t40, x1);
		t39 = t39 & t41;
		if !any(&t39) { break; }
		let t42 = ceq_r(x5, t38);
		let t43 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
		let t44 = lda_u64(t43, t39);
		let t45 = splat(1u32);
		let t46 = x5 - t45;
		let t47 = splat(8u32);
		let t48 = t47 * t46;
		let t49 = splat(336u32);
		let t50 = t49 + t48;
		let t51: R<8> = lo(t50);
		let t52 = x0 + cat_w(t51, Z8);
		let t53 = lda_u64(t52, t39);
		let t54 = ne64(t44, t53);
		let t55 = t42 | t54;
		let t56 = t39 & t55;
		{
			let t57 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
			let t58 = lda_u64(t57, t56);
			let t59 = x5;
			x5 = x5 - t56;
			let t60 = t47 * t59;
			let t61 = t49 + t60;
			let t62: R<8> = lo(t61);
			let t63 = x0 + cat_w(t62, Z8);
			sta_u64(t63, t56, t58);
		}
		let t64 = t39 & live;
		let t65 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t66 = splat(8u32);
	let t67 = t66 * x5;
	let t68 = splat(16u32);
	let t69 = t68 + t67;
	let t70 = x0 + splat64(320u64);
	let t71 = cat_w(lo(t69), Z8);
	sta_u64(t70, live, t71);
	let t72 = x0 + splat64(328u64);
	let t73 = cat_w(lo(x5), Z8);
	sta_u64(t72, live, t73);
	res = x5;
	return res;
}

/// `order_rank_items_n`.
pub(super) unsafe fn i91d7fe8d89b5bfd3(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x6_92, mut x6_120] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i55fcc1d4b616d76b(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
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
		t8 = bsl_r(t10, x6_92, t8);
	}
	res = t8;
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

/// `drop_part`.
pub(super) unsafe fn i937ad5cae9c41ade(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: u32, x2: R<16>, x3: R<16>, x4: R<8>, x5: i32) -> R<8> {
	let mut x6: [R<8>; 65] = [Z8; 65];
	let mut x7: [R<8>; 65] = [Z8; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z8; 5];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x8 = Z8;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = iaaf47c46b11719f8(l, lid0, live, x0b.wrapping_add((x9 as u64).wrapping_mul(64u64) as usize), x0i, x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let mut t9 = Z8;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = t7 & t13;
			let mut t15: R<8> = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = t14 & !t16;
				let mut t18: R<8> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20 = iota(x0i);
					let t21: R<8> = R(core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160))));
					let t22: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160))));
					let t23 = cat_w(lo(t21), lo(t22));
					let t24 = splat64(x0b as usize as u64) + t23;
					let t25 = cat_w(lo(t24), hi(t24));
					let t26: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
					let t27: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
					let t28 = cat_w(t26, t27);
					let t29 = t25 + t28;
					let t30: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t31: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t32 = cat_w(t30, t31);
					let t33: [u32; 32] = words8(t17);
					let t34: [u32; 32] = core::array::from_fn(|j| if t33[j] != 0 { let e = words8(lo(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs8(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t34[j] as usize * 32 + j)));
					let t36 = i515778fde1ddc2b1(l, lid0, t17, x0b.wrapping_add((x12 as u64).wrapping_mul(64u64) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = t7 & t15;
			{
				let t38 = splat(x12);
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
		let t42: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r])));
		if any(&t42) {
			let t43: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t44: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t45 = cat_w(t43, t44);
			let t46: [u32; 32] = words8(t42);
			let t47: [u32; 32] = core::array::from_fn(|j| if t46[j] != 0 { let e = words8(lo(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs8(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t47[j] as usize * 32 + j)));
			let t49 = t48;
			let t50 = splat(1u32);
			let t51 = t48 + t50;
			let t52: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t53: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t54 = cat_w(t52, t53);
			let t55: [u32; 32] = words8(t42);
			let t56: [u32; 32] = core::array::from_fn(|j| if t55[j] != 0 { let e = words8(lo(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 32] = words8(t42);
			let t58 = words8(t51);
			for j in 0..32 { if t57[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t56[j] as usize * 32 + h * 32 + j) = t58[h * 32 + j]; } } }
			x13 = t49;
			let t59 = i075cc1cd81740955(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = t42 & t59;
			if any(&t60) {
				t9 = t9 | t60;
			}
			let t61: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r])));
			if any(&t61) {
				let t62 = ne64(x3, splat64(0u64));
				let t63 = t62 & t61;
				if any(&t63) {
					x14 = 0u32;
					let mut t64 = t61;
					loop {
						let t65 = iota(x0i);
						let t66: R<8> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160))));
						let t67: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160))));
						let t68 = cat_w(lo(t66), lo(t67));
						let t69 = splat64(x0b as usize as u64) + t68;
						let t70 = cat_w(lo(t69), hi(t69));
						let t71: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t72: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t73 = cat_w(t71, t72);
						let t74 = t70 + t73;
						let t75 = t74 + splat64(44u64);
						let t76 = lda_u32(t75, t64);
						let t77 = splat(x14);
						let t78 = clt_r(t77, t76);
						t64 = t64 & t78;
						if !any(&t64) { break; }
						let t79 = x4 + x8;
						let t80: R<8> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160))));
						let t81: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160))));
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = splat64(x0b as usize as u64) + t82;
						let t84 = cat_w(lo(t83), hi(t83));
						let t85: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r])));
						let t86: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r])));
						let t87 = cat_w(t85, t86);
						let t88 = t84 + t87;
						let t89 = splat(x14);
						let t90 = i6f87f41d98fb1ad6(l, lid0, t64, t88, x13, t89);
						i06021d0416643402(l, lid0, t64, x3, t79, x14, t90);
						let t91 = t64 & live;
						let t92 = x14;
						x14 = x14.wrapping_add(1u32);
					}
					let t93 = x4 + x8;
					let t94 = splat(x5 as u32);
					i60a6117cd69cc18e(l, lid0, t61, x3, t93, t94);
				}
				let t95 = x8;
				x8 = x8 - t61;
			}
		}
		let t96 = t7 & live;
		t7 = t7 & live;
	}
	res
}

/// `state_live`.
pub(super) unsafe fn i93dc9b9e9d6f96a3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z8; 2];
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i288d9609b903dff8(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = i3ab814a9fa019e6a(l, lid0, live, x0, x3);
		x4 = ie77ecfcd3221b227(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any(&t5) { break; }
			let t7 = i3ab814a9fa019e6a(l, lid0, t5, x0, x5);
			let t8 = i87e4067ee85f88ea(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `text_next`.
pub(super) unsafe fn i947ec0273188337e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>, x2: &mut R<8>) -> R<8> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z8;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t11: R<8> = lo(t8);
		let t12 = t7 + cat_w(t11, Z8);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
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
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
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
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = i55193ebbd98c819e(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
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
						let t91 = ib25d7ffc2e59c4c2(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `stats_of`.
pub(super) unsafe fn i95f354e845394004(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 36]; 32] {
	let mut x2 = [[0u8; 36]; 32];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 32] = [[0u8; 36]; 32];
	if !any(&live) { return res; }
	let t0 = i634b67ef59769b9f(l, lid0, live, x0);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t2[j] as usize * 36));
	let t3 = ia7b2768d9569428b(l, lid0, live, x0);
	let t4 = words8(t1);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t4[j] as usize * 36));
	let t5 = i8c5794eed8137f93(l, lid0, live, x0);
	let t6 = words8(t1);
	stj_u32(live, t5, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = words8(t1);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t7[j] as usize * 36));
	let t8 = splat(6u32);
	let t9 = words8(t1);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat(2u32);
	let t11 = words8(t1);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 36));
	x3 = 0u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t12 = ix_on(live, t1);
		let t13 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t12, 36);
		let t14 = i9dc62015e99a40eb(l, lid0, live, x0, t13);
		let t15 = splat(1024u32);
		let t16 = t14 + t15;
		let t17 = splat(1u32);
		let t18 = t16 - t17;
		let t19: R<8> = R(core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-10))));
		let t20 = words8(t1);
		stj_u32(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t20[j] as usize * 36));
		let t21 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `phase_dscan`.
pub(super) unsafe fn i96253a7312e72422(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z8;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z16; 4];
	let mut live = splat(u32::MAX);
	let t0 = i52a33c8f4bf24118(l, lid0, splat(u32::MAX), x0b, x0i);
	let t1 = splat(64u32);
	let t2 = t0 + t1;
	let t3 = splat(1u32);
	let t4 = t2 - t3;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6))));
	let t5 = splat64(0u64);
	x6 = t5;
	x7 = 0u32;
	loop {
		let t6 = splat(x7);
		let t7 = clt_r(t6, x5);
		if !any(&t7) { break; }
		x8 = x2.wrapping_add(x7);
		let t8 = iota(x8);
		let t9 = clt_r(t8, x5);
		let mut t10 = Z16;
		let t11 = !t9;
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 40);
			let t17: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t18 = t16 + t17;
			let t19: R<8> = lo(t18);
			let t20 = t14 + cat_w(t19, Z8);
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = i3fc411b50277180c(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		x10_0 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_8 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		let t24 = clt_r(t8, x5);
		if any(&t24) {
			let t25 = x6 + x10_0;
			let t26 = iota(x1i);
			let t27 = ix_on(t24, t26);
			let t28 = ld_u64(x1b as *const u8, t27, 40);
			let t29 = ix_on(t24, t26);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 40);
			let t31: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t32 = t30 + t31;
			let t33: R<8> = lo(t32);
			let t34 = t28 + cat_w(t33, Z8);
			sta_u64(t34, t24, t25);
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		let t35 = iota(x2);
		let t36 = Z8;
		let t37 = cne_r(t35, t36);
		let t38 = live & t37;
		{
			live = live & !t38;
		}
		if any(&live) {
			let t39 = iota(x1i);
			let t40 = ix_on(live, t39);
			let t41 = ld_u64(x1b as *const u8, t40, 40);
			let t42 = ix_on(live, t39);
			let t43 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = t44 * x5;
			let t46 = t43 + t45;
			let t47: R<8> = lo(t46);
			let t48 = t41 + cat_w(t47, Z8);
			sta_u64(t48, live, x6);
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = t51 + splat64(40u64);
			sta_u64(t52, live, x6);
		}
	}
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn i974fc422fa7e0320(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn i976b63add6036253(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>, x2: &mut R<16>, x3: &mut R<8>) -> R<8> {
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = i3c514a24a5552fbd(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = live & !t3;
			t3 = t3 & live;
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = t3 & t5;
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = i2ad8ce84b6a27182(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<16>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<16>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `square_map_items_inner`.
pub(super) unsafe fn i99e0d4da7c161753(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i8b7c5e92f5398ab1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `consolidate_stats_items_n`.
pub(super) unsafe fn i9b066c806f799f32(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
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
		let t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = i95f354e845394004(l, lid0, t14, x8, t16);
		let t18: R<8>;
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t23 = iea4e7107905ef956(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i315b21c8ed3259c4(l, lid0, t14, t17.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `phase_kill`.
pub(super) unsafe fn i9b4960f545ac5fef(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>) {
	let [mut x3, mut x4, mut x5] = [Z8; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x2;
	let t7 = t4 + t6;
	let t8: R<8> = lo(t7);
	let t9 = t2 + cat_w(t8, Z8);
	x3 = lda_u32(t9, live);
	let t10 = iota(x0i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t11, 40);
	x4 = i230a6142e2dc6b5d(l, lid0, live, x0b, x0i, t12, x3);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x1b as *const u8, t13, 64);
	let t15 = ix_on(live, t0);
	let t16 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t15, 64);
	let t17 = t5 * x2;
	let t18 = t16 + t17;
	let t19: R<8> = lo(t18);
	let t20 = t14 + cat_w(t19, Z8);
	let t21 = lda_u32(t20, live);
	let t22 = splat(1u32);
	x5 = cne_r(t21, t22);
	let t23 = splat(4294967295u32);
	let t24 = ceq_r(x4, t23);
	let t25 = x5 & t24;
	let t26 = live & t25;
	if any(&t26) {
		i693e3b88f5681bfc(l, lid0, t26, x1b, x1i, 2u32);
	}
	let t27 = !x5;
	let t28 = cne_r(x4, t23);
	let t29 = t27 & t28;
	let t30 = live & t29;
	if any(&t30) {
		i693e3b88f5681bfc(l, lid0, t30, x1b, x1i, 3u32);
	}
	let mut t31 = Z8;
	let t32 = live & x5;
	let t33 = live & !x5;
	{
		t31 = bsl_r(t32, x4, t31);
	}
	{
		t31 = bsl_r(t33, t23, t31);
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x1b as *const u8, t34, 64);
	let t36 = ix_on(live, t0);
	let t37 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t36, 64);
	let t38 = t5 * x2;
	let t39 = t37 + t38;
	let t40: R<8> = lo(t39);
	let t41 = t35 + cat_w(t40, Z8);
	sta_u32(t41, live, t31);
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i9bc1a1cde8e49dc5(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z8);
	res = ia0685ad6c9e69f66(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `cache_index_room`.
pub(super) unsafe fn i9bdc1edb2a5f7dd7(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut x1 = Z8;
	let mut live = k;
	let mut res = Z8;
	let t0 = iffcfced099be1765(l, lid0, live, x0);
	let t1 = splat(2u32);
	x1 = t1 * t0;
	let t2 = iab384722e5c0d392(l, lid0, live, x0);
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(16u32);
		let t7 = cgt_r(x1, t6);
		let mut t8 = Z8;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x1, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = splat(4u32);
		let t12 = t11 * t8;
		let t13 = splat(32u32);
		let t14 = t13 + t12;
		t3 = bsl_r(t4, t14, t3);
	}
	{
		let t15 = Z8;
		t3 = bsl_r(t5, t15, t3);
	}
	res = t3;
	return res;
}

/// `named_row`.
pub(super) unsafe fn i9be33b13c39a65b2(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: R<8>, x3b: *const u8, x3i: u32) -> R<8> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [[0u8; 12]; 32];
	let mut x7: [R<16>; 4] = [Z16; 4];
	let mut x9: [R<8>; 6] = [Z8; 6];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
	let t1 = splat(a0);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 12));
	let t4 = splat(a1);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 12));
	let t6 = splat(a2);
	let t7 = words8(t2);
	stj_u32(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 12));
	x5 = Z8;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t8 = ix_on(live, t2);
			let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 12);
			let t10 = splat(x8);
			let t11 = t9 + t10;
			let t12 = splat64(arg0 as usize as u64);
			let t13 = splat(a3 as u32);
			let t14 = i82fa59c1fe1c74d2(l, lid0, live, t12, t13, x2, t11);
			let t15 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t15] = bsl_w(live, t14, x7[t15]);
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = a4 as u32;
		let t18 = i0efc027966246722(l, lid0, live, arg0, t17, &mut x7, &mut x9);
		let t19 = live & t18;
		{
			let t20 = splat(1u32.wrapping_shl(x6 as u32));
			let t21 = x5 | t20;
			x5 = bsl_r(t19, t21, x5);
			let t22 = iota(x3i);
			let t23 = words8(t22);
			stj_u32(t19, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t23[j] as usize * 12));
		}
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `k0_item`.
pub(super) unsafe fn i9bf86d3ee66ab536(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<8>, x4: &mut [R<16>; 25], x5: &mut R<8>) -> R<8> {
	let mut x9 = Z8;
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i6faf95624718c2a6(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	let t7 = i2e6e3deea1f06701(l, lid0, live, x9);
	let t8 = i59e26fd0a64bf471(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = t9 * t8;
	let t11 = t7 + t10;
	let t12 = splat(2u32);
	let t13 = t12 * x3;
	let t14 = Z8;
	let t15 = t13 + t14;
	let t16 = splat(4u32);
	let t17 = t16 * t15;
	let t18 = t11 + t17;
	let t19: R<8> = lo(t18);
	let t20 = x6 + cat_w(t19, Z8);
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	let t22 = i2bdd7fc62ab67cc4(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	let t23 = iota(0u32);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t24, 168);
	(*x4)[0] = bsl_w(live, t25, (*x4)[0]);
	let t26 = ix_on(live, t23);
	let t27 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t26, 168);
	(*x4)[1] = bsl_w(live, t27, (*x4)[1]);
	let t28 = ix_on(live, t23);
	let t29 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 168);
	(*x4)[2] = bsl_w(live, t29, (*x4)[2]);
	let t30 = ix_on(live, t23);
	let t31 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(24) as *const u8, t30, 168);
	(*x4)[3] = bsl_w(live, t31, (*x4)[3]);
	let t32 = ix_on(live, t23);
	let t33 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(32) as *const u8, t32, 168);
	(*x4)[4] = bsl_w(live, t33, (*x4)[4]);
	let t34 = ix_on(live, t23);
	let t35 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(40) as *const u8, t34, 168);
	(*x4)[5] = bsl_w(live, t35, (*x4)[5]);
	let t36 = ix_on(live, t23);
	let t37 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(48) as *const u8, t36, 168);
	(*x4)[6] = bsl_w(live, t37, (*x4)[6]);
	let t38 = ix_on(live, t23);
	let t39 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(56) as *const u8, t38, 168);
	(*x4)[7] = bsl_w(live, t39, (*x4)[7]);
	let t40 = ix_on(live, t23);
	let t41 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(64) as *const u8, t40, 168);
	(*x4)[8] = bsl_w(live, t41, (*x4)[8]);
	let t42 = ix_on(live, t23);
	let t43 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(72) as *const u8, t42, 168);
	(*x4)[9] = bsl_w(live, t43, (*x4)[9]);
	let t44 = ix_on(live, t23);
	let t45 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(80) as *const u8, t44, 168);
	(*x4)[10] = bsl_w(live, t45, (*x4)[10]);
	let t46 = ix_on(live, t23);
	let t47 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(88) as *const u8, t46, 168);
	(*x4)[11] = bsl_w(live, t47, (*x4)[11]);
	let t48 = ix_on(live, t23);
	let t49 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(96) as *const u8, t48, 168);
	(*x4)[12] = bsl_w(live, t49, (*x4)[12]);
	let t50 = ix_on(live, t23);
	let t51 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(104) as *const u8, t50, 168);
	(*x4)[13] = bsl_w(live, t51, (*x4)[13]);
	let t52 = ix_on(live, t23);
	let t53 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(112) as *const u8, t52, 168);
	(*x4)[14] = bsl_w(live, t53, (*x4)[14]);
	let t54 = ix_on(live, t23);
	let t55 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(120) as *const u8, t54, 168);
	(*x4)[15] = bsl_w(live, t55, (*x4)[15]);
	let t56 = ix_on(live, t23);
	let t57 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(128) as *const u8, t56, 168);
	(*x4)[16] = bsl_w(live, t57, (*x4)[16]);
	let t58 = ix_on(live, t23);
	let t59 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(136) as *const u8, t58, 168);
	(*x4)[17] = bsl_w(live, t59, (*x4)[17]);
	let t60 = ix_on(live, t23);
	let t61 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(144) as *const u8, t60, 168);
	(*x4)[18] = bsl_w(live, t61, (*x4)[18]);
	let t62 = ix_on(live, t23);
	let t63 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(152) as *const u8, t62, 168);
	(*x4)[19] = bsl_w(live, t63, (*x4)[19]);
	let t64 = ix_on(live, t23);
	let t65 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(160) as *const u8, t64, 168);
	(*x4)[20] = bsl_w(live, t65, (*x4)[20]);
	let t66 = i7ef0feefc5d3b337(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<8>; 1]))[0]);
	(*x4)[21] = bsl_w(live, t66, (*x4)[21]);
	let t67 = x6 + splat64(384u64);
	let t68: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t69 = ldj_u32(|j| (t68[j] as *const u8) as *const u8);
	let t70 = cat_w(lo(t69), Z8);
	(*x4)[22] = bsl_w(live, t70, (*x4)[22]);
	let t71 = x6 + splat64(388u64);
	let t72: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t73 = ldj_u32(|j| (t72[j] as *const u8) as *const u8);
	let t74 = cat_w(lo(t73), Z8);
	(*x4)[23] = bsl_w(live, t74, (*x4)[23]);
	let t75 = x6 + splat64(392u64);
	let t76: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = cat_w(lo(t77), Z8);
	(*x4)[24] = bsl_w(live, t78, (*x4)[24]);
	let t79 = i2e6e3deea1f06701(l, lid0, live, x9);
	let t80 = i59e26fd0a64bf471(l, lid0, live, x6, x9);
	let t81 = t9 * t80;
	let t82 = t79 + t81;
	let t83 = t12 * x3;
	let t84 = splat(1u32);
	let t85 = t83 + t84;
	let t86 = t16 * t85;
	let t87 = t82 + t86;
	let t88: R<8> = lo(t87);
	let t89 = x6 + cat_w(t88, Z8);
	res = lda_u32(t89, live);
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i9c107f23591d418a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>) -> R<8> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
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
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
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
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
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
		let t52 = ld_u64(x0b as *const u8, t51, 32);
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
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 32);
			let t65 = clt_r(t62, t64);
			let t66 = t60 & t65;
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 32);
			let t69: R<8> = lo(x5);
			let t70 = t68 + cat_w(t69, Z8);
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = t66 & t73;
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 32);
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
				let t86 = ld_u64(x0b as *const u8, t85, 32);
				let t87 = splat(2u32);
				let t88 = x5 + t87;
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 32);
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
					let t96 = ld_u64(x0b as *const u8, t95, 32);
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

/// `drop_parts_drop_inner`.
pub(super) unsafe fn i9c1ec2f8995186a6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [[0u8; 4160]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z8; 8];
	let [mut x16, mut x17] = [Z16; 2];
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
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x19 = ie35f9f25b562ff7b(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8, 0u32);
	x20 = ied47ec8e8577e8b9(l, lid0, splat(u32::MAX), x16);
	x21 = t0;
	x22 = x9;
	let mut t22 = live;
	loop {
		let t23 = iota(x22);
		let t24 = clt_r(t23, x20);
		t22 = t22 & t24;
		if !any(&t22) { break; }
		let t25 = ia0d700dcf43897d7(l, lid0, t22, x16, t23);
		let t26 = splat64(0u64);
		let t27 = i937ad5cae9c41ade(l, lid0, t22, x18.as_mut_ptr() as *const u8, 0u32, x19, t25, t26, t0, 0i32);
		let t28 = x21 + t27;
		x21 = bsl_r(t22, t28, x21);
		let t29 = t22 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t30 = i72356638ef934b81(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t30);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t31 = iota(x9);
		let t32 = ceq_r(t31, t0);
		let t33 = live & t32;
		{
			let t34 = i296acb2791c43ba4(l, lid0, t33, x17, x21);
			let t35 = bits(&t33);
			if t35 != 0 {
			    let j = 31 - t35.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t34)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t0;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		let t36 = splat(x25);
		let t37 = clt_r(t36, x20);
		if !any(&t37) { break; }
		x26 = x9.wrapping_add(x25);
		let t38 = iota(x26);
		let t39 = clt_r(t38, x20);
		let mut t40 = Z8;
		let t41 = !t39;
		if any(&t39) {
			let t42 = ia0d700dcf43897d7(l, lid0, t39, x16, t38);
			let t43 = splat64(0u64);
			let t44 = i937ad5cae9c41ade(l, lid0, t39, x18.as_mut_ptr() as *const u8, 0u32, x19, t42, t43, t0, 0i32);
			t40 = bsl_r(t39, t44, t40);
		}
		{
			t40 = bsl_r(t41, t0, t40);
		}
		x27 = t40;
		let t45 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t46 = iota(0u32);
		x28_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t46, 8);
		x28_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t46, 8);
		let t47 = cne_r(x27, t0);
		if any(&t47) {
			let t48 = ia0d700dcf43897d7(l, lid0, t47, x16, t38);
			let t49 = splat(x23);
			let t50 = t49 + x24;
			let t51 = t50 + x28_0;
			let t52 = i937ad5cae9c41ade(l, lid0, t47, x18.as_mut_ptr() as *const u8, 0u32, x19, t48, x17, t51, x15_8 as i32);
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `text_next`.
pub(super) unsafe fn i9c25c0474db624c7(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) -> R<8> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = addrs_w(x1, live);
	let t1 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t2 = x0 + splat64(12u64);
	let t3 = lda_u32(t2, live);
	let t4 = cge_r(t1, t3);
	let t5 = live & t4;
	{
		let t6 = Z8;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = addrs_w(x0, live);
		let t8 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
		let t9 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
		let t10 = t9;
		let t11 = splat(1u32);
		let t12 = t9 + t11;
		sta_u32(x1, live, t12);
		let t13: R<8> = lo(t10);
		let t14 = t8 + cat_w(t13, Z8);
		x3 = lda_u8(t14, live);
		let t15 = x0 + splat64(16u64);
		let t16: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add(16u64 as u64 as usize));
		let t17 = ldj_u8(|j| (t16[j] as *const u8) as *const u8);
		let t18: R<8> = R(core::array::from_fn(|r| vceqzq_u32(t17[r])));
		let t19 = splat(92u32);
		let t20 = cne_r(x3, t19);
		let t21 = t18 | t20;
		let t22 = live & t21;
		if any(&t22) {
			let t23 = splat(128u32);
			let t24 = clt_r(x3, t23);
			let mut t25 = Z8;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, t11, t25);
			}
			{
				let t28 = splat(224u32);
				let t29 = clt_r(x3, t28);
				let mut t30 = Z8;
				let t31 = t27 & t29;
				let t32 = t27 & !t29;
				{
					let t33 = splat(2u32);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					let t34 = splat(240u32);
					let t35 = clt_r(x3, t34);
					let mut t36 = Z8;
					let t37 = t32 & t35;
					let t38 = t32 & !t35;
					{
						let t39 = splat(3u32);
						t36 = bsl_r(t37, t39, t36);
					}
					{
						let t40 = splat(4u32);
						t36 = bsl_r(t38, t40, t36);
					}
					t30 = bsl_r(t32, t36, t30);
				}
				t25 = bsl_r(t27, t30, t25);
			}
			x4 = t25;
			sta_u32(x2, t22, x3);
			x5 = 1u32;
			let mut t41 = t22;
			loop {
				let t42 = splat(x5);
				let t43 = clt_r(t42, x4);
				let t44 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t45 = x0 + splat64(12u64);
				let t46: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = clt_r(t44, t47);
				let t49 = t43 & t48;
				t41 = t41 & t49;
				if !any(&t41) { break; }
				let t50 = lda_u32(x2, t41);
				let t51 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t52 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t53 = t52;
				let t54 = t52 + t11;
				sta_u32(x1, t41, t54);
				let t55: R<8> = lo(t53);
				let t56 = t51 + cat_w(t55, Z8);
				let t57 = lda_u8(t56, t41);
				let t58: R<8> = R(core::array::from_fn(|r| vshlq_u32(t57[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t59 = t50 | t58;
				sta_u32(x2, t41, t59);
				let t60 = t41 & live;
				let t61 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t22, x4, res);
			live = live & !t22;
		}
		if any(&live) {
			let t62 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
			let t63 = x0 + splat64(12u64);
			let t64: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = cge_r(t62, t65);
			let t67 = live & t66;
			if any(&t67) {
				let t68 = i193587edbf2528fb(l, lid0, t67, t19, x2);
				res = bsl_r(t67, t68, res);
				live = live & !t67;
			}
			if any(&live) {
				let t69 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t70 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t71 = t70;
				let t72 = t70 + t11;
				sta_u32(x1, live, t72);
				let t73: R<8> = lo(t71);
				let t74 = t69 + cat_w(t73, Z8);
				x6 = lda_u8(t74, live);
				let t75 = R([vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t76: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t75[r])));
				let t77: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t76[r])));
				let t78: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t77[r])));
				let t79: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t78[r])));
				let t80: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t79[r])));
				let t81: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t80[r])));
				let t82 = t81;
				't83: {
					let t84: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], Z))));
					if any(&t84) {
						let t85 = splat(34u32);
						let t86 = i193587edbf2528fb(l, lid0, t84, t85, x2);
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(1)))));
					if any(&t87) {
						let t88 = i193587edbf2528fb(l, lid0, t87, t19, x2);
						res = bsl_r(t87, t88, res);
						live = live & !t87;
					}
					let t89: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(2)))));
					if any(&t89) {
						let t90 = splat(10u32);
						let t91 = i193587edbf2528fb(l, lid0, t89, t90, x2);
						res = bsl_r(t89, t91, res);
						live = live & !t89;
					}
					let t92: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(3)))));
					if any(&t92) {
						let t93 = splat(9u32);
						let t94 = i193587edbf2528fb(l, lid0, t92, t93, x2);
						res = bsl_r(t92, t94, res);
						live = live & !t92;
					}
					let t95: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(4)))));
					if any(&t95) {
						let t96 = splat(13u32);
						let t97 = i193587edbf2528fb(l, lid0, t95, t96, x2);
						res = bsl_r(t95, t97, res);
						live = live & !t95;
					}
					let t98: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(5)))));
					if any(&t98) {
						let t99 = i41329ebe822d8b39(l, lid0, t98, x0, x1);
						x7 = bsl_r(t98, t99, x7);
						let t100 = splat(4294967295u32);
						let t101 = ceq_r(x7, t100);
						let mut t102 = Z8;
						let t103 = t98 & t101;
						let t104 = t98 & !t101;
						{
							t102 = bsl_r(t103, t100, t102);
						}
						if any(&t104) {
							let t105: R<8>;
							let t106 = bits(&t104);
							if t106.count_ones() <= 2 {
								let t107 = words8(x7);
								let t108 = words16(x2);
								let mut t109 = [0u32; 32];
								let mut t110 = t106;
								while t110 != 0 {
									let j = t110.trailing_zeros() as usize;
									t110 &= t110 - 1;
									let t111 = splat(t107[j]);
									let t112 = i454580e6b8e2ed64(l, lid0, splat(u32::MAX), t111, ((t108[32 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8);
									t109[j] = vgetq_lane_u32::<0>(t112[0]);
								}
								t105 = regs8(t109);
							} else {
								t105 = i193587edbf2528fb(l, lid0, t104, x7, x2);
							}
							t102 = bsl_r(t104, t105, t102);
						}
						res = bsl_r(t98, t102, res);
						live = live & !t98;
					}
					let t113: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(6)))));
					if any(&t113) {
						let t114 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
						let t115 = t114;
						let t116 = t114 - t11;
						sta_u32(x1, t113, t116);
						let t117 = i193587edbf2528fb(l, lid0, t113, t19, x2);
						res = bsl_r(t113, t117, res);
						live = live & !t113;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i9ca70abf4755cbd7(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32, x3: R<8>) -> R<16> {
	let [mut x4, mut x5] = [Z8; 2];
	let [mut x6, mut x7] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	x4 = i4d19d0b713370abe(l, lid0, live, x0, x1, x2);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = i9d629a2c63ae4274(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = i3da65023e93e3119(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = icd6e635f34d0715f(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z16;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<16>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words16(x0);
			let t12 = words16(x1);
			let t13 = words8(x3);
			let mut t14 = [0u32; 64];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8) as usize as u64);
				let t17 = splat64((((t12[32 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8) as usize as u64);
				let t18 = splat(t13[j]);
				let t19 = i8da356a93efcaff9(l, lid0, splat(u32::MAX), t16, t17, x2.wrapping_add(1u32), t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t19[8]);
			}
			t9 = regs16(t14);
		} else {
			t9 = i8da356a93efcaff9(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn i9d60faab43c23f8d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64, x2: R<8>, x3: R<8>, x4: u64) -> R<16> {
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
	let t6 = live & t5;
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		let mut t7 = t6;
		let mut t8 = Z8;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r])));
			if !any(&t7) { break; }
			let mut t10 = Z8;
			let t11 = x10 + splat64(8u64);
			let t12 = x0 + t11;
			x17 = lda_u32(t12, t7);
			let t13 = x10 + splat64(144u64);
			let t14 = x0 + t13;
			x13 = lda_u64(t14, t7);
			let t15 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r])));
			let t16 = ne64(x13, splat64(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r])));
			let t17 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(255))));
			let t18 = cne_r(x20, t4);
			let t19 = t7 & t18;
			if any(&t19) {
				let t20 = x10 + splat64(4u64);
				let t21 = x0 + t20;
				x21 = lda_u32(t21, t19);
				let t22 = splat(64u32);
				x22 = x21 & t22;
				let t23 = cne_r(x22, t0);
				let mut t24 = Z16;
				let t25 = t19 & t23;
				let t26 = t19 & !t23;
				{
					let t27 = splat64(x8);
					t24 = bsl_w(t25, t27, t24);
				}
				{
					t24 = bsl_w(t26, x10, t24);
				}
				x23 = t24;
				x24 = x23 + x13;
				let t28 = x10 + splat64(152u64);
				let t29 = x0 + t28;
				x25 = lda_u64(t29, t19);
				let t30 = x10 + splat64(160u64);
				let t31 = x0 + t30;
				x26 = lda_u32(t31, t19);
				let t32 = ne64(x25, splat64(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
				let t33 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t33[r])));
				let t34 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t34[r], vdupq_n_u32(255))));
				x30 = x10 + x25;
				let t35 = cne_r(x29, t4);
				let mut t36 = Z16;
				let t37 = t19 & t35;
				let t38 = t19 & !t35;
				{
					t36 = bsl_w(t37, x30, t36);
				}
				{
					t36 = bsl_w(t38, x24, t36);
				}
				x31 = t36;
				x32 = x31;
				x10 = bsl_w(t19, x32, x10);
				t10 = t10 | t19;
			}
			let t39 = t7 & !t18;
			if any(&t39) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_w(t39, x33, x11);
				x12 = bsl_r(t39, x34, x12);
				t8 = t8 | t39;
			}
		}
		x35 = x6 - x12;
		x36 = x11 + splat64(40u64);
		x37 = ia0685ad6c9e69f66(l, lid0, t6, x0, x36, x35, x7);
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t40 = live & !t5;
	if any(&t40) {
		let t41 = x0 + splat64(x5.wrapping_add(8u64));
		x39 = lda_u32(t41, t40);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u64);
		let t42 = splat64(x41);
		x42 = ia0685ad6c9e69f66(l, lid0, t40, x0, t42, x40, x7);
		x43 = x42;
		x9 = bsl_w(t40, x43, x9);
	}
	res = x9;
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i9d629a2c63ae4274(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32, x3: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = i974fc422fa7e0320(l, lid0, live, x0, x1, 40u32);
	let t1 = x3 * t0;
	let t2 = i43e5f749b7c76f84(l, lid0, live, x0, x1, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = i974fc422fa7e0320(l, lid0, live, x0, x1, 4u32);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = i564707fa4b421b4f(l, lid0, live, t5, t6);
	let t7 = i43e5f749b7c76f84(l, lid0, live, x0, x1, x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `order_seal_items_inner`.
pub(super) unsafe fn i9d6f0b7fce2a1fc0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i5f87a84f4bfbf314(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `delta_set_grid`.
pub(super) unsafe fn i9d87fe6f1590986e(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(31);
		let t3 = words8(x2);
		t1 = { let j = t2; t3[j] };
	} else {
		let t4 = splat(32u32);
		let t5 = x2 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8: R<8> = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-5))));
		let t9 = (bits(&live).trailing_zeros() as usize).min(31);
		let t10 = words8(t8);
		t1 = { let j = t9; t10[j] };
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_digests_items_inner`.
pub(super) unsafe fn i9d96b2ca8fde3835(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = iea51d019b17d9400(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rel_own_len`.
pub(super) unsafe fn i9dc62015e99a40eb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = Z8;
	let t3 = t1 + t2;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	res = lda_u32(t5, live);
	return res;
}

/// `merge_ranks_inner`.
pub(super) unsafe fn i9e1bf2f3e1273ff6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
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
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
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
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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
		let t34 = t33 + splat64(20u64);
		let t35 = lda_u32(t34, live);
		let t36 = clt_r(x9, t35);
		let t37 = live & t36;
		if any(&t37) {
			i6a8b517df4245125(l, lid0, t37, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t38 = i52a33c8f4bf24118(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = live & t39;
		if any(&t40) {
			let t41 = ix_on(t40, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t40, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = i03dff7decfc8a3fc(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t46 = i52a33c8f4bf24118(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t47 = i1b24f01f846e490d(l, lid0, t40, t45.as_ptr() as *const u8, 0u32, t46, x9);
			let t48 = splat(4u32);
			let t49 = t48 * t47;
			let t50 = t44 + t49;
			let t51: R<8> = lo(t50);
			let t52 = t42 + cat_w(t51, Z8);
			sta_u32(t52, t40, x9);
		}
		let t53 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 184);
		let t56 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t57 = t55 * t56;
		let t58 = clt_r(x9, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = ix_on(t59, t14);
			let t61 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t60, 40);
			let t62 = ix_on(t59, t14);
			let t63 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t62, 40);
			let t64 = i208733703cf6c2c5(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			let t65 = id1f5f874e7209430(l, lid0, t59, t31.as_ptr() as *const u8, 0u32, t64.as_ptr() as *const u8, 0u32);
			let t66 = if446495c980f9979(l, lid0, t59, t10.as_ptr() as *const u8, 0u32);
			let t67 = ix_on(t59, t14);
			let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
			let t69 = if641a39680684fdd(l, lid0, t59, t17.as_ptr() as *const u8, 0u32);
			let t70 = t68 * t69;
			let t71 = i18f399acaa65fbfc(l, lid0, t59, t65.as_ptr() as *const u8, 0u32, t70, x9);
			let t72 = splat(4u32);
			let t73 = t72 * t71;
			let t74 = t63 + t73;
			let t75: R<8> = lo(t74);
			let t76 = t61 + cat_w(t75, Z8);
			sta_u32(t76, t59, x9);
		}
	}
}

/// `own_same`.
pub(super) unsafe fn i9f0557f77222afe4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<8>, x4: R<16>, x5: R<8>) -> R<8> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z8;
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
		let t5 = i9bc1a1cde8e49dc5(l, lid0, t0, x0, x1, x2, t4);
		let t6 = x4 + splat64((x6 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i9bc1a1cde8e49dc5(l, lid0, t0, x0, x1, x3, t7);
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

/// `rr_child`.
pub(super) unsafe fn i9f2ea8f352e68f8d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: u32) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x3 = i51ed1dabe5a19435(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iaeb29051183d50ed(l, lid0, t0, x0, x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = id33a55ee11405020(l, lid0, t7, x0, x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i9f4b759c72a7bdff(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i9d60faab43c23f8d(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn i9f96d1cf1ba56fd4(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 6];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = idd926cf15fa8fb1a(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = if47e88e206054137(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i9f4b759c72a7bdff(l, lid0, live, t9, x3, t10);
		let t12: R<8> = lo(t11);
		x4 = t7 + t12;
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i9f4b759c72a7bdff(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			i7a3a4b67293210a7(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i9f4b759c72a7bdff(l, lid0, t17, t23, x8, t24);
			let t26: R<8> = lo(t25);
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
		let mut t34: R<8> = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i9f4b759c72a7bdff(l, lid0, t33, t36, x6, t37);
			let t39: R<8> = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn ia031d77dfb97a2e6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i01df079cbbde449d(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn ia0685ad6c9e69f66(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let [mut x4, mut x8, mut x9] = [Z16; 3];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z8;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64(8u64);
	let t2 = x0 + t1;
	x7 = lda_u32(t2, live);
	x8 = i2611d476ee2d1e54(l, lid0, live, x0, x4, x6);
	x9 = i62b9bf44199640ce(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn ia06d7e7037d79df0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i620bef5450aaa834(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `cache_slots_at`.
pub(super) unsafe fn ia0a69ccfe68ba14e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(360u64);
	let t1 = lda_u64(t0, live);
	let t2: R<8> = lo(t1);
	let t3 = splat(32u32);
	res = t2 + t3;
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn ia0b493279a8dc917(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t4: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64(x0b as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = i07e93547c08fa5dd(l, lid0, live, t7, x1);
	let t9 = t8 + splat64(4u64);
	let t10 = t2 + t9;
	res = lda_u32(t10, live);
	return res;
}

/// `parts_get`.
pub(super) unsafe fn ia0d700dcf43897d7(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	res = lda_u64(t5, live);
	return res;
}

/// `text_in`.
pub(super) unsafe fn ia11d80a9c3b6acfe(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> [[u8; 24]; 32] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z8; 2];
	let mut x3_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x3_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x3_0, live);
	let t1 = Z8;
	x3_8 = t1;
	x3_12 = t1;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	let t2 = addrs_w(x3_0, live);
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t3 = [[0u8; 24]; 32];
	let t4 = words16(x3_0);
	let t5 = words8(x3_8);
	let t6 = words8(x3_12);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t6[j]); (t3[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t3[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t3[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t3[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `phase_seal`.
pub(super) unsafe fn ia12e390cc47d679f(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>, x3: R<16>) {
	let [mut x4, mut x5, mut x6] = [Z8; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	x4 = lda_u32(t3, live);
	let t4 = Z8;
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = i634b67ef59769b9f(l, lid0, t6, x2);
		let t8 = i9dc62015e99a40eb(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = i8c5794eed8137f93(l, lid0, t6, x2);
		let t10 = i9dc62015e99a40eb(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = x2 + splat64(360u64);
		sta_u32(t11, t6, x5);
		let t12 = x2 + splat64(364u64);
		sta_u32(t12, t6, x6);
		let t13 = ia7b2768d9569428b(l, lid0, t6, x2);
		let t14 = i9dc62015e99a40eb(l, lid0, t6, x2, t13);
		let t15 = x2 + splat64(368u64);
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = t17 + splat64(40u64);
		let t19 = lda_u64(t18, t6);
		let t20 = x2 + splat64(376u64);
		sta_u64(t20, t6, t19);
		let t21 = x2 + splat64(332u64);
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = t23 & live;
	if any(&t24) {
		return;
	}
	let t25 = x3 + splat64(320u64);
	let t26 = splat64(48u64);
	sta_u64(t25, live, t26);
	let t27 = x3 + splat64(328u64);
	let t28 = cat_w(lo(x4), Z8);
	sta_u64(t27, live, t28);
	let t29 = i52a33c8f4bf24118(l, lid0, live, x1b, x1i);
	let t30 = x3 + splat64(336u64);
	let t31 = cat_w(lo(t29), Z8);
	sta_u64(t30, live, t31);
	let t32 = x3 + splat64(344u64);
	let t33 = cat_w(lo(x5), Z8);
	sta_u64(t32, live, t33);
	let t34 = x3 + splat64(352u64);
	let t35 = cat_w(lo(x6), Z8);
	sta_u64(t34, live, t35);
	let t36 = ceq_r(x4, t4);
	let mut t37 = Z16;
	let t38 = live & t36;
	let t39 = live & !t36;
	if any(&t38) {
		let t40 = iota(x0i);
		let t41 = ix_on(t38, t40);
		let t42 = ld_u64(x0b as *const u8, t41, 40);
		let t43 = ix_on(t38, t40);
		let t44 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 40);
		let t45: R<8> = lo(x5);
		let t46: R<8> = lo(x6);
		let t47 = cat_w(t45, Z8) + cat_w(t46, Z8);
		let t48: R<16>;
		let t49 = bits(&t38);
		if t49.count_ones() <= 2 {
			let t50 = words16(t42);
			let t51 = words8(t44);
			let t52 = words16(t47);
			let mut t53 = [0u32; 64];
			let mut t54 = t49;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = splat64((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
				let t56 = splat(t51[j]);
				let t57 = splat64((t52[32 + j] as u64) << 32 | t52[j] as u64);
				let t58 = ifdc9a3995d76556d(l, lid0, splat(u32::MAX), t55, t56, t57);
				t53[j] = vgetq_lane_u32::<0>(t58[0]);
				t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
			}
			t48 = regs16(t53);
		} else {
			t48 = ifdc9a3995d76556d(l, lid0, t38, t42, t44, t47);
		}
		t37 = bsl_w(t38, t48, t37);
	}
	{
		let t59 = splat64(0u64);
		t37 = bsl_w(t39, t59, t37);
	}
	let t60 = x3 + splat64(360u64);
	sta_u64(t60, live, t37);
}

/// `sk_page_at`.
pub(super) unsafe fn ia1ba9a3817b3abe4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>) -> R<8> {
	let mut x2 = Z16;
	let mut live = k;
	let mut res = Z8;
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
	let mut t9 = Z8;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12: R<8> = lo(x2);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = splat(4294967295u32);
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `merge_digests_items_inner`.
pub(super) unsafe fn ia1db0201caad0749(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ib0af1c21bfeef0ca(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_text`.
#[inline]
pub(super) unsafe fn ia2a85b24047262f8(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = i4d6fd0541eeaae2a(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), Z8);
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn ia4939aa2dbd9b816(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [Z16; 4];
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
		let t10 = splat64(arg0 as usize as u64);
		let t11 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = id82e3f7ba45cd0d0(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = id82e3f7ba45cd0d0(l, lid0, live, t13, t14);
		let t15 = addrs_w(x11, live);
		let t16 = x10 + splat64(328u64);
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
		let t18 = splat64(8u64) * x12;
		let t19 = splat64(16u64) + t18;
		let t20 = x11 + splat64(320u64);
		let t21: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(320u64 as u64 as usize));
		sta_u64(t20, live, t19);
		let t22 = x11 + splat64(328u64);
		let t23: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(328u64 as u64 as usize));
		sta_u64(t22, live, x12);
		let t24 = x10 + splat64(336u64);
		let t25: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t26: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t27: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t28 = cat_w(t26, t27);
		let t29 = t24 + t28;
		x13 = lda_u64(t29, live);
		let t30 = x13 * x13;
		let t31 = x11 + splat64(336u64);
		let t32: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(336u64 as u64 as usize));
		let t33: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t34: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t35 = cat_w(t33, t34);
		let t36 = t31 + t35;
		sta_u64(t36, live, t30);
	}
}

