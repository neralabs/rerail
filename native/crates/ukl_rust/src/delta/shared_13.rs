//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_rowsout_items_n`.
#[inline(never)]
pub(super) unsafe fn iac1a275ff6952a22(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((0i32) != 0));
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t7, 40);
	let t9 = i07cae3d296f5f096(l, lid0, live, t5, t8);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	let t13 = i1a6450ccb336631b(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = [Z; 8];
		t14 = bsl_r(t15, t17, t14);
	}
	if any(&t16) {
		let t18 = i8f5c2dc3a8947b95(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t19 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t20 = ix_on(t16, t6);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t23 = mul_r(t21, t22);
		let t24: [uint32x4_t; 8];
		let t25 = bits(&t16);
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
				let t32 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = i2c2ad28c3ac66fa3(l, lid0, t16, t18, t23);
		}
		t14 = bsl_r(t16, t24, t14);
	}
	res = t14;
	return res;
}

/// `cand_id`.
#[inline(never)]
pub(super) unsafe fn iac27543c6cb74c3c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, mut x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: bool = (x1.wrapping_add(20u64 as usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [[Z; 8]; 5];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat((a1).wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(a2);
		let t4 = add_r(t3, x2);
		res = bsl_r(t2, t4, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t5 = splat((a1).wrapping_sub(a2));
		x2 = sub_r(x2, t5);
		x3 = splat(a3);
		let mut t6 = live;
		loop {
			// Lanes part: each its own rounds.
			let t7 = splat(a4);
			let t8 = cne_r(x3, t7);
			let t9 = splat(4294967295u32);
			let t10 = cne_r(x3, t9);
			let t11 = and_r(t8, t10);
			t6 = and_r(t6, t11);
			if !(any(&t6)) { break; }
			let t12 = splat64(((arg0) as usize as u64));
			let t13 = if8422deec4cd9356(l, lid0, t6, t12, x3);
			let t14 = iota(0u32);
			let t15 = ix_on(t6, t14);
			x4_16 = ld_u64((t13.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
			let t16 = addrs_w(x4_16, t6);
			let t17 = ix_on(t6, t14);
			x4_40 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
			x5 = i37fe9192d745a96a(l, lid0, t6, x4_16);
			let t18 = ic9090804ad4f297b(l, lid0, t6, x4_16);
			x6 = sub_r(t18, x5);
			let t19 = clt_r(x2, x6);
			let t20 = and_r(t6, t19);
			if any(&t20) {
				let t21 = add_r(x5, x2);
				let t22 = splat(1u32);
				let t23 = i541d022b206bafb5(l, lid0, t20, x4_16, t21, t22);
				x7 = lo(t23);
				let t24 = splat(a2);
				let t25 = clt_r(x7, t24);
				let mut t26 = [Z; 8];
				let t27 = and_r(t20, t25);
				let t28 = bic_r(t20, t25);
				{
					t26 = bsl_r(t27, x7, t26);
				}
				{
					t26 = bsl_r(t28, t9, t26);
				}
				res = bsl_r(t20, t26, res);
				live = bic_r(live, t20);
			}
			let t29 = and_r(t6, live);
			if any(&t29) {
				x2 = sub_r(x2, x6);
				x3 = x4_40;
			}
			let t30 = and_r(t6, live);
			t6 = and_r(t6, live);
		}
		if any(&live) {
			let t31 = splat(4294967295u32);
			res = bsl_r(live, t31, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `k0_nodes`.
#[inline(never)]
pub(super) unsafe fn iacf08d2b2463a6c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x2);
	let t2 = splat(3u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = if7427150a26a82ee(l, lid0, live, t11, t10);
	let t13 = add64(t12, splat64(328u64));
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn iad0c74fbb21d76f3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i4f121740ae25353c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = i6521578ba54439a8(l, lid0, live, x0, x3);
		x4 = ia87eab4cadf06ce8(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = if8422deec4cd9356(l, lid0, t5, x0, x5);
			let t8 = i898b837044fbdd8b(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
			let t9 = and_r(t5, t8);
			{
				let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = bic_r(live, t9);
			}
			let t11 = and_r(t5, live);
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32(((t7.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t13, 64);
			}
			let t14 = and_r(t5, live);
			t5 = and_r(t5, live);
		}
		if any(&live) {
			let t15 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `phase_ixmarks`.
#[inline(never)]
pub(super) unsafe fn iad402907212d58b8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [[Z; 8]; 8];
	let mut x9 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	x7 = i722b67144445c4a8(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i2d7a9816beac3e5e(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = and_r(live, t7);
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x4);
		let t14 = add_r(x3, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t11, cat_w(t15, [Z; 8]));
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t9);
		let t18 = ld_u64(x1b as *const u8, t17, 40);
		let t19 = ix_on(live, t9);
		let t20 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t19, 40);
		let t21 = splat(8u32);
		let t22 = mul_r(t21, x8);
		let t23 = add_r(t20, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(t18, cat_w(t24, [Z; 8]));
		x9 = lda_u64(t25, live);
		let t26 = splat(32u32);
		let t27 = add_r(x7, t26);
		let t28 = i1983d2922802057f(l, lid0, live, x0, t27, 4u32);
		let t29: [uint32x4_t; 8] = lo(x9);
		let t30 = ix_on(live, t0);
		let t31 = ld_u32((x2b).wrapping_add((196u64) as usize) as *const u8, t30, 200);
		let t32 = splat(1u32);
		let t33 = sub_r(t31, t32);
		let t34 = and_r(t29, t33);
		let t35 = mul_r(t12, t34);
		let t36 = add_r(t28, t35);
		let t37: [uint32x4_t; 8] = lo(t36);
		let t38 = add64(x0, cat_w(t37, [Z; 8]));
		x10 = lda_u32(t38, live);
		let t39 = shr64(x9, ((32u64) as u32));
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = splat(!(1u32));
		x11 = and_r(t40, t41);
		x12 = x6;
		let mut t42 = live;
		let mut t43 = [Z; 8];
		loop {
			// Lanes part: each its own rounds.
			let t44 = cgt_r(x12, x10);
			let t45 = add_r(x12, t21);
			let t46 = cgt_r(t45, x6);
			let t47 = and_r(t44, t46);
			t42 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t42[r], t43[r]), t47[r]));
			if !(any(&t42)) { break; }
			let mut t48 = [Z; 8];
			let t49 = ix_on(t42, t9);
			let t50 = ld_u64(x1b as *const u8, t49, 40);
			let t51 = ix_on(t42, t0);
			let t52 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t51, 200);
			let t53 = mul_r(x5, t52);
			let t54 = add_r(t53, x12);
			let t55 = sub_r(t54, t32);
			let t56 = mul_r(t12, t55);
			let t57 = add_r(x3, t56);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = add64(t50, cat_w(t58, [Z; 8]));
			x13 = lda_u32(t59, t42);
			let t60 = ix_on(t42, t9);
			let t61 = ld_u64(x1b as *const u8, t60, 40);
			let t62 = ix_on(t42, t9);
			let t63 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t62, 40);
			let t64 = mul_r(t21, x13);
			let t65 = add_r(t63, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(t61, cat_w(t66, [Z; 8]));
			let t68 = lda_u64(t67, t42);
			let t69 = shr64(t68, ((32u64) as u32));
			let t70: [uint32x4_t; 8] = lo(t69);
			let t71 = splat(!(1u32));
			let t72 = and_r(t70, t71);
			let t73 = cne_r(t72, x11);
			let t74 = and_r(t42, t73);
			if any(&t74) {
				t48 = orr_r(t48, t74);
			}
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]), t48[r]));
			if any(&t75) {
				let t76 = ix_on(t75, t0);
				let t77 = ld_u32((x2b).wrapping_add((184u64) as usize) as *const u8, t76, 200);
				let t78 = ix_on(t75, t0);
				let t79 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t78, 200);
				let mut t80x = [0u32; 32];
				let mut t80y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t80x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t80y.as_mut_ptr().add(4 * r), t79[r]); }
				for j in 0..32 { t80x[j] = (t80x[j] as u32).checked_rem(t80y[j] as u32).unwrap_or(0) as u32; }
				let t81: [uint32x4_t; 8] = [vld1q_u32(t80x.as_ptr().add(0)), vld1q_u32(t80x.as_ptr().add(4)), vld1q_u32(t80x.as_ptr().add(8)), vld1q_u32(t80x.as_ptr().add(12)), vld1q_u32(t80x.as_ptr().add(16)), vld1q_u32(t80x.as_ptr().add(20)), vld1q_u32(t80x.as_ptr().add(24)), vld1q_u32(t80x.as_ptr().add(28))];
				let t82 = ix_on(t75, t0);
				let t83 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t82, 200);
				let mut t84x = [0u32; 32];
				let mut t84y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t84x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t84y.as_mut_ptr().add(4 * r), t83[r]); }
				for j in 0..32 { t84x[j] = (t84x[j] as u32).checked_rem(t84y[j] as u32).unwrap_or(0) as u32; }
				let t85: [uint32x4_t; 8] = [vld1q_u32(t84x.as_ptr().add(0)), vld1q_u32(t84x.as_ptr().add(4)), vld1q_u32(t84x.as_ptr().add(8)), vld1q_u32(t84x.as_ptr().add(12)), vld1q_u32(t84x.as_ptr().add(16)), vld1q_u32(t84x.as_ptr().add(20)), vld1q_u32(t84x.as_ptr().add(24)), vld1q_u32(t84x.as_ptr().add(28))];
				let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
				let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
				let t88 = cat_w(lo(t86), lo(t87));
				let t89 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t88);
				let t90 = cat_w(lo(t89), hi(t89));
				let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r]));
				let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r]));
				let t93 = cat_w(t91, t92);
				let t94 = add64(t90, t93);
				let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
				let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
				let t97 = cat_w(lo(t95), lo(t96));
				let t98 = add64(splat64((((x2b).wrapping_add((4u64) as usize)) as usize as u64)), t97);
				let t99 = cat_w(lo(t98), hi(t98));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r]));
				let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r]));
				let t102 = cat_w(t100, t101);
				let t103 = add64(t99, t102);
				let t104 = lda_u32(t103, t75);
				let t105 = i96ca85f595081c26(l, lid0, t75, x0, t77, t81, t85, t94, t104);
				let t106 = and_r(t75, t105);
				{
					let t107 = splat(48u32);
					let t108 = add_r(x7, t107);
					let t109 = i1983d2922802057f(l, lid0, t106, x0, t108, 4u32);
					let t110 = mul_r(t12, x6);
					let t111 = add_r(t109, t110);
					let t112: [uint32x4_t; 8] = lo(t111);
					let t113 = add64(x0, cat_w(t112, [Z; 8]));
					let t114 = lda_u32(t113, t106);
					let t115 = orr_r(t114, t32);
					sta_u32(t113, t106, t115);
				}
				t43 = orr_r(t43, t75);
			}
			let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]));
			let t117 = x12;
			x12 = add_r(x12, t116);
		}
	}
}

