//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `scan_item`.
pub(super) unsafe fn i230d9bc7301be5d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, mut x4: R<2>) -> [[u8; 32]; 8] {
	let mut x12 = [[0u8; 56]; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x5_26: u16 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20, mut x5_24, mut x5_25, mut x5_28] = [Z2; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	x5_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x5_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x5_28 = t0;
	let t1 = clt_r(x4, x3);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = i2e3e7e94b9cf091a(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x4);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x5_0 = bsl_r(t2, t6, x5_0);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x5_4 = bsl_r(t2, t8, x5_4);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x5_8 = bsl_r(t2, t10, x5_8);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x5_12 = bsl_r(t2, t12, x5_12);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x5_16 = bsl_r(t2, t14, x5_16);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x5_20 = bsl_r(t2, t16, x5_20);
		let mut t17 = [[0u8; 32]; 8];
		let t18 = words2(x5_0);
		let t19 = words2(x5_4);
		let t20 = words2(x5_8);
		let t21 = words2(x5_12);
		let t22 = words2(x5_16);
		let t23 = words2(x5_20);
		let t24 = words2(x5_24);
		let t25 = words2(x5_25);
		let t26 = words2(x5_28);
		for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = words2(t2);
		for j in 0..8 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = live & !t2;
	}
	if any(&live) {
		x4 = x4 - x3;
		x6 = (x2.wrapping_add(320usize) as *const u32).read_unaligned();
		x7 = (x2.wrapping_add(324usize) as *const u32).read_unaligned();
		let t28 = Z2;
		let t29 = ceq_r(x4, t28);
		let t30 = live & t29;
		if any(&t30) {
			let t31 = i3fe142b93d45fd0e(l, lid0, t30, x2, 328u32, 328u32.wrapping_add(x6));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x5_0 = bsl_r(t30, t32, x5_0);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x5_4 = bsl_r(t30, t33, x5_4);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x5_8 = bsl_r(t30, t34, x5_8);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x5_12 = bsl_r(t30, t35, x5_12);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x5_16 = bsl_r(t30, t36, x5_16);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x5_20 = bsl_r(t30, t37, x5_20);
			let t38 = splat(320u32);
			x5_28 = bsl_r(t30, t38, x5_28);
			let mut t39 = [[0u8; 32]; 8];
			let t40 = words2(x5_0);
			let t41 = words2(x5_4);
			let t42 = words2(x5_8);
			let t43 = words2(x5_12);
			let t44 = words2(x5_16);
			let t45 = words2(x5_20);
			let t46 = words2(x5_24);
			let t47 = words2(x5_25);
			let t48 = words2(x5_28);
			for j in 0..8 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = words2(t30);
			for j in 0..8 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = live & !t30;
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51 = ceq_r(x4, t50);
			let t52 = live & t51;
			if any(&t52) {
				let t53 = i3fe142b93d45fd0e(l, lid0, t52, x2, 328u32.wrapping_add(x6), 328u32.wrapping_add(x6).wrapping_add(x7));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x5_0 = bsl_r(t52, t54, x5_0);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x5_4 = bsl_r(t52, t55, x5_4);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x5_8 = bsl_r(t52, t56, x5_8);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x5_12 = bsl_r(t52, t57, x5_12);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x5_16 = bsl_r(t52, t58, x5_16);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x5_20 = bsl_r(t52, t59, x5_20);
				let t60 = splat(324u32);
				x5_28 = bsl_r(t52, t60, x5_28);
				let mut t61 = [[0u8; 32]; 8];
				let t62 = words2(x5_0);
				let t63 = words2(x5_4);
				let t64 = words2(x5_8);
				let t65 = words2(x5_12);
				let t66 = words2(x5_16);
				let t67 = words2(x5_20);
				let t68 = words2(x5_24);
				let t69 = words2(x5_25);
				let t70 = words2(x5_28);
				for j in 0..8 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = words2(t52);
				for j in 0..8 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = live & !t52;
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73 = x4 - t72;
				x8 = R(core::array::from_fn(|r| vshlq_u32(t73[r], vdupq_n_s32(-1))));
				let t74: R<4>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = words2(x8);
					let mut t77 = [0u32; 16];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i615bbdcd81715c06(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t74 = regs4(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = icfb064eb423a1332(l, lid0, live, t81, x8);
				}
				x9 = lo(t74);
				let t82 = x4 - t72;
				let t83: R<2> = R(core::array::from_fn(|r| vandq_u32(t82[r], vdupq_n_u32(1u32))));
				let t84 = splat(4u32);
				let t85 = t84 * t83;
				let t86 = x9 + t85;
				let t87 = ix_on(live, t86);
				x10 = ld_u32(x1 as *const u8, t87, 1);
				let t88 = x4 - t72;
				let t89: R<2> = R(core::array::from_fn(|r| vandq_u32(t88[r], vdupq_n_u32(1u32))));
				x11 = ceq_r(t89, t50);
				let mut t90 = Z2;
				let t91 = live & x11;
				let t92 = live & !x11;
				{
					t90 = bsl_r(t91, t84, t90);
				}
				{
					t90 = bsl_r(t92, t28, t90);
				}
				x5_28 = x9 + t90;
				let mut t93 = Z2;
				let t94 = live & x11;
				let t95 = live & !x11;
				{
					let t96 = ceq_r(x10, t0);
					let t97: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t96[r])));
					t93 = bsl_r(t94, t97, t93);
				}
				{
					let t98 = ceq_r(x10, t0);
					let t99 = splat(4294967294u32);
					let t100 = ceq_r(x10, t99);
					let t101 = t98 | t100;
					let t102: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r])));
					t93 = bsl_r(t95, t102, t93);
				}
				x5_24 = tst_r(t93, t93);
				let t103 = !x5_24;
				let t104 = live & t103;
				if any(&t104) {
					let t105 = i3fe142b93d45fd0e(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x5_0 = bsl_r(t104, t106, x5_0);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x5_4 = bsl_r(t104, t107, x5_4);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x5_8 = bsl_r(t104, t108, x5_8);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x5_12 = bsl_r(t104, t109, x5_12);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x5_16 = bsl_r(t104, t110, x5_16);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x5_20 = bsl_r(t104, t111, x5_20);
					let mut t112 = [[0u8; 32]; 8];
					let t113 = words2(x5_0);
					let t114 = words2(x5_4);
					let t115 = words2(x5_8);
					let t116 = words2(x5_12);
					let t117 = words2(x5_16);
					let t118 = words2(x5_20);
					let t119 = words2(x5_24);
					let t120 = words2(x5_25);
					let t121 = words2(x5_28);
					for j in 0..8 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = words2(t104);
					for j in 0..8 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !t104;
				}
				if any(&live) {
					let t123 = iab2a5ccbf31c0fcb(l, lid0, live, x0, x8);
					let t124 = words2(live);
					for j in 0..8 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z2;
					let t126 = live & x11;
					let t127 = live & !x11;
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = bsl_r(t126, t130, t125);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x12.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = bsl_r(t127, t133, t125);
					}
					x5_24 = tst_r(t125, t125);
					let t134 = ceq_r(x10, t0);
					x5_25 = x11 | t134;
					let mut t135 = Z4;
					let t136 = live & x11;
					let t137 = live & !x11;
					{
						let t138 = iota(0u32);
						let t139: R<2> = R(core::array::from_fn(|r| vmulq_u32(t138[r], vdupq_n_u32(56))));
						let t140: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t138[r], vdupq_n_u32(56))));
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = bsl_w(t136, t143, t135);
					}
					{
						let t144 = iota(0u32);
						let t145: R<2> = R(core::array::from_fn(|r| vmulq_u32(t144[r], vdupq_n_u32(56))));
						let t146: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t144[r], vdupq_n_u32(56))));
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x12.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = bsl_w(t137, t149, t135);
					}
					x5_0 = lda_u32(t135, live);
					let t150 = t135 + splat64(4u64);
					x5_4 = lda_u32(t150, live);
					let t151 = t135 + splat64(8u64);
					x5_8 = lda_u32(t151, live);
					let t152 = t135 + splat64(12u64);
					x5_12 = lda_u32(t152, live);
					let t153 = t135 + splat64(16u64);
					x5_16 = lda_u32(t153, live);
					let t154 = t135 + splat64(20u64);
					x5_20 = lda_u32(t154, live);
					let mut t155 = [[0u8; 32]; 8];
					let t156 = words2(x5_0);
					let t157 = words2(x5_4);
					let t158 = words2(x5_8);
					let t159 = words2(x5_12);
					let t160 = words2(x5_16);
					let t161 = words2(x5_20);
					let t162 = words2(x5_24);
					let t163 = words2(x5_25);
					let t164 = words2(x5_28);
					for j in 0..8 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x5_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = words2(live);
					for j in 0..8 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `own_of`.
