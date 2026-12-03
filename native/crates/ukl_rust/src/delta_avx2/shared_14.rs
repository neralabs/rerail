//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_enc`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cdec83c7e144a50(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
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
	let t2 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 352);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 352);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(184u64 as usize) as *const u8, t8, 352);
	x4 = i9fca4691bd1014ce(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, t9, x2);
	let t10 = Z1;
	let t11: R<1> = R([vceqq_u32(x4[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 352);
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
		let t23 = ia3ae3cb3109ff31a(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, x2, t10, t17);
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
		x19 = i04601883ceb9c1e3(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = i3bbfba42b82c8d52(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36: R<1> = R([vsubq_u32(t34[0], t35[0])]);
		x21 = i04601883ceb9c1e3(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39: R<1> = R([vsubq_u32(t38[0], t35[0])]);
		x22 = i3bbfba42b82c8d52(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = R([vcgtq_u32(x6[0], t10[0])]);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z2;
		let t41: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t42: R<1> = R([vbicq_u32(live[0], x23[0])]);
		if any(&t41) {
			let t43: R<1> = R([vsubq_u32(x6[0], t35[0])]);
			let t44 = i04601883ceb9c1e3(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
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
			let t50 = i3bbfba42b82c8d52(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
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
			x29 = i04601883ceb9c1e3(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = i3bbfba42b82c8d52(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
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
				let t158 = ie76baf3ba956a120(l, lid0, t120, x33, x9[t156], x28, x10[t157]);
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
					let t193: *const u8 = (x0b.wrapping_add(240u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352));
					let t194 = i4d3fc0f9a8c091bd(l, lid0, splat(u32::MAX), t193, t189[j], t190[j], x37);
					t191[j] = t194;
				}
				t187 = core::mem::transmute::<[u32; 8], R<1>>(t191);
			} else {
				let t195 = splat(x37);
				t187 = i5b4abc1025b10e9d(l, lid0, t184, x0b.wrapping_add(240u64 as usize), x0i, x2, x3, t195);
			}
			x38 = t187;
			let t196 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t197 = ix_on(t184, t0);
			let t198 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t197, 352);
			let t199: R<1> = R([x38[0]]);
			let t200 = t198 + cat_w(t199, Z1);
			sta_u64(t200, t184, x11[t196]);
			let t201 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t202 = ix_on(t184, t0);
			let t203 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t202, 352);
			let t204 = splat(8u32);
			let t205: R<1> = R([vaddq_u32(x38[0], t204[0])]);
			let t206: R<1> = R([t205[0]]);
			let t207 = t203 + cat_w(t206, Z1);
			sta_u64(t207, t184, x12[t201]);
			let t208 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t209 = ix_on(t184, t0);
			let t210 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t209, 352);
			let t211 = splat(16u32);
			let t212: R<1> = R([vaddq_u32(x38[0], t211[0])]);
			let t213: R<1> = R([t212[0]]);
			let t214 = t210 + cat_w(t213, Z1);
			sta_u64(t214, t184, x14[t208]);
			let t215 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t216 = ix_on(t184, t0);
			let t217 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t216, 352);
			let t218 = splat(24u32);
			let t219: R<1> = R([vaddq_u32(x38[0], t218[0])]);
			let t220: R<1> = R([t219[0]]);
			let t221 = t217 + cat_w(t220, Z1);
			sta_u64(t221, t184, x16[t215]);
			let t222 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t223 = ix_on(t184, t0);
			let t224 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t223, 352);
			let t225 = splat(32u32);
			let t226: R<1> = R([vaddq_u32(x38[0], t225[0])]);
			let t227: R<1> = R([t226[0]]);
			let t228 = t224 + cat_w(t227, Z1);
			sta_u64(t228, t184, x15[t222]);
			let t229 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t230 = ix_on(t184, t0);
			let t231 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t230, 352);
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
			let t244 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t243, 352);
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

/// `clif_tape_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d224947887b68bd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		res = i29a10be0c0972377(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	res = i177615c9c5bebd40(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d2eea09c6c74b0a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = i362aa42edd4b3eca(l, lid0, live, x0, x1, x2, 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x3[0], t2[0])]);
	let t4 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	x4 = R([t4[0]]);
	x5 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 76u32);
	let t5: R<1> = R([vcltq_u32(x4[0], x5[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t8;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i38e6f43a850a4569(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 0u32, t12[j]);
				let t16: u64 = t15;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t7 = iad011ab2fd400934(l, lid0, live, x0, x1, x2, 0u32, x3);
		}
		x6 = R([t7[0]]);
		let t17: R<1> = R([vsubq_u32(x4[0], x5[0])]);
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i038efe0b189c8eaa(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, 80u32);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t18 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 80u32);
		}
		let t26: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		let t27: R<1> = R([vaddq_u32(x5[0], t26[0])]);
		let t28: R<1> = R([vaddq_u32(t27[0], x6[0])]);
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6e11819a6812e6(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `merge_encwords_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3da0cf167425f2c6(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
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
							let t25 = ic343fd61979e7288(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ic343fd61979e7288(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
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

/// `fx_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e0b48153e3edc2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e276f8bffe8f9cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_204;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e3235967d463520(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1))));
	}
}