/// `merge_passes_again_inner`.
#[inline(never)]
pub(super) unsafe fn iad4fead6f8e05cbe(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Full rounds: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			't0: {
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t1 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
				if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
					let t2 = splat64(((x9) as usize as u64));
					t1 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t2);
				}
				if any(&t1) {
					let t3 = [Z; 8];
					ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
					break 't0;
				}
				let t4: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
				let t5: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
				let t6: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let t7: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x10 = i314d9cdbd1974319(l, lid0, splat(u32::MAX), arg0, t4, t5, x3, t6, t7);
				let mut t8 = [Z; 8];
				let t9 = mvn_r(x10);
				{
					let t10 = splat(1u32);
					t8 = bsl_r(x10, t10, t8);
				}
				{
					let t11 = [Z; 8];
					t8 = bsl_r(t9, t11, t8);
				}
				(x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t8[7]));
				if any(&x10) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t12 = [Z; 8];
				let t13 = mvn_r(x10);
				if any(&x10) {
					let t14: [uint32x4_t; 8];
					let t15 = bits(&x10);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 32];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t22 = i71e201c7a26d8303(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = vgetq_lane_u32::<0>(t22[0]);
						}
						t14 = regs8(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t14 = i71e201c7a26d8303(l, lid0, x10, arg0, t23, t24, x3, t25, t26);
					}
					t12 = bsl_r(x10, t14, t12);
				}
				{
					let t27 = [Z; 8];
					t12 = bsl_r(t13, t27, t12);
				}
				ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t12);
			}
			let t28 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let mut t29 = live;
		loop {
			// Lanes part: each its own rounds.
			let t30 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
			t29 = and_r(t29, t30);
			if !(any(&t29)) { break; }
			let mut t31 = [Z; 8];
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t32 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
			if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
				let t33 = splat64(((x9) as usize as u64));
				t32 = i1a84ecdfbff114bd(l, lid0, t29, t33);
			}
			let t34 = and_r(t32, t29);
			if any(&t34) {
				let t35 = [Z; 8];
				ib0c3144fc9ed2ef8(l, lid0, t29, x8, x3, t35);
				t31 = orr_r(t31, t29);
			}
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t31[r]));
			if any(&t36) {
				let t37: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
				let t38: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
				let t39: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let t40: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x10 = i314d9cdbd1974319(l, lid0, t29, arg0, t37, t38, x3, t39, t40);
				let mut t41 = [Z; 8];
				let t42 = and_r(t29, x10);
				let t43 = bic_r(t29, x10);
				{
					let t44 = splat(1u32);
					t41 = bsl_r(t42, t44, t41);
				}
				{
					let t45 = [Z; 8];
					t41 = bsl_r(t43, t45, t41);
				}
				let t46 = bits(&t29);
				if t46 != 0 {
				    let j = 31 - t46.leading_zeros() as usize;
				    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t41)[j]);
				}
				let t47 = and_r(x10, t29);
				if any(&t47) {
					if any(&t29) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
				}
				let mut t48 = [Z; 8];
				let t49 = and_r(t29, x10);
				let t50 = bic_r(t29, x10);
				if any(&t49) {
					let t51: [uint32x4_t; 8];
					let t52 = bits(&t49);
					if t52.count_ones() <= 2 {
						let mut t53 = [0u32; 32];
						let mut t54 = t52;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t56: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t57: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t58: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t59 = i71e201c7a26d8303(l, lid0, splat(u32::MAX), arg0, t55, t56, x3, t57, t58);
							t53[j] = vgetq_lane_u32::<0>(t59[0]);
						}
						t51 = regs8(t53);
					} else {
						let t60: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t61: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t62: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t63: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t51 = i71e201c7a26d8303(l, lid0, t49, arg0, t60, t61, x3, t62, t63);
					}
					t48 = bsl_r(t49, t51, t48);
				}
				{
					let t64 = [Z; 8];
					t48 = bsl_r(t50, t64, t48);
				}
				ib0c3144fc9ed2ef8(l, lid0, t29, x8, x3, t48);
			}
			let t65 = and_r(t29, live);
			let t66 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t67 = iota(gid0);
		let t68 = [Z; 8];
		let t69 = cne_r(t67, t68);
		let t70 = and_r(live, t69);
		{
			live = bic_r(live, t70);
		}
		if any(&live) {
			x7 = 0u32;
			let mut t71 = live;
			loop {
				// Lanes part: each its own rounds.
				let t72 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t71 = and_r(t71, t72);
				if !(any(&t71)) { break; }
				let mut t73 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t74 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) { u32::MAX } else { 0 });
				if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
					let t75 = splat64(((x9) as usize as u64));
					t74 = i1a84ecdfbff114bd(l, lid0, t71, t75);
				}
				let t76 = and_r(t74, t71);
				if any(&t76) {
					ib0c3144fc9ed2ef8(l, lid0, t71, x8, x3, t68);
					t73 = orr_r(t73, t71);
				}
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t71[r], live[r]), t73[r]));
				if any(&t77) {
					let t78: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t79: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t80: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t81: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = i314d9cdbd1974319(l, lid0, t71, arg0, t78, t79, x3, t80, t81);
					let mut t82 = [Z; 8];
					let t83 = and_r(t71, x10);
					let t84 = bic_r(t71, x10);
					{
						let t85 = splat(1u32);
						t82 = bsl_r(t83, t85, t82);
					}
					{
						t82 = bsl_r(t84, t68, t82);
					}
					let t86 = bits(&t71);
					if t86 != 0 {
					    let j = 31 - t86.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t82)[j]);
					}
					let t87 = and_r(x10, t71);
					if any(&t87) {
						if any(&t71) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t88 = [Z; 8];
					let t89 = and_r(t71, x10);
					let t90 = bic_r(t71, x10);
					if any(&t89) {
						let t91: [uint32x4_t; 8];
						let t92 = bits(&t89);
						if t92.count_ones() <= 2 {
							let mut t93 = [0u32; 32];
							let mut t94 = t92;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t96: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t97: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t98: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t99 = i71e201c7a26d8303(l, lid0, splat(u32::MAX), arg0, t95, t96, x3, t97, t98);
								t93[j] = vgetq_lane_u32::<0>(t99[0]);
							}
							t91 = regs8(t93);
						} else {
							let t100: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t101: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t102: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t103: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t91 = i71e201c7a26d8303(l, lid0, t89, arg0, t100, t101, x3, t102, t103);
						}
						t88 = bsl_r(t89, t91, t88);
					}
					{
						t88 = bsl_r(t90, t68, t88);
					}
					ib0c3144fc9ed2ef8(l, lid0, t71, x8, x3, t88);
				}
				let t104 = and_r(t71, live);
				let t105 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_stats_items_n`.
#[inline(never)]
pub(super) unsafe fn iad7a53764218c447(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((0i32) != 0));
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t7, 40);
	let t9 = i07cae3d296f5f096(l, lid0, live, t5, t8);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	let t13 = i1a6450ccb336631b(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = [Z; 8];
		t14 = bsl_r(t15, t17, t14);
	}
	if any(&t16) {
		let t18 = i9225d9aea2f3d601(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t19 = i5b6da504ba9f24fe(l, lid0, t16, x8, t18);
		let t20: [uint32x4_t; 8];
		let t21 = bits(&t16);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 32];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(36));
				let t25 = iaa1c5ac16ab33bdf(l, lid0, splat(u32::MAX), t24);
				t22[j] = t25;
			}
			t20 = regs8(t22);
		} else {
			t20 = i6e6b453e20e54496(l, lid0, t16, (t19.as_ptr() as *const u8), 0u32);
		}
		t14 = bsl_r(t16, t20, t14);
	}
	res = t14;
	return res;
}

/// `clif_f16_number`.
#[inline(never)]
pub(super) unsafe fn iad81d0833781dc49(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = i5e6d587efb31dd87(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = and_r(live, t5);
	{
		res = bsl_r(t6, x3, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t7 = i3b03f44e20957b99(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = sub_r(x3, x4);
		let t9 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = mul_r(t8, t9);
		let t11 = add_r(x4, t10);
		let t12 = add_r(t11, x5);
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_sg_shuffle_up_u64`.
#[inline(never)]
pub(super) unsafe fn iadf79724ebd4bb05(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, ((32u64) as u32));
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), ((32u64) as u32));
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn iadfe0aefcc66f2ec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = iddf99353942c08dd(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `src_rank`.
#[inline(never)]
pub(super) unsafe fn iae34e549879ab026(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!(63u32));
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
		// Lanes part: each its own rounds.
		let t9 = clt_r(x6, x4);
		t8 = and_r(t8, t9);
		if !(any(&t8)) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = iff18169324cde1be(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn iae7982b2505b1af1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x10 = [Z; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [[Z; 16]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 32u32);
	x4 = add64(x3, t0);
	x5 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 48u32);
	x6 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, x5);
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = mul64(splat64(8u64), x8);
		let t7 = add64(x6, t6);
		let t8 = add64(t5, t7);
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = and_r(t1, t9);
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t1, live);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = lo(x9);
			let t14 = splat(1u32);
			x10 = sub_r(t13, t14);
			let t15 = and_r(x9, splat64(18446744069414584320u64));
			let t16 = eq64(t15, x7);
			let t17: [uint32x4_t; 8] = lo(x10);
			let t18 = ge64(cat_w(t17, [Z; 8]), x3);
			let t19 = and_r(t16, t18);
			let t20: [uint32x4_t; 8] = lo(x10);
			let t21 = lt64(cat_w(t20, [Z; 8]), x4);
			let t22 = and_r(t19, t21);
			let t23 = and_r(t12, t22);
			let mut t24: [uint32x4_t; 8] = t22;
			if any(&t23) {
				let t25: [uint32x4_t; 8] = lo(x10);
				let t26 = sub64(cat_w(t25, [Z; 8]), x3);
				let t27 = ife2980b2005b82f9(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = and_r(t12, t24);
			{
				res = bsl_r(t28, x10, res);
				live = bic_r(live, t28);
			}
		}
		let t29 = and_r(t1, live);
		let t30 = add64(x8, splat64(1u64));
		x8 = and_r(t30, x5);
		t1 = and_r(t1, live);
	}
	res
}

