//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `stats_of`.
pub(super) unsafe fn id9f62f4ea96f5e40(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 112]; 8] {
	let mut x2 = [[0u8; 112]; 8];
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	if !any(&live) { return res; }
	x3 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	let t0 = i4530879dc9913d28(l, lid0, live, x0b, x0i, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72)), ((x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 72); } }
	let t2 = ib9507f17ac7b4be4(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words2(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t5[j] as usize * 112));
	let t6 = i9d514009506246fc(l, lid0, live, x1);
	let t7 = splat(t6);
	let t8 = words2(t4);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = ieae8c45a690e4b58(l, lid0, live, x1);
	let t10 = splat(t9);
	let t11 = words2(t4);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = words2(t4);
	stj_u32(live, x3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 112));
	let t13 = splat(6u32);
	let t14 = words2(t4);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 112));
	let t15 = splat(2u32);
	let t16 = words2(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t16[j] as usize * 112));
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t17: R<2>;
		if ((x4) == (0u32)) {
			t17 = i59e1b4e9d550cef2(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32);
		} else {
			let t18 = ix_on(live, t4);
			let t19 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 112);
			let t20 = splat64(x1 as usize as u64);
			t17 = if7097fcf22841b78(l, lid0, live, t20, t19);
		}
		let t21 = splat(1024u32);
		let t22 = t17 + t21;
		let t23 = splat(1u32);
		let t24 = t22 - t23;
		let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(t24[r], vdupq_n_s32(-10))));
		let t26 = words2(t4);
		stj_u32(live, t25, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t26[j] as usize * 112));
		let t27 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `stats_of`.
pub(super) unsafe fn ida000c8729f43f2f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 112] {
	let mut x2 = [0u8; 112];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 112] = [0u8; 112];
	if !any(&live) { return res; }
	x3 = i20fd5c7dce12d036(l, lid0, live, x0);
	let t0 = i84a6dbccb467aa3f(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 72); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = i9d514009506246fc(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = ieae8c45a690e4b58(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = id0f7700759e2e227(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40usize));
		} else {
			let t5: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			t4 = iab27b13fd62717fc(l, lid0, live, x1, t5);
		}
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 112]).read_unaligned();
	return res;
}

