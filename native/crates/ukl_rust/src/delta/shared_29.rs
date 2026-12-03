//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `layer_of`.
pub(super) unsafe fn i93a7bb696c1d1335(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i57367a3951b6f8ca(l, lid0, live, x0b, x0i, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i8b6cf1ce5d4713d4(l, lid0, live, x0b, x0i);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words2(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = i6f108149736d4ed5(l, lid0, t5, x2);
		}
		let t17 = words2(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<2>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = words2(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ied72f917e0f65c5c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i4bf1106908bfb73b(l, lid0, t5, x0b, x0i, t19);
		}
		let t26 = words2(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = ix_on(t5, t2);
		let t28 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t27, 80);
		let t29: R<2>;
		let t30 = bits(&t5);
		if t30.count_ones() <= 2 {
			let t31 = words4(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			t29 = ibac6f3f262721009(l, lid0, t5, x2);
		}
		let t35 = t28 + t29;
		let t36 = words2(t2);
		stj_u32(t5, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		let t37 = x2 + splat64(344u64);
		let t38: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
		let t40 = words2(t2);
		stj_u32(t5, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t40[j] as usize * 80));
		let t41 = x2 + splat64(348u64);
		let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
		let t44 = words2(t2);
		stj_u32(t5, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t44[j] as usize * 80));
		let t45 = x2 + splat64(344u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t47 = t45 + splat64(48u64);
		let t48: [usize; 8] = core::array::from_fn(|j| t46[j].wrapping_add(48u64 as u64 as usize));
		let t49 = words2(t2);
		stj_u64(t5, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t49[j] as usize * 80));
		let t50 = splat64(0u64);
		let t51 = words2(t2);
		stj_u64(t5, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t51[j] as usize * 80));
		let t52 = Z2;
		let t53 = words2(t2);
		stj_u32(t5, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t53[j] as usize * 80));
		let t54 = words2(t5);
		for j in 0..8 { if t54[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t5;
	}
	if any(&live) {
		let t55 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t56 = words2(t2);
		stj_u8(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t56[j] as usize * 80));
		let t57 = x2 + splat64(336u64);
		let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = words2(t2);
		stj_u64(live, t60, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t61[j] as usize * 80));
		let t62 = x2 + splat64(344u64);
		let t63: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t64 = ldj_u64(|j| (t63[j] as *const u8) as *const u8);
		let t65 = x2 + t64;
		let t66 = words2(t2);
		stj_u64(live, t65, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t66[j] as usize * 80));
		let t67 = x2 + splat64(352u64);
		let t68: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
		let t70 = x2 + t69;
		let t71 = words2(t2);
		stj_u64(live, t70, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 80));
		let t72 = ix_on(live, t2);
		let t73 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t72, 80);
		let t74: R<2>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let t76 = words4(t73);
			let mut t77 = [0u32; 8];
			let mut t78 = t75;
			while t78 != 0 {
				let j = t78.trailing_zeros() as usize;
				t78 &= t78 - 1;
				let t79 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8);
				t77[j] = t79;
			}
			t74 = regs2(t77);
		} else {
			t74 = ied1a1717c6a5b3c8(l, lid0, live, t73);
		}
		let t80 = words2(t2);
		stj_u32(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t80[j] as usize * 80));
		let t81 = x2 + splat64(444u64);
		let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
		let t84 = words2(t2);
		stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t84[j] as usize * 80));
		let t85 = ix_on(live, t2);
		let t86 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t85, 80);
		let t87 = Z2;
		let t88 = cne_r(t86, t87);
		let t89 = x2 + splat64(392u64);
		let t90: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t91 = ldj_u64(|j| (t90[j] as *const u8) as *const u8);
		let t92 = ne64(t91, splat64(0u64));
		let t93 = t88 & t92;
		let mut t94 = Z4;
		let t95 = live & t93;
		let t96 = live & !t93;
		{
			let t97 = x2 + splat64(392u64);
			let t98: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = x2 + t99;
			t94 = bsl_w(t95, t100, t94);
		}
		{
			let t101 = splat64(0u64);
			t94 = bsl_w(t96, t101, t94);
		}
		let t102 = words2(t2);
		stj_u64(live, t94, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t102[j] as usize * 80));
		let t103: R<2>;
		let t104 = bits(&live);
		if t104.count_ones() <= 2 {
			let t105 = words4(x2);
			let mut t106 = [0u32; 8];
			let mut t107 = t104;
			while t107 != 0 {
				let j = t107.trailing_zeros() as usize;
				t107 &= t107 - 1;
				let t108 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
				t106[j] = t108;
			}
			t103 = regs2(t106);
		} else {
			t103 = i80d312a2d43f62e0(l, lid0, live, x2);
		}
		let t109 = words2(t2);
		stj_u32(live, t103, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t109[j] as usize * 80));
		let t110 = ix_on(live, t2);
		let t111 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t110, 80);
		let t112 = t111 + splat64(4u64);
		let t113 = lda_u32(t112, live);
		let t114 = splat(64u32);
		let t115 = t113 & t114;
		let t116 = cne_r(t115, t87);
		let mut t117 = Z2;
		let t118 = live & t116;
		let t119 = live & !t116;
		if any(&t118) {
			let t120 = ix_on(t118, t2);
			let t121 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t120, 80);
			let t122 = t121 + splat64(208u64);
			let t123 = lda_u32(t122, t118);
			t117 = bsl_r(t118, t123, t117);
		}
		{
			let t124 = splat(4294967295u32);
			t117 = bsl_r(t119, t124, t117);
		}
		let t125 = words2(t2);
		stj_u32(live, t117, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t125[j] as usize * 80));
		let t126 = x2 + splat64(432u64);
		let t127: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t128 = ldj_u32(|j| (t127[j] as *const u8) as *const u8);
		let t129 = words2(t2);
		stj_u32(live, t128, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t129[j] as usize * 80));
		let t130 = x2 + splat64(436u64);
		let t131: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t132 = ldj_u32(|j| (t131[j] as *const u8) as *const u8);
		let t133 = words2(t2);
		stj_u32(live, t132, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t133[j] as usize * 80));
		let t134 = x2 + splat64(432u64);
		let t135: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t136 = t134 + splat64(48u64);
		let t137: [usize; 8] = core::array::from_fn(|j| t135[j].wrapping_add(48u64 as u64 as usize));
		let t138 = words2(t2);
		stj_u64(live, t136, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t138[j] as usize * 80));
		let t139 = words2(live);
		for j in 0..8 { if t139[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `text_next`.
pub(super) unsafe fn i93b7d895a04bff69(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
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
						let t91 = iea36a17cccf159c5(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `state_get`.
#[inline]
pub(super) unsafe fn i93cdd27fd2fd2c9e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i581fb6f61a9a21ce(l, lid0, live, x0, x1, x2);
	let t1 = i35433d4f0890e285(l, lid0, live, x0, t0);
	res = ib124984319f09d93(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `k0_pass_header_inner`.
pub(super) unsafe fn i9414523d20dd84c8(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t14 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t21 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t22 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t25 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t26 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t47.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t48 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t48.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t49 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t49.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t50 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t50.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t51 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t51.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t52 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t52.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t53 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t53.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t54 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t54.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t55 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t55.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t56 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t56.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t57 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t57.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t58 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t58.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t59 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t59.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t60 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t60.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t61 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t61.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t62 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t62.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t63 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t63.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t64 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t64.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t65 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t65.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t66 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t66.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t67 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t67.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t68 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t68.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t69 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t69.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t70 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t70.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t71 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t71.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t72 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t72.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t73 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t73.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t74 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t74.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t75 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t75.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t76 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t76.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t77 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t77.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t78 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t79 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t78, (t79.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t80 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t80.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t81 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t81.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t82 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t82.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t83 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t83.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t84 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t84.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t85 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t85.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t86 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t86.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t87 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t87.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t88 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t88.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t89 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t89.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t90 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t90.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t91 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t91.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t92 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t92.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t93 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t93.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t94 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t94.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t95 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t95.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t96 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t96.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t97 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t97.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t98 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t98.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t99 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t99.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t100 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t100.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t101 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t101.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t102 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t102.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t103 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t103.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t104 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t104.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t105 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t105.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t106 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t106.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t107 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t107.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t108 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t108.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t109 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t109.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t110 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t110.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t111 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t111.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t112 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t113 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t112, (t113.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t114 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t114.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t115 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t115.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t116 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t116.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t117 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t117.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t118 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t118.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t119 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t119.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t120 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t120.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t121 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t121.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t122 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t122.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t123 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t123.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t124 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t124.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t125 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t125.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t126 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t126.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t127 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t127.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t128 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t128.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t129 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t129.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t130 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t130.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t131 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t131.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t132 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t132.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t133 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t133.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t134 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t134.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t135 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t135.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t136 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t136.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t137 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t137.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t138 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t138.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t139 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t139.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t140 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t140.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t141 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t141.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t142 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t142.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t143 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t143.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t144 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t144.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t145 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t145.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t146 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t147 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t146, (t147.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t148 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t148.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t149 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t149.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t150 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t150.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t151 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t151.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t152 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t152.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t153 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t153.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t154 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t154.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t155 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t155.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t156 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t156.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t157 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t157.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t158 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t158.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t159 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t159.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t160 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t160.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t161 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t161.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t162 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t162.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t163 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t163.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t164 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t164.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t165 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t165.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t166 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t166.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t167 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t167.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t168 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t168.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t169 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t169.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t170 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t170.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t171 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t171.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t172 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t172.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t173 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t173.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t174 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t174.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t175 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t175.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t176 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t176.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t177 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t177.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t178 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t178.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t179 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t179.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t180 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t181 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t180, (t181.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t182 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t183 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t184 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t184.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t185 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t185.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t186 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t186.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t187 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t187.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t188 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t188.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t189 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t189.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t190 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t190.wrapping_add(376usize) as *mut u32).write_unaligned(65536u32);
			let t191 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t191.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t192 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t192.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t193 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t193.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t194 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t194.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t195 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t195.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t196 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t196.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t197 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t197.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t198 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t198.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t199 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t199.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t200 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t200.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t201 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t201.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t202 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t202.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t203 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t203.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t204 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t204.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t205 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t205.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t206 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t206.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t207 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t207.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t208 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t208.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t209 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t209.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t210 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t210.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t211 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t211.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t212 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t212.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t213 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t213.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t214 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t215 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t214, (t215.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t216 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t216.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t217 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t217.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t218 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t218.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t219 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t219.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t220 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t220.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t221 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t221.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t222 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t222.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t223 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t223.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t224 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t224.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t225 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t225.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t226 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t226.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t227 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t227.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t228 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t228.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t229 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t229.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t230 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t230.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t231 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t231.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t232 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t232.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t233 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t233.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t234 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t234.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t235 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t235.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t236 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t236.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t237 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t237.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t238 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t238.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t239 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t239.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t240 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t240.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t241 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t241.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t242 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t242.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t243 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t243.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t244 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t244.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t245 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t245.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t246 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t246.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t247 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t247.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t248 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t249 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t248, (t249.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t250 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t250.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t251 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t251.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t252 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t252.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t253 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t253.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t254 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t254.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t255 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t255.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t256 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t256.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t257 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t257.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t258 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t258.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t259 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t259.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t260 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t260.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t261 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t261.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t262 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t262.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t263 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t263.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t264 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t264.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t265 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t265.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t266 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t266.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t267 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t267.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t268 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t268.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t269 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t269.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t270 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t270.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t271 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t271.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t272 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t272.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t273 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t273.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t274 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t274.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t275 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t275.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t276 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t276.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t277 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t277.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t278 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t278.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t279 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t279.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t280 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t280.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t281 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t281.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t282 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t283 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t282, (t283.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `consolidate_rowsout_inner`.
pub(super) unsafe fn i941ab50f9f52fd29(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = clt_r(t1, t21);
		let t23 = live & t22;
		if any(&t23) {
			i89840fdd17db4c9b(l, lid0, t23, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
			i6a60246e55c6eeca(l, lid0, t23, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
		}
		let t24 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t25, 216);
		let t27 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t28 = ix_on(live, t14);
		let t29 = ld_u32((t27.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t28, 216);
		let t30 = t26 + t29;
		let t31 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t32 = t30 * t31;
		let t33 = clt_r(t1, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = i3bbe83a530e7703e(l, lid0, t34, t12.as_ptr() as *const u8, 0u32, x35);
			i22fa190bc174f6f8(l, lid0, t34, x35, t20.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x32);
		}
		let t36 = ix_on(live, t14);
		let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t36, 208);
		let t38 = ie97465fd132fcc5e(l, lid0, live, t37);
		let t39 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40 = i33aa8659a4d99d71(l, lid0, live, t39);
		let t41 = t38 * t40;
		let t42 = clt_r(t1, t41);
		let t43 = live & t42;
		if any(&t43) {
			let t44 = i3bbe83a530e7703e(l, lid0, t43, t12.as_ptr() as *const u8, 0u32, x35);
			let t45 = bits(&t43);
			if t45.count_ones() <= 2 {
				let mut t46 = t45;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208));
					let t48: *const u8 = ((t44.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(472));
					ib56377f40ef8da28(l, lid0, t47, x35, t48, x32.wrapping_add(j as u32));
				}
			} else {
				i9eb4a1a37772c738(l, lid0, t43, t12.as_ptr() as *const u8, 0u32, x35, t44.as_ptr() as *const u8, 0u32, x32);
			}
		}
	}
}

/// `ic_get`.
pub(super) unsafe fn i9429ea1a8ac414d9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z2; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = live & t5;
	{
		res = bsl_w(t6, x5, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = splat(1u32);
		let t8 = ceq_r(x2, t7);
		let t9 = live & t8;
		if any(&t9) {
			let t10: R<4>;
			let t11 = bits(&t9);
			if t11.count_ones() <= 2 {
				let t12 = words4(x0);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
					let t16: u64 = t15 as usize as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t10 = regs4(t13);
			} else {
				t10 = i6a77f5b9a2577c76(l, lid0, t9, x0);
			}
			let t17: R<2> = lo(x1);
			let t18: R<2> = lo(x3);
			let t19 = cat_w(t17, Z2) * cat_w(t18, Z2);
			let t20: R<4>;
			let t21 = bits(&t9);
			if t21.count_ones() <= 2 {
				let t22 = words2(x3);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = regs4(t23);
			} else {
				t20 = i8f3062660cf2841b(l, lid0, t9, x3);
			}
			let t27: R<4>;
			let t28 = bits(&t9);
			if t28.count_ones() <= 2 {
				let t29 = words4(t10);
				let t30 = words4(t19);
				let t31 = words4(t20);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, (t30[8 + j] as u64) << 32 | t30[j] as u64, (t31[8 + j] as u64) << 32 | t31[j] as u64);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t27 = regs4(t32);
			} else {
				t27 = if686c342a652ee2a(l, lid0, t9, t10, t19, t20);
			}
			let t36 = x5 + t27;
			res = bsl_w(t9, t36, res);
			live = live & !t9;
		}
		if any(&live) {
			let t37 = splat(2u32);
			let t38 = ceq_r(x2, t37);
			let t39 = live & t38;
			if any(&t39) {
				x6 = t4;
				let t40 = x0 + splat64(16u64);
				x7 = lda_u32(t40, t39);
				let mut t41 = t39;
				loop {
					let t42 = x7 - x6;
					let t43 = cgt_r(t42, t7);
					t41 = t41 & t43;
					if !any(&t41) { break; }
					let t44 = x6 + x7;
					x8 = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1))));
					let t45: R<2>;
					let t46 = bits(&t41);
					if t46.count_ones() <= 2 {
						let t47 = words4(x0);
						let t48 = words2(x8);
						let mut t49 = [0u32; 8];
						let mut t50 = t46;
						while t50 != 0 {
							let j = t50.trailing_zeros() as usize;
							t50 &= t50 - 1;
							let t51 = ia8b423c11546ccb5(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
							t49[j] = t51;
						}
						t45 = regs2(t49);
					} else {
						t45 = id3dcf45f96c227e1(l, lid0, t41, x0, x8);
					}
					let t52 = cle_r(t45, x1);
					let t53 = t41 & t52;
					{
						x6 = bsl_r(t53, x8, x6);
					}
					let t54 = t41 & !t52;
					{
						x7 = bsl_r(t54, x8, x7);
					}
				}
				let t55: R<4>;
				let t56 = bits(&t39);
				if t56.count_ones() <= 2 {
					let t57 = words4(x0);
					let mut t58 = [0u32; 16];
					let mut t59 = t56;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8);
						let t61: u64 = t60 as usize as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t55 = regs4(t58);
				} else {
					t55 = i6a77f5b9a2577c76(l, lid0, t39, x0);
				}
				let t62: R<2> = lo(x6);
				let t63: R<2> = lo(x3);
				let t64 = cat_w(t62, Z2) * cat_w(t63, Z2);
				let t65: R<4>;
				let t66 = bits(&t39);
				if t66.count_ones() <= 2 {
					let t67 = words2(x3);
					let mut t68 = [0u32; 16];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t67[j]);
						let t71: u64 = t70;
						t68[j] = t71 as u32;
						t68[8 + j] = (t71 >> 32) as u32;
					}
					t65 = regs4(t68);
				} else {
					t65 = i8f3062660cf2841b(l, lid0, t39, x3);
				}
				let t72: R<4>;
				let t73 = bits(&t39);
				if t73.count_ones() <= 2 {
					let t74 = words4(t55);
					let t75 = words4(t64);
					let t76 = words4(t65);
					let mut t77 = [0u32; 16];
					let mut t78 = t73;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, (t75[8 + j] as u64) << 32 | t75[j] as u64, (t76[8 + j] as u64) << 32 | t76[j] as u64);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t72 = regs4(t77);
				} else {
					t72 = if686c342a652ee2a(l, lid0, t39, t55, t64, t65);
				}
				let t81 = x5 + t72;
				res = bsl_w(t39, t81, res);
				live = live & !t39;
			}
			if any(&live) {
				let t82 = splat(3u32);
				let t83 = ceq_r(x2, t82);
				let t84 = live & t83;
				if any(&t84) {
					let t85 = ceq_r(x3, t4);
					let mut t86 = Z4;
					let t87 = t84 & t85;
					let t88 = t84 & !t85;
					{
						let t89 = splat64(0u64);
						t86 = bsl_w(t87, t89, t86);
					}
					if any(&t88) {
						let t90: R<4>;
						let t91 = bits(&t88);
						if t91.count_ones() <= 2 {
							let t92 = words4(x0);
							let mut t93 = [0u32; 16];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8);
								let t96: u64 = t95 as usize as u64;
								t93[j] = t96 as u32;
								t93[8 + j] = (t96 >> 32) as u32;
							}
							t90 = regs4(t93);
						} else {
							t90 = i6a77f5b9a2577c76(l, lid0, t88, x0);
						}
						let t97: R<2> = lo(x1);
						let t98: R<2> = lo(x3);
						let t99 = cat_w(t97, Z2) * cat_w(t98, Z2);
						let t100: R<4>;
						let t101 = bits(&t88);
						if t101.count_ones() <= 2 {
							let t102 = words2(x3);
							let mut t103 = [0u32; 16];
							let mut t104 = t101;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t102[j]);
								let t106: u64 = t105;
								t103[j] = t106 as u32;
								t103[8 + j] = (t106 >> 32) as u32;
							}
							t100 = regs4(t103);
						} else {
							t100 = i8f3062660cf2841b(l, lid0, t88, x3);
						}
						let t107: R<4>;
						let t108 = bits(&t88);
						if t108.count_ones() <= 2 {
							let t109 = words4(t90);
							let t110 = words4(t99);
							let t111 = words4(t100);
							let mut t112 = [0u32; 16];
							let mut t113 = t108;
							while t113 != 0 {
								let j = t113.trailing_zeros() as usize;
								t113 &= t113 - 1;
								let t114 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, (t110[8 + j] as u64) << 32 | t110[j] as u64, (t111[8 + j] as u64) << 32 | t111[j] as u64);
								let t115: u64 = t114;
								t112[j] = t115 as u32;
								t112[8 + j] = (t115 >> 32) as u32;
							}
							t107 = regs4(t112);
						} else {
							t107 = if686c342a652ee2a(l, lid0, t88, t90, t99, t100);
						}
						t86 = bsl_w(t88, t107, t86);
					}
					x9 = t86;
					let t116 = x0 + splat64(32u64);
					let t117 = lda_u64(t116, t84);
					let t118: R<4>;
					let t119 = bits(&t84);
					if t119.count_ones() <= 2 {
						let t120 = words2(x1);
						let t121 = words4(t117);
						let mut t122 = [0u32; 16];
						let mut t123 = t119;
						while t123 != 0 {
							let j = t123.trailing_zeros() as usize;
							t123 &= t123 - 1;
							let t124 = i65def697ce86e620(l, lid0, splat(u32::MAX), t120[j], ((t121[8 + j] as u64) << 32 | t121[j] as u64) as i64);
							let t125: u64 = t124 as u64;
							t122[j] = t125 as u32;
							t122[8 + j] = (t125 >> 32) as u32;
						}
						t118 = regs4(t122);
					} else {
						t118 = i3a0e1f38775a9b72(l, lid0, t84, x1, t117);
					}
					let t126 = x5 + t118;
					let t127 = x0 + splat64(40u64);
					let t128 = lda_u64(t127, t84);
					let t129 = t126 + t128;
					let t130 = t129 + x9;
					res = bsl_w(t84, t130, res);
					live = live & !t84;
				}
				if any(&live) {
					let t131 = splat(4u32);
					let t132 = ceq_r(x2, t131);
					let t133 = live & t132;
					if any(&t133) {
						let t134: R<4>;
						let t135 = bits(&t133);
						if t135.count_ones() <= 2 {
							let t136 = words4(x0);
							let mut t137 = [0u32; 16];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = i29b115a976c7bf8e(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8);
								let t140: u64 = t139 as usize as u64;
								t137[j] = t140 as u32;
								t137[8 + j] = (t140 >> 32) as u32;
							}
							t134 = regs4(t137);
						} else {
							t134 = i33587c85458ef7c7(l, lid0, t133, x0);
						}
						x10 = t134;
						let t141 = addrs_w(x10, t133);
						x11 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
						let t142 = x0 + splat64(16u64);
						let t143 = lda_u32(t142, t133);
						let t144: R<4>;
						let t145 = bits(&t133);
						if t145.count_ones() <= 2 {
							let t146 = words2(t143);
							let t147 = words2(x3);
							let mut t148 = [0u32; 16];
							let mut t149 = t145;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = ic5274842bcb4f6c2(l, lid0, splat(u32::MAX), (t146[j] as usize).wrapping_mul(1) as u64, t147[j]);
								let t151: u64 = t150;
								t148[j] = t151 as u32;
								t148[8 + j] = (t151 >> 32) as u32;
							}
							t144 = regs4(t148);
						} else {
							let t152 = cat_w(lo(t143), Z2);
							t144 = i7a07396f215cbf07(l, lid0, t133, t152, x3);
						}
						x12 = t144 * splat64(64u64);
						let t153: R<2> = lo(x11);
						let t154: R<2> = lo(x3);
						let t155 = cat_w(t153, Z2) * cat_w(t154, Z2);
						let t156: R<4>;
						let t157 = bits(&t133);
						if t157.count_ones() <= 2 {
							let t158 = words2(x3);
							let mut t159 = [0u32; 16];
							let mut t160 = t157;
							while t160 != 0 {
								let j = t160.trailing_zeros() as usize;
								t160 &= t160 - 1;
								let t161 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t158[j]);
								let t162: u64 = t161;
								t159[j] = t162 as u32;
								t159[8 + j] = (t162 >> 32) as u32;
							}
							t156 = regs4(t159);
						} else {
							t156 = i8f3062660cf2841b(l, lid0, t133, x3);
						}
						let t163: R<4>;
						let t164 = bits(&t133);
						if t164.count_ones() <= 2 {
							let t165 = words4(x10);
							let t166 = words4(t155);
							let t167 = words4(t156);
							let mut t168 = [0u32; 16];
							let mut t169 = t164;
							while t169 != 0 {
								let j = t169.trailing_zeros() as usize;
								t169 &= t169 - 1;
								let t170 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t165[8 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, (t166[8 + j] as u64) << 32 | t166[j] as u64, (t167[8 + j] as u64) << 32 | t167[j] as u64);
								let t171: u64 = t170;
								t168[j] = t171 as u32;
								t168[8 + j] = (t171 >> 32) as u32;
							}
							t163 = regs4(t168);
						} else {
							t163 = if686c342a652ee2a(l, lid0, t133, x10, t155, t156);
						}
						x13 = t163;
						let t172: R<2> = lo(x11);
						let t173: R<2> = lo(x4);
						let t174 = cat_w(t172, Z2) * cat_w(t173, Z2);
						let t175 = x12 + t174;
						let t176: R<4>;
						let t177 = bits(&t133);
						if t177.count_ones() <= 2 {
							let t178 = words2(x4);
							let mut t179 = [0u32; 16];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t178[j]);
								let t182: u64 = t181;
								t179[j] = t182 as u32;
								t179[8 + j] = (t182 >> 32) as u32;
							}
							t176 = regs4(t179);
						} else {
							t176 = i8f3062660cf2841b(l, lid0, t133, x4);
						}
						let t183: R<4>;
						let t184 = bits(&t133);
						if t184.count_ones() <= 2 {
							let t185 = words4(x10);
							let t186 = words4(t175);
							let t187 = words4(t176);
							let mut t188 = [0u32; 16];
							let mut t189 = t184;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t185[8 + j] as u64) << 32 | t185[j] as u64) as usize as *const u8, (t186[8 + j] as u64) << 32 | t186[j] as u64, (t187[8 + j] as u64) << 32 | t187[j] as u64);
								let t191: u64 = t190;
								t188[j] = t191 as u32;
								t188[8 + j] = (t191 >> 32) as u32;
							}
							t183 = regs4(t188);
						} else {
							t183 = if686c342a652ee2a(l, lid0, t133, x10, t175, t176);
						}
						x14 = t183;
						let t192 = splat(127u32);
						x15 = lo(x14) & t192;
						let t193: R<4>;
						let t194 = bits(&t133);
						if t194.count_ones() <= 2 {
							let t195 = words4(x0);
							let mut t196 = [0u32; 16];
							let mut t197 = t194;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8);
								let t199: u64 = t198 as usize as u64;
								t196[j] = t199 as u32;
								t196[8 + j] = (t199 >> 32) as u32;
							}
							t193 = regs4(t196);
						} else {
							t193 = i6a77f5b9a2577c76(l, lid0, t133, x0);
						}
						let t200 = shr64(x14, 7u64 as u32);
						let t201 = x1 & t192;
						let t202: R<2> = lo(t201);
						let t203: R<2> = lo(x15);
						let t204 = cat_w(t202, Z2) * cat_w(t203, Z2);
						let t205 = t200 + t204;
						let t206: R<4>;
						let t207 = bits(&t133);
						if t207.count_ones() <= 2 {
							let t208 = words2(x15);
							let mut t209 = [0u32; 16];
							let mut t210 = t207;
							while t210 != 0 {
								let j = t210.trailing_zeros() as usize;
								t210 &= t210 - 1;
								let t211 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t208[j]);
								let t212: u64 = t211;
								t209[j] = t212 as u32;
								t209[8 + j] = (t212 >> 32) as u32;
							}
							t206 = regs4(t209);
						} else {
							t206 = i8f3062660cf2841b(l, lid0, t133, x15);
						}
						let t213: R<4>;
						let t214 = bits(&t133);
						if t214.count_ones() <= 2 {
							let t215 = words4(t193);
							let t216 = words4(t205);
							let t217 = words4(t206);
							let mut t218 = [0u32; 16];
							let mut t219 = t214;
							while t219 != 0 {
								let j = t219.trailing_zeros() as usize;
								t219 &= t219 - 1;
								let t220 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t215[8 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8, (t216[8 + j] as u64) << 32 | t216[j] as u64, (t217[8 + j] as u64) << 32 | t217[j] as u64);
								let t221: u64 = t220;
								t218[j] = t221 as u32;
								t218[8 + j] = (t221 >> 32) as u32;
							}
							t213 = regs4(t218);
						} else {
							t213 = if686c342a652ee2a(l, lid0, t133, t193, t205, t206);
						}
						x16 = t213;
						let t222 = x5 + x13;
						let t223 = t222 + x16;
						res = bsl_w(t133, t223, res);
						live = live & !t133;
					}
					if any(&live) {
						let t224: R<4>;
						let t225 = bits(&live);
						if t225.count_ones() <= 2 {
							let t226 = words4(x0);
							let mut t227 = [0u32; 16];
							let mut t228 = t225;
							while t228 != 0 {
								let j = t228.trailing_zeros() as usize;
								t228 &= t228 - 1;
								let t229 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t226[8 + j] as u64) << 32 | t226[j] as u64) as usize as *const u8);
								let t230: u64 = t229 as usize as u64;
								t227[j] = t230 as u32;
								t227[8 + j] = (t230 >> 32) as u32;
							}
							t224 = regs4(t227);
						} else {
							t224 = i6a77f5b9a2577c76(l, lid0, live, x0);
						}
						let t231: R<2> = lo(x1);
						let t232: R<2> = lo(x4);
						let t233 = cat_w(t231, Z2) * cat_w(t232, Z2);
						let t234: R<4>;
						let t235 = bits(&live);
						if t235.count_ones() <= 2 {
							let t236 = words2(x4);
							let mut t237 = [0u32; 16];
							let mut t238 = t235;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t236[j]);
								let t240: u64 = t239;
								t237[j] = t240 as u32;
								t237[8 + j] = (t240 >> 32) as u32;
							}
							t234 = regs4(t237);
						} else {
							t234 = i8f3062660cf2841b(l, lid0, live, x4);
						}
						let t241: R<4>;
						let t242 = bits(&live);
						if t242.count_ones() <= 2 {
							let t243 = words4(t224);
							let t244 = words4(t233);
							let t245 = words4(t234);
							let mut t246 = [0u32; 16];
							let mut t247 = t242;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t243[8 + j] as u64) << 32 | t243[j] as u64) as usize as *const u8, (t244[8 + j] as u64) << 32 | t244[j] as u64, (t245[8 + j] as u64) << 32 | t245[j] as u64);
								let t249: u64 = t248;
								t246[j] = t249 as u32;
								t246[8 + j] = (t249 >> 32) as u32;
							}
							t241 = regs4(t246);
						} else {
							t241 = if686c342a652ee2a(l, lid0, live, t224, t233, t234);
						}
						x17 = t241;
						let t250: R<4>;
						let t251 = bits(&live);
						if t251.count_ones() <= 2 {
							let t252 = words4(x0);
							let mut t253 = [0u32; 16];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = i29b115a976c7bf8e(l, lid0, splat(u32::MAX), ((t252[8 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[8 + j] = (t256 >> 32) as u32;
							}
							t250 = regs4(t253);
						} else {
							t250 = i33587c85458ef7c7(l, lid0, live, x0);
						}
						let t257: R<2> = lo(x3);
						let t258 = x17 * cat_w(t257, Z2);
						let t259: R<4>;
						let t260 = bits(&live);
						if t260.count_ones() <= 2 {
							let t261 = words2(x3);
							let mut t262 = [0u32; 16];
							let mut t263 = t260;
							while t263 != 0 {
								let j = t263.trailing_zeros() as usize;
								t263 &= t263 - 1;
								let t264 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t261[j]);
								let t265: u64 = t264;
								t262[j] = t265 as u32;
								t262[8 + j] = (t265 >> 32) as u32;
							}
							t259 = regs4(t262);
						} else {
							t259 = i8f3062660cf2841b(l, lid0, live, x3);
						}
						let t266: R<4>;
						let t267 = bits(&live);
						if t267.count_ones() <= 2 {
							let t268 = words4(t250);
							let t269 = words4(t258);
							let t270 = words4(t259);
							let mut t271 = [0u32; 16];
							let mut t272 = t267;
							while t272 != 0 {
								let j = t272.trailing_zeros() as usize;
								t272 &= t272 - 1;
								let t273 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, (t269[8 + j] as u64) << 32 | t269[j] as u64, (t270[8 + j] as u64) << 32 | t270[j] as u64);
								let t274: u64 = t273;
								t271[j] = t274 as u32;
								t271[8 + j] = (t274 >> 32) as u32;
							}
							t266 = regs4(t271);
						} else {
							t266 = if686c342a652ee2a(l, lid0, live, t250, t258, t259);
						}
						let t275 = x5 + t266;
						res = bsl_w(live, t275, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `wave_semi_count_items_inner`.
pub(super) unsafe fn i94b7d82d90ef1750(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = i9c9f54a32eea7518(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9c9f54a32eea7518(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `cache_col`.
#[inline]
pub(super) unsafe fn i94d9672ba2518313(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `k0_pass_scan_items_inner`.
pub(super) unsafe fn i95013e8dd2293e3b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = i5136a0d67183a2f0(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i5136a0d67183a2f0(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `refuse`.
#[inline]
pub(super) unsafe fn i9505901154238eaf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(a0.wrapping_add(8usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1))));
}

/// `cache_sizes`.
pub(super) unsafe fn i9555d3234c65c3ee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res = Z2;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i4aeee474343c4bce(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

