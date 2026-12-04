//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_enc`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia219746c9a5b6bb0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x9: [R<2>; 6] = [Z2; 6];
	let mut x10: [R<2>; 6] = [Z2; 6];
	let mut x11: [R<2>; 6] = [Z2; 6];
	let mut x12: [R<2>; 6] = [Z2; 6];
	let mut x13: [R<2>; 6] = [Z2; 6];
	let mut x14: [R<2>; 6] = [Z2; 6];
	let mut x16: [R<2>; 6] = [Z2; 6];
	let mut x15: [R<2>; 6] = [Z2; 6];
	let mut x17: [R<2>; 6] = [Z2; 6];
	let mut x18: [R<1>; 6] = [Z1; 6];
	let mut x5: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x23, mut x24, mut x28, mut x38] = [Z1; 10];
	let [mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x29, mut x30, mut x31, mut x33, mut x35_0, mut x36_0, mut x35_8, mut x36_8] = [Z2; 14];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 192);
	x4 = i0663a20dba79e2e6(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t9, x2);
	let t10 = Z1;
	let t11: R<1> = R([vceqq_u32(x4[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 192);
		let t15 = splat(2u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		let mut t17 = Z1;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat(128u32);
			let t21: R<1> = R([vmulq_u32(x3[0], t20[0])]);
			let t22: R<1> = R([vshlq_u32(t21[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
			t17 = R([vbslq_u32(t18[0], t22[0], t17[0])]);
		}
		{
			t17 = R([vbslq_u32(t19[0], t10[0], t17[0])]);
		}
		let t23 = if80fce03cd422c47(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x2, t10, t17);
		let t24 = splat(128u32);
		let t25: R<1> = R([vmulq_u32(x3[0], t24[0])]);
		let t26 = iota(0u32);
		let t27 = ix_on(live, t26);
		let t28 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 32);
		x6 = R([vsubq_u32(t25[0], t28[0])]);
		let t29 = ix_on(live, t26);
		let t30 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t29, 32);
		let t31: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		x7 = i64966da535ac2d9c(l, lid0, live, t30, t31);
		let t32 = splat(6u32);
		x8 = R([vceqq_u32(x4[0], t32[0])]);
		x19 = id160957a9f8a9113(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = ib7b1bb85d32fbcad(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36: R<1> = R([vsubq_u32(t34[0], t35[0])]);
		x21 = id160957a9f8a9113(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39: R<1> = R([vsubq_u32(t38[0], t35[0])]);
		x22 = ib7b1bb85d32fbcad(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = R([vcgtq_u32(x6[0], t10[0])]);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z2;
		let t41: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t42: R<1> = R([vbicq_u32(live[0], x23[0])]);
		if any(&t41) {
			let t43: R<1> = R([vsubq_u32(x6[0], t35[0])]);
			let t44 = id160957a9f8a9113(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
			t40 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], t40[r])));
		}
		{
			let t45 = splat64(0i64 as u64);
			t40 = R(core::array::from_fn(|r| vbslq_u32(t42[0], t45[r], t40[r])));
		}
		x25 = t40;
		let mut t46 = Z2;
		let t47: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t48: R<1> = R([vbicq_u32(live[0], x23[0])]);
		if any(&t47) {
			let t49: R<1> = R([vsubq_u32(x6[0], t35[0])]);
			let t50 = ib7b1bb85d32fbcad(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
			t46 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t50[r], t46[r])));
		}
		{
			let t51 = splat64(0i64 as u64);
			t46 = R(core::array::from_fn(|r| vbslq_u32(t48[0], t51[r], t46[r])));
		}
		x26 = t46;
		x27 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x27);
			let t54: R<1> = R([vcltq_u32(t53[0], x4[0])]);
			t52 = R([vandq_u32(t52[0], t54[0])]);
			if !any(&t52) { break; }
			let t55: R<2>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = core::mem::transmute::<[u32; 16], R<2>>(t59);
			} else {
				let t63 = splat(x27);
				t55 = ie95de5869cc4d87b(l, lid0, t52, t63, x19, x20);
			}
			let t64 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t64] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t55[r], x9[t64][r])));
			let t65 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t66: R<2>;
			let t67 = bits(&t52);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x21);
				let t69 = core::mem::transmute::<R<2>, [u32; 16]>(x22);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = core::mem::transmute::<[u32; 16], R<2>>(t70);
			} else {
				let t74 = splat(x27);
				t66 = ie95de5869cc4d87b(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<2>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = core::mem::transmute::<R<2>, [u32; 16]>(x9[t65]);
				let t80 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
				let t81 = core::mem::transmute::<R<1>, [u32; 8]>(t76);
				let mut t82 = [0u32; 16];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = i477b64830f37bf10(l, lid0, splat(u32::MAX), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[8 + j] = (t85 >> 32) as u32;
				}
				t77 = core::mem::transmute::<[u32; 16], R<2>>(t82);
			} else {
				t77 = i8173a8c2b63de0e2(l, lid0, t52, x9[t65], t66, t76);
			}
			let t86 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x10[t86] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t77[r], x10[t86][r])));
			let t87 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t88 = splat64(9223372036854775807i64 as u64);
			x11[t87] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t88[r], x11[t87][r])));
			let t89 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t90 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x12[t89] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t90[r], x12[t89][r])));
			let t91: R<2>;
			let t92 = bits(&t52);
			if t92.count_ones() <= 2 {
				let t93 = core::mem::transmute::<R<2>, [u32; 16]>(x25);
				let t94 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
				let mut t95 = [0u32; 16];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t91 = core::mem::transmute::<[u32; 16], R<2>>(t95);
			} else {
				let t99 = splat(x27);
				t91 = ie95de5869cc4d87b(l, lid0, t52, t99, x25, x26);
			}
			let t100 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x13[t100] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t91[r], x13[t100][r])));
			let t101 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t102 = splat64(!0u64);
			x14[t101] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t102[r], x14[t101][r])));
			let t103 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t104 = splat64(9223372036854775807i64 as u64);
			x16[t103] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t104[r], x16[t103][r])));
			let t105 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t106 = splat64(0u64);
			x15[t105] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t106[r], x15[t105][r])));
			let t107 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t108 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x17[t107] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t108[r], x17[t107][r])));
			let t109 = (x27 as u64).wrapping_mul(4u64) as usize / 4;
			x18[t109] = R([vbslq_u32(t52[0], t10[0], x18[t109][0])]);
			let t110: R<1> = R([vandq_u32(t52[0], live[0])]);
			let t111 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		x28 = x6;
		let mut t112 = live;
		loop {
			let t113: R<1> = R([vcltq_u32(x28[0], x7[0])]);
			t112 = R([vandq_u32(t112[0], t113[0])]);
			if !any(&t112) { break; }
			x29 = id160957a9f8a9113(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = ib7b1bb85d32fbcad(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
			x31 = x29 - x30;
			let t114 = x29 ^ x30;
			let t115 = x29 ^ x31;
			let t116 = t114 & t115;
			let t117 = lt64s(t116, splat64(0i64 as u64));
			let t118: R<1> = R([vandq_u32(x8[0], t117[0])]);
			let t119: R<1> = R([vorrq_u32(x24[0], t118[0])]);
			x24 = R([vbslq_u32(t112[0], t119[0], x24[0])]);
			x32 = 0u32;
			let mut t120 = t112;
			loop {
				let t121 = splat(x32);
				let t122: R<1> = R([vcltq_u32(t121[0], x4[0])]);
				t120 = R([vandq_u32(t120[0], t122[0])]);
				if !any(&t120) { break; }
				let t123: R<2>;
				let t124 = bits(&t120);
				if t124.count_ones() <= 2 {
					let t125 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
					let t126 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
					let mut t127 = [0u32; 16];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x32, ((t125[8 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t123 = core::mem::transmute::<[u32; 16], R<2>>(t127);
				} else {
					let t131 = splat(x32);
					t123 = ie95de5869cc4d87b(l, lid0, t120, t131, x29, x30);
				}
				x33 = t123;
				let t132 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t133 = lt64s(x33, x11[t132]);
				let mut t134 = Z2;
				let t135: R<1> = R([vandq_u32(t120[0], t133[0])]);
				let t136: R<1> = R([vbicq_u32(t120[0], t133[0])]);
				{
					t134 = R(core::array::from_fn(|r| vbslq_u32(t135[0], x33[r], t134[r])));
				}
				{
					let t137 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t134 = R(core::array::from_fn(|r| vbslq_u32(t136[0], x11[t137][r], t134[r])));
				}
				let t138 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x11[t138] = R(core::array::from_fn(|r| vbslq_u32(t120[0], t134[r], x11[t138][r])));
				let t139 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t140 = lt64s(x12[t139], x33);
				let mut t141 = Z2;
				let t142: R<1> = R([vandq_u32(t120[0], t140[0])]);
				let t143: R<1> = R([vbicq_u32(t120[0], t140[0])]);
				{
					t141 = R(core::array::from_fn(|r| vbslq_u32(t142[0], x33[r], t141[r])));
				}
				{
					let t144 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t141 = R(core::array::from_fn(|r| vbslq_u32(t143[0], x12[t144][r], t141[r])));
				}
				let t145 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x12[t145] = R(core::array::from_fn(|r| vbslq_u32(t120[0], t141[r], x12[t145][r])));
				let t146 = (x32 as u64).wrapping_mul(4u64) as usize / 4;
				let t147: R<1> = R([vmvnq_u32(x23[0])]);
				let t148 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t149 = ne64(x33, x13[t148]);
				let t150: R<1> = R([vorrq_u32(t147[0], t149[0])]);
				let mut t151 = Z1;
				let t152: R<1> = R([vandq_u32(t120[0], t150[0])]);
				let t153: R<1> = R([vbicq_u32(t120[0], t150[0])]);
				{
					t151 = R([vbslq_u32(t152[0], t35[0], t151[0])]);
				}
				{
					t151 = R([vbslq_u32(t153[0], t10[0], t151[0])]);
				}
				let t154: R<1> = R([vaddq_u32(x18[t146][0], t151[0])]);
				x18[t146] = R([vbslq_u32(t120[0], t154[0], x18[t146][0])]);
				let t155 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x13[t155] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x33[r], x13[t155][r])));
				let t156 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t157 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t158 = i07eca2b3f0d3f7ef(l, lid0, t120, x33, x9[t156], x28, x10[t157]);
				let t159 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_0 = x14[t159];
				let t160 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_8 = x16[t160];
				let t161 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_0 = x15[t161];
				let t162 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_8 = x17[t162];
				let mut t163 = [[0u8; 16]; 8];
				let t164 = core::mem::transmute::<R<2>, [u32; 16]>(x35_0);
				let t165 = core::mem::transmute::<R<2>, [u32; 16]>(x35_8);
				for j in 0..8 { (t163[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t164[8 + j] as u64) << 32 | t164[j] as u64); (t163[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64); }
				let t166 = iaa4a33f2b90f3199(l, lid0, t120, t163.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t167 = ix_on(t120, t26);
				x35_0 = ld_u64((t166.as_ptr() as *const u8) as *const u8, t167, 16);
				let t168 = ix_on(t120, t26);
				x35_8 = ld_u64((t166.as_ptr() as *const u8).wrapping_add(8) as *const u8, t168, 16);
				let mut t169 = [[0u8; 16]; 8];
				let t170 = core::mem::transmute::<R<2>, [u32; 16]>(x36_0);
				let t171 = core::mem::transmute::<R<2>, [u32; 16]>(x36_8);
				for j in 0..8 { (t169[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t170[8 + j] as u64) << 32 | t170[j] as u64); (t169[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t171[8 + j] as u64) << 32 | t171[j] as u64) as i64); }
				let t172 = i4d053d48d59f3043(l, lid0, t120, t169.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t173 = ix_on(t120, t26);
				x36_0 = ld_u64((t172.as_ptr() as *const u8) as *const u8, t173, 16);
				let t174 = ix_on(t120, t26);
				x36_8 = ld_u64((t172.as_ptr() as *const u8).wrapping_add(8) as *const u8, t174, 16);
				let t175 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x14[t175] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x35_0[r], x14[t175][r])));
				let t176 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x16[t176] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x35_8[r], x16[t176][r])));
				let t177 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x15[t177] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x36_0[r], x15[t177][r])));
				let t178 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x17[t178] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x36_8[r], x17[t178][r])));
				let t179: R<1> = R([vandq_u32(t120[0], live[0])]);
				let t180 = x32;
				x32 = x32.wrapping_add(1u32);
			}
			x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t181: R<1> = R([vandq_u32(t112[0], live[0])]);
			let t182: R<1> = R([vaddq_u32(x28[0], t35[0])]);
			let t183 = x28;
			x28 = t182;
		}
		x37 = 0u32;
		let mut t184 = live;
		loop {
			let t185 = splat(x37);
			let t186: R<1> = R([vcltq_u32(t185[0], x4[0])]);
			t184 = R([vandq_u32(t184[0], t186[0])]);
			if !any(&t184) { break; }
			let t187: R<1>;
			let t188 = bits(&t184);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t190 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(80u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192));
					let t194 = i4d3fc0f9a8c091bd(l, lid0, splat(u32::MAX), t193, t189[j], t190[j], x37);
					t191[j] = t194;
				}
				t187 = core::mem::transmute::<[u32; 8], R<1>>(t191);
			} else {
				let t195 = splat(x37);
				t187 = i10f917c933bdc701(l, lid0, t184, x0b.wrapping_add(80u64 as usize), x0i, x2, x3, t195);
			}
			x38 = t187;
			let t196 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t197 = ix_on(t184, t0);
			let t198 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t197, 192);
			let t199: R<1> = R([x38[0]]);
			let t200 = t198 + cat_w(t199, Z1);
			sta_u64(t200, t184, x11[t196]);
			let t201 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t202 = ix_on(t184, t0);
			let t203 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t202, 192);
			let t204 = splat(8u32);
			let t205: R<1> = R([vaddq_u32(x38[0], t204[0])]);
			let t206: R<1> = R([t205[0]]);
			let t207 = t203 + cat_w(t206, Z1);
			sta_u64(t207, t184, x12[t201]);
			let t208 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t209 = ix_on(t184, t0);
			let t210 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t209, 192);
			let t211 = splat(16u32);
			let t212: R<1> = R([vaddq_u32(x38[0], t211[0])]);
			let t213: R<1> = R([t212[0]]);
			let t214 = t210 + cat_w(t213, Z1);
			sta_u64(t214, t184, x14[t208]);
			let t215 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t216 = ix_on(t184, t0);
			let t217 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t216, 192);
			let t218 = splat(24u32);
			let t219: R<1> = R([vaddq_u32(x38[0], t218[0])]);
			let t220: R<1> = R([t219[0]]);
			let t221 = t217 + cat_w(t220, Z1);
			sta_u64(t221, t184, x16[t215]);
			let t222 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t223 = ix_on(t184, t0);
			let t224 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t223, 192);
			let t225 = splat(32u32);
			let t226: R<1> = R([vaddq_u32(x38[0], t225[0])]);
			let t227: R<1> = R([t226[0]]);
			let t228 = t224 + cat_w(t227, Z1);
			sta_u64(t228, t184, x15[t222]);
			let t229 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t230 = ix_on(t184, t0);
			let t231 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t230, 192);
			let t232 = splat(40u32);
			let t233: R<1> = R([vaddq_u32(x38[0], t232[0])]);
			let t234: R<1> = R([t233[0]]);
			let t235 = t231 + cat_w(t234, Z1);
			sta_u64(t235, t184, x17[t229]);
			let t236 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
			let t237: R<1> = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), x24[0])]);
			let mut t238 = Z1;
			let t239: R<1> = R([vandq_u32(t184[0], t237[0])]);
			let t240: R<1> = R([vbicq_u32(t184[0], t237[0])]);
			{
				let t241 = splat(65536u32);
				t238 = R([vbslq_u32(t239[0], t241[0], t238[0])]);
			}
			{
				t238 = R([vbslq_u32(t240[0], t10[0], t238[0])]);
			}
			let t242: R<1> = R([vorrq_u32(x18[t236][0], t238[0])]);
			let t243 = ix_on(t184, t0);
			let t244 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t243, 192);
			let t245 = splat(56u32);
			let t246: R<1> = R([vaddq_u32(x38[0], t245[0])]);
			let t247: R<1> = R([t246[0]]);
			let t248 = t244 + cat_w(t247, Z1);
			sta_u32(t248, t184, t242);
			let t249: R<1> = R([vandq_u32(t184[0], live[0])]);
			let t250 = x37;
			x37 = x37.wrapping_add(1u32);
		}
	}
}