/// `probe_order`.
pub(super) unsafe fn ida57a639e58a41fc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z2; 17];
	let [mut x2, mut x13] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[2]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	vst1q_u32(t6xl.as_mut_ptr().add(4), t2[1]); vst1q_u32(t6xh.as_mut_ptr().add(4), t2[3]); vst1q_u32(t6yl.as_mut_ptr().add(4), t4[1]); vst1q_u32(t6yh.as_mut_ptr().add(4), t5[1]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<2> = R([vld1q_u32(t6xl.as_ptr().add(0)), vld1q_u32(t6xl.as_ptr().add(4))]);
	let t8: R<2> = R([vld1q_u32(t6xh.as_ptr().add(0)), vld1q_u32(t6xh.as_ptr().add(4))]);
	let t9 = cat_w(t7, t8);
	x3 = lo(t9);
	let t10 = splat(40u32);
	let t11 = x3 + t10;
	x4 = ie9d32d32f2cbad6b(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13 = x3 + t12;
	x5 = ie9d32d32f2cbad6b(l, lid0, live, x2, t13);
	let t14 = x3 + t10;
	let t15 = i1c43e472eaa43ec5(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(168u64);
	sta_u32(t16, live, t15);
	let t17 = Z2;
	x6 = t17;
	x7 = x4;
	let t18 = cne_r(x5, t17);
	let t19 = live & t18;
	{
		let t20 = x3 + t12;
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words4(x2);
			let t24 = words2(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			t21 = i1c43e472eaa43ec5(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29 = clt_r(x9, x5);
			let t30 = t28 & t29;
			let mut t31: R<2> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33 = t32 * x9;
				let t34 = x8 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x2 + cat_w(t35, Z2);
				let t37 = lda_u64(t36, t30);
				let t38: R<4>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = words4(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i78b4390185000550(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = regs4(t41);
				} else {
					t38 = i95408792bd69b80d(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = bsl_r(t30, t45, t31);
			}
			t28 = t28 & t31;
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = x9 - t28;
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48 = clt_r(x10, x5);
			let t49 = t47 & t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52 = t51 * x10;
				let t53 = x8 + t52;
				let t54: R<2> = lo(t53);
				let t55 = x2 + cat_w(t54, Z2);
				let t56 = lda_u64(t55, t49);
				let t57: R<4>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = words4(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = i78b4390185000550(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = regs4(t60);
				} else {
					t57 = i95408792bd69b80d(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = bsl_r(t49, t64, t50);
			}
			t47 = t47 & t50;
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = x10 - t47;
		}
		let t66 = cgt_r(x9, t17);
		let mut t67 = Z2;
		let t68 = t19 & t66;
		let t69 = t19 & !t66;
		{
			let t70 = splat(1u32);
			let t71 = x9 - t70;
			t67 = bsl_r(t68, t71, t67);
		}
		{
			t67 = bsl_r(t69, t17, t67);
		}
		let t72 = splat(64u32);
		let t73 = t67 * t72;
		x6 = bsl_r(t19, t73, x6);
		let t74 = x10 * t72;
		let t75 = clt_r(t74, x4);
		let mut t76 = Z2;
		let t77 = t19 & t75;
		let t78 = t19 & !t75;
		{
			let t79 = x10 * t72;
			t76 = bsl_r(t77, t79, t76);
		}
		{
			t76 = bsl_r(t78, x4, t76);
		}
		x7 = bsl_r(t19, t76, x7);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82 = x3 + t81;
	x12 = ie9d32d32f2cbad6b(l, lid0, live, x2, t82);
	let t83 = cne_r(x12, t17);
	let t84 = x0 + splat64(132u64);
	let t85 = lda_u32(t84, live);
	let t86 = cge_r(t85, x11);
	let t87 = t83 & t86;
	let t88 = live & t87;
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91 = clt_r(t90, x11);
			t89 = t89 & t91;
			if !any(&t89) { break; }
			let t92: R<4>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = words4(x0);
				let mut t95 = [0u32; 16];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = i78b4390185000550(l, lid0, splat(u32::MAX), ((t94[8 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t92 = regs4(t95);
			} else {
				t92 = i95408792bd69b80d(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = bsl_w(t89, t100, x13);
			let t101 = t89 & live;
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103 = x3 + t81;
		let t104: R<2>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = words4(x2);
			let t107 = words2(t103);
			let mut t108 = [0u32; 8];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = regs2(t108);
		} else {
			t104 = i1c43e472eaa43ec5(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = lo(t111);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z2;
		loop {
			let t114 = clt_r(x18, x7);
			t112 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t112[r], t113[r]), t114[r])));
			if !any(&t112) { break; }
			let t115 = x15 + x18;
			let t116: R<2> = lo(t115);
			let t117 = x2 + cat_w(t116, Z2);
			let t118 = lda_u8(t117, t112);
			let t119 = ceq_r(t118, x16);
			let t120 = t112 & t119;
			let mut t121: R<2> = t119;
			if any(&t120) {
				let t122 = i99d92359dcc09427(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124 = ceq_r(t122, t123);
				t121 = bsl_r(t120, t124, t121);
			}
			let t125 = t112 & t121;
			if any(&t125) {
				x17 = bsl_r(t125, x18, x17);
				t113 = t113 | t125;
			}
			let t126: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t112[r], live[r]), t113[r])));
			let t127 = splat(1u32);
			let t128 = x18 + t127;
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130 = clt_r(x17, x7);
		let t131 = t88 & t130;
		{
			let t132 = splat(1u32);
			let t133 = x17 + t132;
			x19 = bsl_r(t131, t133, x19);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = words4(x2);
						let mut x2_j: *const u8 = ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = words2(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = words2(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = words2(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = words2(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words2(x19);
						t144[j] = x19_j as u32;
						x19 = regs2(t144);
					}
					break;
				}
				let t145 = clt_r(x19, x7);
				let t146 = x15 + x19;
				let t147: R<2> = lo(t146);
				let t148 = x2 + cat_w(t147, Z2);
				let t149 = lda_u8(t148, t134);
				let t150 = ceq_r(t149, x16);
				let t151 = t145 & t150;
				t134 = t134 & t151;
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = x19 - t134;
			}
			let mut t153 = t131;
			loop {
				let t154 = x17 + t132;
				let t155 = cgt_r(x19, t154);
				let t156 = t153 & t155;
				let mut t157: R<2> = t155;
				if any(&t156) {
					let t158 = x19 - t132;
					let t159 = i99d92359dcc09427(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161 = cne_r(t159, t160);
					t157 = bsl_r(t156, t161, t157);
				}
				t153 = t153 & t157;
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = x19 + t153;
			}
		}
		let t163 = x0 + splat64(156u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(160u64);
		sta_u32(t164, t88, x19);
		live = live & !t88;
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166 = clt_r(x6, x7);
			t165 = t165 & t166;
			if !any(&t165) { break; }
			let t167 = x6 + x7;
			x20 = R(core::array::from_fn(|r| vshlq_u32(t167[r], vdupq_n_s32(-1))));
			let t168 = x0 + splat64(132u64);
			let t169 = lda_u32(t168, t165);
			let t170 = i99d92359dcc09427(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t170[r]), vreinterpretq_s32_u32(t171[r]))));
			let t173 = t165 & t172;
			{
				let t174 = splat(1u32);
				let t175 = x20 + t174;
				x6 = bsl_r(t173, t175, x6);
			}
			let t176 = t165 & !t172;
			{
				x7 = bsl_r(t176, x20, x7);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178 = clt_r(x21, x4);
			let t179 = t177 & t178;
			let mut t180: R<2> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(132u64);
				let t182 = lda_u32(t181, t179);
				let t183 = i99d92359dcc09427(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185 = ceq_r(t183, t184);
				t180 = bsl_r(t179, t185, t180);
			}
			t177 = t177 & t180;
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = x21 - t177;
		}
		let t187 = x0 + splat64(156u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(160u64);
		sta_u32(t188, live, x21);
	}
}

/// `enc_rel`.
pub(super) unsafe fn idafac2e6b2f1e769(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	x3 = 0i32 != 0;
	x4 = 0u32;
	loop {
		let t0: u32;
		if ((x1) < (8u32)) {
			t0 = x1;
		} else {
			t0 = 8u32;
		}
		if !(x4 < t0) { break; }
		let mut t1: bool = x3;
		if !t1 {
			t1 = ((x0.wrapping_add((48u32.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32) == x2;
		}
		x3 = t1;
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t3: u32;
	if !(x3) {
		t3 = 2u32;
	} else {
		let t4: u32;
		if (((((x0.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (0u32)) {
			t4 = 1u32;
		} else {
			t4 = 0u32;
		}
		t3 = t4;
	}
	res = t3;
	return res;
}

/// `wv_map_set`.
pub(super) unsafe fn idb7729e6dc160418(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i61f6438d28732ad7(l, lid0, live, x4, x5b, x5i, x6);
	let t1 = splat(x9);
	x10 = t0 & t1;
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let mut t4 = Z2;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7 = t6 * x10;
		let t8: R<2> = lo(t7);
		x12 = t5 + cat_w(t8, Z2);
		let t9 = addrs_w(x12, t2);
		let t10 = t2 & x7;
		if any(&t10) {
			let t11: R<2>;
			let t12 = bits(&t10);
			if t12.count_ones() <= 2 {
				let t13 = words4(x12);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = regs2(t14);
			} else {
				t11 = ib6e985dd9d3ad122(l, lid0, t10, x12);
			}
			x13 = t11;
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t18 = splat(7u32);
			let t19 = t17 & t18;
			let t20 = ceq_r(t19, x4);
			let t21 = t10 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i0d0a4c3adb41ad55(l, lid0, t21, t23, t24, x2, x4, x13, x5b, x5i, x6);
				t22 = bsl_r(t21, t25, t22);
			}
			let t26 = t10 & t22;
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = words4(x12);
					let t29 = words2(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						id2b74a05461dc3bb(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					i6af184a55b33fc5a(l, lid0, t26, x12, x8);
				}
				live = live & !t26;
			}
		}
		let t31 = t2 & !x7;
		if any(&t31) {
			let t32 = Z2;
			x14 = ife9d57c6dc79fc4e(l, lid0, t31, x12, t32, x8);
			let t33 = splat(4294967295u32);
			let t34 = ceq_r(x14, t33);
			let t35 = t31 & t34;
			if any(&t35) {
				t4 = t4 | t35;
			}
			let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t4[r])));
			if any(&t36) {
				let t37 = ceq_r(x14, t32);
				let t38 = t36 & t37;
				{
					live = live & !t38;
				}
			}
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t4[r])));
		if any(&t39) {
			let t40 = splat(1u32);
			let t41 = x10 + t40;
			let t42 = splat(x9);
			let t43 = t41 & t42;
			x10 = bsl_r(t39, t43, x10);
		}
		let t44 = t2 & live;
		let t45 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = t2 & live;
	}
}

/// `wave_source_scan_items_inner`.
pub(super) unsafe fn idb7d95fa1cbda394(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = i142b16e2015acf60(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i142b16e2015acf60(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_utf8`.
pub(super) unsafe fn idba3517b20a6818b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words2(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7 = clt_r(x0, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t10 = splat(192u32);
			let t11 = t10 | t9;
			let t12 = splat(63u32);
			let t13 = x0 & t12;
			let t14 = t0 | t13;
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(t14[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t16 = t11 | t15;
			let t17 = iota(x1i);
			let t18 = words2(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = bsl_r(t8, t19, res);
			live = live & !t8;
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21 = clt_r(x0, t20);
			let t22 = live & t21;
			if any(&t22) {
				let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t24 = splat(224u32);
				let t25 = t24 | t23;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t27 = splat(63u32);
				let t28 = t26 & t27;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t31 = t25 | t30;
				let t32 = x0 & t27;
				let t33 = t0 | t32;
				let t34: R<2> = R(core::array::from_fn(|r| vshlq_u32(t33[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t35 = t31 | t34;
				let t36 = iota(x1i);
				let t37 = words2(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = bsl_r(t22, t38, res);
				live = live & !t22;
			}
			if any(&live) {
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t40 = splat(240u32);
				let t41 = t40 | t39;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t43 = splat(63u32);
				let t44 = t42 & t43;
				let t45 = t0 | t44;
				let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t47 = t41 | t46;
				let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t49 = t48 & t43;
				let t50 = t0 | t49;
				let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(t50[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t52 = t47 | t51;
				let t53 = x0 & t43;
				let t54 = t0 | t53;
				let t55: R<2> = R(core::array::from_fn(|r| vshlq_u32(t54[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t56 = t52 | t55;
				let t57 = iota(x1i);
				let t58 = words2(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = bsl_r(live, t59, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rr_of`.
pub(super) unsafe fn idbdb701b7e3bab3e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	if90ce4306912dfb4(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(32usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `own_alive`.
pub(super) unsafe fn idc347772174dacfc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t0, 80);
	let t2: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t1[r])));
	let t3 = live & t2;
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = ix_on(live, x0i);
		let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 80);
		x2 = x1 - t6;
		let t7 = ix_on(live, x0i);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let t12 = words2(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i0a4d444644e35857(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t9 = regs2(t13);
		} else {
			t9 = ic2cfa652d24348c0(l, lid0, live, t8, x2);
		}
		let t16 = live & t9;
		let mut t17: R<2> = t9;
		if any(&t16) {
			let t18 = ix_on(t16, x0i);
			let t19 = ld_u64(x0b as *const u8, t18, 80);
			let t20: R<2>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = words4(t19);
				let t23 = words2(x2);
				let mut t24 = [0u32; 8];
				let mut t25 = t21;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
					t24[j] = t26 as u32;
				}
				t20 = regs2(t24);
			} else {
				t20 = i3cb15ad2945a3dbc(l, lid0, t16, t19, x2);
			}
			let t27 = splat(0i32 as u32);
			let t28: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t20[r]), vreinterpretq_s32_u32(t27[r]))));
			t17 = bsl_r(t16, t28, t17);
		}
		res = bsl_r(live, t17, res);
		live = live & !live;
	}
	res
}

/// `consolidate_places_items_n`.
pub(super) unsafe fn idc4369c49e01d162(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t12 = i6c144efc17215b7f(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i77d0fa05e70b412e(l, lid0, live, t10, t13);
		let t15 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `own_alive`.
pub(super) unsafe fn idc9e210f62954e89(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 184);
	let t3: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t2[r])));
	let t4 = live & t3;
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t6, 184);
		x2 = x1 - t7;
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 184);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0a4d444644e35857(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t10 = regs2(t14);
		} else {
			t10 = ic2cfa652d24348c0(l, lid0, live, t9, x2);
		}
		let t17 = live & t10;
		let mut t18: R<2> = t10;
		if any(&t17) {
			let t19 = ix_on(t17, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 184);
			let t21: R<2>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = words4(t20);
				let t24 = words2(x2);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
					t25[j] = t27 as u32;
				}
				t21 = regs2(t25);
			} else {
				t21 = i3cb15ad2945a3dbc(l, lid0, t17, t20, x2);
			}
			let t28 = splat(0i32 as u32);
			let t29: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t21[r]), vreinterpretq_s32_u32(t28[r]))));
			t18 = bsl_r(t17, t29, t18);
		}
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `ukl_fence_device`.
#[inline]
pub(super) unsafe fn idcd9b65822c55cf7(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `is_delta`.
#[inline]
pub(super) unsafe fn idd17666eae9f8eed(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u32).read_unaligned() == 810440018u32;
	return res;
}

