//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn i96ef88b233e21646(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t27 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t18);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t34 = t32 * t33;
		let t35 = iabc79fb61febd41e(l, lid0, live, t27, t29, t34);
		let t36 = ix_on(live, t18);
		let t37 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t36, 64);
		let t38 = i64061235876550ca(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t39 = splat(24u32);
		x14 = i027129817c8647d9(l, lid0, live, t37, t39, t38);
		let t40 = clt_r(x9, x14);
		let t41 = live & t40;
		if any(&t41) {
			let t42 = i4b04de308366e025(l, lid0, t41, t21.as_ptr() as *const u8, 0u32);
			let t43 = ix_on(t41, t18);
			let t44 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t43, 64);
			let t45 = ix_on(t41, t18);
			let t46 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t45, 64);
			let t47 = ix_on(t41, t18);
			let t48 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t47, 64);
			let t49 = ix_on(t41, t18);
			let t50 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t49, 64);
			let t51: R<2>;
			let t52 = bits(&t41);
			if t52.count_ones() <= 2 {
				let mut t53 = [0u32; 8];
				let mut t54 = t52;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t56 = i09079509f58307b1(l, lid0, splat(u32::MAX), t55);
					t53[j] = t56;
				}
				t51 = regs2(t53);
			} else {
				t51 = i64061235876550ca(l, lid0, t41, t21.as_ptr() as *const u8, 0u32);
			}
			let t57 = bits(&t41);
			if t57.count_ones() <= 2 {
				let t58 = words4(t44);
				let t59 = words4(t46);
				let t60 = words2(t48);
				let t61 = words2(t50);
				let t62 = words2(t51);
				let t63 = words2(x9);
				let mut t64 = t57;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t66 = splat64((((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8) as usize as u64);
					let t67 = splat64((((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8) as usize as u64);
					let t68 = splat(t60[j]);
					let t69 = splat(t61[j]);
					let t70 = splat(t62[j]);
					let t71 = splat(t63[j]);
					i231ef193f122d217(l, lid0, splat(u32::MAX), t65, t66, 24u32, t67, t68, t69, t70, t71);
				}
			} else {
				i609fe9a618d58a8c(l, lid0, t41, t42.as_ptr() as *const u8, 0u32, t44, 24u32, t46, t48, t50, t51, x9);
			}
		}
		let t72 = live & !t40;
		if any(&t72) {
			let t73 = i0281f153c182b400(l, lid0, t72, t14.as_ptr() as *const u8, 0u32, x12);
			let t74 = ibceab667c14e2703(l, lid0, t72, t35.as_ptr() as *const u8, 0u32, t73.as_ptr() as *const u8, 0u32);
			let t75 = ix_on(t72, t18);
			let t76 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t75, 64);
			let t77 = ix_on(t72, t18);
			let t78 = ld_u64((t35.as_ptr() as *const u8) as *const u8, t77, 40);
			let t79 = ix_on(t72, t18);
			let t80 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t79, 40);
			let t81 = ix_on(t72, t18);
			let t82 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t81, 40);
			let t83 = i803995b7480c73df(l, lid0, t72, t14.as_ptr() as *const u8, 0u32);
			let t84 = ix_on(t72, t18);
			let t85 = ld_u32((t83.as_ptr() as *const u8) as *const u8, t84, 184);
			let t86: R<2>;
			let t87 = bits(&t72);
			if t87.count_ones() <= 2 {
				let mut t88 = [0u32; 8];
				let mut t89 = t87;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t91 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t90);
					t88[j] = t91;
				}
				t86 = regs2(t88);
			} else {
				t86 = i85c279888c4e1613(l, lid0, t72, t21.as_ptr() as *const u8, 0u32);
			}
			let t92 = t85 * t86;
			let t93 = x9 - x14;
			let t94 = bits(&t72);
			if t94.count_ones() <= 2 {
				let t95 = words4(t76);
				let t96 = words4(t78);
				let t97 = words2(t80);
				let t98 = words2(t82);
				let t99 = words2(t92);
				let t100 = words2(t93);
				let mut t101 = t94;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102: *const u8 = ((t74.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t103 = splat64((((t95[8 + j] as u64) << 32 | t95[j] as u64) as usize as *const u8) as usize as u64);
					let t104 = splat64((((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8) as usize as u64);
					let t105 = splat(t97[j]);
					let t106 = splat(t98[j]);
					let t107 = splat(t99[j]);
					let t108 = splat(t100[j]);
					i4439ea0327d26e43(l, lid0, splat(u32::MAX), t102, t103, 32u32, t104, t105, t106, t107, t108);
				}
			} else {
				id5e5f6fffe613e3f(l, lid0, t72, t74.as_ptr() as *const u8, 0u32, t76, 32u32, t78, t80, t82, t92, t93);
			}
		}
	}
}