/// `k0_pass_keep_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2384ed01d2720d7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = i00917cfcebd31fd7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i00917cfcebd31fd7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `sk_atomic_register`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia246852991200223(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z1);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6: R<1> = R([vandq_u32(x1[0], t5[0])]);
	let t7 = splat(8u32);
	x4 = R([vmulq_u32(t7[0], t6[0])]);
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = R([vandq_u32(t8[0], t9[0])]);
		if !any(&t8) { break; }
		let t10: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31)))))]);
		let t11 = splat(255u32);
		let t12: R<1> = R([vandq_u32(t10[0], t11[0])]);
		let t13: R<1> = R([vcgeq_u32(t12[0], x2[0])]);
		let t14: R<1> = R([vandq_u32(t8[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(t11[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t17: R<1> = R([vmvnq_u32(t16[0])]);
			let t18: R<1> = R([vandq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vshlq_u32(x2[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t20: R<1> = R([vorrq_u32(t18[0], t19[0])]);
			x6 = ifa235788f3a6c942(l, lid0, t15, x3, x5, t20);
			let t21: R<1> = R([vceqq_u32(x6[0], x5[0])]);
			let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t23: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
}

/// `sk_label_grow`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia24cedc4624d8b5a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = 2u32.wrapping_mul(((x0.wrapping_add(56usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) <= x1;
	if !t0 {
		t0 = x1 >= 2048u32;
	}
	if t0 {
		return;
	}
	x2 = 0u32;
	loop {
		if !(x2 < x1) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			x4 = (x0.wrapping_add(18768usize).wrapping_add((x2 as u64).wrapping_mul(16u64) as usize).wrapping_add((x3 as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4 as u32);
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4.wrapping_shr(32u64 as u32) as u32);
			let t1 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(2u32.wrapping_mul(x1) as u64);
	x5 = 0u32;
	loop {
		if !(x5 < 2u32.wrapping_mul(x1)) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	x6 = 0u32;
	't4: loop {
		if !(x6 < x1) { break; }
		't5: {
			x7 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			x8 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			if ((x7) == (-1i64)) {
				break 't5;
			}
			x9 = if83b8e17a12650f2(l, lid0, live, x0, x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x8);
			let t6 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
			(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
		}
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `ukl_atomic_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia285a6ebcf65d0a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<1> = R([vld1q_u32(t1.as_ptr().add(0))]);
	res = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	return res;
}

/// `wave_head_size_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2c4b72e83028a25(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x15, mut x18] = [Z1; 2];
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = 0u32;
		x14 = 16u32;
		x15 = Z1;
		x16 = (arg2 as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t11 = live;
		loop {
			let t12: R<1>;
			let t13 = bits(&t11);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 8];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = i6c8e98bfafafbb28(l, lid0, splat(u32::MAX), x11);
					t14[j] = t16;
				}
				t12 = core::mem::transmute::<[u32; 8], R<1>>(t14);
			} else {
				let t17 = i6c8e98bfafafbb28(l, lid0, t11, x11);
				t12 = splat(t17);
			}
			let t18 = splat(x17);
			let t19: R<1> = R([vcltq_u32(t18[0], t12[0])]);
			t11 = R([vandq_u32(t11[0], t19[0])]);
			if !any(&t11) { break; }
			let t20: R<1>;
			let t21 = bits(&t11);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x11, x17, 3u32);
					t22[j] = t24;
				}
				t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				let t25 = ida1ddee9d697f8f3(l, lid0, t11, x11, x17, 3u32);
				t20 = splat(t25);
			}
			let t26 = ix_on(t11, t20);
			let t27 = ld_u32(x11 as *const u8, t26, 1);
			let t28: R<1> = R([vshlq_u32(t27[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t29 = splat(6u32);
			let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t30[0], t11[0])]);
			if any(&t31) {
				let t32: R<1>;
				let t33 = bits(&t11);
				if t33.count_ones() <= 2 {
					let mut t34 = [0u32; 8];
					let mut t35 = t33;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x11, x17, 0u32);
						t34[j] = t36;
					}
					t32 = core::mem::transmute::<[u32; 8], R<1>>(t34);
				} else {
					let t37 = ida1ddee9d697f8f3(l, lid0, t11, x11, x17, 0u32);
					t32 = splat(t37);
				}
				let t38 = ix_on(t11, t32);
				let t39 = ld_u32(x11 as *const u8, t38, 1);
				let t40: R<1>;
				let t41 = bits(&t11);
				if t41.count_ones() <= 2 {
					let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t39);
					let mut t43 = [0u32; 8];
					let mut t44 = t41;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45 = iefafc038501827ae(l, lid0, splat(u32::MAX), x12, t42[j], x16);
						t43[j] = t45;
					}
					t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
				} else {
					let t46 = splat64(x12 as usize as u64);
					let t47 = splat(x16);
					t40 = ifb6c60ab3e8634f3(l, lid0, t11, t46, t39, t47);
				}
				let t48: R<1>;
				let t49 = bits(&t11);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t40);
					let mut t51 = [0u32; 8];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x12, t50[j]);
						t51[j] = t53;
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t51);
				} else {
					let t54 = splat64(x12 as usize as u64);
					t48 = i6b371e870e33c626(l, lid0, t11, t54, t40);
				}
				x18 = t48;
				let t55 = x13;
				x13 = x13.wrapping_add(1u32);
				let t56: R<1> = R([vcgtq_u32(x18[0], x15[0])]);
				let t57: R<1> = R([vandq_u32(t56[0], t11[0])]);
				if any(&t57) {
					x15 = R([vbslq_u32(t11[0], x18[0], x15[0])]);
				}
			}
			let t58: R<1> = R([vandq_u32(t11[0], live[0])]);
			let t59 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		loop {
			if !(x14 < 2u32.wrapping_mul(x13)) { break; }
			x14 = x14.wrapping_mul(2u32);
		}
		let t60 = splat(8u32);
		let t61: R<1> = R([vmulq_u32(t60[0], x15[0])]);
		let t62 = splat(x14);
		let t63: R<1> = R([vmulq_u32(t61[0], t62[0])]);
		let t64 = splat(384u32.wrapping_add(16u32.wrapping_mul(x14)));
		let t65: R<1> = R([vaddq_u32(t64[0], t63[0])]);
		let t66 = cat_w(lo(t65), Z1);
		let t67 = i74908a7f52f26a19(l, lid0, live, arg5, 4u32, t66);
		if !(t67) {
			return;
		}
		x19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x19.wrapping_add(320usize) as *mut u32).write_unaligned(x14);
		let t68 = bits(&live);
		if t68 != 0 {
		    let j = 31 - t68.leading_zeros() as usize;
		    (x19.wrapping_add(324usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x15)[j]);
		}
		x20 = 0u32;
		loop {
			if !(x20 < 4u32.wrapping_mul(x14)) { break; }
			(x19.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t69 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia319c2286e0c75c9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t7: R<1>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i99a9b593118a673c(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = iff28c07ef302c81e(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = iff28c07ef302c81e(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `order_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3382ef874eedf65(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = i468c0b5d5328f12c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i468c0b5d5328f12c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `wv_key_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia346d8ac53f5ba74(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = R([veorq_u32(t0[0], x0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: u32 = t5[j];
				let mut x4_j: u32 = x4;
				let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let mut x5_j: u64 = (t6[8 + j] as u64) << 32 | t6[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x3);
				t8[j] = x3_j as u32;
				x3 = regs1(t8);
				let mut t9 = words2(x5);
				t9[j] = x5_j as u32;
				t9[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t9);
			}
			break;
		}
		let t10 = splat(x4);
		let t11: R<1> = R([vcltq_u32(t10[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t11[0])]);
		if !any(&t1) { break; }
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<1> = R([x5[0]]);
		let t15: R<1> = R([veorq_u32(x3[0], t14[0])]);
		let t16 = splat(2246822519u32);
		let t17: R<1> = R([vmulq_u32(t15[0], t16[0])]);
		x3 = R([vbslq_u32(t1[0], t17[0], x3[0])]);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<1> = R([t18[0]]);
		let t20: R<1> = R([veorq_u32(x3[0], t19[0])]);
		let t21 = splat(3266489917u32);
		let t22: R<1> = R([vmulq_u32(t20[0], t21[0])]);
		x3 = R([vbslq_u32(t1[0], t22[0], x3[0])]);
		let t23: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x3[0], t25[0])]);
	return res;
}

/// `phase_ixoffs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36d6e0ceda626d0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t1, 312);
	let t3 = splat(1u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = iota(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t4[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t7, 312);
	let t9: R<1> = R([vaddq_u32(t8[0], t3[0])]);
	let mut t10x = [0u32; 8];
	let mut t10y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t10x.as_mut_ptr().add(8 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(8 * r), t9[r]); }
	for j in 0..8 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0))]);
	x7 = i8f44aee08e46e8f5(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = i72ab192a562ec65d(l, lid0, live, x0, x2b, x2i, x5);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		x8 = Z1;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t13, 312);
		let mut t14 = live;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut x3_j: u32 = t17[j];
					let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut x5_j: u32 = t18[j];
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut x6_j: u32 = t19[j];
					let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut x8_j: u32 = t20[j];
					let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut x9_j: u32 = t21[j];
					let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut x10_j: u32 = t22[j];
					let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut x11_j: u32 = t23[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)) as usize as u64) as u64).wrapping_add(220u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(312))) as usize as u64)) as u64)).wrapping_add(228u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t24 = words1(x8);
					t24[j] = x8_j as u32;
					x8 = regs1(t24);
					let mut t25 = words1(x9);
					t25[j] = x9_j as u32;
					x9 = regs1(t25);
					let mut t26 = words1(x10);
					t26[j] = x10_j as u32;
					x10 = regs1(t26);
					let mut t27 = words1(x11);
					t27[j] = x11_j as u32;
					x11 = regs1(t27);
				}
				break;
			}
			let t28: R<1> = R([vcltq_u32(x8[0], x9[0])]);
			t14 = R([vandq_u32(t14[0], t28[0])]);
			if !any(&t14) { break; }
			let t29: R<1> = R([vaddq_u32(x8[0], x9[0])]);
			x10 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			let t30 = iota(x1i);
			let t31 = ix_on(t14, t30);
			let t32 = ld_u64(x1b as *const u8, t31, 104);
			let t33 = ix_on(t14, t0);
			let t34 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t33, 312);
			let t35: R<1> = R([vmulq_u32(x5[0], t34[0])]);
			let t36: R<1> = R([vaddq_u32(t35[0], x10[0])]);
			let t37 = splat(4u32);
			let t38: R<1> = R([vmulq_u32(t37[0], t36[0])]);
			let t39: R<1> = R([vaddq_u32(x3[0], t38[0])]);
			let t40: R<1> = R([t39[0]]);
			let t41 = t32 + cat_w(t40, Z1);
			x11 = lda_u32(t41, t14);
			let t42 = ix_on(t14, t30);
			let t43 = ld_u64(x1b as *const u8, t42, 104);
			let t44 = ix_on(t14, t30);
			let t45 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 104);
			let t46 = splat(8u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x11[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u64(t50, t14);
			let t52: R<1> = R([t51[0]]);
			let t53 = ix_on(t14, t0);
			let t54 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t53, 312);
			let t55: R<1> = R([vsubq_u32(t54[0], t3[0])]);
			let t56: R<1> = R([vandq_u32(t52[0], t55[0])]);
			let t57: R<1> = R([vcltq_u32(t56[0], x6[0])]);
			let t58: R<1> = R([vandq_u32(t14[0], t57[0])]);
			{
				let t59: R<1> = R([vaddq_u32(x10[0], t3[0])]);
				x8 = R([vbslq_u32(t58[0], t59[0], x8[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t14[0], t57[0])]);
			{
				x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
			}
		}
		let t61 = splat(32u32);
		let t62: R<1> = R([vaddq_u32(x7[0], t61[0])]);
		let t63 = splat64(x0 as usize as u64);
		let t64 = i9b1c3f4b861184ea(l, lid0, live, t63, t62, 4u32);
		let t65 = splat(4u32);
		let t66: R<1> = R([vmulq_u32(t65[0], x6[0])]);
		let t67: R<1> = R([vaddq_u32(t64[0], t66[0])]);
		let t68 = words1(t67);
		stj_u32(live, x8, |j| (x0 as *mut u8).add(t68[j] as usize * 1));
	}
}

