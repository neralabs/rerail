//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `pl_init`.
pub(super) unsafe fn i25a9945f2025dea0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1f: u32, x1s: u32) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	let t1: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(0u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let t2 = words2(t1);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t2[j] as usize * 1));
	let t3: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let t4 = words2(t3);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
	let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(408u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let t6 = words2(t5);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
	let t7 = Z2;
	let t8: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let t9 = words2(t8);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t9[j] as usize * 1));
	let t10: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(20u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let t11 = words2(t10);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(416u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let t13 = words2(t12);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
	let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(420u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
	let t15 = words2(t14);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t16 = splat((x2 as u8) as u32);
		let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(24u32).wrapping_add(x2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
		let t18 = words2(t17);
		stj_u8(live, t16, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
		let t19 = splat(0u8 as u32);
		let t20: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(88u32).wrapping_add(x2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
		let t21 = words2(t20);
		stj_u8(live, t19, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(152u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
		let t23 = words2(t22);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
		let t24: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(424u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
		let t25 = words2(t24);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
		let t26: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(680u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
		let t27 = words2(t26);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
		let t28: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(936u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
		let t29 = words2(t28);
		stj_u64(live, t0, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = splat(4294967295u32);
		let t31: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(1448u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(x1s))));
		let t32 = words2(t31);
		stj_u32(live, t30, |j| (x0 as *mut u8).add(t32[j] as usize * 1));
		let t33 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i25de595641eb1ce0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>) -> R<4> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = lo(t0);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = x7 * t1;
	x9 = x5 ^ x8;
	x10 = R(core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x11 = x9 ^ x10;
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = x11 * t2;
	x13 = R(core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))));
	x14 = x12 ^ x13;
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = x14 * t3;
	x16 = R(core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x17 = x15 ^ x16;
	let t4 = splat(668265263u32);
	x18 = x17 * t4;
	x19 = R(core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	x20 = x18 ^ x19;
	x21 = cat_w(lo(x17), Z2);
	x22 = cat_w(lo(x20), Z2);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `fx_runs`.
pub(super) unsafe fn i25e50bbb5e62829e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 48);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t3, 48);
	let t5 = t4 + x2;
	let t6: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t5[r])));
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t5[r])));
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i09ae6b003498f218(l, lid0, live, x0, t10);
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
pub(super) unsafe fn i260430ce61f49ef4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	res = i6416d751ff0676a5(l, lid0, live, t0);
	return res;
}