/// `rel_put`.
#[inline(always)]
pub(super) unsafe fn iaec0528b6f648116(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4: [uint32x4_t; 16]) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	let t3 = iccf51d6c2c99c6bd(l, lid0, live, x0, t2, x2, x3, x4);
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn iaf656a53d10daa89(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = ibdbe93ac225ccfaf(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `src_place_pass`.
#[inline(never)]
pub(super) unsafe fn iaf8a29b6eb9016c9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7576c41317915b29(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x7);
	let t4 = add_r(x8, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x3, cat_w(t5, [Z; 8]));
	let t7 = lda_u32(t6, live);
	let t8 = add64(x1, splat64(((x2) as u64)));
	let t9 = lda_u32(t8, live);
	let t10 = ie57feb7e2502b65e(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `sk_clear_form`.
#[inline(never)]
pub(super) unsafe fn ib0292892afb2e7a1(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = sub_r(x3, x2);
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = mvn_r(t2);
	{
		let t5 = splat(1u32);
		let t6 = add_r(x2, t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = add64(x1, cat_w(t7, [Z; 8]));
		let t9 = lda_u8(t8, t2);
		t3 = bsl_r(t2, t9, t3);
	}
	{
		let t10 = splat(4294967295u32);
		t3 = bsl_r(t4, t10, t3);
	}
	x6 = t3;
	let t11 = splat(1u32);
	let t12 = ceq_r(x6, t11);
	if any(&t12) {
		x7 = x4;
		loop {
			// Full rounds: every lane goes on.
			let t13 = iota(x7);
			let t14 = splat(4096u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = add64(x0, splat64(2384u64));
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r]));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r]));
			let t19 = cat_w(t17, t18);
			let t20 = add64(t16, t19);
			let t21 = [Z; 8];
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			// Lanes part: each its own rounds.
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = and_r(t22, t25);
			if !(any(&t22)) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r]));
			let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r]));
			let t29 = cat_w(t27, t28);
			let t30 = add64(t26, t29);
			let t31 = [Z; 8];
			sta_u32(t30, t22, t31);
			let t32 = and_r(t22, live);
			x7 = x7.wrapping_add(x5);
		}
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x6, t33);
	if any(&t34) {
		x8 = x4;
		loop {
			// Full rounds: every lane goes on.
			let t35 = iota(x8);
			let t36 = splat(8192u32);
			let t37 = clt_r(t35, t36);
			if !all(&t37) { break; }
			let t38 = add64(x0, splat64(51536u64));
			let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r]));
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r]));
			let t41 = cat_w(t39, t40);
			let t42 = add64(t38, t41);
			let t43 = [Z; 8];
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			// Lanes part: each its own rounds.
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = and_r(t44, t47);
			if !(any(&t44)) { break; }
			let t48 = add64(x0, splat64(51536u64));
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
			let t51 = cat_w(t49, t50);
			let t52 = add64(t48, t51);
			let t53 = [Z; 8];
			sta_u32(t52, t44, t53);
			let t54 = and_r(t44, live);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `row_is`.
