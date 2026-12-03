//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encwords`.
pub(super) unsafe fn iaabee2a2a3ed90af(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: u32) {
	let mut x14 = [[0u8; 32]; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15] = [Z2; 12];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z2;
	x3 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t2, 352);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(60u64 as usize) as *const u8, t4, 352);
	let t6: R<2> = lo(t5);
	let t7 = t3 + cat_w(t6, Z2);
	x4 = lda_u32(t7, live);
	let mut t8 = live;
	loop {
		let t9 = x4 - x3;
		let t10 = splat(1u32);
		let t11 = cgt_r(t9, t10);
		t8 = t8 & t11;
		if !any(&t8) { break; }
		let t12 = bits(&t8);
		if t12.count_ones() <= 2 {
			let mut t13 = t12;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = words2(x3);
				let mut x3_j: u32 = t14[j];
				let t15 = words2(x4);
				let mut x4_j: u32 = t15[j];
				let t16 = words2(x5);
				let mut x5_j: u32 = t16[j];
				loop {
					if !(x4_j.wrapping_sub(x3_j) > 1u32) { break; }
					x5_j = x3_j.wrapping_add(x4_j).checked_div(2u32).unwrap_or(0);
					if ((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(352))) as usize as u64)) as u64)).wrapping_add(240u64) as *const *const u8).read_unaligned().wrapping_add((((((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(352))) as usize as u64)) as u64)).wrapping_add(240u64)).wrapping_add(60u64) as *const u32).read_unaligned()).wrapping_add(64u32)).wrapping_add((x5_j).wrapping_mul(32u32))).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) <= ((x2).wrapping_add(j as u32))) {
						x3_j = x5_j;
					} else {
						x4_j = x5_j;
					}
				}
				let mut t17 = words2(x3);
				t17[j] = x3_j as u32;
				x3 = regs2(t17);
				let mut t18 = words2(x4);
				t18[j] = x4_j as u32;
				x4 = regs2(t18);
				let mut t19 = words2(x5);
				t19[j] = x5_j as u32;
				x5 = regs2(t19);
			}
			break;
		}
		let t20 = x3 + x4;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t20[r], vdupq_n_s32(-1))));
		let t21 = ix_on(t8, t1);
		let t22 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t21, 352);
		let t23 = ix_on(t8, t1);
		let t24 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(60u64 as usize) as *const u8, t23, 352);
		let t25 = splat(64u32);
		let t26 = t24 + t25;
		let t27 = splat(32u32);
		let t28 = x5 * t27;
		let t29 = t26 + t28;
		let t30 = splat(8u32);
		let t31 = t29 + t30;
		let t32: R<2> = lo(t31);
		let t33 = t22 + cat_w(t32, Z2);
		let t34 = lda_u32(t33, t8);
		let t35 = iota(x2);
		let t36 = cle_r(t34, t35);
		let t37 = t8 & t36;
		{
			x3 = bsl_r(t37, x5, x3);
		}
		let t38 = t8 & !t36;
		{
			x4 = bsl_r(t38, x5, x4);
		}
	}
	let t39 = ix_on(live, t1);
	let t40 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(60u64 as usize) as *const u8, t39, 352);
	let t41 = splat(64u32);
	let t42 = t40 + t41;
	let t43 = splat(32u32);
	let t44 = x3 * t43;
	x6 = t42 + t44;
	let t45 = ix_on(live, t1);
	let t46 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t45, 352);
	let t47: R<2> = lo(x6);
	let t48 = t46 + cat_w(t47, Z2);
	x7 = lda_u32(t48, live);
	let t49 = ix_on(live, t1);
	let t50 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t49, 352);
	let t51 = splat(12u32);
	let t52 = x6 + t51;
	let t53: R<2> = lo(t52);
	let t54 = t50 + cat_w(t53, Z2);
	x8 = lda_u32(t54, live);
	let t55 = ix_on(live, t1);
	let t56 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t55, 352);
	let t57 = splat(16u32);
	let t58 = x6 + t57;
	let t59: R<2> = lo(t58);
	let t60 = t56 + cat_w(t59, Z2);
	x9 = lda_u32(t60, live);
	let t61 = ix_on(live, t1);
	let t62 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t61, 352);
	let t63 = splat(20u32);
	let t64 = x6 + t63;
	let t65: R<2> = lo(t64);
	let t66 = t62 + cat_w(t65, Z2);
	x10 = lda_u32(t66, live);
	let t67 = ix_on(live, t1);
	let t68 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t67, 352);
	let t69 = splat(24u32);
	let t70 = x6 + t69;
	let t71: R<2> = lo(t70);
	let t72 = t68 + cat_w(t71, Z2);
	x11 = lda_u32(t72, live);
	let t73 = ix_on(live, t1);
	let t74 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t73, 352);
	let t75 = splat(28u32);
	let t76 = x6 + t75;
	let t77: R<2> = lo(t76);
	let t78 = t74 + cat_w(t77, Z2);
	x12 = lda_u32(t78, live);
	let t79 = ix_on(live, t1);
	let t80 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t79, 352);
	let t81 = splat(8u32);
	let t82 = x6 + t81;
	let t83: R<2> = lo(t82);
	let t84 = t80 + cat_w(t83, Z2);
	let t85 = lda_u32(t84, live);
	let t86 = iota(x2);
	x13 = t86 - t85;
	let t87 = splat(1u32);
	let t88 = ceq_r(x9, t87);
	let mut t89 = Z2;
	let t90 = live & t88;
	let t91 = live & !t88;
	{
		t89 = bsl_r(t90, t0, t89);
	}
	{
		t89 = bsl_r(t91, x10, t89);
	}
	let t92 = splat(2u32);
	let t93 = ceq_r(x9, t92);
	let mut t94 = Z2;
	let t95 = live & t93;
	let t96 = live & !t93;
	{
		t94 = bsl_r(t95, t0, t94);
	}
	{
		t94 = bsl_r(t96, x11, t94);
	}
	let t97 = i49fcddcd193505a4(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, t89, t94, x12);
	let t98 = words2(live);
	for j in 0..8 { if t98[j] != 0 { core::ptr::copy(((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	let t99 = ceq_r(x9, t87);
	let t100 = live & t99;
	if any(&t100) {
		let t101 = ieff4f4cd5216225f(l, lid0, t100, x0b.wrapping_add(240u64 as usize), x0i, x10, x11);
		let t102 = words2(t100);
		for j in 0..8 { if t102[j] != 0 { core::ptr::copy(((t101.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	}
	let t103 = ceq_r(x8, t0);
	let mut t104 = Z2;
	let t105 = live & t103;
	let t106 = live & !t103;
	{
		let t107 = splat(48u32);
		t104 = bsl_r(t105, t107, t104);
	}
	{
		let t108 = splat(56u32);
		t104 = bsl_r(t106, t108, t104);
	}
	let t109 = x7 + t104;
	let t110 = splat64(x1 as usize as u64);
	x15 = i1c43e472eaa43ec5(l, lid0, live, t110, t109, 8u32);
	let t111 = ceq_r(x9, t92);
	let mut t112 = Z2;
	let t113 = live & t111;
	let t114 = live & !t111;
	{
		t112 = bsl_r(t113, x11, t112);
	}
	{
		t112 = bsl_r(t114, t0, t112);
	}
	let t115 = i46f477d2e264a312(l, lid0, live, x0b, x0i, x1, x7, x14.as_mut_ptr() as *const u8, 0u32, x8, t112, x13);
	let t116 = t81 * x13;
	let t117 = x15 + t116;
	let t118 = words2(t117);
	stj_u64(live, t115, |j| (x1 as *mut u8).add(t118[j] as usize * 1));
}

/// `merge_encplan_items_n`.
pub(super) unsafe fn iaafbf61ffd49dd92(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = ic5c5ee0475732fa7(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `phase_encsum`.
pub(super) unsafe fn iaafc637742b5e9b7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let [mut x2, mut x3, mut x4] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1);
	let t1 = splat(6u32);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(96u64 as usize) as *const u8, t6, 352);
	let mut t8x = [0u32; 8];
	let mut t8y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t8x.as_mut_ptr().add(4 * r), t4[r]); vst1q_u32(t8y.as_mut_ptr().add(4 * r), t7[r]); }
	for j in 0..8 { t8x[j] = (t8x[j] as u32).checked_rem(t8y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t8x.as_ptr().add(0)), vld1q_u32(t8x.as_ptr().add(4))]);
	let mut t9x = [0u32; 8];
	let mut t9y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_div(t9y[j] as u32).unwrap_or(0) as u32; }
	let t10: R<2> = R([vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4))]);
	let t11 = ix_on(live, t5);
	let t12 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(96u64 as usize) as *const u8, t11, 352);
	let mut t13x = [0u32; 8];
	let mut t13y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_div(t13y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4))]);
	let t14 = ix_on(live, t5);
	let t15 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(184u64 as usize) as *const u8, t14, 352);
	let t16 = ia3a6c99513ec2d1b(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, t15, x4);
	let t17 = cge_r(x2, t16);
	let t18 = live & t17;
	{
		live = live & !t18;
	}
	if any(&live) {
		let t19 = i49fcddcd193505a4(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, x4, x2, x3);
		let t20 = i7d875849d0b8322a(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, x4, x3, x2);
		i887787737c45834e(l, lid0, live, x0b, x0i, t19.as_ptr() as *const u8, 0u32, t20);
	}
}