/// `src_get`.
pub(super) unsafe fn idd2c451c2b33bce7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i6f40dc79b0e1cf37(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = i0927dcb12c342713(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z4;
	let t4 = live & x4;
	let t5 = live & !x4;
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = iae61a24e5c3a5235(l, lid0, t4, t6, t7, x3, t8);
		t3 = bsl_w(t4, t9, t3);
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i957de59efc1e4729(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = bsl_w(t5, t11, t3);
	}
	res = t3;
	return res;
}

/// `clif_bloom_may`.
pub(super) unsafe fn idd8e6923d9c78178(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u8 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u8 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u64;
	x5 = 0u64;
	x6 = 0u32;
	x3 = x1;
	x4 = x2;
	x7 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x7 as u64;
	x8 = (x5 == 0u64) as u8;
	if ((((x8) as i32)) != (0i32)) {
		x9 = 1u32;
		x10 = x9;
		x6 = x10;
	} else {
		x11 = x4.wrapping_shr(32u64 as u32) as u32;
		x12 = (x5 as u32).wrapping_add(18446744073709551615u64 as u32);
		x13 = x11 & x12;
		x14 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
		x15 = (x14 as i32) as u32;
		x16 = x3.wrapping_add(0u32);
		x17 = x16 & (18446744073709551608u64 as u32);
		x18 = x15.wrapping_mul(8u32);
		x19 = x17.wrapping_add(x18);
		let t0: u32;
		if ((3u32) < (32u32)) {
			t0 = x13.wrapping_shl(3u32 as u32);
		} else {
			t0 = 0u32;
		}
		x20 = t0;
		x21 = x19.wrapping_add(x20);
		x22 = (x0.wrapping_add((x21 as u64) as usize) as *const u64).read_unaligned();
		x23 = ibbfc0a44cf8a69a5(l, lid0, live, x0, x3, x4);
		x24 = x22 & x23;
		x25 = (x24 == x23) as u8;
		x26 = 1u32;
		x27 = 0u32;
		let t1: u32;
		if ((((x25) as i32)) != (0i32)) {
			t1 = x26;
		} else {
			t1 = x27;
		}
		x28 = t1;
		x29 = x28;
		x6 = x29;
	}
	res = x6;
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn idda3c8c8c13610b5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7403ab9df5a606ff(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `probe_id`.
pub(super) unsafe fn iddad7c691db1281e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(168u64);
	let t3 = lda_u32(t2, live);
	let t4 = splat(4u32);
	let t5 = t4 * x1;
	let t6 = t3 + t5;
	let t7: R<2> = lo(t6);
	let t8 = t1 + cat_w(t7, Z2);
	res = lda_u32(t8, live);
	return res;
}

/// `wv_doc`.
pub(super) unsafe fn iddf31b00df11b380(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8) -> [[u8; 168]; 8] {
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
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
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i09ae6b003498f218(l, lid0, live, t10, t9);
	let t12 = t0 * x2;
	let t13 = splat(4u32);
	let t14 = t12 + t13;
	let t15 = t0 * t14;
	let t16 = t5 + t15;
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19 = t0 * x2;
	let t20 = splat(2u32);
	let t21 = t19 + t20;
	let t22 = t0 * t21;
	let t23 = t5 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<2> = lo(t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i09ae6b003498f218(l, lid0, live, t27, t26);
	let t29 = t0 * x2;
	let t30 = splat(6u32);
	let t31 = t29 + t30;
	let t32 = t0 * t31;
	let t33 = t5 + t32;
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36 = t0 * x2;
	let t37 = splat(7u32);
	let t38 = t36 + t37;
	let t39 = t0 * t38;
	let t40 = t5 + t39;
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43 = t0 * x2;
	let t44 = splat(3u32);
	let t45 = t43 + t44;
	let t46 = t0 * t45;
	let t47 = t5 + t46;
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<2> = lo(t49);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i09ae6b003498f218(l, lid0, live, t51, t50);
	let t53 = icf228d49ee844fbc(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	for j in 0..8 { { res[j] = (((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `ord_place`.
pub(super) unsafe fn ide0d4114c2118a8c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let t4 = splat(x6);
	x7 = t3 * t4;
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<2> = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t8 = splat(x4);
	x8 = t7 * t8;
	let t9: R<2>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(4 * r))));
	} else {
		let mut t11 = Z2;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16 = t0 - x8;
	x10 = x7 + t16;
	let t17 = splat(x3);
	let t18 = t17 - x7;
	let t19 = splat(x6);
	let t20 = clt_r(t18, t19);
	let mut t21 = Z2;
	let t22 = live & t20;
	let t23 = live & !t20;
	{
		let t24 = splat(x3);
		t21 = bsl_r(t22, t24, t21);
	}
	{
		let t25 = splat(x6);
		let t26 = x7 + t25;
		t21 = bsl_r(t23, t26, t21);
	}
	x11 = t21;
	x12 = x7;
	let mut t27 = live;
	loop {
		let t28 = clt_r(x12, x11);
		t27 = t27 & t28;
		if !any(&t27) { break; }
		let mut t29 = Z2;
		let t30 = ceq_r(x12, x8);
		let t31 = t27 & t30;
		if any(&t31) {
			t29 = t29 | t31;
		}
		let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t27[r], live[r]), t29[r])));
		if any(&t32) {
			x13 = x12;
			let t33 = x11 - x12;
			let t34 = splat(x4);
			let t35 = clt_r(t33, t34);
			let mut t36 = Z2;
			let t37 = t32 & t35;
			let t38 = t32 & !t35;
			{
				t36 = bsl_r(t37, x11, t36);
			}
			{
				let t39 = splat(x4);
				let t40 = x12 + t39;
				t36 = bsl_r(t38, t40, t36);
			}
			x14 = t36;
			let mut t41 = t32;
			loop {
				let t42 = clt_r(x13, x14);
				t41 = t41 & t42;
				if !any(&t41) { break; }
				let t43 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t43[r], vdupq_n_s32(-1))));
				let t44 = splat(4u32);
				let t45 = t44 * x15;
				let t46 = splat(x2);
				let t47 = t46 + t45;
				let t48 = ix_on(t41, t47);
				let t49 = ld_u32(x1 as *const u8, t48, 1);
				let t50 = i4826cab66bce2f14(l, lid0, t41, x0, t49, x9);
				let t51 = t41 & t50;
				{
					let t52 = splat(1u32);
					let t53 = x15 + t52;
					x13 = bsl_r(t51, t53, x13);
				}
				let t54 = t41 & !t50;
				{
					x14 = bsl_r(t54, x15, x14);
				}
			}
			let t55 = x13 - x12;
			let t56 = x10 + t55;
			x10 = bsl_r(t32, t56, x10);
		}
		let t57 = t27 & live;
		let t58 = splat(x4);
		let t59 = x12 + t58;
		x12 = bsl_r(t57, t59, x12);
	}
	res = x10;
	return res;
}