pub(super) unsafe fn i231f1096972af44b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 240] {
    let a0: u32 = (x0.wrapping_add(204usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 240];
	let mut live = k;
	let mut res: [u8; 240] = [0u8; 240];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i8011cc25480912c7(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 208); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 240]).read_unaligned();
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i23286fbabe815282(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i2762079058c7e075(l, lid0, live, x0, x1, x2, 0u32, x3);
	return res;
}

/// `delta_batch_in_inner`.
pub(super) unsafe fn i234eef046bff2fec(l: &Launch, lid0: u32, bp: &BatchP, meter: *mut u32, batch: *mut u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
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
			x4 = ((batch as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				((batch as *const u8).wrapping_add((8u32.wrapping_add(bp.launch) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			} else {
				((batch as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((batch as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
			}
			x5 = 0u32;
			loop {
				if !(x5 < bp.w) { break; }
				x6 = (meter as *const u8).wrapping_add((x5.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < bp.ns) { break; }
					x8 = ((batch as *const u8).wrapping_add((bp.map_at.wrapping_add(x5.wrapping_mul(bp.ns)).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((batch as *const u8).wrapping_add((72u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t4 = x7;
					x7 = x7.wrapping_add(1u32);
				}
				let t5 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
	}
}

/// `probe_id`.
#[inline]
pub(super) unsafe fn i237295293212b55a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(184usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(336usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f17_end_stated`.
#[inline]
pub(super) unsafe fn i2394f5a42475abc8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i84993d622954bac2(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = i3499ccd68a152f2f(l, lid0, live, x0, &mut (*x1), x2, x3);
	res = t0 + t1;
	return res;
}

/// `clif_t_hop`.
pub(super) unsafe fn i23aaab161648d3ce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x3 + x4;
	let t1 = splat(1u32);
	let t2 = x3 + t1;
	let t3 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t2)))));
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t3)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(*((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 2) as *mut R<2>))))));
	let t6 = x3 + t1;
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t5)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t6)))));
	return res;
}

/// `consolidate_segments_items_inner`.
pub(super) unsafe fn i23cce5d2718addfc(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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

/// `shape_ix_col`.
pub(super) unsafe fn i23cceac276089d8e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = x1 * t0;
	let t2 = splat(64u32);
	let t3 = t2 + t1;
	let t4 = splat(8u32);
	let t5 = t3 + t4;
	let t6 = splat(x2);
	let t7 = t5 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	res = lda_u8(t9, live);
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn i240da1b3e1e8dac1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_bloom_hash(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)))));
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i24194648bf26ce5b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut [R<2>; 16], x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2 = (*x3)[t0] & t1;
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4 = x2 + t3;
		let t5 = Z2;
		let t6 = t4 + t5;
		let t7 = words2(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*x3)[t8], t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17 = x2 + t16;
		let t18 = splat(4u32);
		let t19 = t17 + t18;
		let t20 = words2(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = x1 + t22;
	let t24 = words2(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26 = x1 + t25;
	let t27 = splat(x4);
	let t28 = words2(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30 = x1 + t29;
	let t31 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `kill_less`.
pub(super) unsafe fn i242d02716d9b09dc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14 = t5 * x2;
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t11 + cat_w(t16, Z2);
	x4 = lda_u32(t17, live);
	let t18 = cne_r(x3, x4);
	let t19 = live & t18;
	{
		let t20 = clt_r(x3, x4);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25 = t5 * x1;
		let t26 = t24 + t25;
		let t27: R<2> = lo(t26);
		let t28 = t22 + cat_w(t27, Z2);
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33 = t5 * x2;
		let t34 = t32 + t33;
		let t35: R<2> = lo(t34);
		let t36 = t30 + cat_w(t35, Z2);
		x6 = lda_u32(t36, live);
		let t37 = cne_r(x5, x6);
		let t38 = live & t37;
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		if any(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = live & !live;
		}
	}
	res
}

/// `wave_source_write_items_inner`.
pub(super) unsafe fn i2439ea9de2a66241(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i64dbdeb2223fdae1(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i64dbdeb2223fdae1(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `wv_xemit`.
pub(super) unsafe fn i245dd7727f7d567e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1 = live & t0;
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t3, 256);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t5, 256);
		let t7 = x5 + x6;
		let t8 = ix_on(t1, t2);
		let t9 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t8, 256);
		let t10: R<2>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = ic0feac778f5355a9(l, lid0, t1, t9, x1);
		}
		let t17 = bits(&t1);
		if t17.count_ones() <= 2 {
			let t18 = words4(t4);
			let t19 = words2(t6);
			let t20 = words4(x4);
			let t21 = words2(t7);
			let t22 = words2(x3);
			let t23 = words2(t10);
			let t24 = words2(x2);
			let mut t25 = t17;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j] as i32, t23[j], t24[j]);
			}
		} else {
			i3256699002eb6545(l, lid0, t1, t4, t6, x4, t7, x3, t10, x2);
		}
	}
	let t26 = splat(1u32);
	res = x6 + t26;
	return res;
}

/// `same_cols`.
pub(super) unsafe fn i2474fddbaa163a8e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<2>, x3: *const u8, x4: R<2>, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(x1);
		let t3 = splat(x6);
		let t4 = i2b13f9cbe198b186(l, lid0, t0, x0, t2, x2, t3);
		let t5: R<4>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words2(x4);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x3, t7[j], x6);
				let t11: u64 = t10 as u64;
				t8[j] = t11 as u32;
				t8[8 + j] = (t11 >> 32) as u32;
			}
			t5 = regs4(t8);
		} else {
			let t12 = splat64(x3 as usize as u64);
			let t13 = splat(x6);
			t5 = i1c5ec8f209decd30(l, lid0, t0, t12, x4, t13);
		}
		let t14 = ne64(t4, t5);
		let t15 = t0 & t14;
		{
			let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t15, t16, res);
			live = live & !t15;
		}
		let t17 = t0 & live;
		let t18 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t19 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}

/// `ch_stratum`.
pub(super) unsafe fn i24bf0c13cc24c0a1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(204usize) as *const u32).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = i56fb467bf7e6ef31(l, lid0, live, x0, a0, 0u32, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(a0);
		let t6 = splat(1u32);
		let t7 = i2b13f9cbe198b186(l, lid0, t4, x0, t5, x2, t6);
		let t8: R<2> = lo(t7);
		t2 = bsl_r(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
pub(super) unsafe fn i24f139d26e4ebc99(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: &mut R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i6febb20068fdc779(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = id32fa7f0a36c2bff(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	res = x3;
	return res;
}

/// `rr_child`.
pub(super) unsafe fn i257da85bce2b39b7(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = id88a9844f81f1ec2(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = idcca6b0b72bcd8dc(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = ie0325941cb01a809(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `k0_own`.
pub(super) unsafe fn i25a178ab43344164(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i9555d3234c65c3ee(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x2, t0);
	let t2 = splat(24u32);
	let t3 = x2 + t2;
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	let t6 = splat(8u32);
	let t7 = ceq_r(t5, t6);
	let t8 = t1 & t7;
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		t9 = bsl_r(t10, x2, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	res = t9;
	return res;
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

/// `wave_head_claim_inner`.
pub(super) unsafe fn i26632ed2339d8fca(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x56 = [[0u8; 128]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x41, mut x42, mut x45, mut x46, mut x47, mut x48, mut x49, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59] = [Z2; 14];
	let mut x51 = Z4;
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
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x37 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i3440cf059c1b5924(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(x37 as *const u8, t15, 1);
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(t16[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t18 = splat(6u32);
		let t19 = cne_r(t17, t18);
		let t20 = live & t19;
		{
			live = live & !t20;
		}
		if any(&live) {
			x39 = (arg2 as *const u32).read_unaligned();
			x40 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x41 = i9765651bace89b26(l, lid0, live, x33, x36, x37, t1, x39);
			let t21 = splat64(x37 as usize as u64);
			let t22 = Z2;
			let t23 = i3440cf059c1b5924(l, lid0, live, t21, t1, t22);
			let t24 = ix_on(live, t23);
			let t25 = ld_u32(x37 as *const u8, t24, 1);
			let t26 = splat64(x33 as usize as u64);
			let t27 = splat(x39);
			x42 = i5ad524bd31389b49(l, lid0, live, t26, t25, t27);
			x43 = (x38.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t28 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t30 = i3155d5f1660c1e67(l, lid0, live, arg1, t28, t29, 5u32, x40, 2u32);
			let t31 = splat64(x37 as usize as u64);
			let t32 = splat(2u32);
			let t33 = i3440cf059c1b5924(l, lid0, live, t31, t1, t32);
			let t34 = ix_on(live, t33);
			x45 = ld_u32(x37 as *const u8, t34, 1);
			let t35 = ieb6d55c18f642f8f(l, lid0, live, x33, x36, x37, t1, x39);
			let t36 = splat(4294967295u32);
			x46 = cne_r(t35, t36);
			x47 = iff30fdb0aa4d3936(l, lid0, live, x33, x36, x37, t1, x39, x40);
			let t37 = ifbafa4cf4545f178(l, lid0, live, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x47);
			let t38 = splat(x43);
			x48 = t37 & t38;
			x49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x50 = 0u32;
			let mut t39 = live;
			let mut t40 = Z2;
			loop {
				let t41 = splat(if x50 <= x43 { u32::MAX } else { 0 });
				t39 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t39[r], t40[r]), t41[r])));
				if !any(&t39) { break; }
				let t42 = splat(16u32);
				let t43 = t42 * x48;
				let t44: R<2> = lo(t43);
				let t45 = splat64(x38.wrapping_add(384usize) as usize as u64) + cat_w(t44, Z2);
				x51 = cat_w(lo(t45), hi(t45));
				let t46 = addrs_w(x51, t39);
				x52 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t39)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x51)))));
				let t47 = ceq_r(x52, t22);
				let t48 = t39 & t47;
				{
					let t49 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(t48)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x51)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::seq::<u32, 8>(x32.wrapping_add(1u32) as u32))));
					x52 = bsl_r(t48, t49, x52);
				}
				let t50 = ceq_r(x52, t22);
				let t51 = t39 & t50;
				if any(&t51) {
					let t52 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x49 = bsl_r(t51, t52, x49);
					t40 = t40 | t51;
				}
				let t53: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t39[r], live[r]), t40[r])));
				if any(&t53) {
					let t54 = splat(1u32);
					let t55 = x52 - t54;
					let t56 = i71f3d8a6ec87dc0c(l, lid0, t53, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x47, t55, x39, x40);
					let t57 = t53 & t56;
					if any(&t57) {
						t40 = t40 | t57;
					}
					let t58: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t53[r], live[r]), t40[r])));
					if any(&t58) {
						let t59 = x48 + t54;
						let t60 = splat(x43);
						let t61 = t59 & t60;
						x48 = bsl_r(t58, t61, x48);
					}
				}
				let t62: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t39[r], live[r]), t40[r])));
				let t63 = x50;
				x50 = x50.wrapping_add(1u32);
			}
			let t64 = live & x46;
			{
				let t65 = splat(4u32);
				let t66 = t65 * x48;
				let t67 = splat(1u32);
				let t68 = t66 + t67;
				let t69 = t65 * t68;
				let t70 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t64)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x38.wrapping_add(384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(words2(t69))), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x45)))));
				x53 = bsl_r(t64, x49, x53);
			}
			let t71 = live & !x46;
			if any(&t71) {
				let t72 = splat(2147483647u32);
				x54 = x47 & t72;
				let t73 = splat(x40.wrapping_mul(8u32));
				let t74 = t73 + x54;
				let t75: R<2>;
				let t76 = bits(&t71);
				if t76.count_ones() <= 2 {
					let t77 = words2(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x36, t77[j]);
						t78[j] = if t80 { u32::MAX } else { 0 };
					}
					t75 = regs2(t78);
				} else {
					let t81 = splat64(x36 as usize as u64);
					t75 = i8012ae76150c141c(l, lid0, t71, t81, t74);
				}
				x55 = t75;
				let t82 = t71 & x55;
				if any(&t82) {
					let t83 = splat(4u32);
					let t84 = t83 * x48;
					let t85 = t84 + t32;
					let t86 = t83 * t85;
					let t87 = ic2ee795d7844de37(l, lid0, t82, t0.as_ptr(), x33, x36, t30.as_ptr(), x37, x32);
					let t88: R<2> = lo(t87);
					let t89 = t36 - t88;
					let t90 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(t82)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x38.wrapping_add(384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(words2(t86))), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t89)))));
				}
				let t91 = !x49;
				let t92 = t71 & t91;
				{
					let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x53 = bsl_r(t92, t93, x53);
				}
				let t94 = t71 & !t91;
				if any(&t94) {
					let t95 = splat(if (t30.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t96 = x55 & t95;
					let t97 = t94 & t96;
					if any(&t97) {
						x57 = i97327448df67dd98(l, lid0, t97, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x56.as_mut_ptr() as *const u8, 0u32);
						let t98 = splat64(x36 as usize as u64);
						x58 = i8e2fd4f56ab537f7(l, lid0, t97, t0.as_ptr(), t98, t30.as_ptr(), x54, x56.as_mut_ptr() as *const u8, 0u32, x57);
						let t99 = cne_r(x41, t36);
						let t100 = t97 & t99;
						let mut t101: R<2> = t99;
						if any(&t100) {
							let t102 = i2fe6d6e82d0ca6d7(l, lid0, t100, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, x32, x42, x41);
							let t103 = cne_r(t102, t36);
							t101 = bsl_r(t100, t103, t101);
						}
						x59 = t101;
						let t104 = splat(0i32 as u32);
						let t105: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x45[r]), vreinterpretq_s32_u32(t104[r]))));
						let t106 = t97 & t105;
						{
							let t107 = ceq_r(x58, t22);
							let t108 = t107 & x59;
							x53 = bsl_r(t106, t108, x53);
						}
						let t109 = t97 & !t105;
						if any(&t109) {
							let t110 = ceq_r(x58, t22);
							let t111 = t109 & t110;
							{
								let t112 = !x59;
								x53 = bsl_r(t111, t112, x53);
							}
							let t113 = t109 & !t110;
							if any(&t113) {
								let t114 = splat(2147483648u32);
								let t115 = x58 & t114;
								let t116 = ceq_r(t115, t22);
								let t117 = t113 & t116;
								let mut t118: R<2> = t116;
								if any(&t117) {
									let t119: R<4>;
									let t120 = bits(&t117);
									if t120.count_ones() <= 2 {
										let t121 = words2(x54);
										let mut t122 = [0u32; 16];
										let mut t123 = t120;
										while t123 != 0 {
											let j = t123.trailing_zeros() as usize;
											t123 &= t123 - 1;
											let t124 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), t0.as_ptr(), t30.as_ptr(), t121[j]);
											let t125: u64 = t124 as usize as u64;
											t122[j] = t125 as u32;
											t122[8 + j] = (t125 >> 32) as u32;
										}
										t119 = regs4(t122);
									} else {
										t119 = i74c98d6871be6a1d(l, lid0, t117, t0.as_ptr(), t30.as_ptr(), x54);
									}
									let t126 = splat(268435455u32);
									let t127 = x58 & t126;
									let t128 = splat(1u32);
									let t129 = t127 - t128;
									let t130: R<2>;
									let t131 = bits(&t117);
									if t131.count_ones() <= 2 {
										let t132 = words4(t119);
										let t133 = words2(t129);
										let mut t134 = [0u32; 8];
										let mut t135 = t131;
										while t135 != 0 {
											let j = t135.trailing_zeros() as usize;
											t135 &= t135 - 1;
											let t136 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, t133[j]);
											t134[j] = t136 as u32;
										}
										t130 = regs2(t134);
									} else {
										t130 = i3a9a1e2bf6fa96be(l, lid0, t117, t119, t129);
									}
									let t137: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t130[r]), vreinterpretq_s32_u32(t104[r]))));
									t118 = bsl_r(t117, t137, t118);
								}
								x53 = bsl_r(t113, t118, x53);
							}
						}
					}
					let t138 = t94 & !t96;
					if any(&t138) {
						let t139 = ceq_r(x41, t36);
						let t140 = t138 & !t139;
						let mut t141: R<2> = t139;
						if any(&t140) {
							let t142 = i2fe6d6e82d0ca6d7(l, lid0, t140, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, x32, x42, x41);
							let t143 = cne_r(t142, t36);
							let t144 = splat(0i32 as u32);
							let t145: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x45[r]), vreinterpretq_s32_u32(t144[r]))));
							let t146: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t143[r])));
							let t147: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t145[r])));
							let t148 = ceq_r(t146, t147);
							t141 = bsl_r(t140, t148, t141);
						}
						x53 = bsl_r(t138, t141, x53);
					}
				}
			}
			let t149 = !x53;
			let t150 = live & t149;
			{
				let t151: R<2>;
				let t152 = bits(&t150);
				if t152.count_ones() <= 2 {
					let mut t153 = [0u32; 8];
					let mut t154 = t152;
					while t154 != 0 {
						let j = t154.trailing_zeros() as usize;
						t154 &= t154 - 1;
						let t155 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x37, x32.wrapping_add(j as u32), 3u32);
						t153[j] = t155;
					}
					t151 = regs2(t153);
				} else {
					let t156 = splat64(x37 as usize as u64);
					t151 = i3440cf059c1b5924(l, lid0, t150, t156, t1, t13);
				}
				let t157 = splat(1879048191u32);
				let t158 = words2(t151);
				stj_u32(t150, t157, |j| (x37 as *mut u8).add(t158[j] as usize * 1));
			}
		}
	}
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

/// `rel_put`.
#[inline]
pub(super) unsafe fn i26ff3103de62f3f4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<4>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = regs2(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_rows_put(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x2)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x3), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x4)))));
}

/// `merge_open_items_inner`.
pub(super) unsafe fn i271e20526a71e191(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i91d196c42930b51e(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i91d196c42930b51e(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn i273c926ef4850569(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_doc`.
pub(super) unsafe fn i275933c335cf9cdd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8) -> [u8; 168] {
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<2> = lo(t8);
	let t10 = i81357dfff88ca4fe(l, lid0, live, x0, t9);
	let t11 = t0 * x2;
	let t12 = splat(4u32);
	let t13 = t11 + t12;
	let t14 = t0 * t13;
	let t15 = t5 + t14;
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x1 as *const u8, t16, 1);
	let t18 = t0 * x2;
	let t19 = splat(2u32);
	let t20 = t18 + t19;
	let t21 = t0 * t20;
	let t22 = t5 + t21;
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x1 as *const u8, t23, 1);
	let t25: R<2> = lo(t24);
	let t26 = i81357dfff88ca4fe(l, lid0, live, x0, t25);
	let t27 = t0 * x2;
	let t28 = splat(6u32);
	let t29 = t27 + t28;
	let t30 = t0 * t29;
	let t31 = t5 + t30;
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x1 as *const u8, t32, 1);
	let t34 = t0 * x2;
	let t35 = splat(7u32);
	let t36 = t34 + t35;
	let t37 = t0 * t36;
	let t38 = t5 + t37;
	let t39 = ix_on(live, t38);
	let t40 = ld_u64(x1 as *const u8, t39, 1);
	let t41 = t0 * x2;
	let t42 = splat(3u32);
	let t43 = t41 + t42;
	let t44 = t0 * t43;
	let t45 = t5 + t44;
	let t46 = ix_on(live, t45);
	let t47 = ld_u64(x1 as *const u8, t46, 1);
	let t48: R<2> = lo(t47);
	let t49 = i81357dfff88ca4fe(l, lid0, live, x0, t48);
	let t50 = i7062cb74cd60d29a(l, lid0, live, t10, t17, t26, t33, t40, t49, x3);
	res = (t50.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i2762079058c7e075(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: u32, x4: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x5 = i864320281444e15c(l, lid0, live, x0, x1, x2, x3);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x6 = ie8980e446555c93a(l, lid0, live, x0, x1, x2, 1u32.wrapping_add(x3), t0);
	x7 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)))));
	let t1 = splat(1023u32);
	let t2 = x4 & t1;
	let t3 = t2 * x5;
	let t4 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32))));
	x8 = t4 & x7;
	let t5 = eq64(x8, x7);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<4>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words4(x1);
			let t13 = words4(x2);
			let t14 = words2(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t10;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9d4a76cac23f8002(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, x3.wrapping_add(1u32), t14[j]);
				let t18: u64 = t17;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t9 = regs4(t15);
		} else {
			t9 = iba794f5d38dfe1ce(l, lid0, t7, x0, x1, x2, x3.wrapping_add(1u32), x4);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x8, t6);
	}
	res = t6;
	return res;
}

/// `enc_for_reads`.
pub(super) unsafe fn i2799acba08d0ccfc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: u32 = 0;
	let mut x4_20: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i2fa48f0af4ef86ad(l, lid0, live, x0, 32u32);
	x3 = i15a3dc5b36c3c512(l, lid0, live, t0.as_ptr());
	let mut t1: bool = x3 >= 2u64;
	if t1 {
		t1 = (x1 as u64) <= x3;
	}
	if t1 {
		let t2 = ic79195024b802ffd(l, lid0, live, t0.as_ptr(), x1);
		x4_0 = (t2.as_ptr() as *const u32).read_unaligned();
		x4_4 = (t2.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
		x4_8 = (t2.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x4_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x4_20 = (t2.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x4_24 = (t2.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
		x4_28 = (t2.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
		x4_32 = (t2.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t2.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x4_44 = (t2.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t2.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t2.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		x4_56 = (t2.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
		x4_60 = (t2.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		if ((x4_0) == (5u32)) {
			let mut t3 = [0u8; 64];
			(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x4_16);
			(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20);
			(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
			return res;
		}
	}
	let t4 = i3e465b6921b1ab87(l, lid0, live, t0.as_ptr());
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `text_ok`.
pub(super) unsafe fn i27b3db16f66a4b2f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = ia0861403ac409a4e(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x3, t4);
		let t6 = t0 & t5;
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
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

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i282114e94b31638c(l: &Launch, lid0: u32, x0: R<4>, x1: u32, x2: u32, shared_x3: *const u8) -> [[u8; 16]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = i149db4536e109112(l, lid0, x7, x8);
		if ((x4) as u64 + 7) < ((x8) as u64) {
		} else if (((x4) as u64 + 7) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = x7 + x9;
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(7u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<2> = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (shared_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<2> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (shared_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t12)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((shared_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((shared_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 8];
	let t18 = words4(x14_0);
	for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[8 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..8 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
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

/// `wv_settled`.
pub(super) unsafe fn i2898bf55f8e6d06a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i4e5e03d51a50f3d7(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x5 == 4294967295u32;
	if !t1 {
		t1 = x5.checked_div(8u32).unwrap_or(0) != x3;
	}
	if t1 {
		res = 4294967295u32;
		return res;
	}
	let t2: i32;
	if ((x4) == (4u32)) {
		let mut t3: bool = x6 == 5u32;
		if !t3 {
			t3 = x6 == 6u32;
		}
		t2 = t3 as i32;
	} else {
		let mut t4: bool = x4 == 3u32;
		if t4 {
			t4 = x6 == 0u32;
		}
		let mut t5: bool = t4;
		if t5 {
			t5 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t5 as i32;
	}
	x7 = t2 != 0;
	let t6: u32;
	if x7 {
		t6 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t6 = 4294967295u32;
	}
	res = t6;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i28ad3e43f09c9b57(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = id8765f321e076ab2(l, lid0, live, x0, x1, x2, x3);
	let t0 = i06f7cf3994947563(l, lid0, live, x0, x1, x2, x3);
	let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x4)))));
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t3)))));
	return res;
}

/// `clif_tape_end_of`.
pub(super) unsafe fn i291616e21e90c657(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2 = ceq_r(*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>), t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = i138d435422b58c71(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = ieac324e7c38ee1e7(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = bsl_r(live, t5, res);
		live = live & !live;
	}
	res
}

/// `ch_derived`.
pub(super) unsafe fn i29364e401824c70f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = i8814d466cdc1eeaa(l, lid0, live, x0, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = i1ef09a736f62ec13(l, lid0, t0, x0, a0, x2);
		let t3 = t0 & t2;
		let mut t4: R<2> = t2;
		if any(&t3) {
			let t5 = i50c7b87a1827bf27(l, lid0, t3, x0, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = bsl_r(t3, t6, t4);
		}
		let t7 = t0 & t4;
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `anti_rows_anti_items_inner`.
pub(super) unsafe fn i293bb4de37df436f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = ibff0046394fe2f3e(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ibff0046394fe2f3e(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `consolidate_xpasses_more`.
pub(super) unsafe fn i296b2c16f3313761(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = ie27c81ffc5e4013b(l, lid0, splat(u32::MAX), x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i09079509f58307b1(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = if17a590662572542(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = if17a590662572542(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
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

/// `delta_start`.
pub(super) unsafe fn i29f8f72546134f8c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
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
				let t8 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t3 = regs4(t6);
		} else {
			t3 = i624faaa851c88861(l, lid0, t0, x0, x3);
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
		let t18 = t17 & t0;
		if any(&t18) {
			let t19: R<2>;
			let t20 = bits(&t0);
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
				t19 = i64417a9ea24b9b37(l, lid0, t0, x4);
			}
			let t25 = x2 + t19;
			res = bsl_r(t0, t25, res);
			live = live & !t0;
		}
		let t26 = t0 & live;
		if any(&t26) {
			let t27: R<2>;
			let t28 = bits(&t0);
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
				t27 = ibac6f3f262721009(l, lid0, t0, x4);
			}
			let t33 = x2 + t27;
			x2 = bsl_r(t0, t33, x2);
			let t34: R<2>;
			let t35 = bits(&t0);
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
				t34 = i6f108149736d4ed5(l, lid0, t0, x4);
			}
			x3 = t34;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		return res;
	}
	res
}

/// `wv_parent`.
pub(super) unsafe fn i2a29073c356d3a68(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2bf95d250e987b72(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	{
		t2 = bsl_r(t4, x2, t2);
	}
	res = t2;
	return res;
}

/// `ukl_tg_sum`.
pub(super) unsafe fn i2a34cd348d0cbfa9(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, shared: *const u8) -> u32 {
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
		res = ::rerail_ukl_lanes::lib_ukl::ukl_sg_sum(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x0))).0;
		return res;
	}
	x7 = ::rerail_ukl_lanes::lib_ukl::ukl_sg_sum(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x0))).0;
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (shared.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = iota(x9);
		let t6 = splat(x6);
		let t7 = clt_r(t5, t6);
		t4 = t4 & t7;
		if !any(&t4) { break; }
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = words2(x8);
				let mut x8_j: u32 = t10[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((shared.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t11 = words2(x8);
				t11[j] = x8_j as u32;
				x8 = regs2(t11);
			}
			break;
		}
		let mut t12: R<2>;
		if all(&t4) {
			let t13 = (shared as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4))]);
		} else {
			let t14 = ix_on(t4, t5);
			let t15 = shared as *const u32;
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
	x10 = ::rerail_ukl_lanes::lib_ukl::ukl_sg_sum(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x8))).0;
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i2a527884e045eba2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i19b714f57d98121e(l, lid0, t5, x0b, x0i, x1, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = i41f1cc4cc1655881(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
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

/// `wv_live`.
pub(super) unsafe fn i2ac29d366b7e7b98(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = cle_r(x1, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2u32);
		let t5 = ceq_r(x1, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = words4(x0);
				let t10 = words2(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i32e2c8b767796e8d(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = regs2(t11);
			} else {
				t7 = i34579723de235c53(l, lid0, t6, x0, x2);
			}
			let t14 = Z2;
			let t15 = cne_r(t7, t14);
			let t16 = t6 & t15;
			let mut t17: R<2> = t15;
			if any(&t16) {
				let t18: R<2>;
				let t19 = bits(&t16);
				if t19.count_ones() <= 2 {
					let t20 = words4(x0);
					let t21 = words2(x2);
					let mut t22 = [0u32; 8];
					let mut t23 = t19;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = i2a29073c356d3a68(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j]);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t18 = regs2(t22);
				} else {
					t18 = ic310a2dfe5f706f2(l, lid0, t16, x0, x2);
				}
				let t25 = splat(4294967295u32);
				let t26 = cne_r(t18, t25);
				t17 = bsl_r(t16, t26, t17);
			}
			res = bsl_r(t6, t17, res);
			live = live & !t6;
		}
		if any(&live) {
			let t27 = splat(3u32);
			let t28 = ceq_r(x1, t27);
			let t29 = live & t28;
			if any(&t29) {
				let t30: R<2>;
				let t31 = bits(&t29);
				if t31.count_ones() <= 2 {
					let t32 = words4(x0);
					let t33 = words2(x2);
					let mut t34 = [0u32; 8];
					let mut t35 = t31;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i129c2c408ae6394c(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
						t34[j] = vgetq_lane_u32::<0>(t36[0]);
					}
					t30 = regs2(t34);
				} else {
					t30 = i78558de92f6b1376(l, lid0, t29, x0, x2);
				}
				let t37 = t29 & t30;
				let mut t38: R<2> = t30;
				if any(&t37) {
					let t39: R<2>;
					let t40 = bits(&t37);
					if t40.count_ones() <= 2 {
						let t41 = words4(x0);
						let t42 = words2(x2);
						let mut t43 = [0u32; 8];
						let mut t44 = t40;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = i2a29073c356d3a68(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
							t43[j] = vgetq_lane_u32::<0>(t45[0]);
						}
						t39 = regs2(t43);
					} else {
						t39 = ic310a2dfe5f706f2(l, lid0, t37, x0, x2);
					}
					let t46 = splat(4294967295u32);
					let t47 = cne_r(t39, t46);
					t38 = bsl_r(t37, t47, t38);
				}
				res = bsl_r(t29, t38, res);
				live = live & !t29;
			}
			if any(&live) {
				let t48 = splat(4u32);
				let t49 = ceq_r(x1, t48);
				let t50 = live & t49;
				if any(&t50) {
					let t51: R<2>;
					let t52 = bits(&t50);
					if t52.count_ones() <= 2 {
						let t53 = words4(x0);
						let t54 = words2(x2);
						let mut t55 = [0u32; 8];
						let mut t56 = t52;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i70eaec09a0f80a70(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = t57;
						}
						t51 = regs2(t55);
					} else {
						t51 = i39548da37fca9810(l, lid0, t50, x0, x2);
					}
					let t58 = Z2;
					let t59 = cne_r(t51, t58);
					res = bsl_r(t50, t59, res);
					live = live & !t50;
				}
				if any(&live) {
					let t60 = splat(5u32);
					let t61 = ceq_r(x1, t60);
					let t62 = live & t61;
					if any(&t62) {
						x3 = splat64(0i64 as u64);
						let t63 = i1dc5c459407e1b9f(l, lid0, t62, x0, x2, &mut x3);
						let t64 = t62 & !t63;
						let mut t65: R<2> = t63;
						if any(&t64) {
							let t66: R<2>;
							let t67 = bits(&t64);
							if t67.count_ones() <= 2 {
								let t68 = words4(x0);
								let t69 = words2(x2);
								let mut t70 = [0u32; 8];
								let mut t71 = t67;
								while t71 != 0 {
									let j = t71.trailing_zeros() as usize;
									t71 &= t71 - 1;
									let t72: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t73 = icc38ce688d6811bb(l, lid0, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], t72);
									t70[j] = vgetq_lane_u32::<0>(t73[0]);
								}
								t66 = regs2(t70);
							} else {
								let t74 = iota(0u32);
								let t75: R<2> = R(core::array::from_fn(|r| vmulq_u32(t74[r], vdupq_n_u32(24))));
								let t76: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t74[r], vdupq_n_u32(24))));
								let t77 = cat_w(lo(t75), lo(t76));
								let t78 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t77;
								let t79 = cat_w(lo(t78), hi(t78));
								t66 = id33238ee3e7891a8(l, lid0, t64, x0, x2, t79);
							}
							t65 = bsl_r(t64, t66, t65);
						}
						res = bsl_r(t62, t65, res);
						live = live & !t62;
					}
					if any(&live) {
						let t80 = Z2;
						let t81 = ceq_r(x2, t80);
						res = bsl_r(live, t81, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `k0_doc`.
pub(super) unsafe fn i2ae284563f24f312(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>) -> [[u8; 168]; 8] {
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<2> = lo(t8);
	let t10 = i81357dfff88ca4fe(l, lid0, live, x0, t9);
	let t11 = t0 * x3;
	let t12 = splat(4u32);
	let t13 = t11 + t12;
	let t14 = t0 * t13;
	let t15 = t5 + t14;
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x1 as *const u8, t16, 1);
	let t18 = t0 * x3;
	let t19 = splat(2u32);
	let t20 = t18 + t19;
	let t21 = t0 * t20;
	let t22 = t5 + t21;
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x1 as *const u8, t23, 1);
	let t25: R<2> = lo(t24);
	let t26 = i81357dfff88ca4fe(l, lid0, live, x0, t25);
	let t27 = t0 * x3;
	let t28 = splat(6u32);
	let t29 = t27 + t28;
	let t30 = t0 * t29;
	let t31 = t5 + t30;
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x1 as *const u8, t32, 1);
	let t34 = t0 * x3;
	let t35 = splat(7u32);
	let t36 = t34 + t35;
	let t37 = t0 * t36;
	let t38 = t5 + t37;
	let t39 = ix_on(live, t38);
	let t40 = ld_u64(x1 as *const u8, t39, 1);
	let t41 = t0 * x3;
	let t42 = splat(3u32);
	let t43 = t41 + t42;
	let t44 = t0 * t43;
	let t45 = t5 + t44;
	let t46 = ix_on(live, t45);
	let t47 = ld_u64(x1 as *const u8, t46, 1);
	let t48: R<2> = lo(t47);
	let t49 = i81357dfff88ca4fe(l, lid0, live, x0, t48);
	let t50 = i6db57cd260dd068f(l, lid0, live, t10, t17, t26, t33, t40, t49, x2);
	for j in 0..8 { { res[j] = (((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `enc_of`.
pub(super) unsafe fn i2b0cf20116878691(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) -> [u8; 352] {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 352];
	let mut live = k;
	let mut res: [u8; 352] = [0u8; 352];
	if !any(&live) { return res; }
	let t0 = i231f1096972af44b(l, lid0, live, x0, x2);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 240); }
	if any(&live) { core::ptr::copy(x3, (x4.as_mut_ptr() as *const u8).wrapping_add(240usize) as *mut u8, 104); }
	let t1 = ice860f928a9372d0(l, lid0, live, a0, 32u32, a1, a2);
	((x4.as_mut_ptr() as *const u8).wrapping_add(344usize) as *mut u32).write_unaligned(t1);
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 352]).read_unaligned();
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i2b13f9cbe198b186(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i5f6365e08e61d146(l, lid0, live, x0, x1, x2);
	let t1 = ie71f38bf8aa650ac(l, lid0, live, x0, t0);
	res = ib124984319f09d93(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `fx_own`.
pub(super) unsafe fn i2b2ca66abf4c9f9f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t4, 256);
	let t6 = ceq_r(t2, t5);
	let t7 = t1 & t6;
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		let t11: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, t0, t8);
	}
	res = t8;
	return res;
}

/// `shape_ix_n`.
pub(super) unsafe fn i2b3d2f33c87cdced(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = x1 * t0;
	let t2 = splat(64u32);
	let t3 = t2 + t1;
	let t4 = splat(4u32);
	let t5 = t3 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `rl_find`.
pub(super) unsafe fn i2b9699e1792e407b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if ((x1) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 8];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x0);
				t3[j] = t5;
			}
			t1 = regs2(t3);
		} else {
			let t6 = i5970ec8cf571d498(l, lid0, t0, x0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8 = clt_r(t7, t1);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x0, x2, 0u32);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = i4e5e03d51a50f3d7(l, lid0, t0, x0, x2, 0u32);
			t9 = splat(t14);
		}
		let t15 = splat(x1);
		let t16 = ceq_r(t9, t15);
		let t17 = t0 & t16;
		{
			let t18 = splat(x2);
			res = bsl_r(t17, t18, res);
			live = live & !t17;
		}
		let t19 = t0 & live;
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t21 = splat(4294967295u32);
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `rl_cell`.
pub(super) unsafe fn i2ba5fd86a8cd499b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x6 = i193d88961943e24a(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x6, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = i2b13f9cbe198b186(l, lid0, t2, x0, x3, x4, x6);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = i2b13f9cbe198b186(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = bsl_w(live, t5, x7[t6]);
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<2>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = words4(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			t8 = iac98e9ce7091c25a(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = i6d636dd7afaf2fd0(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16 = !t15;
		let t17 = live & t16;
		{
			let t18 = splat64(0i64 as u64);
			res = bsl_w(t17, t18, res);
			live = live & !t17;
		}
		if any(&live) {
			let t19: R<4>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = words2(x9[0]);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t21[j]);
					let t25: u64 = t24 as usize as u64;
					t22[j] = t25 as u32;
					t22[8 + j] = (t25 >> 32) as u32;
				}
				t19 = regs4(t22);
			} else {
				t19 = i81357dfff88ca4fe(l, lid0, live, x0, x9[0]);
			}
			let t26 = splat(324u32);
			let t27 = x9[1] + t26;
			let t28: R<2> = lo(t27);
			let t29 = t19 + cat_w(t28, Z2);
			let t30 = lda_u32(t29, live);
			let t31 = cat_w(lo(t30), Z2);
			res = bsl_w(live, t31, res);
			live = live & !live;
		}
	}
	res
}

/// `phase_open`.
pub(super) unsafe fn i2bd9c1decf980ab3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x10: [R<2>; 16] = [Z2; 16];
	let mut x12 = [0u8; 24];
	let mut x13 = [0u8; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x17_48: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x21] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x6 = ib8d61d524b324278(l, lid0, live, x0);
	x7 = i09079509f58307b1(l, lid0, live, x1);
	x8 = i5530df9743aa1ba0(l, lid0, live, x1);
	x9 = x7.wrapping_sub(x8);
	x11 = 0u32;
	loop {
		if !(x11 < x6) { break; }
		let t0: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 65540u32;
		}
		let t1 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x10[t1] = bsl_r(live, t2, x10[t1]);
		let t3 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	if any(&live) { core::ptr::write_bytes((x12.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x12.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(8u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(4u32);
	if any(&live) { core::ptr::write_bytes((x13.as_mut_ptr() as *const u8) as *mut u8, 0, 8); }
	((x13.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32);
	let t4 = (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32;
	x14 = i7c527e0062b82903(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t4, x8);
	x15 = i84380e6e076ed8c2(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 6u32, 0u32, x7);
	x16 = i84380e6e076ed8c2(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 2u32, 0u32, x9);
	let t5 = splat(4294967295u32);
	let t6 = ceq_r(x14, t5);
	let t7 = ceq_r(x15, t5);
	let t8 = t6 | t7;
	let t9 = ceq_r(x16, t5);
	let t10 = t8 | t9;
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t12 = i3ac54fd00e500502(l, lid0, live, x0, a1);
			x17_48 = (t12.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			let t13 = if229e26828adcf7e(l, lid0, live, x0, a1);
			ieb6d1902bf2cca7e(l, lid0, live, x2, x14, a1, (t13.wrapping_add(336usize) as *const u64).read_unaligned() as u32, x17_48);
		}
		let t14 = if17a590662572542(l, lid0, live, x0);
		let t15 = i9244aa983a6ad4a8(l, lid0, live, x2, arg5, 1u32, x14, (t14.as_ptr() as *const u32).read_unaligned(), 1i32 != 0);
		let t16 = !t15;
		let t17 = live & !t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19 = i9244aa983a6ad4a8(l, lid0, t17, x2, arg5, 1u32, x15, 0u32, 0i32 != 0);
			let t20 = !t19;
			t18 = bsl_r(t17, t20, t18);
		}
		let t21 = live & !t18;
		let mut t22: R<2> = t18;
		if any(&t21) {
			let t23 = i9244aa983a6ad4a8(l, lid0, t21, x2, arg5, 1u32, x16, 0u32, 0i32 != 0);
			let t24 = !t23;
			t22 = bsl_r(t21, t24, t22);
		}
		let t25 = live & t22;
		{
			live = live & !t25;
		}
		if any(&live) {
			x18 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
			let mut t26 = splat(if !x18 { u32::MAX } else { 0 });
			if (!(x18)) {
				let t27 = splat(x8);
				let t28 = ib78f927566146bf8(l, lid0, live, x2, arg5, 1u32, x14, t27);
				t26 = !t28;
			}
			let t29 = live & !t26;
			let mut t30: R<2> = t26;
			if any(&t29) {
				let t31 = splat(x9);
				let t32 = ib78f927566146bf8(l, lid0, t29, x2, arg5, 1u32, x16, t31);
				let t33 = !t32;
				t30 = bsl_r(t29, t33, t30);
			}
			let t34 = live & t30;
			{
				live = live & !t34;
			}
			if any(&live) {
				(x2.wrapping_add(320usize) as *mut u64).write_unaligned(240u64);
				(x2.wrapping_add(328usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332usize) as *mut u32).write_unaligned(1u32);
				let t35 = words2(x14);
				let t36 = bits(&live);
				if t36 != 0 { let j = 31 - t36.leading_zeros() as usize; (x2.wrapping_add(336usize) as *mut u64).write_unaligned((t35[j] as usize).wrapping_mul(1) as u64); }
				let t37 = words2(x15);
				let t38 = bits(&live);
				if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; (x2.wrapping_add(344usize) as *mut u64).write_unaligned((t37[j] as usize).wrapping_mul(1) as u64); }
				let t39 = words2(x16);
				let t40 = bits(&live);
				if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; (x2.wrapping_add(352usize) as *mut u64).write_unaligned((t39[j] as usize).wrapping_mul(1) as u64); }
				x19 = 360u32;
				loop {
					if !(x19 < 432u32) { break; }
					(x2.wrapping_add((x19 as u64) as usize) as *mut u32).write_unaligned(0u32);
					x19 = x19.wrapping_add(4u32);
				}
				x20 = 0u32;
				loop {
					if !(x20 < 128u32) { break; }
					(x2.wrapping_add((432u32.wrapping_add(x20) as u64) as usize) as *mut u32).write_unaligned((a0.wrapping_add((x20 as u64) as usize) as *const u32).read_unaligned());
					x20 = x20.wrapping_add(4u32);
				}
				if x18 {
					x21 = i2d234189b61f144c(l, lid0, live, x0, x2, x8, arg5);
					let t41 = ceq_r(x21, t5);
					let t42 = live & t41;
					{
						live = live & !t42;
					}
					if any(&live) {
						let t43 = words2(x21);
						let t44 = bits(&live);
						if t44 != 0 { let j = 31 - t44.leading_zeros() as usize; (x2.wrapping_add(392usize) as *mut u64).write_unaligned((t43[j] as usize).wrapping_mul(1) as u64); }
					}
				}
				if any(&live) {
					let t45 = i6da19d5d55f35905(l, lid0, live, arg5, x4, a2 as u64);
				}
			}
		}
	}
}

/// `enc_end_field`.
pub(super) unsafe fn i2bdf7f99cbf00074(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = (x0 as u64).wrapping_mul(64u64).wrapping_add(63u64).checked_div(x1 as u64).unwrap_or(0).wrapping_add(1u64);
	let t0: u32;
	if ((x3) < (((x2) as u64))) {
		t0 = x3 as u32;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `clif_tape_parent`.
pub(super) unsafe fn i2bf95d250e987b72(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = ic8691e057f5f26d4(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = i6443c0fac13215cd(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