/// `clif_rows_at`.
pub(super) unsafe fn i975b86c3626207bb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: u32) -> R<4> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let [mut x4, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = Z2;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t0 = x4 + splat64(8u64);
	let t1 = x0 + t0;
	x7 = lda_u32(t1, live);
	let t2 = splat(x6);
	x8 = if0453ac4a31baddb(l, lid0, live, x0, x4, t2);
	x9 = idfe89e68de9b5423(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `claim`.
pub(super) unsafe fn i9768c76b245be2e4(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x5 + x3;
		let t3 = splat(1u32);
		let t4 = t2 - t3;
		let t5 = x3 - t3;
		let t6 = !t5;
		x6 = t4 & t6;
		let t7: R<2> = lo(x6);
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t7, Z2) + cat_w(t8, Z2);
		let t10 = i232d6db3e563b71e(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = x6 + x2;
			let t16 = splat64(x4 as usize as u64);
			x7 = ife9d57c6dc79fc4e(l, lid0, t14, t16, x5, t15);
			let t17 = ceq_r(x7, x5);
			let t18 = t14 & t17;
			{
				res = bsl_r(t18, x6, res);
				live = live & !t18;
			}
			let t19 = t14 & live;
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i9819091e6c25591a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i4c5515736cf5a08c(l, lid0, live, x0, x1, x2);
	let t1 = i4f33b62979af996e(l, lid0, live, x0, t0);
	res = i91e57efecbe1179a(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `rr_number`.
pub(super) unsafe fn i98d926fe5678a5ce(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>) -> R<2> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z2; 5];
	let [mut x6, mut x7, mut x3_0] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = ib6564e4a9565916e(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t12: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = splat64(x0b as usize as u64) + t13;
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = i17cc26a1d5881cc1(l, lid0, live, t15, x1);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		x3_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t18, 24);
		let t19 = addrs_w(x3_0, live);
		let t20 = ix_on(live, t17);
		x3_8 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 24);
		let t21 = ix_on(live, t17);
		x3_12 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(12) as *const u8, t21, 24);
		x4 = x3_8;
		let t22 = clt_r(x4, x3_12);
		let t23: R<2> = lo(x4);
		let t24 = x3_0 + cat_w(t23, Z2);
		let t25 = lda_u8(t24, live);
		let t26 = splat(45i32 as u32);
		let t27 = ceq_r(t25, t26);
		x5 = t22 & t27;
		let t28 = clt_r(x4, x3_12);
		let t29: R<2> = lo(x4);
		let t30 = x3_0 + cat_w(t29, Z2);
		let t31 = lda_u8(t30, live);
		let t32 = ceq_r(t31, t26);
		let t33: R<2> = lo(x4);
		let t34 = x3_0 + cat_w(t33, Z2);
		let t35 = lda_u8(t34, live);
		let t36 = splat(43i32 as u32);
		let t37 = ceq_r(t35, t36);
		let t38 = t32 | t37;
		let t39 = t28 & t38;
		let t40 = live & t39;
		{
			let t41 = x4;
			x4 = x4 - t40;
		}
		let t42 = ceq_r(x4, x3_12);
		let t43 = live & t42;
		{
			let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t45 = Z4;
			let t46 = live & x5;
			let t47 = live & !x5;
			{
				let t48 = splat64(9223372036854775808u64);
				t45 = bsl_w(t46, t48, t45);
			}
			{
				let t49 = splat64(9223372036854775807u64);
				t45 = bsl_w(t47, t49, t45);
			}
			x7 = t45;
			let mut t50 = live;
			loop {
				let t51 = clt_r(x4, x3_12);
				t50 = t50 & t51;
				if !any(&t50) { break; }
				let t52: R<2> = lo(x4);
				let t53 = x3_0 + cat_w(t52, Z2);
				let t54 = lda_u8(t53, t50);
				let t55 = splat(48u32);
				x8 = t54 - t55;
				let t56 = splat(9u32);
				let t57 = cgt_r(x8, t56);
				let t58: R<2> = lo(x8);
				let t59 = x7 - cat_w(t58, Z2);
				let t60 = splat(10u32);
				let (mut t61xl, mut t61xh, mut t61yl, mut t61yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t61xl.as_mut_ptr().add(0), t59[0]); vst1q_u32(t61xh.as_mut_ptr().add(0), t59[2]); vst1q_u32(t61yl.as_mut_ptr().add(0), t60[0]); vst1q_u32(t61yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(4), t59[1]); vst1q_u32(t61xh.as_mut_ptr().add(4), t59[3]); vst1q_u32(t61yl.as_mut_ptr().add(4), t60[1]); vst1q_u32(t61yh.as_mut_ptr().add(4), Z);
				for j in 0..8 { let q = (((t61xh[j] as u64) << 32 | t61xl[j] as u64) as u64).checked_div(((t61yh[j] as u64) << 32 | t61yl[j] as u64) as u64).unwrap_or(0) as u64; t61xl[j] = q as u32; t61xh[j] = (q >> 32) as u32; }
				let t62: R<2> = R([vld1q_u32(t61xl.as_ptr().add(0)), vld1q_u32(t61xl.as_ptr().add(4))]);
				let t63: R<2> = R([vld1q_u32(t61xh.as_ptr().add(0)), vld1q_u32(t61xh.as_ptr().add(4))]);
				let t64 = cat_w(t62, t63);
				let t65 = lt64(t64, x6);
				let t66 = t57 | t65;
				let t67 = t50 & t66;
				{
					let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t67, t68, res);
					live = live & !t67;
				}
				let t69 = t50 & live;
				if any(&t69) {
					let t70 = x6 * splat64(10u64);
					let t71: R<2> = lo(x8);
					let t72 = t70 + cat_w(t71, Z2);
					x6 = bsl_w(t69, t72, x6);
				}
				let t73 = t50 & live;
				let t74 = splat(1u32);
				let t75 = x4 + t74;
				let t76 = x4;
				x4 = t75;
				t50 = t50 & live;
			}
			if any(&live) {
				let mut t77 = Z4;
				let t78 = live & x5;
				let t79 = live & !x5;
				{
					let t80 = splat64(0u64) - x6;
					t77 = bsl_w(t78, t80, t77);
				}
				{
					t77 = bsl_w(t79, x6, t77);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t77, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
				let t81 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t81, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `sk_label_grow`.
pub(super) unsafe fn i99020293e0aa35fd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x1, mut x9] = [Z2; 2];
	let [mut x4, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = x0 + splat64(56u64);
	let t3 = lda_u64(t2, live);
	let t4: R<2> = lo(t3);
	let t5 = splat(1u32);
	let t6 = t4 + t5;
	let t7 = splat(2u32);
	let t8 = t7 * t6;
	let t9 = cle_r(t8, x1);
	let t10 = splat(2048u32);
	let t11 = cge_r(x1, t10);
	let t12 = t9 | t11;
	let t13 = t12 & live;
	if any(&t13) {
		return;
	}
	x2 = 0u32;
	loop {
		let t14 = splat(x2);
		let t15 = clt_r(t14, x1);
		let t16 = t15 & live;
		if !any(&t16) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			let t17 = x0 + splat64(18768u64);
			let t18 = t17 + splat64((x2 as u64).wrapping_mul(16u64));
			let t19 = t18 + splat64((x3 as u64).wrapping_mul(8u64));
			x4 = lda_u64(t19, live);
			let t20: R<2> = lo(x4);
			let t21 = x0 + splat64(51536u64);
			let t22 = t21 + splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64));
			sta_u32(t22, live, t20);
			let t23 = shr64(x4, 32u64 as u32);
			let t24: R<2> = lo(t23);
			let t25 = x0 + splat64(51536u64);
			let t26 = t25 + splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64));
			sta_u32(t26, live, t24);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t29 = t7 * x1;
	let t30 = x0 + splat64(48u64);
	let t31 = cat_w(lo(t29), Z2);
	sta_u64(t30, live, t31);
	x5 = 0u32;
	loop {
		let t32 = t7 * x1;
		let t33 = splat(x5);
		let t34 = clt_r(t33, t32);
		let t35 = t34 & live;
		if !any(&t35) { break; }
		let t36 = x0 + splat64(18768u64);
		let t37 = t36 + splat64((x5 as u64).wrapping_mul(16u64));
		let t38 = t37 + splat64(0u64.wrapping_mul(8u64));
		let t39 = splat64((-1i64) as u64);
		sta_u64(t38, live, t39);
		let t40 = x0 + splat64(18768u64);
		let t41 = t40 + splat64((x5 as u64).wrapping_mul(16u64));
		let t42 = t41 + splat64(1u64.wrapping_mul(8u64));
		let t43 = splat64(0i64 as u64);
		sta_u64(t42, live, t43);
		let t44 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t45 = x0 + splat64(56u64);
	let t46 = splat64(0u64);
	sta_u64(t45, live, t46);
	x6 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x6);
		let t49 = clt_r(t48, x1);
		t47 = t47 & t49;
		if !any(&t47) { break; }
		let mut t50 = Z2;
		let t51 = x0 + splat64(51536u64);
		let t52 = t51 + splat64((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64));
		let t53 = lda_u32(t52, t47);
		let t54 = x0 + splat64(51536u64);
		let t55 = t54 + splat64((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64));
		let t56 = lda_u32(t55, t47);
		let t57: R<2> = lo(t56);
		let t58 = shl64(cat_w(t57, Z2), 32u64 as u32);
		let t59: R<2> = lo(t53);
		x7 = cat_w(t59, Z2) | t58;
		let t60 = x0 + splat64(51536u64);
		let t61 = t60 + splat64((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64));
		let t62 = lda_u32(t61, t47);
		let t63 = x0 + splat64(51536u64);
		let t64 = t63 + splat64((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64));
		let t65 = lda_u32(t64, t47);
		let t66: R<2> = lo(t65);
		let t67 = shl64(cat_w(t66, Z2), 32u64 as u32);
		let t68: R<2> = lo(t62);
		x8 = cat_w(t68, Z2) | t67;
		let t69 = eq64(x7, splat64((-1i64) as u64));
		let t70 = t69 & t47;
		if any(&t70) {
			t50 = t50 | t47;
		}
		let t71: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t50[r])));
		if any(&t71) {
			let t72: R<2>;
			let t73 = bits(&t47);
			if t73.count_ones() <= 2 {
				let t74 = words4(x0);
				let t75 = words4(x7);
				let mut t76 = [0u32; 8];
				let mut t77 = t73;
				while t77 != 0 {
					let j = t77.trailing_zeros() as usize;
					t77 &= t77 - 1;
					let t78 = splat64((((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8) as usize as u64);
					let t79 = splat64((((t75[8 + j] as u64) << 32 | t75[j] as u64) as i64) as u64);
					let t80 = i1faac4a8ce5bb07b(l, lid0, splat(u32::MAX), t78, t79);
					t76[j] = vgetq_lane_u32::<0>(t80[0]);
				}
				t72 = regs2(t76);
			} else {
				t72 = i1faac4a8ce5bb07b(l, lid0, t47, x0, x7);
			}
			x9 = t72;
			let t81 = x0 + splat64(18768u64);
			let t82: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r])));
			let t83: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r])));
			let t84 = cat_w(t82, t83);
			let t85 = t81 + t84;
			let t86 = t85 + splat64(0u64.wrapping_mul(8u64));
			sta_u64(t86, t47, x7);
			let t87 = x0 + splat64(18768u64);
			let t88: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r])));
			let t89: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r])));
			let t90 = cat_w(t88, t89);
			let t91 = t87 + t90;
			let t92 = t91 + splat64(1u64.wrapping_mul(8u64));
			sta_u64(t92, t47, x8);
			let t93 = x0 + splat64(56u64);
			let t94 = lda_u64(t93, t47);
			let t95 = t94;
			let t96 = t94 + splat64(1u64);
			sta_u64(t93, t47, t96);
		}
		let t97 = t47 & live;
		let t98 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `order_rank_items_n`.
pub(super) unsafe fn i9b54781cfede3ce0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let [mut x6_92, mut x6_120] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1038529298b061fd(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i85bc70d2d1fc67db(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = Z2;
	let t9 = live & x6_120;
	let t10 = live & !x6_120;
	{
		let t11 = Z2;
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_92, t8);
	}
	res = t8;
	return res;
}

/// `rel_create`.
pub(super) unsafe fn i9bc743d0df25c75f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x4 + t0;
	let t2 = splat(776u32);
	let t3 = t1 * t2;
	let t4 = splat(256u32);
	x7 = t4 + t3;
	let t5 = splat(64u32);
	x8 = i9768c76b245be2e4(l, lid0, live, arg5, x2, x7, t5);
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
			let t14: R<2> = lo(t13);
			let t15 = x0 + cat_w(t14, Z2);
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z2;
		let t18 = x8 + t17;
		let t19: R<2> = lo(t18);
		let t20 = x0 + cat_w(t19, Z2);
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = x8 + t21;
		let t23: R<2> = lo(t22);
		let t24 = x0 + cat_w(t23, Z2);
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<2> = lo(x8);
		let t31 = x0 + cat_w(t30, Z2);
		let t32 = t31 + splat64(16u64);
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z2;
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
		let t39: R<2> = lo(t38);
		let t40 = x0 + cat_w(t39, Z2);
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44: R<2>;
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = words2(x6);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = splat(t46[j]);
				let t50 = i66a0ee5af13893a2(l, lid0, splat(u32::MAX), t49);
				t47[j] = t50;
			}
			t44 = regs2(t47);
		} else {
			let t51 = i66a0ee5af13893a2(l, lid0, live, x6);
			t44 = splat(t51);
		}
		let t52 = bits(&live);
		if t52.count_ones() <= 2 {
			let t53 = words4(x0);
			let t54 = words2(t42);
			let t55 = words2(t43);
			let t56 = words2(x4);
			let t57 = words2(t44);
			let mut t58 = t52;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = splat64((((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8) as usize as u64);
				let t60 = splat(t54[j]);
				let t61 = splat(t55[j]);
				let t62 = splat64((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64);
				let t63 = splat(t56[j]);
				let t64 = splat(t57[j]);
				i135b2c48698d8efd(l, lid0, splat(u32::MAX), t59, t60, t61, t62, t63, t64);
			}
		} else {
			let t65 = iota(x3i);
			let t66: R<2> = R(core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(24))));
			let t67: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(24))));
			let t68 = cat_w(lo(t66), lo(t67));
			let t69 = splat64(x3b as usize as u64) + t68;
			let t70 = cat_w(lo(t69), hi(t69));
			i135b2c48698d8efd(l, lid0, live, x0, t42, t43, t70, x4, t44);
		}
		x10 = t17;
		x10 = splat(4u32);
		let t71 = splat(72u32);
		let t72 = x8 + t71;
		let t73 = x8 + t4;
		let t74 = x4 * t2;
		let t75 = t73 + t74;
		let t76 = splat(6u32);
		i7c02f2a6bc981143(l, lid0, live, x0, t72, t75, &mut x10, t0, t76);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `sk_group_steps`.
