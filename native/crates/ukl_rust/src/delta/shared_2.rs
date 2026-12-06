//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
pub(super) unsafe fn i06ea902436709e22(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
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
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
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
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ibaef8ffa532c78a1(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i07563fa947a53de0(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `atoms_word`.
#[inline]
pub(super) unsafe fn i0770a6795668aa05(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
pub(super) unsafe fn i07894f43a3499c32(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let mut t2: u32 = 0;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `ch_first2`.
pub(super) unsafe fn i07b820e996130f9a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>, x3: R<4>) -> R<2> {
	let mut x4 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x1) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i56a767b4ec2b84cf(l, lid0, live, x0, x1, 0u32, x2, 1u32, x3);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	res = i57f635dfcafdb72d(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	return res;
}

/// `enc_field_bits`.
pub(super) unsafe fn i07bd4dba42bff4f4(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `wv_xbound`.
pub(super) unsafe fn i07beee6bc9bf96d3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = idc3cf5cbac5185e1(l, lid0, live, x0b, x0i, x1);
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = splat(12u32);
	let t4 = x1 + t3;
	let t5: R<2> = lo(t4);
	let t6 = t2 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = splat(536870912u32);
	let t9 = t7 & t8;
	let t10 = Z2;
	let t11 = ceq_r(t9, t10);
	let t12 = live & t11;
	{
		res = bsl_r(t12, x2, res);
		live = live & !t12;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 144);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x1);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = i781c451ddbdf025e(l, lid0, live, t14, x1);
		}
		let t22 = splat(2u32);
		let t23 = ceq_r(t15, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			let t27 = t22 * x2;
			t24 = bsl_r(t25, t27, t24);
		}
		{
			let t28 = splat(1u32);
			let t29 = x2 + t28;
			t24 = bsl_r(t26, t29, t24);
		}
		res = bsl_r(live, t24, res);
		live = live & !live;
	}
	res
}

/// `ch_agg_result`.
pub(super) unsafe fn i07d4fc492c7088af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>, x3: R<4>, x4: R<4>) -> R<2> {
	let mut x5 = [[0u8; 208]; 8];
	let [mut x6, mut x7] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ic2501c0538e846b5(l, lid0, live, x0, x2, x3);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x6 = i57f635dfcafdb72d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x6, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		let t6 = splat64(x1 as usize as u64);
		let t7 = i0384e824da11eec9(l, lid0, t2, x0, t6, x6);
		let t8 = !t7;
		let t9 = t2 & t8;
		if any(&t9) {
			t5 = t5 | t9;
		}
		let t10: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t10) {
			let t11 = i13051206617fb895(l, lid0, t10, x0, x6);
			let t12 = splat64(((-1i32) as i64) as u64);
			let t13 = splat64(((-1i32) as i64) as u64);
			x7 = ie1c1eedb49888e82(l, lid0, t10, x0, x2, x3, t11, t12, t13);
			let t14 = cne_r(x7, t3);
			let t15 = t10 & t14;
			let mut t16: R<2> = t14;
			if any(&t15) {
				let t17 = cat_w(lo(x7), Z2);
				let t18 = ic09a6fd44be45b2f(l, lid0, t15, x0, x2, t17, &mut x8);
				let t19 = splat(1u32);
				let t20 = ceq_r(t18, t19);
				t16 = bsl_r(t15, t20, t16);
			}
			let t21 = eq64(x8, x4);
			let t22 = t16 & t21;
			let t23 = t10 & t22;
			{
				let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t23, t24, res);
				live = live & !t23;
			}
		}
		let t25 = t2 & live;
		let t26 = i57f635dfcafdb72d(l, lid0, t25, x5.as_mut_ptr() as *const u8, 0u32);
		x6 = bsl_r(t25, t26, x6);
		t2 = t2 & live;
	}
	if any(&live) {
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `cands_of`.
pub(super) unsafe fn i08007d7c799f00d3(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [u8; 24] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: bool = false;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 24] = [0u8; 24];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = a1;
	x4 = 0u32;
	loop {
		let mut t0: bool = x3 != 4294967295u32;
		if t0 {
			t0 = x3 != a0;
		}
		if !t0 { break; }
		let t1 = i73e42819266dde6d(l, lid0, splat(u32::MAX), arg0, x3);
		let t2 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t1.as_ptr());
		x4 = x4.wrapping_add(t2);
		x3 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	let mut t3: bool = a0 == 4294967295u32;
	if !t3 {
		t3 = x3 != a0;
	}
	x2_20 = t3;
	let t4: u32;
	if x2_20 {
		let t5: u32;
		if ((x2_8) > (x2_12)) {
			t5 = x2_8;
		} else {
			t5 = x2_12;
		}
		t4 = t5;
	} else {
		t4 = x2_12.wrapping_sub(x2_8).wrapping_add(x4);
	}
	x2_16 = t4;
	let mut t6 = [0u8; 24];
	(t6.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t6.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t6.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t6.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t6.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t6.as_mut_ptr().add(20) as *mut bool).write_unaligned(x2_20);
	(t6.as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21);
	(t6.as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22);
	res = (t6.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `wv_kernel`.
pub(super) unsafe fn i082896c51fd76e0a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(7u32);
		let t7 = ceq_r(x0, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			let t11 = splat(1u32);
			t8 = bsl_r(t9, t11, t8);
		}
		{
			let t12 = splat(8u32);
			let t13 = ceq_r(x0, t12);
			let mut t14 = Z2;
			let t15 = t10 & t13;
			let t16 = t10 & !t13;
			{
				let t17 = splat(6u32);
				t14 = bsl_r(t15, t17, t14);
			}
			{
				t14 = bsl_r(t16, x0, t14);
			}
			t8 = bsl_r(t10, t14, t8);
		}
		t2 = bsl_r(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `replace_rows_header_inner`.
pub(super) unsafe fn i08297e06bc79c72f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13: *const u8 = t12.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			i45fa684c90fd0cc6(l, lid0, live, t11, t13);
			let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wv_xv`.
pub(super) unsafe fn i083d26d69c25d1b4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = ia1359a0fdae0f49b(l, lid0, live, x1, x2);
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3: R<2> = lo(x3);
	let t4 = t2 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = splat(1u32);
	let t7 = ceq_r(t5, t6);
	let t8 = live & t7;
	if any(&t8) {
		let t9 = ix_on(t8, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 144);
		let t11 = ix_on(t8, t0);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 144);
		let t13 = ix_on(t8, t0);
		let t14 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t13, 144);
		let t15 = ix_on(t8, t0);
		let t16 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t15, 144);
		let t17 = ix_on(t8, t0);
		let t18 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t17, 144);
		let t19: R<2>;
		let t20 = bits(&t8);
		if t20.count_ones() <= 2 {
			let t21 = words2(x2);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ib88a51519cfe81f0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = regs2(t22);
		} else {
			t19 = i195cf32365e8d2ea(l, lid0, t8, x0b, x0i, x2);
		}
		let t25 = i475c2383d8ba51d9(l, lid0, t8, t10, t12, t14, t16, t18, t19);
		res = bsl_w(t8, t25, res);
		live = live & !t8;
	}
	if any(&live) {
		let t26 = i41534be9a6b1ec31(l, lid0, live, x0b, x0i, x3);
		res = bsl_w(live, t26, res);
		live = live & !live;
	}
	res
}

/// `own_row`.
pub(super) unsafe fn i0844feb087392b53(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z2; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t3, 80);
	let t5 = ceq_r(t2, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, live);
		let t12 = Z2;
		let t13 = ceq_r(t11, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t15, 80);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t17, 80);
				let t19 = clt_r(x3, t18);
				t16 = t16 & t19;
				if !any(&t16) { break; }
				let t20 = i180df1d65b89d347(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21 = t16 & t20;
				{
					res = bsl_r(t21, x3, res);
					live = live & !t21;
				}
				let t22 = t16 & live;
				let t23 = splat(1u32);
				let t24 = x3 + t23;
				let t25 = x3;
				x3 = t24;
				t16 = t16 & live;
			}
			let t26 = t14 & live;
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = bsl_r(t26, t27, res);
				live = live & !t26;
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 80);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 80);
			let t32: R<2>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let t34 = words4(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, 112u32, 8u32);
					t35[j] = t37;
				}
				t32 = regs2(t35);
			} else {
				let t38 = splat(112u32);
				t32 = i1c43e472eaa43ec5(l, lid0, live, t31, t38, 8u32);
			}
			let t39: R<2> = lo(t32);
			x4 = t29 + cat_w(t39, Z2);
			let t40 = addrs_w(x4, live);
			let t41 = x4 + splat64(0u64);
			let t42: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t43 = x4 + splat64(4u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(4u64 as u64 as usize));
			let t45 = ldj_u32(|j| (t44[j] as *const u8) as *const u8);
			let t46 = cne_r(t45, t12);
			let t47 = live & t46;
			if any(&t47) {
				let t48 = x4 + splat64(8u64);
				let t49: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t49[j] as *const u8) as *const u8);
				x7 = ie4a0f46a45b6f16d(l, lid0, t47, x0b, x0i, x2, x6);
				let t50 = ix_on(t47, t0);
				x8 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t50, 80);
				let t51 = ix_on(t47, t0);
				x9 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t51, 80);
				let mut t52 = t47;
				loop {
					let t53 = clt_r(x8, x9);
					t52 = t52 & t53;
					if !any(&t52) { break; }
					let t54 = x8 + x9;
					x10 = R(core::array::from_fn(|r| vshlq_u32(t54[r], vdupq_n_s32(-1))));
					let t55 = id32b86ce211559fa(l, lid0, t52, x1b, x1i, x10, x6);
					let t56 = lt64s(t55, x7);
					let t57 = t52 & t56;
					{
						let t58 = splat(1u32);
						let t59 = x10 + t58;
						x8 = bsl_r(t57, t59, x8);
					}
					let t60 = t52 & !t56;
					{
						x9 = bsl_r(t60, x10, x9);
					}
				}
				let mut t61 = t47;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t62, 80);
					let t64 = clt_r(x8, t63);
					let t65 = t61 & t64;
					let mut t66: R<2> = t64;
					if any(&t65) {
						let t67 = id32b86ce211559fa(l, lid0, t65, x1b, x1i, x8, x6);
						let t68 = eq64(t67, x7);
						t66 = bsl_r(t65, t68, t66);
					}
					t61 = t61 & t66;
					if !any(&t61) { break; }
					let t69 = i180df1d65b89d347(l, lid0, t61, x0b, x0i, x1b, x1i, x8, x2);
					let t70 = t61 & t69;
					{
						res = bsl_r(t70, x8, res);
						live = live & !t70;
					}
					let t71 = t61 & live;
					let t72 = splat(1u32);
					let t73 = x8 + t72;
					let t74 = x8;
					x8 = t73;
					t61 = t61 & live;
				}
				let t75 = t47 & live;
				if any(&t75) {
					let t76 = splat(4294967295u32);
					res = bsl_r(t75, t76, res);
					live = live & !t75;
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t77 = live;
				loop {
					let t78 = splat(x12);
					let t79 = clt_r(t78, x5);
					t77 = t77 & t79;
					if !any(&t77) { break; }
					let t80 = ix_on(t77, t0);
					let t81 = ld_u64(x1b as *const u8, t80, 80);
					let t82 = x4 + splat64(8u64);
					let t83: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
					let t84 = t82 + splat64(2u32.wrapping_mul(x12) as u64);
					let t85: [usize; 8] = core::array::from_fn(|j| t83[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t86 = ldj_u16(|j| (t85[j] as *const u8) as *const u8);
					let t87 = ie4a0f46a45b6f16d(l, lid0, t77, x0b, x0i, x2, t86);
					let t88: R<4>;
					let t89 = bits(&t77);
					if t89.count_ones() <= 2 {
						let t90 = words4(t81);
						let t91 = words4(x11);
						let t92 = words4(t87);
						let mut t93 = [0u32; 16];
						let mut t94 = t89;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, 0u32, (t91[8 + j] as u64) << 32 | t91[j] as u64, (t92[8 + j] as u64) << 32 | t92[j] as u64);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[8 + j] = (t96 >> 32) as u32;
						}
						t88 = regs4(t93);
					} else {
						t88 = icc0936314fd6ce59(l, lid0, t77, t81, 0u32, x11, t87);
					}
					x11 = bsl_w(t77, t88, x11);
					let t97 = t77 & live;
					let t98 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t99 = ix_on(live, t0);
				let t100 = ld_u64(x1b as *const u8, t99, 80);
				let t101: R<4>;
				let t102 = bits(&live);
				if t102.count_ones() <= 2 {
					let t103 = words4(t100);
					let t104 = words4(x11);
					let mut t105 = [0u32; 16];
					let mut t106 = t102;
					while t106 != 0 {
						let j = t106.trailing_zeros() as usize;
						t106 &= t106 - 1;
						let t107 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, 0u32, 0u32, (t104[8 + j] as u64) << 32 | t104[j] as u64);
						let t108: u64 = t107;
						t105[j] = t108 as u32;
						t105[8 + j] = (t108 >> 32) as u32;
					}
					t101 = regs4(t105);
				} else {
					t101 = i121ee0d20bc50bf1(l, lid0, live, t100, 0u32, 0u32, x11);
				}
				x13 = t101;
				x14 = 0u32;
				let mut t109 = live;
				loop {
					let t110: R<2> = lo(x13);
					let t111 = splat(x14);
					let t112 = clt_r(t111, t110);
					t109 = t109 & t112;
					if !any(&t109) { break; }
					let t113 = ix_on(t109, t0);
					let t114 = ld_u64(x1b as *const u8, t113, 80);
					let t115 = shr64(x13, 32u64 as u32);
					let t116: R<2> = lo(t115);
					let t117 = splat(x14);
					let t118 = t116 + t117;
					let t119: R<2>;
					let t120 = bits(&t109);
					if t120.count_ones() <= 2 {
						let t121 = words4(t114);
						let t122 = words2(t118);
						let mut t123 = [0u32; 8];
						let mut t124 = t120;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, 0u32, 0u32, t122[j]);
							t123[j] = t125;
						}
						t119 = regs2(t123);
					} else {
						t119 = i45359ba2581b44fa(l, lid0, t109, t114, 0u32, t12, t118);
					}
					x15 = t119;
					let t126 = i180df1d65b89d347(l, lid0, t109, x0b, x0i, x1b, x1i, x15, x2);
					let t127 = t109 & t126;
					{
						res = bsl_r(t127, x15, res);
						live = live & !t127;
					}
					let t128 = t109 & live;
					let t129 = x14;
					x14 = x14.wrapping_add(1u32);
					t109 = t109 & live;
				}
				if any(&live) {
					let t130 = splat(4294967295u32);
					res = bsl_r(live, t130, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `wave_semi_count_items_inner`.
pub(super) unsafe fn i08520b3fdd6f31d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ie20bbb39a8cbf658(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie20bbb39a8cbf658(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `wv_held_in`.
pub(super) unsafe fn i085c362a2c90aa67(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3: R<2>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x2);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			t3 = i398b978bd722342d(l, lid0, live, x1, x2);
		}
		let t9 = i4f7da1564dd5b663(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = words2(live);
		for j in 0..8 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t11 = i57f635dfcafdb72d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `wv_hole`.
pub(super) unsafe fn i086009866102a0b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x4: u32 = 0;
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i1b770397930c0f71(l, lid0, live, x0);
	let t0 = Z2;
	x3 = i3440cf059c1b5924(l, lid0, live, x0, x1, t0);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = 4294967295u32;
		} else {
			t4 = 0u32;
		}
		let t5 = splat(4u32.wrapping_mul(x4));
		let t6 = x3 + t5;
		let t7: R<2> = lo(t6);
		let t8 = x0 + cat_w(t7, Z2);
		let t9 = splat(t4);
		sta_u32(t8, t1, t9);
		let t10 = t1 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `wv_scans`.
pub(super) unsafe fn i086fb20c1506afcf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x2, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	x2 = ld_u32(x0 as *const u8, t0, 1);
	let t1 = splat(1u32);
	let t2 = cne_r(x2, t1);
	let t3 = splat(2u32);
	let t4 = cne_r(x2, t3);
	let t5 = t2 & t4;
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i64766a7a4af7cd88(l, lid0, t6, t14, x1);
		}
		let t15 = splat(255u32);
		let t16 = cne_r(t8, t15);
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = live & !t7;
	let mut t18: R<2> = t7;
	if any(&t17) {
		let t19: R<2>;
		let t20 = bits(&t17);
		if t20.count_ones() <= 2 {
			let t21 = words2(x1);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x0, t21[j]);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			t19 = i781c451ddbdf025e(l, lid0, t17, t25, x1);
		}
		let t26 = ceq_r(t19, t3);
		t18 = bsl_r(t17, t26, t18);
	}
	let t27 = live & t18;
	{
		let t28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t27, t28, res);
		live = live & !t27;
	}
	if any(&live) {
		x3 = 0u32;
		let t29: R<2>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = words2(x1);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x0, t31[j]);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x0 as usize as u64);
			t29 = icbe997ebadc373c4(l, lid0, live, t35, x1);
		}
		x4 = t29;
		let mut t36 = live;
		loop {
			let t37 = splat(x3);
			let t38 = clt_r(t37, x4);
			t36 = t36 & t38;
			if !any(&t36) { break; }
			let t39: R<2>;
			let t40 = bits(&t36);
			if t40.count_ones() <= 2 {
				let t41 = words2(x1);
				let mut t42 = [0u32; 8];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = i810d499c41928af9(l, lid0, splat(u32::MAX), t41[j], x3);
					t42[j] = t44;
				}
				t39 = regs2(t42);
			} else {
				let t45 = splat(x3);
				t39 = ia1359a0fdae0f49b(l, lid0, t36, x1, t45);
			}
			let t46 = ix_on(t36, t39);
			x5 = ld_u32(x0 as *const u8, t46, 1);
			let t47 = ceq_r(x5, t3);
			let t48 = splat(4u32);
			let t49 = ceq_r(x5, t48);
			let t50 = t47 | t49;
			let t51 = splat(5u32);
			let t52 = ceq_r(x5, t51);
			let t53 = t50 | t52;
			let t54 = t36 & t53;
			{
				let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = live & !t54;
			}
			let t56 = t36 & live;
			let t57 = x3;
			x3 = x3.wrapping_add(1u32);
			t36 = t36 & live;
		}
		if any(&live) {
			let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t58, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_varint`.
pub(super) unsafe fn i08719beb2fe0c168(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if x2 < 64u32 { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x3 = i1553032534d0b7f9(l, lid0, t1, x0b, x0i);
		let t3 = splat(127u32);
		let t4 = x3 & t3;
		let t5: R<2> = lo(t4);
		let t6 = shl64(cat_w(t5, Z2), (x2 as u64) as u32);
		x1 = x1 | t6;
		let t7 = splat(128u32);
		let t8 = x3 & t7;
		let t9 = Z2;
		let t10 = ceq_r(t8, t9);
		let t11 = t1 & t10;
		{
			res = bsl_w(t11, x1, res);
			live = live & !t11;
		}
		let t12 = t1 & live;
		x2 = x2.wrapping_add(7u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t13 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t14 = iota(x0i);
		let t15 = words2(t14);
		stj_u8(live, t13, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t15[j] as usize * 24));
		res = bsl_w(live, t0, res);
		live = live & !live;
	}
	res
}

/// `wn_nearer`.
#[inline]
pub(super) unsafe fn i088676441a878bd2(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0: i32;
	if ((x0) == (3u32)) {
		t0 = (x1 < x2) as i32;
	} else {
		t0 = (x1 > x2) as i32;
	}
	res = t0 != 0;
	return res;
}

/// `member_kill`.
pub(super) unsafe fn i089ce51093cd66fe(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3 = [[0u8; 208]; 8];
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = i155e2e3d3c310fd2(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2 = t1 + x2;
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = iafb2cfadabd7f763(l, lid0, live, t3, t2, t4);
		res = lo(t5);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = ic2cfa652d24348c0(l, lid0, live, t6, x2);
	let t8 = !t7;
	let t9 = live & !t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = regs2(t14);
		} else {
			t11 = i3cb15ad2945a3dbc(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t11[r]), vreinterpretq_s32_u32(t17[r]))));
		t10 = bsl_r(t9, t18, t10);
	}
	let t19 = live & t10;
	{
		let t20 = splat(4294967295u32);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i7996ad7e2c104741(l, lid0, live, x0, t21, t6, x2, t22);
		let t24 = words2(live);
		for j in 0..8 { if t24[j] != 0 { core::ptr::copy(((t23.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x4 = i57f635dfcafdb72d(l, lid0, live, x3.as_mut_ptr() as *const u8, 0u32);
		let mut t25 = live;
		loop {
			let t26 = splat(4294967295u32);
			let t27 = cne_r(x4, t26);
			t25 = t25 & t27;
			if !any(&t25) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t28 = t25;
			loop {
				let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[r])));
				t28 = t28 & t29;
				if !any(&t28) { break; }
				let t30 = splat(x6);
				let t31 = i7a129ee4ae12ad9c(l, lid0, t28, (x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t30);
				let t32: R<4>;
				let t33 = bits(&t28);
				if t33.count_ones() <= 2 {
					let t34 = words2(x2);
					let mut t35 = [0u32; 16];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a2, t34[j], x6);
						let t38: u64 = t37 as u64;
						t35[j] = t38 as u32;
						t35[8 + j] = (t38 >> 32) as u32;
					}
					t32 = regs4(t35);
				} else {
					let t39 = splat(x6);
					t32 = i1c5ec8f209decd30(l, lid0, t28, t6, x2, t39);
				}
				let t40 = eq64(t31, t32);
				x5 = bsl_r(t28, t40, x5);
				let t41 = t28 & live;
				let t42 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t43 = t25 & x5;
			{
				res = bsl_r(t43, x4, res);
				live = live & !t43;
			}
			let t44 = t25 & live;
			x4 = i57f635dfcafdb72d(l, lid0, t44, x3.as_mut_ptr() as *const u8, 0u32);
			t25 = t25 & live;
		}
		if any(&live) {
			let t45 = splat(4294967295u32);
			res = bsl_r(live, t45, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_loc_src`.
#[inline]
pub(super) unsafe fn i08a8dcbf66ebc119(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t1 = splat(255u32);
	res = t0 & t1;
	return res;
}

/// `n_out`.
#[inline]
pub(super) unsafe fn i09079509f58307b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_tg_sum`.
pub(super) unsafe fn i095ce40603a4dd25(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i67b9bdc4ea8e86ce(l, lid0, live, x0);
		return res;
	}
	x7 = i67b9bdc4ea8e86ce(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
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
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t8 = words2(x8);
				t8[j] = x8_j as u32;
				x8 = regs2(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = t4 & t11;
		if !any(&t4) { break; }
		let mut t12: R<2>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z2;
			let t17 = words2(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = x8 + t12;
		x8 = bsl_r(t4, t18, x8);
		let t19 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i67b9bdc4ea8e86ce(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `i128_lt`.
pub(super) unsafe fn i0992d01d30a7ee9e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 88);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 88);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn i09ae6b003498f218(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = i9cbdf4098a24124e(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `wave_head_settle_items_inner`.
pub(super) unsafe fn i0a210019d9fd2f19(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i8e130cc70f0c6372(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8e130cc70f0c6372(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `wv_ezero`.
pub(super) unsafe fn i0a4045147b774674(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = icbe997ebadc373c4(l, lid0, live, t2, x1);
	let t4 = splat(1u32);
	x2 = t3 - t4;
	let t5 = i2a6e4b0d30a15954(l, lid0, live, x0b, x0i, x1, x2);
	let t6 = !t5;
	let t7 = live & !t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9 = i083d26d69c25d1b4(l, lid0, t7, x0b, x0i, x1, x2);
		let t10 = eq64(t9, splat64(0i64 as u64));
		t8 = bsl_r(t7, t10, t8);
	}
	res = t8;
	return res;
}

/// `ch_recursive`.
#[inline]
pub(super) unsafe fn i0a4169423253b678(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x4 = idf71b49ab0a8f5b6(l, lid0, live, x0, x2, x3);
	res = i4ad3bd43ee4dd093(l, lid0, live, x0, x1, x2, x4, x4);
	return res;
}

/// `runs_first`.
#[inline]
pub(super) unsafe fn i0a4d444644e35857(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i72350347cc867eff(l, lid0, live, x0);
	let t1 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	let t2 = icb00ca30815f117c(l, lid0, live, t0.wrapping_add((t1 as u64).wrapping_mul(4u64) as usize));
	res = t2 == x1.wrapping_add(1u32);
	return res;
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn i0a4e63736ece0b4f(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64(11400714819323198485u64);
	let t1 = shr64(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}

/// `wv_windowed_chain`.
#[inline]
pub(super) unsafe fn i0a554864780dbe76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(4294967295u32);
	let t2 = iff65a2ae1240dfca(l, lid0, live, t0, x1, t1);
	res = i967fdf03d8304e3e(l, lid0, live, x0, t2);
	return res;
}

/// `probe_of_cols`.
pub(super) unsafe fn i0a6950b44ca07f8c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<4>, x5: R<2>) -> [[u8; 208]; 8] {
	let mut x6 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = ib9cfc5f245b6f12e(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t3[j] as usize * 208));
	let t4 = words2(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = words2(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = words2(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words2(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `order_fences_items_n`.
pub(super) unsafe fn i0ade1cf382c99876(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_112: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_112;
	}
	res = t1;
	return res;
}

/// `ch_head`.
#[inline]
pub(super) unsafe fn i0ae0b7a31a7cd734(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (18446744073709551615u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x0 as u32;
	}
	res = t0;
	return res;
}

/// `delta_sort_again`.
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `rr_child`.
pub(super) unsafe fn i0b010f8b7f2bb112(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i8c3dee87bf7742df(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words2(x3);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), x0, t5[j]);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat64(x0 as usize as u64);
			t3 = ifba2ebb051417312(l, lid0, t0, t9, x3);
		}
		let t10 = splat(x2);
		let t11 = ceq_r(t3, t10);
		let t12 = t0 & t11;
		{
			res = bsl_r(t12, x3, res);
			live = live & !t12;
		}
		let t13 = t0 & live;
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words2(x3);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), x0, x1, t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t14 = regs2(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x1);
			t14 = i2ee9ccd76df894b7(l, lid0, t13, t20, t21, x3);
		}
		x3 = t14;
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `merge_pscan_inner`.
pub(super) unsafe fn i0b33c9df147100b9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = i7f6576c8cc8f6078(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic988f166beb94338(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	ie6dc338a1aad12d7(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `ukl_tg_exclusive_max`.
pub(super) unsafe fn i0b37bc2e7fa0b135(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), x7, x8);
		let t0 = cgt_r(x9, x7);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3 = cge_r(t1, t2);
		let t4 = t3 & t0;
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z2;
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			x10 = bsl_r(t8, t6, x10);
		}
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(7u32);
		let t11 = ceq_r(t9, t10);
		let t12 = live & t11;
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x7)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (arg8.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17 = cgt_r(t16, x10);
	let mut t18 = Z2;
	let t19 = !t17;
	{
		let t20 = splat(x11);
		t18 = bsl_r(t17, t20, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 8];
	let t22 = words2(x15_0);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `shape_ix_key`.
pub(super) unsafe fn i0b6ba7e4077188ea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	x4 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = 0u32;
	loop {
		if !(x5 < x4) { break; }
		(x2.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x3.wrapping_add(8u32).wrapping_add(x5) as u64) as usize) as *const u8).read_unaligned() as u32);
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wave_head_write_inner`.
pub(super) unsafe fn i0b7638f71eea1fb6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x27: [R<2>; 6] = [Z2; 6];
	let mut x41 = [[0u8; 208]; 8];
	let mut x63 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x50: u32 = 0;
	let mut x55: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x67: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x42, mut x43, mut x44, mut x51, mut x56, mut x60, mut x61, mut x62, mut x65] = [Z2; 23];
	let [mut x32, mut x33, mut x37, mut x40, mut x45, mut x46, mut x47, mut x49, mut x52, mut x53, mut x54, mut x57, mut x64, mut x66] = [Z4; 14];
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x17[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = splat(6u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = i6c3538c2df6a1f50(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = i31378e0e537297e9(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ieff45cb2eb5b3c2b(l, lid0, live, x21);
			let t20 = !t19;
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z2;
				let t24 = i3440cf059c1b5924(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = iff65a2ae1240dfca(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = x17 & t29;
				let t30 = splat64(x11 as usize as u64);
				x24 = icbe997ebadc373c4(l, lid0, live, t30, x22);
				let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ibd9704073a446717(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36 = t35 + x21;
				let t37 = splat64(x14 as usize as u64);
				x26 = i8012ae76150c141c(l, lid0, live, t37, t36);
				let t38 = i967fdf03d8304e3e(l, lid0, live, x11, x22);
				let t39 = live & t38;
				if any(&t39) {
					let t40 = t34.as_ptr();
					x28 = i175ce45ddd11eeee(l, lid0, t39, arg0, x11, x12, x13, x14, t40, x15, x16, t0, x18, x19, &mut x27);
					let t41 = splat(4294967295u32);
					let t42 = ceq_r(x28, t41);
					let t43 = t39 & t42;
					{
						live = live & !t43;
					}
					let t44 = t39 & live;
					if any(&t44) {
						let t45 = x27[1];
						let t46 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
						let t47 = i134d6677b6fd3570(l, lid0, t44, x16, x28, t45, t46, &mut x29, &mut x32, &mut x30, &mut x33, &mut x31);
						let t48: R<2>;
						let t49 = bits(&t44);
						if t49.count_ones() <= 2 {
							let t50 = words2(x28);
							let mut t51 = [0u32; 8];
							let mut t52 = t49;
							while t52 != 0 {
								let j = t52.trailing_zeros() as usize;
								t52 &= t52 - 1;
								let t53 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t50[j]);
								t51[j] = t53;
							}
							t48 = regs2(t51);
						} else {
							t48 = i5b5f1786a106057f(l, lid0, t44, x16, x28);
						}
						let t54 = splat(9u32);
						let t55 = x27[1] + t54;
						let t56 = splat(8u32);
						let t57 = t56 * t55;
						let t58 = t48 + t57;
						let t59 = ix_on(t44, t58);
						let t60 = ld_u64(x16 as *const u8, t59, 1);
						x34 = lo(t60);
						let t61: R<2>;
						let t62 = bits(&t44);
						if t62.count_ones() <= 2 {
							let t63 = words2(x28);
							let mut t64 = [0u32; 8];
							let mut t65 = t62;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t63[j]);
								t64[j] = t66;
							}
							t61 = regs2(t64);
						} else {
							t61 = i5b5f1786a106057f(l, lid0, t44, x16, x28);
						}
						x35 = t61;
						let t67: R<2>;
						let t68 = bits(&t44);
						if t68.count_ones() <= 2 {
							let t69 = words2(x28);
							let mut t70 = [0u32; 8];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t69[j]);
								t70[j] = t72;
							}
							t67 = regs2(t70);
						} else {
							t67 = i5b5f1786a106057f(l, lid0, t44, x16, x28);
						}
						let t73 = splat(10u32);
						let t74 = x27[1] + t73;
						let t75 = t56 * t74;
						let t76 = t67 + t75;
						let t77 = ix_on(t44, t76);
						let t78 = ld_u64(x16 as *const u8, t77, 1);
						x36 = lo(t78);
						let t79 = cne_r(x34, t29);
						let t80 = x29 | x30;
						let t81 = t79 & t80;
						let t82 = t44 & t81;
						if any(&t82) {
							let t83 = splat(5u32);
							let t84 = t83 + x27[4];
							let t85 = ix_on(t82, t84);
							let t86 = arg1 as *const u32;
							let mut t87 = Z2;
							let t88 = words2(t85);
							t87 = ldj_u32(|j| t86.add(t88[j] as usize) as *const u8);
							let t89: R<4>;
							let t90 = bits(&t82);
							if t90.count_ones() <= 2 {
								let t91 = words2(t87);
								let mut t92 = [0u32; 16];
								let mut t93 = t90;
								while t93 != 0 {
									let j = t93.trailing_zeros() as usize;
									t93 &= t93 - 1;
									let t94 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t91[j]);
									let t95: u64 = t94 as usize as u64;
									t92[j] = t95 as u32;
									t92[8 + j] = (t95 >> 32) as u32;
								}
								t89 = regs4(t92);
							} else {
								let t96 = splat64(arg0 as usize as u64);
								t89 = i09ae6b003498f218(l, lid0, t82, t96, t87);
							}
							x37 = t89;
							let t97 = addrs_w(x37, t82);
							x38 = 0u32;
							loop {
								if !(x38 < 2u32) { break; }
								let mut t98 = Z2;
								let t99: R<2>;
								if ((x38) == (0u32)) {
									t99 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x29[r])));
								} else {
									t99 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x30[r])));
								}
								let t100 = tst_r(t99, t99);
								let t101 = !t100;
								let t102 = t82 & t101;
								if any(&t102) {
									t98 = t98 | t102;
								}
								let t103: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t82[r], live[r]), t98[r])));
								if any(&t103) {
									x39 = 0u32;
									let mut t104 = t103;
									loop {
										let t105 = splat(x39);
										let t106 = clt_r(t105, x27[1]);
										t104 = t104 & t106;
										if !any(&t104) { break; }
										let t107 = splat(8u32.wrapping_mul(x39));
										let t108 = x35 + t107;
										let t109 = ix_on(t104, t108);
										let t110 = ld_u64(x16 as *const u8, t109, 1);
										let t111 = bits(&t104);
										if t111.count_ones() <= 2 {
											let t112 = words4(x37);
											let t113 = words2(x34);
											let t114 = words4(t110);
											let mut t115 = t111;
											while t115 != 0 {
												let j = t115.trailing_zeros() as usize;
												t115 &= t115 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t113[j], x39, ((t114[8 + j] as u64) << 32 | t114[j] as u64) as i64);
											}
										} else {
											let t116 = splat(x39);
											i7c9459bd73b0d288(l, lid0, t104, x37, x34, t116, t110);
										}
										let t117 = t104 & live;
										let t118 = x39;
										x39 = x39.wrapping_add(1u32);
									}
									let t119: R<4>;
									if ((x38) == (0u32)) {
										t119 = x32;
									} else {
										t119 = x33;
									}
									let t120 = bits(&t103);
									if t120.count_ones() <= 2 {
										let t121 = words4(x37);
										let t122 = words2(x34);
										let t123 = words2(x27[1]);
										let t124 = words4(t119);
										let mut t125 = t120;
										while t125 != 0 {
											let j = t125.trailing_zeros() as usize;
											t125 &= t125 - 1;
											ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], t123[j], ((t124[8 + j] as u64) << 32 | t124[j] as u64) as i64);
										}
									} else {
										i7c9459bd73b0d288(l, lid0, t103, x37, x34, x27[1], t119);
									}
									let t126: i32;
									if ((x38) == (0u32)) {
										t126 = -1i32;
									} else {
										t126 = 1i32;
									}
									let t127 = splat(t126 as u32);
									ibb48788fdacf9211(l, lid0, t103, x37, x34, t127);
									let t128 = x34;
									x34 = x34 - t103;
								}
								let t129 = x38;
								x38 = x38.wrapping_add(1u32);
							}
						}
						let t130 = cne_r(x36, t29);
						let t131 = x31 & t130;
						let t132 = t44 & t131;
						if any(&t132) {
							let t133: R<4>;
							let t134 = bits(&t132);
							if t134.count_ones() <= 2 {
								let mut t135 = [0u32; 16];
								let mut t136 = t134;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t138: u64 = t137 as usize as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t133 = regs4(t135);
							} else {
								let t139 = if760e5411abc21d8(l, lid0, t132, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t133 = splat64(t139 as usize as u64);
							}
							x40 = t133;
							let t140 = addrs_w(x40, t132);
							let t141: R<2>;
							let t142 = bits(&t132);
							if t142.count_ones() <= 2 {
								let t143 = words2(x27[3]);
								let mut t144 = [0u32; 8];
								let mut t145 = t142;
								while t145 != 0 {
									let j = t145.trailing_zeros() as usize;
									t145 &= t145 - 1;
									let t146 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t143[j], 2u32);
									t144[j] = t146;
								}
								t141 = regs2(t144);
							} else {
								let t147 = splat64(x14 as usize as u64);
								t141 = iac98e9ce7091c25a(l, lid0, t132, t147, x27[3], 2u32);
							}
							let t148 = i4f7da1564dd5b663(l, lid0, t132, arg0, t141, x16, x35, x27[1]);
							let t149 = words2(t132);
							for j in 0..8 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t150 = t56 * x36;
							let t151 = t150 + t23;
							let t152 = splat(4u32);
							let t153 = t152 * t151;
							let t154 = splat(480u32);
							let t155 = t154 + t153;
							let t156: R<2> = lo(t155);
							let t157 = x40 + cat_w(t156, Z2);
							sta_u32(t157, t132, x27[3]);
							let t158 = i4e5e18e2fe9aab18(l, lid0, t132, x41.as_mut_ptr() as *const u8, 0u32);
							let t159 = t56 * x36;
							let t160 = splat(1u32);
							let t161 = t159 + t160;
							let t162 = t152 * t161;
							let t163 = t154 + t162;
							let t164: R<2> = lo(t163);
							let t165 = x40 + cat_w(t164, Z2);
							sta_u32(t165, t132, t158);
							let t166 = t56 * x36;
							let t167 = splat(2u32);
							let t168 = t166 + t167;
							let t169 = t152 * t168;
							let t170 = t154 + t169;
							let t171: R<2> = lo(t170);
							let t172 = x40 + cat_w(t171, Z2);
							sta_u32(t172, t132, t23);
							let t173 = t56 * x36;
							let t174 = t173 + t12;
							let t175 = t152 * t174;
							let t176 = t154 + t175;
							let t177: R<2> = lo(t176);
							let t178 = x40 + cat_w(t177, Z2);
							sta_u32(t178, t132, t29);
							let t179 = t56 * x36;
							let t180 = t179 + t152;
							let t181 = t152 * t180;
							let t182 = t154 + t181;
							let t183: R<2> = lo(t182);
							let t184 = x40 + cat_w(t183, Z2);
							sta_u32(t184, t132, t23);
							let t185 = t56 * x36;
							let t186 = splat(5u32);
							let t187 = t185 + t186;
							let t188 = t152 * t187;
							let t189 = t154 + t188;
							let t190: R<2> = lo(t189);
							let t191 = x40 + cat_w(t190, Z2);
							sta_u32(t191, t132, t56);
							let t192 = t56 * x36;
							let t193 = t192 + t16;
							let t194 = t152 * t193;
							let t195 = t154 + t194;
							let t196: R<2> = lo(t195);
							let t197 = x40 + cat_w(t196, Z2);
							sta_u32(t197, t132, t23);
							let t198 = t56 * x36;
							let t199 = splat(7u32);
							let t200 = t198 + t199;
							let t201 = t152 * t200;
							let t202 = t154 + t201;
							let t203: R<2> = lo(t202);
							let t204 = x40 + cat_w(t203, Z2);
							sta_u32(t204, t132, t23);
						}
						live = live & !t44;
					}
				}
				if any(&live) {
					let t205 = ib8b2640ec058dfff(l, lid0, live, x11, x22);
					let t206 = live & t205;
					if any(&t206) {
						x42 = i5d07a69785aa9cb7(l, lid0, t206, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
						let t207 = splat(1u32);
						x43 = x24 - t207;
						let t208 = splat(4294967295u32);
						let t209 = ceq_r(x42, t208);
						let t210 = ceq_r(x23, t29);
						let t211 = t209 | t210;
						let t212 = splat(268435454u32);
						let t213 = ceq_r(x23, t212);
						let t214 = t211 | t213;
						let t215 = t206 & t214;
						{
							live = live & !t215;
						}
						let t216 = t206 & live;
						if any(&t216) {
							let t217: R<2>;
							let t218 = bits(&t216);
							if t218.count_ones() <= 2 {
								let t219 = words2(x42);
								let mut t220 = [0u32; 8];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x16, t219[j]);
									t220[j] = t222;
								}
								t217 = regs2(t220);
							} else {
								t217 = i398b978bd722342d(l, lid0, t216, x16, x42);
							}
							x44 = t217;
							let t223 = splat(8u32);
							let t224 = t223 * x43;
							let t225 = x44 + t224;
							let t226 = ix_on(t216, t225);
							x45 = ld_u64(x16 as *const u8, t226, 1);
							let t227: R<4>;
							let t228 = bits(&t216);
							if t228.count_ones() <= 2 {
								let t229 = words2(x42);
								let mut t230 = [0u32; 16];
								let mut t231 = t228;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = ib6414780d23e81f7(l, lid0, splat(u32::MAX), x16, t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[8 + j] = (t233 >> 32) as u32;
								}
								t227 = regs4(t230);
							} else {
								t227 = i116a03d3368ed976(l, lid0, t216, x16, x42);
							}
							x46 = x45 + t227;
							let t234 = splat(5u32);
							let t235 = t234 + x21;
							let t236 = ix_on(t216, t235);
							let t237 = arg1 as *const u32;
							let mut t238 = Z2;
							let t239 = words2(t236);
							t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
							let t240: R<4>;
							let t241 = bits(&t216);
							if t241.count_ones() <= 2 {
								let t242 = words2(t238);
								let mut t243 = [0u32; 16];
								let mut t244 = t241;
								while t244 != 0 {
									let j = t244.trailing_zeros() as usize;
									t244 &= t244 - 1;
									let t245 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t242[j]);
									let t246: u64 = t245 as usize as u64;
									t243[j] = t246 as u32;
									t243[8 + j] = (t246 >> 32) as u32;
								}
								t240 = regs4(t243);
							} else {
								let t247 = splat64(arg0 as usize as u64);
								t240 = i09ae6b003498f218(l, lid0, t216, t247, t238);
							}
							x47 = t240;
							let t248 = addrs_w(x47, t216);
							x48 = 0u32;
							loop {
								if !(x48 < 2u32) { break; }
								let mut t249 = Z2;
								let t250: R<4>;
								if ((x48) == (0u32)) {
									t250 = x45;
								} else {
									t250 = x46;
								}
								x49 = t250;
								let t251 = eq64(x49, splat64(0i64 as u64));
								let t252 = t216 & t251;
								if any(&t252) {
									t249 = t249 | t252;
								}
								let t253: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t216[r], live[r]), t249[r])));
								if any(&t253) {
									x50 = 0u32;
									let mut t254 = t253;
									loop {
										let t255 = splat(x50);
										let t256 = clt_r(t255, x43);
										t254 = t254 & t256;
										if !any(&t254) { break; }
										let t257 = splat(8u32.wrapping_mul(x50));
										let t258 = x44 + t257;
										let t259 = ix_on(t254, t258);
										let t260 = ld_u64(x16 as *const u8, t259, 1);
										let t261 = bits(&t254);
										if t261.count_ones() <= 2 {
											let t262 = words4(x47);
											let t263 = words2(x23);
											let t264 = words4(t260);
											let mut t265 = t261;
											while t265 != 0 {
												let j = t265.trailing_zeros() as usize;
												t265 &= t265 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t262[8 + j] as u64) << 32 | t262[j] as u64) as usize as *const u8, t263[j], x50, ((t264[8 + j] as u64) << 32 | t264[j] as u64) as i64);
											}
										} else {
											let t266 = splat(x50);
											i7c9459bd73b0d288(l, lid0, t254, x47, x23, t266, t260);
										}
										let t267 = t254 & live;
										let t268 = x50;
										x50 = x50.wrapping_add(1u32);
									}
									let t269 = bits(&t253);
									if t269.count_ones() <= 2 {
										let t270 = words4(x47);
										let t271 = words2(x23);
										let t272 = words2(x43);
										let t273 = words4(x49);
										let mut t274 = t269;
										while t274 != 0 {
											let j = t274.trailing_zeros() as usize;
											t274 &= t274 - 1;
											ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t270[8 + j] as u64) << 32 | t270[j] as u64) as usize as *const u8, t271[j], t272[j], ((t273[8 + j] as u64) << 32 | t273[j] as u64) as i64);
										}
									} else {
										i7c9459bd73b0d288(l, lid0, t253, x47, x23, x43, x49);
									}
									let t275: i32;
									if ((x48) == (0u32)) {
										t275 = -1i32;
									} else {
										t275 = 1i32;
									}
									let t276 = splat(t275 as u32);
									ibb48788fdacf9211(l, lid0, t253, x47, x23, t276);
									let t277 = x23;
									x23 = x23 - t253;
								}
								let t278 = x48;
								x48 = x48.wrapping_add(1u32);
							}
							live = live & !t216;
						}
					}
					if any(&live) {
						let t279 = ifbe57e5b4724ae5a(l, lid0, live, x11, x14, x15, t0, x18);
						let t280 = splat(4294967295u32);
						let t281 = cne_r(t279, t280);
						let t282 = live & t281;
						if any(&t282) {
							x51 = ic6da54e81adcdc2d(l, lid0, t282, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
							let t283 = ceq_r(x51, t280);
							let t284 = t282 & t283;
							{
								live = live & !t284;
							}
							let t285 = t282 & live;
							if any(&t285) {
								let t286 = splat(4u32);
								let t287 = t286 * x51;
								let t288 = splat(2u32);
								let t289 = t287 + t288;
								let t290 = t286 * t289;
								let t291 = splat(384u32);
								let t292 = t291 + t290;
								let t293 = ix_on(t285, t292);
								let t294 = ld_u32(x16 as *const u8, t293, 1);
								x52 = cat_w(lo(t294), Z2);
								let t295 = t286 * x51;
								let t296 = splat(1u32);
								let t297 = t295 + t296;
								let t298 = t286 * t297;
								let t299 = t291 + t298;
								let t300 = ix_on(t285, t299);
								let t301 = ld_u32(x16 as *const u8, t300, 1);
								let t302 = sx64(t301);
								x53 = x52 + t302;
								let t303 = cne_r(x23, t29);
								let t304 = splat(268435454u32);
								let t305 = cne_r(x23, t304);
								let t306 = t303 & t305;
								let t307 = t285 & t306;
								if any(&t307) {
									let t308 = splat(5u32);
									let t309 = t308 + x21;
									let t310 = ix_on(t307, t309);
									let t311 = arg1 as *const u32;
									let mut t312 = Z2;
									let t313 = words2(t310);
									t312 = ldj_u32(|j| t311.add(t313[j] as usize) as *const u8);
									let t314: R<4>;
									let t315 = bits(&t307);
									if t315.count_ones() <= 2 {
										let t316 = words2(t312);
										let mut t317 = [0u32; 16];
										let mut t318 = t315;
										while t318 != 0 {
											let j = t318.trailing_zeros() as usize;
											t318 &= t318 - 1;
											let t319 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t316[j]);
											let t320: u64 = t319 as usize as u64;
											t317[j] = t320 as u32;
											t317[8 + j] = (t320 >> 32) as u32;
										}
										t314 = regs4(t317);
									} else {
										let t321 = splat64(arg0 as usize as u64);
										t314 = i09ae6b003498f218(l, lid0, t307, t321, t312);
									}
									x54 = t314;
									let t322 = addrs_w(x54, t307);
									x55 = 0u32;
									let mut t323 = t307;
									loop {
										let t324 = splat(x55);
										let t325 = clt_r(t324, x24);
										t323 = t323 & t325;
										if !any(&t323) { break; }
										let t326 = splat(x55);
										let t327 = i67ad9ae54794c913(l, lid0, t323, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t326);
										let t328 = bits(&t323);
										if t328.count_ones() <= 2 {
											let t329 = words4(x54);
											let t330 = words2(x23);
											let t331 = words4(t327);
											let mut t332 = t328;
											while t332 != 0 {
												let j = t332.trailing_zeros() as usize;
												t332 &= t332 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8, t330[j], x55, ((t331[8 + j] as u64) << 32 | t331[j] as u64) as i64);
											}
										} else {
											let t333 = splat(x55);
											i7c9459bd73b0d288(l, lid0, t323, x54, x23, t333, t327);
										}
										let t334 = t323 & live;
										let t335 = x55;
										x55 = x55.wrapping_add(1u32);
									}
									let t336 = t307 & x26;
									if any(&t336) {
										let t337 = i3e7ae9bdaaea7c17(l, lid0, t336, arg0, x11, x14, t34.as_ptr(), x15, x10);
										let t338 = bits(&t336);
										if t338.count_ones() <= 2 {
											let t339 = words4(x54);
											let t340 = words2(x23);
											let t341 = words2(x24);
											let t342 = words4(t337);
											let mut t343 = t338;
											while t343 != 0 {
												let j = t343.trailing_zeros() as usize;
												t343 &= t343 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t339[8 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j], t341[j], ((t342[8 + j] as u64) << 32 | t342[j] as u64) as i64);
											}
										} else {
											i7c9459bd73b0d288(l, lid0, t336, x54, x23, x24, t337);
										}
									}
									let t344 = eq64(x52, splat64(0i64 as u64));
									let mut t345 = Z2;
									let t346 = t307 & t344;
									let t347 = t307 & !t344;
									{
										let t348 = splat(1i32 as u32);
										t345 = bsl_r(t346, t348, t345);
									}
									{
										let t349 = splat((-1i32) as u32);
										t345 = bsl_r(t347, t349, t345);
									}
									ibb48788fdacf9211(l, lid0, t307, x54, x23, t345);
								}
								let t350 = t286 * x51;
								let t351 = t350 + t12;
								let t352 = t286 * t351;
								let t353 = t291 + t352;
								let t354 = ix_on(t285, t353);
								x56 = ld_u32(x16 as *const u8, t354, 1);
								let t355 = eq64(x52, x53);
								let t356 = ceq_r(x56, t29);
								let t357 = t355 | t356;
								let t358 = t285 & t357;
								{
									live = live & !t358;
								}
								let t359 = t285 & live;
								if any(&t359) {
									let t360: R<2>;
									let t361 = bits(&t359);
									if t361.count_ones() <= 2 {
										let mut t362 = [0u32; 8];
										let mut t363 = t361;
										while t363 != 0 {
											let j = t363.trailing_zeros() as usize;
											t363 &= t363 - 1;
											let t364 = i7c1f975cbe39cc75(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
											t362[j] = vgetq_lane_u32::<0>(t364[0]);
										}
										t360 = regs2(t362);
									} else {
										t360 = ic03a893f2489e7cb(l, lid0, t359, x11, x14, x15, x10, x18);
									}
									let t365 = splat(5u32);
									let t366 = t365 + t360;
									let t367 = ix_on(t359, t366);
									let t368 = arg1 as *const u32;
									let mut t369 = Z2;
									let t370 = words2(t367);
									t369 = ldj_u32(|j| t368.add(t370[j] as usize) as *const u8);
									let t371: R<4>;
									let t372 = bits(&t359);
									if t372.count_ones() <= 2 {
										let t373 = words2(t369);
										let mut t374 = [0u32; 16];
										let mut t375 = t372;
										while t375 != 0 {
											let j = t375.trailing_zeros() as usize;
											t375 &= t375 - 1;
											let t376 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t373[j]);
											let t377: u64 = t376 as usize as u64;
											t374[j] = t377 as u32;
											t374[8 + j] = (t377 >> 32) as u32;
										}
										t371 = regs4(t374);
									} else {
										let t378 = splat64(arg0 as usize as u64);
										t371 = i09ae6b003498f218(l, lid0, t359, t378, t369);
									}
									x57 = t371;
									let t379 = addrs_w(x57, t359);
									let t380 = lt64s(splat64(0i64 as u64), x52);
									let t381 = t359 & t380;
									if any(&t381) {
										x58 = 0u32;
										let mut t382 = t381;
										loop {
											let t383 = splat(x58);
											let t384 = clt_r(t383, x24);
											t382 = t382 & t384;
											if !any(&t382) { break; }
											let t385 = splat(x58);
											let t386 = i67ad9ae54794c913(l, lid0, t382, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t385);
											let t387 = bits(&t382);
											if t387.count_ones() <= 2 {
												let t388 = words4(x57);
												let t389 = words2(x56);
												let t390 = words4(t386);
												let mut t391 = t387;
												while t391 != 0 {
													let j = t391.trailing_zeros() as usize;
													t391 &= t391 - 1;
													ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t388[8 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], x58, ((t390[8 + j] as u64) << 32 | t390[j] as u64) as i64);
												}
											} else {
												let t392 = splat(x58);
												i7c9459bd73b0d288(l, lid0, t382, x57, x56, t392, t386);
											}
											let t393 = t382 & live;
											let t394 = x58;
											x58 = x58.wrapping_add(1u32);
										}
										let t395 = bits(&t381);
										if t395.count_ones() <= 2 {
											let t396 = words4(x57);
											let t397 = words2(x56);
											let t398 = words2(x24);
											let t399 = words4(x52);
											let mut t400 = t395;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t396[8 + j] as u64) << 32 | t396[j] as u64) as usize as *const u8, t397[j], t398[j], ((t399[8 + j] as u64) << 32 | t399[j] as u64) as i64);
											}
										} else {
											i7c9459bd73b0d288(l, lid0, t381, x57, x56, x24, x52);
										}
										let t401 = splat((-1i32) as u32);
										ibb48788fdacf9211(l, lid0, t381, x57, x56, t401);
										let t402 = x56;
										x56 = x56 - t381;
									}
									let t403 = lt64s(splat64(0i64 as u64), x53);
									let t404 = t359 & t403;
									if any(&t404) {
										x59 = 0u32;
										let mut t405 = t404;
										loop {
											let t406 = splat(x59);
											let t407 = clt_r(t406, x24);
											t405 = t405 & t407;
											if !any(&t405) { break; }
											let t408 = splat(x59);
											let t409 = i67ad9ae54794c913(l, lid0, t405, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t408);
											let t410 = bits(&t405);
											if t410.count_ones() <= 2 {
												let t411 = words4(x57);
												let t412 = words2(x56);
												let t413 = words4(t409);
												let mut t414 = t410;
												while t414 != 0 {
													let j = t414.trailing_zeros() as usize;
													t414 &= t414 - 1;
													ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j], x59, ((t413[8 + j] as u64) << 32 | t413[j] as u64) as i64);
												}
											} else {
												let t415 = splat(x59);
												i7c9459bd73b0d288(l, lid0, t405, x57, x56, t415, t409);
											}
											let t416 = t405 & live;
											let t417 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t418 = bits(&t404);
										if t418.count_ones() <= 2 {
											let t419 = words4(x57);
											let t420 = words2(x56);
											let t421 = words2(x24);
											let t422 = words4(x53);
											let mut t423 = t418;
											while t423 != 0 {
												let j = t423.trailing_zeros() as usize;
												t423 &= t423 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t419[8 + j] as u64) << 32 | t419[j] as u64) as usize as *const u8, t420[j], t421[j], ((t422[8 + j] as u64) << 32 | t422[j] as u64) as i64);
											}
										} else {
											i7c9459bd73b0d288(l, lid0, t404, x57, x56, x24, x53);
										}
										let t424 = splat(1i32 as u32);
										ibb48788fdacf9211(l, lid0, t404, x57, x56, t424);
									}
									live = live & !t359;
								}
							}
						}
						if any(&live) {
							let t425 = ceq_r(x23, t29);
							let t426 = live & t425;
							{
								live = live & !t426;
							}
							if any(&live) {
								let t427 = splat64(x15 as usize as u64);
								let t428 = splat(2u32);
								let t429 = i3440cf059c1b5924(l, lid0, live, t427, t0, t428);
								let t430 = ix_on(live, t429);
								x60 = ld_u32(x15 as *const u8, t430, 1);
								let t431 = ieeba178c1462ca13(l, lid0, live, x11, x14, x15, t0, x18, x19);
								x61 = ia15501570bbfc5d8(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t431, x18, x19);
								let t432 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
								x62 = x26 & t432;
								let t433 = live & x62;
								if any(&t433) {
									let t434 = i829a55b3a0fa5ab1(l, lid0, t433, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x63.as_mut_ptr() as *const u8, 0u32);
								}
								let t435 = splat(0i32 as u32);
								let t436: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x60[r]), vreinterpretq_s32_u32(t435[r]))));
								let t437 = live & t436;
								if any(&t437) {
									let t438: R<4>;
									let t439 = bits(&t437);
									if t439.count_ones() <= 2 {
										let mut t440 = [0u32; 16];
										let mut t441 = t439;
										while t441 != 0 {
											let j = t441.trailing_zeros() as usize;
											t441 &= t441 - 1;
											let t442 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t443: u64 = t442 as usize as u64;
											t440[j] = t443 as u32;
											t440[8 + j] = (t443 >> 32) as u32;
										}
										t438 = regs4(t440);
									} else {
										let t444 = if760e5411abc21d8(l, lid0, t437, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										t438 = splat64(t444 as usize as u64);
									}
									x64 = t438;
									let t445 = addrs_w(x64, t437);
									x65 = i148f3f6f9b9f2cf3(l, lid0, t437, arg0, x14, x16, x61, x24, x20);
									let t446 = splat(8u32);
									let t447 = t446 * x23;
									let t448 = t447 + t23;
									let t449 = splat(4u32);
									let t450 = t449 * t448;
									let t451 = splat(480u32);
									let t452 = t451 + t450;
									let t453: R<2> = lo(t452);
									let t454 = x64 + cat_w(t453, Z2);
									sta_u32(t454, t437, x20);
									let t455 = t446 * x23;
									let t456 = splat(1u32);
									let t457 = t455 + t456;
									let t458 = t449 * t457;
									let t459 = t451 + t458;
									let t460: R<2> = lo(t459);
									let t461 = x64 + cat_w(t460, Z2);
									sta_u32(t461, t437, x65);
									let t462 = t446 * x23;
									let t463 = t462 + t428;
									let t464 = t449 * t463;
									let t465 = t451 + t464;
									let t466: R<2> = lo(t465);
									let t467 = x64 + cat_w(t466, Z2);
									sta_u32(t467, t437, t23);
									let t468 = t446 * x23;
									let t469 = t468 + t12;
									let t470 = t449 * t469;
									let t471 = t451 + t470;
									let t472: R<2> = lo(t471);
									let t473 = x64 + cat_w(t472, Z2);
									sta_u32(t473, t437, t29);
									let mut t474 = Z2;
									let t475 = t437 & x62;
									let t476 = t437 & !x62;
									if any(&t475) {
										let t477: R<2>;
										let t478 = bits(&t475);
										if t478.count_ones() <= 2 {
											let t479 = words2(x20);
											let mut t480 = [0u32; 8];
											let mut t481 = t478;
											while t481 != 0 {
												let j = t481.trailing_zeros() as usize;
												t481 &= t481 - 1;
												let t482 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t479[j], 2u32);
												t480[j] = t482;
											}
											t477 = regs2(t480);
										} else {
											let t483 = splat64(x14 as usize as u64);
											t477 = iac98e9ce7091c25a(l, lid0, t475, t483, x20, 2u32);
										}
										let t484: R<2>;
										let t485 = bits(&t475);
										if t485.count_ones() <= 2 {
											let t486 = words2(x20);
											let mut t487 = [0u32; 8];
											let mut t488 = t485;
											while t488 != 0 {
												let j = t488.trailing_zeros() as usize;
												t488 &= t488 - 1;
												let t489 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t486[j], 1u32);
												t487[j] = t489;
											}
											t484 = regs2(t487);
										} else {
											let t490 = splat64(x14 as usize as u64);
											t484 = iac98e9ce7091c25a(l, lid0, t475, t490, x20, 1u32);
										}
										let t491 = t484 - t456;
										let t492 = splat64(arg0 as usize as u64);
										let t493 = ia4c7ba2e38eb0621(l, lid0, t475, t492, t477, x65, t491);
										let t494: R<2> = lo(t493);
										t474 = bsl_r(t475, t494, t474);
									}
									{
										t474 = bsl_r(t476, t23, t474);
									}
									let t495 = t446 * x23;
									let t496 = t495 + t449;
									let t497 = t449 * t496;
									let t498 = t451 + t497;
									let t499: R<2> = lo(t498);
									let t500 = x64 + cat_w(t499, Z2);
									sta_u32(t500, t437, t474);
									let mut t501 = Z2;
									let t502 = t437 & x62;
									let t503 = t437 & !x62;
									{
										t501 = bsl_r(t502, t456, t501);
									}
									{
										t501 = bsl_r(t503, t23, t501);
									}
									let t504 = t446 * x23;
									let t505 = splat(5u32);
									let t506 = t504 + t505;
									let t507 = t449 * t506;
									let t508 = t451 + t507;
									let t509: R<2> = lo(t508);
									let t510 = x64 + cat_w(t509, Z2);
									sta_u32(t510, t437, t501);
									let t511 = t446 * x23;
									let t512 = t511 + t16;
									let t513 = t449 * t512;
									let t514 = t451 + t513;
									let t515: R<2> = lo(t514);
									let t516 = x64 + cat_w(t515, Z2);
									sta_u32(t516, t437, t23);
									let t517 = t446 * x23;
									let t518 = splat(7u32);
									let t519 = t517 + t518;
									let t520 = t449 * t519;
									let t521 = t451 + t520;
									let t522: R<2> = lo(t521);
									let t523 = x64 + cat_w(t522, Z2);
									sta_u32(t523, t437, t23);
									let t524 = t437 & x62;
									if any(&t524) {
										let t525: R<4>;
										let t526 = bits(&t524);
										if t526.count_ones() <= 2 {
											let mut t527 = [0u32; 16];
											let mut t528 = t526;
											while t528 != 0 {
												let j = t528.trailing_zeros() as usize;
												t528 &= t528 - 1;
												let t529 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t530: u64 = t529 as usize as u64;
												t527[j] = t530 as u32;
												t527[8 + j] = (t530 >> 32) as u32;
											}
											t525 = regs4(t527);
										} else {
											let t531 = if760e5411abc21d8(l, lid0, t524, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t525 = splat64(t531 as usize as u64);
										}
										let t532: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vdupq_n_s32((28u32 & 31) as i32))));
										let t533 = splat(2147483648u32);
										let t534 = t533 | t532;
										let t535 = x23 + t456;
										let t536 = t534 | t535;
										let t537 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										ie9944fc805caf299(l, lid0, t524, arg0, x14, t34.as_ptr(), t525, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t537, t536);
									}
									live = live & !t437;
								}
								if any(&live) {
									let t538 = splat(5u32);
									let t539 = t538 + x21;
									let t540 = ix_on(live, t539);
									let t541 = arg1 as *const u32;
									let mut t542 = Z2;
									let t543 = words2(t540);
									t542 = ldj_u32(|j| t541.add(t543[j] as usize) as *const u8);
									let t544 = splat64(arg0 as usize as u64);
									x66 = i09ae6b003498f218(l, lid0, live, t544, t542);
									let t545 = addrs_w(x66, live);
									x67 = 0u32;
									let mut t546 = live;
									loop {
										let t547 = splat(x67);
										let t548 = clt_r(t547, x24);
										t546 = t546 & t548;
										if !any(&t546) { break; }
										let t549 = splat(x67);
										let t550 = i67ad9ae54794c913(l, lid0, t546, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t549);
										let t551 = bits(&t546);
										if t551.count_ones() <= 2 {
											let t552 = words4(x66);
											let t553 = words2(x23);
											let t554 = words4(t550);
											let mut t555 = t551;
											while t555 != 0 {
												let j = t555.trailing_zeros() as usize;
												t555 &= t555 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t552[8 + j] as u64) << 32 | t552[j] as u64) as usize as *const u8, t553[j], x67, ((t554[8 + j] as u64) << 32 | t554[j] as u64) as i64);
											}
										} else {
											let t556 = splat(x67);
											i7c9459bd73b0d288(l, lid0, t546, x66, x23, t556, t550);
										}
										let t557 = t546 & live;
										let t558 = x67;
										x67 = x67.wrapping_add(1u32);
									}
									let t559 = live & x26;
									if any(&t559) {
										let t560 = splat(4u32);
										let t561 = t560 * x61;
										let t562 = t561 + t428;
										let t563 = t560 * t562;
										let t564 = splat(384u32);
										let t565 = t564 + t563;
										let t566 = ix_on(t559, t565);
										let t567 = ld_u32(x16 as *const u8, t566, 1);
										let t568 = t280 - t567;
										let t569 = bits(&t559);
										if t569.count_ones() <= 2 {
											let t570 = words4(x66);
											let t571 = words2(x23);
											let t572 = words2(x24);
											let t573 = words2(t568);
											let mut t574 = t569;
											while t574 != 0 {
												let j = t574.trailing_zeros() as usize;
												t574 &= t574 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t570[8 + j] as u64) << 32 | t570[j] as u64) as usize as *const u8, t571[j], t572[j], ((t573[j] as usize).wrapping_mul(1) as u64) as i64);
											}
										} else {
											let t575 = cat_w(lo(t568), Z2);
											i7c9459bd73b0d288(l, lid0, t559, x66, x23, x24, t575);
										}
									}
									ibb48788fdacf9211(l, lid0, live, x66, x23, x60);
									let t576 = live & x62;
									if any(&t576) {
										let t577: R<4>;
										let t578 = bits(&t576);
										if t578.count_ones() <= 2 {
											let mut t579 = [0u32; 16];
											let mut t580 = t578;
											while t580 != 0 {
												let j = t580.trailing_zeros() as usize;
												t580 &= t580 - 1;
												let t581 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t582: u64 = t581 as usize as u64;
												t579[j] = t582 as u32;
												t579[8 + j] = (t582 >> 32) as u32;
											}
											t577 = regs4(t579);
										} else {
											let t583 = if760e5411abc21d8(l, lid0, t576, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t577 = splat64(t583 as usize as u64);
										}
										let t584 = i148f3f6f9b9f2cf3(l, lid0, t576, arg0, x14, x16, x61, x24, x20);
										let t585 = cne_r(t584, t280);
										let t586: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vdupq_n_s32((28u32 & 31) as i32))));
										let t587 = splat(1u32);
										let t588 = x23 + t587;
										let t589 = t586 | t588;
										ie9944fc805caf299(l, lid0, t576, arg0, x14, t34.as_ptr(), t577, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t585, t589);
									}
									let t590: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x60[r]), vreinterpretq_s32_u32(t435[r]))));
									let t591 = x62 & t590;
									let t592 = live & t591;
									{
										let t593: R<4>;
										let t594 = bits(&t592);
										if t594.count_ones() <= 2 {
											let mut t595 = [0u32; 16];
											let mut t596 = t594;
											while t596 != 0 {
												let j = t596.trailing_zeros() as usize;
												t596 &= t596 - 1;
												let t597 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t598: u64 = t597 as usize as u64;
												t595[j] = t598 as u32;
												t595[8 + j] = (t598 >> 32) as u32;
											}
											t593 = regs4(t595);
										} else {
											let t599 = if760e5411abc21d8(l, lid0, t592, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t593 = splat64(t599 as usize as u64);
										}
										let t600: R<4>;
										let t601 = bits(&t592);
										if t601.count_ones() <= 2 {
											let mut t602 = [0u32; 16];
											let mut t603 = t601;
											while t603 != 0 {
												let j = t603.trailing_zeros() as usize;
												t603 &= t603 - 1;
												let t604 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t605: u64 = t604 as usize as u64;
												t602[j] = t605 as u32;
												t602[8 + j] = (t605 >> 32) as u32;
											}
											t600 = regs4(t602);
										} else {
											let t606 = if760e5411abc21d8(l, lid0, t592, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t600 = splat64(t606 as usize as u64);
										}
										let t607 = t600 + splat64(360u64);
										let t608 = lda_u32(t607, t592);
										i2889758599c467db(l, lid0, t592, t593, t608, x21, x66, x23);
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `wv_px_first`.
pub(super) unsafe fn i0b855fea1ad32faa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i41c38be3e37bfd23(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = i41c38be3e37bfd23(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words2(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i5360d3009e6c665d(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = ic4722b9aa74024dd(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16 = t8 + t15;
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20 = clt_r(t19, x7);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23 = t20 & t22;
			t18 = t18 & t23;
			if !any(&t18) { break; }
			let t24: R<2>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i4fbac0142d7a0b01(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = regs2(t26);
			} else {
				t24 = i4fbac0142d7a0b01(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = ceq_r(t24, x5);
			let t30 = t18 & t29;
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t18 & live;
			let t33 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t34 = t0 & live;
		let t35 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t36 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

