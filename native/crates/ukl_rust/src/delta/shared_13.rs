//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
pub(super) unsafe fn ie32bc0c1b30dd40b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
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
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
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
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = id425ff3e4797edf5(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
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
						let t91 = i4b3b6dda770aa14e(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn ie4068659331451ca(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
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
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = ia14ed68f876b6214(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, 3u64 as u32);
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = and_r(live, t25);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i8b06bf4eea5a41e0(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = bic_r(live, t25);
	if any(&t27) {
		let t28 = add64(x0, x4);
		x48 = lda_u32(t28, t27);
		x10 = i2ff0ce83733b14a3(l, lid0, t27, x0, x4, x5, x6);
		let t29 = splat(4u32);
		let t30 = ceq_r(x48, t29);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r]));
		let t31 = cne_r(x49, t24);
		let t32 = and_r(t31, t27);
		if any(&t32) {
			let t33 = add64(x0, x10);
			x12 = lda_u32(t33, t27);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t34 = add64(x4, splat64(4u64));
			let t35 = add64(x0, t34);
			x14 = lda_u32(t35, t27);
			let t36 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t36[r]));
			let t37 = cne_r(x50, t24);
			let t38 = and_r(t37, t27);
			if any(&t38) {
				x51 = x13;
				x15 = x51;
			} else {
				let t39 = splat(18446744071562067968u64 as u32);
				let t40 = ceq_r(x14, t39);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
				let t41 = cne_r(x52, t24);
				let t42 = and_r(t41, t27);
				if any(&t42) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = add64(x4, x56);
					let t43 = add64(x0, x17);
					x57 = lda_u32(t43, t27);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					let mut t44 = t27;
					let mut t45 = [Z; 8];
					loop {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t44 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t44[r], t45[r]), t46[r]));
						if !any(&t44) { break; }
						let mut t47 = [Z; 8];
						let t48 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t48[r]));
						let t49 = cne_r(x61, t24);
						let t50 = and_r(t44, t49);
						if any(&t50) {
							x62 = sub_r(x19, x18);
							x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))));
							x64 = add_r(x18, x63);
							x65 = cat_w(lo(x64), [Z; 8]);
							x66 = shl64(x65, 3u64 as u32);
							x67 = add64(x17, x66);
							let t51 = add64(x67, splat64(8u64));
							let t52 = add64(x0, t51);
							x68 = lda_u32(t52, t50);
							let t53 = cle_r(x68, x6);
							x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t53[r]));
							x70 = add_r(x64, t21);
							let t54 = cne_r(x69, t24);
							let mut t55 = [Z; 8];
							let t56 = and_r(t50, t54);
							let t57 = bic_r(t50, t54);
							{
								t55 = bsl_r(t56, x70, t55);
							}
							{
								t55 = bsl_r(t57, x18, t55);
							}
							x71 = t55;
							let t58 = cne_r(x69, t24);
							let mut t59 = [Z; 8];
							let t60 = and_r(t50, t58);
							let t61 = bic_r(t50, t58);
							{
								t59 = bsl_r(t60, x19, t59);
							}
							{
								t59 = bsl_r(t61, x64, t59);
							}
							x72 = t59;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t50, x73, x18);
							x19 = bsl_r(t50, x74, x19);
							t47 = orr_r(t47, t50);
						}
						let t62 = bic_r(t44, t49);
						if any(&t62) {
							x75 = x18;
							x20 = bsl_r(t62, x75, x20);
							t45 = orr_r(t45, t62);
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, 3u64 as u32);
					x78 = add64(x17, x77);
					let t63 = add64(x78, splat64(4u64));
					let t64 = add64(x0, t63);
					x79 = lda_u32(t64, t27);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, 32u64 as u32);
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t65 = add64(x0, x10);
			x86 = lda_u64(t65, t27);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = bsl_w(t27, x88, x9);
	}
	res = x9;
	return res;
}

/// `phase_gone`.
pub(super) unsafe fn ie414f5fa2412c408(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [[Z; 8]; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = splat(24u32);
	let t10 = i6a38ceace40a3b1f(l, lid0, live, t4, t9, t6, t8);
	let t11 = splat(4u32);
	let t12 = mul_r(t11, x3);
	let t13 = add_r(t10, t12);
	let t14: [uint32x4_t; 8] = lo(t13);
	let t15 = add64(t2, cat_w(t14, [Z; 8]));
	x4 = lda_u32(t15, live);
	let t16 = ix_on(live, t0);
	let t17 = ld_u64(x1b as *const u8, t16, 64);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 64);
	let t20 = mul_r(t11, x4);
	let t21 = add_r(t19, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(t17, cat_w(t22, [Z; 8]));
	let t24 = lda_u32(t23, live);
	let t25 = i118dd0b923f7af33(l, lid0, live, x1b, x1i, t24);
	let t26 = iota(0u32);
	let t27 = ix_on(live, t26);
	x5_0 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t27, 24);
	let t28 = ix_on(live, t26);
	x5_16 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 24);
	let t29 = ix_on(live, t26);
	x5_20 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(20) as *const u8, t29, 24);
	x6 = sub_r(x3, x5_0);
	let t30 = cge_r(x6, x5_16);
	let t31 = and_r(live, t30);
	{
		live = bic_r(live, t31);
	}
	if any(&live) {
		let t32 = iaa2f8b4993a631b0(l, lid0, live, x2);
		let t33 = add_r(x5_20, x6);
		let t34 = ic44aa8fb11d12f43(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		ibd93bbbb58ddf3e7(l, lid0, live, x2, t32, t33, 0u32, t34);
		let t35 = iaa2f8b4993a631b0(l, lid0, live, x2);
		let t36 = add_r(x5_20, x6);
		let t37 = ix_on(live, t0);
		let t38 = ld_u64(x1b as *const u8, t37, 64);
		let t39 = ix_on(live, t0);
		let t40 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t39, 64);
		let t41 = mul_r(t11, x4);
		let t42 = add_r(t40, t41);
		let t43: [uint32x4_t; 8] = lo(t42);
		let t44 = add64(t38, cat_w(t43, [Z; 8]));
		let t45 = lda_u32(t44, live);
		let t46 = cat_w(lo(t45), [Z; 8]);
		ibd93bbbb58ddf3e7(l, lid0, live, x2, t35, t36, 1u32, t46);
	}
}