/// `enc_word`.
pub(super) unsafe fn ide134e114cb35fee(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<4> {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x25, mut x27, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x41, mut x44, mut x45, mut x46, mut x47, mut x48, mut x51, mut x52, mut x53, mut x54, mut x56, mut x57, mut x58] = [Z2; 36];
	let [mut x12, mut x13, mut x14, mut x15, mut x18, mut x23, mut x24, mut x26, mut x32, mut x33, mut x39, mut x42, mut x43, mut x49, mut x50, mut x55] = [Z4; 16];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x2 + t0;
	let t2 = ix_on(live, t1);
	x7 = ld_u32(x1 as *const u8, t2, 1);
	let t3 = splat(4u32);
	let t4 = x2 + t3;
	let t5 = ix_on(live, t4);
	x8 = ld_u32(x1 as *const u8, t5, 1);
	let t6 = splat(8u32);
	let t7 = x2 + t6;
	let t8 = ix_on(live, t7);
	x9 = ld_u32(x1 as *const u8, t8, 1);
	let t9 = splat(12u32);
	let t10 = x2 + t9;
	let t11 = ix_on(live, t10);
	x10 = ld_u32(x1 as *const u8, t11, 1);
	let t12 = splat(16u32);
	let t13 = x2 + t12;
	let t14 = ix_on(live, t13);
	x11 = ld_u32(x1 as *const u8, t14, 1);
	let t15 = splat(24u32);
	let t16 = x2 + t15;
	let t17 = ix_on(live, t16);
	x12 = ld_u64(x1 as *const u8, t17, 1);
	let t18 = splat(32u32);
	let t19 = x2 + t18;
	let t20 = ix_on(live, t19);
	x13 = ld_u64(x1 as *const u8, t20, 1);
	let t21 = splat(40u32);
	let t22 = x2 + t21;
	let t23 = ix_on(live, t22);
	x14 = ld_u64(x1 as *const u8, t23, 1);
	let t24 = splat64(0u64);
	x15 = t24;
	let t25 = splat(1u32);
	let t26 = ceq_r(x7, t25);
	let t27 = splat(3u32);
	let t28 = ceq_r(x7, t27);
	let t29 = t26 | t28;
	let t30 = live & t29;
	if any(&t30) {
		let t31 = ceq_r(x8, t0);
		let t32 = t30 & t31;
		{
			res = bsl_w(t32, t24, res);
			live = live & !t32;
		}
		let t33 = t30 & live;
		if any(&t33) {
			let t34: R<2>;
			let t35 = bits(&t33);
			if t35.count_ones() <= 2 {
				let t36 = words2(x6);
				let t37 = words2(x8);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = regs2(t38);
			} else {
				t34 = i22bee5024296f742(l, lid0, t33, x6, x8);
			}
			x16 = t34;
			let t41: R<2>;
			let t42 = bits(&t33);
			if t42.count_ones() <= 2 {
				let t43 = words2(x6);
				let t44 = words2(x8);
				let t45 = words2(x9);
				let mut t46 = [0u32; 8];
				let mut t47 = t42;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t43[j], t44[j], t45[j]);
					t46[j] = t48;
				}
				t41 = regs2(t46);
			} else {
				t41 = i4bc1bbeb77100948(l, lid0, t33, x6, x8, x9);
			}
			x17 = t41;
			let mut t49 = t33;
			loop {
				let t50 = clt_r(x16, x17);
				t49 = t49 & t50;
				if !any(&t49) { break; }
				let t51 = iede64ee06fa5a437(l, lid0, t49, x0b, x0i, x3b, x3i, x16);
				x18 = t51 - x12;
				let t52 = ceq_r(x7, t27);
				let t53 = t49 & t52;
				{
					let t54: R<4>;
					let t55 = bits(&t53);
					if t55.count_ones() <= 2 {
						let t56 = words2(x16);
						let t57 = words4(x13);
						let mut t58 = [0u32; 16];
						let mut t59 = t55;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = i65def697ce86e620(l, lid0, splat(u32::MAX), t56[j], ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64);
							let t61: u64 = t60 as u64;
							t58[j] = t61 as u32;
							t58[8 + j] = (t61 >> 32) as u32;
						}
						t54 = regs4(t58);
					} else {
						t54 = i3a0e1f38775a9b72(l, lid0, t53, x16, x13);
					}
					let t62 = x18 - t54;
					let t63 = t62 - x14;
					x18 = bsl_w(t53, t63, x18);
				}
				let t64: R<2> = lo(x16);
				let t65: R<2> = lo(x8);
				let t66 = cat_w(t64, Z2) * cat_w(t65, Z2);
				let t67: R<4>;
				let t68 = bits(&t49);
				if t68.count_ones() <= 2 {
					let t69 = words4(t66);
					let t70 = words2(x8);
					let t71 = words4(x18);
					let t72 = words2(x6);
					let mut t73 = [0u32; 16];
					let mut t74 = t68;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t69[8 + j] as u64) << 32 | t69[j] as u64, t70[j], (t71[8 + j] as u64) << 32 | t71[j] as u64, t72[j]);
						let t76: u64 = t75;
						t73[j] = t76 as u32;
						t73[8 + j] = (t76 >> 32) as u32;
					}
					t67 = regs4(t73);
				} else {
					t67 = ib55ed740cc84e7d3(l, lid0, t49, t66, x8, x18, x6);
				}
				let t77 = x15 | t67;
				x15 = bsl_w(t49, t77, x15);
				let t78 = t49 & live;
				let t79 = x16 + t25;
				let t80 = x16;
				x16 = t79;
			}
			res = bsl_w(t33, x15, res);
			live = live & !t33;
		}
	}
	if any(&live) {
		let t81 = splat(2u32);
		let t82 = ceq_r(x7, t81);
		let t83 = live & t82;
		if any(&t83) {
			let t84 = ceq_r(x4, t0);
			let mut t85 = Z2;
			let t86 = t83 & t84;
			let t87 = t83 & !t84;
			{
				t85 = bsl_r(t86, x8, t85);
			}
			{
				t85 = bsl_r(t87, x10, t85);
			}
			x19 = t85;
			let t88: R<2>;
			let t89 = bits(&t83);
			if t89.count_ones() <= 2 {
				let t90 = words2(x6);
				let t91 = words2(x19);
				let mut t92 = [0u32; 8];
				let mut t93 = t89;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t90[j], t91[j]);
					t92[j] = t94;
				}
				t88 = regs2(t92);
			} else {
				t88 = i22bee5024296f742(l, lid0, t83, x6, x19);
			}
			x20 = t88;
			let t95: R<2>;
			let t96 = bits(&t83);
			if t96.count_ones() <= 2 {
				let t97 = words2(x6);
				let t98 = words2(x19);
				let t99 = words2(x11);
				let mut t100 = [0u32; 8];
				let mut t101 = t96;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t97[j], t98[j], t99[j]);
					t100[j] = t102;
				}
				t95 = regs2(t100);
			} else {
				t95 = i4bc1bbeb77100948(l, lid0, t83, x6, x19, x11);
			}
			x21 = t95;
			let mut t103 = t83;
			loop {
				let t104 = clt_r(x20, x21);
				t103 = t103 & t104;
				if !any(&t103) { break; }
				x22 = iac14a3d9ca64a888(l, lid0, t103, x0b, x0i, x3b, x3i, x20);
				let t105 = ceq_r(x4, t0);
				let mut t106 = Z4;
				let t107 = t103 & t105;
				let t108 = t103 & !t105;
				if any(&t107) {
					let t109 = iede64ee06fa5a437(l, lid0, t107, x0b, x0i, x3b, x3i, x22);
					let t110 = t109 - x12;
					t106 = bsl_w(t107, t110, t106);
				}
				{
					let t111 = cat_w(lo(x22), Z2);
					t106 = bsl_w(t108, t111, t106);
				}
				x23 = t106;
				let t112: R<2> = lo(x20);
				let t113: R<2> = lo(x19);
				let t114 = cat_w(t112, Z2) * cat_w(t113, Z2);
				let t115: R<4>;
				let t116 = bits(&t103);
				if t116.count_ones() <= 2 {
					let t117 = words4(t114);
					let t118 = words2(x19);
					let t119 = words4(x23);
					let t120 = words2(x6);
					let mut t121 = [0u32; 16];
					let mut t122 = t116;
					while t122 != 0 {
						let j = t122.trailing_zeros() as usize;
						t122 &= t122 - 1;
						let t123 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t117[8 + j] as u64) << 32 | t117[j] as u64, t118[j], (t119[8 + j] as u64) << 32 | t119[j] as u64, t120[j]);
						let t124: u64 = t123;
						t121[j] = t124 as u32;
						t121[8 + j] = (t124 >> 32) as u32;
					}
					t115 = regs4(t121);
				} else {
					t115 = ib55ed740cc84e7d3(l, lid0, t103, t114, x19, x23, x6);
				}
				let t125 = x15 | t115;
				x15 = bsl_w(t103, t125, x15);
				let t126 = t103 & live;
				let t127 = x20 + t25;
				let t128 = x20;
				x20 = t127;
			}
			res = bsl_w(t83, x15, res);
			live = live & !t83;
		}
		if any(&live) {
			let t129 = ceq_r(x7, t3);
			let t130 = live & t129;
			if any(&t130) {
				let t131 = iota(x0i);
				let t132 = ix_on(t130, t131);
				x24 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t132, 184);
				let t133 = addrs_w(x24, t130);
				x25 = x11;
				let t134 = ceq_r(x4, t0);
				let t135 = t130 & t134;
				if any(&t135) {
					let t136: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x6[r])));
					let t137: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x6[r])));
					x26 = cat_w(t136, t137);
					x27 = t0;
					x28 = x25;
					let mut t138 = t135;
					loop {
						let t139 = bits(&t138);
						if t139.count_ones() <= 2 {
							let mut t140 = t139;
							while t140 != 0 {
								let j = t140.trailing_zeros() as usize;
								t140 &= t140 - 1;
								let t141 = words4(x24);
								let mut x24_j: *const u8 = ((t141[8 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8;
								let t142 = words4(x26);
								let mut x26_j: u64 = (t142[8 + j] as u64) << 32 | t142[j] as u64;
								let t143 = words2(x27);
								let mut x27_j: u32 = t143[j];
								let t144 = words2(x28);
								let mut x28_j: u32 = t144[j];
								let t145 = words2(x29);
								let mut x29_j: u32 = t145[j];
								loop {
									if !(x28_j.wrapping_sub(x27_j) > 1u32) { break; }
									x29_j = x27_j.wrapping_add(x28_j).checked_div(2u32).unwrap_or(0);
									if (((x24_j.wrapping_add((((((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x29_j).wrapping_mul((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(48u32)) as u64) as usize) as *const u64).read_unaligned()) <= (x26_j)) {
										x27_j = x29_j;
									} else {
										x28_j = x29_j;
									}
								}
								let mut t146 = words2(x27);
								t146[j] = x27_j as u32;
								x27 = regs2(t146);
								let mut t147 = words2(x28);
								t147[j] = x28_j as u32;
								x28 = regs2(t147);
								let mut t148 = words2(x29);
								t148[j] = x29_j as u32;
								x29 = regs2(t148);
							}
							break;
						}
						let t149 = x28 - x27;
						let t150 = cgt_r(t149, t25);
						t138 = t138 & t150;
						if !any(&t138) { break; }
						let t151 = x27 + x28;
						x29 = R(core::array::from_fn(|r| vshlq_u32(t151[r], vdupq_n_s32(-1))));
						let t152 = iota(x3i);
						let t153 = ix_on(t138, t152);
						let t154 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t153, 32);
						let t155 = ix_on(t138, t152);
						let t156 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t155, 32);
						let t157 = x29 * t156;
						let t158 = t154 + t157;
						let t159 = splat(48u32);
						let t160 = t158 + t159;
						let t161: R<2> = lo(t160);
						let t162 = x24 + cat_w(t161, Z2);
						let t163 = lda_u64(t162, t138);
						let t164 = ge64(x26, t163);
						let t165 = t138 & t164;
						{
							x27 = bsl_r(t165, x29, x27);
						}
						let t166 = t138 & !t164;
						{
							x28 = bsl_r(t166, x29, x28);
						}
					}
					x30 = x27;
					let mut t167 = t135;
					let mut t168 = Z2;
					loop {
						let t169 = clt_r(x30, x25);
						t167 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t167[r], t168[r]), t169[r])));
						if !any(&t167) { break; }
						let mut t170 = Z2;
						let t171 = iota(x3i);
						let t172 = ix_on(t167, t171);
						let t173 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t172, 32);
						let t174 = ix_on(t167, t171);
						let t175 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t174, 32);
						let t176 = x30 * t175;
						x31 = t173 + t176;
						let t177 = splat(48u32);
						let t178 = x31 + t177;
						let t179: R<2> = lo(t178);
						let t180 = x24 + cat_w(t179, Z2);
						x32 = lda_u64(t180, t167);
						let t181 = x26 + splat64(64u64);
						let t182 = ge64(x32, t181);
						let t183 = t167 & t182;
						if any(&t183) {
							t168 = t168 | t183;
						}
						let t184: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t167[r], live[r]), t168[r]), t170[r])));
						if any(&t184) {
							let t185: R<2> = lo(x31);
							let t186 = x24 + cat_w(t185, Z2);
							x33 = lda_u64(t186, t184);
							let t187 = x31 + t6;
							let t188: R<2> = lo(t187);
							let t189 = x24 + cat_w(t188, Z2);
							let t190 = lda_u64(t189, t184);
							let t191 = t190 - x33;
							let t192: R<2>;
							let t193 = bits(&t184);
							if t193.count_ones() <= 2 {
								let t194 = words4(t191);
								let mut t195 = [0u32; 8];
								let mut t196 = t193;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = i5dff316fc1db7073(l, lid0, splat(u32::MAX), (t194[8 + j] as u64) << 32 | t194[j] as u64);
									t195[j] = t197;
								}
								t192 = regs2(t195);
							} else {
								t192 = i69949aa638a9c874(l, lid0, t184, t191);
							}
							x34 = t192;
							let t198 = splat(128u32);
							let t199 = x30 * t198;
							let t200 = x9 - t199;
							let t201: R<2>;
							let t202 = bits(&t184);
							if t202.count_ones() <= 2 {
								let t203 = words2(t200);
								let mut t204 = [0u32; 8];
								let mut t205 = t202;
								while t205 != 0 {
									let j = t205.trailing_zeros() as usize;
									t205 &= t205 - 1;
									let t206 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 128u32, t203[j]);
									t204[j] = t206;
								}
								t201 = regs2(t204);
							} else {
								t201 = i3fbb7c903d16894b(l, lid0, t184, t198, t200);
							}
							x35 = t201;
							let t207 = ceq_r(x34, t0);
							let t208 = t184 & t207;
							if any(&t208) {
								t170 = t170 | t208;
							}
							let t209: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t184[r], live[r]), t168[r]), t170[r])));
							if any(&t209) {
								let t210 = ge64(x32, x26);
								let mut t211 = Z2;
								let t212 = t209 & t210;
								let t213 = t209 & !t210;
								{
									t211 = bsl_r(t212, t0, t211);
								}
								{
									let t214 = x26 - x32;
									let (mut t215xl, mut t215xh, mut t215yl, mut t215yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t215xl.as_mut_ptr().add(0), t214[0]); vst1q_u32(t215xh.as_mut_ptr().add(0), t214[2]); vst1q_u32(t215yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t215yh.as_mut_ptr().add(0), Z);
									vst1q_u32(t215xl.as_mut_ptr().add(4), t214[1]); vst1q_u32(t215xh.as_mut_ptr().add(4), t214[3]); vst1q_u32(t215yl.as_mut_ptr().add(4), x34[1]); vst1q_u32(t215yh.as_mut_ptr().add(4), Z);
									for j in 0..8 { let q = (((t215xh[j] as u64) << 32 | t215xl[j] as u64) as u64).checked_div(((t215yh[j] as u64) << 32 | t215yl[j] as u64) as u64).unwrap_or(0) as u64; t215xl[j] = q as u32; t215xh[j] = (q >> 32) as u32; }
									let t216: R<2> = R([vld1q_u32(t215xl.as_ptr().add(0)), vld1q_u32(t215xl.as_ptr().add(4))]);
									let t217: R<2> = R([vld1q_u32(t215xh.as_ptr().add(0)), vld1q_u32(t215xh.as_ptr().add(4))]);
									let t218 = cat_w(t216, t217);
									let t219: R<2> = lo(t218);
									t211 = bsl_r(t213, t219, t211);
								}
								x36 = t211;
								let t220 = x26 + splat64(63u64);
								let t221 = t220 - x32;
								let (mut t222xl, mut t222xh, mut t222yl, mut t222yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
								vst1q_u32(t222xl.as_mut_ptr().add(0), t221[0]); vst1q_u32(t222xh.as_mut_ptr().add(0), t221[2]); vst1q_u32(t222yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t222yh.as_mut_ptr().add(0), Z);
								vst1q_u32(t222xl.as_mut_ptr().add(4), t221[1]); vst1q_u32(t222xh.as_mut_ptr().add(4), t221[3]); vst1q_u32(t222yl.as_mut_ptr().add(4), x34[1]); vst1q_u32(t222yh.as_mut_ptr().add(4), Z);
								for j in 0..8 { let q = (((t222xh[j] as u64) << 32 | t222xl[j] as u64) as u64).checked_div(((t222yh[j] as u64) << 32 | t222yl[j] as u64) as u64).unwrap_or(0) as u64; t222xl[j] = q as u32; t222xh[j] = (q >> 32) as u32; }
								let t223: R<2> = R([vld1q_u32(t222xl.as_ptr().add(0)), vld1q_u32(t222xl.as_ptr().add(4))]);
								let t224: R<2> = R([vld1q_u32(t222xh.as_ptr().add(0)), vld1q_u32(t222xh.as_ptr().add(4))]);
								let t225 = cat_w(t223, t224);
								let t226: R<2> = lo(t225);
								let t227 = t226 + t25;
								let t228: R<2>;
								let t229 = bits(&t209);
								if t229.count_ones() <= 2 {
									let t230 = words2(x35);
									let t231 = words2(t227);
									let mut t232 = [0u32; 8];
									let mut t233 = t229;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), t230[j], t231[j]);
										t232[j] = t234;
									}
									t228 = regs2(t232);
								} else {
									t228 = i3fbb7c903d16894b(l, lid0, t209, x35, t227);
								}
								x37 = t228;
								let t235 = x26 + splat64(63u64);
								let t236 = lt64(t235, x32);
								let t237 = t209 & t236;
								{
									x37 = bsl_r(t237, t0, x37);
								}
								x38 = x36;
								let mut t238 = t209;
								loop {
									let t239 = clt_r(x38, x37);
									t238 = t238 & t239;
									if !any(&t238) { break; }
									let t240 = x30 * t198;
									let t241 = t240 + x38;
									let t242 = iede64ee06fa5a437(l, lid0, t238, x0b, x0i, x3b, x3i, t241);
									x39 = t242 - x33;
									let t243: R<2> = lo(x38);
									let t244: R<2> = lo(x34);
									let t245 = cat_w(t243, Z2) * cat_w(t244, Z2);
									let t246 = x32 + t245;
									let t247: R<4>;
									let t248 = bits(&t238);
									if t248.count_ones() <= 2 {
										let t249 = words4(t246);
										let t250 = words2(x34);
										let t251 = words4(x39);
										let t252 = words2(x6);
										let mut t253 = [0u32; 16];
										let mut t254 = t248;
										while t254 != 0 {
											let j = t254.trailing_zeros() as usize;
											t254 &= t254 - 1;
											let t255 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t249[8 + j] as u64) << 32 | t249[j] as u64, t250[j], (t251[8 + j] as u64) << 32 | t251[j] as u64, t252[j]);
											let t256: u64 = t255;
											t253[j] = t256 as u32;
											t253[8 + j] = (t256 >> 32) as u32;
										}
										t247 = regs4(t253);
									} else {
										t247 = ib55ed740cc84e7d3(l, lid0, t238, t246, x34, x39, x6);
									}
									let t257 = x15 | t247;
									x15 = bsl_w(t238, t257, x15);
									let t258 = t238 & live;
									let t259 = x38;
									x38 = x38 - t258;
								}
							}
						}
						let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t167[r], live[r]), t168[r])));
						let t261 = x30;
						x30 = x30 - t260;
					}
					res = bsl_w(t135, x15, res);
					live = live & !t135;
				}
				let t262 = t130 & live;
				if any(&t262) {
					let t263 = cgt_r(x8, t0);
					let t264 = t262 & t263;
					if any(&t264) {
						let t265: R<2>;
						let t266 = bits(&t264);
						if t266.count_ones() <= 2 {
							let t267 = words2(x6);
							let t268 = words2(x8);
							let mut t269 = [0u32; 8];
							let mut t270 = t266;
							while t270 != 0 {
								let j = t270.trailing_zeros() as usize;
								t270 &= t270 - 1;
								let t271 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t267[j], t268[j]);
								t269[j] = t271;
							}
							t265 = regs2(t269);
						} else {
							t265 = i22bee5024296f742(l, lid0, t264, x6, x8);
						}
						x40 = t265;
						let t272: R<2>;
						let t273 = bits(&t264);
						if t273.count_ones() <= 2 {
							let t274 = words2(x6);
							let t275 = words2(x8);
							let t276 = words2(x25);
							let mut t277 = [0u32; 8];
							let mut t278 = t273;
							while t278 != 0 {
								let j = t278.trailing_zeros() as usize;
								t278 &= t278 - 1;
								let t279 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t274[j], t275[j], t276[j]);
								t277[j] = t279;
							}
							t272 = regs2(t277);
						} else {
							t272 = i4bc1bbeb77100948(l, lid0, t264, x6, x8, x25);
						}
						x41 = t272;
						let mut t280 = t264;
						loop {
							let t281 = clt_r(x40, x41);
							t280 = t280 & t281;
							if !any(&t280) { break; }
							let t282: R<2> = lo(x40);
							let t283: R<2> = lo(x8);
							let t284 = cat_w(t282, Z2) * cat_w(t283, Z2);
							let t285 = iota(x3i);
							let t286 = ix_on(t280, t285);
							let t287 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t286, 32);
							let t288 = ix_on(t280, t285);
							let t289 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t288, 32);
							let t290 = x40 * t289;
							let t291 = t287 + t290;
							let t292: R<2> = lo(t291);
							let t293 = x24 + cat_w(t292, Z2);
							let t294 = lda_u64(t293, t280);
							let t295 = t294 - x12;
							let t296: R<4>;
							let t297 = bits(&t280);
							if t297.count_ones() <= 2 {
								let t298 = words4(t284);
								let t299 = words2(x8);
								let t300 = words4(t295);
								let t301 = words2(x6);
								let mut t302 = [0u32; 16];
								let mut t303 = t297;
								while t303 != 0 {
									let j = t303.trailing_zeros() as usize;
									t303 &= t303 - 1;
									let t304 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t298[8 + j] as u64) << 32 | t298[j] as u64, t299[j], (t300[8 + j] as u64) << 32 | t300[j] as u64, t301[j]);
									let t305: u64 = t304;
									t302[j] = t305 as u32;
									t302[8 + j] = (t305 >> 32) as u32;
								}
								t296 = regs4(t302);
							} else {
								t296 = ib55ed740cc84e7d3(l, lid0, t280, t284, x8, t295, x6);
							}
							let t306 = x15 | t296;
							x15 = bsl_w(t280, t306, x15);
							let t307 = t280 & live;
							let t308 = x40 + t25;
							let t309 = x40;
							x40 = t308;
						}
					}
					let t310: R<4>;
					let t311 = bits(&t262);
					if t311.count_ones() <= 2 {
						let t312 = words2(x25);
						let t313 = words2(x8);
						let mut t314 = [0u32; 16];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = ic5274842bcb4f6c2(l, lid0, splat(u32::MAX), (t312[j] as usize).wrapping_mul(1) as u64, t313[j]);
							let t317: u64 = t316;
							t314[j] = t317 as u32;
							t314[8 + j] = (t317 >> 32) as u32;
						}
						t310 = regs4(t314);
					} else {
						let t318 = cat_w(lo(x25), Z2);
						t310 = i7a07396f215cbf07(l, lid0, t262, t318, x8);
					}
					x42 = t310 * splat64(64u64);
					let t319: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x6[r])));
					let t320: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x6[r])));
					x43 = cat_w(t319, t320);
					let t321 = x43 + splat64(64u64);
					let t322 = ge64(x42, t321);
					let t323 = t262 & t322;
					{
						res = bsl_w(t323, x15, res);
						live = live & !t323;
					}
					let t324 = t262 & live;
					if any(&t324) {
						let t325 = lt64(x42, x43);
						let mut t326 = Z2;
						let t327 = t324 & t325;
						let t328 = t324 & !t325;
						{
							let t329 = x43 - x42;
							let (mut t330xl, mut t330xh, mut t330yl, mut t330yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t330xl.as_mut_ptr().add(0), t329[0]); vst1q_u32(t330xh.as_mut_ptr().add(0), t329[2]); vst1q_u32(t330yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t330yh.as_mut_ptr().add(0), Z);
							vst1q_u32(t330xl.as_mut_ptr().add(4), t329[1]); vst1q_u32(t330xh.as_mut_ptr().add(4), t329[3]); vst1q_u32(t330yl.as_mut_ptr().add(4), x10[1]); vst1q_u32(t330yh.as_mut_ptr().add(4), Z);
							for j in 0..8 { let q = (((t330xh[j] as u64) << 32 | t330xl[j] as u64) as u64).checked_div(((t330yh[j] as u64) << 32 | t330yl[j] as u64) as u64).unwrap_or(0) as u64; t330xl[j] = q as u32; t330xh[j] = (q >> 32) as u32; }
							let t331: R<2> = R([vld1q_u32(t330xl.as_ptr().add(0)), vld1q_u32(t330xl.as_ptr().add(4))]);
							let t332: R<2> = R([vld1q_u32(t330xh.as_ptr().add(0)), vld1q_u32(t330xh.as_ptr().add(4))]);
							let t333 = cat_w(t331, t332);
							let t334: R<2> = lo(t333);
							t326 = bsl_r(t327, t334, t326);
						}
						{
							t326 = bsl_r(t328, t0, t326);
						}
						x44 = t326;
						let t335 = x43 + splat64(63u64);
						let t336 = t335 - x42;
						let (mut t337xl, mut t337xh, mut t337yl, mut t337yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t337xl.as_mut_ptr().add(0), t336[0]); vst1q_u32(t337xh.as_mut_ptr().add(0), t336[2]); vst1q_u32(t337yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t337yh.as_mut_ptr().add(0), Z);
						vst1q_u32(t337xl.as_mut_ptr().add(4), t336[1]); vst1q_u32(t337xh.as_mut_ptr().add(4), t336[3]); vst1q_u32(t337yl.as_mut_ptr().add(4), x10[1]); vst1q_u32(t337yh.as_mut_ptr().add(4), Z);
						for j in 0..8 { let q = (((t337xh[j] as u64) << 32 | t337xl[j] as u64) as u64).checked_div(((t337yh[j] as u64) << 32 | t337yl[j] as u64) as u64).unwrap_or(0) as u64; t337xl[j] = q as u32; t337xh[j] = (q >> 32) as u32; }
						let t338: R<2> = R([vld1q_u32(t337xl.as_ptr().add(0)), vld1q_u32(t337xl.as_ptr().add(4))]);
						let t339: R<2> = R([vld1q_u32(t337xh.as_ptr().add(0)), vld1q_u32(t337xh.as_ptr().add(4))]);
						let t340 = cat_w(t338, t339);
						let t341: R<2> = lo(t340);
						let t342 = t341 + t25;
						let t343: R<2>;
						let t344 = bits(&t324);
						if t344.count_ones() <= 2 {
							let t345 = words2(x25);
							let t346 = words2(t342);
							let mut t347 = [0u32; 8];
							let mut t348 = t344;
							while t348 != 0 {
								let j = t348.trailing_zeros() as usize;
								t348 &= t348 - 1;
								let t349 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), t345[j], t346[j]);
								t347[j] = t349;
							}
							t343 = regs2(t347);
						} else {
							t343 = i3fbb7c903d16894b(l, lid0, t324, x25, t342);
						}
						x45 = t343;
						x46 = x44;
						let mut t350 = t324;
						loop {
							let t351 = clt_r(x46, x45);
							t350 = t350 & t351;
							if !any(&t350) { break; }
							let t352 = iota(x3i);
							let t353 = ix_on(t350, t352);
							let t354 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t353, 32);
							let t355 = ix_on(t350, t352);
							let t356 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t355, 32);
							let t357 = x46 * t356;
							x47 = t354 + t357;
							let t358 = x47 + t6;
							let t359: R<2> = lo(t358);
							let t360 = x24 + cat_w(t359, Z2);
							let t361 = lda_u64(t360, t350);
							let t362: R<2> = lo(x47);
							let t363 = x24 + cat_w(t362, Z2);
							let t364 = lda_u64(t363, t350);
							let t365 = t361 - t364;
							let t366: R<2>;
							let t367 = bits(&t350);
							if t367.count_ones() <= 2 {
								let t368 = words4(t365);
								let mut t369 = [0u32; 8];
								let mut t370 = t367;
								while t370 != 0 {
									let j = t370.trailing_zeros() as usize;
									t370 &= t370 - 1;
									let t371 = i5dff316fc1db7073(l, lid0, splat(u32::MAX), (t368[8 + j] as u64) << 32 | t368[j] as u64);
									t369[j] = t371;
								}
								t366 = regs2(t369);
							} else {
								t366 = i69949aa638a9c874(l, lid0, t350, t365);
							}
							x48 = t366;
							let t372 = splat(48u32);
							let t373 = x47 + t372;
							let t374: R<2> = lo(t373);
							let t375 = x24 + cat_w(t374, Z2);
							let t376 = lda_u64(t375, t350);
							let t377 = shl64(t376, 7u64 as u32);
							let t378: R<2> = lo(x48);
							x49 = t377 | cat_w(t378, Z2);
							let t379: R<2> = lo(x46);
							let t380: R<2> = lo(x10);
							let t381 = cat_w(t379, Z2) * cat_w(t380, Z2);
							let t382 = x42 + t381;
							let t383: R<4>;
							let t384 = bits(&t350);
							if t384.count_ones() <= 2 {
								let t385 = words4(t382);
								let t386 = words2(x10);
								let t387 = words4(x49);
								let t388 = words2(x6);
								let mut t389 = [0u32; 16];
								let mut t390 = t384;
								while t390 != 0 {
									let j = t390.trailing_zeros() as usize;
									t390 &= t390 - 1;
									let t391 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t385[8 + j] as u64) << 32 | t385[j] as u64, t386[j], (t387[8 + j] as u64) << 32 | t387[j] as u64, t388[j]);
									let t392: u64 = t391;
									t389[j] = t392 as u32;
									t389[8 + j] = (t392 >> 32) as u32;
								}
								t383 = regs4(t389);
							} else {
								t383 = ib55ed740cc84e7d3(l, lid0, t350, t382, x10, x49, x6);
							}
							let t393 = x15 | t383;
							x15 = bsl_w(t350, t393, x15);
							let t394 = t350 & live;
							let t395 = x46 + t25;
							let t396 = x46;
							x46 = t395;
						}
						res = bsl_w(t324, x15, res);
						live = live & !t324;
					}
				}
			}
			if any(&live) {
				let t397 = splat(5u32);
				let t398 = ceq_r(x7, t397);
				let t399 = live & t398;
				if any(&t399) {
					let t400 = iota(x0i);
					let t401 = ix_on(t399, t400);
					let t402 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t401, 184);
					let t403 = ix_on(t399, t400);
					let t404 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(56u64 as usize) as *const u8, t403, 184);
					let t405: R<2> = lo(t404);
					let t406 = t402 + cat_w(t405, Z2);
					let t407 = t6 * x5;
					let t408 = ix_on(t399, t400);
					let t409 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t408, 184);
					let t410 = t407 * t409;
					let t411: R<2> = lo(t410);
					x50 = t406 + cat_w(t411, Z2);
					let t412 = addrs_w(x50, t399);
					let t413 = ceq_r(x4, t25);
					let t414 = t399 & t413;
					if any(&t414) {
						let t415: R<2>;
						let t416 = bits(&t414);
						if t416.count_ones() <= 2 {
							let t417 = words2(x6);
							let t418 = words2(x8);
							let mut t419 = [0u32; 8];
							let mut t420 = t416;
							while t420 != 0 {
								let j = t420.trailing_zeros() as usize;
								t420 &= t420 - 1;
								let t421 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t417[j], t418[j]);
								t419[j] = t421;
							}
							t415 = regs2(t419);
						} else {
							t415 = i22bee5024296f742(l, lid0, t414, x6, x8);
						}
						x51 = t415;
						let t422: R<2>;
						let t423 = bits(&t414);
						if t423.count_ones() <= 2 {
							let t424 = words2(x6);
							let t425 = words2(x8);
							let t426 = words2(x11);
							let mut t427 = [0u32; 8];
							let mut t428 = t423;
							while t428 != 0 {
								let j = t428.trailing_zeros() as usize;
								t428 &= t428 - 1;
								let t429 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t424[j], t425[j], t426[j]);
								t427[j] = t429;
							}
							t422 = regs2(t427);
						} else {
							t422 = i4bc1bbeb77100948(l, lid0, t414, x6, x8, x11);
						}
						x52 = t422;
						let mut t430 = t414;
						loop {
							let t431 = clt_r(x51, x52);
							t430 = t430 & t431;
							if !any(&t430) { break; }
							let t432: R<2> = lo(x51);
							let t433: R<2> = lo(x8);
							let t434 = cat_w(t432, Z2) * cat_w(t433, Z2);
							let t435 = t6 * x51;
							let t436: R<2> = lo(t435);
							let t437 = x50 + cat_w(t436, Z2);
							let t438 = lda_u64(t437, t430);
							let t439 = t438 - x12;
							let t440: R<4>;
							let t441 = bits(&t430);
							if t441.count_ones() <= 2 {
								let t442 = words4(t434);
								let t443 = words2(x8);
								let t444 = words4(t439);
								let t445 = words2(x6);
								let mut t446 = [0u32; 16];
								let mut t447 = t441;
								while t447 != 0 {
									let j = t447.trailing_zeros() as usize;
									t447 &= t447 - 1;
									let t448 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t442[8 + j] as u64) << 32 | t442[j] as u64, t443[j], (t444[8 + j] as u64) << 32 | t444[j] as u64, t445[j]);
									let t449: u64 = t448;
									t446[j] = t449 as u32;
									t446[8 + j] = (t449 >> 32) as u32;
								}
								t440 = regs4(t446);
							} else {
								t440 = ib55ed740cc84e7d3(l, lid0, t430, t434, x8, t439, x6);
							}
							let t450 = x15 | t440;
							x15 = bsl_w(t430, t450, x15);
							let t451 = t430 & live;
							let t452 = x51 + t25;
							let t453 = x51;
							x51 = t452;
						}
						res = bsl_w(t414, x15, res);
						live = live & !t414;
					}
					let t454 = t399 & live;
					if any(&t454) {
						let t455: R<2>;
						let t456 = bits(&t454);
						if t456.count_ones() <= 2 {
							let t457 = words2(x6);
							let t458 = words2(x10);
							let mut t459 = [0u32; 8];
							let mut t460 = t456;
							while t460 != 0 {
								let j = t460.trailing_zeros() as usize;
								t460 &= t460 - 1;
								let t461 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t457[j], t458[j]);
								t459[j] = t461;
							}
							t455 = regs2(t459);
						} else {
							t455 = i22bee5024296f742(l, lid0, t454, x6, x10);
						}
						x53 = t455;
						let t462: R<2>;
						let t463 = bits(&t454);
						if t463.count_ones() <= 2 {
							let t464 = words2(x6);
							let t465 = words2(x10);
							let t466 = words2(x9);
							let mut t467 = [0u32; 8];
							let mut t468 = t463;
							while t468 != 0 {
								let j = t468.trailing_zeros() as usize;
								t468 &= t468 - 1;
								let t469 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t464[j], t465[j], t466[j]);
								t467[j] = t469;
							}
							t462 = regs2(t467);
						} else {
							t462 = i4bc1bbeb77100948(l, lid0, t454, x6, x10, x9);
						}
						x54 = t462;
						let mut t470 = t454;
						loop {
							let t471 = clt_r(x53, x54);
							t470 = t470 & t471;
							if !any(&t470) { break; }
							x55 = iede64ee06fa5a437(l, lid0, t470, x0b, x0i, x3b, x3i, x53);
							x56 = t0;
							x57 = x11;
							let mut t472 = t470;
							loop {
								let t473 = bits(&t472);
								if t473.count_ones() <= 2 {
									let mut t474 = t473;
									while t474 != 0 {
										let j = t474.trailing_zeros() as usize;
										t474 &= t474 - 1;
										let t475 = words4(x50);
										let mut x50_j: *const u8 = ((t475[8 + j] as u64) << 32 | t475[j] as u64) as usize as *const u8;
										let t476 = words4(x55);
										let mut x55_j: i64 = ((t476[8 + j] as u64) << 32 | t476[j] as u64) as i64;
										let t477 = words2(x56);
										let mut x56_j: u32 = t477[j];
										let t478 = words2(x57);
										let mut x57_j: u32 = t478[j];
										let t479 = words2(x58);
										let mut x58_j: u32 = t479[j];
										loop {
											if !(x56_j < x57_j) { break; }
											x58_j = x56_j.wrapping_add(x57_j).checked_div(2u32).unwrap_or(0);
											if (((x50_j.wrapping_add((((8u32).wrapping_mul(x58_j)) as u64) as usize) as *const i64).read_unaligned()) < (x55_j)) {
												x56_j = x58_j.wrapping_add(1u32);
											} else {
												x57_j = x58_j;
											}
										}
										let mut t480 = words2(x56);
										t480[j] = x56_j as u32;
										x56 = regs2(t480);
										let mut t481 = words2(x57);
										t481[j] = x57_j as u32;
										x57 = regs2(t481);
										let mut t482 = words2(x58);
										t482[j] = x58_j as u32;
										x58 = regs2(t482);
									}
									break;
								}
								let t483 = clt_r(x56, x57);
								t472 = t472 & t483;
								if !any(&t472) { break; }
								let t484 = x56 + x57;
								x58 = R(core::array::from_fn(|r| vshlq_u32(t484[r], vdupq_n_s32(-1))));
								let t485 = t6 * x58;
								let t486: R<2> = lo(t485);
								let t487 = x50 + cat_w(t486, Z2);
								let t488 = lda_u64(t487, t472);
								let t489 = lt64s(t488, x55);
								let t490 = t472 & t489;
								{
									let t491 = x58 + t25;
									x56 = bsl_r(t490, t491, x56);
								}
								let t492 = t472 & !t489;
								{
									x57 = bsl_r(t492, x58, x57);
								}
							}
							let t493: R<2> = lo(x53);
							let t494: R<2> = lo(x10);
							let t495 = cat_w(t493, Z2) * cat_w(t494, Z2);
							let t496: R<4>;
							let t497 = bits(&t470);
							if t497.count_ones() <= 2 {
								let t498 = words4(t495);
								let t499 = words2(x10);
								let t500 = words2(x56);
								let t501 = words2(x6);
								let mut t502 = [0u32; 16];
								let mut t503 = t497;
								while t503 != 0 {
									let j = t503.trailing_zeros() as usize;
									t503 &= t503 - 1;
									let t504 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t498[8 + j] as u64) << 32 | t498[j] as u64, t499[j], (t500[j] as usize).wrapping_mul(1) as u64, t501[j]);
									let t505: u64 = t504;
									t502[j] = t505 as u32;
									t502[8 + j] = (t505 >> 32) as u32;
								}
								t496 = regs4(t502);
							} else {
								let t506 = cat_w(lo(x56), Z2);
								t496 = ib55ed740cc84e7d3(l, lid0, t470, t495, x10, t506, x6);
							}
							let t507 = x15 | t496;
							x15 = bsl_w(t470, t507, x15);
							let t508 = t470 & live;
							let t509 = x53 + t25;
							let t510 = x53;
							x53 = t509;
						}
						res = bsl_w(t454, x15, res);
						live = live & !t454;
					}
				}
				if any(&live) {
					res = bsl_w(live, t24, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `packed_get`.
pub(super) unsafe fn ide535b85c8040910(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x6 = Z2;
	let [mut x3, mut x4, mut x5, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i22ce7e368ed25e52(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = icf7fba870d0e9c63(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i22ce7e368ed25e52(l, lid0, live, x0, t4);
	x4 = icf7fba870d0e9c63(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = i1f97cc149e811899(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12 = ceq_r(x6, t4);
	let t13 = t12 & live;
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = i1f97cc149e811899(l, lid0, live, t14, x1);
	let t17: R<2> = lo(x6);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<2> = lo(x6);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<2> = lo(x6);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `wave_source_count_items_inner`.
pub(super) unsafe fn ide580c2ae4a3fba6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = i5e985ed3fe41e709(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e985ed3fe41e709(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_stats_items_n`.
pub(super) unsafe fn ide688ee76ed5a76f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = ida000c8729f43f2f(l, lid0, live, t0.as_ptr(), x8);
		t4 = i3985493897ff55d0(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `merge_count_items_n`.
pub(super) unsafe fn idefcb5e6a217a187(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `is_delta`.
pub(super) unsafe fn idf1bf0d3e4699a50(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = ceq_r(t1, t2);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn idf479d7f8e343e6f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ifc56bd0ba8570b03(l, lid0, live, x0, x1, x2);
	let t1 = i73e42819266dde6d(l, lid0, live, x0, t0);
	res = i984a72e320e63482(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `consolidate_enckeys_inner`.
pub(super) unsafe fn idf9831dd5427e07d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ieca51bb6970e45be(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i917bab49f9923772(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `desc_row`.
pub(super) unsafe fn idfa1a83c27d7ed48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `merge_header_items_n`.
#[inline]
pub(super) unsafe fn idfc176ee4725f05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_seal_items_n`.
pub(super) unsafe fn idfc1a3d9a1232958(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `text_next`.
pub(super) unsafe fn idfd99ab8a85b85a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = live & t1;
	{
		let t3 = Z2;
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t5 = splat(1u32);
		let t6 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[r])));
		let t11 = live & t10;
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = Z2;
				let t20 = t16 & t18;
				let t21 = t16 & !t18;
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = Z2;
					let t26 = t21 & t24;
					let t27 = t21 & !t24;
					{
						let t28 = splat(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
				let t34 = t32 & t33;
				t30 = t30 & t34;
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t36 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t40 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t39;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t41 = t30 & live;
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = live & !t11;
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
			let t44 = live & t43;
			if any(&t44) {
				let t45 = iccbc0c3bac0a0114(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = live & !t44;
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r])));
				let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r])));
				let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r])));
				let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r])));
				let t54: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r])));
				let t55: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r])));
				let t56 = t55;
				't57: {
					let t58: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z))));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = iccbc0c3bac0a0114(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = live & !t58;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1)))));
					if any(&t61) {
						let t62 = iccbc0c3bac0a0114(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = live & !t61;
					}
					let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2)))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = iccbc0c3bac0a0114(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = live & !t63;
					}
					let t66: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3)))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = iccbc0c3bac0a0114(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = live & !t66;
					}
					let t69: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4)))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = iccbc0c3bac0a0114(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = live & !t69;
					}
					let t72: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5)))));
					if any(&t72) {
						let t73 = id4ed996bcf8583a1(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = Z2;
						let t77 = t72 & t75;
						let t78 = t72 & !t75;
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = iccbc0c3bac0a0114(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = live & !t72;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6)))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t82 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t5;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t83 = iccbc0c3bac0a0114(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = live & !t80;
					}
				}
			}
		}
	}
	res
}