/// `wv_px_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e45e3cada239277(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x0, 520u32, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
		} else {
			let t7 = if0fc942ef121545b(l, lid0, t0, x0, 520u32, x6);
			t2 = splat(t7);
		}
		let t8: R<1>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i8b008846a4031683(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(t8[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20: R<1> = R([vcltq_u32(t19[0], x7[0])]);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			t18 = R([vandq_u32(t18[0], t23[0])]);
			if !any(&t18) { break; }
			let t24: R<1>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i325f0b5007266986(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				t24 = i325f0b5007266986(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30: R<1> = R([vceqq_u32(t24[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t18[0], t30[0])]);
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t31[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t35: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5aa0d5c66006d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	res = R([vandq_u32(t2[0], x1[0])]);
	return res;
}

/// `delta_batch_in_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e65605225b88df5(l: &Launch, lid0: u32, bp: &BatchP, meter: *mut u32, batch: *mut u32) {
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
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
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

/// `sha_rotr`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e781e8730a8d263(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))]);
	let t1: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))]);
	res = R([vorrq_u32(t0[0], t1[0])]);
	return res;
}

/// `keys_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ebb15387aaaf876(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 216]; 8] {
	let mut x1 = [[0u8; 216]; 8];
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x11] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 216]; 8] = [[0u8; 216]; 8];
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 216));
	x2 = ieca28be3e006d6f7(l, lid0, live, x0b, x0i);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t4, 208);
	let t6 = t5 + splat64(24u64);
	x3 = lda_u32(t6, live);
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(x5);
		let t9: R<1> = R([vcltq_u32(t8[0], x3[0])]);
		t7 = R([vandq_u32(t7[0], t9[0])]);
		if !any(&t7) { break; }
		let mut t10 = Z1;
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t11, 208);
		let t13: R<1>;
		let t14 = bits(&t7);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 16]>(t12);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t13 = ib506404988dba191(l, lid0, t7, t12, x5);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vcneq_u32(t13[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t7[0], t20[0])]);
		if any(&t21) {
			t10 = R([vorrq_u32(t10[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t10[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t3);
			let t24 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t23, 208);
			let t25 = ix_on(t22, t1);
			let t26 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t25, 216);
			let t27: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t28: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			let t32: R<1> = R([vshlq_n_u32::<5>(t26[0])]);
			let t33: R<1> = R([vshrq_n_u32::<27>(t26[0])]);
			let t34 = cat_w(t32, t33);
			let t35 = t31 + t34;
			let t36: R<1>;
			let t37 = bits(&t22);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
				let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
				let mut t40 = [0u32; 8];
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i3b4fe6801cb6dab9(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x5, ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8);
					t40[j] = t42;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t40);
			} else {
				t36 = i4b513513f7fb3c00(l, lid0, t22, t24, x5, t35);
			}
			x6 = t36;
			x7 = R([vceqq_u32(x6[0], x2[0])]);
			x8 = 0u32;
			let mut t43 = t22;
			loop {
				let t44 = splat(x8);
				let t45: R<1> = R([vcltq_u32(t44[0], x6[0])]);
				let t46: R<1> = R([vandq_u32(t45[0], x7[0])]);
				t43 = R([vandq_u32(t43[0], t46[0])]);
				if !any(&t43) { break; }
				let t47 = ix_on(t43, t1);
				let t48 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t47, 216);
				let t49: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
				let t50: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
				let t51 = cat_w(lo(t49), lo(t50));
				let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t51;
				let t53 = cat_w(lo(t52), hi(t52));
				let t54: R<1> = R([vshlq_n_u32::<5>(t48[0])]);
				let t55: R<1> = R([vshrq_n_u32::<27>(t48[0])]);
				let t56 = cat_w(t54, t55);
				let t57 = t53 + t56;
				let t58 = t57 + splat64((x8 as u64).wrapping_mul(4u64));
				let t59 = lda_u32(t58, t43);
				let t60 = splat(x8);
				let t61: R<1> = R([vceqq_u32(t59[0], t60[0])]);
				x7 = R([vbslq_u32(t43[0], t61[0], x7[0])]);
				let t62: R<1> = R([vandq_u32(t43[0], live[0])]);
				let t63 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t64: R<1> = R([vorrq_u32(x4[0], x7[0])]);
			x4 = R([vbslq_u32(t22[0], t64[0], x4[0])]);
			let t65 = ix_on(t22, t1);
			let t66 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t65, 216);
			let t67: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t68: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t69 = cat_w(lo(t67), lo(t68));
			let t70 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t69;
			let t71 = cat_w(lo(t70), hi(t70));
			let t72: R<1> = R([vshlq_n_u32::<2>(t66[0])]);
			let t73: R<1> = R([vshrq_n_u32::<30>(t66[0])]);
			let t74 = cat_w(t72, t73);
			let t75 = t71 + t74;
			sta_u32(t75, t22, t19);
			let t76 = ix_on(t22, t1);
			let t77 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t76, 216);
			let t78 = t77;
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(t77[0], t79[0])]);
			let t81 = words1(t1);
			stj_u32(t22, t80, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 216));
			let t82: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t83: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t84 = cat_w(lo(t82), lo(t83));
			let t85 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t84;
			let t86 = cat_w(lo(t85), hi(t85));
			let t87: R<1> = R([vshlq_n_u32::<2>(t78[0])]);
			let t88: R<1> = R([vshrq_n_u32::<30>(t78[0])]);
			let t89 = cat_w(t87, t88);
			let t90 = t86 + t89;
			sta_u32(t90, t22, x6);
		}
		let t91: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t92 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t93 = splat(8u32);
	let t94: R<1> = R([vcleq_u32(x2[0], t93[0])]);
	let t95: R<1> = R([vmvnq_u32(x4[0])]);
	let t96: R<1> = R([vandq_u32(t94[0], t95[0])]);
	let t97: R<1> = R([vandq_u32(live[0], t96[0])]);
	if any(&t97) {
		x9 = 0u32;
		let mut t98 = t97;
		loop {
			let t99 = splat(x9);
			let t100: R<1> = R([vcltq_u32(t99[0], x2[0])]);
			t98 = R([vandq_u32(t98[0], t100[0])]);
			if !any(&t98) { break; }
			let t101 = ix_on(t98, t1);
			let t102 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t101, 216);
			let t103: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t104: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t105 = cat_w(lo(t103), lo(t104));
			let t106 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t105;
			let t107 = cat_w(lo(t106), hi(t106));
			let t108: R<1> = R([vshlq_n_u32::<5>(t102[0])]);
			let t109: R<1> = R([vshrq_n_u32::<27>(t102[0])]);
			let t110 = cat_w(t108, t109);
			let t111 = t107 + t110;
			let t112 = t111 + splat64((x9 as u64).wrapping_mul(4u64));
			let t113 = splat(x9);
			sta_u32(t112, t98, t113);
			let t114: R<1> = R([vandq_u32(t98[0], live[0])]);
			let t115 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t116 = ix_on(t97, t1);
		let t117 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t116, 216);
		let t118: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
		let t119: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
		let t120 = cat_w(lo(t118), lo(t119));
		let t121 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t120;
		let t122 = cat_w(lo(t121), hi(t121));
		let t123: R<1> = R([vshlq_n_u32::<2>(t117[0])]);
		let t124: R<1> = R([vshrq_n_u32::<30>(t117[0])]);
		let t125 = cat_w(t123, t124);
		let t126 = t122 + t125;
		sta_u32(t126, t97, t93);
		let t127 = ix_on(t97, t1);
		let t128 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t127, 216);
		let t129 = t128;
		let t130 = splat(1u32);
		let t131: R<1> = R([vaddq_u32(t128[0], t130[0])]);
		let t132 = words1(t1);
		stj_u32(t97, t131, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t132[j] as usize * 216));
		let t133: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
		let t134: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
		let t135 = cat_w(lo(t133), lo(t134));
		let t136 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t135;
		let t137 = cat_w(lo(t136), hi(t136));
		let t138: R<1> = R([vshlq_n_u32::<2>(t129[0])]);
		let t139: R<1> = R([vshrq_n_u32::<30>(t129[0])]);
		let t140 = cat_w(t138, t139);
		let t141 = t137 + t140;
		sta_u32(t141, t97, x2);
	}
	let t142 = ix_on(live, t1);
	let t143 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t142, 216);
	let t144 = words1(t1);
	stj_u32(live, t143, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as *mut u8).add(t144[j] as usize * 216));
	x10 = 0u32;
	let mut t145 = live;
	loop {
		let t146 = splat(x10);
		let t147: R<1> = R([vcltq_u32(t146[0], x3[0])]);
		t145 = R([vandq_u32(t145[0], t147[0])]);
		if !any(&t145) { break; }
		let mut t148 = Z1;
		let t149 = ix_on(t145, t3);
		let t150 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t149, 208);
		let t151: R<1>;
		let t152 = bits(&t145);
		if t152.count_ones() <= 2 {
			let t153 = core::mem::transmute::<R<2>, [u32; 16]>(t150);
			let mut t154 = [0u32; 8];
			let mut t155 = t152;
			while t155 != 0 {
				let j = t155.trailing_zeros() as usize;
				t155 &= t155 - 1;
				let t156 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, x10);
				t154[j] = t156;
			}
			t151 = core::mem::transmute::<[u32; 8], R<1>>(t154);
		} else {
			t151 = ib506404988dba191(l, lid0, t145, t150, x10);
		}
		x11 = t151;
		let t157 = splat(1u32);
		let t158: R<1> = R([vandq_u32(x11[0], t157[0])]);
		let t159: R<1> = R([vceqq_u32(t158[0], t0[0])]);
		let t160: R<1> = R([vandq_u32(t145[0], t159[0])]);
		if any(&t160) {
			t148 = R([vorrq_u32(t148[0], t160[0])]);
		}
		let t161: R<1> = R([vbicq_u32(vandq_u32(t145[0], live[0]), t148[0])]);
		if any(&t161) {
			let t162 = ix_on(t161, t1);
			let t163 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t162, 216);
			let t164: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t165: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t166 = cat_w(lo(t164), lo(t165));
			let t167 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as usize as u64) + t166;
			let t168 = cat_w(lo(t167), hi(t167));
			let t169: R<1> = R([vshlq_n_u32::<2>(t163[0])]);
			let t170: R<1> = R([vshrq_n_u32::<30>(t163[0])]);
			let t171 = cat_w(t169, t170);
			let t172 = t168 + t171;
			sta_u32(t172, t161, x11);
			let t173 = ix_on(t161, t3);
			let t174 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t173, 208);
			let t175 = ix_on(t161, t1);
			let t176 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t175, 216);
			let t177: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t178: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t179 = cat_w(lo(t177), lo(t178));
			let t180 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as usize as u64) + t179;
			let t181 = cat_w(lo(t180), hi(t180));
			let t182: R<1> = R([vshlq_n_u32::<5>(t176[0])]);
			let t183: R<1> = R([vshrq_n_u32::<27>(t176[0])]);
			let t184 = cat_w(t182, t183);
			let t185 = t181 + t184;
			let t186: R<1>;
			let t187 = bits(&t161);
			if t187.count_ones() <= 2 {
				let t188 = core::mem::transmute::<R<2>, [u32; 16]>(t174);
				let t189 = core::mem::transmute::<R<2>, [u32; 16]>(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t187;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = i3b4fe6801cb6dab9(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8, x10, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t186 = core::mem::transmute::<[u32; 8], R<1>>(t190);
			} else {
				t186 = i4b513513f7fb3c00(l, lid0, t161, t174, x10, t185);
			}
			let t193 = ix_on(t161, t1);
			let t194 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t193, 216);
			let t195: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(216))]);
			let t196: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(216))]);
			let t197 = cat_w(lo(t195), lo(t196));
			let t198 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as usize as u64) + t197;
			let t199 = cat_w(lo(t198), hi(t198));
			let t200: R<1> = R([vshlq_n_u32::<2>(t194[0])]);
			let t201: R<1> = R([vshrq_n_u32::<30>(t194[0])]);
			let t202 = cat_w(t200, t201);
			let t203 = t199 + t202;
			sta_u32(t203, t161, t186);
			let t204 = ix_on(t161, t1);
			let t205 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t204, 216);
			let t206 = t205;
			let t207: R<1> = R([vaddq_u32(t205[0], t157[0])]);
			let t208 = words1(t1);
			stj_u32(t161, t207, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t208[j] as usize * 216));
		}
		let t209: R<1> = R([vandq_u32(t145[0], live[0])]);
		let t210 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t211 = words1(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t211[j] as usize * 216));
	x12 = 0u32;
	let mut t212 = live;
	loop {
		let t213 = splat(x12);
		let t214: R<1> = R([vcltq_u32(t213[0], x3[0])]);
		t212 = R([vandq_u32(t212[0], t214[0])]);
		if !any(&t212) { break; }
		let t215 = ix_on(t212, t1);
		let t216 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t215, 216);
		let t217 = ix_on(t212, t3);
		let t218 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t217, 208);
		let t219 = t218 + splat64(12u64);
		let t220 = lda_u32(t219, t212);
		let t221: R<1> = R([vcneq_u32(t220[0], t0[0])]);
		let t222: R<1> = R([vandq_u32(t212[0], t221[0])]);
		let mut t223: R<1> = t221;
		if any(&t222) {
			let t224 = ix_on(t222, t3);
			let t225 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t224, 208);
			let t226: R<1>;
			let t227 = bits(&t222);
			if t227.count_ones() <= 2 {
				let t228 = core::mem::transmute::<R<2>, [u32; 16]>(t225);
				let mut t229 = [0u32; 8];
				let mut t230 = t227;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t228[8 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, x12);
					t229[j] = t231;
				}
				t226 = core::mem::transmute::<[u32; 8], R<1>>(t229);
			} else {
				t226 = ib506404988dba191(l, lid0, t222, t225, x12);
			}
			let t232 = splat(32u32);
			let t233: R<1> = R([vceqq_u32(t226[0], t232[0])]);
			t223 = R([vbslq_u32(t222[0], t233[0], t223[0])]);
		}
		let mut t234 = Z1;
		let t235: R<1> = R([vandq_u32(t212[0], t223[0])]);
		let t236: R<1> = R([vbicq_u32(t212[0], t223[0])]);
		{
			let t237 = splat(1u32);
			t234 = R([vbslq_u32(t235[0], t237[0], t234[0])]);
		}
		{
			t234 = R([vbslq_u32(t236[0], t0[0], t234[0])]);
		}
		let t238: R<1> = R([vaddq_u32(t216[0], t234[0])]);
		let t239 = words1(t1);
		stj_u32(t212, t238, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t239[j] as usize * 216));
		let t240: R<1> = R([vandq_u32(t212[0], live[0])]);
		let t241 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t242 = ix_on(live, t1);
	let t243 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t242, 216);
	let t244 = ix_on(live, t3);
	let t245 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t244, 208);
	let t246 = t245 + splat64(12u64);
	let t247 = lda_u32(t246, live);
	let t248 = splat(3u32);
	let t249: R<1> = R([vceqq_u32(t247[0], t248[0])]);
	let mut t250 = Z1;
	let t251: R<1> = R([vandq_u32(live[0], t249[0])]);
	let t252: R<1> = R([vbicq_u32(live[0], t249[0])]);
	{
		t250 = R([vbslq_u32(t251[0], x2[0], t250[0])]);
	}
	{
		t250 = R([vbslq_u32(t252[0], t0[0], t250[0])]);
	}
	let t253: R<1> = R([vaddq_u32(t243[0], t250[0])]);
	let t254 = words1(t1);
	stj_u32(live, t253, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t254[j] as usize * 216));
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)) as *const [u8; 216]).read_unaligned(); } }
	return res;
}