/// `po_price`.
pub(super) unsafe fn i26264c157f897009(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> [[u8; 48]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4 = [[0u8; 48]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x15] = [Z2; 9];
	let [mut x10, mut x14, mut x16, mut x17] = [Z4; 4];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 48));
	let t3 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t3[j] as usize * 48));
	let t4 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t4[j] as usize * 48));
	let t5 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t5[j] as usize * 48));
	let t6 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t6[j] as usize * 48));
	let t7 = Z2;
	let t8 = words2(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t8[j] as usize * 48));
	let t9 = words2(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t9[j] as usize * 48));
	x5 = ic9fb086fe5f7ba05(l, lid0, live, x0, x1b, x1i, x2);
	x8 = if1f4199c45f5fdfe(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x6);
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = ix_on(live, t10);
	let t14 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t13, 64);
	let t15 = splat(1448u32);
	let t16 = t14 + t15;
	let t17 = splat(4u32);
	let t18 = t17 * x2;
	let t19 = t16 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t12 + cat_w(t20, Z2);
	let t22 = lda_u32(t21, live);
	x9 = ceq_r(t22, x8);
	let t23 = ix_on(live, t10);
	let t24 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t23, 64);
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
	let t27 = splat(936u32);
	let t28 = t26 + t27;
	let t29 = splat(8u32);
	let t30 = t29 * x2;
	let t31 = t28 + t30;
	let t32: R<2> = lo(t31);
	let t33 = t24 + cat_w(t32, Z2);
	x10 = lda_u64(t33, live);
	let t34 = i9a55abe1162de748(l, lid0, live, x0, x1b, x1i, x2);
	let t35 = !t34;
	let t36 = live & t35;
	let mut t37: R<2> = t35;
	if any(&t36) {
		let t38 = i91ad421d7d10935b(l, lid0, t36, x0, x1b, x1i, x2);
		let t39 = ix_on(t36, t10);
		let t40 = ld_u64(x1b as *const u8, t39, 64);
		let t41: R<4>;
		let t42 = bits(&t36);
		if t42.count_ones() <= 2 {
			let t43 = words4(t40);
			let mut t44 = [0u32; 16];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, 26u32);
				let t47: u64 = t46 as u64;
				t44[j] = t47 as u32;
				t44[8 + j] = (t47 >> 32) as u32;
			}
			t41 = regs4(t44);
		} else {
			t41 = i655228825d41843c(l, lid0, t36, t40, 26u32);
		}
		let t48 = eq64(t38, t41);
		t37 = bsl_r(t36, t48, t37);
	}
	let t49 = live & t37;
	if any(&t49) {
		let t50 = splat(1u32);
		let t51 = words2(t1);
		stj_u32(t49, t50, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t51[j] as usize * 48));
		let mut t52 = Z4;
		let t53 = t49 & x9;
		let t54 = t49 & !x9;
		{
			let t55 = lt64(x10, splat64(65536u64));
			let mut t56 = Z4;
			let t57 = t53 & t55;
			let t58 = t53 & !t55;
			{
				t56 = bsl_w(t57, x10, t56);
			}
			{
				let t59 = splat64(65536u64);
				t56 = bsl_w(t58, t59, t56);
			}
			t52 = bsl_w(t53, t56, t52);
		}
		{
			let t60 = splat64(65536u64);
			t52 = bsl_w(t54, t60, t52);
		}
		let t61 = words2(t1);
		stj_u64(t49, t52, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t61[j] as usize * 48));
		let mut t62 = Z2;
		let t63 = t49 & x9;
		let t64 = t49 & !x9;
		{
			let t65 = splat(7u32);
			t62 = bsl_r(t63, t65, t62);
		}
		{
			let t66 = splat(5u32);
			t62 = bsl_r(t64, t66, t62);
		}
		let t67 = splat(128u32);
		let t68 = t62 | t67;
		let t69 = words2(t1);
		stj_u32(t49, t68, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t69[j] as usize * 48));
		let t70 = ix_on(t49, t1);
		let t71 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t70, 48);
		let t72 = words2(t1);
		stj_u64(t49, t71, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t72[j] as usize * 48));
		let t73 = words2(t49);
		for j in 0..8 { if t73[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		live = live & !t49;
	}
	if any(&live) {
		let t74 = if88781f810fdb086(l, lid0, live, x0, x1b, x1i, x2, &mut x11, &mut x12);
		let t75 = splat(4294967295u32);
		let t76 = ceq_r(t74, t75);
		let t77 = live & t76;
		let mut t78: R<2> = t76;
		if any(&t77) {
			let t79 = ix_on(t77, t10);
			let t80 = ld_u64(x1b as *const u8, t79, 64);
			let t81 = ib639298a02d196f3(l, lid0, t77, x0, x1b, x1i, x2);
			let t82 = ic9fb086fe5f7ba05(l, lid0, t77, x0, x1b, x1i, x2);
			let t83: R<2>;
			let t84 = bits(&t77);
			if t84.count_ones() <= 2 {
				let t85 = words4(t80);
				let t86 = words4(t81);
				let t87 = words2(t82);
				let mut t88 = [0u32; 8];
				let mut t89 = t84;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), ((t85[8 + j] as u64) << 32 | t85[j] as u64) as usize as *const u8, ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
					t88[j] = t90;
				}
				t83 = regs2(t88);
			} else {
				t83 = iec951196566f6949(l, lid0, t77, t80, t81, t82);
			}
			let t91 = cne_r(t83, t75);
			t78 = bsl_r(t77, t91, t78);
		}
		let t92 = live & t78;
		{
			let t93 = words2(t92);
			for j in 0..8 { if t93[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = live & !t92;
		}
		if any(&live) {
			let t94 = cne_r(x12, t75);
			let mut t95 = Z2;
			let t96 = live & t94;
			let t97 = live & !t94;
			{
				t95 = bsl_r(t96, x12, t95);
			}
			{
				t95 = bsl_r(t97, x11, t95);
			}
			x13 = t95;
			x14 = ic6fe18415dee801c(l, lid0, live, x5, x8, &mut x7);
			let t98 = splat(1u32);
			let t99 = words2(t1);
			stj_u32(live, t98, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t99[j] as usize * 48));
			let t100: R<4>;
			let t101 = bits(&live);
			if t101.count_ones() <= 2 {
				let t102 = words2(x13);
				let mut t103 = [0u32; 16];
				let mut t104 = t101;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t102[j], 0u64, 0u32);
					t103[j] = vgetq_lane_u32::<0>(t105[0]);
					t103[8 + j] = vgetq_lane_u32::<0>(t105[2]);
				}
				t100 = regs4(t103);
			} else {
				t100 = i977548d325894b7d(l, lid0, live, a0, x13, t0, t7);
			}
			let t106 = words2(t1);
			stj_u64(live, t100, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t106[j] as usize * 48));
			let t107: R<4>;
			let t108 = bits(&live);
			if t108.count_ones() <= 2 {
				let t109 = words2(x13);
				let t110 = words4(x14);
				let t111 = words2(x7);
				let mut t112 = [0u32; 16];
				let mut t113 = t108;
				while t113 != 0 {
					let j = t113.trailing_zeros() as usize;
					t113 &= t113 - 1;
					let t114: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t115 = ic77589f597a598e5(l, lid0, a0, t109[j], (t110[8 + j] as u64) << 32 | t110[j] as u64, t111[j], t114);
					t112[j] = vgetq_lane_u32::<0>(t115[0]);
					t112[8 + j] = vgetq_lane_u32::<0>(t115[2]);
				}
				t107 = regs4(t112);
			} else {
				t107 = if00dbc03412af296(l, lid0, live, a0, x13, x14, x7, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
			}
			let t116 = words2(t1);
			stj_u64(live, t107, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t116[j] as usize * 48));
			let t117 = i9a55abe1162de748(l, lid0, live, x0, x1b, x1i, x2);
			let t118 = !t117;
			let t119 = live & t118;
			if any(&t119) {
				let t120 = splat64(65536u64);
				let t121 = words2(t1);
				stj_u64(t119, t120, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t121[j] as usize * 48));
				let t122 = splat(5u32);
				let t123 = words2(t1);
				stj_u32(t119, t122, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t123[j] as usize * 48));
				let t124 = t119 & x9;
				{
					let t125 = lt64(x10, splat64(65536u64));
					let mut t126 = Z4;
					let t127 = t124 & t125;
					let t128 = t124 & !t125;
					{
						t126 = bsl_w(t127, x10, t126);
					}
					{
						t126 = bsl_w(t128, t120, t126);
					}
					let t129 = words2(t1);
					stj_u64(t124, t126, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t129[j] as usize * 48));
					let t130 = splat(7u32);
					let t131 = words2(t1);
					stj_u32(t124, t130, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t131[j] as usize * 48));
				}
				let t132 = ix_on(t119, t1);
				let t133 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t132, 48);
				let t134 = splat(128u32);
				let t135 = t133 | t134;
				let t136 = words2(t1);
				stj_u32(t119, t135, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t136[j] as usize * 48));
				let t137 = ix_on(t119, t1);
				let t138 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t137, 48);
				let t139 = words2(t1);
				stj_u64(t119, t138, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t139[j] as usize * 48));
				let t140 = words2(t119);
				for j in 0..8 { if t140[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = live & !t119;
			}
			if any(&live) {
				let t141 = ix_on(live, t1);
				let t142 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t141, 48);
				x16 = i7cc0abc324f8eabb(l, lid0, live, x0, x1b, x1i, x2, x13, x8, t142, &mut x15);
				let mut t143 = Z4;
				let t144 = live & x9;
				let t145 = live & !x9;
				{
					t143 = bsl_w(t144, x10, t143);
				}
				{
					t143 = bsl_w(t145, x16, t143);
				}
				let t146 = words2(t1);
				stj_u64(live, t143, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t146[j] as usize * 48));
				let mut t147 = Z2;
				let t148 = live & x9;
				let t149 = live & !x9;
				{
					let t150 = splat(7u32);
					t147 = bsl_r(t148, t150, t147);
				}
				{
					t147 = bsl_r(t149, x15, t147);
				}
				let t151 = words2(t1);
				stj_u32(live, t147, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t151[j] as usize * 48));
				let t152 = cne_r(x6, t7);
				let t153 = live & t152;
				if any(&t153) {
					let t154 = ix_on(t153, t1);
					let t155 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t154, 48);
					let t156 = lt64(splat64(65536u64), t155);
					let t157 = t153 & t156;
					{
						let t158 = splat64(65536u64);
						let t159 = words2(t1);
						stj_u64(t157, t158, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t159[j] as usize * 48));
					}
					let t160 = ix_on(t153, t1);
					let t161 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t160, 48);
					let t162 = splat(128u32);
					let t163 = t161 | t162;
					let t164 = words2(t1);
					stj_u32(t153, t163, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t164[j] as usize * 48));
				}
				let t165 = ix_on(live, t1);
				let t166 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t165, 48);
				let t167 = words2(t1);
				stj_u64(live, t166, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t167[j] as usize * 48));
				let t168 = cne_r(x6, t7);
				let mut t169 = Z4;
				let t170 = live & t168;
				let t171 = live & !t168;
				{
					let t172 = splat64(18446744073709551615u64);
					t169 = bsl_w(t170, t172, t169);
				}
				if any(&t171) {
					let t173 = i23dfde93400a8a35(l, lid0, t171, x0, x1b, x1i, x2, x3, x16);
					t169 = bsl_w(t171, t173, t169);
				}
				x17 = t169;
				let t174 = ne64(x17, splat64(18446744073709551615u64));
				let t175 = live & t174;
				{
					let t176 = words2(t1);
					stj_u64(t175, x17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t176[j] as usize * 48));
				}
				let t177 = words2(live);
				for j in 0..8 { if t177[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = live & !live;
			}
		}
	}
	res
}