/// `consolidate_segments_items_inner`.
pub(super) unsafe fn iab062673f0e2c523(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = if83592374da08949(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = if83592374da08949(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `part_of`.
pub(super) unsafe fn iab223fa3e2dc7c8e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = Z4;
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
		let t18: R<2> = lo(t17);
		let t19 = t12 + cat_w(t18, Z2);
		let t20 = lda_u32(t19, t8);
		let t21 = i0f9ea253dcd96c4f(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `rel_own_len`.
#[inline]
pub(super) unsafe fn iab27b13fd62717fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(40u32).wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `names_of`.
pub(super) unsafe fn iab2a5ccbf31c0fcb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = i09defec436cd3d48(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ia5e1fb37fb17acf3(l, lid0, live, t1, x1);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5 = ceq_r(x2, t4);
	let t6 = splat(42u32);
	let t7 = ceq_r(x2, t6);
	let t8 = t5 | t7;
	let t9: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r])));
	let t10 = iota(0u32);
	let t11 = words2(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14 = tst_r(t13, t13);
	let t15 = live & !t14;
	let mut t16: R<2> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18 = cge_r(x2, t17);
		let t19 = t15 & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21: R<2>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = words2(x1);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i5dec4e2367fcf2fc(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = regs2(t24);
			} else {
				t21 = i097935bc927b0af7(l, lid0, t19, x0, x1);
			}
			t20 = bsl_r(t19, t21, t20);
		}
		t16 = bsl_r(t15, t20, t16);
	}
	let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r])));
	let t28 = words2(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<2> = R(core::array::from_fn(|r| vmulq_u32(t10[r], vdupq_n_u32(56))));
	let t31: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t10[r], vdupq_n_u32(56))));
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = idce04577c02d9052(l, lid0, live, t29, x1, t34);
	let t36: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r])));
	let t37 = words2(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn iab567949d7cf633f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i2df0dfb5482fd82d(l, lid0, live, x0, x1, x2, x3);
	let t1 = ia9526baa863f6ee2(l, lid0, live, x0, x1, x2, x3);
	res = t0.wrapping_add(t1);
	return res;
}