/// `clif_rows_get`.
pub(super) unsafe fn ie45b605ccaa7eb18(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x4, splat64(8u64));
	let t2 = add64(x0, t1);
	x7 = lda_u32(t2, live);
	x8 = if956984fe6f766a4(l, lid0, live, x0, x4, x6);
	x9 = ie4068659331451ca(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `consolidate_places_inner`.
pub(super) unsafe fn ie49a393361a94907(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t34 = ix_on(live, t14);
		let t35 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t36, 40);
		x14 = i6a38ceace40a3b1f(l, lid0, live, t33, t1, t35, t37);
		let t38 = ie56fccb7fd9ac568(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			ie414f5fa2412c408(l, lid0, t40, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t41 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t45 = mul_r(t43, t44);
		let t46 = clt_r(x9, t45);
		let t47 = and_r(live, t46);
		if any(&t47) {
			let t48 = i6ddc94641ac60ef4(l, lid0, t47, t10.as_ptr() as *const u8, 0u32, x12);
			i404358bd5fdb1f10(l, lid0, t47, x12, t31.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x14, x9);
		}
		let t49 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i6ddc94641ac60ef4(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x12);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56 = add_r(t54, t55);
		let t57 = mul_r(t51, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = i6ddc94641ac60ef4(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			iacdcfa3ce88a45d8(l, lid0, t59, x12, t31.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x14, x9);
		}
	}
}

/// `n_out`.
pub(super) unsafe fn ie56fccb7fd9ac568(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(0u64));
	res = lda_u32(t3, live);
	return res;
}

/// `same_cols`.
pub(super) unsafe fn ie5daeb82474b3ea7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: u32) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let t2 = splat64(arg0 as usize as u64);
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = i8dedf607697855fa(l, lid0, t0, t2, t3, x2, t4);
		let t6 = splat(x6);
		let t7 = i6f2b3e0d80838e58(l, lid0, t0, x3, x4, t6);
		let t8 = ne64(t5, t7);
		let t9 = and_r(t0, t8);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t0, live);
		let t12 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_reduce64`.
pub(super) unsafe fn ie67720e8fa58ae66(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		res = add64(x1, x2);
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: u64;
	if ((x0) == (1u32)) {
		let mut t1 = [Z; 16];
		let t2 = mvn_r(x3);
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		let t3 = words16(t1);
		t0 = { let j = 0usize; ((t3[32 + j] as u64) << 32 | t3[j] as u64) };
	} else {
		let mut t4 = [Z; 16];
		let t5 = mvn_r(x3);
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

/// `cache_slots`.
pub(super) unsafe fn ie69b0dc669609778(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(360u64));
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = [Z; 8];
	let t3 = ceq_r(x1, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_r(t5, t2, t4);
	}
	{
		let t7 = splat(24u32);
		let t8 = add_r(x1, t7);
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10 = add64(x0, cat_w(t9, [Z; 8]));
		let t11 = lda_u32(t10, t6);
		t4 = bsl_r(t6, t11, t4);
	}
	res = t4;
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn ie7e159e3d6d1440a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i2443bb40ad9ace9c(l, lid0, live, &mut (*x0), x1);
	let t1 = add64(t0, splat64(4u64));
	let t2 = add64((*x0)[2], t1);
	res = lda_u32(t2, live);
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn ie83c87d5f73a3933(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64));
		x3 = lda_u64(t3, t0);
		x4 = splat(x2);
		let mut t4 = t0;
		loop {
			let t5 = [Z; 8];
			let t6 = cgt_r(x4, t5);
			let t7 = splat(1u32);
			let t8 = sub_r(x4, t7);
			let t9 = splat(8u32);
			let t10 = mul_r(t9, t8);
			let t11 = splat(336u32);
			let t12 = add_r(t11, t10);
			let t13: [uint32x4_t; 8] = lo(t12);
			let t14 = add64(x0, cat_w(t13, [Z; 8]));
			let t15 = lda_u64(t14, t4);
			let t16 = lt64s(x3, t15);
			let t17 = and_r(t6, t16);
			t4 = and_r(t4, t17);
			if !any(&t4) { break; }
			let t18 = sub_r(x4, t7);
			let t19 = mul_r(t9, t18);
			let t20 = add_r(t11, t19);
			let t21: [uint32x4_t; 8] = lo(t20);
			let t22 = add64(x0, cat_w(t21, [Z; 8]));
			let t23 = lda_u64(t22, t4);
			let t24 = mul_r(t9, x4);
			let t25 = add_r(t11, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = add64(x0, cat_w(t26, [Z; 8]));
			sta_u64(t27, t4, t23);
			let t28 = and_r(t4, live);
			let t29 = x4;
			x4 = add_r(x4, t28);
		}
		let t30 = splat(8u32);
		let t31 = mul_r(t30, x4);
		let t32 = splat(336u32);
		let t33 = add_r(t32, t31);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u64(t35, t0, x3);
		let t36 = and_r(t0, live);
		let t37 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t38 = [Z; 8];
	x5 = t38;
	x6 = 0u32;
	let mut t39 = live;
	loop {
		let t40 = splat(x6);
		let t41 = clt_r(t40, x1);
		t39 = and_r(t39, t41);
		if !any(&t39) { break; }
		let t42 = ceq_r(x5, t38);
		let t43 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64));
		let t44 = lda_u64(t43, t39);
		let t45 = splat(1u32);
		let t46 = sub_r(x5, t45);
		let t47 = splat(8u32);
		let t48 = mul_r(t47, t46);
		let t49 = splat(336u32);
		let t50 = add_r(t49, t48);
		let t51: [uint32x4_t; 8] = lo(t50);
		let t52 = add64(x0, cat_w(t51, [Z; 8]));
		let t53 = lda_u64(t52, t39);
		let t54 = ne64(t44, t53);
		let t55 = orr_r(t42, t54);
		let t56 = and_r(t39, t55);
		{
			let t57 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64));
			let t58 = lda_u64(t57, t56);
			let t59 = x5;
			x5 = sub_r(x5, t56);
			let t60 = mul_r(t47, t59);
			let t61 = add_r(t49, t60);
			let t62: [uint32x4_t; 8] = lo(t61);
			let t63 = add64(x0, cat_w(t62, [Z; 8]));
			sta_u64(t63, t56, t58);
		}
		let t64 = and_r(t39, live);
		let t65 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t66 = splat(8u32);
	let t67 = mul_r(t66, x5);
	let t68 = splat(16u32);
	let t69 = add_r(t68, t67);
	let t70 = add64(x0, splat64(320u64));
	let t71 = cat_w(lo(t69), [Z; 8]);
	sta_u64(t70, live, t71);
	let t72 = add64(x0, splat64(328u64));
	let t73 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t72, live, t73);
	res = x5;
	return res;
}

/// `layer_kills_n`.
pub(super) unsafe fn ie83f27ef10b31955(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 64);
	let t3 = ic2b077ecb1c51c85(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 64);
	let t6 = i1078e0cef239de12(l, lid0, live, t5);
	res = sub_r(t3, t6);
	return res;
}

/// `consolidate_ranges_items_n`.
pub(super) unsafe fn ie8c1796761910231(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = i37147ea1b8c0618a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = splat(8u32);
		let t18 = add_r(t16, t17);
		let t19 = iab5d927c3ba020ce(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = ib0396d47fde2d2b9(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t23 = mul_r(t21, t22);
		let t24: [uint32x4_t; 8];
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
				let t32 = ibb1e9e852539f5e6(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = ibb1e9e852539f5e6(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
}

/// `text_next`.
pub(super) unsafe fn ie96371191be9633e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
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
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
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
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = id425ff3e4797edf5(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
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
						let t91 = ide90d29e6158533c(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `clif_f16_start`.
pub(super) unsafe fn iea268badb71c9ebe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i29ccffc0360ec9ae(l, lid0, live, x0, x1, x2);
	let t1 = add64(x1, splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t2 = lda_u32(t1, live);
	res = idbca84e620c455c9(l, lid0, live, t0, t2);
	return res;
}

/// `merge_ranks_items_inner`.
pub(super) unsafe fn iead419d991cb2eca(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ic999daf45b702203(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_total`.
pub(super) unsafe fn iead9292dbfbad927(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(400u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	res = lda_u32(t5, live);
	return res;
}

/// `clif_rows_put`.
pub(super) unsafe fn ieaec32f5e63ca428(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: u32, x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x24, mut x27] = [[Z; 8]; 13];
	let [mut x5, mut x8, mut x10, mut x25] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x5 = t0;
	let t1 = [Z; 8];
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
	let t2 = add64(x5, splat64(4u64));
	let t3 = add64(x0, t2);
	x12 = lda_u32(t3, live);
	let t4 = add64(x5, splat64(20u64));
	let t5 = add64(x0, t4);
	x13 = lda_u32(t5, live);
	let t6 = clt_r(x6, x12);
	x14 = core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r]));
	let t7 = splat(x7);
	let t8 = clt_r(t7, x13);
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r]));
	let t9 = and_r(x14, x15);
	x16 = core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255)));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x16, t10);
	let t12 = and_r(live, t11);
	{
		x10 = ie26f2a456880baa1(l, lid0, t12, x0, x5, x6, x7);
		x17 = idab1f123b88f6f46(l, lid0, t12, x0, x5, x7);
		let t13 = splat(4u32);
		let t14 = ceq_r(x17, t13);
		x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
		let t15 = cne_r(x18, t10);
		let t16 = and_r(t12, t15);
		{
			x19 = lo(x8);
			let t17 = cat_w(lo(x19), [Z; 8]);
			i8de11a3731a0650b(l, lid0, t16, x0, x10, t17);
			x20 = 1u32;
			x21 = x20;
			let t18 = splat(x21);
			x11 = bsl_r(t16, t18, x11);
		}
		let t19 = bic_r(t12, t15);
		{
			ie32a17c0cf5855fb(l, lid0, t19, x0, x10, x8);
			x22 = 1u32;
			x23 = x22;
			let t20 = splat(x23);
			x11 = bsl_r(t19, t20, x11);
		}
		x24 = x11;
		x9 = bsl_r(t12, x24, x9);
	}
	let t21 = bic_r(live, t11);
	{
		x25 = add64(x5, splat64(16u64));
		x26 = 1u32;
		x27 = idbe370f3b6c5d225(l, lid0, t21, x0, x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t22 = splat(x29);
		x9 = bsl_r(t21, t22, x9);
	}
	res = x9;
	return res;
}