/// `merge_stats_inner`.
pub(super) unsafe fn i26319e801e113744(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	let t23 = i2336352a7e65214f(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	if93e2e75e4a8051e(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `wv_flips`.
pub(super) unsafe fn i263a0c78724369ea(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: i32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = i263e13c2604cb973(l, lid0, live, t2, x1);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 112);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t8);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = iac98e9ce7091c25a(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 112);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t18);
			let t23 = words2(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = i6ce1b54b64f24803(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = i6ce1b54b64f24803(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33 = ceq_r(t32, x3);
			t31 = bsl_r(t30, t33, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `st_neg`.
pub(super) unsafe fn i263e13c2604cb973(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	let t6 = splat(1u32);
	let t7 = t5 & t6;
	let t8 = Z2;
	res = cne_r(t7, t8);
	return res;
}

/// `merge_place_inner`.
pub(super) unsafe fn i265dc3928df51921(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i12d517358c70e972(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `src_place_pass`.
pub(super) unsafe fn i269a7797e86f0e27(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t1 = x8 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x3 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = ic74458d11641c161(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t4);
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i26baeda43a1752b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `named_row`.
pub(super) unsafe fn i26e4745736502b73(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [0u8; 12];
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a1);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a2);
	x5 = Z2;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t0: u32 = ((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x8);
			let t1 = splat64(arg0 as usize as u64);
			let t2 = splat(a3 as u32);
			let t3 = splat(t0);
			let t4 = ib22974c45b223b2c(l, lid0, live, t1, t2, x2, t3);
			let t5 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t5] = bsl_w(live, t4, x7[t5]);
			let t6 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(a4 as u32);
		let t9 = i190818f17308f481(l, lid0, live, t7, t8, &mut x7, &mut x9);
		let t10 = live & t9;
		{
			let t11 = splat(1u32.wrapping_shl(x6 as u32));
			let t12 = x5 | t11;
			x5 = bsl_r(t10, t12, x5);
			let t13 = iota(x3i);
			let t14 = words2(t13);
			stj_u32(t10, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 12));
		}
		let t15 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_string`.
pub(super) unsafe fn i26fa57b6060b8a23(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8f41fb9dc06e62e3(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = id0fda6ac88ec5cb5(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = words4(t33);
		let t35 = words2(live);
		for j in 0..8 { if t35[j] != 0 { ((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 8];
		let t43 = words4(x4_0);
		let t44 = words2(x4_8);
		let t45 = words2(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<2>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i3e3c10c3adce7187(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = regs2(t48);
		} else {
			t46 = i51fcfb813d3d8df5(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `fx_capped`.
pub(super) unsafe fn i270ee26a045d2fe2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 112);
	let t3 = splat(4u32);
	let t4 = ceq_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 112);
	let t7 = splat(1u32);
	let t8 = ceq_r(t6, t7);
	res = t4 & t8;
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i2742f359704bf3d7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i225409e879c226f2(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<2> = lo(x3);
	x7 = t28 & x6;
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<2>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = words4(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			t35 = ib6e985dd9d3ad122(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = t29 & t42;
		{
			let t44 = splat(0i32 as u32);
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		let t45 = t29 & live;
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51 = clt_r(t50, t49);
				let t52 = t51 & x9;
				t46 = t46 & t52;
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56 = x8 - t55;
				let t57: R<4>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = words4(t54);
					let t60 = words2(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = regs4(t61);
				} else {
					let t65 = splat(x10);
					t57 = i1c5ec8f209decd30(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = id32b86ce211559fa(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = bsl_r(t46, t68, x9);
				let t69 = t46 & live;
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71 = t45 & x9;
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<2>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = words4(t73);
					let t77 = words2(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = regs2(t78);
				} else {
					t74 = i52b2d9e8950f5c65(l, lid0, t71, t73, x7);
				}
				res = bsl_r(t71, t74, res);
				live = live & !t71;
			}
		}
		let t81 = t29 & live;
		let t82 = splat(1u32);
		let t83 = x7 + t82;
		x7 = t83 & x6;
		t29 = t29 & live;
	}
	res
}

/// `house_probe_items_inner`.
pub(super) unsafe fn i2777ff0f99d3c662(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0cff7413b5063a74(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0cff7413b5063a74(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_passes_inner`.
pub(super) unsafe fn i27b16e87f8e78a6c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z2; 2];
	let mut x12_0 = Z4;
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 48);
		i269a7797e86f0e27(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `ukl_min`.
#[inline]
pub(super) unsafe fn i27dadecff22edf84(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `cache_grows`.
#[inline]
pub(super) unsafe fn i27e58c64bb71e7c3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = if6cfa2182ee8fe25(l, lid0, live, x0);
	res = 2u32.wrapping_mul(((x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) > t0;
	return res;
}

/// `xt_of`.
#[inline]
pub(super) unsafe fn i284309daca7af902(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: R<2>, x5b: *const u8, x5i: u32) -> [[u8; 112]; 8] {
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z2;
	let t5 = i94b4627c15fb5780(l, lid0, live, t0, t1, x2, t2, x4, x5b, x5i, t3, t3, t4, t4, t4, t3);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `cache_col`.
#[inline]
pub(super) unsafe fn i28613eb775501e71(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `sk_label_slot`.
pub(super) unsafe fn i286f656df1121ce3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = ia759442367c80db3(l, lid0, live, x1);
	let t1: R<2> = lo(t0);
	let t2 = splat(x2);
	x3 = t1 & t2;
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words4(x1);
				let mut x1_j: i64 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = words2(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words2(x3);
				t9[j] = x3_j as u32;
				x3 = regs2(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = ix_on(t3, x3);
		let t14 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t13, 16);
		let t15 = ne64(t14, x1);
		let t16 = t12 & t15;
		t3 = t3 & t16;
		if !any(&t3) { break; }
		let t17 = splat(1u32);
		let t18 = x3 + t17;
		let t19 = splat(x2);
		let t20 = t18 & t19;
		x3 = bsl_r(t3, t20, x3);
	}
	res = x3;
	return res;
}

/// `px_insert`.
pub(super) unsafe fn i2889758599c467db(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	x5 = 0u32;
	let t0 = i74cc5bcae0ac2465(l, lid0, live, x1);
	let t1: R<2> = lo(t0);
	let t2 = x0 + cat_w(t1, Z2);
	x6 = lda_u32(t2, live);
	let mut t3 = live;
	loop {
		let t4 = splat(x5);
		let t5 = clt_r(t4, x6);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = words4(x0);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x5, 0u32);
				t11[j] = t13;
			}
			t7 = regs2(t11);
		} else {
			let t14 = splat(x5);
			t7 = i67c4fd54a45ab1bb(l, lid0, t3, x0, x1, t14, 0u32);
		}
		let t15 = cne_r(t7, x2);
		let t16 = t3 & t15;
		if any(&t16) {
			t6 = t6 | t16;
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
		if any(&t17) {
			let t18: R<2>;
			let t19 = bits(&t17);
			if t19.count_ones() <= 2 {
				let t20 = words4(x0);
				let t21 = words2(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], x5, 1u32);
					t22[j] = t24;
				}
				t18 = regs2(t22);
			} else {
				let t25 = splat(x5);
				t18 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t25, 1u32);
			}
			x7 = t18;
			let t26: R<2>;
			let t27 = bits(&t17);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words2(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], x5, 2u32);
					t30[j] = t32;
				}
				t26 = regs2(t30);
			} else {
				let t33 = splat(x5);
				t26 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t33, 2u32);
			}
			x8 = t26;
			let t34: R<2>;
			let t35 = bits(&t17);
			if t35.count_ones() <= 2 {
				let t36 = words4(x0);
				let t37 = words2(x1);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j], x5, 3u32);
					t38[j] = t40;
				}
				t34 = regs2(t38);
			} else {
				let t41 = splat(x5);
				t34 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t41, 3u32);
			}
			let t42: R<2>;
			let t43 = bits(&t17);
			if t43.count_ones() <= 2 {
				let t44 = words4(x3);
				let t45 = words2(x4);
				let t46 = words2(x2);
				let t47 = words2(x7);
				let mut t48 = [0u32; 8];
				let mut t49 = t43;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ib3a03386339d061d(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], t46[j], t47[j]);
					t48[j] = t50;
				}
				t42 = regs2(t48);
			} else {
				t42 = i6a4358f724cee2bc(l, lid0, t17, x3, x4, x2, x7);
			}
			let t51 = splat(1u32);
			let t52 = x8 - t51;
			let t53 = t42 & t52;
			let t54 = splat(536870911u32);
			let t55 = t53 & t54;
			let t56 = splat(4u32);
			let t57 = t56 * t55;
			x9 = t34 + t57;
			let t58: R<2> = lo(x9);
			let t59 = x0 + cat_w(t58, Z2);
			let t60 = x4 + t51;
			x10 = ie4fc8ca953bb18c1(l, lid0, t17, t59, t60);
			let t61: R<2>;
			let t62 = bits(&t17);
			if t62.count_ones() <= 2 {
				let t63 = words4(x0);
				let t64 = words2(x1);
				let mut t65 = [0u32; 8];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], x5, 4u32);
					t65[j] = t67;
				}
				t61 = regs2(t65);
			} else {
				let t68 = splat(x5);
				t61 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t68, 4u32);
			}
			let t69 = t56 * x4;
			let t70 = t61 + t69;
			let t71: R<2> = lo(t70);
			let t72 = x0 + cat_w(t71, Z2);
			sta_u32(t72, t17, x10);
		}
		let t73 = t3 & live;
		let t74 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `ukl_atomic_add_at`.
