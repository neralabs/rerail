//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_label_grow`.
pub(super) unsafe fn if4555f1281b9309e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x1, mut x9] = [[Z; 8]; 2];
	let [mut x4, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = add64(x0, splat64(56u64));
	let t3 = lda_u64(t2, live);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = splat(1u32);
	let t6 = add_r(t4, t5);
	let t7 = splat(2u32);
	let t8 = mul_r(t7, t6);
	let t9 = cle_r(t8, x1);
	let t10 = splat(2048u32);
	let t11 = cge_r(x1, t10);
	let t12 = orr_r(t9, t11);
	let t13 = and_r(t12, live);
	if any(&t13) {
		return;
	}
	x2 = 0u32;
	loop {
		let t14 = splat(x2);
		let t15 = clt_r(t14, x1);
		let t16 = and_r(t15, live);
		if !any(&t16) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			let t17 = add64(x0, splat64(18768u64));
			let t18 = add64(t17, splat64((x2 as u64).wrapping_mul(16u64)));
			let t19 = add64(t18, splat64((x3 as u64).wrapping_mul(8u64)));
			x4 = lda_u64(t19, live);
			let t20: [uint32x4_t; 8] = lo(x4);
			let t21 = add64(x0, splat64(51536u64));
			let t22 = add64(t21, splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64)));
			sta_u32(t22, live, t20);
			let t23 = shr64(x4, 32u64 as u32);
			let t24: [uint32x4_t; 8] = lo(t23);
			let t25 = add64(x0, splat64(51536u64));
			let t26 = add64(t25, splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64)));
			sta_u32(t26, live, t24);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t29 = mul_r(t7, x1);
	let t30 = add64(x0, splat64(48u64));
	let t31 = cat_w(lo(t29), [Z; 8]);
	sta_u64(t30, live, t31);
	x5 = 0u32;
	loop {
		let t32 = mul_r(t7, x1);
		let t33 = splat(x5);
		let t34 = clt_r(t33, t32);
		let t35 = and_r(t34, live);
		if !any(&t35) { break; }
		let t36 = add64(x0, splat64(18768u64));
		let t37 = add64(t36, splat64((x5 as u64).wrapping_mul(16u64)));
		let t38 = add64(t37, splat64(0u64.wrapping_mul(8u64)));
		let t39 = splat64((-1i64) as u64);
		sta_u64(t38, live, t39);
		let t40 = add64(x0, splat64(18768u64));
		let t41 = add64(t40, splat64((x5 as u64).wrapping_mul(16u64)));
		let t42 = add64(t41, splat64(1u64.wrapping_mul(8u64)));
		let t43 = splat64(0i64 as u64);
		sta_u64(t42, live, t43);
		let t44 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t45 = add64(x0, splat64(56u64));
	let t46 = splat64(0u64);
	sta_u64(t45, live, t46);
	x6 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x6);
		let t49 = clt_r(t48, x1);
		t47 = and_r(t47, t49);
		if !any(&t47) { break; }
		let mut t50 = [Z; 8];
		let t51 = add64(x0, splat64(51536u64));
		let t52 = add64(t51, splat64((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64)));
		let t53 = lda_u32(t52, t47);
		let t54 = add64(x0, splat64(51536u64));
		let t55 = add64(t54, splat64((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64)));
		let t56 = lda_u32(t55, t47);
		let t57: [uint32x4_t; 8] = lo(t56);
		let t58 = shl64(cat_w(t57, [Z; 8]), 32u64 as u32);
		let t59: [uint32x4_t; 8] = lo(t53);
		x7 = orr_r(cat_w(t59, [Z; 8]), t58);
		let t60 = add64(x0, splat64(51536u64));
		let t61 = add64(t60, splat64((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64)));
		let t62 = lda_u32(t61, t47);
		let t63 = add64(x0, splat64(51536u64));
		let t64 = add64(t63, splat64((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64)));
		let t65 = lda_u32(t64, t47);
		let t66: [uint32x4_t; 8] = lo(t65);
		let t67 = shl64(cat_w(t66, [Z; 8]), 32u64 as u32);
		let t68: [uint32x4_t; 8] = lo(t62);
		x8 = orr_r(cat_w(t68, [Z; 8]), t67);
		let t69 = eq64(x7, splat64((-1i64) as u64));
		let t70 = and_r(t69, t47);
		if any(&t70) {
			t50 = orr_r(t50, t47);
		}
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t50[r]));
		if any(&t71) {
			x9 = i880402cd137ea4d1(l, lid0, t47, x0, x7);
			let t72 = add64(x0, splat64(18768u64));
			let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r]));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r]));
			let t75 = cat_w(t73, t74);
			let t76 = add64(t72, t75);
			let t77 = add64(t76, splat64(0u64.wrapping_mul(8u64)));
			sta_u64(t77, t47, x7);
			let t78 = add64(x0, splat64(18768u64));
			let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r]));
			let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r]));
			let t81 = cat_w(t79, t80);
			let t82 = add64(t78, t81);
			let t83 = add64(t82, splat64(1u64.wrapping_mul(8u64)));
			sta_u64(t83, t47, x8);
			let t84 = add64(x0, splat64(56u64));
			let t85 = lda_u64(t84, t47);
			let t86 = t85;
			let t87 = add64(t85, splat64(1u64));
			sta_u64(t84, t47, t87);
		}
		let t88 = and_r(t47, live);
		let t89 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `state_get`.