/// `merge_rowsout_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36f786101a11836(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = iad60479da8891f27(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iad60479da8891f27(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4197ab82e416702(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(324u64);
	let t1 = Z1;
	let t2 = splat(x2);
	let t3 = i86bd19840e42dfa3(l, lid0, live, t0, t1, t2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `wave_head_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4360e3f4d00b0d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_sg_shuffle_up`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia43c7531c8b189b5(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let t2 = splat(x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
	let mut t4 = [0u32; 8];
	for j in 0..8 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7: R<1> = R([vcgeq_u32(t5[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		t8 = R([vbslq_u32(t9[0], x2[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], x0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `clif_rows_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia453644f7f2680f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	let t0 = x0 + splat64(x2 as u64);
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `wave_semi_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4602cd1f48fdece(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = i4a95e9a6969dccb9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a95e9a6969dccb9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `delta_sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a1ab86f8177c7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `rr_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4c1d4f3cd918378(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(32usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_hole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4d682d569154817(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = i50f14941f585e4f8(l, lid0, live, x0);
	x3 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, 0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		let t0: u32;
		if ((x4) == (0u32)) {
			t0 = 4294967295u32;
		} else {
			t0 = 0u32;
		}
		(x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `phase_freeze`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571b793ab55fbfc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = ide03f4a4ce2de1df(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `ch_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia571c110b6cd7139(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 12u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x4.wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
		x6 = 0u32;
		't1: loop {
			if !(x6 < x5) { break; }
			x7 = x4.wrapping_add(8u32).wrapping_add(4u32.wrapping_mul(x6));
			if ((x7) >= (x2)) {
				res = 4294967295u32;
				return res;
			}
			let mut t2: bool = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			if t2 {
				let t3 = i0adfd6447a528047(l, lid0, live, x0, x1, x7.wrapping_add(2u32));
				t2 = t3 == x3;
			}
			if t2 {
				res = x7;
				return res;
			}
			let t4 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(8u32.wrapping_add(4u32.wrapping_mul(x5)));
	}
	res = 4294967295u32;
	return res;
}

/// `ukl_atomic_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia580efaaa6ebae1e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<1> = R([vld1q_u32(t1.as_ptr().add(0))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R([vmlaq_u32(vdupq_n_u32(t4), t3[0], vdupq_n_u32(x1))]);
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59ce21165bf5551(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `probe_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5c16cbc3ac1a6ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(112usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `ix_entry`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5efe7b374f5c47b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `clif_t_hop`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6209192ac9eea01(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vaddq_u32(x2[0], x3[0])]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	let t3 = i1ffe33dbef75b232(l, lid0, live, t0, t2);
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = idac1e0f63776b4cc(l, lid0, live, t3, *((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 1) as *mut R<1>));
	let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
	res = i1ffe33dbef75b232(l, lid0, live, t5, t6);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia69078f9362704d6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 40);
	let t6: R<1> = R([vcgeq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = Z1;
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(t12[0], t14[0])]);
		let t16 = words1(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17: R<1> = R([t13[0]]);
		let t18 = t10 + cat_w(t17, Z1);
		x3 = lda_u8(t18, live);
		let t19 = ix_on(live, t3);
		let t20 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 40);
		let t21: R<1> = R([vceqzq_u32(t20[0])]);
		let t22 = splat(92u32);
		let t23: R<1> = R([vcneq_u32(x3[0], t22[0])]);
		let t24: R<1> = R([vorrq_u32(t21[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(128u32);
			let t27: R<1> = R([vcltq_u32(x3[0], t26[0])]);
			let mut t28 = Z1;
			let t29: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				t28 = R([vbslq_u32(t29[0], t14[0], t28[0])]);
			}
			{
				let t31 = splat(224u32);
				let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
				let mut t33 = Z1;
				let t34: R<1> = R([vandq_u32(t30[0], t32[0])]);
				let t35: R<1> = R([vbicq_u32(t30[0], t32[0])]);
				{
					let t36 = splat(2u32);
					t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
				}
				{
					let t37 = splat(240u32);
					let t38: R<1> = R([vcltq_u32(x3[0], t37[0])]);
					let mut t39 = Z1;
					let t40: R<1> = R([vandq_u32(t35[0], t38[0])]);
					let t41: R<1> = R([vbicq_u32(t35[0], t38[0])]);
					{
						let t42 = splat(3u32);
						t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
					}
					{
						let t43 = splat(4u32);
						t39 = R([vbslq_u32(t41[0], t43[0], t39[0])]);
					}
					t33 = R([vbslq_u32(t35[0], t39[0], t33[0])]);
				}
				t28 = R([vbslq_u32(t30[0], t33[0], t28[0])]);
			}
			x4 = t28;
			let t44 = iota(x2i);
			let t45 = words1(t44);
			stj_u32(t25, x3, |j| (x2b as *mut u8).add(t45[j] as usize * 40));
			x5 = 1u32;
			let mut t46 = t25;
			loop {
				let t47 = splat(x5);
				let t48: R<1> = R([vcltq_u32(t47[0], x4[0])]);
				let t49 = ix_on(t46, t0);
				let t50 = ld_u32(x1b as *const u8, t49, 40);
				let t51 = ix_on(t46, t3);
				let t52 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
				let t53: R<1> = R([vcltq_u32(t50[0], t52[0])]);
				let t54: R<1> = R([vandq_u32(t48[0], t53[0])]);
				t46 = R([vandq_u32(t46[0], t54[0])]);
				if !any(&t46) { break; }
				let t55 = ix_on(t46, t44);
				let t56 = ld_u32(x2b as *const u8, t55, 40);
				let t57 = ix_on(t46, t3);
				let t58 = ld_u64(x0b as *const u8, t57, 40);
				let t59 = ix_on(t46, t0);
				let t60 = ld_u32(x1b as *const u8, t59, 40);
				let t61 = t60;
				let t62: R<1> = R([vaddq_u32(t60[0], t14[0])]);
				let t63 = words1(t0);
				stj_u32(t46, t62, |j| (x1b as *mut u8).add(t63[j] as usize * 40));
				let t64: R<1> = R([t61[0]]);
				let t65 = t58 + cat_w(t64, Z1);
				let t66 = lda_u8(t65, t46);
				let t67: R<1> = R([vshlq_u32(t66[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t68: R<1> = R([vorrq_u32(t56[0], t67[0])]);
				let t69 = words1(t44);
				stj_u32(t46, t68, |j| (x2b as *mut u8).add(t69[j] as usize * 40));
				let t70: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t71 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t25[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t72 = ix_on(live, t0);
			let t73 = ld_u32(x1b as *const u8, t72, 40);
			let t74 = ix_on(live, t3);
			let t75 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t74, 40);
			let t76: R<1> = R([vcgeq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 8], R<1>>(t80);
				} else {
					t78 = iffd6f69c934f0972(l, lid0, t77, t22, x2b, x2i);
				}
				res = R([vbslq_u32(t77[0], t78[0], res[0])]);
				live = R([vbicq_u32(live[0], t77[0])]);
			}
			if any(&live) {
				let t83 = ix_on(live, t3);
				let t84 = ld_u64(x0b as *const u8, t83, 40);
				let t85 = ix_on(live, t0);
				let t86 = ld_u32(x1b as *const u8, t85, 40);
				let t87 = t86;
				let t88: R<1> = R([vaddq_u32(t86[0], t14[0])]);
				let t89 = words1(t0);
				stj_u32(live, t88, |j| (x1b as *mut u8).add(t89[j] as usize * 40));
				let t90: R<1> = R([t87[0]]);
				let t91 = t84 + cat_w(t90, Z1);
				x6 = lda_u8(t91, live);
				let t92 = R([vdupq_n_u32(6)]);
				let t93: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t92[0])]);
				let t94: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t93[0])]);
				let t95: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t94[0])]);
				let t96: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t95[0])]);
				let t97: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t96[0])]);
				let t98: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t97[0])]);
				let t99 = t98;
				't100: {
					let t101: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], Z))]);
					if any(&t101) {
						let t102: R<1>;
						let t103 = bits(&t101);
						if t103.count_ones() <= 2 {
							let mut t104 = [0u32; 8];
							let mut t105 = t103;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 34u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t104[j] = t106;
							}
							t102 = core::mem::transmute::<[u32; 8], R<1>>(t104);
						} else {
							let t107 = splat(34u32);
							t102 = iffd6f69c934f0972(l, lid0, t101, t107, x2b, x2i);
						}
						res = R([vbslq_u32(t101[0], t102[0], res[0])]);
						live = R([vbicq_u32(live[0], t101[0])]);
					}
					let t108: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(1)))]);
					if any(&t108) {
						let t109: R<1>;
						let t110 = bits(&t108);
						if t110.count_ones() <= 2 {
							let mut t111 = [0u32; 8];
							let mut t112 = t110;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t111[j] = t113;
							}
							t109 = core::mem::transmute::<[u32; 8], R<1>>(t111);
						} else {
							t109 = iffd6f69c934f0972(l, lid0, t108, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t108[0], t109[0], res[0])]);
						live = R([vbicq_u32(live[0], t108[0])]);
					}
					let t114: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(2)))]);
					if any(&t114) {
						let t115: R<1>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 8];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 10u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t117[j] = t119;
							}
							t115 = core::mem::transmute::<[u32; 8], R<1>>(t117);
						} else {
							let t120 = splat(10u32);
							t115 = iffd6f69c934f0972(l, lid0, t114, t120, x2b, x2i);
						}
						res = R([vbslq_u32(t114[0], t115[0], res[0])]);
						live = R([vbicq_u32(live[0], t114[0])]);
					}
					let t121: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(3)))]);
					if any(&t121) {
						let t122: R<1>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let mut t124 = [0u32; 8];
							let mut t125 = t123;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 9u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t124[j] = t126;
							}
							t122 = core::mem::transmute::<[u32; 8], R<1>>(t124);
						} else {
							let t127 = splat(9u32);
							t122 = iffd6f69c934f0972(l, lid0, t121, t127, x2b, x2i);
						}
						res = R([vbslq_u32(t121[0], t122[0], res[0])]);
						live = R([vbicq_u32(live[0], t121[0])]);
					}
					let t128: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(4)))]);
					if any(&t128) {
						let t129: R<1>;
						let t130 = bits(&t128);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 8];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 13u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t131[j] = t133;
							}
							t129 = core::mem::transmute::<[u32; 8], R<1>>(t131);
						} else {
							let t134 = splat(13u32);
							t129 = iffd6f69c934f0972(l, lid0, t128, t134, x2b, x2i);
						}
						res = R([vbslq_u32(t128[0], t129[0], res[0])]);
						live = R([vbicq_u32(live[0], t128[0])]);
					}
					let t135: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(5)))]);
					if any(&t135) {
						let t136: R<1>;
						let t137 = bits(&t135);
						if t137.count_ones() <= 2 {
							let mut t138 = [0u32; 8];
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i92b5538626bfea90(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t138[j] = t140;
							}
							t136 = core::mem::transmute::<[u32; 8], R<1>>(t138);
						} else {
							t136 = i8fc92b6a3ee5e99c(l, lid0, t135, x0b, x0i, x1b, x1i);
						}
						x7 = R([vbslq_u32(t135[0], t136[0], x7[0])]);
						let t141 = splat(4294967295u32);
						let t142: R<1> = R([vceqq_u32(x7[0], t141[0])]);
						let mut t143 = Z1;
						let t144: R<1> = R([vandq_u32(t135[0], t142[0])]);
						let t145: R<1> = R([vbicq_u32(t135[0], t142[0])]);
						{
							t143 = R([vbslq_u32(t144[0], t141[0], t143[0])]);
						}
						if any(&t145) {
							let t146: R<1>;
							let t147 = bits(&t145);
							if t147.count_ones() <= 2 {
								let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
								let mut t149 = [0u32; 8];
								let mut t150 = t147;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), t148[j], (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
									t149[j] = t151;
								}
								t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
							} else {
								t146 = iffd6f69c934f0972(l, lid0, t145, x7, x2b, x2i);
							}
							t143 = R([vbslq_u32(t145[0], t146[0], t143[0])]);
						}
						res = R([vbslq_u32(t135[0], t143[0], res[0])]);
						live = R([vbicq_u32(live[0], t135[0])]);
					}
					let t152: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(6)))]);
					if any(&t152) {
						let t153 = ix_on(t152, t0);
						let t154 = ld_u32(x1b as *const u8, t153, 40);
						let t155 = t154;
						let t156: R<1> = R([vsubq_u32(t154[0], t14[0])]);
						let t157 = words1(t0);
						stj_u32(t152, t156, |j| (x1b as *mut u8).add(t157[j] as usize * 40));
						let t158: R<1>;
						let t159 = bits(&t152);
						if t159.count_ones() <= 2 {
							let mut t160 = [0u32; 8];
							let mut t161 = t159;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t160[j] = t162;
							}
							t158 = core::mem::transmute::<[u32; 8], R<1>>(t160);
						} else {
							t158 = iffd6f69c934f0972(l, lid0, t152, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t152[0], t158[0], res[0])]);
						live = R([vbicq_u32(live[0], t152[0])]);
					}
				}
			}
		}
	}
	res
}

/// `member_kill`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6ab2687d6015bc9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = ie713fe6cb41d6eb5(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2: R<1> = R([vaddq_u32(t1[0], x2[0])]);
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = i8662c43f4e55a1aa(l, lid0, live, t3, t2, t4);
		res = R([t5[0]]);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = i2af5ae17bf97d19d(l, lid0, live, t6, x2);
	let t8: R<1> = R([vmvnq_u32(t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i04388703f7e34912(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t11[0]), vreinterpretq_s32_u32(t17[0]))]);
		t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
	}
	let t19: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i885b89ba934f5045(l, lid0, live, x0, t21, t6, x2, t22);
		x4 = iefd3aa7c79041492(l, lid0, live, t23.as_ptr() as *const u8, 0u32);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vcneq_u32(x4[0], t25[0])]);
			t24 = R([vandq_u32(t24[0], t26[0])]);
			if !any(&t24) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t27 = t24;
			loop {
				let t28: R<1> = R([vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[0])]);
				t27 = R([vandq_u32(t27[0], t28[0])]);
				if !any(&t27) { break; }
				let t29 = splat(x6);
				let t30 = i9a821bfbf336214e(l, lid0, t27, (t23.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t29);
				let t31: R<2>;
				let t32 = bits(&t27);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t34 = [0u32; 16];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a2, t33[j], x6);
						let t37: u64 = t36 as u64;
						t34[j] = t37 as u32;
						t34[8 + j] = (t37 >> 32) as u32;
					}
					t31 = core::mem::transmute::<[u32; 16], R<2>>(t34);
				} else {
					let t38 = splat(x6);
					t31 = ida10d64194e4ab8c(l, lid0, t27, t6, x2, t38);
				}
				let t39 = eq64(t30, t31);
				x5 = R([vbslq_u32(t27[0], t39[0], x5[0])]);
				let t40: R<1> = R([vandq_u32(t27[0], live[0])]);
				let t41 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t42: R<1> = R([vandq_u32(t24[0], x5[0])]);
			{
				res = R([vbslq_u32(t42[0], x4[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t43: R<1> = R([vandq_u32(t24[0], live[0])]);
			x4 = iefd3aa7c79041492(l, lid0, t43, t23.as_ptr() as *const u8, 0u32);
			t24 = R([vandq_u32(t24[0], live[0])]);
		}
		if any(&live) {
			let t44 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_lang_name`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6b5768d1d484c62(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z1;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1: R<1> = R([vcgtq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
		let t9 = splat(x4);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = R([vbslq_u32(t3[0], t12[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], t0[0], t2[0])]);
	}
	let t13 = splat(x5);
	x6_8 = R([vaddq_u32(t13[0], t2[0])]);
	let t14 = splat(4u32);
	let t15: R<1> = R([vmulq_u32(t14[0], x1[0])]);
	let t16 = splat(x4);
	let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = R([vaddq_u32(t20[0], t19[0])]);
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 8];
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x6_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x6_12);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wv_mode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6edcf8b6f2f322f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: u32, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	x6 = i1501218a68f73c85(l, lid0, live, t0, x5);
	x7 = i0b2a266bb5bf8137(l, lid0, live, x1);
	let t1 = Z1;
	x8 = i76407ef7fb0397e1(l, lid0, live, x5, t1);
	let t2 = splat64(x0 as usize as u64);
	let t3 = i8923314ba697ade8(l, lid0, live, t2, x8);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t11 = [0u32; 16];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = id7e2924bb77e2250(l, lid0, splat(u32::MAX), x0, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[8 + j] = vgetq_lane_u32::<0>(t13[1]);
			}
			t6 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			let t14 = iota(x4);
			t6 = i5e3cab80d71b48eb(l, lid0, t4, x0, x1, x2, x3, t14, x8);
		}
		let t15 = ne64(t6, x2);
		t5 = R([vbslq_u32(t4[0], t15[0], t5[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t17 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = R(core::array::from_fn(|r| vbslq_u32(t16[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		let t18 = splat(6u32);
		let t19: R<1> = R([vceqq_u32(x6[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t21 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = R(core::array::from_fn(|r| vbslq_u32(t20[0], t21[r], res[r])));
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(x6[0], t22[0])]);
			let mut t24 = Z1;
			let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
			let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
			{
				let t27 = splat(3u32);
				t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
			}
			{
				let t28 = splat(3u32);
				let t29: R<1> = R([vceqq_u32(x6[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t26[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t26[0], t29[0])]);
				{
					t30 = R([vbslq_u32(t31[0], t22[0], t30[0])]);
				}
				{
					let t33 = splat(1u32);
					t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
				}
				t24 = R([vbslq_u32(t26[0], t30[0], t24[0])]);
			}
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				t34 = i76407ef7fb0397e1(l, lid0, live, x5, t24);
			}
			x9 = t34;
			let t41: R<1>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t43[j], 1u32);
					t44[j] = t46;
				}
				t41 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				let t47 = splat(1u32);
				t41 = i76407ef7fb0397e1(l, lid0, live, x5, t47);
			}
			x10 = t41;
			let t48: R<1>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let mut t51 = [0u32; 8];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t50[j]);
					t51[j] = if t53 { u32::MAX } else { 0 };
				}
				t48 = core::mem::transmute::<[u32; 8], R<1>>(t51);
			} else {
				let t54 = splat64(x0 as usize as u64);
				t48 = i8923314ba697ade8(l, lid0, live, t54, x9);
			}
			let t55: R<1> = R([vandq_u32(live[0], t48[0])]);
			if any(&t55) {
				let t56: R<2>;
				let t57 = bits(&t55);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t61 = [0u32; 16];
					let mut t62 = t57;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = id7e2924bb77e2250(l, lid0, splat(u32::MAX), x0, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t60[j]);
						t61[j] = vgetq_lane_u32::<0>(t63[0]);
						t61[8 + j] = vgetq_lane_u32::<0>(t63[1]);
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t64 = iota(x4);
					t56 = i5e3cab80d71b48eb(l, lid0, t55, x0, x1, x2, x3, t64, x9);
				}
				x11 = t56;
				let t65 = lt64s(x11, splat64(0i64 as u64));
				let t66: R<1> = R([x7[0]]);
				let t67 = ge64s(x11, cat_w(t66, Z1));
				let t68: R<1> = R([vorrq_u32(t65[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(t55[0], t68[0])]);
				{
					let t70 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = R(core::array::from_fn(|r| vbslq_u32(t69[0], t70[r], res[r])));
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				let t71: R<1> = R([vandq_u32(t55[0], live[0])]);
				if any(&t71) {
					let t72 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = R(core::array::from_fn(|r| vbslq_u32(t71[0], t72[r], res[r])));
					live = R([vbicq_u32(live[0], t71[0])]);
				}
			}
			if any(&live) {
				let t73: R<1> = R([vceqq_u32(x6[0], t22[0])]);
				let t74 = splat(3u32);
				let t75: R<1> = R([vceqq_u32(x6[0], t74[0])]);
				let t76: R<1> = R([vorrq_u32(t73[0], t75[0])]);
				let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
				let mut t78: R<1> = t76;
				if any(&t77) {
					let t79: R<1>;
					let t80 = bits(&t77);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = id042711a209e12bd(l, lid0, splat(u32::MAX), x0, t81[j]);
							t82[j] = if t84 { u32::MAX } else { 0 };
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = splat64(x0 as usize as u64);
						t79 = i8923314ba697ade8(l, lid0, t77, t85, x10);
					}
					t78 = R([vbslq_u32(t77[0], t79[0], t78[0])]);
				}
				let t86: R<1> = R([vandq_u32(live[0], t78[0])]);
				if any(&t86) {
					let t87: R<2>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
						let t91 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let mut t92 = [0u32; 16];
						let mut t93 = t88;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = id7e2924bb77e2250(l, lid0, splat(u32::MAX), x0, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t91[j]);
							t92[j] = vgetq_lane_u32::<0>(t94[0]);
							t92[8 + j] = vgetq_lane_u32::<0>(t94[1]);
						}
						t87 = core::mem::transmute::<[u32; 16], R<2>>(t92);
					} else {
						let t95 = iota(x4);
						t87 = i5e3cab80d71b48eb(l, lid0, t86, x0, x1, x2, x3, t95, x10);
					}
					x12 = t87;
					let t96 = lt64s(x12, splat64(0i64 as u64));
					let t97: R<1> = R([x7[0]]);
					let t98 = ge64s(x12, cat_w(t97, Z1));
					let t99: R<1> = R([vorrq_u32(t96[0], t98[0])]);
					let t100: R<1> = R([vandq_u32(t86[0], t99[0])]);
					{
						let t101 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = R(core::array::from_fn(|r| vbslq_u32(t100[0], t101[r], res[r])));
						live = R([vbicq_u32(live[0], t100[0])]);
					}
					let t102: R<1> = R([vandq_u32(t86[0], live[0])]);
					if any(&t102) {
						let t103 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = R(core::array::from_fn(|r| vbslq_u32(t102[0], t103[r], res[r])));
						live = R([vbicq_u32(live[0], t102[0])]);
					}
				}
				if any(&live) {
					let t104: R<1> = R([vceqq_u32(x7[0], t1[0])]);
					let mut t105 = Z1;
					let t106: R<1> = R([vandq_u32(live[0], t104[0])]);
					let t107: R<1> = R([vbicq_u32(live[0], t104[0])]);
					{
						t105 = R([vbslq_u32(t106[0], t1[0], t105[0])]);
					}
					{
						t105 = R([vbslq_u32(t107[0], t74[0], t105[0])]);
					}
					let t108: R<1> = R([t105[0]]);
					let t109 = shl64(cat_w(t108, Z1), 32u64 as u32);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t109[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `runs_net`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia71573b6ad53452b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i21437ad219764e5f(l, lid0, live, x0, x1);
	res = i97e47de068cd17ae(l, lid0, live, x0, t0);
	return res;
}

/// `wave_filter_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7397eaf93354a2e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = ibdb7485fa58ac7c8(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't12;
				}
				let t14 = i72c8acca3779576b(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = i6c8e98bfafafbb28(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = i6c8e98bfafafbb28(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = ia847df80af381a4b(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = ia847df80af381a4b(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i8127d746dd807508(l, lid0, live, x11, x12, t24, x13, x18, 5u32);
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i72c8acca3779576b(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 5u32 == 1u32;
		if !t32 {
			t32 = 5u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 5u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `merge_ranks_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia742758e4ca3ae6e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = if75c70fdfb518d91(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if75c70fdfb518d91(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