pub(super) unsafe fn i9c2132ca78dc1e4d(l: &Launch, lid0: u32, x0: R<4>, x1: R<2>, x2: R<4>, x3: u32, mut x4: R<2>, x5: u32, x6: u32, arg8: *const u8) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z2; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x8 = t0;
	x9 = 0u32;
	loop {
		let t1 = splat(x9);
		let t2 = clt_r(t1, x1);
		if !any(&t2) { break; }
		x10 = x5.wrapping_add(x9);
		let t3 = iota(x10);
		let t4 = clt_r(t3, x1);
		let mut t5 = Z2;
		let t6 = !t4;
		{
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r])));
			let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r])));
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
		let mut t13 = Z2;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i0b37bc2e7fa0b135(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z2;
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
		let mut t24 = Z2;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t3 - x13;
			let t27: R<2>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = words2(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = splat64((t29[j] as usize).wrapping_mul(1) as u64);
					let t33 = iccde66a80b979156(l, lid0, splat(u32::MAX), t32);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t27 = regs2(t30);
			} else {
				let t34 = cat_w(lo(t26), Z2);
				t27 = iccde66a80b979156(l, lid0, t23, t34);
			}
			let t35: R<2>;
			let t36 = bits(&t23);
			if t36.count_ones() <= 2 {
				let t37 = words2(x11);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = splat64((t37[j] as usize).wrapping_mul(1) as u64);
					let t41 = iccde66a80b979156(l, lid0, splat(u32::MAX), t40);
					t38[j] = vgetq_lane_u32::<0>(t41[0]);
				}
				t35 = regs2(t38);
			} else {
				let t42 = cat_w(lo(x11), Z2);
				t35 = iccde66a80b979156(l, lid0, t23, t42);
			}
			let t43 = t27 + t35;
			t24 = bsl_r(t23, t43, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t44 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t44.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t44.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t45 = ne64(x2, splat64(0u64));
		let t46 = cne_r(x11, t0);
		let t47 = t45 & t46;
		{
			let t48 = splat(x3);
			let t49 = t48 + x4;
			let t50 = t49 + x14_0;
			let t51 = t3 - x13;
			let t52: R<2>;
			let t53 = bits(&t47);
			if t53.count_ones() <= 2 {
				let t54 = words4(x2);
				let t55 = words2(t50);
				let t56 = words2(t51);
				let mut t57 = [0u32; 8];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = splat64((((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8) as usize as u64);
					let t60 = splat(t55[j]);
					let t61 = splat64((t56[j] as usize).wrapping_mul(1) as u64);
					let t62 = icfbf8716a3017b01(l, lid0, splat(u32::MAX), t59, t60, t61);
					t57[j] = vgetq_lane_u32::<0>(t62[0]);
				}
				t52 = regs2(t57);
			} else {
				let t63 = cat_w(lo(t51), Z2);
				t52 = icfbf8716a3017b01(l, lid0, t47, x2, t50, t63);
			}
			let t64: R<2>;
			let t65 = bits(&t47);
			if t65.count_ones() <= 2 {
				let t66 = words4(x2);
				let t67 = words2(t52);
				let t68 = words2(x11);
				let mut t69 = [0u32; 8];
				let mut t70 = t65;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = splat64((((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8) as usize as u64);
					let t72 = splat(t67[j]);
					let t73 = splat64((t68[j] as usize).wrapping_mul(1) as u64);
					let t74 = icfbf8716a3017b01(l, lid0, splat(u32::MAX), t71, t72, t73);
					t69[j] = vgetq_lane_u32::<0>(t74[0]);
				}
				t64 = regs2(t69);
			} else {
				let t75 = cat_w(lo(x11), Z2);
				t64 = icfbf8716a3017b01(l, lid0, t47, x2, t52, t75);
			}
		}
		x4 = x4 + x14_4;
		let t76 = cne_r(x12_4, t0);
		if any(&t76) {
			let t77 = splat(1u32);
			x8 = x12_4 - t77;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `sk_add`.
pub(super) unsafe fn i9c5892037c3a1d8e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u64) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x7] = [Z2; 2];
	let [mut x3, mut x9] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i7073a4a70e5df7c9(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = ifdc090c5cd4618af(l, lid0, live, x3);
	let t0 = x0 + splat64(80u64);
	let t1: R<2> = lo(x4);
	let t2 = t0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(x5);
	let t5 = cgt_r(t4, t3);
	let t6 = t5 & live;
	if any(&t6) {
		let t7 = x0 + splat64(80u64);
		let t8: R<2> = lo(x4);
		let t9 = t7 + cat_w(t8, Z2);
		let t10 = splat((x5 as u8) as u32);
		sta_u8(t9, live, t10);
	}
	let t11 = x0 + splat64(8u64);
	let t12 = lda_u64(t11, live);
	let t13 = eq64(t12, splat64(3u64));
	let t14 = t13 & live;
	if any(&t14) {
		let t15 = x0 + splat64(51536u64);
		let t16 = if539e22d375b85b3(l, lid0, live, x4, x5);
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t16[r])));
		let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t16[r])));
		let t19 = cat_w(t17, t18);
		let t20 = t15 + t19;
		let t21 = lda_u32(t20, live);
		let t22 = splat(x2 as u32);
		let t23 = t21 + t22;
		sta_u32(t20, live, t23);
	}
	let t24 = splat64((x2 as i64) as u64);
	i09af2ee84df78b3d(l, lid0, live, x0, x3, t24);
	let t25 = addrs_w(x0, live);
	let t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27 = t26 + splat64(x2);
	sta_u64(x0, live, t27);
	let t28 = x0 + splat64(8u64);
	let t29: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
	let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
	let t31 = eq64(t30, splat64(2u64));
	let t32 = t31 & live;
	if any(&t32) {
		let t33 = i60c437e6c65d26b1(l, lid0, live, x0, x1, x2);
		if t33 {
			return;
		}
		iebaad2b65e66b48b(l, lid0, live, x0);
		x6 = 0u32;
		loop {
			let t34 = x0 + splat64(48u64);
			let t35: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(48u64 as u64 as usize));
			let t36 = ldj_u64(|j| (t35[j] as *const u8) as *const u8);
			let t37 = lt64(splat64(x6 as u64), t36);
			let t38 = t37 & live;
			if !any(&t38) { break; }
			let t39 = x0 + splat64(18768u64);
			let t40: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t41 = t39 + splat64((x6 as u64).wrapping_mul(16u64));
			let t42: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t43 = t41 + splat64(0u64.wrapping_mul(8u64));
			let t44: [usize; 8] = core::array::from_fn(|j| t42[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
			let t46 = ne64(t45, splat64((-1i64) as u64));
			let t47 = x0 + splat64(18768u64);
			let t48: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t49 = t47 + splat64((x6 as u64).wrapping_mul(16u64));
			let t50: [usize; 8] = core::array::from_fn(|j| t48[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t51 = t49 + splat64(1u64.wrapping_mul(8u64));
			let t52: [usize; 8] = core::array::from_fn(|j| t50[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
			let t54 = lt64s(splat64(0i64 as u64), t53);
			let t55 = t46 & t54;
			let t56 = t55 & live;
			if any(&t56) {
				let t57 = x0 + splat64(18768u64);
				let t58: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t59 = t57 + splat64((x6 as u64).wrapping_mul(16u64));
				let t60: [usize; 8] = core::array::from_fn(|j| t58[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t61 = t59 + splat64(0u64.wrapping_mul(8u64));
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t63 = ldj_u64(|j| (t62[j] as *const u8) as *const u8);
				let t64 = x0 + splat64(18768u64);
				let t65: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t66 = t64 + splat64((x6 as u64).wrapping_mul(16u64));
				let t67: [usize; 8] = core::array::from_fn(|j| t65[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t68 = t66 + splat64(1u64.wrapping_mul(8u64));
				let t69: [usize; 8] = core::array::from_fn(|j| t67[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
				ic309f8fa924bf7e3(l, lid0, live, x0, t63, t70);
			}
			let t71 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t72 = splat64(x2);
		ic309f8fa924bf7e3(l, lid0, live, x0, x1, t72);
		i55c2d1c8e6dd5500(l, lid0, live, x0);
	} else {
		let t73 = x0 + splat64(8u64);
		let t74: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
		let t75 = ldj_u64(|j| (t74[j] as *const u8) as *const u8);
		let t76 = eq64(t75, splat64(1u64));
		let t77 = t76 & live;
		if any(&t77) {
			let t78 = i65de056d35d1b65a(l, lid0, live, x0, x1, x2);
			if t78 {
				return;
			}
			let t79 = ica40f2af5d38ade3(l, lid0, live, x1);
			let t80 = x0 + splat64(32u64);
			let t81: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(32u64 as u64 as usize));
			let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
			let t83 = lt64(t82, splat64(1024u64));
			x7 = t79 & t83;
			let t84 = x7 & live;
			if any(&t84) {
				i588d315592b8772c(l, lid0, live, x0);
			} else {
				iebaad2b65e66b48b(l, lid0, live, x0);
			}
			x8 = 0u32;
			't85: loop {
				if !(x8 < 4096u32) { break; }
				't86: {
					let t87 = x0 + splat64(2384u64);
					let t88: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(2384u64 as u64 as usize));
					let t89 = t87 + splat64((x8 as u64).wrapping_mul(4u64));
					let t90: [usize; 8] = core::array::from_fn(|j| t88[j].wrapping_add((x8 as u64).wrapping_mul(4u64) as u64 as usize));
					let t91 = ldj_u32(|j| (t90[j] as *const u8) as *const u8);
					x9 = cat_w(lo(t91), Z2);
					let t92 = eq64(x9, splat64(0u64));
					let t93 = t92 & live;
					if any(&t93) {
						break 't86;
					}
					let t94 = x7 & live;
					if any(&t94) {
						let t95 = x0 + splat64(24u64);
						let t96: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t97 = ldj_u64(|j| (t96[j] as *const u8) as *const u8);
						let t98 = t97 + splat64((x8 as i64) as u64);
						ic94eab34b068b6cd(l, lid0, live, x0, t98, x9);
					} else {
						let t99 = x0 + splat64(24u64);
						let t100: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t101 = ldj_u64(|j| (t100[j] as *const u8) as *const u8);
						let t102 = t101 + splat64((x8 as i64) as u64);
						ic309f8fa924bf7e3(l, lid0, live, x0, t102, x9);
					}
				}
				let t103 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t104 = x7 & live;
			if any(&t104) {
				let t105 = i60c437e6c65d26b1(l, lid0, live, x0, x1, x2);
			} else {
				let t106 = splat64(x2);
				ic309f8fa924bf7e3(l, lid0, live, x0, x1, t106);
				i55c2d1c8e6dd5500(l, lid0, live, x0);
			}
		} else {
			let t107 = x0 + splat64(8u64);
			let t108: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
			let t109 = ldj_u64(|j| (t108[j] as *const u8) as *const u8);
			let t110 = eq64(t109, splat64(0u64));
			let t111 = t110 & live;
			if any(&t111) {
				let t112 = i6e10d30a7cca2746(l, lid0, live, x0, x1, x2 as i64);
				let t113 = !t112;
				let t114 = t113 & live;
				if any(&t114) {
					ibc9e5bb104e46178(l, lid0, live, x0, x1, x2);
				}
			}
		}
	}
}

/// `cand_key`.
pub(super) unsafe fn i9cdfedbf7b60428a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: R<2>, x5: &mut R<4>) -> R<2> {
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x4, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words2(x4);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat(t9[j]);
				let t13 = i14375ac8b7703f7c(l, lid0, splat(u32::MAX), arg0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24)), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs2(t10);
		} else {
			t7 = i0fd9ac52df8aaf1f(l, lid0, t5, arg0, x1b, x1i, x4);
		}
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t14 = splat(4294967295u32);
		t4 = bsl_r(t6, t14, t4);
	}
	x6 = t4;
	let t15 = splat(4294967295u32);
	let t16 = ceq_r(x6, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat(0i32 as u32);
		t17 = bsl_r(t18, t20, t17);
	}
	if any(&t19) {
		let t21 = i1dd46ff46dce23f7(l, lid0, t19, arg0, x2, x3, x6, &mut (*x5));
		t17 = bsl_r(t19, t21, t17);
	}
	res = t17;
	return res;
}

/// `merge_segments_inner`.
pub(super) unsafe fn i9d1cde8f403a22d1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		i74b7fc625a63b70f(l, lid0, live, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `bi_kept`.
pub(super) unsafe fn i9d1e4ce3520e6850(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = if04e8aa8cb479311(l, lid0, live, t0, t1, x2);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = if04e8aa8cb479311(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `sk_sign`.
pub(super) unsafe fn i9d70ab63abee4082(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = lo(x0) & t0;
	let t2 = eq64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(1i32 as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat((-1i32) as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `k0_pass_scan_inner`.
pub(super) unsafe fn i9d8a37879ed83e19(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<4>; 25] = [Z4; 25];
	let mut x28 = [[0u8; 136]; 8];
	let mut x29: [R<2>; 8] = [Z2; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z2; 12];
	let [mut x15, mut x16, mut x17, mut x20, mut x23] = [Z4; 5];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x15, splat(u32::MAX));
	x16 = i70be7940f727e75f(l, lid0, splat(u32::MAX), arg0, arg2);
	let t23 = addrs_w(x16, splat(u32::MAX));
	let t24 = splat64(arg0 as usize as u64);
	let t25 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t24, t25);
	let t26 = addrs_w(x17, splat(u32::MAX));
	x18 = i42e747b7a081e899(l, lid0, splat(u32::MAX), x16);
	x19 = i3f99d7c884144aec(l, lid0, splat(u32::MAX), x15, x18);
	x20 = splat64(9223372036854775807u64);
	x21 = 0u32;
	loop {
		let t27 = splat(x21);
		let t28 = clt_r(t27, x19);
		if !any(&t28) { break; }
		x22 = x9.wrapping_add(x21);
		let t29 = iota(x22);
		let t30 = clt_r(t29, x19);
		let mut t31: R<2> = t30;
		if any(&t30) {
			let t32: R<2>;
			let t33 = bits(&t30);
			if t33.count_ones() <= 2 {
				let t34 = words2(x18);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = splat(t34[j]);
					let t38 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t37);
					t35[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t32 = regs2(t35);
			} else {
				t32 = ia4bb37e588b9217d(l, lid0, t30, x18);
			}
			let t39: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t40 = t32 + t39;
			let t41: R<2> = lo(t40);
			let t42 = x15 + cat_w(t41, Z2);
			let t43 = lda_u32(t42, t30);
			let t44 = splat(4294967295u32);
			let t45 = ceq_r(t43, t44);
			t31 = bsl_r(t30, t45, t31);
		}
		let mut t46 = Z4;
		let t47 = !t31;
		{
			let t48 = cat_w(lo(t29), Z2);
			t46 = bsl_w(t31, t48, t46);
		}
		{
			let t49 = splat64(9223372036854775807u64);
			t46 = bsl_w(t47, t49, t46);
		}
		x23 = t46;
		x23 = i0dea0a9cf780e39b(l, lid0, 1u32, x23, x9, x10, arg8);
		let t50 = lt64(x23, x20);
		let mut t51 = Z4;
		let t52 = !t50;
		{
			t51 = bsl_w(t50, x23, t51);
		}
		{
			t51 = bsl_w(t52, x20, t51);
		}
		x20 = t51;
		x21 = x21.wrapping_add(x10);
	}
	let t53 = ne64(x20, splat64(9223372036854775807u64));
	if any(&t53) {
		let t54 = iota(x9);
		let t55 = cne_r(t54, t0);
		let t56 = t53 & t55;
		{
			live = live & !t56;
		}
		let t57 = t53 & live;
		if any(&t57) {
			x26 = splat(4294967295u32);
			let t58: R<2> = lo(x20);
			x27 = i742a904f1cf694d5(l, lid0, t57, arg0, arg1, arg2, t58, &mut x24, &mut x25);
			let t59 = words2(t57);
			for j in 0..8 { if t59[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t60 = words2(t57);
			for j in 0..8 { if t60[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t61 = iota(0u32);
			let t62 = words2(t61);
			stj_u32(t57, t0, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t62[j] as usize * 136));
			let t63 = words2(t57);
			for j in 0..8 { if t63[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t64 = words2(t61);
			stj_u32(t57, t0, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t64[j] as usize * 136));
			let t65 = words2(t57);
			for j in 0..8 { if t65[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t66 = splat64(0u64);
			let t67 = words2(t61);
			stj_u64(t57, t66, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t67[j] as usize * 136));
			let t68 = splat(if 0i32 != 0 { 1 } else { 0 });
			let t69 = words2(t61);
			stj_u8(t57, t68, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t69[j] as usize * 136));
			let t70 = splat(0i32 as u32);
			let t71 = words2(t61);
			stj_u32(t57, t70, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t71[j] as usize * 136));
			let t72 = x28.as_mut_ptr() as *const u8;
			let t73 = i0895fc0fdae5dd26(l, lid0, t57, &mut x24, t72, 0u32, x27, &mut x26);
			let t74 = x15 + splat64(328u64);
			let t75: [usize; 8] = core::array::from_fn(|j| t22[j].wrapping_add(328u64 as u64 as usize));
			sta_u32(t74, t57, t73);
			let t76 = x15 + splat64(320u64);
			let t77: [usize; 8] = core::array::from_fn(|j| t22[j].wrapping_add(320u64 as u64 as usize));
			let t78 = cat_w(lo(x26), Z2);
			sta_u64(t76, t57, t78);
			let t79 = x15 + splat64(332u64);
			let t80: [usize; 8] = core::array::from_fn(|j| t22[j].wrapping_add(332u64 as u64 as usize));
			sta_u32(t79, t57, x25);
			let t81 = x15 + splat64(344u64);
			let t82: [usize; 8] = core::array::from_fn(|j| t22[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t81, t57, x24[21]);
			live = live & !t57;
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 8u32) { break; }
			let t83 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			x29[t83] = bsl_r(live, t0, x29[t83]);
			let t84 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			let t85 = splat(x31);
			let t86 = clt_r(t85, x19);
			let t87 = t86 & live;
			if !any(&t87) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 8u32) { break; }
				let t88 = iota(x32);
				let t89 = clt_r(t88, x19);
				let mut t90 = Z2;
				let t91 = live & t89;
				let t92 = live & !t89;
				if any(&t91) {
					let t93: R<2>;
					let t94 = bits(&t91);
					if t94.count_ones() <= 2 {
						let t95 = words2(x18);
						let mut t96 = [0u32; 8];
						let mut t97 = t94;
						while t97 != 0 {
							let j = t97.trailing_zeros() as usize;
							t97 &= t97 - 1;
							let t98 = splat(t95[j]);
							let t99 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t98);
							t96[j] = vgetq_lane_u32::<0>(t99[0]);
						}
						t93 = regs2(t96);
					} else {
						t93 = ia4bb37e588b9217d(l, lid0, t91, x18);
					}
					let t100: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t101 = t93 + t100;
					let t102: R<2> = lo(t101);
					let t103 = x15 + cat_w(t102, Z2);
					let t104 = lda_u32(t103, t91);
					t90 = bsl_r(t91, t104, t90);
				}
				{
					t90 = bsl_r(t92, t0, t90);
				}
				x34 = t90;
				let t105 = i0f499d605d2cc203(l, lid0, live, x34, x9, x10, arg8);
				let t106 = iota(0u32);
				let t107 = ix_on(live, t106);
				x35_0 = ld_u32((t105.as_ptr() as *const u8) as *const u8, t107, 8);
				let t108 = ix_on(live, t106);
				x35_4 = ld_u32((t105.as_ptr() as *const u8).wrapping_add(4) as *const u8, t108, 8);
				let t109 = clt_r(t88, x19);
				let t110 = live & t109;
				{
					let t111 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t112 = x29[t111] + x35_0;
					let t113: R<2>;
					let t114 = bits(&t110);
					if t114.count_ones() <= 2 {
						let t115 = words2(x18);
						let mut t116 = [0u32; 8];
						let mut t117 = t114;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = splat(t115[j]);
							let t119 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t118);
							t116[j] = vgetq_lane_u32::<0>(t119[0]);
						}
						t113 = regs2(t116);
					} else {
						t113 = ia4bb37e588b9217d(l, lid0, t110, x18);
					}
					let t120: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t121 = t113 + t120;
					let t122: R<2> = lo(t121);
					let t123 = x15 + cat_w(t122, Z2);
					sta_u32(t123, t110, t112);
				}
				let t124 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t125 = x29[t124] + x35_4;
				x29[t124] = bsl_r(live, t125, x29[t124]);
				let t126 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t127 = iota(x9);
		let t128 = ceq_r(t127, t0);
		let t129 = live & t128;
		{
			x36 = t0;
			x37 = 0u32;
			loop {
				if !(x37 < 8u32) { break; }
				let t130 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t131 = ceq_r(x29[t130], t0);
				let mut t132 = Z2;
				let t133 = t129 & t131;
				let t134 = t129 & !t131;
				{
					t132 = bsl_r(t133, t0, t132);
				}
				if any(&t134) {
					let t135: R<4>;
					let t136 = bits(&t134);
					if t136.count_ones() <= 2 {
						let mut t137 = [0u32; 16];
						let mut t138 = t136;
						while t138 != 0 {
							let j = t138.trailing_zeros() as usize;
							t138 &= t138 - 1;
							let t139: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t140 = splat64(arg0 as usize as u64);
							let t141 = splat(t139);
							let t142 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t140, t141);
							t137[j] = vgetq_lane_u32::<0>(t142[0]);
							t137[8 + j] = vgetq_lane_u32::<0>(t142[2]);
						}
						t135 = regs4(t137);
					} else {
						let t143: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t144 = splat64(arg0 as usize as u64);
						let t145 = splat(t143);
						t135 = i85bc70d2d1fc67db(l, lid0, t134, t144, t145);
					}
					let t146 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t147 = i4f68bfb41868674e(l, lid0, t134, t135, x29[t146]);
					t132 = bsl_r(t134, t147, t132);
				}
				x38 = t132;
				let t148 = bits(&t129);
				if t148 != 0 {
				    let j = 31 - t148.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x38)[j]);
				}
				let t149 = splat(4294967295u32);
				let t150 = ceq_r(x38, t149);
				let mut t151 = Z2;
				let t152 = t129 & t150;
				let t153 = t129 & !t150;
				{
					t151 = bsl_r(t152, t149, t151);
				}
				{
					let t154 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t155 = x38 + x29[t154];
					t151 = bsl_r(t153, t155, t151);
				}
				let t156 = x15 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64);
				let t157: [usize; 8] = core::array::from_fn(|j| t22[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as u64 as usize));
				sta_u32(t156, t129, t151);
				let t158 = ceq_r(x38, t149);
				let mut t159 = Z2;
				let t160 = t129 & t158;
				let t161 = t129 & !t158;
				{
					t159 = bsl_r(t160, t0, t159);
				}
				{
					let t162 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t159 = bsl_r(t161, x29[t162], t159);
				}
				x36 = x36 + t159;
				let t163 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t164 = x15 + splat64(336u64);
			let t165: [usize; 8] = core::array::from_fn(|j| t22[j].wrapping_add(336u64 as u64 as usize));
			let t166 = cat_w(lo(x36), Z2);
			sta_u64(t164, t129, t166);
		}
		i07563fa947a53de0(l, lid0, live);
		x39 = x9;
		let mut t167 = live;
		loop {
			let t168 = iota(x39);
			let t169 = clt_r(t168, x19);
			t167 = t167 & t169;
			if !any(&t167) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 8u32) { break; }
				let t170: R<2>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t170 = splat(4294967295u32);
				} else {
					let t171: R<2>;
					let t172 = bits(&t167);
					if t172.count_ones() <= 2 {
						let t173 = words2(x18);
						let mut t174 = [0u32; 8];
						let mut t175 = t172;
						while t175 != 0 {
							let j = t175.trailing_zeros() as usize;
							t175 &= t175 - 1;
							let t176 = splat(t173[j]);
							let t177 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t176);
							t174[j] = vgetq_lane_u32::<0>(t177[0]);
						}
						t171 = regs2(t174);
					} else {
						t171 = ia4bb37e588b9217d(l, lid0, t167, x18);
					}
					let t178: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t179 = t171 + t178;
					let t180: R<2> = lo(t179);
					let t181 = x15 + cat_w(t180, Z2);
					let t182 = lda_u32(t181, t167);
					let t183 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t170 = t183 + t182;
				}
				let t184: R<2>;
				let t185 = bits(&t167);
				if t185.count_ones() <= 2 {
					let t186 = words2(x18);
					let mut t187 = [0u32; 8];
					let mut t188 = t185;
					while t188 != 0 {
						let j = t188.trailing_zeros() as usize;
						t188 &= t188 - 1;
						let t189 = splat(t186[j]);
						let t190 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t189);
						t187[j] = vgetq_lane_u32::<0>(t190[0]);
					}
					t184 = regs2(t187);
				} else {
					t184 = ia4bb37e588b9217d(l, lid0, t167, x18);
				}
				let t191: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t192 = t184 + t191;
				let t193: R<2> = lo(t192);
				let t194 = x15 + cat_w(t193, Z2);
				sta_u32(t194, t167, t170);
				let t195 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t196 = t167 & live;
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `atom_hash`.
pub(super) unsafe fn i9dea96b08d7ce4b8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = Z2;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = ibd3aaf17f8c667e3(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t2 = t2 & t7;
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t15 = splat(8u32);
			let t16 = t15 * t14;
			let t17: R<2> = lo(t13);
			let t18: R<2> = lo(t16);
			let t19 = shlv64(cat_w(t17, Z2), t18);
			let t20 = x2 | t19;
			x2 = bsl_w(t8, t20, x2);
			let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t22 = splat(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = t8 & t23;
			{
				let t25: R<4>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = words4(x1);
					let t28 = words4(x2);
					let mut t29 = [0u32; 16];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = splat64((t27[8 + j] as u64) << 32 | t27[j] as u64);
						let t32 = splat64((t28[8 + j] as u64) << 32 | t28[j] as u64);
						let t33 = i0a4e63736ece0b4f(l, lid0, splat(u32::MAX), t31, t32);
						t29[j] = vgetq_lane_u32::<0>(t33[0]);
						t29[8 + j] = vgetq_lane_u32::<0>(t33[2]);
					}
					t25 = regs4(t29);
				} else {
					t25 = i0a4e63736ece0b4f(l, lid0, t24, x1, x2);
				}
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t34 = t8 & live;
			let t35 = x7;
			x7 = x7.wrapping_add(1u32);
			let t36 = x6;
			x6 = x6 - t34;
		}
	}
	let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t38 = cne_r(t37, t1);
	let t39 = live & t38;
	{
		let t40: R<4>;
		let t41 = bits(&t39);
		if t41.count_ones() <= 2 {
			let t42 = words4(x1);
			let t43 = words4(x2);
			let mut t44 = [0u32; 16];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = splat64((t42[8 + j] as u64) << 32 | t42[j] as u64);
				let t47 = splat64((t43[8 + j] as u64) << 32 | t43[j] as u64);
				let t48 = i0a4e63736ece0b4f(l, lid0, splat(u32::MAX), t46, t47);
				t44[j] = vgetq_lane_u32::<0>(t48[0]);
				t44[8 + j] = vgetq_lane_u32::<0>(t48[2]);
			}
			t40 = regs4(t44);
		} else {
			t40 = i0a4e63736ece0b4f(l, lid0, t39, x1, x2);
		}
		x1 = bsl_w(t39, t40, x1);
	}
	let t49 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t49);
	return res;
}