/// `own_live`.
pub(super) unsafe fn idff13c028d62abc8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i3ce62223eb65716c(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ib9ad02f920ed03d6(l, lid0, t4, x0, x6);
			let t7 = ib725cf0252bc0c4d(l, lid0, t4, t6.as_ptr(), x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				x6 = splat((t6.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
			}
			let t11 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t12, res);
			live = live & !live;
		}
	}
	res
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn idffe825b81b7c7dd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ifb775c7899067a58(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn ie00bdf17a9f084ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ib08d0af99551e023(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `anti_rows_anti_items_inner`.
pub(super) unsafe fn ie01ec6f54b396446(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = i6174a72d52e355fc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6174a72d52e355fc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `side_b`.
pub(super) unsafe fn ie0aca342e0e9e438(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `docs_seal`.
#[inline]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `ranged_get`.
pub(super) unsafe fn ie0e2c73980546bd8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = t17 & live;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		res = i1f97cc149e811899(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24 = t23 * x5;
	let t25 = splat(64u32);
	let t26 = t24 * t25;
	let t27: R<2> = lo(t26);
	let t28 = x4 + cat_w(t27, Z2);
	x7 = i1f97cc149e811899(l, lid0, live, t28, x6);
	let t29 = t23 * x5;
	let t30 = t29 + t16;
	let t31 = t30 * t25;
	let t32: R<2> = lo(t31);
	let t33 = x4 + cat_w(t32, Z2);
	x8 = i1f97cc149e811899(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<2> = lo(t36);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `span_at`.
#[inline]
pub(super) unsafe fn ie0ed307f4b175115(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `order_seal_items_inner`.
pub(super) unsafe fn ie0ffcd294ecf4f39(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = idfc1a3d9a1232958(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idfc1a3d9a1232958(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