#[inline]
pub(super) unsafe fn i28a8f4943cdca8db(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i19f6ee631142a583(l, lid0, live, x0, x1b, x1i);
	let t1 = splat(x2);
	res = i1e5b5188ef48fa5e(l, lid0, live, t0, t1);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i28cd41d04e698da9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_pscan_items_inner`.
pub(super) unsafe fn i28f9aa2c9fe8f72e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6757b2bf0b357443(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6757b2bf0b357443(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_net_of`.
pub(super) unsafe fn i28fec99b5698d5c6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	x5 = i72350347cc867eff(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t21: R<2> = lo(x3);
	let t22 = splat(x6);
	x7 = t21 & t22;
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = t23 & t24;
		if !any(&t23) { break; }
		let t25: R<2>;
		let t26 = bits(&t23);
		if t26.count_ones() <= 2 {
			let t27 = words2(x7);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = icb00ca30815f117c(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t27[j] as usize).wrapping_mul(4)));
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t33 = cat_w(t31, t32);
			let t34 = splat64(x5 as usize as u64) + t33;
			let t35 = cat_w(lo(t34), hi(t34));
			t25 = ib6e985dd9d3ad122(l, lid0, t23, t35);
		}
		x8 = t25;
		let t36 = Z2;
		let t37 = ceq_r(x8, t36);
		let t38 = t23 & t37;
		{
			let t39 = splat(0i32 as u32);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		let t40 = t23 & live;
		if any(&t40) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t41 = t40;
			loop {
				let t42 = iota(x1i);
				let t43 = ix_on(t41, t42);
				let t44 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t43, 80);
				let t45 = splat(x10);
				let t46 = clt_r(t45, t44);
				let t47 = t46 & x9;
				t41 = t41 & t47;
				if !any(&t41) { break; }
				let t48 = splat(1u32);
				let t49 = x8 - t48;
				let t50: R<4>;
				let t51 = bits(&t41);
				if t51.count_ones() <= 2 {
					let t52 = words2(t49);
					let mut t53 = [0u32; 16];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a0, t52[j], x10);
						let t56: u64 = t55 as u64;
						t53[j] = t56 as u32;
						t53[8 + j] = (t56 >> 32) as u32;
					}
					t50 = regs4(t53);
				} else {
					let t57 = splat64(a0 as usize as u64);
					let t58 = splat(x10);
					t50 = i1c5ec8f209decd30(l, lid0, t41, t57, t49, t58);
				}
				let t59 = splat(x10);
				let t60 = id32b86ce211559fa(l, lid0, t41, x1b, x1i, x2, t59);
				let t61 = eq64(t50, t60);
				x9 = bsl_r(t41, t61, x9);
				let t62 = t41 & live;
				let t63 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t64 = t40 & x9;
			if any(&t64) {
				let t65: R<2>;
				let t66 = bits(&t64);
				if t66.count_ones() <= 2 {
					let t67 = words2(x7);
					let mut t68 = [0u32; 8];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i324276ec227befc0(l, lid0, splat(u32::MAX), a0, t67[j]);
						t68[j] = t70 as u32;
					}
					t65 = regs2(t68);
				} else {
					let t71 = splat64(a0 as usize as u64);
					t65 = i52b2d9e8950f5c65(l, lid0, t64, t71, x7);
				}
				res = bsl_r(t64, t65, res);
				live = live & !t64;
			}
		}
		let t72 = t23 & live;
		let t73 = splat(1u32);
		let t74 = x7 + t73;
		let t75 = splat(x6);
		x7 = t74 & t75;
		t23 = t23 & live;
	}
	res
}