#[inline(never)]
pub(super) unsafe fn ib0a3335e3e759aa0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x4 = 0u32;
	x5 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = splat(x4);
		let t4 = ifd15e5b3859e8699(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i0d7e08ef7e60d8b1(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8 = and_r(t0, t7);
		{
			let t9 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = bic_r(live, t8);
		}
		let t10 = and_r(t0, live);
		let t11 = x4;
		x4 = (x4).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t12 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `delta_set_grid`.
#[inline(never)]
pub(super) unsafe fn ib0c3144fc9ed2ef8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(31);
		let t3 = words8(x2);
		t1 = { let j = t2; t3[j] };
	} else {
		let t4 = splat(32u32);
		let t5 = add_r(x2, t4);
		let t6 = splat(1u32);
		let t7 = sub_r(t5, t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-5)));
		let t9 = (bits(&live).trailing_zeros() as usize).min(31);
		let t10 = words8(t8);
		t1 = { let j = t9; t10[j] };
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_pscan_items_n`.
#[inline(never)]
pub(super) unsafe fn ib162075eed872d90(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((1i32) != 0));
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_36 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36) as *const u8, t4, 40);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t7 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t8 = i07cae3d296f5f096(l, lid0, live, t7, x6_36);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = i1a6450ccb336631b(l, lid0, live, (t8.as_ptr() as *const u8), 0u32);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		let t16 = [Z; 8];
		t13 = bsl_r(t14, t16, t13);
	}
	{
		let t17 = splat(1u32);
		t13 = bsl_r(t15, t17, t13);
	}
	res = t13;
	return res;
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn ib1975a4e28b669af(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ib2726b959b786bfe(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 64);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i541d022b206bafb5(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i541d022b206bafb5(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			// Lanes part: each its own rounds.
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !(any(&t17)) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 64);
			if06e3cdc13152cc3(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i541d022b206bafb5(l, lid0, t17, t23, x8, t24);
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
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i541d022b206bafb5(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_group_emit`.
#[inline(never)]
pub(super) unsafe fn ib1f71a583e358ad0(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x7, mut x13, mut x16, mut x18, mut x19, mut x23, mut x25, mut x27, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [[Z; 8]; 15];
	let [mut x11, mut x26] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, splat(u32::MAX));
	x6 = lo(t1);
	let t2 = addrs_w(x0, splat(u32::MAX));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t3);
	x7 = splat((2u32).wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = [Z; 8];
	let t8 = ceq_r(t6, t7);
	let t9 = and_r(t5, t8);
	{
		let t10 = add64(x1, splat64(((x2) as u64)));
		let t11 = splat(((1u8) as u32));
		sta_u8(t10, t9, t11);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255)));
		let t13 = add64(x1, splat64((((x2).wrapping_add(1u32)) as u64)));
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15 = splat((x2).wrapping_add(2u32));
		let t16 = i429dce74af194ebf(l, lid0, t9, x1, t15, t14);
	}
	let t17 = ne64(x1, splat64(0u64));
	if any(&t17) {
		x8 = x3;
		loop {
			// Full rounds: every lane goes on.
			let t18 = iota(x8);
			let t19 = splat(256u32);
			let t20 = clt_r(t18, t19);
			if !all(&t20) { break; }
			let t21 = add64(x0, splat64(80u64));
			let t22: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((80u64) as u64 as usize));
			let t23: [uint32x4_t; 8] = lo(t18);
			let t24 = add64(t21, cat_w(t23, [Z; 8]));
			let t25 = lda_u8(t24, splat(u32::MAX));
			let t26 = splat(x2);
			let t27 = add_r(t26, x7);
			let t28 = add_r(t27, t18);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = add64(x1, cat_w(t29, [Z; 8]));
			staf_u8(t30, t25);
			x8 = x8.wrapping_add(x4);
		}
		let mut t31 = live;
		loop {
			// Lanes part: each its own rounds.
			let t32 = iota(x8);
			let t33 = splat(256u32);
			let t34 = clt_r(t32, t33);
			t31 = and_r(t31, t34);
			if !(any(&t31)) { break; }
			let t35 = add64(x0, splat64(80u64));
			let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((80u64) as u64 as usize));
			let t37: [uint32x4_t; 8] = lo(t32);
			let t38 = add64(t35, cat_w(t37, [Z; 8]));
			let t39 = lda_u8(t38, t31);
			let t40 = splat(x2);
			let t41 = add_r(t40, x7);
			let t42 = add_r(t41, t32);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x1, cat_w(t43, [Z; 8]));
			sta_u8(t44, t31, t39);
			let t45 = and_r(t31, live);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t46 = splat(256u32);
	x7 = add_r(x7, t46);
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (256u32))) { break; }
		x10 = x3.wrapping_add(x9);
		let t47 = iota(x10);
		let t48 = clt_r(t47, t46);
		let mut t49 = [Z; 16];
		let t50 = mvn_r(t48);
		if any(&t48) {
			let t51 = add64(x0, splat64(336u64));
			let t52: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((336u64) as u64 as usize));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t47[r]));
			let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t47[r]));
			let t55 = cat_w(t53, t54);
			let t56 = add64(t51, t55);
			let t57 = lda_u32(t56, t48);
			let t58 = sx64(t57);
			let t59: [uint32x4_t; 16];
			let t60 = bits(&t48);
			if t60.count_ones() <= 2 {
				let t61 = words16(t58);
				let mut t62 = [0u32; 64];
				let mut t63 = t60;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = splat64((((((t61[32 + j] as u64) << 32 | t61[j] as u64) as i64)) as u64));
					let t65 = if57ece7d7605de02(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[32 + j] = vgetq_lane_u32::<0>(t65[8]);
				}
				t59 = regs16(t62);
			} else {
				t59 = if57ece7d7605de02(l, lid0, t48, t58);
			}
			t49 = bsl_w(t48, t59, t49);
		}
		{
			let t66 = splat64(0u64);
			t49 = bsl_w(t50, t66, t49);
		}
		x11 = t49;
		let t67 = clt_r(t47, t46);
		let mut t68 = [Z; 8];
		let t69 = mvn_r(t67);
		if any(&t67) {
			let t70: [uint32x4_t; 8];
			let t71 = bits(&t67);
			if t71.count_ones() <= 2 {
				let t72 = words16(x11);
				let mut t73 = [0u32; 32];
				let mut t74 = t71;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = splat64(((t72[32 + j] as u64) << 32 | t72[j] as u64));
					let t76 = ief83681099059989(l, lid0, splat(u32::MAX), t75);
					t73[j] = vgetq_lane_u32::<0>(t76[0]);
				}
				t70 = regs8(t73);
			} else {
				t70 = ief83681099059989(l, lid0, t67, x11);
			}
			t68 = bsl_r(t67, t70, t68);
		}
		{
			t68 = bsl_r(t69, t7, t68);
		}
		let t77 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), t68, x3, x4, arg8);
		let t78 = iota(0u32);
		x12_0 = ld_u32((t77.as_ptr() as *const u8) as *const u8, t78, 8);
		x12_4 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(4) as *const u8, t78, 8);
		let t79 = ne64(x1, splat64(0u64));
		let t80 = clt_r(t47, t46);
		let t81 = and_r(t79, t80);
		{
			let t82 = splat(x2);
			let t83 = add_r(t82, x7);
			let t84 = add_r(t83, x12_0);
			let t85 = i6db058e1c7ba1d1b(l, lid0, t81, x1, t84, x11);
		}
		x7 = add_r(x7, x12_4);
		x9 = (x9).wrapping_add(x4);
	}
	let t86 = ceq_r(x6, t7);
	if any(&t86) {
		let t87 = add64(x0, splat64(16u64));
		let t88: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((16u64) as u64 as usize));
		let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
		x13 = lo(t89);
		let t90 = cat_w(lo(x13), [Z; 8]);
		x14 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t90);
		x15 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t91 = splat(x15);
			let t92 = clt_r(t91, x13);
			if !(any(&t92)) { break; }
			let t93 = add64(x0, splat64(1360u64));
			let t94: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
			let t95 = add64(t93, splat64((((x15) as u64)).wrapping_mul(16u64)));
			let t96: [usize; 32] = core::array::from_fn(|j| t94[j].wrapping_add(((((x15) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t97 = add64(t95, splat64((0u64).wrapping_mul(8u64)));
			let t98: [usize; 32] = core::array::from_fn(|j| t96[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = if57ece7d7605de02(l, lid0, splat(u32::MAX), t99);
			let t101 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t100);
			let t102 = add64(x0, splat64(1360u64));
			let t103: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
			let t104 = add64(t102, splat64((((x15) as u64)).wrapping_mul(16u64)));
			let t105: [usize; 32] = core::array::from_fn(|j| t103[j].wrapping_add(((((x15) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t106 = add64(t104, splat64((1u64).wrapping_mul(8u64)));
			let t107: [usize; 32] = core::array::from_fn(|j| t105[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
			let t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
			let t109 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t108);
			x14 = (x14).wrapping_add((t101).wrapping_add(t109));
			let t110 = x15;
			x15 = (x15).wrapping_add(1u32);
		}
		let t111 = ne64(x1, splat64(0u64));
		let t112 = ceq_r(t6, t7);
		let t113 = and_r(t111, t112);
		{
			let t114 = splat(x2);
			let t115 = add_r(t114, x7);
			let t116 = cat_w(lo(x13), [Z; 8]);
			x16 = i429dce74af194ebf(l, lid0, t113, x1, t115, t116);
			x17 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t117 = splat(x17);
				let t118 = clt_r(t117, x13);
				let t119 = and_r(t118, t113);
				if !(any(&t119)) { break; }
				let t120 = add64(x0, splat64(1360u64));
				let t121: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
				let t122 = add64(t120, splat64((((x17) as u64)).wrapping_mul(16u64)));
				let t123: [usize; 32] = core::array::from_fn(|j| t121[j].wrapping_add(((((x17) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t124 = add64(t122, splat64((0u64).wrapping_mul(8u64)));
				let t125: [usize; 32] = core::array::from_fn(|j| t123[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
				let t126 = ldj_u64(|j| (t125[j] as *const u8) as *const u8);
				let t127 = if57ece7d7605de02(l, lid0, t113, t126);
				let t128 = i429dce74af194ebf(l, lid0, t113, x1, x16, t127);
				let t129 = add64(x0, splat64(1360u64));
				let t130: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
				let t131 = add64(t129, splat64((((x17) as u64)).wrapping_mul(16u64)));
				let t132: [usize; 32] = core::array::from_fn(|j| t130[j].wrapping_add(((((x17) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t133 = add64(t131, splat64((1u64).wrapping_mul(8u64)));
				let t134: [usize; 32] = core::array::from_fn(|j| t132[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
				let t135 = ldj_u64(|j| (t134[j] as *const u8) as *const u8);
				x16 = i429dce74af194ebf(l, lid0, t113, x1, t128, t135);
				let t136 = x17;
				x17 = (x17).wrapping_add(1u32);
			}
		}
		let t137 = splat(x14);
		res = add_r(x7, t137);
		return res;
	}
	let t138 = splat(2u32);
	let t139 = ceq_r(x6, t138);
	if any(&t139) {
		let t140 = add64(x0, splat64(48u64));
		let t141: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((48u64) as u64 as usize));
		let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
		x18 = lo(t142);
		x19 = t7;
		x20 = x3;
		let mut t143 = live;
		loop {
			let t144 = bits(&t143);
			if t144.count_ones() <= 2 {
				let mut t145 = t144;
				while t145 != 0 {
					let j = t145.trailing_zeros() as usize;
					t145 &= t145 - 1;
					let t146 = words16(x0);
					let mut x0_j: *const u8 = (((t146[32 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8);
					let t147 = words8(x18);
					let mut x18_j: u32 = t147[j];
					let t148 = words8(x19);
					let mut x19_j: u32 = t148[j];
					let mut x20_j: u32 = (x20).wrapping_add(j as u32);
					loop {
						if !(((x20_j) < (x18_j))) { break; }
						let mut t149: bool = (((x0_j.wrapping_add(18768u64 as usize).wrapping_add((((x20_j) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) != (-1i64));
						if t149 {
							t149 = (((x0_j.wrapping_add(18768u64 as usize).wrapping_add((((x20_j) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64));
						}
						let t150: u32;
						if t149 {
							t150 = 1u32;
						} else {
							t150 = 0u32;
						}
						x19_j = (x19_j).wrapping_add(t150);
						x20_j = (x20_j).wrapping_add(x4);
					}
					let mut t151 = words8(x19);
					t151[j] = x19_j as u32;
					x19 = regs8(t151);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t152 = iota(x20);
			let t153 = clt_r(t152, x18);
			t143 = and_r(t143, t153);
			if !(any(&t143)) { break; }
			let t154 = add64(x0, splat64(18768u64));
			let t155: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t156: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t157: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t158 = cat_w(t156, t157);
			let t159 = add64(t154, t158);
			let t160 = add64(t159, splat64((0u64).wrapping_mul(8u64)));
			let t161 = lda_u64(t160, t143);
			let t162 = ne64(t161, splat64(((-1i64) as u64)));
			let t163 = add64(x0, splat64(18768u64));
			let t164: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t166: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t167 = cat_w(t165, t166);
			let t168 = add64(t163, t167);
			let t169 = add64(t168, splat64((1u64).wrapping_mul(8u64)));
			let t170 = lda_u64(t169, t143);
			let t171 = lt64s(splat64(((0i64) as u64)), t170);
			let t172 = and_r(t162, t171);
			let mut t173 = [Z; 8];
			let t174 = and_r(t143, t172);
			let t175 = bic_r(t143, t172);
			{
				let t176 = splat(1u32);
				t173 = bsl_r(t174, t176, t173);
			}
			{
				t173 = bsl_r(t175, t7, t173);
			}
			let t177 = add_r(x19, t173);
			x19 = bsl_r(t143, t177, x19);
			let t178 = and_r(t143, live);
			x20 = x20.wrapping_add(x4);
		}
		let t179 = if51a790d983f2876(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t179);
		let t180 = ne64(x1, splat64(0u64));
		let t181 = ceq_r(t6, t7);
		let t182 = and_r(t180, t181);
		{
			let t183 = splat(x2);
			let t184 = add_r(t183, x7);
			let t185 = cat_w(lo(x19), [Z; 8]);
			let t186 = i6db058e1c7ba1d1b(l, lid0, t182, x1, t184, t185);
		}
		let t187 = cat_w(lo(x19), [Z; 8]);
		let t188 = ief83681099059989(l, lid0, splat(u32::MAX), t187);
		x7 = add_r(x7, t188);
		x21 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t189 = splat(x21);
			let t190 = clt_r(t189, x18);
			if !(any(&t190)) { break; }
			x22 = x3.wrapping_add(x21);
			let t191 = iota(x22);
			let t192 = clt_r(t191, x18);
			let t193 = add64(x0, splat64(18768u64));
			let t194: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t195: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t196: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t197 = cat_w(t195, t196);
			let t198 = add64(t193, t197);
			let t199 = add64(t198, splat64((0u64).wrapping_mul(8u64)));
			let t200 = lda_u64(t199, splat(u32::MAX));
			let t201 = ne64(t200, splat64(((-1i64) as u64)));
			let t202 = and_r(t192, t201);
			let t203 = add64(x0, splat64(18768u64));
			let t204: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t205: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t207 = cat_w(t205, t206);
			let t208 = add64(t203, t207);
			let t209 = add64(t208, splat64((1u64).wrapping_mul(8u64)));
			let t210 = lda_u64(t209, splat(u32::MAX));
			let t211 = lt64s(splat64(((0i64) as u64)), t210);
			x23 = and_r(t202, t211);
			let mut t212 = [Z; 8];
			let t213 = mvn_r(x23);
			if any(&x23) {
				let t214 = add64(x0, splat64(18768u64));
				let t215: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t216: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t217: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t218 = cat_w(t216, t217);
				let t219 = add64(t214, t218);
				let t220 = add64(t219, splat64((0u64).wrapping_mul(8u64)));
				let t221 = lda_u64(t220, x23);
				let t222 = ief83681099059989(l, lid0, x23, t221);
				let t223 = add64(x0, splat64(18768u64));
				let t224: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t227 = cat_w(t225, t226);
				let t228 = add64(t223, t227);
				let t229 = add64(t228, splat64((1u64).wrapping_mul(8u64)));
				let t230 = lda_u64(t229, x23);
				let t231 = ief83681099059989(l, lid0, x23, t230);
				let t232 = add_r(t222, t231);
				t212 = bsl_r(x23, t232, t212);
			}
			{
				t212 = bsl_r(t213, t7, t212);
			}
			let t233 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), t212, x3, x4, arg8);
			let t234 = iota(0u32);
			x24_0 = ld_u32((t233.as_ptr() as *const u8) as *const u8, t234, 8);
			x24_4 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(4) as *const u8, t234, 8);
			let t235 = ne64(x1, splat64(0u64));
			let t236 = and_r(t235, x23);
			{
				let t237 = splat(x2);
				let t238 = add_r(t237, x7);
				let t239 = add_r(t238, x24_0);
				let t240 = add64(x0, splat64(18768u64));
				let t241: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t243: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t244 = cat_w(t242, t243);
				let t245 = add64(t240, t244);
				let t246 = add64(t245, splat64((0u64).wrapping_mul(8u64)));
				let t247 = lda_u64(t246, t236);
				let t248 = i6db058e1c7ba1d1b(l, lid0, t236, x1, t239, t247);
				let t249 = add64(x0, splat64(18768u64));
				let t250: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t253 = cat_w(t251, t252);
				let t254 = add64(t249, t253);
				let t255 = add64(t254, splat64((1u64).wrapping_mul(8u64)));
				let t256 = lda_u64(t255, t236);
				let t257 = i6db058e1c7ba1d1b(l, lid0, t236, x1, t248, t256);
			}
			x7 = add_r(x7, x24_4);
			x21 = (x21).wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t258 = splat(1u32);
	x25 = ceq_r(x6, t258);
	let mut t259 = [Z; 16];
	let t260 = mvn_r(x25);
	{
		let t261 = add64(x0, splat64(2384u64));
		let t262: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((2384u64) as u64 as usize));
		t259 = bsl_w(x25, t261, t259);
	}
	{
		let t263 = add64(x0, splat64(51536u64));
		let t264: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((51536u64) as u64 as usize));
		t259 = bsl_w(t260, t263, t259);
	}
	x26 = t259;
	let t265 = addrs_w(x26, splat(u32::MAX));
	let mut t266 = [Z; 8];
	let t267 = mvn_r(x25);
	{
		let t268 = splat(4096u32);
		t266 = bsl_r(x25, t268, t266);
	}
	{
		let t269 = splat(8192u32);
		t266 = bsl_r(t267, t269, t266);
	}
	x27 = t266;
	x28 = t7;
	x29 = x3;
	let mut t270 = live;
	loop {
		let t271 = bits(&t270);
		if t271.count_ones() <= 2 {
			let mut t272 = t271;
			while t272 != 0 {
				let j = t272.trailing_zeros() as usize;
				t272 &= t272 - 1;
				let t273 = words16(x26);
				let mut x26_j: *const u8 = (((t273[32 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8);
				let t274 = words8(x27);
				let mut x27_j: u32 = t274[j];
				let t275 = words8(x28);
				let mut x28_j: u32 = t275[j];
				let mut x29_j: u32 = (x29).wrapping_add(j as u32);
				loop {
					if !(((x29_j) < (x27_j))) { break; }
					let t276: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t276 = 1u32;
					} else {
						t276 = 0u32;
					}
					x28_j = (x28_j).wrapping_add(t276);
					x29_j = (x29_j).wrapping_add(x4);
				}
				let mut t277 = words8(x28);
				t277[j] = x28_j as u32;
				x28 = regs8(t277);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t278 = iota(x29);
		let t279 = clt_r(t278, x27);
		t270 = and_r(t270, t279);
		if !(any(&t270)) { break; }
		let t280: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t278[r]));
		let t281: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t278[r]));
		let t282 = cat_w(t280, t281);
		let t283 = add64(x26, t282);
		let t284 = lda_u32(t283, t270);
		let t285 = cne_r(t284, t7);
		let mut t286 = [Z; 8];
		let t287 = and_r(t270, t285);
		let t288 = bic_r(t270, t285);
		{
			t286 = bsl_r(t287, t258, t286);
		}
		{
			t286 = bsl_r(t288, t7, t286);
		}
		let t289 = add_r(x28, t286);
		x28 = bsl_r(t270, t289, x28);
		let t290 = and_r(t270, live);
		x29 = x29.wrapping_add(x4);
	}
	let t291 = if51a790d983f2876(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t291);
	let t292 = ne64(x1, splat64(0u64));
	let t293 = ceq_r(t6, t7);
	let t294 = and_r(t292, t293);
	{
		let t295 = splat(x2);
		let t296 = add_r(t295, x7);
		let t297 = cat_w(lo(x28), [Z; 8]);
		x30 = i6db058e1c7ba1d1b(l, lid0, t294, x1, t296, t297);
		let t298 = and_r(x25, t294);
		if any(&t298) {
			let t299 = add64(x0, splat64(24u64));
			let t300: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((24u64) as u64 as usize));
			let t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302 = if57ece7d7605de02(l, lid0, t294, t301);
			let t303 = i429dce74af194ebf(l, lid0, t294, x1, x30, t302);
		}
	}
	let t304 = cat_w(lo(x28), [Z; 8]);
	let t305 = ief83681099059989(l, lid0, splat(u32::MAX), t304);
	let mut t306 = [Z; 8];
	let t307 = mvn_r(x25);
	if any(&x25) {
		let t308 = add64(x0, splat64(24u64));
		let t309: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((24u64) as u64 as usize));
		let t310 = ldj_u64(|j| (t309[j] as *const u8) as *const u8);
		let t311 = if57ece7d7605de02(l, lid0, x25, t310);
		let t312: [uint32x4_t; 8];
		let t313 = bits(&x25);
		if t313.count_ones() <= 2 {
			let t314 = words16(t311);
			let mut t315 = [0u32; 32];
			let mut t316 = t313;
			while t316 != 0 {
				let j = t316.trailing_zeros() as usize;
				t316 &= t316 - 1;
				let t317 = splat64(((t314[32 + j] as u64) << 32 | t314[j] as u64));
				let t318 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t317);
				t315[j] = t318;
			}
			t312 = regs8(t315);
		} else {
			let t319 = ia41c074faecf0fb3(l, lid0, x25, t311);
			t312 = splat(t319);
		}
		t306 = bsl_r(x25, t312, t306);
	}
	{
		t306 = bsl_r(t307, t7, t306);
	}
	let t320 = add_r(t305, t306);
	x7 = add_r(x7, t320);
	res = ic7c944554c99e043(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `delta_instance`.
#[inline(never)]
pub(super) unsafe fn ib21ad43f25f07742(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x5 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = i415a98285a3d2ec4(l, lid0, splat(u32::MAX), x0, x1);
	x4 = add64(t0, splat64((3u64).wrapping_mul(4u64)));
	let t1 = addrs_w(x4, splat(u32::MAX));
	let t2 = add64(x4, splat64((((a0) as u64)).wrapping_mul(4u64)));
	let t3: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(((((a0) as u64)).wrapping_mul(4u64)) as u64 as usize));
	let t4 = ldj_u32(|j| (t3[j] as *const u8) as *const u8);
	let t5 = cge_r(x2, t4);
	{
		let t6 = splat(4294967295u32);
		res = bsl_r(t5, t6, res);
		live = bic_r(live, t5);
	}
	if any(&live) {
		x5 = [Z; 8];
		let mut t7 = live;
		loop {
			let t8 = bits(&t7);
			if t8.count_ones() <= 2 {
				let mut t9 = t8;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = words8(x2);
					let mut x2_j: u32 = t10[j];
					let t11 = words16(x4);
					let mut x4_j: *const u8 = (((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
					let t12 = words8(x5);
					let mut x5_j: u32 = t12[j];
					loop {
						if !((((x4_j.wrapping_add(((((x5_j).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) <= (x2_j))) { break; }
						let t13 = x5_j;
						x5_j = (x5_j).wrapping_add(1u32);
					}
					let mut t14 = words8(x5);
					t14[j] = x5_j as u32;
					x5 = regs8(t14);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t15 = splat(1u32);
			let t16 = add_r(x5, t15);
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t16[r]));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t16[r]));
			let t19 = cat_w(t17, t18);
			let t20 = add64(x4, t19);
			let t21 = lda_u32(t20, t7);
			let t22 = cle_r(t21, x2);
			t7 = and_r(t7, t22);
			if !(any(&t7)) { break; }
			let t23 = x5;
			x5 = sub_r(x5, t7);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r]));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r]));
		let t26 = cat_w(t24, t25);
		let t27 = add64(x4, t26);
		let t28 = lda_u32(t27, live);
		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t28, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		res = bsl_r(live, x5, res);
		live = bic_r(live, live);
	}
	res
}

/// `layer_part`.
#[inline(never)]
pub(super) unsafe fn ib2726b959b786bfe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 64);
	x2 = i37fe9192d745a96a(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 64);
	x3 = ic9090804ad4f297b(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		// Lanes part: each its own rounds.
		let t6 = clt_r(x2, x3);
		t5 = and_r(t5, t6);
		if !(any(&t5)) { break; }
		let t7 = add_r(x2, x3);
		x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1)));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 64);
		let t10 = [Z; 8];
		let t11 = i541d022b206bafb5(l, lid0, t5, t9, x5, t10);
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
		let t21 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t20, 64);
		let t22 = [Z; 8];
		let t23 = i541d022b206bafb5(l, lid0, t18, t21, x2, t22);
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

/// `part_of`.
#[inline(never)]
pub(super) unsafe fn ib281a25c2f3bd954(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(4u64));
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(((0i64) as u64));
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = mul_r(t15, x2);
		let t17 = add_r(t14, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(t12, cat_w(t18, [Z; 8]));
		let t20 = lda_u32(t19, t8);
		let t21 = i0d7e08ef7e60d8b1(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `phase_ixhash`.
#[inline(never)]
pub(super) unsafe fn ib33f5482c646c10c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
	let mut x4 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x4 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = i2d7a9816beac3e5e(l, lid0, live, x0, x2b, x2i, x4);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(0u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x2b).wrapping_add((184u64) as usize) as *const u8, t9, 200);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t11, 200);
		let mut t13x = [0u32; 32];
		let mut t13y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
		for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
		let t14: [uint32x4_t; 8] = [vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))];
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = add64(splat64((((x2b).wrapping_add((4u64) as usize)) as usize as u64)), t26);
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t31 = cat_w(t29, t30);
		let t32 = add64(t28, t31);
		let t33 = lda_u32(t32, t7);
		let t34: [uint32x4_t; 16];
		let t35 = bits(&t7);
		if t35.count_ones() <= 2 {
			let t36 = words16(x0);
			let t37 = words8(t10);
			let t38 = words8(t14);
			let t39 = words16(t23);
			let t40 = words8(t33);
			let mut t41 = [0u32; 64];
			let mut t42 = t35;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = splat64((((((t36[32 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8)) as usize as u64));
				let t44 = splat(t37[j]);
				let t45 = splat(t38[j]);
				let t46 = splat64(((t39[32 + j] as u64) << 32 | t39[j] as u64));
				let t47 = splat(t40[j]);
				let t48 = ie3c6c527a83e5b3c(l, lid0, splat(u32::MAX), t43, t44, t45, t46, t47);
				t41[j] = vgetq_lane_u32::<0>(t48[0]);
				t41[32 + j] = vgetq_lane_u32::<0>(t48[8]);
			}
			t34 = regs16(t41);
		} else {
			t34 = ie3c6c527a83e5b3c(l, lid0, t7, x0, t10, t14, t23, t33);
		}
		t5 = bsl_w(t7, t34, t5);
	}
	let t49 = iota(x1i);
	let t50 = ix_on(live, t49);
	let t51 = ld_u64(x1b as *const u8, t50, 40);
	let t52 = ix_on(live, t49);
	let t53 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t52, 40);
	let t54 = splat(8u32);
	let t55 = mul_r(t54, x3);
	let t56 = add_r(t53, t55);
	let t57: [uint32x4_t; 8] = lo(t56);
	let t58 = add64(t51, cat_w(t57, [Z; 8]));
	sta_u64(t58, live, t5);
}

/// `order_seal_inner`.
#[inline(never)]
pub(super) unsafe fn ib36de6b7efbd391a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let [mut x7, mut x8, mut x9, mut x10_100, mut x10_112] = [[Z; 8]; 5];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = i3d60db828b02a516(l, lid0, live, arg0, arg1_w, arg2_w);
			let t41 = iota(0u32);
			let t42 = ix_on(live, t41);
			x10_100 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(100) as *const u8, t42, 128);
			let t43 = ix_on(live, t41);
			x10_112 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(112) as *const u8, t43, 128);
			let t44 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t45: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t46 = ldj_u32(|j| (t45[j] as *const u8) as *const u8);
			let t47 = splat64(((arg0) as usize as u64));
			x11 = if7427150a26a82ee(l, lid0, live, t47, t46);
			let t48 = addrs_w(x11, live);
			let t49 = splat(384u32);
			let t50 = sub_r(x10_112, t49);
			let t51 = add64(x11, splat64(352u64));
			let t52: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add((352u64) as u64 as usize));
			let t53 = cat_w(lo(t50), [Z; 8]);
			sta_u64(t51, live, t53);
			i3cdb25f3f3ce213e(l, lid0, live, x11, x10_100);
		}
	}
}

/// `cache_next`.
#[inline(never)]
pub(super) unsafe fn ib3908c25c50cfd4b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x2 = lda_u32(t3, live);
	let t4 = splat(28u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	x3 = lda_u32(t7, live);
	let t8 = splat(32u32);
	let t9 = add_r(x1, t8);
	let t10 = splat(4u32);
	let t11 = mul_r(t10, x2);
	let t12 = splat(7u32);
	let t13 = add_r(t11, t12);
	let t14 = splat(!(7u32));
	let t15 = and_r(t13, t14);
	let t16 = add_r(t9, t15);
	let t17 = splat(8u32);
	let t18 = mul_r(t17, x3);
	res = add_r(t16, t18);
	return res;
}

/// `merge_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib40a56375e86000d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = icec580bc440f8f86(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = icec580bc440f8f86(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = icec580bc440f8f86(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = icec580bc440f8f86(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `src_of`.
#[inline(never)]
pub(super) unsafe fn ib41b5a78b74d4aef(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let [mut x6, mut x5_0, mut x5_4, mut x5_8, mut x4_24, mut x4_28, mut x4_32, mut x4_36] = [[Z; 8]; 8];
	let [mut x4_8, mut x4_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = add64(x1, splat64((0u64).wrapping_mul(4u64)));
		let t1 = lda_u32(t0, live);
		let t2 = splat64(((arg0) as usize as u64));
		x4_8 = if7427150a26a82ee(l, lid0, live, t2, t1);
		let t3 = addrs_w(x4_8, live);
		let t4 = add64(x4_8, splat64(344u64));
		let t5: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((344u64) as u64 as usize));
		x4_16 = t4;
		let t6 = addrs_w(x4_16, live);
		x4_32 = lda_u32(x2, live);
		x4_36 = i2a3b7ca4d8c93477(l, lid0, live, x4_8);
		x4_24 = splat(4294967295u32);
		x4_28 = [Z; 8];
		let mut t7 = [[0u8; 40]; 32];
		let t8 = words16(x4_8);
		let t9 = words16(x4_16);
		let t10 = words8(x4_24);
		let t11 = words8(x4_28);
		let t12 = words8(x4_32);
		let t13 = words8(x4_36);
		for j in 0..32 { (t7[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t7[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8)); (t7[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t9[32 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8)); (t7[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t10[j]); (t7[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t11[j]); (t7[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t12[j]); (t7[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t13[j]); }
		for j in 0..32 { { res[j] = (((t7.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = lda_u32(x2, live);
	let t14 = add64(x2, splat64(4u64));
	x5_4 = lda_u32(t14, live);
	let t15 = add64(x2, splat64(8u64));
	x5_8 = lda_u32(t15, live);
	x4_8 = splat64(0u64);
	let t16 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = if7427150a26a82ee(l, lid0, live, t17, x5_0);
	x4_16 = add64(t18, splat64(424u64));
	let t19 = addrs_w(x4_16, live);
	x4_36 = [Z; 8];
	x6 = x5_0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t20 = splat(x7);
		let t21 = clt_r(t20, x5_4);
		let t22 = and_r(t21, live);
		if !(any(&t22)) { break; }
		let t23 = splat64(((arg0) as usize as u64));
		let t24 = i6521578ba54439a8(l, lid0, live, t23, x6);
		let t25 = iota(0u32);
		let t26 = ix_on(live, t25);
		let t27 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t26, 64);
		let t28 = ix_on(live, t25);
		let t29 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t28, 64);
		let t30 = sub_r(t27, t29);
		let t31 = ieade5784f75a55bf(l, lid0, live, (t24.as_ptr() as *const u8), 0u32);
		let t32 = add_r(t30, t31);
		x4_36 = add_r(x4_36, t32);
		let t33 = ix_on(live, t25);
		x6 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t33, 64);
		let t34 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let mut t35 = [[0u8; 40]; 32];
	let t36 = words16(x4_8);
	let t37 = words16(x4_16);
	let t38 = words8(x4_24);
	let t39 = words8(x4_28);
	let t40 = words8(x4_32);
	let t41 = words8(x4_36);
	for j in 0..32 { (t35[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t35[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t36[32 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8)); (t35[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t37[32 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8)); (t35[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t35[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t35[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t35[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); }
	for j in 0..32 { { res[j] = (((t35.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `consolidate_seal_items_n`.
#[inline(always)]
pub(super) unsafe fn ib41bc70139ba6a39(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_put`.
#[inline(never)]
pub(super) unsafe fn ib4accc27c4548351(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8((x0b).wrapping_add((128u64) as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = and_r(t7, t6);
	let t9 = and_r(live, t8);
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			// Lanes part: each its own rounds.
			let t11 = i31b1213b5ff1af03(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = and_r(t10, t13);
			if !(any(&t10)) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 136);
			let t18 = add64(x2, splat64((((x3) as u64)).wrapping_mul(8u64)));
			let t19 = lda_u64(t18, t10);
			id90aa6635912d5e6(l, lid0, t10, t15, t17, x3, t19);
			let t20 = and_r(t10, live);
			let t21 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t22 = ix_on(t9, t0);
		let t23 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t22, 136);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t24, 136);
		let t26 = ix_on(t9, t0);
		let t27 = ld_u32((x0b).wrapping_add((132u64) as usize) as *const u8, t26, 136);
		i8354c0011105e940(l, lid0, t9, t23, t25, t27);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t28, 136);
		let t30 = t29;
		let t31 = splat(1u32);
		let t32 = add_r(t29, t31);
		let t33 = words8(t0);
		stj_u32(t9, t32, |j| (((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t33[j] as usize * 136));
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u32((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t34, 136);
	let t36 = t35;
	let t37 = splat(1u32);
	let t38 = add_r(t35, t37);
	let t39 = words8(t0);
	stj_u32(live, t38, |j| ((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t39[j] as usize * 136));
}

/// `k0_pass_count_items_n`.
#[inline(never)]
pub(super) unsafe fn ib4c209148c437e25(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	let t3 = splat64(((x2) as usize as u64));
	x7 = i0bb623d4d79eb659(l, lid0, live, arg0, t3);
	let t4 = addrs_w(x7, live);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t7 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	res = i394eac75ede6698c(l, lid0, live, x6, x9);
	return res;
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn ib4f1bfca9c455cc6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = iba06be11c7350d67(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `text_it`.
#[inline(never)]
pub(super) unsafe fn ib53200c6c133f469(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 40]; 32] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [[Z; 8]; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 32];
	let t9 = words8(x1_0);
	let t10 = words8(x1_4);
	let t11 = words8(x1_8);
	let t12 = words8(x1_12);
	let t13 = words8(x1_16);
	let t14 = words8(x1_20);
	let t15 = words8(x1_24);
	for j in 0..32 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..32 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `rr_number`.
#[inline(never)]
pub(super) unsafe fn ib660548da04d8878(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i0517f1dee7f62eee(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i7de19a53f870d677(l, lid0, live, &mut (*x0), x1);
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
		let t12: [uint32x4_t; 8] = lo(x4);
		let t13 = add64(x3_0, cat_w(t12, [Z; 8]));
		let t14 = lda_u8(t13, live);
		let t15 = splat(((45i32) as u32));
		let t16 = ceq_r(t14, t15);
		x5 = and_r(t11, t16);
		let t17 = clt_r(x4, x3_12);
		let t18: [uint32x4_t; 8] = lo(x4);
		let t19 = add64(x3_0, cat_w(t18, [Z; 8]));
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: [uint32x4_t; 8] = lo(x4);
		let t23 = add64(x3_0, cat_w(t22, [Z; 8]));
		let t24 = lda_u8(t23, live);
		let t25 = splat(((43i32) as u32));
		let t26 = ceq_r(t24, t25);
		let t27 = orr_r(t21, t26);
		let t28 = and_r(t17, t27);
		let t29 = and_r(live, t28);
		{
			let t30 = x4;
			x4 = sub_r(x4, t29);
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = and_r(live, t31);
		{
			let t33 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = bic_r(live, t32);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = [Z; 16];
			let t35 = and_r(live, x5);
			let t36 = bic_r(live, x5);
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
				// Lanes part: each its own rounds.
				let t40 = clt_r(x4, x3_12);
				t39 = and_r(t39, t40);
				if !(any(&t39)) { break; }
				let t41: [uint32x4_t; 8] = lo(x4);
				let t42 = add64(x3_0, cat_w(t41, [Z; 8]));
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = sub_r(t43, t44);
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: [uint32x4_t; 8] = lo(x8);
				let t48 = sub64(x7, cat_w(t47, [Z; 8]));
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
				let t51: [uint32x4_t; 8] = [vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4)), vld1q_u32(t50xl.as_ptr().add(8)), vld1q_u32(t50xl.as_ptr().add(12)), vld1q_u32(t50xl.as_ptr().add(16)), vld1q_u32(t50xl.as_ptr().add(20)), vld1q_u32(t50xl.as_ptr().add(24)), vld1q_u32(t50xl.as_ptr().add(28))];
				let t52: [uint32x4_t; 8] = [vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4)), vld1q_u32(t50xh.as_ptr().add(8)), vld1q_u32(t50xh.as_ptr().add(12)), vld1q_u32(t50xh.as_ptr().add(16)), vld1q_u32(t50xh.as_ptr().add(20)), vld1q_u32(t50xh.as_ptr().add(24)), vld1q_u32(t50xh.as_ptr().add(28))];
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = orr_r(t46, t54);
				let t56 = and_r(t39, t55);
				{
					let t57 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = bic_r(live, t56);
				}
				let t58 = and_r(t39, live);
				if any(&t58) {
					let t59 = mul64(x6, splat64(10u64));
					let t60: [uint32x4_t; 8] = lo(x8);
					let t61 = add64(t59, cat_w(t60, [Z; 8]));
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = and_r(t39, live);
				let t63 = splat(1u32);
				let t64 = add_r(x4, t63);
				let t65 = x4;
				x4 = t64;
				t39 = and_r(t39, live);
			}
			if any(&live) {
				let mut t66 = [Z; 16];
				let t67 = and_r(live, x5);
				let t68 = bic_r(live, x5);
				{
					let t69 = sub64(splat64(0u64), x6);
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t70 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `layer_index_on`.
#[inline(never)]
pub(super) unsafe fn ib7bbebdcc82f8fe6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(((x2) as u64)));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64(((8i64) as u64)));
	let t7 = add64(splat64(((((((x2) & (!(7u32)))) as i64)) as u64)), t6);
	x3 = lo(t7);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = add64(t9, splat64(36u64));
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		// Lanes part: each its own rounds.
		let t12 = splat(x4);
		let t13 = clt_r(t12, x5);
		t11 = and_r(t11, t13);
		if !(any(&t11)) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: [uint32x4_t; 8] = lo(x3);
		let t17 = add64(t15, cat_w(t16, [Z; 8]));
		x6 = add64(t17, splat64((((x4).wrapping_mul(120u32)) as u64)));
		let t18 = addrs_w(x6, t11);
		let t19 = add64(x6, splat64(0u64));
		let t20: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((0u64) as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let t24 = add64(x6, splat64(4u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((4u64) as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = [Z; 8];
		let t28 = ceq_r(t26, t27);
		let t29 = and_r(t23, t28);
		let t30 = add64(x6, splat64(8u64));
		let t31: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((8u64) as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33 = ceq_r(t32, x1);
		let t34 = and_r(t29, t33);
		let t35 = and_r(t11, t34);
		{
			let t36 = splat(x4);
			res = bsl_r(t35, t36, res);
			live = bic_r(live, t35);
		}
		let t37 = and_r(t11, live);
		let t38 = x4;
		x4 = (x4).wrapping_add(1u32);
		t11 = and_r(t11, live);
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

