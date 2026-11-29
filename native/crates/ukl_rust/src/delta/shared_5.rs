//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i4fa938e6f5a1f3f4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t14[r]));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = orr_r(t15, t17);
		let t19 = and_r(live, t18);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = [Z; 8];
			let t23 = and_r(t19, t21);
			let t24 = bic_r(t19, t21);
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = [Z; 8];
				let t28 = and_r(t24, t26);
				let t29 = bic_r(t24, t26);
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = [Z; 8];
					let t34 = and_r(t29, t32);
					let t35 = bic_r(t29, t32);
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
			(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t48 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t49: [uint32x4_t; 8] = lo(t47);
				let t50 = add64(t46, cat_w(t49, [Z; 8]));
				let t51 = lda_u8(t50, t38);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32)));
				let t53 = orr_r((*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0], t52);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t54 = and_r(t38, live);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = bic_r(live, t19);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i4741ef940fca6ace(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t64 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t65: [uint32x4_t; 8] = lo(t63);
				let t66 = add64(t62, cat_w(t65, [Z; 8]));
				x6 = lda_u8(t66, live);
				let t67 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r]));
				let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r]));
				let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r]));
				let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r]));
				let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r]));
				let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r]));
				let t74 = t73;
				't75: {
					let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z)));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i4741ef940fca6ace(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = bic_r(live, t76);
					}
					let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1))));
					if any(&t79) {
						let t80 = i4741ef940fca6ace(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = bic_r(live, t79);
					}
					let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i4741ef940fca6ace(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = bic_r(live, t81);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i4741ef940fca6ace(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i4741ef940fca6ace(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = bic_r(live, t87);
					}
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5))));
					if any(&t90) {
						let t91 = ia765e5d483b0221b(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = [Z; 8];
						let t95 = and_r(t90, t93);
						let t96 = bic_r(t90, t93);
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i4741ef940fca6ace(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = bic_r(live, t90);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t100 = sub_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t101 = i4741ef940fca6ace(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = bic_r(live, t98);
					}
				}
			}
		}
	}
	res
}