/// `k0_put`.
pub(super) unsafe fn i291dc1c62342b9aa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>, x6: R<4>, x7: R<4>) {
	let mut x8 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(144u64 as usize) as *const u8, t1, 152);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 152);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = t7 & t6;
	let t9 = live & t8;
	if any(&t9) {
		let t10: R<2>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = id282c01f3a4089c4(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = regs2(t12);
		} else {
			let t15 = id282c01f3a4089c4(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 152);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 152);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = words4(t17);
			let t22 = words2(t19);
			let t23 = words4(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z2;
			i7c9459bd73b0d288(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 152);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 152);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = words4(t27);
			let t32 = words2(t29);
			let t33 = words4(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			i7c9459bd73b0d288(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37 = cgt_r(x8, t36);
		let t38 = t37 & t9;
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 152);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 152);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = words4(t40);
				let t45 = words2(t42);
				let t46 = words4(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				i7c9459bd73b0d288(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49 = cgt_r(x8, t48);
		let t50 = t49 & t9;
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 152);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 152);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = words4(t52);
				let t57 = words2(t54);
				let t58 = words4(x5);
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
				}
			} else {
				i7c9459bd73b0d288(l, lid0, t9, t52, t54, t48, x5);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 152);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 152);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = words4(t61);
				let t66 = words2(t63);
				let t67 = words4(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				i7c9459bd73b0d288(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 152);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 152);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = words4(t71);
				let t76 = words2(t73);
				let t77 = words4(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				i7c9459bd73b0d288(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 152);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 152);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t84, 152);
		ibb48788fdacf9211(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 152);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90 = t87 + t89;
		let t91 = words2(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 152));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 152);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96 = t93 + t95;
	let t97 = words2(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 152));
}