/// `consolidate_ranges_inner`.
pub(super) unsafe fn ieaf271d94d1d2e72(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t32 = i37147ea1b8c0618a(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = splat(8u32);
		let t34 = add_r(t32, t33);
		let t35 = clt_r(x9, t34);
		let t36 = and_r(live, t35);
		if any(&t36) {
			let t37 = i37147ea1b8c0618a(l, lid0, t36, t10.as_ptr() as *const u8, 0u32);
			let t38 = i76642e1212a216b0(l, lid0, t36, x12, t37);
			i1e7806a7109bae46(l, lid0, t36, x12, t31.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t43 = mul_r(t41, t42);
		let t44 = clt_r(x9, t43);
		let t45 = and_r(live, t44);
		if any(&t45) {
			let t46 = i6ddc94641ac60ef4(l, lid0, t45, t10.as_ptr() as *const u8, 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t51, 40);
			let t53 = i6a38ceace40a3b1f(l, lid0, t45, t48, t1, t50, t52);
			i61a4ab9dbc0417b7(l, lid0, t45, x12, t31.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn ieb162d47ba1d908c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i4a5c203b89451891(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rr_entry`.
pub(super) unsafe fn ieb6d3a8d5de32425(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = iabfdc80c732a2e90(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(336u32);
	let t5 = add_r(t4, t3);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64((*x0)[3], cat_w(t6, [Z; 8]));
	res = lda_u32(t7, live);
	return res;
}

/// `sk_label_put`.
pub(super) unsafe fn iecbbfb99eacc73b5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = eq64(x2, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		return;
	}
	if4555f1281b9309e(l, lid0, live, x0);
	x3 = i880402cd137ea4d1(l, lid0, live, x0, x1);
	let t2 = add64(x0, splat64(18768u64));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t5 = cat_w(t3, t4);
	let t6 = add64(t2, t5);
	let t7 = add64(t6, splat64(0u64.wrapping_mul(8u64)));
	let t8 = lda_u64(t7, live);
	let t9 = eq64(t8, splat64((-1i64) as u64));
	let t10 = and_r(t9, live);
	if any(&t10) {
		let t11 = add64(x0, splat64(56u64));
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = add64(t12, splat64(1u64));
		sta_u64(t11, live, t14);
	}
	let t15 = add64(x0, splat64(18768u64));
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t18 = cat_w(t16, t17);
	let t19 = add64(t15, t18);
	let t20 = add64(t19, splat64(0u64.wrapping_mul(8u64)));
	sta_u64(t20, live, x1);
	let t21 = add64(x0, splat64(18768u64));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t24 = cat_w(t22, t23);
	let t25 = add64(t21, t24);
	let t26 = add64(t25, splat64(1u64.wrapping_mul(8u64)));
	sta_u64(t26, live, x2);
	let t27 = add64(x0, splat64(64u64));
	let t28 = lda_u64(t27, live);
	let t29 = mul64(x2, x2);
	let t30 = add64(t28, t29);
	sta_u64(t27, live, t30);
}

/// `merge_open_items_inner`.
pub(super) unsafe fn iecd77dbc4ed2ced5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i291fcd6d68aff8a7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `replace_rows_replace_items_inner`.
pub(super) unsafe fn ied7077b4e1f1e054(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i8e7fe2974c3147a1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `src_place`.
pub(super) unsafe fn ied7df2d9c43006f8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
				let t37 = iad5db1410d14d40a(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `merge_rowsout_items_n`.
pub(super) unsafe fn ied9e93a19c28e202(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = ie56fccb7fd9ac568(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = iab5d927c3ba020ce(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = ib0396d47fde2d2b9(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = mul_r(t19, t20);
		let t22: [uint32x4_t; 8];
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
				let t30 = ibb1e9e852539f5e6(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs8(t26);
		} else {
			t22 = ibb1e9e852539f5e6(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `merge_xpasses_again_inner`.
pub(super) unsafe fn ief34f40c328e9a8c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						t6 = ic1bcbe92aa148037(l, lid0, live, x9);
					}
					if t6 {
						i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i8d382bc7c714ad09(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
								let t28 = ica0a42d226bc1bfc(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = ica0a42d226bc1bfc(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `ix_rank`.
pub(super) unsafe fn ief4d86cd1634e6ba(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
			let t13 = i5626d438853a3372(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `state_owner`.
pub(super) unsafe fn ieff43c33fdf05b36(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = if51009644a07d42b(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t0, t8);
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t9, t10);
			let t13 = bic_r(t9, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = bic_r(live, t9);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn if074713336959d4d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = if3d55957e08392f8(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn if0b0801aa195c8a5(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `digest_before`.
pub(super) unsafe fn if0cfaf88a002c376(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = ie56fccb7fd9ac568(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = and_r(live, t0);
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8 = add_r(x3, t7);
		let t9 = splat(1u32);
		let t10 = sub_r(t8, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6)));
		let t12 = splat(8u32);
		let t13 = mul_r(t12, t11);
		let t14 = add_r(t6, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t4, cat_w(t15, [Z; 8]));
		let t17 = lda_u64(t16, t1);
		res = bsl_w(t1, t17, res);
		live = bic_r(live, t1);
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 40);
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6)));
		let t24 = splat(8u32);
		let t25 = mul_r(t24, t23);
		let t26 = add_r(t22, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t20, cat_w(t27, [Z; 8]));
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 40);
		let t34 = mul_r(t24, x2);
		let t35 = add_r(t33, t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37 = add64(t31, cat_w(t36, [Z; 8]));
		let t38 = lda_u64(t37, live);
		let t39 = add64(t29, t38);
		res = bsl_w(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_utf8`.
pub(super) unsafe fn if15ce04588e60a18(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let t3 = bits(&t2);
		if t3 != 0 {
		    let j = 31 - t3.leading_zeros() as usize;
		    (x1 as *mut u32).write_unaligned(words8(x0)[j]);
		}
		let t4 = splat(1u32);
		res = bsl_r(t2, t4, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t5 = splat(2048u32);
		let t6 = clt_r(x0, t5);
		let t7 = and_r(live, t6);
		if any(&t7) {
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
			let t9 = splat(192u32);
			let t10 = orr_r(t9, t8);
			let t11 = splat(63u32);
			let t12 = and_r(x0, t11);
			let t13 = orr_r(t0, t12);
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32((8u32 & 31) as i32)));
			let t15 = orr_r(t10, t14);
			let t16 = bits(&t7);
			if t16 != 0 {
			    let j = 31 - t16.leading_zeros() as usize;
			    (x1 as *mut u32).write_unaligned(words8(t15)[j]);
			}
			let t17 = splat(2u32);
			res = bsl_r(t7, t17, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t18 = splat(65536u32);
			let t19 = clt_r(x0, t18);
			let t20 = and_r(live, t19);
			if any(&t20) {
				let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t22 = splat(224u32);
				let t23 = orr_r(t22, t21);
				let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t25 = splat(63u32);
				let t26 = and_r(t24, t25);
				let t27 = orr_r(t0, t26);
				let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t29 = orr_r(t23, t28);
				let t30 = and_r(x0, t25);
				let t31 = orr_r(t0, t30);
				let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t33 = orr_r(t29, t32);
				let t34 = bits(&t20);
				if t34 != 0 {
				    let j = 31 - t34.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t33)[j]);
				}
				let t35 = splat(3u32);
				res = bsl_r(t20, t35, res);
				live = bic_r(live, t20);
			}
			if any(&live) {
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32))));
				let t37 = splat(240u32);
				let t38 = orr_r(t37, t36);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t40 = splat(63u32);
				let t41 = and_r(t39, t40);
				let t42 = orr_r(t0, t41);
				let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t44 = orr_r(t38, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t46 = and_r(t45, t40);
				let t47 = orr_r(t0, t46);
				let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t49 = orr_r(t44, t48);
				let t50 = and_r(x0, t40);
				let t51 = orr_r(t0, t50);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((24u32 & 31) as i32)));
				let t53 = orr_r(t49, t52);
				let t54 = bits(&live);
				if t54 != 0 {
				    let j = 31 - t54.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t53)[j]);
				}
				let t55 = splat(4u32);
				res = bsl_r(live, t55, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_in`.
pub(super) unsafe fn if16703491b7286e9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [[Z; 8]; 2];
	let mut x3_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x3_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x3_0, live);
	let t1 = [Z; 8];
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

/// `merge_place_items_inner`.
pub(super) unsafe fn if18827d0a4cef374(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i55599eeb4cb6640b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `kill_place_pass`.
pub(super) unsafe fn if20c5e367a162b43(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i6a38ceace40a3b1f(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = id5fcfd5716d0cda2(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x7);
	let t4 = add_r(x8, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x3, cat_w(t5, [Z; 8]));
	let t7 = lda_u32(t6, live);
	let t8 = add64(x1, splat64(x2 as u64));
	let t9 = lda_u32(t8, live);
	let t10 = i5ee3bc83b8c5f56a(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `killed_above`.
pub(super) unsafe fn if288d29527766310(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = i29e7d52b0c9a98f5(l, lid0, t0, x0b.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x0i, x2, x3);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn if2cc235908ee8de0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i6b9511ad03272fe4(l, lid0, live, x0, x1, x2);
	let t1 = i0b071a6115a4409a(l, lid0, live, x0, t0);
	res = ia580ce1596de9844(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `state_owner`.
pub(super) unsafe fn if30d67b226376580(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = i0b071a6115a4409a(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t0, t8);
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t9, t10);
			let t13 = bic_r(t9, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = bic_r(live, t9);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `rows_init`.
pub(super) unsafe fn if32a6dfe7a8f5db0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !any(&t2) { break; }
		let t3 = add64(x3, splat64((x6 as u64).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, live);
		let t5 = splat(255u32);
		let t6 = and_r(t4, t5);
		let t7 = splat(x6.wrapping_mul(776u32));
		let t8 = add_r(x2, t7);
		let t9 = [Z; 8];
		let t10 = add_r(t8, t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = add64(x0, cat_w(t11, [Z; 8]));
		sta_u32(t12, live, t6);
		let t13 = add64(x3, splat64((x6 as u64).wrapping_mul(4u64)));
		let t14 = lda_u32(t13, live);
		let t15 = splat(65540u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = [Z; 8];
		let t18 = and_r(live, t16);
		let t19 = bic_r(live, t16);
		{
			let t20 = splat((-2147483648i32) as u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = splat(0i32 as u32);
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = splat(x6.wrapping_mul(776u32));
		let t23 = add_r(x2, t22);
		let t24 = splat(4u32);
		let t25 = add_r(t23, t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27 = add64(x0, cat_w(t26, [Z; 8]));
		sta_u32(t27, live, t17);
		let t28 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t29 = splat(8u32);
	let t30 = add_r(x1, t29);
	let t31: [uint32x4_t; 8] = lo(t30);
	let t32 = add64(x0, cat_w(t31, [Z; 8]));
	let t33 = splat(x5);
	sta_u32(t32, live, t33);
	let t34 = splat(20u32);
	let t35 = add_r(x1, t34);
	let t36: [uint32x4_t; 8] = lo(t35);
	let t37 = add64(x0, cat_w(t36, [Z; 8]));
	sta_u32(t37, live, x4);
	let t38 = splat(24u32);
	let t39 = add_r(x1, t38);
	ia2549c4e53cfee81(l, lid0, live, x0, t39, x2, x4, 8u32);
}

/// `phase_seal`.
pub(super) unsafe fn if35a0477ac3a971c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	x4 = lda_u32(t3, live);
	let t4 = [Z; 8];
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		let t7 = i4e4e6f6e3f5f1a18(l, lid0, t6, x2);
		let t8 = if77a290e38ab83ec(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = iaa2f8b4993a631b0(l, lid0, t6, x2);
		let t10 = if77a290e38ab83ec(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = add64(x2, splat64(360u64));
		sta_u32(t11, t6, x5);
		let t12 = add64(x2, splat64(364u64));
		sta_u32(t12, t6, x6);
		let t13 = i73c98f8400ee4390(l, lid0, t6, x2);
		let t14 = if77a290e38ab83ec(l, lid0, t6, x2, t13);
		let t15 = add64(x2, splat64(368u64));
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = add64(t17, splat64(40u64));
		let t19 = lda_u64(t18, t6);
		let t20 = add64(x2, splat64(376u64));
		sta_u64(t20, t6, t19);
		let t21 = add64(x2, splat64(332u64));
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = and_r(t23, live);
	if any(&t24) {
		return;
	}
	let t25 = add64(x3, splat64(320u64));
	let t26 = splat64(48u64);
	sta_u64(t25, live, t26);
	let t27 = add64(x3, splat64(328u64));
	let t28 = cat_w(lo(x4), [Z; 8]);
	sta_u64(t27, live, t28);
	let t29 = ie56fccb7fd9ac568(l, lid0, live, x1b, x1i);
	let t30 = add64(x3, splat64(336u64));
	let t31 = cat_w(lo(t29), [Z; 8]);
	sta_u64(t30, live, t31);
	let t32 = add64(x3, splat64(344u64));
	let t33 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t32, live, t33);
	let t34 = add64(x3, splat64(352u64));
	let t35 = cat_w(lo(x6), [Z; 8]);
	sta_u64(t34, live, t35);
	let t36 = ceq_r(x4, t4);
	let mut t37 = [Z; 16];
	let t38 = and_r(live, t36);
	let t39 = bic_r(live, t36);
	if any(&t38) {
		let t40 = iota(x0i);
		let t41 = ix_on(t38, t40);
		let t42 = ld_u64(x0b as *const u8, t41, 40);
		let t43 = ix_on(t38, t40);
		let t44 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 40);
		let t45: [uint32x4_t; 8] = lo(x5);
		let t46: [uint32x4_t; 8] = lo(x6);
		let t47 = add64(cat_w(t45, [Z; 8]), cat_w(t46, [Z; 8]));
		let t48: [uint32x4_t; 16];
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
				let t58 = i880979151cf7c5e4(l, lid0, splat(u32::MAX), t55, t56, t57);
				t53[j] = vgetq_lane_u32::<0>(t58[0]);
				t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
			}
			t48 = regs16(t53);
		} else {
			t48 = i880979151cf7c5e4(l, lid0, t38, t42, t44, t47);
		}
		t37 = bsl_w(t38, t48, t37);
	}
	{
		let t59 = splat64(0u64);
		t37 = bsl_w(t39, t59, t37);
	}
	let t60 = add64(x3, splat64(360u64));
	sta_u64(t60, live, t37);
}

/// `sort_items`.
pub(super) unsafe fn if3a2125d3980dbcb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i858d8907d8ca3f36(l, lid0, live, x0b, x0i);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = [Z; 8];
		return res;
	}
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = add64(t5, splat64(8u64));
	let t7 = [Z; 8];
	sta_u32(t6, live, t7);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b as *const u8, t8, 64);
	let t10 = splat(12u32);
	i72f69729d9d58a91(l, lid0, live, t9, t10);
	let t11 = ix_on(live, t3);
	let t12 = ld_u64(x1b as *const u8, t11, 64);
	let t13 = splat(24u32);
	i72f69729d9d58a91(l, lid0, live, t12, t13);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = splat(32u32);
	i72f69729d9d58a91(l, lid0, live, t15, t16);
	let t17 = iota(x0i);
	let t18 = ix_on(live, t17);
	res = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t18, 40);
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn if3baf779d656b2d7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i46b7728c362f5ae5(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `ukl_tg_exclusive_sum`.
pub(super) unsafe fn if3c3d359972b271b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [[Z; 8]; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = [Z; 8];
		let t0 = iota(x4);
		x9 = i3def9b6c775f05a1(l, lid0, live, x0, t0, &mut x8);
		x7_0 = sub_r(x9, x0);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 32];
		let t2 = words8(x7_0);
		let t3 = words8(x7_4);
		for j in 0..32 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..32 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i032d5952352d95bb(l, lid0, live, x0, t4);
	let t5 = splat(31u32);
	let t6 = ceq_r(t4, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x10)[j]);
		}
	}
	if0b0801aa195c8a5(l, lid0, live);
	if ((x6) <= (32u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		if any(&t12) {
			let mut t14: [uint32x4_t; 8];
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = [vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4)), vld1q_u32(t15.add(8)), vld1q_u32(t15.add(12)), vld1q_u32(t15.add(16)), vld1q_u32(t15.add(20)), vld1q_u32(t15.add(24)), vld1q_u32(t15.add(28))];
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = [Z; 8];
				let t19 = words8(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = [Z; 8];
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i032d5952352d95bb(l, lid0, live, x11, t4);
		let t21 = sub_r(x12, x11);
		let t22 = splat(x5);
		let t23 = i352c8798ba7c159f(l, lid0, live, t21, t22);
		let t24 = add_r(t23, x10);
		x7_0 = sub_r(t24, x0);
		x7_4 = i352c8798ba7c159f(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = [Z; 8];
		let t27 = ceq_r(t25, t26);
		let t28 = and_r(live, t27);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		if0b0801aa195c8a5(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = add_r(t30, x10);
		x7_0 = sub_r(t31, x0);
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	if0b0801aa195c8a5(l, lid0, live);
	let mut t32 = [[0u8; 8]; 32];
	let t33 = words8(x7_0);
	let t34 = words8(x7_4);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn if3d55957e08392f8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x1, splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	res = lda_u32(t0, live);
	return res;
}

/// `merge_places_items_inner`.
pub(super) unsafe fn if3e2cbec5cad4ba6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i3fd7df8e158fb239(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_pass_docs_inner`.
pub(super) unsafe fn if40264f062381078(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x22, mut x24, mut x25] = [[Z; 8]; 6];
	let [mut x15, mut x16, mut x17] = [[Z; 16]; 3];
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
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = id3009ad437822de7(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i194ab0d987a8a6a5(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = i17587a25461bf575(l, lid0, splat(u32::MAX), x16);
	let t23 = i59c243a4c5a3bb09(l, lid0, splat(u32::MAX), x18);
	let t24 = cat_w(lo(t23), [Z; 8]);
	let t25 = iad46648e97b560da(l, lid0, splat(u32::MAX), arg5, 2u32, t24);
	if !(t25) {
		return;
	}
	let t26 = ceq_r(x13, t0);
	let t27 = iota(x9);
	let t28 = ceq_r(t27, t0);
	let t29 = and_r(t26, t28);
	if any(&t29) {
		let t30 = splat64(arg0 as usize as u64);
		let t31 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = id3009ad437822de7(l, lid0, t29, t30, t31);
		let t33 = i543ae7f06b45c27e(l, lid0, t29, t32);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t34 = iaa4b86f446625564(l, lid0, t29, x17);
			let t35 = splat(3u32);
			let t36 = sub_r(t34, t35);
			let t37 = splat(x20);
			let t38 = add_r(t36, t37);
			let t39 = i818e22e34af1cf2a(l, lid0, t29, x17, t38);
			let t40 = i735310ba0bae4931(l, lid0, t29, t39.as_ptr() as *const u8, 0u32);
			x22 = i0883355b7418d6d3(l, lid0, t29, t33.as_ptr() as *const u8, 0u32, t39.as_ptr() as *const u8, 0u32, t40);
			let t41 = splat(4294967295u32);
			let t42 = ceq_r(x22, t41);
			let mut t43 = [Z; 8];
			let t44 = and_r(t29, t42);
			let t45 = bic_r(t29, t42);
			{
				t43 = bsl_r(t44, t0, t43);
			}
			{
				t43 = bsl_r(t45, x22, t43);
			}
			let t46 = add64(x15, splat64(384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64));
			let t47: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
			sta_u32(t46, t29, t43);
			let t48 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t49 = ic482bcf76e85d769(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = ib5c3af579cb3caf0(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t50 = live;
	loop {
		let t51 = iota(x26);
		let t52 = clt_r(t51, x25);
		t50 = and_r(t50, t52);
		if !any(&t50) { break; }
		let t53 = iota(0u32);
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(168)));
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(168)));
		let t56 = cat_w(lo(t54), lo(t55));
		let t57 = add64(splat64((t49.as_ptr() as *const u8) as usize as u64), t56);
		let t58 = cat_w(lo(t57), hi(t57));
		let t59 = ia8e8b2c07fe28eda(l, lid0, t50, t58, t51);
		let mut t60 = [Z; 8];
		let t61 = and_r(t50, t59);
		let t62 = bic_r(t50, t59);
		{
			let t63 = splat(1u32);
			t60 = bsl_r(t61, t63, t60);
		}
		{
			t60 = bsl_r(t62, t0, t60);
		}
		let t64 = add_r(x24, t60);
		x24 = bsl_r(t50, t64, x24);
		let t65 = and_r(t50, live);
		x26 = x26.wrapping_add(x10);
	}
	let t66 = ie19aa9177d8b4751(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t66);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t67 = ceq_r(t27, t0);
		let t68 = and_r(live, t67);
		{
			let t69 = splat(4u32);
			let t70 = mul_r(t69, x13);
			let t71 = splat(400u32);
			let t72 = add_r(t71, t70);
			let t73: [uint32x4_t; 8] = lo(t72);
			let t74 = add64(x15, cat_w(t73, [Z; 8]));
			sta_u32(t74, t68, x24);
		}
	}
}

/// `layer_part`.
pub(super) unsafe fn if40f2a8125b1217b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 4160);
	x2 = i1078e0cef239de12(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 4160);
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
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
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
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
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