/// `enc_sample_wraps`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3efdee5f41071ad7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(240usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		x5 = x4.checked_div(128u32).unwrap_or(0);
		let mut t0 = live;
		loop {
			let t1: R<1>;
			let t2 = bits(&t0);
			if t2.count_ones() <= 2 {
				let mut t3 = [0u32; 8];
				let mut t4 = t2;
				while t4 != 0 {
					let j = t4.trailing_zeros() as usize;
					t4 &= t4 - 1;
					let t5 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), x4.wrapping_add(256u32), x2);
					t3[j] = t5;
				}
				t1 = core::mem::transmute::<[u32; 8], R<1>>(t3);
			} else {
				let t6 = if2bb1c37882e3a77(l, lid0, t0, x4.wrapping_add(256u32), x2);
				t1 = splat(t6);
			}
			let t7 = splat(x5.wrapping_mul(128u32));
			let t8: R<1> = R([vcltq_u32(t7[0], t1[0])]);
			t0 = R([vandq_u32(t0[0], t8[0])]);
			if !any(&t0) { break; }
			let t9: R<1> = R([vbicq_u32(t0[0], x3[0])]);
			let mut t10: R<1> = x3;
			if any(&t9) {
				let t11: R<1>;
				let t12 = bits(&t9);
				if t12.count_ones() <= 2 {
					let mut t13 = [0u32; 8];
					let mut t14 = t12;
					while t14 != 0 {
						let j = t14.trailing_zeros() as usize;
						t14 &= t14 - 1;
						let t15 = i4d3fc0f9a8c091bd(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x1, x5, 0u32);
						t13[j] = t15;
					}
					t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
				} else {
					let t16 = i4d3fc0f9a8c091bd(l, lid0, t9, x0.wrapping_add(240usize), x1, x5, 0u32);
					t11 = splat(t16);
				}
				let t17 = splat(56u32);
				let t18: R<1> = R([vaddq_u32(t11[0], t17[0])]);
				let t19 = ix_on(t9, t18);
				let t20 = ld_u32(a0 as *const u8, t19, 1);
				let t21: R<1> = R([vshlq_u32(t20[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
				let t22 = Z1;
				let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
				t10 = R([vbslq_u32(t9[0], t23[0], t10[0])]);
			}
			x3 = R([vbslq_u32(t0[0], t10[0], x3[0])]);
			let t24: R<1> = R([vandq_u32(t0[0], live[0])]);
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(2048u32);
	}
	res = x3;
	return res;
}

/// `phase_pstarts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3efefe647221cc9e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = i2604f8536697d923(l, lid0, t3, x0b, x0i, x1b, x1i, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = i2604f8536697d923(l, lid0, t3, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t5, t7);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t15 + cat_w(t20, Z1);
	sta_u32(t21, live, t9);
}

/// `rel_own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f17f166ad8bc938(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u32(t5, live);
	return res;
}