/// `kill_place`.
pub(super) unsafe fn i9e774061aca8e711(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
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
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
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
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37: R<2>;
				let t38 = bits(&t29);
				if t38.count_ones() <= 2 {
					let t39 = words2(t36);
					let t40 = words2(x9);
					let mut t41 = [0u32; 8];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = splat(t39[j]);
						let t44 = splat(t40[j]);
						let t45 = i7cd053637021cafb(l, lid0, splat(u32::MAX), x0, t43, t44);
						t41[j] = vgetq_lane_u32::<0>(t45[0]);
					}
					t37 = regs2(t41);
				} else {
					t37 = i7cd053637021cafb(l, lid0, t29, x0, t36, x9);
				}
				let t46 = t29 & t37;
				{
					let t47 = splat(1u32);
					let t48 = x15 + t47;
					x13 = bsl_r(t46, t48, x13);
				}
				let t49 = t29 & !t37;
				{
					x14 = bsl_r(t49, x15, x14);
				}
			}
			let t50 = x13 - x12;
			let t51 = x10 + t50;
			x10 = bsl_r(t22, t51, x10);
		}
		let t52 = t17 & live;
		let t53 = x12 + x4;
		x12 = bsl_r(t52, t53, x12);
	}
	res = x10;
	return res;
}