/// `sw_of`.
pub(super) unsafe fn if446697f461d4b94(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 40]; 32] {
	let mut x3_36: u32 = 0;
	let [mut x4, mut x5, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [[Z; 8]; 9];
	let mut x3_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = addrs_w(x3_0, live);
	let t1 = splat(320u32);
	let t2 = i81b42a042f551a86(l, lid0, live, t1);
	let t3 = splat(4194304u32);
	x4 = add_r(t2, t3);
	let t4 = splat(64u32);
	let t5 = add_r(x1, t4);
	let t6 = splat(1u32);
	let t7 = sub_r(t5, t6);
	x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6)));
	x3_8 = x4;
	let t8 = splat(8u32);
	let t9 = mul_r(t8, x1);
	let t10 = add_r(x4, t9);
	x4 = i81b42a042f551a86(l, lid0, live, t10);
	x3_12 = x4;
	let t11 = add_r(x5, t6);
	let t12 = mul_r(t8, t11);
	let t13 = add_r(x4, t12);
	x4 = i81b42a042f551a86(l, lid0, live, t13);
	x3_16 = x4;
	let t14 = i98bc97cce9a713d0(l, lid0, live, x1);
	let t15 = splat(16u32);
	let t16 = mul_r(t15, t14);
	let t17 = add_r(x4, t16);
	x4 = i81b42a042f551a86(l, lid0, live, t17);
	x3_20 = x4;
	let t18 = mul_r(t8, x2);
	let t19 = add_r(x4, t18);
	x4 = i81b42a042f551a86(l, lid0, live, t19);
	x3_24 = x4;
	let t20 = splat(4u32);
	let t21 = mul_r(t20, x2);
	let t22 = add_r(x4, t21);
	x4 = i81b42a042f551a86(l, lid0, live, t22);
	x3_28 = x4;
	let t23 = mul_r(t20, x2);
	let t24 = add_r(x4, t23);
	x4 = i81b42a042f551a86(l, lid0, live, t24);
	x3_32 = x4;
	let mut t25 = [[0u8; 40]; 32];
	let t26 = words16(x3_0);
	let t27 = words8(x3_8);
	let t28 = words8(x3_12);
	let t29 = words8(x3_16);
	let t30 = words8(x3_20);
	let t31 = words8(x3_24);
	let t32 = words8(x3_28);
	let t33 = words8(x3_32);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t30[j]); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