/// `semi_flipped`.
#[inline(never)]
pub(super) unsafe fn i4ffef56fcc990283(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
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
	let t4 = i967c0f9fb4c69b5d(l, lid0, live, t2, t3, x4);
	let t5 = mvn_r(t4);
	let t6 = bic_r(live, t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = i967c0f9fb4c69b5d(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = and_r(live, t7);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = ic97b78eb45abbf14(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t17 = ia96d397594f97795(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t18 = mvn_r(t17);
		let t19 = and_r(live, t18);
		let mut t20: [uint32x4_t; 8] = t18;
		if any(&t19) {
			let t21 = ibd09d064221bb32a(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 16]; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn i50521b52d938536f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t47 = i12a40eee111ae7c8(l, lid0, t42, t44, x2, t46, 4u32);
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
		x6 = i12732fbfe8186825(l, lid0, live, t52, x3, x4);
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
				x7 = i12a40eee111ae7c8(l, lid0, t84, t86, t88, t90, 4u32);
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
							let t108 = i12732fbfe8186825(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i12732fbfe8186825(l, lid0, t94, t96, t97, x7);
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
				let t120 = i9bf4c3f9b1f97555(l, lid0, live, x6);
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

/// `sk_label_remove`.
#[inline(never)]
pub(super) unsafe fn i505b2ec1b7fce01a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i3075e09cf99736d9(l, lid0, live, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		return;
	}
	x3 = i2c52a3f3060df2cf(l, lid0, live, x0, x1);
	let t3 = add64(x0, splat64(18768u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = add64(t7, splat64(1u64.wrapping_mul(8u64)));
	x4 = lda_u64(t8, live);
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
	let t13 = add64(x0, splat64(18768u64));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t16 = cat_w(t14, t15);
	let t17 = add64(t13, t16);
	let t18 = add64(t17, splat64(0u64.wrapping_mul(8u64)));
	let t19 = lda_u64(t18, live);
	let t20 = ne64(t19, x1);
	let t21 = eq64(x2, splat64(0u64));
	let t22 = orr_r(t20, t21);
	let t23 = and_r(t22, live);
	if any(&t23) {
		return;
	}
	let t24 = add64(x0, splat64(64u64));
	let t25 = lda_u64(t24, live);
	let t26 = mul64(splat64(2u64), x4);
	let t27 = mul64(t26, x2);
	let t28 = mul64(x2, x2);
	let t29 = sub64(t27, t28);
	let t30 = sub64(t25, t29);
	sta_u64(t24, live, t30);
	let t31 = add64(x0, splat64(18768u64));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t34 = cat_w(t32, t33);
	let t35 = add64(t31, t34);
	let t36 = add64(t35, splat64(1u64.wrapping_mul(8u64)));
	let t37 = lda_u64(t36, live);
	let t38 = sub64(t37, x2);
	sta_u64(t36, live, t38);
	let t39 = eq64(x4, x2);
	let t40 = and_r(t39, live);
	if any(&t40) {
		let t41 = add64(x0, splat64(72u64));
		let t42 = lda_u64(t41, live);
		let t43 = t42;
		let t44 = add64(t42, splat64(1u64));
		sta_u64(t41, live, t44);
	}
}

/// `k0_pass_docs_items_n`.
#[inline(always)]
pub(super) unsafe fn i505cf6278f6c0836(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ibc33ca054547fb87(l, lid0, live, arg0, x2);
	res = ifa3c062e7d5a68c9(l, lid0, live, t0);
	return res;
}

/// `ukl_mask64`.
#[inline(always)]
pub(super) unsafe fn i5086905db15e268d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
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

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i51041ce61cd8c0d0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		let t0 = splat(x4);
		let t1 = clt_r(t0, x1);
		let t2 = and_r(t1, live);
		if !any(&t2) { break; }
		let t3 = add64(x2, splat64((x4 as u64).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, live);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = shl64(cat_w(t5, [Z; 8]), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = orr_r(x3, t6);
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t8: [uint32x4_t; 8] = lo(x1);
	let t9 = shl64(cat_w(t8, [Z; 8]), 40u64 as u32);
	let t10: [uint32x4_t; 8] = lo(x0);
	let t11 = eor_r(cat_w(t10, [Z; 8]), t9);
	x5 = mul64(t11, splat64(11400714819323198485u64));
	let t12 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t12);
	let t13 = shr64(x5, 29u64 as u32);
	x5 = eor_r(x5, t13);
	let t14 = shr64(x5, 32u64 as u32);
	res = lo(t14);
	return res;
}

/// `k0_start`.
#[inline(never)]
pub(super) unsafe fn i514e8b7c7d65246f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = add64(x0, splat64(352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64));
		let t5 = lda_u32(t4, t2);
		t1 = bsl_r(t2, t5, t1);
	}
	if any(&t3) {
		let t6 = i3ca098e3b64bf091(l, lid0, t3, x1);
		let t7 = splat(8u32);
		let t8 = mul_r(t7, x3);
		let t9 = splat(x4);
		let t10 = add_r(t8, t9);
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t10);
		let t13 = add_r(t6, t12);
		let t14: [uint32x4_t; 8] = lo(t13);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = lda_u32(t15, t3);
		t1 = bsl_r(t3, t16, t1);
	}
	res = t1;
	return res;
}

/// `ord_of`.
#[inline(never)]
pub(super) unsafe fn i51d2bb07a337a1fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = ia80f21088587b443(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i82077382454d6ac7(l, lid0, live, t3, t4);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u32(live, t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words8(t8);
		stj_u32(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words8(t8);
	stj_u32(live, t14, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = if3bf8df7cbb329b6(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t20 = words8(t8);
	stj_u8(live, t19, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t23, 128);
	let t25 = sub_r(t22, t24);
	let t26 = words8(t8);
	stj_u32(live, t25, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = add_r(t28, t29);
	let t31 = splat(1u32);
	let t32 = sub_r(t30, t31);
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6)));
	let t34 = words8(t8);
	stj_u32(live, t33, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = add64(x4, splat64(352u64));
	let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(352u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: [uint32x4_t; 8] = lo(t37);
	let t39 = splat(384u32);
	let t40 = add_r(t39, t38);
	let t41 = words8(t8);
	stj_u32(live, t40, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = add_r(t43, t44);
	let t46 = words8(t8);
	stj_u32(live, t45, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = mul_r(t51, t50);
	let t53 = splat(7u32);
	let t54 = add_r(t52, t53);
	let t55 = splat(!7u32);
	let t56 = and_r(t54, t55);
	let t57 = add_r(t48, t56);
	let t58 = words8(t8);
	stj_u32(live, t57, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = mul_r(t63, t62);
	let t65 = add_r(t60, t64);
	let t66 = words8(t8);
	stj_u32(live, t65, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = add_r(t68, t69);
	let t71 = words8(t8);
	stj_u32(live, t70, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `consolidate_xpasses_again_inner`.
#[inline(never)]
pub(super) unsafe fn i524dc8e077b584ec(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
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
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = i162ef67b957a5c7f(l, lid0, live, x9);
					}
					if t6 {
						i946c266680bdb192(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = if8c8ca508b4da0db(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = [Z; 8];
					let t12 = and_r(live, x10);
					let t13 = bic_r(live, x10);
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
					let t16 = and_r(x10, live);
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = [Z; 8];
					let t18 = and_r(live, x10);
					let t19 = bic_r(live, x10);
					if any(&t18) {
						let t20: [uint32x4_t; 8];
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
								let t28 = ibebe3bbd165a2900(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = ibebe3bbd165a2900(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i946c266680bdb192(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_group_steps`.
#[inline(never)]
pub(super) unsafe fn i525282adfbaf41b4(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: u32, mut x4: [uint32x4_t; 8], x5: u32, x6: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [[Z; 8]; 7];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x8 = t0;
	x9 = 0u32;
	loop {
		let t1 = splat(x9);
		let t2 = clt_r(t1, x1);
		if !any(&t2) { break; }
		x10 = x5.wrapping_add(x9);
		let t3 = iota(x10);
		let t4 = clt_r(t3, x1);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		{
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r]));
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r]));
			let t9 = cat_w(t7, t8);
			let t10 = add64(x0, t9);
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x11 = t5;
		let t12 = cne_r(x11, t0);
		let mut t13 = [Z; 8];
		let t14 = mvn_r(t12);
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = id4cc37b16118c971(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = [Z; 8];
		let t20 = mvn_r(t18);
		{
			let t21 = splat(1u32);
			let t22 = sub_r(x12_0, t21);
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = [Z; 8];
		let t25 = mvn_r(t23);
		if any(&t23) {
			let t26 = sub_r(t3, x13);
			let t27 = cat_w(lo(t26), [Z; 8]);
			let t28 = iacebe593eac14019(l, lid0, t23, t27);
			let t29 = cat_w(lo(x11), [Z; 8]);
			let t30 = iacebe593eac14019(l, lid0, t23, t29);
			let t31 = add_r(t28, t30);
			t24 = bsl_r(t23, t31, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t32 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t32.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t32.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t33 = ne64(x2, splat64(0u64));
		let t34 = cne_r(x11, t0);
		let t35 = and_r(t33, t34);
		{
			let t36 = splat(x3);
			let t37 = add_r(t36, x4);
			let t38 = add_r(t37, x14_0);
			let t39 = sub_r(t3, x13);
			let t40 = cat_w(lo(t39), [Z; 8]);
			let t41 = i619ad887c3397b6e(l, lid0, t35, x2, t38, t40);
			let t42 = cat_w(lo(x11), [Z; 8]);
			let t43 = i619ad887c3397b6e(l, lid0, t35, x2, t41, t42);
		}
		x4 = add_r(x4, x14_4);
		let t44 = cne_r(x12_4, t0);
		if any(&t44) {
			let t45 = splat(1u32);
			x8 = sub_r(x12_4, t45);
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `rel_open`.
#[inline(never)]
pub(super) unsafe fn i53078049ddd9c6ae(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: bool) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x13] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = add_r(x3, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x6 = lda_u32(t3, live);
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = [Z; 8];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9 = splat(16u32);
	let t10 = cgt_r(x4, t9);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		t11 = bsl_r(t12, x4, t11);
	}
	{
		t11 = bsl_r(t13, t9, t11);
	}
	x8 = t11;
	let t14 = mul_r(t9, x7);
	let t15 = splat(8u32);
	x9 = i5d08ca41c921edbb(l, lid0, live, arg5, x2, t14, t15);
	let t16 = splat(120u32);
	let t17 = mul_r(t16, x8);
	x10 = i5d08ca41c921edbb(l, lid0, live, arg5, x2, t17, t15);
	let t18 = splat(4294967295u32);
	let t19 = ceq_r(x9, t18);
	let t20 = ceq_r(x10, t18);
	let t21 = orr_r(t19, t20);
	let t22 = and_r(live, t21);
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = bic_r(live, t22);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t24 = live;
		loop {
			let t25 = splat(x11);
			let t26 = clt_r(t25, x6);
			t24 = and_r(t24, t26);
			if !any(&t24) { break; }
			let t27 = splat(16u32.wrapping_mul(x11));
			let t28 = add_r(x9, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = add64(x0, cat_w(t29, [Z; 8]));
			let t31 = splat64(9223372036854775807i64 as u64);
			sta_u64(t30, t24, t31);
			let t32 = splat(16u32.wrapping_mul(x11));
			let t33 = add_r(x9, t32);
			let t34 = add_r(t33, t15);
			let t35: [uint32x4_t; 8] = lo(t34);
			let t36 = add64(x0, cat_w(t35, [Z; 8]));
			let t37 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			sta_u64(t36, t24, t37);
			let t38 = and_r(t24, live);
			let t39 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			let t40 = mul_r(t16, x8);
			let t41 = splat(x12);
			let t42 = clt_r(t41, t40);
			let t43 = and_r(t42, live);
			if !any(&t43) { break; }
			let t44 = splat(x12);
			let t45 = add_r(x10, t44);
			let t46: [uint32x4_t; 8] = lo(t45);
			let t47 = add64(x0, cat_w(t46, [Z; 8]));
			let t48 = splat64(0u64);
			sta_u64(t47, live, t48);
			x12 = x12.wrapping_add(8u32);
		}
		let t49 = add_r(x3, t16);
		i180bc594eb6abc0e(l, lid0, live, x0, t49, x9, x6, 8u32);
		let t50 = splat(112u32);
		let t51 = add_r(x3, t50);
		i180bc594eb6abc0e(l, lid0, live, x0, t51, x10, x8, 8u32);
		if x5 {
			let t52 = mul_r(t15, x7);
			x13 = i5d08ca41c921edbb(l, lid0, live, arg5, x2, t52, t15);
			let t53 = ceq_r(x13, t18);
			let t54 = and_r(live, t53);
			{
				let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = bic_r(live, t54);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t56 = live;
				loop {
					let t57 = splat(x14);
					let t58 = clt_r(t57, x7);
					t56 = and_r(t56, t58);
					if !any(&t56) { break; }
					let t59 = splat(8u32.wrapping_mul(x14));
					let t60 = add_r(x13, t59);
					let t61: [uint32x4_t; 8] = lo(t60);
					let t62 = add64(x0, cat_w(t61, [Z; 8]));
					let t63 = splat64(0u64);
					sta_u64(t62, t56, t63);
					let t64 = and_r(t56, live);
					let t65 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t66 = splat(216u32);
				let t67 = add_r(x3, t66);
				let t68 = mul_r(t15, x6);
				i180bc594eb6abc0e(l, lid0, live, x0, t67, x13, t68, 1u32);
			}
		}
		if any(&live) {
			let t69 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t69, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `chunks_hold`.
#[inline(never)]
pub(super) unsafe fn i530af99b2357cceb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	x2 = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2)));
	let t0: [uint32x4_t; 8] = lo(x2);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = sub64(t1, splat64(1u64));
	let t3: [uint32x4_t; 8] = lo(x1);
	let t4 = shlv64(t2, t3);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32)));
	let t6 = ie60d4b65558cb02c(l, lid0, live, x0, x1);
	let t7: [uint32x4_t; 8] = lo(t5);
	let t8 = mul64(cat_w(t7, [Z; 8]), t6);
	res = add64(t4, t8);
	return res;
}

/// `k0_text`.
#[inline(always)]
pub(super) unsafe fn i530d8a85a5625b49(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = ic2930607b1eb6ff5(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), [Z; 8]);
	return res;
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i536f10874a7de857(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i84917fad0ec6b54e(l, lid0, live, x0, x1, x2);
	let t1 = id98c1ebc14e880b5(l, lid0, live, x0, t0);
	res = i7447a881960b4bc9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `k0_atom`.
#[inline(never)]
pub(super) unsafe fn i544a48d065218b69(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = iac31ac279da8eb66(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = and_r(t0, t2);
		{
			res = bsl_r(t3, x8, res);
			live = bic_r(live, t3);
		}
		t0 = and_r(t0, live);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = and_r(t0, t4);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			let t8 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t7, 200);
			let t9 = iota(0u32);
			let t10 = words8(t9);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w(lo(x2), [Z; 8]);
			let t12 = words8(t9);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t9);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64(((-1i32) as i64) as u64);
			let t15 = words8(t9);
			stj_u64(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words8(t9);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words8(t9);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((x9.as_mut_ptr() as *const u8) as usize as u64), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			i7699cd3d2b62b791(l, lid0, live, x1b, x1i, 1u32, t22);
			if !(0i32 != 0) { break; }
		}
		let t23 = iota(x0i);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(200)));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(200)));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = add64(splat64(x0b as usize as u64), t26);
		let t28 = cat_w(lo(t27), hi(t27));
		x10 = i2380493c96f13000(l, lid0, live, t28, x5, 30u32);
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let mut t31 = [Z; 8];
		let t32 = and_r(live, t30);
		let t33 = bic_r(live, t30);
		{
			t31 = bsl_r(t32, t29, t31);
		}
		if any(&t33) {
			let t34 = i21b67cbd2af3e668(l, lid0, t33, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t31 = bsl_r(t33, t34, t31);
		}
		res = bsl_r(live, t31, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i54e549701f24facb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [[Z; 8]; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [[Z; 16]; 217];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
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
	x5 = cat_w(lo(x4), [Z; 8]);
	let t2 = add64(x0, x3);
	x6 = lda_u32(t2, live);
	let t3 = add64(x3, splat64(4u64));
	let t4 = add64(x0, t3);
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), [Z; 8]);
	let t5 = add64(x3, splat64(24u64));
	let t6 = add64(x0, t5);
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x7);
	let t8 = splat(63u32);
	let t9 = and_r(t7, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = add64(x29, splat64(18446744073709551615u64));
	let t11 = ge64(x7, splat64(64u64));
	x31 = core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r]));
	x32 = 18446744073709551615u64;
	let t12 = splat(0i32 as u32);
	let t13 = cne_r(x31, t12);
	let mut t14 = [Z; 16];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t19 = cne_r(x33, t12);
	let t20 = and_r(t19, live);
	if any(&t20) {
		x34 = x8;
		x10 = x34;
	} else {
		let t21 = add64(x3, splat64(48u64));
		let t22 = add64(x0, t21);
		x35 = lda_u32(t22, live);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		x11 = add64(x38, x39);
		let t23 = splat(1u32);
		let t24 = ceq_r(x6, t23);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r]));
		let t25 = cne_r(x40, t12);
		let t26 = and_r(t25, live);
		if any(&t26) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, 6u64 as u32);
			let t27 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t27), [Z; 8]);
			x44 = shl64(x42, 3u64 as u32);
			x45 = add64(x11, x44);
			let t28 = add64(x0, x45);
			x46 = lda_u64(t28, live);
			let t29 = add64(x45, splat64(8u64));
			let t30 = add64(x0, t29);
			x47 = lda_u64(t30, live);
			let t31: [uint32x4_t; 8] = lo(x43);
			let t32 = and_r(t31, t8);
			let t33: [uint32x4_t; 8] = lo(t32);
			x48 = shrv64(x46, t33);
			x49 = shl64(x47, 1u64 as u32);
			x50 = sub64(splat64(63u64), x43);
			let t34: [uint32x4_t; 8] = lo(x50);
			let t35 = and_r(t34, t8);
			let t36: [uint32x4_t; 8] = lo(t35);
			x51 = shlv64(x49, t36);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = x55;
		} else {
			let t37 = splat(3u32);
			let t38 = ceq_r(x6, t37);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r]));
			let t39 = cne_r(x56, t12);
			let t40 = and_r(t39, live);
			if any(&t40) {
				let t41 = add64(x3, splat64(32u64));
				let t42 = add64(x0, t41);
				x57 = lda_u64(t42, live);
				let t43 = add64(x3, splat64(40u64));
				let t44 = add64(x0, t43);
				x14 = lda_u64(t44, live);
				x58 = sar64(x57, 16i64 as u32);
				let t45 = splat(65535u32);
				let t46 = and_r(lo(x57), t45);
				x59 = cat_w(lo(t46), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, 16u64 as u32);
				x15 = add64(x60, x62);
				let t47 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r]));
				x16 = mul64(x5, x7);
				let t48 = cne_r(x63, t12);
				let t49 = and_r(t48, live);
				if any(&t49) {
					x64 = 0u64;
					x65 = x64;
					x17 = splat64(x65);
				} else {
					x66 = shr64(x16, 6u64 as u32);
					let t50 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t50), [Z; 8]);
					x68 = shl64(x66, 3u64 as u32);
					x69 = add64(x11, x68);
					let t51 = add64(x0, x69);
					x70 = lda_u64(t51, live);
					let t52 = add64(x69, splat64(8u64));
					let t53 = add64(x0, t52);
					x71 = lda_u64(t53, live);
					let t54: [uint32x4_t; 8] = lo(x67);
					let t55 = and_r(t54, t8);
					let t56: [uint32x4_t; 8] = lo(t55);
					x72 = shrv64(x70, t56);
					x73 = shl64(x71, 1u64 as u32);
					x74 = sub64(splat64(63u64), x67);
					let t57: [uint32x4_t; 8] = lo(x74);
					let t58 = and_r(t57, t8);
					let t59: [uint32x4_t; 8] = lo(t58);
					x75 = shlv64(x73, t59);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = x78;
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = x82;
			} else {
				let t60 = splat(2u32);
				let t61 = ceq_r(x6, t60);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r]));
				let t62 = cne_r(x83, t12);
				let t63 = and_r(t62, live);
				if any(&t63) {
					let t64 = add64(x3, splat64(12u64));
					let t65 = add64(x0, t64);
					x84 = lda_u32(t65, live);
					x19 = cat_w(lo(x84), [Z; 8]);
					x85 = 1u64;
					let t66: [uint32x4_t; 8] = lo(x19);
					let t67 = and_r(t66, t8);
					let t68: [uint32x4_t; 8] = lo(t67);
					x86 = shlv64(splat64(x85), t68);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t69 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r]));
					x89 = 18446744073709551615u64;
					let t70 = cne_r(x88, t12);
					let mut t71 = [Z; 16];
					let t72 = and_r(live, t70);
					let t73 = bic_r(live, t70);
					{
						let t74 = splat64(x89);
						t71 = bsl_w(t72, t74, t71);
					}
					{
						t71 = bsl_w(t73, x87, t71);
					}
					x20 = t71;
					let t75 = add64(x3, splat64(16u64));
					let t76 = add64(x0, t75);
					x90 = lda_u32(t76, live);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t77 = add64(x3, splat64(56u64));
					let t78 = add64(x0, t77);
					x92 = lda_u32(t78, live);
					x93 = sx64(x92);
					x94 = add64(x3, splat64(56u64));
					x95 = and_r(x94, splat64(18446744073709551608u64));
					x96 = mul64(x93, splat64(8u64));
					x21 = add64(x95, x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					't79: loop {
						if !(1i32 != 0) { break; }
						't80: {
							x25 = sub64(x23, x22);
							let t81 = lt64(splat64(1u64), x25);
							x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t81[r]));
							let t82 = cne_r(x100, t12);
							let t83 = and_r(t82, live);
							if any(&t83) {
								x101 = shr64(x25, 1u64 as u32);
								x102 = add64(x22, x101);
								x103 = mul64(x102, x19);
								x104 = shr64(x103, 6u64 as u32);
								let t84 = and_r(lo(x103), t8);
								x105 = cat_w(lo(t84), [Z; 8]);
								x106 = shl64(x104, 3u64 as u32);
								x107 = add64(x21, x106);
								let t85 = add64(x0, x107);
								x108 = lda_u64(t85, live);
								let t86 = add64(x107, splat64(8u64));
								let t87 = add64(x0, t86);
								x109 = lda_u64(t87, live);
								let t88: [uint32x4_t; 8] = lo(x105);
								let t89 = and_r(t88, t8);
								let t90: [uint32x4_t; 8] = lo(t89);
								x110 = shrv64(x108, t90);
								x111 = shl64(x109, 1u64 as u32);
								x112 = sub64(splat64(63u64), x105);
								let t91: [uint32x4_t; 8] = lo(x112);
								let t92 = and_r(t91, t8);
								let t93: [uint32x4_t; 8] = lo(t92);
								x113 = shlv64(x111, t93);
								x114 = orr_r(x110, x113);
								x115 = and_r(x114, x20);
								let t94 = ge64(x5, x115);
								x116 = core::array::from_fn(|r| vshrq_n_u32::<31>(t94[r]));
								let t95 = cne_r(x116, t12);
								let mut t96 = [Z; 16];
								let t97 = and_r(live, t95);
								let t98 = bic_r(live, t95);
								{
									t96 = bsl_w(t97, x102, t96);
								}
								{
									t96 = bsl_w(t98, x22, t96);
								}
								x117 = t96;
								let t99 = cne_r(x116, t12);
								let mut t100 = [Z; 16];
								let t101 = and_r(live, t99);
								let t102 = bic_r(live, t99);
								{
									t100 = bsl_w(t101, x23, t100);
								}
								{
									t100 = bsl_w(t102, x102, t100);
								}
								x118 = t100;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't80;
							} else {
								x121 = x22;
								x24 = x121;
								break 't79;
							}
						}
					}
					x122 = mul64(x24, x7);
					x123 = shr64(x122, 6u64 as u32);
					let t103 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t103), [Z; 8]);
					x125 = shl64(x123, 3u64 as u32);
					x126 = add64(x11, x125);
					let t104 = add64(x0, x126);
					x127 = lda_u64(t104, live);
					let t105 = add64(x126, splat64(8u64));
					let t106 = add64(x0, t105);
					x128 = lda_u64(t106, live);
					let t107: [uint32x4_t; 8] = lo(x124);
					let t108 = and_r(t107, t8);
					let t109: [uint32x4_t; 8] = lo(t108);
					x129 = shrv64(x127, t109);
					x130 = shl64(x128, 1u64 as u32);
					x131 = sub64(splat64(63u64), x124);
					let t110: [uint32x4_t; 8] = lo(x131);
					let t111 = and_r(t110, t8);
					let t112: [uint32x4_t; 8] = lo(t111);
					x132 = shlv64(x130, t112);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = x136;
				} else {
					let t113 = splat(5u32);
					let t114 = ceq_r(x6, t113);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r]));
					let t115 = cne_r(x137, t12);
					let t116 = and_r(t115, live);
					if any(&t116) {
						let t117 = add64(x3, splat64(12u64));
						let t118 = add64(x0, t117);
						x138 = lda_u32(t118, live);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t119: [uint32x4_t; 8] = lo(x139);
						let t120 = and_r(t119, t8);
						let t121: [uint32x4_t; 8] = lo(t120);
						x141 = shlv64(splat64(x140), t121);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t122 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t122[r]));
						x144 = 18446744073709551615u64;
						let t123 = cne_r(x143, t12);
						let mut t124 = [Z; 16];
						let t125 = and_r(live, t123);
						let t126 = bic_r(live, t123);
						{
							let t127 = splat64(x144);
							t124 = bsl_w(t125, t127, t124);
						}
						{
							t124 = bsl_w(t126, x142, t124);
						}
						x145 = t124;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, 6u64 as u32);
						let t128 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t128), [Z; 8]);
						x149 = shl64(x147, 3u64 as u32);
						x150 = add64(x11, x149);
						let t129 = add64(x0, x150);
						x151 = lda_u64(t129, live);
						let t130 = add64(x150, splat64(8u64));
						let t131 = add64(x0, t130);
						x152 = lda_u64(t131, live);
						let t132: [uint32x4_t; 8] = lo(x148);
						let t133 = and_r(t132, t8);
						let t134: [uint32x4_t; 8] = lo(t133);
						x153 = shrv64(x151, t134);
						x154 = shl64(x152, 1u64 as u32);
						x155 = sub64(splat64(63u64), x148);
						let t135: [uint32x4_t; 8] = lo(x155);
						let t136 = and_r(t135, t8);
						let t137: [uint32x4_t; 8] = lo(t136);
						x156 = shlv64(x154, t137);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t138 = add64(x3, splat64(56u64));
						let t139 = add64(x0, t138);
						x159 = lda_u32(t139, live);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, 6u64 as u32);
						let t140 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t140), [Z; 8]);
						x168 = shl64(x166, 3u64 as u32);
						x169 = add64(x164, x168);
						let t141 = add64(x0, x169);
						x170 = lda_u64(t141, live);
						let t142 = add64(x169, splat64(8u64));
						let t143 = add64(x0, t142);
						x171 = lda_u64(t143, live);
						let t144: [uint32x4_t; 8] = lo(x167);
						let t145 = and_r(t144, t8);
						let t146: [uint32x4_t; 8] = lo(t145);
						x172 = shrv64(x170, t146);
						x173 = shl64(x171, 1u64 as u32);
						x174 = sub64(splat64(63u64), x167);
						let t147: [uint32x4_t; 8] = lo(x174);
						let t148 = and_r(t147, t8);
						let t149: [uint32x4_t; 8] = lo(t148);
						x175 = shlv64(x173, t149);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = x179;
					} else {
						let t150 = add64(x3, splat64(12u64));
						let t151 = add64(x0, t150);
						x180 = lda_u32(t151, live);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t152: [uint32x4_t; 8] = lo(x181);
						let t153 = and_r(t152, t8);
						let t154: [uint32x4_t; 8] = lo(t153);
						x183 = shlv64(splat64(x182), t154);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t155 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t155[r]));
						x186 = 18446744073709551615u64;
						let t156 = cne_r(x185, t12);
						let mut t157 = [Z; 16];
						let t158 = and_r(live, t156);
						let t159 = bic_r(live, t156);
						{
							let t160 = splat64(x186);
							t157 = bsl_w(t158, t160, t157);
						}
						{
							t157 = bsl_w(t159, x184, t157);
						}
						x187 = t157;
						let t161 = add64(x3, splat64(16u64));
						let t162 = add64(x0, t161);
						x188 = lda_u32(t162, live);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t163 = add64(x3, splat64(56u64));
						let t164 = add64(x0, t163);
						x190 = lda_u32(t164, live);
						x191 = sx64(x190);
						x192 = add64(x3, splat64(56u64));
						x193 = and_r(x192, splat64(18446744073709551608u64));
						x194 = mul64(x191, splat64(8u64));
						x195 = add64(x193, x194);
						x196 = mul64(x189, x7);
						x197 = add64(x196, splat64(63u64));
						x198 = shr64(x197, 6u64 as u32);
						x199 = add64(x198, splat64(1u64));
						x200 = shl64(x199, 6u64 as u32);
						x201 = shr64(x5, 7u64 as u32);
						x202 = mul64(x201, x7);
						x203 = shr64(x202, 6u64 as u32);
						let t165 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t165), [Z; 8]);
						x205 = shl64(x203, 3u64 as u32);
						x206 = add64(x195, x205);
						let t166 = add64(x0, x206);
						x207 = lda_u64(t166, live);
						let t167 = add64(x206, splat64(8u64));
						let t168 = add64(x0, t167);
						x208 = lda_u64(t168, live);
						let t169: [uint32x4_t; 8] = lo(x204);
						let t170 = and_r(t169, t8);
						let t171: [uint32x4_t; 8] = lo(t170);
						x209 = shrv64(x207, t171);
						x210 = shl64(x208, 1u64 as u32);
						x211 = sub64(splat64(63u64), x204);
						let t172: [uint32x4_t; 8] = lo(x211);
						let t173 = and_r(t172, t8);
						let t174: [uint32x4_t; 8] = lo(t173);
						x212 = shlv64(x210, t174);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, 6u64 as u32);
						let t175 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t175), [Z; 8]);
						x219 = shl64(x217, 3u64 as u32);
						x220 = add64(x195, x219);
						let t176 = add64(x0, x220);
						x221 = lda_u64(t176, live);
						let t177 = add64(x220, splat64(8u64));
						let t178 = add64(x0, t177);
						x222 = lda_u64(t178, live);
						let t179: [uint32x4_t; 8] = lo(x218);
						let t180 = and_r(t179, t8);
						let t181: [uint32x4_t; 8] = lo(t180);
						x223 = shrv64(x221, t181);
						x224 = shl64(x222, 1u64 as u32);
						x225 = sub64(splat64(63u64), x218);
						let t182: [uint32x4_t; 8] = lo(x225);
						let t183 = and_r(t182, t8);
						let t184: [uint32x4_t; 8] = lo(t183);
						x226 = shlv64(x224, t184);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t185 = splat(127u32);
						let t186 = and_r(lo(x228), t185);
						x229 = cat_w(lo(t186), [Z; 8]);
						x230 = shr64(x228, 7u64 as u32);
						let t187 = and_r(lo(x5), t185);
						x231 = cat_w(lo(t187), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t188: [uint32x4_t; 8] = lo(x229);
						let t189 = and_r(t188, t8);
						let t190: [uint32x4_t; 8] = lo(t189);
						x235 = shlv64(splat64(x234), t190);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t191 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t191[r]));
						x238 = 18446744073709551615u64;
						let t192 = cne_r(x237, t12);
						let mut t193 = [Z; 16];
						let t194 = and_r(live, t192);
						let t195 = bic_r(live, t192);
						{
							let t196 = splat64(x238);
							t193 = bsl_w(t194, t196, t193);
						}
						{
							t193 = bsl_w(t195, x236, t193);
						}
						x239 = t193;
						x240 = shr64(x233, 6u64 as u32);
						let t197 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t197), [Z; 8]);
						x242 = shl64(x240, 3u64 as u32);
						x243 = add64(x11, x242);
						let t198 = add64(x0, x243);
						x244 = lda_u64(t198, live);
						let t199 = add64(x243, splat64(8u64));
						let t200 = add64(x0, t199);
						x245 = lda_u64(t200, live);
						let t201: [uint32x4_t; 8] = lo(x241);
						let t202 = and_r(t201, t8);
						let t203: [uint32x4_t; 8] = lo(t202);
						x246 = shrv64(x244, t203);
						x247 = shl64(x245, 1u64 as u32);
						x248 = sub64(splat64(63u64), x241);
						let t204: [uint32x4_t; 8] = lo(x248);
						let t205 = and_r(t204, t8);
						let t206: [uint32x4_t; 8] = lo(t205);
						x249 = shlv64(x247, t206);
						x250 = orr_r(x246, x249);
						x251 = and_r(x250, x239);
						x252 = add64(x8, x214);
						x253 = add64(x252, x251);
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `merge_digests_items_n`.
#[inline(never)]
pub(super) unsafe fn i55ee2bc56996f28e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = i98ee053a308c1eb4(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = i8f5c2dc3a8947b95(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		let t16 = splat(64u32);
		let t17 = add_r(t15, t16);
		let t18 = splat(1u32);
		let t19 = sub_r(t17, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6)));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `consolidate_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn i5638d97d12353ef8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					t6 = ib41bc70139ba6a39(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `parts_put`.
#[inline(always)]
pub(super) unsafe fn i570362f56da570fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(336u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	sta_u64(t5, live, x2);
}

/// `merge_places_items_inner`.
#[inline(never)]
pub(super) unsafe fn i57468c9f48a2ee95(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = ia7e955e2dd4d9c95(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_place_inner`.
#[inline(never)]
pub(super) unsafe fn i59d78d1930efbb34(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x18 = [[0u8; 136]; 32];
	let mut x8: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x17] = [[Z; 8]; 6];
	let [mut x14, mut x15, mut x16] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		x12 = splat(4294967295u32);
		let t11 = x10.as_mut_ptr() as *const u8;
		x13 = i6e9817b1f1304ac4(l, lid0, live, arg0, arg1, arg2, x9, t11, 0u32, &mut x11);
		let t12 = splat64(arg0 as usize as u64);
		let t13 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = ifc3b415854bb4f11(l, lid0, live, t12, t13);
		let t14 = addrs_w(x14, live);
		x15 = i65978f932063dead(l, lid0, live, arg0, arg2);
		let t15 = addrs_w(x15, live);
		let t16 = splat64(arg0 as usize as u64);
		let t17 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ifc3b415854bb4f11(l, lid0, live, t16, t17);
		let t18 = addrs_w(x16, live);
		x17 = ifa3c062e7d5a68c9(l, lid0, live, x15);
		let t19 = words8(live);
		for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t20 = words8(live);
		for j in 0..32 { if t20[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t21 = iota(0u32);
		let t22 = words8(t21);
		stj_u32(live, t0, |j| ((x18.as_mut_ptr() as *const u8) as *mut u8).add(t22[j] as usize * 136));
		let t23 = words8(live);
		for j in 0..32 { if t23[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t24 = words8(t21);
		stj_u32(live, t0, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t24[j] as usize * 136));
		let t25 = words8(live);
		for j in 0..32 { if t25[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t26 = splat64(0u64);
		let t27 = words8(t21);
		stj_u64(live, t26, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t27[j] as usize * 136));
		let t28 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t29 = words8(t21);
		stj_u8(live, t28, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t29[j] as usize * 136));
		let t30 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t31 = words8(t21);
		stj_u32(live, t30, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t31[j] as usize * 136));
		x19 = 0u32;
		loop {
			if !(x19 < 8u32) { break; }
			let t32 = i3ca098e3b64bf091(l, lid0, live, x17);
			let t33 = splat(8u32);
			let t34 = mul_r(t33, x9);
			let t35 = splat(x19);
			let t36 = add_r(t34, t35);
			let t37 = splat(4u32);
			let t38 = mul_r(t37, t36);
			let t39 = add_r(t32, t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41 = add64(x14, cat_w(t40, [Z; 8]));
			let t42 = lda_u32(t41, live);
			let t43 = words8(t21);
			stj_u32(live, t42, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t43[j] as usize * 136));
			let t44: u32 = (arg1.wrapping_add((4u32.wrapping_add(x19) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t45 = splat64(arg0 as usize as u64);
			let t46 = splat(t44);
			let t47 = ifc3b415854bb4f11(l, lid0, live, t45, t46);
			let t48 = words8(t21);
			stj_u64(live, t47, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x19 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t48[j] as usize * 136));
			let t49 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t50 = x10.as_mut_ptr() as *const u8;
		let t51 = x18.as_mut_ptr() as *const u8;
		let t52 = id198acfe57832fae(l, lid0, live, t50, 0u32, t51, 0u32, x13, &mut x12);
	}
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn i5b3b4a8a979cbf4c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = iae4d8f4268689f07(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `consolidate_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i5b509ab436dcab90(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = i110e395c7ea84204(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_passes_again_inner`.
#[inline(never)]
pub(super) unsafe fn i5b5df278c14e7f9f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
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
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = i162ef67b957a5c7f(l, lid0, live, x9);
					}
					if t6 {
						i946c266680bdb192(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = iee21cf95bbc612a6(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = [Z; 8];
					let t12 = and_r(live, x10);
					let t13 = bic_r(live, x10);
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
					let t16 = and_r(x10, live);
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = [Z; 8];
					let t18 = and_r(live, x10);
					let t19 = bic_r(live, x10);
					if any(&t18) {
						let t20: [uint32x4_t; 8];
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
								let t28 = i6289314176ea8c48(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i6289314176ea8c48(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i946c266680bdb192(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_ranks_items_n`.
#[inline(never)]
pub(super) unsafe fn i5b95137bd2953379(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = add64(t17, splat64(20u64));
		let t19 = lda_u32(t18, t14);
		let t20 = i8f5c2dc3a8947b95(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = i2c2ad28c3ac66fa3(l, lid0, t14, t19, t20);
		let t22 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25 = i700a268a2eaa4296(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t26 = mul_r(t24, t25);
		let t27: [uint32x4_t; 8];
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
				let t35 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t33, t34);
				t31[j] = vgetq_lane_u32::<0>(t35[0]);
			}
			t27 = regs8(t31);
		} else {
			t27 = i2c2ad28c3ac66fa3(l, lid0, t14, t21, t26);
		}
		t12 = bsl_r(t14, t27, t12);
	}
	res = t12;
	return res;
}

/// `rr_lang_names`.
#[inline(always)]
pub(super) unsafe fn i5c34085571e1f6ec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	res = lda_u32(t0, live);
	return res;
}

/// `claim`.
#[inline(never)]
pub(super) unsafe fn i5d08ca41c921edbb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let t2 = add_r(x5, x3);
		let t3 = splat(1u32);
		let t4 = sub_r(t2, t3);
		let t5 = sub_r(x3, t3);
		let t6 = mvn_r(t5);
		x6 = and_r(t4, t6);
		let t7: [uint32x4_t; 8] = lo(x6);
		let t8: [uint32x4_t; 8] = lo(x2);
		let t9 = add64(cat_w(t7, [Z; 8]), cat_w(t8, [Z; 8]));
		let t10 = i76669831f2634dac(l, lid0, t0, arg5, x1, t9);
		let t11 = mvn_r(t10);
		let t12 = and_r(t0, t11);
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = bic_r(live, t12);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			let t15 = add_r(x6, x2);
			let t16 = splat64(x4 as usize as u64);
			x7 = ia9da20a60c01aec5(l, lid0, t14, t16, x5, t15);
			let t17 = ceq_r(x7, x5);
			let t18 = and_r(t14, t17);
			{
				res = bsl_r(t18, x6, res);
				live = bic_r(live, t18);
			}
			let t19 = and_r(t14, live);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `k0_pass_docs_items_inner`.
#[inline(never)]
pub(super) unsafe fn i5d0d5130c92b4338(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = i505cf6278f6c0836(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_fences_inner`.
#[inline(never)]
pub(super) unsafe fn i5ddba4a199aad968(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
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
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i152034257eaa98e4(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t15, 128);
		let t17 = splat(4u32);
		let t18 = mul_r(t17, x9);
		let t19 = splat(64u32);
		let t20 = mul_r(t18, t19);
		let t21 = add_r(t16, t20);
		let t22: [uint32x4_t; 8] = lo(t21);
		let t23 = add64(x11, cat_w(t22, [Z; 8]));
		let t24 = lda_u32(t23, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t25, 128);
		let t27 = ieaaf5b06b0f88926(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t24, t26);
		let t28 = ix_on(live, t14);
		let t29 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t28, 128);
		let t30 = splat(8u32);
		let t31 = mul_r(t30, x9);
		let t32 = add_r(t29, t31);
		let t33: [uint32x4_t; 8] = lo(t32);
		let t34 = add64(x11, cat_w(t33, [Z; 8]));
		sta_u64(t34, live, t27);
	}
}

/// `k0_doc`.
#[inline(never)]
pub(super) unsafe fn i5e34ef8aac590d6b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = ifc3b415854bb4f11(l, lid0, live, t11, t10);
	let t13 = mul_r(t0, x3);
	let t14 = splat(4u32);
	let t15 = add_r(t13, t14);
	let t16 = mul_r(t0, t15);
	let t17 = add_r(t5, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x1, cat_w(t18, [Z; 8]));
	let t20 = lda_u64(t19, live);
	let t21 = mul_r(t0, x3);
	let t22 = splat(2u32);
	let t23 = add_r(t21, t22);
	let t24 = mul_r(t0, t23);
	let t25 = add_r(t5, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(x1, cat_w(t26, [Z; 8]));
	let t28 = lda_u64(t27, live);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = ifc3b415854bb4f11(l, lid0, live, t30, t29);
	let t32 = mul_r(t0, x3);
	let t33 = splat(6u32);
	let t34 = add_r(t32, t33);
	let t35 = mul_r(t0, t34);
	let t36 = add_r(t5, t35);
	let t37: [uint32x4_t; 8] = lo(t36);
	let t38 = add64(x1, cat_w(t37, [Z; 8]));
	let t39 = lda_u64(t38, live);
	let t40 = mul_r(t0, x3);
	let t41 = splat(3u32);
	let t42 = add_r(t40, t41);
	let t43 = mul_r(t0, t42);
	let t44 = add_r(t5, t43);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46 = add64(x1, cat_w(t45, [Z; 8]));
	let t47 = lda_u64(t46, live);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = ifc3b415854bb4f11(l, lid0, live, t49, t48);
	let t51 = if4a2a18cf1e31747(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `delta_touch`.
#[inline(always)]
pub(super) unsafe fn i5ecb9fc1db2c1ef7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = i9d8f037473e56516(l, lid0, live, x0, t2);
	}
}

/// `rr_child`.
#[inline(never)]
pub(super) unsafe fn i5f15ef987445f3b3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = ibe720e3942131a1c(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = i0fce76914efbaff6(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = and_r(t0, t5);
		{
			res = bsl_r(t6, x3, res);
			live = bic_r(live, t6);
		}
		let t7 = and_r(t0, live);
		x3 = i637701ddcd8f5bb7(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_rowsout_items_inner`.
#[inline(never)]
pub(super) unsafe fn i5f1c3f940c67b50b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = ib8fd78e3e21bfec2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i5f8c4d73d0a3e264(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i9706a68a936fcf95(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 4160);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
		let t10 = splat(5u32);
		let t11 = i1aae886c4512f3bb(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 4160);
		let t15 = splat(3u32);
		let t16 = i1aae886c4512f3bb(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !any(&t17) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 4160);
			ia0b96b35010500eb(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 4160);
			let t24 = splat(1u32);
			let t25 = i1aae886c4512f3bb(l, lid0, t17, t23, x8, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = and_r(t17, t27);
			{
				let t29 = add_r(x8, t24);
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = bic_r(t17, t27);
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = add_r(x4, x5);
		let t32 = clt_r(x6, t31);
		let t33 = and_r(live, t32);
		let mut t34: [uint32x4_t; 8] = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 4160);
			let t37 = splat(1u32);
			let t38 = i1aae886c4512f3bb(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `doc_of`.
#[inline(never)]
pub(super) unsafe fn i5fb5ac8e59f6cf69(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ifc3b415854bb4f11(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ifc3b415854bb4f11(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = ifc3b415854bb4f11(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = ifc3b415854bb4f11(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = if4a2a18cf1e31747(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `ukl_tg_barrier`.
#[inline(always)]
pub(super) unsafe fn i5fd0095a33e0e8fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `atoms_span`.
#[inline(always)]
pub(super) unsafe fn i5fe9df12155a3582(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1 as u64);
	res = (x3 & (!(x2.wrapping_sub(1u32) as u64))).wrapping_add(((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64) as u64);
	return res;
}

/// `kill_place`.
#[inline(never)]
pub(super) unsafe fn i5ffc8c204403ac84(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [[Z; 8]; 10];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = mul_r(x4, t0);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	x7 = mul_r(t2, x6);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x8 = mul_r(t4, x4);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x5);
	let t7 = add_r(x2, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x1, cat_w(t8, [Z; 8]));
	x9 = lda_u32(t9, live);
	let t10 = sub_r(x5, x8);
	x10 = add_r(x7, t10);
	let t11 = sub_r(x3, x7);
	let t12 = clt_r(t11, x6);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = add_r(x7, x6);
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !any(&t17) { break; }
		let mut t19 = [Z; 8];
		let t20 = ceq_r(x12, x8);
		let t21 = and_r(t17, t20);
		if any(&t21) {
			t19 = orr_r(t19, t21);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r]));
		if any(&t22) {
			x13 = x12;
			let t23 = sub_r(x11, x12);
			let t24 = clt_r(t23, x4);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = add_r(x12, x4);
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !any(&t29) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = id95c8e310f74ce64(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = and_r(t29, t37);
				{
					let t39 = splat(1u32);
					let t40 = add_r(x15, t39);
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = bic_r(t29, t37);
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = sub_r(x13, x12);
			let t43 = add_r(x10, t42);
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = and_r(t17, live);
		let t45 = add_r(x12, x4);
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `part_at`.
#[inline(never)]
pub(super) unsafe fn i600118e70514e752(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [[Z; 8]; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x1);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = add_r(x1, t14);
	let t16 = mul_r(t5, t15);
	let t17 = add_r(t13, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(t11, cat_w(t18, [Z; 8]));
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24 = mul_r(t5, x2_0);
	let t25 = add_r(t23, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(t21, cat_w(t26, [Z; 8]));
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32 = mul_r(t5, x2_4);
	let t33 = add_r(t31, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(t29, cat_w(t34, [Z; 8]));
	let t36 = lda_u32(t35, live);
	x2_12 = sub_r(t36, x2_8);
	let t37 = sub_r(x2_4, x2_0);
	x2_16 = sub_r(t37, x2_12);
	x2_20 = sub_r(x2_0, x2_8);
	let mut t38 = [[0u8; 24]; 32];
	let t39 = words8(x2_0);
	let t40 = words8(x2_4);
	let t41 = words8(x2_8);
	let t42 = words8(x2_12);
	let t43 = words8(x2_16);
	let t44 = words8(x2_20);
	for j in 0..32 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..32 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i60abb560110f36ba(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [uint32x4_t; 16] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = [Z; 8];
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = i7b0afcd00579a0ee(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = and_r(t4, t6);
		t2 = and_r(t2, t7);
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10 = clt_r(t9, x5);
			t8 = and_r(t8, t10);
			if !any(&t8) { break; }
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32))));
			let t12 = splat(255u32);
			let t13 = and_r(t11, t12);
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t15 = splat(8u32);
			let t16 = mul_r(t15, t14);
			let t17: [uint32x4_t; 8] = lo(t13);
			let t18: [uint32x4_t; 8] = lo(t16);
			let t19 = shlv64(cat_w(t17, [Z; 8]), t18);
			let t20 = orr_r(x2, t19);
			x2 = bsl_w(t8, t20, x2);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t22 = splat(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = and_r(t8, t23);
			{
				let t25 = i4e3f06b1e8c7ace3(l, lid0, t24, x1, x2);
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t26 = and_r(t8, live);
			let t27 = x7;
			x7 = x7.wrapping_add(1u32);
			let t28 = x6;
			x6 = sub_r(x6, t26);
		}
	}
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t30 = cne_r(t29, t1);
	let t31 = and_r(live, t30);
	{
		let t32 = i4e3f06b1e8c7ace3(l, lid0, t31, x1, x2);
		x1 = bsl_w(t31, t32, x1);
	}
	let t33 = cat_w(lo(x6), [Z; 8]);
	res = i4e3f06b1e8c7ace3(l, lid0, live, x1, t33);
	return res;
}

/// `sk_byte`.
#[inline(never)]
pub(super) unsafe fn i60f5b2e84e61a3fc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		let t7 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words8(t0);
		stj_u8(live, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		res = splat(0u8 as u32);
		return res;
	}
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 24);
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 24);
	let t13 = t12;
	let t14 = splat(1u32);
	let t15 = add_r(t12, t14);
	let t16 = words8(t0);
	stj_u32(live, t15, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t16[j] as usize * 24));
	let t17: [uint32x4_t; 8] = lo(t13);
	let t18 = add64(t10, cat_w(t17, [Z; 8]));
	res = lda_u8(t18, live);
	return res;
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn i618f78a7f1ddf70f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		let t11 = i3f4d245b0d082492(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