/// `clif_tape_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f19094bdb062ea1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = i7c2a3cbd360c7704(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i1d517561bbadba00(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_pass_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f23453a799e15df(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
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
							let t25 = i760530b12395fe95(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i760530b12395fe95(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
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

/// `unheld_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f355641c7b4f872(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z1; 3];
	let [mut x8, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(x1);
	let t1 = iota(x2);
	let t2 = i508d4bbc13ce4ece(l, lid0, live, x0, t0, t1);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = splat(x1);
		let t7 = splat(x5);
		x8 = ic1a56cf9cc48f4da(l, lid0, live, x0, t6, t1, t7);
		let t8 = Z1;
		x9 = t8;
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x3);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = idb16c44b2d552bb4(l, lid0, live, x3);
			t9 = splat(t14);
		}
		x10 = t9;
		let mut t15 = live;
		let mut t16 = Z1;
		loop {
			let t17: R<1> = R([vcltq_u32(x9[0], x10[0])]);
			t15 = R([vandq_u32(vbicq_u32(t15[0], t16[0]), t17[0])]);
			if !any(&t15) { break; }
			let t18: R<1> = R([vaddq_u32(x9[0], x10[0])]);
			x11 = R([vshlq_u32(t18[0], vdupq_n_s32(-1))]);
			let t19: R<2>;
			let t20 = bits(&t15);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, t21[j], 0u32);
					let t25: u64 = t24 as u64;
					t22[j] = t25 as u32;
					t22[8 + j] = (t25 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 16], R<2>>(t22);
			} else {
				let t26 = splat64(x3 as usize as u64);
				t19 = ida10d64194e4ab8c(l, lid0, t15, t26, x11, t8);
			}
			x12 = t19;
			let t27 = eq64(x12, x8);
			let t28: R<1> = R([vandq_u32(t15[0], t27[0])]);
			if any(&t28) {
				let t29: R<1>;
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x3, t31[j]);
						t32[j] = t34 as u32;
					}
					t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
				} else {
					let t35 = splat64(x3 as usize as u64);
					t29 = i1c16358baa90b734(l, lid0, t28, t35, x11);
				}
				let t36 = splat(0i32 as u32);
				let t37: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t29[0]), vreinterpretq_s32_u32(t36[0]))]);
				let t38: R<1> = R([vandq_u32(t28[0], t37[0])]);
				{
					res = R([vbslq_u32(t38[0], t8[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
				}
				let t39: R<1> = R([vbicq_u32(vandq_u32(t28[0], live[0]), t16[0])]);
				if any(&t39) {
					t16 = R([vorrq_u32(t16[0], t39[0])]);
				}
			}
			let t40: R<1> = R([vbicq_u32(vandq_u32(t15[0], live[0]), t16[0])]);
			if any(&t40) {
				let t41 = lt64s(x12, x8);
				let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
				{
					let t43 = splat(1u32);
					let t44: R<1> = R([vaddq_u32(x11[0], t43[0])]);
					x9 = R([vbslq_u32(t42[0], t44[0], x9[0])]);
				}
				let t45: R<1> = R([vbicq_u32(t40[0], t41[0])]);
				{
					x10 = R([vbslq_u32(t45[0], x11[0], x10[0])]);
				}
			}
			t15 = R([vandq_u32(t15[0], live[0])]);
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t46 = splat(x1);
					let t47 = splat(x13);
					let t48 = ic1a56cf9cc48f4da(l, lid0, live, x0, t46, t1, t47);
					let t49 = bits(&live);
					if t49.count_ones() <= 2 {
						let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t48);
						let mut t52 = t49;
						while t52 != 0 {
							let j = t52.trailing_zeros() as usize;
							t52 &= t52 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t50[j], x13, ((t51[8 + j] as u64) << 32 | t51[j] as u64) as i64);
						}
					} else {
						let t53 = splat64(x6 as usize as u64);
						let t54 = splat(x13);
						ieada0311f9031904(l, lid0, live, t53, x7, t54, t48);
					}
					let t55 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t56 = splat64(x6 as usize as u64);
				let t57 = splat((-1i32) as u32);
				ica5b84351c7c1a8a(l, lid0, live, t56, x7, t57);
			}
			let t58 = splat(1u32);
			res = R([vbslq_u32(live[0], t58[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `kept_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f68a367e0274eee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = i4dfb201a5255ec41(l, lid0, live, x0, t0, x2, x4);
	x12 = Z1;
	x13 = ic6ab53fcbc6a6b30(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x13[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		let t6 = ia1ac305be2bf99df(l, lid0, t2, x0, x1, x13);
		let t7: R<1> = R([vmvnq_u32(t6[0])]);
		let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
		if any(&t8) {
			t5 = R([vorrq_u32(t5[0], t8[0])]);
		}
		let t9: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t9) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t10: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t11 = splat(x14);
					let t12 = i656c3864ab04c6d7(l, lid0, t9, x0, t0, x13, t11);
					let t13 = bits(&t9);
					if t13.count_ones() <= 2 {
						let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
						let t15 = core::mem::transmute::<R<2>, [u32; 16]>(t12);
						let mut t16 = t13;
						while t16 != 0 {
							let j = t16.trailing_zeros() as usize;
							t16 &= t16 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t14[j], x14, ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64);
						}
					} else {
						let t17 = splat64(x6 as usize as u64);
						let t18 = splat(x14);
						ib268247b768f5e80(l, lid0, t9, t17, t10, t18, t12);
					}
					let t19 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t20: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t21 = splat64(x6 as usize as u64);
				i47c7ebfff1a3187d(l, lid0, t9, t21, t20, x5);
			}
			let t22 = splat(x10);
			let t23: R<1> = R([vceqq_u32(x5[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t23[0])]);
			let t25: R<1> = R([vandq_u32(t9[0], t24[0])]);
			{
				let t26: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t27 = bits(&t25);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t28[j], ((t29[8 + j] as u64) << 32 | t29[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t25, x8, t26, x4);
				}
			}
			let t31 = x12;
			x12 = R([vsubq_u32(x12[0], t9[0])]);
		}
		let t32: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t33 = ic6ab53fcbc6a6b30(l, lid0, t32, t1.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t32[0], t33[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `packed_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fc027e268e943d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(136u32);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	res = t3 + cat_w(t6, Z1);
	return res;
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fdfca3265b8e8ff(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `probe_order`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ff80eddefcc5dca(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z1; 17];
	let [mut x2, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(184u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<1> = R([vld1q_u32(t6xl.as_ptr().add(0))]);
	let t8: R<1> = R([vld1q_u32(t6xh.as_ptr().add(0))]);
	let t9 = cat_w(t7, t8);
	x3 = R([t9[0]]);
	let t10 = splat(40u32);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x4 = ia794f45399d118eb(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
	x5 = ia794f45399d118eb(l, lid0, live, x2, t13);
	let t14: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	let t15 = i9b1c3f4b861184ea(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(336u64);
	sta_u32(t16, live, t15);
	let t17 = Z1;
	x6 = t17;
	x7 = x4;
	let t18: R<1> = R([vcneq_u32(x5[0], t17[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vaddq_u32(x3[0], t12[0])]);
		let t21: R<1>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t21 = i9b1c3f4b861184ea(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29: R<1> = R([vcltq_u32(x9[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
			let mut t31: R<1> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x9[0])]);
				let t34: R<1> = R([vaddq_u32(x8[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x2 + cat_w(t35, Z1);
				let t37 = lda_u64(t36, t30);
				let t38: R<2>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = core::mem::transmute::<[u32; 16], R<2>>(t41);
				} else {
					t38 = i01d0765df0b07b90(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = R([vbslq_u32(t30[0], t45[0], t31[0])]);
			}
			t28 = R([vandq_u32(t28[0], t31[0])]);
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = R([vsubq_u32(x9[0], t28[0])]);
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48: R<1> = R([vcltq_u32(x10[0], x5[0])]);
			let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52: R<1> = R([vmulq_u32(t51[0], x10[0])]);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				let t54: R<1> = R([t53[0]]);
				let t55 = x2 + cat_w(t54, Z1);
				let t56 = lda_u64(t55, t49);
				let t57: R<2>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t60);
				} else {
					t57 = i01d0765df0b07b90(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = R([vbslq_u32(t49[0], t64[0], t50[0])]);
			}
			t47 = R([vandq_u32(t47[0], t50[0])]);
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = R([vsubq_u32(x10[0], t47[0])]);
		}
		let t66: R<1> = R([vcgtq_u32(x9[0], t17[0])]);
		let mut t67 = Z1;
		let t68: R<1> = R([vandq_u32(t19[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t19[0], t66[0])]);
		{
			let t70 = splat(1u32);
			let t71: R<1> = R([vsubq_u32(x9[0], t70[0])]);
			t67 = R([vbslq_u32(t68[0], t71[0], t67[0])]);
		}
		{
			t67 = R([vbslq_u32(t69[0], t17[0], t67[0])]);
		}
		let t72 = splat(64u32);
		let t73: R<1> = R([vmulq_u32(t67[0], t72[0])]);
		x6 = R([vbslq_u32(t19[0], t73[0], x6[0])]);
		let t74: R<1> = R([vmulq_u32(x10[0], t72[0])]);
		let t75: R<1> = R([vcltq_u32(t74[0], x4[0])]);
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t19[0], t75[0])]);
		let t78: R<1> = R([vbicq_u32(t19[0], t75[0])]);
		{
			let t79: R<1> = R([vmulq_u32(x10[0], t72[0])]);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], x4[0], t76[0])]);
		}
		x7 = R([vbslq_u32(t19[0], t76[0], x7[0])]);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82: R<1> = R([vaddq_u32(x3[0], t81[0])]);
	x12 = ia794f45399d118eb(l, lid0, live, x2, t82);
	let t83: R<1> = R([vcneq_u32(x12[0], t17[0])]);
	let t84 = x0 + splat64(300u64);
	let t85 = lda_u32(t84, live);
	let t86: R<1> = R([vcgeq_u32(t85[0], x11[0])]);
	let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
	let t88: R<1> = R([vandq_u32(live[0], t87[0])]);
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91: R<1> = R([vcltq_u32(t90[0], x11[0])]);
			t89 = R([vandq_u32(t89[0], t91[0])]);
			if !any(&t89) { break; }
			let t92: R<2>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t95 = [0u32; 16];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), ((t94[8 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t92 = core::mem::transmute::<[u32; 16], R<2>>(t95);
			} else {
				t92 = i01d0765df0b07b90(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t100[r], x13[r])));
			let t101: R<1> = R([vandq_u32(t89[0], live[0])]);
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103: R<1> = R([vaddq_u32(x3[0], t81[0])]);
		let t104: R<1>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t107 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
			let mut t108 = [0u32; 8];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = core::mem::transmute::<[u32; 8], R<1>>(t108);
		} else {
			t104 = i9b1c3f4b861184ea(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = R([t111[0]]);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z1;
		loop {
			let t114: R<1> = R([vcltq_u32(x18[0], x7[0])]);
			t112 = R([vandq_u32(vbicq_u32(t112[0], t113[0]), t114[0])]);
			if !any(&t112) { break; }
			let t115: R<1> = R([vaddq_u32(x15[0], x18[0])]);
			let t116: R<1> = R([t115[0]]);
			let t117 = x2 + cat_w(t116, Z1);
			let t118 = lda_u8(t117, t112);
			let t119: R<1> = R([vceqq_u32(t118[0], x16[0])]);
			let t120: R<1> = R([vandq_u32(t112[0], t119[0])]);
			let mut t121: R<1> = t119;
			if any(&t120) {
				let t122 = i520ca0db4675175e(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124: R<1> = R([vceqq_u32(t122[0], t123[0])]);
				t121 = R([vbslq_u32(t120[0], t124[0], t121[0])]);
			}
			let t125: R<1> = R([vandq_u32(t112[0], t121[0])]);
			if any(&t125) {
				x17 = R([vbslq_u32(t125[0], x18[0], x17[0])]);
				t113 = R([vorrq_u32(t113[0], t125[0])]);
			}
			let t126: R<1> = R([vbicq_u32(vandq_u32(t112[0], live[0]), t113[0])]);
			let t127 = splat(1u32);
			let t128: R<1> = R([vaddq_u32(x18[0], t127[0])]);
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130: R<1> = R([vcltq_u32(x17[0], x7[0])]);
		let t131: R<1> = R([vandq_u32(t88[0], t130[0])]);
		{
			let t132 = splat(1u32);
			let t133: R<1> = R([vaddq_u32(x17[0], t132[0])]);
			x19 = R([vbslq_u32(t131[0], t133[0], x19[0])]);
			let mut t134 = t131;
			loop {
				let t135: R<1> = R([vcltq_u32(x19[0], x7[0])]);
				let t136: R<1> = R([vaddq_u32(x15[0], x19[0])]);
				let t137: R<1> = R([t136[0]]);
				let t138 = x2 + cat_w(t137, Z1);
				let t139 = lda_u8(t138, t134);
				let t140: R<1> = R([vceqq_u32(t139[0], x16[0])]);
				let t141: R<1> = R([vandq_u32(t135[0], t140[0])]);
				t134 = R([vandq_u32(t134[0], t141[0])]);
				if !any(&t134) { break; }
				let t142 = bits(&t134);
				if t142.count_ones() <= 2 {
					let mut t143 = t142;
					while t143 != 0 {
						let j = t143.trailing_zeros() as usize;
						t143 &= t143 - 1;
						let t144 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
						let mut x2_j: *const u8 = ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8;
						let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut x7_j: u32 = t145[j];
						let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut x15_j: u32 = t146[j];
						let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut x16_j: u32 = t147[j];
						let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let mut x19_j: u32 = t148[j];
						loop {
							let mut t149: bool = x19_j < x7_j;
							if t149 {
								t149 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t149 { break; }
							let t150 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t151 = words1(x19);
						t151[j] = x19_j as u32;
						x19 = regs1(t151);
					}
					break;
				}
				let t152 = x19;
				x19 = R([vsubq_u32(x19[0], t134[0])]);
			}
			let mut t153 = t131;
			loop {
				let t154: R<1> = R([vaddq_u32(x17[0], t132[0])]);
				let t155: R<1> = R([vcgtq_u32(x19[0], t154[0])]);
				let t156: R<1> = R([vandq_u32(t153[0], t155[0])]);
				let mut t157: R<1> = t155;
				if any(&t156) {
					let t158: R<1> = R([vsubq_u32(x19[0], t132[0])]);
					let t159 = i520ca0db4675175e(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161: R<1> = R([vcneq_u32(t159[0], t160[0])]);
					t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
				}
				t153 = R([vandq_u32(t153[0], t157[0])]);
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = R([vaddq_u32(x19[0], t153[0])]);
			}
		}
		let t163 = x0 + splat64(324u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(328u64);
		sta_u32(t164, t88, x19);
		live = R([vbicq_u32(live[0], t88[0])]);
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t165 = R([vandq_u32(t165[0], t166[0])]);
			if !any(&t165) { break; }
			let t167: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x20 = R([vshlq_u32(t167[0], vdupq_n_s32(-1))]);
			let t168 = x0 + splat64(300u64);
			let t169 = lda_u32(t168, t165);
			let t170 = i520ca0db4675175e(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t170[0]), vreinterpretq_s32_u32(t171[0]))]);
			let t173: R<1> = R([vandq_u32(t165[0], t172[0])]);
			{
				let t174 = splat(1u32);
				let t175: R<1> = R([vaddq_u32(x20[0], t174[0])]);
				x6 = R([vbslq_u32(t173[0], t175[0], x6[0])]);
			}
			let t176: R<1> = R([vbicq_u32(t165[0], t172[0])]);
			{
				x7 = R([vbslq_u32(t176[0], x20[0], x7[0])]);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178: R<1> = R([vcltq_u32(x21[0], x4[0])]);
			let t179: R<1> = R([vandq_u32(t177[0], t178[0])]);
			let mut t180: R<1> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(300u64);
				let t182 = lda_u32(t181, t179);
				let t183 = i520ca0db4675175e(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185: R<1> = R([vceqq_u32(t183[0], t184[0])]);
				t180 = R([vbslq_u32(t179[0], t185[0], t180[0])]);
			}
			t177 = R([vandq_u32(t177[0], t180[0])]);
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = R([vsubq_u32(x21[0], t177[0])]);
		}
		let t187 = x0 + splat64(324u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(328u64);
		sta_u32(t188, live, x21);
	}
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i401af18c1b1ad69c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id13cb6c003de5f11(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `clif_tape_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i405b042d48b2ccda(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		res = i60e5e1b0d9ba1423(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	res = ifc0a676e21036c72(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i406c4a7915de47ad(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ch_w64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408024fafb680a6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t0[0])]);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `wave_join_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4096a79e780b4d2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40b16cd7d42634ac(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = ie8a00c6927ef519f(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = i67de0410cd6ce7b4(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}

/// `wv_run_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40cdbf86ace44504(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<2>, x5: R<1>, mut x6: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x11, mut x13, mut x14, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z1; 10];
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(208u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = t2 + splat64(360u64);
	x7 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x7[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x8 = ld_u64(x0b.wrapping_add(208u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 256);
		let t8 = addrs_w(x8, live);
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t15 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t14, t11[j]);
				let t16: u64 = t15 as usize as u64;
				t12[j] = t16 as u32;
				t12[8 + j] = (t16 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t9 = i6e0352c6bf79f6ca(l, lid0, live, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x2);
		}
		x9 = t9;
		let t17 = addrs_w(x9, live);
		let t18 = ix_on(live, t0);
		let t19 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t18, 256);
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = id0b07d7c33c54756(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i520f3b4e29864296(l, lid0, live, t19, x1);
		}
		x10 = t20;
		let t27 = splat(4294967295u32);
		x11 = t27;
		x12 = 0u32;
		let t28: R<1>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t31 = [0u32; 8];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t30[j]);
				t31[j] = t33;
			}
			t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			t28 = i6014be497089977a(l, lid0, live, x7);
		}
		let t34: R<1> = R([t28[0]]);
		let t35 = x8 + cat_w(t34, Z1);
		x13 = lda_u32(t35, live);
		let mut t36 = live;
		loop {
			let t37 = splat(x12);
			let t38: R<1> = R([vcltq_u32(t37[0], x13[0])]);
			let t39: R<1> = R([vceqq_u32(x11[0], t27[0])]);
			let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
			t36 = R([vandq_u32(t36[0], t40[0])]);
			if !any(&t36) { break; }
			let t41: R<1>;
			let t42 = bits(&t36);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t45 = [0u32; 8];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], x12, 0u32);
					t45[j] = t47;
				}
				t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				let t48 = splat(x12);
				t41 = i7eaadaf05cc83777(l, lid0, t36, x8, x7, t48, 0u32);
			}
			let t49: R<1> = R([vceqq_u32(t41[0], x2[0])]);
			let t50: R<1> = R([vandq_u32(t36[0], t49[0])]);
			let mut t51: R<1> = t49;
			if any(&t50) {
				let t52: R<1>;
				let t53 = bits(&t50);
				if t53.count_ones() <= 2 {
					let t54 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
					let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t56 = [0u32; 8];
					let mut t57 = t53;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x12, 1u32);
						t56[j] = t58;
					}
					t52 = core::mem::transmute::<[u32; 8], R<1>>(t56);
				} else {
					let t59 = splat(x12);
					t52 = i7eaadaf05cc83777(l, lid0, t50, x8, x7, t59, 1u32);
				}
				let t60: R<1> = R([vceqq_u32(t52[0], x10[0])]);
				t51 = R([vbslq_u32(t50[0], t60[0], t51[0])]);
			}
			let t61: R<1> = R([vandq_u32(t36[0], t51[0])]);
			{
				let t62 = splat(x12);
				x11 = R([vbslq_u32(t61[0], t62[0], x11[0])]);
			}
			let t63: R<1> = R([vandq_u32(t36[0], live[0])]);
			let t64 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t65: R<1> = R([vceqq_u32(x11[0], t27[0])]);
		let t66: R<1> = R([vandq_u32(live[0], t65[0])]);
		{
			res = R([vbslq_u32(t66[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], t66[0])]);
		}
		if any(&live) {
			let t67: R<1> = R([vshlq_u32(x10[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t68: R<1> = R([vorrq_u32(x2[0], t67[0])]);
			let t69 = splat(2654435769u32);
			x14 = R([veorq_u32(t69[0], t68[0])]);
			x15 = 0u32;
			let mut t70 = live;
			loop {
				let t71 = ix_on(t70, t0);
				let t72 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t71, 256);
				let t73: R<1>;
				let t74 = bits(&t70);
				if t74.count_ones() <= 2 {
					let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t72);
					let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t77 = [0u32; 8];
					let mut t78 = t74;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j]);
						t77[j] = t79;
					}
					t73 = core::mem::transmute::<[u32; 8], R<1>>(t77);
				} else {
					t73 = i6b371e870e33c626(l, lid0, t70, t72, x1);
				}
				let t80 = splat(x15);
				let t81: R<1> = R([vcltq_u32(t80[0], t73[0])]);
				t70 = R([vandq_u32(t70[0], t81[0])]);
				if !any(&t70) { break; }
				let t82: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((x15 & 31) as i32)))]);
				let t83 = splat(1u32);
				let t84: R<1> = R([vandq_u32(t82[0], t83[0])]);
				let t85: R<1> = R([vcneq_u32(t84[0], t4[0])]);
				let t86: R<1> = R([vandq_u32(t70[0], t85[0])]);
				if any(&t86) {
					let t87: R<1>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t89[j], x15);
							t90[j] = t92;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
					} else {
						let t93 = splat(x15);
						t87 = i76407ef7fb0397e1(l, lid0, t86, x1, t93);
					}
					let t94 = ieb6bd288526c8513(l, lid0, t86, x0b, x0i, t87);
					let t95: R<1>;
					let t96 = bits(&t86);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(t94);
						let mut t99 = [0u32; 8];
						let mut t100 = t96;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t97[j], ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = t101;
						}
						t95 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						t95 = i6a7b18f3f38f0fb7(l, lid0, t86, x14, t94);
					}
					x14 = R([vbslq_u32(t86[0], t95[0], x14[0])]);
				}
				let t102: R<1> = R([vandq_u32(t70[0], live[0])]);
				let t103 = x15;
				x15 = x15.wrapping_add(1u32);
			}
			let t104: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x14 = R([veorq_u32(x14[0], t104[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x9);
				let mut t108 = [0u32; 8];
				let mut t109 = t106;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8);
					t108[j] = t110;
				}
				t105 = core::mem::transmute::<[u32; 8], R<1>>(t108);
			} else {
				t105 = i6cd760f636978dbc(l, lid0, live, x9);
			}
			let t111 = splat(1u32);
			x16 = R([vsubq_u32(t105[0], t111[0])]);
			let t112: R<1>;
			let t113 = bits(&live);
			if t113.count_ones() <= 2 {
				let t114 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t115 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t117 = [0u32; 8];
				let mut t118 = t113;
				while t118 != 0 {
					let j = t118.trailing_zeros() as usize;
					t118 &= t118 - 1;
					let t119 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
					t117[j] = t119;
				}
				t112 = core::mem::transmute::<[u32; 8], R<1>>(t117);
			} else {
				t112 = i7eaadaf05cc83777(l, lid0, live, x8, x7, x11, 4u32);
			}
			x17 = t112;
			let t120: R<1>;
			let t121 = bits(&live);
			if t121.count_ones() <= 2 {
				let t122 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t124 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t125 = [0u32; 8];
				let mut t126 = t121;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j], t124[j], 3u32);
					t125[j] = t127;
				}
				t120 = core::mem::transmute::<[u32; 8], R<1>>(t125);
			} else {
				t120 = i7eaadaf05cc83777(l, lid0, live, x8, x7, x11, 3u32);
			}
			let t128: R<1>;
			let t129 = bits(&live);
			if t129.count_ones() <= 2 {
				let t130 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t131 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t132 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t133 = [0u32; 8];
				let mut t134 = t129;
				while t134 != 0 {
					let j = t134.trailing_zeros() as usize;
					t134 &= t134 - 1;
					let t135 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t130[8 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j], 2u32);
					t133[j] = t135;
				}
				t128 = core::mem::transmute::<[u32; 8], R<1>>(t133);
			} else {
				t128 = i7eaadaf05cc83777(l, lid0, live, x8, x7, x11, 2u32);
			}
			let t136: R<1> = R([vsubq_u32(t128[0], t111[0])]);
			let t137: R<1> = R([vandq_u32(x14[0], t136[0])]);
			let t138 = splat(4u32);
			let t139: R<1> = R([vmulq_u32(t138[0], t137[0])]);
			x18 = R([vaddq_u32(t120[0], t139[0])]);
			let t140: R<1> = R([x18[0]]);
			let t141 = x8 + cat_w(t140, Z1);
			x19 = lda_u32(t141, live);
			let mut t142 = live;
			loop {
				let t143: R<1> = R([vcneq_u32(x19[0], t4[0])]);
				t142 = R([vandq_u32(t142[0], t143[0])]);
				if !any(&t142) { break; }
				let mut t144 = Z1;
				x20 = R([vsubq_u32(x19[0], t111[0])]);
				let t145: R<1>;
				let t146 = bits(&t142);
				if t146.count_ones() <= 2 {
					let t147 = core::mem::transmute::<R<2>, [u32; 16]>(x9);
					let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
					let mut t149 = [0u32; 8];
					let mut t150 = t146;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t147[8 + j] as u64) << 32 | t147[j] as u64) as usize as *const u8, t148[j]);
						t149[j] = t151 as u32;
					}
					t145 = core::mem::transmute::<[u32; 8], R<1>>(t149);
				} else {
					t145 = i1c16358baa90b734(l, lid0, t142, x9, x20);
				}
				let t152 = splat(0i32 as u32);
				let t153: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t145[0]), vreinterpretq_s32_u32(t152[0]))]);
				let t154: R<1> = R([vandq_u32(t142[0], t153[0])]);
				if any(&t154) {
					t144 = R([vorrq_u32(t144[0], t154[0])]);
				}
				let t155: R<1> = R([vbicq_u32(vandq_u32(t142[0], live[0]), t144[0])]);
				if any(&t155) {
					let t156: R<1>;
					let t157 = bits(&t155);
					if t157.count_ones() <= 2 {
						let mut t158 = [0u32; 8];
						let mut t159 = t157;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t161 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), t160);
							t158[j] = if t161 { u32::MAX } else { 0 };
						}
						t156 = core::mem::transmute::<[u32; 8], R<1>>(t158);
					} else {
						t156 = i6c98676ea913e5a0(l, lid0, t155, x0b.wrapping_add(208u64 as usize), x0i);
					}
					let t162: R<1> = R([vandq_u32(t155[0], t156[0])]);
					let mut t163: R<1> = t156;
					if any(&t162) {
						let t164: R<2>;
						let t165 = bits(&t162);
						if t165.count_ones() <= 2 {
							let t166 = core::mem::transmute::<R<2>, [u32; 16]>(x9);
							let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
							let mut t169 = [0u32; 16];
							let mut t170 = t165;
							while t170 != 0 {
								let j = t170.trailing_zeros() as usize;
								t170 &= t170 - 1;
								let t171 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j], t168[j]);
								let t172: u64 = t171 as u64;
								t169[j] = t172 as u32;
								t169[8 + j] = (t172 >> 32) as u32;
							}
							t164 = core::mem::transmute::<[u32; 16], R<2>>(t169);
						} else {
							t164 = ida10d64194e4ab8c(l, lid0, t162, x9, x20, x16);
						}
						let t173 = ix_on(t162, t0);
						let t174 = ld_u32(x0b.wrapping_add(208u64 as usize).wrapping_add(40u64 as usize) as *const u8, t173, 256);
						let t175: R<1> = R([t174[0]]);
						let t176 = ge64s(t164, cat_w(t175, Z1));
						t163 = R([vbslq_u32(t162[0], t176[0], t163[0])]);
					}
					let t177: R<1> = R([vandq_u32(t155[0], t163[0])]);
					if any(&t177) {
						t144 = R([vorrq_u32(t144[0], t177[0])]);
					}
					let t178: R<1> = R([vbicq_u32(vandq_u32(t155[0], live[0]), t144[0])]);
					if any(&t178) {
						let t179 = i0f0b4eb3089527f3(l, lid0, t178, x0b, x0i, x1, x9, x20);
						let t180: R<1> = R([vmvnq_u32(t179[0])]);
						let t181: R<1> = R([vandq_u32(t178[0], t180[0])]);
						if any(&t181) {
							t144 = R([vorrq_u32(t144[0], t181[0])]);
						}
						let t182: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t144[0])]);
						if any(&t182) {
							let t183 = splat(2147483648u32);
							let t184: R<1> = R([vorrq_u32(x20[0], t183[0])]);
							let t185: R<1>;
							let t186 = bits(&t182);
							if t186.count_ones() <= 2 {
								let t187 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t188 = core::mem::transmute::<R<1>, [u32; 8]>(t184);
								let t189 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t190 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
								let t191 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t192 = [0u32; 8];
								let mut t193 = t186;
								while t193 != 0 {
									let j = t193.trailing_zeros() as usize;
									t193 &= t193 - 1;
									let t194 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t187[j], t188[j], 1i32, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
									t192[j] = t194;
								}
								t185 = core::mem::transmute::<[u32; 8], R<1>>(t192);
							} else {
								let t195 = splat(1i32 as u32);
								t185 = i843f1389c2738eef(l, lid0, t182, x0b, x0i, x1, t184, t195, x4, x5, x6);
							}
							x6 = R([vbslq_u32(t182[0], t185[0], x6[0])]);
							if x3 {
								res = R([vbslq_u32(t182[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t182[0])]);
							}
						}
					}
				}
				let t196: R<1> = R([vandq_u32(t142[0], live[0])]);
				if any(&t196) {
					let t197: R<1> = R([vsubq_u32(x19[0], t111[0])]);
					let t198: R<1> = R([vmulq_u32(t138[0], t197[0])]);
					let t199: R<1> = R([vaddq_u32(x17[0], t198[0])]);
					let t200: R<1> = R([t199[0]]);
					let t201 = x8 + cat_w(t200, Z1);
					let t202 = lda_u32(t201, t196);
					x19 = R([vbslq_u32(t196[0], t202[0], x19[0])]);
				}
				t142 = R([vandq_u32(t142[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_wave`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40d7fc972253f69e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib46858e26e0899ab(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40ed6929fe7e0437(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t6);
		} else {
			t3 = ice66b0c7e9b39d53(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<1>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i49d7f23fe7ab4cee(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t19 = ia5a45f169e9f013d(l, lid0, t18, x4);
			}
			let t25: R<1> = R([vaddq_u32(x2[0], t19[0])]);
			res = R([vbslq_u32(t18[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t26) {
			let t27: R<1>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				t27 = ifffd04008e69d207(l, lid0, t26, x4);
			}
			let t33: R<1> = R([vaddq_u32(x2[0], t27[0])]);
			x2 = R([vbslq_u32(t26[0], t33[0], x2[0])]);
			let t34: R<1>;
			let t35 = bits(&t26);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				t34 = i096028717b329210(l, lid0, t26, x4);
			}
			x3 = t34;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_blocks`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4118083c6029fd66(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: *const u8, x9: *const u8, x10: *const u8, x11: *const u8, x12: *const u8, x13: *const u8, x14: *const u8, x15: *const u8, x16: *const u8, x17: *const u8, x18: *const u8, x19: *const u8, x20: *const u8) -> [u8; 168] {
	let mut x21 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x21.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	((x21.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1);
	((x21.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
	((x21.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x3);
	((x21.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(x4);
	((x21.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut *const u8).write_unaligned(x5);
	((x21.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut *const u8).write_unaligned(x6);
	((x21.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut *const u8).write_unaligned(x7);
	((x21.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut *const u8).write_unaligned(x8);
	((x21.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(x9);
	((x21.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut *const u8).write_unaligned(x10);
	((x21.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut *const u8).write_unaligned(x11);
	((x21.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut *const u8).write_unaligned(x12);
	((x21.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut *const u8).write_unaligned(x13);
	((x21.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut *const u8).write_unaligned(x14);
	((x21.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut *const u8).write_unaligned(x15);
	((x21.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut *const u8).write_unaligned(x16);
	((x21.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut *const u8).write_unaligned(x17);
	((x21.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut *const u8).write_unaligned(x18);
	((x21.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut *const u8).write_unaligned(x19);
	((x21.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut *const u8).write_unaligned(x20);
	res = ((x21.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