#[inline]
pub(super) unsafe fn if4b4039309e041ef(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = ieff43c33fdf05b36(l, lid0, live, x0, x1, x2);
	let t1 = if51009644a07d42b(l, lid0, live, x0, t0);
	res = i63d433cc4eac0e79(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `text_next`.
pub(super) unsafe fn if4df3b10355e4e81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
				let t60 = id425ff3e4797edf5(l, lid0, t59, t16, &mut (*x2));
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
						let t78 = id425ff3e4797edf5(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = bic_r(live, t76);
					}
					let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1))));
					if any(&t79) {
						let t80 = id425ff3e4797edf5(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = bic_r(live, t79);
					}
					let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = id425ff3e4797edf5(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = bic_r(live, t81);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = id425ff3e4797edf5(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = id425ff3e4797edf5(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = bic_r(live, t87);
					}
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5))));
					if any(&t90) {
						let t91 = idba5785277853834(l, lid0, t90, x0b, x0i, &mut (*x1));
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
							let t97 = id425ff3e4797edf5(l, lid0, t96, x7, &mut (*x2));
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
						let t101 = id425ff3e4797edf5(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = bic_r(live, t98);
					}
				}
			}
		}
	}
	res
}

/// `layer_of`.
pub(super) unsafe fn if51009644a07d42b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [[Z; 8]; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [[Z; 16]; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	x2 = i3aa3db96d2048988(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = add64(x2, splat64(336u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = add64(x2, t3);
	let t4 = addrs_w(x3_0, live);
	let t5 = add64(x2, splat64(344u64));
	let t6: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = add64(x2, t7);
	let t8 = addrs_w(x3_8, live);
	let t9 = add64(x2, splat64(352u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = add64(x2, t11);
	let t12 = addrs_w(x3_16, live);
	x3_32 = i1078e0cef239de12(l, lid0, live, x3_0);
	x3_36 = ic2b077ecb1c51c85(l, lid0, live, x3_0);
	let t13 = add64(x3_0, splat64(4u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = and_r(t15, t16);
	let t18 = [Z; 8];
	let t19 = cne_r(t17, t18);
	let mut t20 = [Z; 8];
	let t21 = and_r(live, t19);
	let t22 = bic_r(live, t19);
	{
		let t23 = add64(x3_0, splat64(208u64));
		let t24: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = add64(x2, splat64(424u64));
	let t28: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = add64(x2, splat64(428u64));
	let t30: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = add64(x2, splat64(424u64));
	let t32: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = add64(t31, splat64(48u64));
	let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i6699aebfe7a95d43(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 32];
	let t38 = words16(x3_0);
	let t39 = words16(x3_8);
	let t40 = words16(x3_16);
	let t41 = words16(x3_24);
	let t42 = words8(x3_32);
	let t43 = words8(x3_36);
	let t44 = words8(x3_40);
	let t45 = words8(x3_44);
	let t46 = words8(x3_48);
	let t47 = words16(x3_56);
	for j in 0..32 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[32 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[32 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[32 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..32 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `consolidate_ranks_items_inner`.
pub(super) unsafe fn if5cdb85b424748fb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ifedf0446dc816b83(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `work_of`.
pub(super) unsafe fn if603fa5a2cbdef92(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [[Z; 8]; 14];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = splat(552u32);
	let t1 = i81b42a042f551a86(l, lid0, live, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	x2_0 = add64(x0, cat_w(t2, [Z; 8]));
	let t3 = addrs_w(x2_0, live);
	x2_8 = x1;
	let t4 = splat(64u32);
	let t5 = add_r(x1, t4);
	let t6 = splat(1u32);
	let t7 = sub_r(t5, t6);
	x2_12 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6)));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat(4u32);
	let t9 = mul_r(t8, x1);
	let t10 = add_r(x3, t9);
	x3 = i81b42a042f551a86(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = mul_r(t8, x1);
	let t12 = add_r(x3, t11);
	x3 = i81b42a042f551a86(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = mul_r(t8, x1);
	let t14 = add_r(x3, t13);
	x3 = i81b42a042f551a86(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = add_r(x2_12, t6);
	let t16 = mul_r(t8, t15);
	let t17 = add_r(x3, t16);
	x3 = i81b42a042f551a86(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = add_r(x2_12, t6);
	let t19 = mul_r(t8, t18);
	let t20 = add_r(x3, t19);
	x3 = i81b42a042f551a86(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = mul_r(t8, x1);
	let t22 = add_r(x3, t21);
	x3 = i81b42a042f551a86(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = mul_r(t8, x1);
	let t24 = add_r(x3, t23);
	x3 = i81b42a042f551a86(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = mul_r(t8, x1);
	let t26 = add_r(x3, t25);
	x3 = i81b42a042f551a86(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = add_r(x1, t6);
	let t28 = mul_r(t8, t27);
	let t29 = add_r(x3, t28);
	x3 = i81b42a042f551a86(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = mul_r(t8, x1);
	let t31 = add_r(x3, t30);
	x3 = i81b42a042f551a86(l, lid0, live, t31);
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

/// `shape_ix_key`.
pub(super) unsafe fn if60f3cdbc314414d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = add64(x0, splat64(x3.wrapping_add(4u32) as u64));
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = and_r(t1, t3);
		if !any(&t1) { break; }
		let t4 = add64(x0, splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64));
		let t5 = lda_u8(t4, t1);
		let t6 = add64(x2, splat64((x5 as u64).wrapping_mul(4u64)));
		sta_u32(t6, t1, t5);
		let t7 = and_r(t1, live);
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn if686f27627417f21(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = id9bee89380294ba2(l, lid0, live, x0, x1, x2);
	let t0 = ic781a36a9f0e0255(l, lid0, live, x0, x1, x2);
	let t1 = i578e66c9c8169abb(l, lid0, live, t0, x3);
	let t2 = add64(x1, splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	res = idbca84e620c455c9(l, lid0, live, t1, t3);
	return res;
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn if759ace09b6c8505(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_own_len`.
pub(super) unsafe fn if77a290e38ab83ec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	res = lda_u32(t5, live);
	return res;
}

/// `merge_stats_items_n`.
pub(super) unsafe fn if7ad45608f72368d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = id3009ad437822de7(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = if603fa5a2cbdef92(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i560f8a67448c17b2(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i37147ea1b8c0618a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = i76642e1212a216b0(l, lid0, t14, x8, t16);
		let t18: [uint32x4_t; 8];
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t23 = i012423c06b5835cf(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = ib42380613e834edd(l, lid0, t14, t17.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `ukl_sg_inclusive_sum_ref`.
pub(super) unsafe fn if7b2cdb63ed980d7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 1u32;
	loop {
		if !(x2 < 32u32) { break; }
		x3 = i73b915218d3733dc(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = and_r(live, t1);
		{
			let t3 = add_r(x0, x3);
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}

/// `consolidate_count_items_inner`.
pub(super) unsafe fn if81a9ce32f934628(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i427fce17f69f1fce(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_f16_checkpoint`.
pub(super) unsafe fn if8d0af82f9993190(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = ic1336bbd8cb2d6f4(l, lid0, live, x0, x1, 3u32);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32))));
	x4 = i0df7a8b996293ad9(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = and_r(x2, t1);
	let t3 = mul_r(t2, x3);
	let t4 = if3baf779d656b2d7(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i3e43f4f468bc5637(l, lid0, live, x3);
	res = and_r(t4, t5);
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn if8f44ede623ac94a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = i9071cb062d255d5f(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32))));
	x4 = i88b8f65aea6959eb(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = and_r(x2, t1);
	let t3 = mul_r(t2, x3);
	let t4 = idce874f47629a28d(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i3e43f4f468bc5637(l, lid0, live, x3);
	res = and_r(t4, t5);
	return res;
}

/// `consolidate_ranges_items_inner`.
pub(super) unsafe fn if90bc1850df114d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ie8c1796761910231(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `cache_commit_commit_inner`.
pub(super) unsafe fn if93041d28ca45864(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x10 = [Z; 16];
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
		let t13 = add64(x10, splat64(328u64));
		let t14: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		let t15 = splat64((arg2 as *const u64).read_unaligned());
		sta_u64(t13, live, t15);
		let t16 = add64(x10, splat64(336u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t18 = splat64(0u64);
		sta_u64(t16, live, t18);
	}
}

/// `clif_rows_col`.
pub(super) unsafe fn if956984fe6f766a4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 9];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = [Z; 8];
	x3 = x1;
	x4 = x2;
	let t0 = add64(x3, splat64(24u64));
	let t1 = add64(x0, t0);
	x5 = lda_u32(t1, live);
	x6 = sx64(x5);
	x7 = add64(x3, splat64(24u64));
	x8 = and_r(x7, splat64(18446744073709551608u64));
	x9 = mul64(x6, splat64(8u64));
	x10 = add64(x8, x9);
	x11 = cat_w(lo(x4), [Z; 8]);
	x12 = mul64(x11, splat64(776u64));
	x13 = add64(x10, x12);
	res = x13;
	return res;
}

/// `chunks_hold`.
pub(super) unsafe fn if9a4b576c732647b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t6 = ia75c0abd815a5f28(l, lid0, live, x0, x1);
	let t7: [uint32x4_t; 8] = lo(t5);
	let t8 = mul64(cat_w(t7, [Z; 8]), t6);
	res = add64(t4, t8);
	return res;
}

/// `runs_len`.
pub(super) unsafe fn ifa3eab0b62a7b586(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x1, mut x2] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	x1 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(332u64));
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, x2, t3);
	}
	res = t3;
	return res;
}

/// `consolidate_xpasses_more`.
pub(super) unsafe fn ifaafd287af2154ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = id3009ad437822de7(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = if603fa5a2cbdef92(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i560f8a67448c17b2(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t12 = and_r(t11, live);
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = ie56fccb7fd9ac568(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = i5ce88742d7990184(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = iab5d927c3ba020ce(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = ib0396d47fde2d2b9(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = mul_r(t21, t22);
	let t24 = splat(32u32);
	x10 = i5ce88742d7990184(l, lid0, live, t18, t24, t23);
	res = orr_r(x9, x10);
	return res;
}

/// `k0_args`.
pub(super) unsafe fn ifaca1346c52a5be0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x6 = splat64(0i64 as u64);
	x7 = i9a00992fc07bdd57(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x7, t1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let mut t3 = [Z; 8];
		let t4 = id2ba2a872d71a4dc(l, lid0, t0, &mut (*x0), x7);
		let t5 = mvn_r(t4);
		let t6 = and_r(t0, t5);
		if any(&t6) {
			t3 = orr_r(t3, t6);
		}
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r]));
		if any(&t7) {
			loop {
				let t8 = words8(t7);
				for j in 0..32 { if t8[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t9 = iota(0u32);
				let t10 = words8(t9);
				stj_u64(t7, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
				let t11 = cat_w(lo(x2), [Z; 8]);
				let t12 = words8(t9);
				stj_u64(t7, t11, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
				let t13 = words8(t9);
				stj_u64(t7, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
				let t14 = splat64(((-1i32) as i64) as u64);
				let t15 = words8(t9);
				stj_u64(t7, t14, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
				let t16 = add64(x6, splat64(1i64 as u64));
				let t17 = x6;
				x6 = bsl_w(t7, t16, x6);
				let t18 = words8(t9);
				stj_u64(t7, t17, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 48));
				let t19 = cat_w(lo(x7), [Z; 8]);
				let t20 = words8(t9);
				stj_u64(t7, t19, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t20[j] as usize * 48));
				let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48)));
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48)));
				let t23 = cat_w(lo(t21), lo(t22));
				let t24 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t23);
				let t25 = cat_w(lo(t24), hi(t24));
				i240b7065c10228f7(l, lid0, t7, x1b, x1i, 2u32, t25);
				if !(0i32 != 0) { break; }
			}
			let mut t26 = t7;
			loop {
				x9 = i24b1100de01962dd(l, lid0, t26, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t27 = cne_r(x9, t1);
				let t28 = and_r(t26, t27);
				{
					res = bsl_r(t28, x9, res);
					live = bic_r(live, t28);
				}
				t26 = and_r(t26, live);
				if any(&t26) {
					let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t26 = and_r(t26, t29);
				}
				if !any(&t26) { break; }
			}
		}
		let t30 = and_r(t0, live);
		let t31 = i90b4a5babc74de4c(l, lid0, t30, &mut (*x0), x4, x7);
		x7 = bsl_r(t30, t31, x7);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t32 = splat(4294967295u32);
		res = bsl_r(live, t32, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_ranks_inner`.
pub(super) unsafe fn ifb273c42ec8d62cf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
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
		let t10 = i8d9c649eff7b3de5(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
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
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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
		let t34 = add64(t33, splat64(20u64));
		let t35 = lda_u32(t34, live);
		let t36 = clt_r(x9, t35);
		let t37 = and_r(live, t36);
		if any(&t37) {
			i44d8850a1102f75b(l, lid0, t37, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t38 = ie56fccb7fd9ac568(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			let t41 = ix_on(t40, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t40, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = i6ec95f82969cc5c1(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t46 = ie56fccb7fd9ac568(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t47 = id609ddfeaa538e23(l, lid0, t40, t45.as_ptr() as *const u8, 0u32, t46, x9);
			let t48 = splat(4u32);
			let t49 = mul_r(t48, t47);
			let t50 = add_r(t44, t49);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = add64(t42, cat_w(t51, [Z; 8]));
			sta_u32(t52, t40, x9);
		}
		let t53 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 184);
		let t56 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t57 = mul_r(t55, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = ix_on(t59, t14);
			let t61 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t60, 40);
			let t62 = ix_on(t59, t14);
			let t63 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t62, 40);
			let t64 = i6ddc94641ac60ef4(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			let t65 = i4d752c00c001b9f6(l, lid0, t59, t31.as_ptr() as *const u8, 0u32, t64.as_ptr() as *const u8, 0u32);
			let t66 = ifbe08c4a43bfefb1(l, lid0, t59, t10.as_ptr() as *const u8, 0u32);
			let t67 = ix_on(t59, t14);
			let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
			let t69 = ib0396d47fde2d2b9(l, lid0, t59, t17.as_ptr() as *const u8, 0u32);
			let t70 = mul_r(t68, t69);
			let t71 = ief4d86cd1634e6ba(l, lid0, t59, t65.as_ptr() as *const u8, 0u32, t70, x9);
			let t72 = splat(4u32);
			let t73 = mul_r(t72, t71);
			let t74 = add_r(t63, t73);
			let t75: [uint32x4_t; 8] = lo(t74);
			let t76 = add64(t61, cat_w(t75, [Z; 8]));
			sta_u32(t76, t59, x9);
		}
	}
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn ifbc0c8b0d6778c3e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `keys_of`.
pub(super) unsafe fn ifbe08c4a43bfefb1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = i37147ea1b8c0618a(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = iota(x0i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 40);
		let t7 = add64(t6, splat64(24u64));
		let t8 = lda_u32(t7, t3);
		let t9 = splat(x4);
		let t10 = clt_r(t9, t8);
		t3 = and_r(t3, t10);
		if !any(&t3) { break; }
		let t11 = ix_on(t3, t4);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(t3, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		x5 = if60f3cdbc314414d(l, lid0, t3, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		let mut t24 = t3;
		loop {
			let t25 = splat(x7);
			let t26 = clt_r(t25, x5);
			let t27 = and_r(t26, x6);
			t24 = and_r(t24, t27);
			if !any(&t24) { break; }
			let t28 = ix_on(t24, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t32);
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r]));
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r]));
			let t37 = cat_w(t35, t36);
			let t38 = add64(t34, t37);
			let t39 = add64(t38, splat64((x7 as u64).wrapping_mul(4u64)));
			let t40 = lda_u32(t39, t24);
			let t41 = splat(x7);
			let t42 = ceq_r(t40, t41);
			x6 = bsl_r(t24, t42, x6);
			let t43 = and_r(t24, live);
			let t44 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t45 = orr_r(x3, x6);
		x3 = bsl_r(t3, t45, x3);
		let t46 = ix_on(t3, t1);
		let t47 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t46, 184);
		let t48 = t47;
		let t49 = splat(1u32);
		let t50 = add_r(t47, t49);
		let t51 = words8(t1);
		stj_u32(t3, t50, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t51[j] as usize * 184));
		let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t54 = cat_w(lo(t52), lo(t53));
		let t55 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64), t54);
		let t56 = cat_w(lo(t55), hi(t55));
		let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t48[r]));
		let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t48[r]));
		let t59 = cat_w(t57, t58);
		let t60 = add64(t56, t59);
		sta_u32(t60, t3, x5);
		let t61 = and_r(t3, live);
		let t62 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t63 = splat(8u32);
	let t64 = cle_r(x2, t63);
	let t65 = mvn_r(x3);
	let t66 = and_r(t64, t65);
	let t67 = and_r(live, t66);
	if any(&t67) {
		x8 = 0u32;
		let mut t68 = t67;
		loop {
			let t69 = splat(x8);
			let t70 = clt_r(t69, x2);
			t68 = and_r(t68, t70);
			if !any(&t68) { break; }
			let t71 = ix_on(t68, t1);
			let t72 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t71, 184);
			let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t75 = cat_w(lo(t73), lo(t74));
			let t76 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t75);
			let t77 = cat_w(lo(t76), hi(t76));
			let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t72[r]));
			let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t72[r]));
			let t80 = cat_w(t78, t79);
			let t81 = add64(t77, t80);
			let t82 = add64(t81, splat64((x8 as u64).wrapping_mul(4u64)));
			let t83 = splat(x8);
			sta_u32(t82, t68, t83);
			let t84 = and_r(t68, live);
			let t85 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t86 = ix_on(t67, t1);
		let t87 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t86, 184);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90 = add_r(t87, t89);
		let t91 = words8(t1);
		stj_u32(t67, t90, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 184));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t94 = cat_w(lo(t92), lo(t93));
		let t95 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64), t94);
		let t96 = cat_w(lo(t95), hi(t95));
		let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t88[r]));
		let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t88[r]));
		let t99 = cat_w(t97, t98);
		let t100 = add64(t96, t99);
		sta_u32(t100, t67, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `room_of_room_of_items_inner`.
pub(super) unsafe fn ifc48fb44033b4d09(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i66c1434f306ce26d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn ifc4d68643c3229ca(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_word_at`.
#[inline]
pub(super) unsafe fn ifce3895c75a55599(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = add64(x0, x1);
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
pub(super) unsafe fn ifce6a98ea1ced818(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = i257d207bfa38f315(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = i257d207bfa38f315(l, lid0, t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), 32u64 as u32);
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn ife3cba1f1767934c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [[Z; 8]; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [[Z; 16]; 17];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = [Z; 8];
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
	let t2 = add64(x0, splat64(x5.wrapping_add(144u64)));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r]));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = add64(x10, splat64(8u64));
				let t10 = add64(x0, t9);
				x17 = lda_u32(t10, live);
				let t11 = add64(x10, splat64(144u64));
				let t12 = add64(x0, t11);
				x13 = lda_u64(t12, live);
				let t13 = clt_r(x6, x17);
				x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t13[r]));
				let t14 = ne64(x13, splat64(0u64));
				x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
				let t15 = and_r(x18, x19);
				x20 = core::array::from_fn(|r| vandq_u32(t15[r], vdupq_n_u32(255)));
				let t16 = cne_r(x20, t4);
				let t17 = and_r(t16, live);
				if any(&t17) {
					let t18 = add64(x10, splat64(4u64));
					let t19 = add64(x0, t18);
					x21 = lda_u32(t19, live);
					let t20 = splat(64u32);
					x22 = and_r(x21, t20);
					let t21 = cne_r(x22, t0);
					let mut t22 = [Z; 16];
					let t23 = and_r(live, t21);
					let t24 = bic_r(live, t21);
					{
						let t25 = splat64(x8);
						t22 = bsl_w(t23, t25, t22);
					}
					{
						t22 = bsl_w(t24, x10, t22);
					}
					x23 = t22;
					x24 = add64(x23, x13);
					let t26 = add64(x10, splat64(152u64));
					let t27 = add64(x0, t26);
					x25 = lda_u64(t27, live);
					let t28 = add64(x10, splat64(160u64));
					let t29 = add64(x0, t28);
					x26 = lda_u32(t29, live);
					let t30 = ne64(x25, splat64(0u64));
					x27 = core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r]));
					let t31 = clt_r(x6, x26);
					x28 = core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r]));
					let t32 = and_r(x27, x28);
					x29 = core::array::from_fn(|r| vandq_u32(t32[r], vdupq_n_u32(255)));
					x30 = add64(x10, x25);
					let t33 = cne_r(x29, t4);
					let mut t34 = [Z; 16];
					let t35 = and_r(live, t33);
					let t36 = bic_r(live, t33);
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
		x35 = sub_r(x6, x12);
		x36 = add64(x11, splat64(40u64));
		x37 = i3de61d6a9bb5afa4(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t37 = add64(x0, splat64(x5.wrapping_add(8u64)));
		x39 = lda_u32(t37, live);
		x40 = sub_r(x6, x39);
		x41 = x5.wrapping_add(40u64);
		let t38 = splat64(x41);
		x42 = i3de61d6a9bb5afa4(l, lid0, live, x0, t38, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `state_live`.
pub(super) unsafe fn ife5d9eed14f79788(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = if30d67b226376580(l, lid0, live, x0, x1, x2);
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
		x4 = ie15073ab74d9b474(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !any(&t5) { break; }
			let t7 = i0b071a6115a4409a(l, lid0, t5, x0, x5);
			let t8 = i20b27c32a16b7371(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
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

/// `consolidate_ranks_items_n`.
pub(super) unsafe fn ifedf0446dc816b83(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = id3009ad437822de7(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = if603fa5a2cbdef92(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i560f8a67448c17b2(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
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
		let t20 = ie56fccb7fd9ac568(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = ibb1e9e852539f5e6(l, lid0, t14, t19, t20);
		let t22 = iab5d927c3ba020ce(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25 = ib0396d47fde2d2b9(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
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
				let t35 = ibb1e9e852539f5e6(l, lid0, splat(u32::MAX), t33, t34);
				t31[j] = vgetq_lane_u32::<0>(t35[0]);
			}
			t27 = regs8(t31);
		} else {
			t27 = ibb1e9e852539f5e6(l, lid0, t14, t21, t26);
		}
		t12 = bsl_r(t14, t27, t12);
	}
	res = t12;
	return res;
}

/// `k0_pass_keep_inner`.
pub(super) unsafe fn iff78fa2c3639feab(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [[Z; 8]; 14];
	let [mut x10, mut x11, mut x12, mut x16] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t1, &mut x7);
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
		let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		let t14 = add64(x10, splat64(320u64));
		let t15: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = ne64(t16, splat64(18446744073709551615u64));
		let t18 = and_r(live, t17);
		{
			live = bic_r(live, t18);
		}
		if any(&live) {
			let t19 = splat64(arg0 as usize as u64);
			let t20 = splat((arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = i3aa3db96d2048988(l, lid0, live, t19, t20);
			let t21 = addrs_w(x11, live);
			let t22 = splat64(arg0 as usize as u64);
			let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x12 = i3aa3db96d2048988(l, lid0, live, t22, t23);
			let t24 = addrs_w(x12, live);
			x13 = 0u32;
			let mut t25 = live;
			loop {
				let t26 = ifbc0c8b0d6778c3e(l, lid0, t25, x12);
				let t27 = splat(x13);
				let t28 = clt_r(t27, t26);
				t25 = and_r(t25, t28);
				if !any(&t25) { break; }
				let mut t29 = [Z; 8];
				let t30 = splat(x13);
				let t31 = ic47fc76738f77e93(l, lid0, t25, x12, t30);
				let t32: [uint32x4_t; 8] = lo(t31);
				x14 = i6f9bc2d1ec0647cc(l, lid0, t25, x11, t32);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x14, t33);
				let t35 = and_r(t25, t34);
				if any(&t35) {
					t29 = orr_r(t29, t35);
				}
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t29[r]));
				if any(&t36) {
					let t37: [uint32x4_t; 8] = lo(x14);
					let t38 = add64(x11, cat_w(t37, [Z; 8]));
					sta_u32(t38, t36, t33);
					let t39 = add64(x11, splat64(376u64));
					let t40: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
					let t42: [uint32x4_t; 8] = lo(t41);
					let t43 = splat(8u32);
					let t44 = add_r(x14, t43);
					let t45: [uint32x4_t; 8] = lo(t44);
					let t46 = add64(x11, cat_w(t45, [Z; 8]));
					sta_u32(t46, t36, t42);
					let t47 = add64(x11, splat64(376u64));
					let t48: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t49 = cat_w(lo(x14), [Z; 8]);
					sta_u64(t47, t36, t49);
				}
				let t50 = and_r(t25, live);
				let t51 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			x15 = 0u32;
			let mut t52 = live;
			loop {
				let t53 = splat(if x15 < 8u32 { u32::MAX } else { 0 });
				t52 = and_r(t52, t53);
				if !any(&t52) { break; }
				let t54 = add64(x10, splat64(352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64));
				let t55: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64) as u64 as usize));
				let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
				let t57 = splat(4294967295u32);
				let t58 = ceq_r(t56, t57);
				let t59 = and_r(t52, t58);
				{
					live = bic_r(live, t59);
				}
				let t60 = and_r(t52, live);
				let t61 = x15;
				x15 = x15.wrapping_add(1u32);
				t52 = and_r(t52, live);
			}
			if any(&live) {
				x16 = i8341069dd44d25e4(l, lid0, live, arg0, arg2);
				let t62 = addrs_w(x16, live);
				x17 = i17587a25461bf575(l, lid0, live, x16);
				x18 = iead9292dbfbad927(l, lid0, live, x10, x17);
				x19 = t0;
				x20 = 0u32;
				let mut t63 = live;
				loop {
					let t64 = splat(x20);
					let t65 = clt_r(t64, x17);
					t63 = and_r(t63, t65);
					if !any(&t63) { break; }
					let t66 = add64(x10, splat64(400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64));
					let t67: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
					x21 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
					let t68 = splat(x20);
					let t69 = i4fc29d2e99919a6a(l, lid0, t63, x16, t68);
					x22 = lo(t69);
					x23 = 64u32;
					x24 = i6f9bc2d1ec0647cc(l, lid0, t63, x11, x22);
					let t70 = add64(x11, splat64(376u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t72 = ldj_u64(|j| (t71[j] as *const u8) as *const u8);
					x25 = lo(t72);
					let t73 = splat(4294967295u32);
					let t74 = cne_r(x24, t73);
					let t75 = splat(24u32);
					let t76 = add_r(x24, t75);
					let t77: [uint32x4_t; 8] = lo(t76);
					let t78 = add64(x11, cat_w(t77, [Z; 8]));
					let t79 = lda_u32(t78, t63);
					let t80 = splat(8u32);
					let t81 = cne_r(t79, t80);
					let t82 = and_r(t74, t81);
					let t83 = and_r(t63, t82);
					{
						x24 = bsl_r(t83, t73, x24);
					}
					let t84 = ceq_r(x24, t73);
					let t85 = cne_r(x25, t0);
					let t86 = and_r(t84, t85);
					let t87 = add_r(x25, t75);
					let t88: [uint32x4_t; 8] = lo(t87);
					let t89 = add64(x11, cat_w(t88, [Z; 8]));
					let t90 = lda_u32(t89, t63);
					let t91 = ceq_r(t90, t80);
					let t92 = and_r(t86, t91);
					let mut t93 = [Z; 8];
					let t94 = and_r(t63, t92);
					let t95 = bic_r(t63, t92);
					{
						t93 = bsl_r(t94, x25, t93);
					}
					{
						t93 = bsl_r(t95, t73, t93);
					}
					x26 = t93;
					let t96 = cne_r(x24, t73);
					let mut t97 = [Z; 8];
					let t98 = and_r(t63, t96);
					let t99 = bic_r(t63, t96);
					{
						t97 = bsl_r(t98, t0, t97);
					}
					if any(&t99) {
						let t100 = i339371d898309409(l, lid0, t99, x11);
						let t101 = cne_r(x26, t73);
						let mut t102 = [Z; 8];
						let t103 = and_r(t99, t101);
						let t104 = bic_r(t99, t101);
						{
							t102 = bsl_r(t103, t0, t102);
						}
						{
							let t105 = splat(x23);
							t102 = bsl_r(t104, t105, t102);
						}
						let t106 = add_r(t100, t102);
						t97 = bsl_r(t99, t106, t97);
					}
					x27 = t97;
					let t107 = cgt_r(x27, t0);
					let t108 = and_r(t63, t107);
					let mut t109: [uint32x4_t; 8] = t107;
					if any(&t108) {
						let t110 = add64(x11, splat64(352u64));
						let t111: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
						let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
						let t113: [uint32x4_t; 8] = lo(t112);
						let t114 = splat(384u32);
						let t115 = add_r(t114, t113);
						let t116 = add_r(t115, x27);
						let t117 = cat_w(lo(t116), [Z; 8]);
						let t118 = i2391b22ff4aeb2f9(l, lid0, t108, arg5, 12u32, t117);
						let t119 = mvn_r(t118);
						t109 = bsl_r(t108, t119, t109);
					}
					let t120 = and_r(t63, t109);
					{
						live = bic_r(live, t120);
					}
					let t121 = and_r(t63, live);
					if any(&t121) {
						let t122 = ceq_r(x24, t73);
						let t123 = and_r(t121, t122);
						{
							i37f5b44da77308bf(l, lid0, t123, x11);
						}
						let t124 = cne_r(x26, t73);
						let t125 = and_r(t121, t124);
						{
							let t126 = add_r(x26, t80);
							let t127: [uint32x4_t; 8] = lo(t126);
							let t128 = add64(x11, cat_w(t127, [Z; 8]));
							let t129 = lda_u32(t128, t125);
							let t130 = add64(x11, splat64(376u64));
							let t131: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
							let t132 = cat_w(lo(t129), [Z; 8]);
							sta_u64(t130, t125, t132);
						}
						let t133 = ceq_r(x24, t73);
						let t134 = ceq_r(x26, t73);
						x28 = and_r(t133, t134);
						let t135 = cne_r(x24, t73);
						let mut t136 = [Z; 8];
						let t137 = and_r(t121, t135);
						let t138 = bic_r(t121, t135);
						{
							t136 = bsl_r(t137, x24, t136);
						}
						{
							let t139 = cne_r(x26, t73);
							let mut t140 = [Z; 8];
							let t141 = and_r(t138, t139);
							let t142 = bic_r(t138, t139);
							{
								t140 = bsl_r(t141, x26, t140);
							}
							{
								let t143 = add64(x11, splat64(352u64));
								let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
								let t145 = ldj_u64(|j| (t144[j] as *const u8) as *const u8);
								let t146: [uint32x4_t; 8] = lo(t145);
								let t147 = splat(384u32);
								let t148 = add_r(t147, t146);
								t140 = bsl_r(t142, t148, t140);
							}
							t136 = bsl_r(t138, t140, t136);
						}
						x29 = t136;
						let t149 = splat(4u32);
						let t150 = add_r(x29, t149);
						let t151: [uint32x4_t; 8] = lo(t150);
						let t152 = add64(x11, cat_w(t151, [Z; 8]));
						sta_u32(t152, t121, t0);
						x30 = 0u32;
						loop {
							if !(x30 < 4u32) { break; }
							let t153: [uint32x4_t; 8] = lo(x29);
							let t154 = add64(x11, cat_w(t153, [Z; 8]));
							let t155 = add64(t154, splat64(8u64));
							let t156 = add64(t155, splat64(2u32.wrapping_mul(x30) as u64));
							let t157 = splat(0u16 as u32);
							sta_u16(t156, t121, t157);
							let t158 = x30;
							x30 = x30.wrapping_add(1u32);
						}
						let t159 = add_r(x29, t75);
						let t160: [uint32x4_t; 8] = lo(t159);
						let t161 = add64(x11, cat_w(t160, [Z; 8]));
						sta_u32(t161, t121, t80);
						let t162 = splat(28u32);
						let t163 = add_r(x29, t162);
						let t164: [uint32x4_t; 8] = lo(t163);
						let t165 = add64(x11, cat_w(t164, [Z; 8]));
						sta_u32(t165, t121, t0);
						x31 = 0u32;
						loop {
							if !(x31 < 8u32) { break; }
							let t166 = add_r(x19, x21);
							let t167 = i3599c82b9108d51c(l, lid0, t121, x10, x17, x18, t166, x31);
							let t168 = i3599c82b9108d51c(l, lid0, t121, x10, x17, x18, x19, x31);
							let t169 = sub_r(t167, t168);
							let t170 = add_r(x29, t2);
							let t171 = splat(4u32.wrapping_mul(x31));
							let t172 = add_r(t170, t171);
							let t173: [uint32x4_t; 8] = lo(t172);
							let t174 = add64(x11, cat_w(t173, [Z; 8]));
							sta_u32(t174, t121, t169);
							let t175 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let t176: [uint32x4_t; 8] = lo(x29);
						let t177 = add64(x11, cat_w(t176, [Z; 8]));
						sta_u32(t177, t121, x22);
						let t178 = and_r(t121, x28);
						{
							let t179 = splat(x23);
							let t180 = add_r(x29, t179);
							let t181 = splat(384u32);
							let t182 = sub_r(t180, t181);
							let t183 = add64(x11, splat64(352u64));
							let t184: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
							let t185 = cat_w(lo(t182), [Z; 8]);
							sta_u64(t183, t178, t185);
						}
						let t186 = ceq_r(x24, t73);
						let t187 = and_r(t121, t186);
						{
							i8e42206bed4a0f81(l, lid0, t187, x11, x29);
						}
						x19 = add_r(x19, x21);
					}
					let t188 = and_r(t63, live);
					let t189 = x20;
					x20 = x20.wrapping_add(1u32);
					t63 = and_r(t63, live);
				}
			}
		}
	}
}

/// `consolidate_passes_inner`.
pub(super) unsafe fn iffb13146fea61e19(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [[Z; 8]; 4];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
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
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x11_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i3aa3db96d2048988(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 40);
		i8a70c7b332b09ca8(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
}

/// `clif_f16_first_child`.
pub(super) unsafe fn iffdcbc508123358a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ibfcc4d2f3eaba7c2(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = add_r(x2, t1);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