/// `scan_item`.
pub(super) unsafe fn ia0132737aa741174(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, mut x3: R<2>) -> [[u8; 32]; 8] {
	let mut x11 = [[0u8; 56]; 8];
	let mut x4_26: u16 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [Z2; 15];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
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
		let t5 = ibef4860cc9073cb2(l, lid0, t2, t4, x3);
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
		let mut t19 = [[0u8; 32]; 8];
		let t20 = words2(x4_0);
		let t21 = words2(x4_4);
		let t22 = words2(x4_8);
		let t23 = words2(x4_12);
		let t24 = words2(x4_16);
		let t25 = words2(x4_20);
		let t26 = words2(x4_24);
		let t27 = words2(x4_25);
		let t28 = words2(x4_28);
		for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t26[j] != 0); (t19[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t27[j] != 0); (t19[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words2(t2);
		for j in 0..8 { if t29[j] != 0 { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = live & !t2;
	}
	if any(&live) {
		x3 = x3 - x2;
		let t30 = x1 + splat64(344u64);
		x5 = lda_u32(t30, live);
		let t31 = x1 + splat64(348u64);
		x6 = lda_u32(t31, live);
		let t32 = Z2;
		let t33 = ceq_r(x3, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = splat(488u32);
			let t36 = t35 + x5;
			let t37 = i4184d0be8b955660(l, lid0, t34, x1, t35, t36);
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
			let mut t52 = [[0u8; 32]; 8];
			let t53 = words2(x4_0);
			let t54 = words2(x4_4);
			let t55 = words2(x4_8);
			let t56 = words2(x4_12);
			let t57 = words2(x4_16);
			let t58 = words2(x4_20);
			let t59 = words2(x4_24);
			let t60 = words2(x4_25);
			let t61 = words2(x4_28);
			for j in 0..8 { (t52[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t53[j]); (t52[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t54[j]); (t52[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t55[j]); (t52[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t56[j]); (t52[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t57[j]); (t52[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t58[j]); (t52[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t59[j] != 0); (t52[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t60[j] != 0); (t52[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t52[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t61[j]); }
			let t62 = words2(t34);
			for j in 0..8 { if t62[j] != 0 { res[j] = (((t52.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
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
				let t70 = i4184d0be8b955660(l, lid0, t65, x1, t67, t69);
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
				let mut t85 = [[0u8; 32]; 8];
				let t86 = words2(x4_0);
				let t87 = words2(x4_4);
				let t88 = words2(x4_8);
				let t89 = words2(x4_12);
				let t90 = words2(x4_16);
				let t91 = words2(x4_20);
				let t92 = words2(x4_24);
				let t93 = words2(x4_25);
				let t94 = words2(x4_28);
				for j in 0..8 { (t85[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t86[j]); (t85[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t87[j]); (t85[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t88[j]); (t85[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t89[j]); (t85[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t90[j]); (t85[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t91[j]); (t85[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t92[j] != 0); (t85[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t93[j] != 0); (t85[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t85[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
				let t95 = words2(t65);
				for j in 0..8 { if t95[j] != 0 { res[j] = (((t85.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = live & !t65;
			}
			if any(&live) {
				let t96 = splat(2u32);
				let t97 = x3 - t96;
				x7 = R(core::array::from_fn(|r| vshlq_u32(t97[r], vdupq_n_s32(-1))));
				let t98: R<4>;
				let t99 = bits(&live);
				if t99.count_ones() <= 2 {
					let t100 = words4(x0);
					let t101 = words2(x7);
					let mut t102 = [0u32; 16];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = splat64((((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
						let t105 = splat(t101[j]);
						let t106 = i353a211a8494d5a8(l, lid0, splat(u32::MAX), t104, t105);
						t102[j] = vgetq_lane_u32::<0>(t106[0]);
						t102[8 + j] = vgetq_lane_u32::<0>(t106[2]);
					}
					t98 = regs4(t102);
				} else {
					t98 = i353a211a8494d5a8(l, lid0, live, x0, x7);
				}
				x8 = lo(t98);
				let t107 = x3 - t96;
				let t108: R<2> = R(core::array::from_fn(|r| vandq_u32(t107[r], vdupq_n_u32(1u32))));
				let t109 = splat(4u32);
				let t110 = t109 * t108;
				let t111 = x8 + t110;
				let t112: R<2> = lo(t111);
				let t113 = x1 + cat_w(t112, Z2);
				x9 = lda_u32(t113, live);
				let t114 = x3 - t96;
				let t115: R<2> = R(core::array::from_fn(|r| vandq_u32(t114[r], vdupq_n_u32(1u32))));
				x10 = ceq_r(t115, t63);
				let mut t116 = Z2;
				let t117 = live & x10;
				let t118 = live & !x10;
				{
					t116 = bsl_r(t117, t109, t116);
				}
				{
					t116 = bsl_r(t118, t32, t116);
				}
				x4_28 = x8 + t116;
				let mut t119 = Z2;
				let t120 = live & x10;
				let t121 = live & !x10;
				{
					let t122 = ceq_r(x9, t0);
					let t123: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t122[r])));
					t119 = bsl_r(t120, t123, t119);
				}
				{
					let t124 = ceq_r(x9, t0);
					let t125 = splat(4294967294u32);
					let t126 = ceq_r(x9, t125);
					let t127 = t124 | t126;
					let t128: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t127[r])));
					t119 = bsl_r(t121, t128, t119);
				}
				x4_24 = tst_r(t119, t119);
				let t129 = !x4_24;
				let t130 = live & t129;
				if any(&t130) {
					let t131 = i4184d0be8b955660(l, lid0, t130, x1, t32, t32);
					let t132 = iota(0u32);
					let t133 = ix_on(t130, t132);
					let t134 = ld_u32((t131.as_ptr() as *const u8) as *const u8, t133, 24);
					x4_0 = bsl_r(t130, t134, x4_0);
					let t135 = ix_on(t130, t132);
					let t136 = ld_u32((t131.as_ptr() as *const u8).wrapping_add(4) as *const u8, t135, 24);
					x4_4 = bsl_r(t130, t136, x4_4);
					let t137 = ix_on(t130, t132);
					let t138 = ld_u32((t131.as_ptr() as *const u8).wrapping_add(8) as *const u8, t137, 24);
					x4_8 = bsl_r(t130, t138, x4_8);
					let t139 = ix_on(t130, t132);
					let t140 = ld_u32((t131.as_ptr() as *const u8).wrapping_add(12) as *const u8, t139, 24);
					x4_12 = bsl_r(t130, t140, x4_12);
					let t141 = ix_on(t130, t132);
					let t142 = ld_u32((t131.as_ptr() as *const u8).wrapping_add(16) as *const u8, t141, 24);
					x4_16 = bsl_r(t130, t142, x4_16);
					let t143 = ix_on(t130, t132);
					let t144 = ld_u32((t131.as_ptr() as *const u8).wrapping_add(20) as *const u8, t143, 24);
					x4_20 = bsl_r(t130, t144, x4_20);
					let mut t145 = [[0u8; 32]; 8];
					let t146 = words2(x4_0);
					let t147 = words2(x4_4);
					let t148 = words2(x4_8);
					let t149 = words2(x4_12);
					let t150 = words2(x4_16);
					let t151 = words2(x4_20);
					let t152 = words2(x4_24);
					let t153 = words2(x4_25);
					let t154 = words2(x4_28);
					for j in 0..8 { (t145[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t146[j]); (t145[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t147[j]); (t145[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t148[j]); (t145[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t149[j]); (t145[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t150[j]); (t145[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t151[j]); (t145[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t152[j] != 0); (t145[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t153[j] != 0); (t145[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t145[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t154[j]); }
					let t155 = words2(t130);
					for j in 0..8 { if t155[j] != 0 { res[j] = (((t145.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !t130;
				}
				if any(&live) {
					let t156 = i8d1bd7d2a037cdc1(l, lid0, live, x0, x7);
					let t157 = words2(live);
					for j in 0..8 { if t157[j] != 0 { core::ptr::copy(((t156.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t158 = Z2;
					let t159 = live & x10;
					let t160 = live & !x10;
					if any(&t159) {
						let t161 = iota(0u32);
						let t162 = ix_on(t159, t161);
						let t163 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t162, 56);
						t158 = bsl_r(t159, t163, t158);
					}
					if any(&t160) {
						let t164 = iota(0u32);
						let t165 = ix_on(t160, t164);
						let t166 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t165, 56);
						t158 = bsl_r(t160, t166, t158);
					}
					x4_24 = tst_r(t158, t158);
					let t167 = ceq_r(x9, t0);
					x4_25 = x10 | t167;
					let mut t168 = Z4;
					let t169 = live & x10;
					let t170 = live & !x10;
					{
						let t171 = iota(0u32);
						let t172: R<2> = R(core::array::from_fn(|r| vmulq_u32(t171[r], vdupq_n_u32(56))));
						let t173: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t171[r], vdupq_n_u32(56))));
						let t174 = cat_w(lo(t172), lo(t173));
						let t175 = splat64((x11.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t174;
						let t176 = cat_w(lo(t175), hi(t175));
						t168 = bsl_w(t169, t176, t168);
					}
					{
						let t177 = iota(0u32);
						let t178: R<2> = R(core::array::from_fn(|r| vmulq_u32(t177[r], vdupq_n_u32(56))));
						let t179: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t177[r], vdupq_n_u32(56))));
						let t180 = cat_w(lo(t178), lo(t179));
						let t181 = splat64((x11.as_mut_ptr() as *const u8) as usize as u64) + t180;
						let t182 = cat_w(lo(t181), hi(t181));
						t168 = bsl_w(t170, t182, t168);
					}
					x4_0 = lda_u32(t168, live);
					let t183 = t168 + splat64(4u64);
					x4_4 = lda_u32(t183, live);
					let t184 = t168 + splat64(8u64);
					x4_8 = lda_u32(t184, live);
					let t185 = t168 + splat64(12u64);
					x4_12 = lda_u32(t185, live);
					let t186 = t168 + splat64(16u64);
					x4_16 = lda_u32(t186, live);
					let t187 = t168 + splat64(20u64);
					x4_20 = lda_u32(t187, live);
					let mut t188 = [[0u8; 32]; 8];
					let t189 = words2(x4_0);
					let t190 = words2(x4_4);
					let t191 = words2(x4_8);
					let t192 = words2(x4_12);
					let t193 = words2(x4_16);
					let t194 = words2(x4_20);
					let t195 = words2(x4_24);
					let t196 = words2(x4_25);
					let t197 = words2(x4_28);
					for j in 0..8 { (t188[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t189[j]); (t188[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t190[j]); (t188[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t191[j]); (t188[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t192[j]); (t188[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t193[j]); (t188[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t194[j]); (t188[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t195[j] != 0); (t188[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t196[j] != 0); (t188[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t188[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t197[j]); }
					let t198 = words2(live);
					for j in 0..8 { if t198[j] != 0 { res[j] = (((t188.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `text_ascii`.
pub(super) unsafe fn ia06205cb649db67e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t2 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `ix_place`.
pub(super) unsafe fn ia11ea811ebba2389(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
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
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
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
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37: R<2>;
				let t38 = bits(&t29);
				if t38.count_ones() <= 2 {
					let t39 = words2(t36);
					let t40 = words2(x9);
					let mut t41 = [0u32; 8];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = splat(t39[j]);
						let t44 = splat(t40[j]);
						let t45 = i87952a2fbb15fc6b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)), t43, t44);
						t41[j] = vgetq_lane_u32::<0>(t45[0]);
					}
					t37 = regs2(t41);
				} else {
					t37 = i3d1ca75bca57540d(l, lid0, t29, x0b, x0i, t36, x9);
				}
				let t46 = t29 & t37;
				{
					let t47 = splat(1u32);
					let t48 = x15 + t47;
					x13 = bsl_r(t46, t48, x13);
				}
				let t49 = t29 & !t37;
				{
					x14 = bsl_r(t49, x15, x14);
				}
			}
			let t50 = x13 - x12;
			let t51 = x10 + t50;
			x10 = bsl_r(t22, t51, x10);
		}
		let t52 = t17 & live;
		let t53 = x12 + x4;
		x12 = bsl_r(t52, t53, x12);
	}
	res = x10;
	return res;
}

/// `desc_row`.
pub(super) unsafe fn ia1d78e6de763232e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		let t5 = lt64(x4, x5);
		let t6 = t5 & live;
		if !any(&t6) { break; }
		let t7 = x4 + x5;
		let t8 = splat(2u32);
		let (mut t9xl, mut t9xh, mut t9yl, mut t9yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t9xl.as_mut_ptr().add(0), t7[0]); vst1q_u32(t9xh.as_mut_ptr().add(0), t7[2]); vst1q_u32(t9yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t9yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(4), t7[1]); vst1q_u32(t9xh.as_mut_ptr().add(4), t7[3]); vst1q_u32(t9yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t9yh.as_mut_ptr().add(4), Z);
		for j in 0..8 { let q = (((t9xh[j] as u64) << 32 | t9xl[j] as u64) as u64).checked_div(((t9yh[j] as u64) << 32 | t9yl[j] as u64) as u64).unwrap_or(0) as u64; t9xl[j] = q as u32; t9xh[j] = (q >> 32) as u32; }
		let t10: R<2> = R([vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4))]);
		let t11: R<2> = R([vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4))]);
		x6 = cat_w(t10, t11);
		let t12 = x6 * splat64(32u64);
		let t13 = x3 + t12;
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = t15 & live;
		if any(&t16) {
			x4 = x6 + splat64(1u64);
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = x4 * splat64(32u64);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t17 & t21;
	let mut t23 = Z4;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26 = x4 * splat64(32u64);
		let t27 = x3 + t26;
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn ia3e80698c8502d14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = i31b4fd6c92cb5acf(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn ia408b66265777437(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
	let mut x10 = Z2;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 48u32);
	x6 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = splat64(8u64) * x8;
		let t7 = x6 + t6;
		let t8 = t5 + t7;
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = t1 & t9;
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		if any(&t12) {
			let t13: R<2> = lo(x9);
			let t14 = splat(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64(18446744069414584320u64);
			let t16 = eq64(t15, x7);
			let t17: R<2> = lo(x10);
			let t18 = ge64(cat_w(t17, Z2), x3);
			let t19 = t16 & t18;
			let t20: R<2> = lo(x10);
			let t21 = lt64(cat_w(t20, Z2), x4);
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<2> = t22;
			if any(&t23) {
				let t25: R<2> = lo(x10);
				let t26 = cat_w(t25, Z2) - x3;
				let t27: R<2>;
				let t28 = bits(&t23);
				if t28.count_ones() <= 2 {
					let t29 = words4(t26);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = splat64((t29[8 + j] as u64) << 32 | t29[j] as u64);
						let t33 = i22ac91309745e595(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t32, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(56)));
						t30[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t27 = regs2(t30);
				} else {
					t27 = i708067e62afcc7c6(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				}
				t24 = bsl_r(t23, t27, t24);
			}
			let t34 = t12 & t24;
			{
				res = bsl_r(t34, x10, res);
				live = live & !t34;
			}
		}
		let t35 = t1 & live;
		let t36 = x8 + splat64(1u64);
		x8 = t36 & x5;
		t1 = t1 & live;
	}
	res
}

/// `order_open_inner`.
pub(super) unsafe fn ia42d8eb7902967b8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = ic7c3c4386fa88b48(l, lid0, live, arg0, arg1, arg2);
		let t15 = words2(live);
		for j in 0..8 { if t15[j] != 0 { core::ptr::copy(((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 128); } }
		let t16 = splat64(arg0 as usize as u64);
		let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t16, t17);
		let t18 = addrs_w(x11, live);
		let t19 = iota(0u32);
		let t20 = ix_on(live, t19);
		let t21 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *const u8, t20, 128);
		let t22 = ix_on(live, t19);
		let t23 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t22, 128);
		let t24 = splat(4u32);
		let t25 = t24 * t23;
		let t26 = t21 + t25;
		let t27 = i4c80674e5f009fa1(l, lid0, live, x11);
		let t28 = t26 + t27;
		let t29 = cat_w(lo(t28), Z2);
		let t30 = i232d6db3e563b71e(l, lid0, live, arg5, 1u32, t29);
		let t31 = !t30;
		let t32 = live & t31;
		{
			live = live & !t32;
		}
		if any(&live) {
			i1b6ea54d1eaf3834(l, lid0, live, x11);
			let t33 = ic7c3c4386fa88b48(l, lid0, live, arg0, arg1, arg2);
			let t34 = words2(live);
			for j in 0..8 { if t34[j] != 0 { core::ptr::copy(((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 128); } }
			let t35 = ix_on(live, t19);
			let t36 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t35, 128);
			let t37 = ix_on(live, t19);
			let t38 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t37, 128);
			let t39: R<2> = lo(t38);
			let t40 = x11 + cat_w(t39, Z2);
			sta_u32(t40, live, t36);
			let t41 = ix_on(live, t19);
			let t42 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t41, 128);
			let t43 = ix_on(live, t19);
			let t44 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t43, 128);
			let t45 = t44 + t24;
			let t46: R<2> = lo(t45);
			let t47 = x11 + cat_w(t46, Z2);
			sta_u32(t47, live, t42);
			x12 = 0u32;
			loop {
				if !(x12 < 4u32) { break; }
				let t48 = ix_on(live, t19);
				let t49 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x12 as u64).wrapping_mul(4u64) as usize) as *const u8, t48, 128);
				let t50: R<2> = R(core::array::from_fn(|r| vandq_u32(t49[r], vdupq_n_u32(65535))));
				let t51 = ix_on(live, t19);
				let t52 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t51, 128);
				let t53: R<2> = lo(t52);
				let t54 = x11 + cat_w(t53, Z2);
				let t55 = t54 + splat64(8u64);
				let t56 = t55 + splat64(2u32.wrapping_mul(x12) as u64);
				sta_u16(t56, live, t50);
				let t57 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t58 = ix_on(live, t19);
			let t59 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t58, 128);
			let t60 = ix_on(live, t19);
			let t61 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t60, 128);
			let t62 = splat(24u32);
			let t63 = t61 + t62;
			let t64: R<2> = lo(t63);
			let t65 = x11 + cat_w(t64, Z2);
			sta_u32(t65, live, t59);
			let t66 = ix_on(live, t19);
			let t67 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t66, 128);
			let t68 = ix_on(live, t19);
			let t69 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t68, 128);
			let t70 = splat(28u32);
			let t71 = t69 + t70;
			let t72: R<2> = lo(t71);
			let t73 = x11 + cat_w(t72, Z2);
			sta_u32(t73, live, t67);
			let t74 = ix_on(live, t19);
			let t75 = ld_u32((x10.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t74, 128);
			iaf4556555507fd86(l, lid0, live, x11, t75);
		}
	}
}

/// `phase_ixmarks`.
pub(super) unsafe fn ia436286ec6331534(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(a0);
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	x7 = i2b170609c6dafd00(l, lid0, live, x0, x2, x5);
	let t3 = ied74c4a31b290486(l, lid0, live, x0, x2, x5);
	let t4 = live & t3;
	{
		live = live & !t4;
	}
	if any(&live) {
		let t5 = splat(4u32);
		let t6 = t5 * x4;
		let t7 = x3 + t6;
		let t8 = ix_on(live, t7);
		x8 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = splat(8u32);
		let t10 = t9 * x8;
		let t11 = splat(a2);
		let t12 = t11 + t10;
		let t13 = ix_on(live, t12);
		x9 = ld_u64(a1 as *const u8, t13, 1);
		let t14 = splat(32u32);
		let t15 = x7 + t14;
		let t16 = i1c43e472eaa43ec5(l, lid0, live, x0, t15, 4u32);
		let t17: R<2> = lo(x9);
		let t18 = splat(a3.wrapping_sub(1u32));
		let t19 = t17 & t18;
		let t20 = t5 * t19;
		let t21 = t16 + t20;
		let t22: R<2> = lo(t21);
		let t23 = x0 + cat_w(t22, Z2);
		x10 = lda_u32(t23, live);
		let t24 = shr64(x9, 32u64 as u32);
		let t25: R<2> = lo(t24);
		let t26 = splat(!1u32);
		x11 = t25 & t26;
		x12 = x6;
		let mut t27 = live;
		let mut t28 = Z2;
		loop {
			let t29 = cgt_r(x12, x10);
			let t30 = x12 + t9;
			let t31 = cgt_r(t30, x6);
			let t32 = t29 & t31;
			t27 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t27[r], t28[r]), t32[r])));
			if !any(&t27) { break; }
			let mut t33 = Z2;
			let t34 = x5 * t0;
			let t35 = t34 + x12;
			let t36 = splat(1u32);
			let t37 = t35 - t36;
			let t38 = t5 * t37;
			let t39 = x3 + t38;
			let t40 = ix_on(t27, t39);
			x13 = ld_u32(a1 as *const u8, t40, 1);
			let t41 = t9 * x13;
			let t42 = t11 + t41;
			let t43 = ix_on(t27, t42);
			let t44 = ld_u64(a1 as *const u8, t43, 1);
			let t45 = shr64(t44, 32u64 as u32);
			let t46: R<2> = lo(t45);
			let t47 = splat(!1u32);
			let t48 = t46 & t47;
			let t49 = cne_r(t48, x11);
			let t50 = t27 & t49;
			if any(&t50) {
				t33 = t33 | t50;
			}
			let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t27[r], live[r]), t28[r]), t33[r])));
			if any(&t51) {
				let mut t52x = [0u32; 8];
				let mut t52y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t52x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t52y.as_mut_ptr().add(4 * r), t0[r]); }
				for j in 0..8 { t52x[j] = (t52x[j] as u32).checked_rem(t52y[j] as u32).unwrap_or(0) as u32; }
				let t53: R<2> = R([vld1q_u32(t52x.as_ptr().add(0)), vld1q_u32(t52x.as_ptr().add(4))]);
				let mut t54x = [0u32; 8];
				let mut t54y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t54x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t54y.as_mut_ptr().add(4 * r), t0[r]); }
				for j in 0..8 { t54x[j] = (t54x[j] as u32).checked_rem(t54y[j] as u32).unwrap_or(0) as u32; }
				let t55: R<2> = R([vld1q_u32(t54x.as_ptr().add(0)), vld1q_u32(t54x.as_ptr().add(4))]);
				let t56 = ix_on(t51, x5);
				let t57 = x2.wrapping_add(4usize) as *const u32;
				let mut t58 = Z2;
				let t59 = words2(t56);
				t58 = ldj_u32(|j| t57.add(t59[j] as usize) as *const u8);
				let t60: R<2>;
				let t61 = bits(&t51);
				if t61.count_ones() <= 2 {
					let t62 = words4(x0);
					let t63 = words2(t53);
					let t64 = words2(t55);
					let t65 = words2(x5);
					let t66 = words2(t58);
					let mut t67 = [0u32; 8];
					let mut t68 = t61;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69: *const u8 = (x2.wrapping_add(24usize) as *const u8).wrapping_add((t65[j] as usize).wrapping_mul(32));
						let t70 = splat64((((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8) as usize as u64);
						let t71 = splat(a4);
						let t72 = splat(t63[j]);
						let t73 = splat(t64[j]);
						let t74 = splat64(t69 as usize as u64);
						let t75 = splat(t66[j]);
						let t76 = i8a8d797b27a6d8b4(l, lid0, splat(u32::MAX), t70, t71, t72, t73, t74, t75);
						t67[j] = vgetq_lane_u32::<0>(t76[0]);
					}
					t60 = regs2(t67);
				} else {
					let t77 = splat(a4);
					let t78: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
					let t79: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
					let t80 = cat_w(t78, t79);
					let t81 = splat64(x2.wrapping_add(24usize) as usize as u64) + t80;
					let t82 = cat_w(lo(t81), hi(t81));
					t60 = i8a8d797b27a6d8b4(l, lid0, t51, x0, t77, t53, t55, t82, t58);
				}
				let t83 = t51 & t60;
				{
					let t84 = splat(48u32);
					let t85 = x7 + t84;
					let t86: R<2>;
					let t87 = bits(&t83);
					if t87.count_ones() <= 2 {
						let t88 = words4(x0);
						let t89 = words2(t85);
						let mut t90 = [0u32; 8];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = splat64((((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8) as usize as u64);
							let t93 = splat(t89[j]);
							let t94 = i1c43e472eaa43ec5(l, lid0, splat(u32::MAX), t92, t93, 4u32);
							t90[j] = vgetq_lane_u32::<0>(t94[0]);
						}
						t86 = regs2(t90);
					} else {
						t86 = i1c43e472eaa43ec5(l, lid0, t83, x0, t85, 4u32);
					}
					let t95 = t5 * x6;
					let t96 = t86 + t95;
					let t97: R<2> = lo(t96);
					let t98 = x0 + cat_w(t97, Z2);
					let t99 = lda_u32(t98, t83);
					let t100 = t99 | t36;
					sta_u32(t98, t83, t100);
				}
				t28 = t28 | t51;
			}
			let t101: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t27[r], live[r]), t28[r])));
			let t102 = x12;
			x12 = x12 + t101;
		}
	}
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn ia49a949f22bb0a3f(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i1b554501d0d294f8(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn ia4bb37e588b9217d(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = x0 + t0;
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(400u32);
	res = t4 + t3;
	return res;
}

/// `src_place`.
pub(super) unsafe fn ia5f340fda4d3e629(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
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
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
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
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37 = ifc5bb650e8ecd0bf(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `delta_stopped`.
#[inline]
pub(super) unsafe fn ia64281cdbdba3f28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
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

/// `kill_rank`.
pub(super) unsafe fn ia6be097d752ed5af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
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
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13: R<2>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = words2(x6);
				let t16 = words2(x2);
				let mut t17 = [0u32; 8];
				let mut t18 = t14;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = splat(t15[j]);
					let t20 = splat(t16[j]);
					let t21 = i7cd053637021cafb(l, lid0, splat(u32::MAX), x0, t19, t20);
					t17[j] = vgetq_lane_u32::<0>(t21[0]);
				}
				t13 = regs2(t17);
			} else {
				t13 = i7cd053637021cafb(l, lid0, t11, x0, x6, x2);
			}
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t22 = Z2;
		let t23 = t8 & t12;
		let t24 = t8 & !t12;
		{
			let t25 = splat(1u32);
			t22 = bsl_r(t23, t25, t22);
		}
		{
			let t26 = Z2;
			t22 = bsl_r(t24, t26, t22);
		}
		let t27 = x5 + t22;
		x5 = bsl_r(t8, t27, x5);
		let t28 = t8 & live;
		let t29 = splat(1u32);
		let t30 = x6 + t29;
		let t31 = x6;
		x6 = t30;
	}
	res = x5;
	return res;
}

/// `merge_open_items_inner`.
pub(super) unsafe fn ia6f561919ce4574c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					t6 = i4c4ae921d2e5a9dc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `phase_dscan`.
pub(super) unsafe fn ia83b9cd9bce2899a(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = i64061235876550ca(l, lid0, splat(u32::MAX), x0b, x0i);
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
		let mut t10 = Z4;
		let t11 = !t9;
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 40);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t18 = t16 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t14 + cat_w(t19, Z2);
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = i24f7515e5b43807d(l, lid0, x9, x2, x3, arg8_x4);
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
			let t31: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t32 = t30 + t31;
			let t33: R<2> = lo(t32);
			let t34 = t28 + cat_w(t33, Z2);
			sta_u64(t34, t24, t25);
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t35 = iota(x2);
		let t36 = Z2;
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
			let t47: R<2> = lo(t46);
			let t48 = t41 + cat_w(t47, Z2);
			sta_u64(t48, live, x6);
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = t51 + splat64(40u64);
			sta_u64(t52, live, x6);
		}
	}
}

/// `layer_get`.
pub(super) unsafe fn ia8d4ec6981617ebc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	icb5db07f631dced2(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = id900d869d939fd04(l, lid0, live, t4, x1, x2);
	return res;
}