/// `ic_runs`.
#[inline]
pub(super) unsafe fn i29b115a976c7bf8e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 56u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn i29b600bfa9ac520f(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 168] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = idbdb701b7e3bab3e(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `wv_ends_here`.
pub(super) unsafe fn i2a08ea803d496044(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = i72803df6c5acb82f(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i57573a10148c7564(l, lid0, live, t9, t8);
	res = i9bf1d2051ef4eca5(l, lid0, live, t10);
	return res;
}

/// `cache_open_open_inner`.
pub(super) unsafe fn i2a3ade7091a7036d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u64 = 0;
	let mut x13: bool = false;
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
		x12 = (arg2 as *const u64).read_unaligned();
		let mut t11: bool = (x11.wrapping_add(336usize) as *const u64).read_unaligned() == 0u64;
		if t11 {
			t11 = (x11.wrapping_add(328usize) as *const u64).read_unaligned() == x12;
		}
		x13 = t11;
		(x11.wrapping_add(320usize) as *mut u64).write_unaligned(64u64);
		let t12: u32;
		if x13 {
			t12 = 1u32;
		} else {
			t12 = 0u32;
		}
		(x11.wrapping_add(344usize) as *mut u64).write_unaligned(t12 as u64);
		if !(x13) {
			(x11.wrapping_add(352usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(360usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
		}
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(1u64);
	}
}

/// `fx_rounds_own`.
pub(super) unsafe fn i2a5caffcd67de917(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i7c39b2c8a27be3d3(l, lid0, live, x0, x1, x2);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = a0 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = icc4d9245d95b658a(l, lid0, live, x0, a1.wrapping_mul(8u32).wrapping_add(x3));
	}
	let t2: u32;
	if t1 {
		t2 = x3;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `ch_single`.
pub(super) unsafe fn i2a5db1b8d6465127(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>, x3: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z2; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = ic5e006752864de91(l, lid0, live, x0, x2, x3, 1i32 != 0, t0, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x10, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let mut t4 = Z2;
		x7 = i13051206617fb895(l, lid0, t1, x0, x10);
		x8 = i01879d3765351561(l, lid0, t1, x0, x10);
		x5 = 0i32 != 0;
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = ib22974c45b223b2c(l, lid0, t1, t5, t6, x10, t7);
		let t9: R<4>;
		let t10 = bits(&t1);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t9 = regs4(t11);
		} else {
			let t15 = i2d811dd0d40d6ed8(l, lid0, t1, x1, 26u32);
			t9 = splat64(t15 as u64);
		}
		let t16 = eq64(t8, t9);
		let t17 = t1 & t16;
		if any(&t17) {
			t4 = t4 | t17;
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t4[r])));
		if any(&t18) {
			let t19 = splat(5u32);
			let t20 = ib22974c45b223b2c(l, lid0, t18, t5, t6, x10, t19);
			let t21 = i0c81ca542bd82f83(l, lid0, t18, x0, x2, x3, x7, x8);
			let t22: R<2>;
			let t23 = bits(&t18);
			if t23.count_ones() <= 2 {
				let t24 = words4(t20);
				let t25 = words2(t21);
				let mut t26 = [0u32; 8];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64, t25[j]);
					t26[j] = t28;
				}
				t22 = regs2(t26);
			} else {
				let t29 = splat64(x1 as usize as u64);
				t22 = iec951196566f6949(l, lid0, t18, t29, t20, t21);
			}
			let t30 = ceq_r(t22, t2);
			let t31 = t18 & t30;
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t31, t32, res);
				live = live & !t31;
			}
			let t33: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t4[r])));
			if any(&t33) {
				let t34 = Z2;
				x11 = i56ad833411b3f4b2(l, lid0, t33, x0, x2, x3, x7, x8, t34);
				let t35 = ceq_r(x11, t2);
				let t36 = t33 & t35;
				{
					let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t36, t37, res);
					live = live & !t36;
				}
				let t38: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t4[r])));
				if any(&t38) {
					let t39 = cat_w(lo(x11), Z2);
					let t40 = iff197201f43448af(l, lid0, t38, x0, x2, t39, &mut x12);
					let t41 = splat(1u32);
					let t42 = cne_r(t40, t41);
					let t43 = t38 & t42;
					{
						let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t43, t44, res);
						live = live & !t43;
					}
					let t45: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t38[r], live[r]), t4[r])));
					if any(&t45) {
						let t46 = ne64(x9, x12);
						let t47 = x6 & t46;
						let t48 = t45 & t47;
						{
							let t49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t48, t49, res);
							live = live & !t48;
						}
						let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t45[r], live[r]), t4[r])));
						if any(&t50) {
							let t51 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = bsl_r(t50, t51, x4);
							let t52 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = bsl_r(t50, t52, x6);
							x9 = bsl_w(t50, x12, x9);
						}
					}
				}
			}
		}
		let t53 = t1 & live;
		let t54 = ic5e006752864de91(l, lid0, t53, x0, x2, x3, x5, x7, x8);
		x10 = bsl_r(t53, t54, x10);
		t1 = t1 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `probe_of_key`.