/// `delta_start`.
pub(super) unsafe fn iabe0aabb0a2fc470(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words2(x3);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = if229e26828adcf7e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(280)), t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t3 = regs4(t6);
		} else {
			t3 = ib8a5cfb10f5b178a(l, lid0, t0, x0b, x0i, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<2>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = words4(x4);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = regs2(t14);
		} else {
			t11 = idf1bf0d3e4699a50(l, lid0, t0, x4);
		}
		let t17 = !t11;
		let t18 = t0 & t17;
		if any(&t18) {
			let t19: R<2>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = words4(x4);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = regs2(t22);
			} else {
				t19 = i80d312a2d43f62e0(l, lid0, t18, x4);
			}
			let t25 = x2 + t19;
			res = bsl_r(t18, t25, res);
			live = live & !t18;
		}
		let t26 = t0 & live;
		if any(&t26) {
			let t27: R<2>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let t29 = words4(x4);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				t27 = ibac6f3f262721009(l, lid0, t26, x4);
			}
			let t33 = x2 + t27;
			x2 = bsl_r(t26, t33, x2);
			let t34: R<2>;
			let t35 = bits(&t26);
			if t35.count_ones() <= 2 {
				let t36 = words4(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				t34 = i6f108149736d4ed5(l, lid0, t26, x4);
			}
			x3 = t34;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `order_seal_items_n`.
pub(super) unsafe fn iac3272720ea9cfde(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i82acf252ea7e1c6e(l, lid0, live, x0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `wave_head_claim_items_n`.
#[inline]
pub(super) unsafe fn iac6d425001a84325(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `delta_start`.
pub(super) unsafe fn iac8fa1ff71d38cba(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words2(x3);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = if229e26828adcf7e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(472)), t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t3 = regs4(t6);
		} else {
			t3 = i854721e69febe48f(l, lid0, t0, x0b, x0i, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<2>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = words4(x4);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = regs2(t14);
		} else {
			t11 = idf1bf0d3e4699a50(l, lid0, t0, x4);
		}
		let t17 = !t11;
		let t18 = t0 & t17;
		if any(&t18) {
			let t19: R<2>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = words4(x4);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = regs2(t22);
			} else {
				t19 = i80d312a2d43f62e0(l, lid0, t18, x4);
			}
			let t25 = x2 + t19;
			res = bsl_r(t18, t25, res);
			live = live & !t18;
		}
		let t26 = t0 & live;
		if any(&t26) {
			let t27: R<2>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let t29 = words4(x4);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				t27 = ibac6f3f262721009(l, lid0, t26, x4);
			}
			let t33 = x2 + t27;
			x2 = bsl_r(t26, t33, x2);
			let t34: R<2>;
			let t35 = bits(&t26);
			if t35.count_ones() <= 2 {
				let t36 = words4(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				t34 = i6f108149736d4ed5(l, lid0, t26, x4);
			}
			x3 = t34;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `rl`.
pub(super) unsafe fn iac98e9ce7091c25a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(x2);
	let t3 = t1 + t2;
	let t4 = splat(4u32);
	let t5 = t4 * t3;
	let t6 = splat(384u32);
	let t7 = t6 + t5;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	res = lda_u32(t9, live);
	return res;
}

/// `merge_xpasses_items_n`.
pub(super) unsafe fn iacdf5f0959f402b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t8 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t9 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn iad015c3c7c3e72a6(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			x29 = 0u32;
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<2>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = regs2(t10);
						t7 = t8;
					}
					let t13 = t7 & live;
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							i1f8468974e8540cf(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<2>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = iec2e79892b40397a(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = regs2(t18);
					x32 = t16;
					let mut t25 = Z2;
					let t26 = live & x32;
					let t27 = live & !x32;
					{
						let t28 = splat(1u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						t25 = bsl_r(t27, t2, t25);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t25)[j]);
					}
					let t30 = x32 & live;
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z2;
					let t32 = live & x32;
					let t33 = live & !x32;
					if any(&t32) {
						let t34: R<2>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i8d46485141a3cad3(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = regs2(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i8d46485141a3cad3(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = bsl_r(t32, t34, t31);
					}
					{
						t31 = bsl_r(t33, t2, t31);
					}
					let t48 = bits(&live);
					let t49 = words2(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						i1f8468974e8540cf(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `wave_source_scan_items_inner`.
pub(super) unsafe fn iad0c01e388d27758(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ibb9dadf8b3e0a6aa(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ibb9dadf8b3e0a6aa(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_f17_group`.
pub(super) unsafe fn iad3cc44ffa25869a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((44u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2: R<2> = lo(x3);
	let t3: R<2> = lo(t1);
	let t4 = cat_w(t2, Z2) * cat_w(t3, Z2);
	let t5 = shr64(t4, 35u64 as u32);
	x4 = lo(t5);
	let t6 = x1 + splat64((20u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t7 = lda_u32(t6, live);
	let t8 = splat(64u32);
	let t9 = x4 * t8;
	x5 = t7 + t9;
	let t10: R<2> = lo(x5);
	let t11 = shl64(cat_w(t10, Z2), 32u64 as u32);
	let t12 = x1 + splat64((40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t13 = lda_u32(t12, live);
	let t14 = x4 * t13;
	let t15 = x3 - t14;
	let t16: R<2> = lo(t15);
	res = t11 | cat_w(t16, Z2);
	return res;
}

/// `fx_checked_here`.
pub(super) unsafe fn iad83fdcc2136c0f8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = splat(8u32);
	let t4 = t3 * x1;
	let t5 = splat(5u32);
	let t6 = t4 + t5;
	let t7 = splat(4u32);
	let t8 = t7 * t6;
	let t9 = splat(448u32);
	let t10 = t9 + t8;
	let t11: R<2> = lo(t10);
	let t12 = t2 + cat_w(t11, Z2);
	x2 = lda_u32(t12, live);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 256);
	let t15 = ceq_r(t14, t7);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t16, 256);
	let t18 = splat(1u32);
	let t19 = ceq_r(t17, t18);
	let t20 = t15 & t19;
	let t21 = live & t20;
	if any(&t21) {
		let t22 = ceq_r(x2, t18);
		let t23 = ix_on(t21, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 256);
		let t25 = t3 * x1;
		let t26 = t25 + t7;
		let t27 = t7 * t26;
		let t28 = t9 + t27;
		let t29: R<2> = lo(t28);
		let t30 = t24 + cat_w(t29, Z2);
		let t31 = lda_u32(t30, t21);
		let t32 = ix_on(t21, t0);
		let t33 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t32, 256);
		let t34 = ceq_r(t31, t33);
		let t35 = t22 & t34;
		res = bsl_r(t21, t35, res);
		live = live & !t21;
	}
	if any(&live) {
		let t36 = ix_on(live, t0);
		let t37 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t36, 256);
		let t38 = ceq_r(t37, t7);
		let t39 = t38 & live;
		if any(&t39) {
			let t40 = splat(3u32);
			let t41 = ceq_r(x2, t40);
			res = bsl_r(live, t41, res);
			live = live & !live;
		}
		if any(&live) {
			let t42 = Z2;
			let t43 = ceq_r(x2, t42);
			res = bsl_r(live, t43, res);
			live = live & !live;
		}
	}
	res
}

/// `wave_head_settle_items_inner`.
pub(super) unsafe fn iadb11ee4755c3e7f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ibbcf50575d04d27e(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ibbcf50575d04d27e(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `ch_recursive`.
#[inline]
pub(super) unsafe fn iadb4bb4e48cf2d97(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x4 = i11e4c49613bc6079(l, lid0, live, x0, x2, x3);
	res = i165aac099f28d54b(l, lid0, live, x0, x1, x2, x4, x4);
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn iadc6f1702af9186f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = i1f7911cc5fc8b50a(l, lid0, t0, x0, t9);
		}
		x5 = i5fc238bd2ffd3de6(l, lid0, t0, x1, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = if5b4bcc41cd9f87d(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn iae1c906f9749bb0e(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib9095dc7400979d4(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib9095dc7400979d4(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `text_unicode`.
pub(super) unsafe fn iae8ca85df2089e96(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1 as *const u32).read_unaligned();
	let mut t0: bool = x2 < a0;
	if t0 {
		t0 = ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as i32) == 123i32;
	}
	if t0 {
		x3 = x2.wrapping_add(1u32);
		x4 = x3;
		loop {
			let mut t1: bool = x4 < a0;
			if t1 {
				t1 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
			}
			if !t1 { break; }
			let t2 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t3: u32;
		if ((x4) < (a0)) {
			t3 = x4.wrapping_add(1u32);
		} else {
			t3 = x4;
		}
		x5 = t3;
	} else {
		x3 = x2;
		let t4 = i7931f2f52c8e6078(l, lid0, live, a1, x2, a0, 4u32);
		x5 = t4;
		x4 = t4;
		if ((x4) == (4294967295u32)) {
			res = 4294967295u32;
			return res;
		}
	}
	x6 = i9a2495a57453add1(l, lid0, live, a1, x3, x4);
	(x1 as *mut u32).write_unaligned(x5);
	if ((x6) == (4294967295u32)) {
		res = 4294967295u32;
		return res;
	}
	let mut t5: bool = x6 >= 55296u32;
	if t5 {
		t5 = x6 < 56320u32;
	}
	let mut t6: bool = t5;
	if t6 {
		t6 = x5.wrapping_add(1u32) < a0;
	}
	let mut t7: bool = t6;
	if t7 {
		t7 = ((a1.wrapping_add((x5 as u64) as usize) as *const u8).read_unaligned() as i32) == 92i32;
	}
	let mut t8: bool = t7;
	if t8 {
		t8 = ((a1.wrapping_add((x5.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as i32) == 117i32;
	}
	if t8 {
		x7 = i7931f2f52c8e6078(l, lid0, live, a1, x5.wrapping_add(2u32), a0, 4u32);
		let t9: u32;
		if ((x7) == (4294967295u32)) {
			t9 = 4294967295u32;
		} else {
			t9 = i9a2495a57453add1(l, lid0, live, a1, x5.wrapping_add(2u32), x7);
		}
		x8 = t9;
		let mut t10: bool = x8 >= 56320u32;
		if t10 {
			t10 = x8 < 57344u32;
		}
		if t10 {
			(x1 as *mut u32).write_unaligned(x7);
			res = 65536u32.wrapping_add(x6.wrapping_sub(55296u32).wrapping_shl(10u32 as u32)).wrapping_add(x8.wrapping_sub(56320u32));
			return res;
		}
	}
	let t11 = i7a843731b7f7d17b(l, lid0, live, x6);
	let t12: u32;
	if t11 {
		t12 = x6;
	} else {
		t12 = 4294967295u32;
	}
	res = t12;
	return res;
}