pub(super) unsafe fn i2a6c0b66dd61ee36(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>) -> [[u8; 200]; 8] {
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	x5 = 0u64;
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		x5 = x5 | (x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat64(x5);
	let t5 = icb6a1a6b7f22f2eb(l, lid0, live, x0, x1, x2, x3, t4, x4);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i2a7d88ba22bba310(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i6480e056465cad7e(l, lid0, live, x0, x1.wrapping_add(40u32), x2, x3);
	return res;
}

/// `sk_page_add`.
pub(super) unsafe fn i2aa2da3c20e2ba1b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) -> R<2> {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = eq64(x4, splat64(0u64));
		let t9 = live & t8;
		{
			let t10 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
			if any(&t9) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
		}
		let t11 = splat64(2u64) * x4;
		let t12 = t11 * splat64(x2);
		let t13 = t12 + splat64(x2.wrapping_mul(x2));
		let t14 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) + t13;
		let t15 = words4(t14);
		let t16 = bits(&live);
		if t16 != 0 { let j = 31 - t16.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t15[8 + j] as u64) << 32 | t15[j] as u64); }
		let t17 = ix_on(live, x3);
		let t18 = x0.wrapping_add(2384usize) as *const u32;
		let mut t19 = Z2;
		let t20 = words2(t17);
		t19 = ldj_u32(|j| t18.add(t20[j] as usize) as *const u8);
		let t21 = splat(x2 as u32);
		let t22 = t19 + t21;
		let t23 = words2(x3);
		stj_u32(live, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
		let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t24, res);
		live = live & !live;
	}
	res
}

/// `k0_reindex`.
pub(super) unsafe fn i2aab61c1047d938d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = Z2;
		let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t6 = words2(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		x5 = x5.wrapping_add(x3);
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z2;
	let t10 = ceq_r(t8, t9);
	let t11 = live & t10;
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14 = clt_r(x7, t13);
			let t15 = t14 & t11;
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17 = x7 + t16;
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20 = cle_r(t19, t16);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24 = cne_r(t22, t23);
			let t25 = t20 & t24;
			let t26 = t25 & t11;
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = words2(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					ic5d8ae5b97cc6aea(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<2>;
			let t31 = bits(&t11);
			let t32 = words2(x7);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i691bc2074e04df60(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = regs2(t33);
			x7 = t30;
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
}

/// `wave_seed_seed_inner`.
pub(super) unsafe fn i2aada7e122b7822f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z2; 4];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = if736152a29a6eb13(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z2;
		x16 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 8];
			let mut t14y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), t13[r]); }
			for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
			x17 = i44c9d32aa4862b75(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 8];
			let mut t17y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t17x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(4 * r), t16[r]); }
			for j in 0..8 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0)), vld1q_u32(t17x.as_ptr().add(4))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i44c9d32aa4862b75(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = i519535595313cd10(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i44c9d32aa4862b75(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 8];
					let mut t21y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
					for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<2> = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
					x17 = i44c9d32aa4862b75(l, lid0, live, x11, 528u32, t22);
					let t23: R<2>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 8];
						let mut t26y = [0u32; 8];
						for r in 0..2 { vst1q_u32(t26x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(4 * r), t25[r]); }
						for j in 0..8 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<2> = R([vld1q_u32(t26x.as_ptr().add(0)), vld1q_u32(t26x.as_ptr().add(4))]);
						let t28 = splat(4u32);
						let t29 = t28 * t27;
						let t30 = splat(384u32);
						let t31 = t30 + t29;
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 8];
						let mut t34y = [0u32; 8];
						for r in 0..2 { vst1q_u32(t34x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(4 * r), t33[r]); }
						for j in 0..8 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0)), vld1q_u32(t34x.as_ptr().add(4))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36 = t35 * x18;
					let t37 = splat(1u32);
					let t38 = t36 + t37;
					let t39 = splat(4u32);
					let t40 = t39 * t38;
					let t41 = splat(480u32);
					let t42 = t41 + t40;
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45 = x16 + t44;
			let t46 = words2(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48 = x16 + t12;
		let t49 = words2(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51 = x16 + t50;
		let t52 = words2(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54 = x16 + t53;
		let t55 = splat(1u32);
		let t56 = words2(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58 = x16 + t57;
			let t59 = words2(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `own_live`.
pub(super) unsafe fn i2b1181821b38cf49(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ib3c55599156bb434(l, lid0, live, x3, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ib7298bf03358176c(l, lid0, live, x3, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = i65a42414a609f36e(l, lid0, t4, x0, x6);
			let t7 = ia0c79a085aa7fe20(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_segments_items_inner`.
pub(super) unsafe fn i2b1d45c1c303abac(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9926024b50c65ad2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9926024b50c65ad2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_add`.
pub(super) unsafe fn i2b1f6a2982f4e197(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ia759442367c80db3(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = i43d0fbee369d1fce(l, lid0, live, x3);
	let t0 = ix_on(live, x4);
	let t1 = ld_u8(x0.wrapping_add(80usize) as *const u8, t0, 1);
	let t2 = cgt_r(x5, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(x5[r], vdupq_n_u32(255))));
		let t5 = words2(x4);
		stj_u8(t3, t4, |j| (x0.wrapping_add(80usize) as *mut u8).add(t5[j] as usize * 1));
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t6 = ib0878767ac240d2f(l, lid0, live, x4, x5);
		let t7 = ix_on(live, t6);
		let t8 = x0.wrapping_add(51536usize) as *const u32;
		let mut t9 = Z2;
		let t10 = words2(t7);
		t9 = ldj_u32(|j| t8.add(t10[j] as usize) as *const u8);
		let t11 = splat(x2 as u32);
		let t12 = t9 + t11;
		let t13 = words2(t6);
		stj_u32(live, t12, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	iee4d143567b94949(l, lid0, live, x0, x3, x2 as i64);
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		let t14 = i7d46a77c76a00f34(l, lid0, live, x0, x1, x2);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			i7d8b1704d682291d(l, lid0, live, x0);
			x6 = 0u32;
			loop {
				if !((x6 as u64) < (x0.wrapping_add(48usize) as *const u64).read_unaligned()) { break; }
				let mut t16: bool = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
				if t16 {
					t16 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
				}
				if t16 {
					let t17: i64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t18: u64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					ibbc77d3b7a0c1334(l, lid0, live, x0, t17, t18);
				}
				let t19 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			ia05117e733b86a7c(l, lid0, live, x0, x1, x2);
			i994006b7f41d1245(l, lid0, live, x0);
		}
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			let t20 = i2aa2da3c20e2ba1b(l, lid0, live, x0, x1, x2);
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = ica40f2af5d38ade3(l, lid0, live, x1);
				let t23 = splat(if (x0.wrapping_add(32usize) as *const u64).read_unaligned() < 1024u64 { u32::MAX } else { 0 });
				x7 = t22 & t23;
				let t24 = live & x7;
				{
					let t25 = bits(&t24);
					if t25.count_ones() <= 2 {
						let mut t26 = t25;
						while t26 != 0 {
							let j = t26.trailing_zeros() as usize;
							t26 &= t26 - 1;
							id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						id84be3b65dfadb76(l, lid0, t24, x0);
					}
				}
				let t27 = live & !x7;
				{
					let t28 = bits(&t27);
					if t28.count_ones() <= 2 {
						let mut t29 = t28;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i7d8b1704d682291d(l, lid0, t27, x0);
					}
				}
				x8 = 0u32;
				't30: loop {
					if !(x8 < 4096u32) { break; }
					't31: {
						x9 = (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
						if ((x9) == (0u64)) {
							break 't31;
						}
						let t32 = live & x7;
						{
							let t33 = bits(&t32);
							if t33.count_ones() <= 2 {
								let mut t34 = t33;
								while t34 != 0 {
									let j = t34.trailing_zeros() as usize;
									t34 &= t34 - 1;
									i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								i86f4914f715e4109(l, lid0, t32, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
						let t35 = live & !x7;
						{
							let t36 = bits(&t35);
							if t36.count_ones() <= 2 {
								let mut t37 = t36;
								while t37 != 0 {
									let j = t37.trailing_zeros() as usize;
									t37 &= t37 - 1;
									ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								ibbc77d3b7a0c1334(l, lid0, t35, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
					}
					let t38 = x8;
					x8 = x8.wrapping_add(1u32);
				}
				let t39 = live & x7;
				if any(&t39) {
					let t40: R<2>;
					let t41 = bits(&t39);
					if t41.count_ones() <= 2 {
						let t42 = words4(x1);
						let mut t43 = [0u32; 8];
						let mut t44 = t41;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = ifa49ba47416eaa35(l, lid0, splat(u32::MAX), x0, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64, x2);
							t43[j] = if t45 { u32::MAX } else { 0 };
						}
						t40 = regs2(t43);
					} else {
						t40 = i7d46a77c76a00f34(l, lid0, t39, x0, x1, x2);
					}
				}
				let t46 = live & !x7;
				if any(&t46) {
					let t47 = bits(&t46);
					if t47.count_ones() <= 2 {
						let t48 = words4(x1);
						let mut t49 = t47;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, x2);
						}
					} else {
						ia05117e733b86a7c(l, lid0, t46, x0, x1, x2);
					}
					let t50 = bits(&t46);
					if t50.count_ones() <= 2 {
						let mut t51 = t50;
						while t51 != 0 {
							let j = t51.trailing_zeros() as usize;
							t51 &= t51 - 1;
							i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i994006b7f41d1245(l, lid0, t46, x0);
					}
				}
			}
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t52 = i13bfcce8758bdb49(l, lid0, live, x0, x1, x2 as i64);
				let t53 = !t52;
				let t54 = live & t53;
				if any(&t54) {
					let t55 = bits(&t54);
					if t55.count_ones() <= 2 {
						let t56 = words4(x1);
						let mut t57 = t55;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							i63cfae6f33428ebd(l, lid0, splat(u32::MAX), x0, ((t56[8 + j] as u64) << 32 | t56[j] as u64) as i64, x2);
						}
					} else {
						i4cae126d0d30f3f4(l, lid0, t54, x0, x1, x2);
					}
				}
			}
		}
	}
}

