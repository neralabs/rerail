//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_ixhash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i381bb61aabbf2dc4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 312);
	let t7: R<1> = R([vcgeq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10: R<1>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3af3ceb5f3563f73(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = i72ab192a562ec65d(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = R([vbslq_u32(t8[0], t10[0], t9[0])]);
	}
	let mut t16 = Z2;
	let t17: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t19 = splat64(0u64);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 312);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..1 { vst1q_u32(t22x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(8 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<1> = R([vld1q_u32(t22x.as_ptr().add(0))]);
		let t24: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
		let t25: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t30: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
		let t34: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = i58caedbc3407e706(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t43[r], t16[r])));
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
	let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([t50[0]]);
	let t52 = t46 + cat_w(t51, Z1);
	sta_u64(t52, live, t16);
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i382fbde85a53b908(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t0, 80);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat64(0i64 as u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	if any(&t6) {
		let t8 = ix_on(t6, x0i);
		let t9 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t8, 80);
		let t10 = i53f67c9294f978b8(l, lid0, t6, x0b, x0i, x1, t9);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t10[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `wv_proposer`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3857961c75c46049(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iff52c081f07cdcc8(l, lid0, live, x0b, x0i, x1);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = splat(12u32);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t4 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10 = splat(33423360u32);
	let t11: R<1> = R([vandq_u32(t9[0], t10[0])]);
	x4 = R([vshlq_u32(t11[0], vnegq_s32(vdupq_n_s32((17u32 & 31) as i32)))]);
	let t12 = splat(4294967295u32);
	x5 = t12;
	x6 = x1;
	let t13 = ix_on(live, t2);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
	let t15 = ie3f59bb709e17b41(l, lid0, live, t14, x1);
	let t16 = splat(2u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vceqq_u32(x4[0], t1[0])]);
	let t19: R<1> = R([vorrq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vbicq_u32(live[0], t19[0])]);
	let mut t21: R<1> = t19;
	if any(&t20) {
		let t22: R<1>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i1235668c851651b1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t22 = id0c9d755cae0e6e2(l, lid0, t20, x0b, x0i, x1);
		}
		t21 = R([vbslq_u32(t20[0], t22[0], t21[0])]);
	}
	let t28: R<1> = R([vandq_u32(live[0], t21[0])]);
	{
		res = R([vbslq_u32(t28[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		let t29 = ix_on(live, t2);
		let t30 = ld_u64(x0b as *const u8, t29, 120);
		let t31 = ix_on(live, t2);
		let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 120);
		let t33 = ix_on(live, t2);
		let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
		let t35 = ix_on(live, t2);
		let t36 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t35, 120);
		let t37 = ix_on(live, t2);
		let t38 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t37, 120);
		let t39 = ix_on(live, t2);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			t41 = iad5df55d7c5124bd(l, lid0, live, t40, x1);
		}
		let t48 = i1a56240d19f65836(l, lid0, live, t30, t32, t34, t36, t38, x0b.wrapping_add(40u64 as usize), x0i, t41, t12, t1, t1, t1, t12);
		x8 = 0u32;
		let mut t49 = live;
		loop {
			let t50: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))]);
			let t51: R<1> = R([vcneq_u32(t50[0], t1[0])]);
			let t52: R<1> = R([vandq_u32(vdupq_n_u32(if x8 < 8u32 { u32::MAX } else { 0 }), t51[0])]);
			t49 = R([vandq_u32(t49[0], t52[0])]);
			if !any(&t49) { break; }
			let mut t53 = Z1;
			let t54 = ix_on(t49, t2);
			let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 120);
			let t56: R<1>;
			let t57 = bits(&t49);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t60 = [0u32; 8];
				let mut t61 = t57;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
					t60[j] = t62;
				}
				t56 = core::mem::transmute::<[u32; 8], R<1>>(t60);
			} else {
				t56 = i6b371e870e33c626(l, lid0, t49, t55, x6);
			}
			let t63 = splat(4u32);
			let t64: R<1> = R([vmulq_u32(t63[0], t56[0])]);
			let t65 = splat(8u32);
			let t66: R<1> = R([vaddq_u32(t65[0], t64[0])]);
			let t67: R<1> = R([vmulq_u32(t63[0], t66[0])]);
			let t68: R<1> = R([vaddq_u32(x6[0], t67[0])]);
			x6 = R([vbslq_u32(t49[0], t68[0], x6[0])]);
			let t69: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))]);
			let t70 = splat(1u32);
			let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
			let t72: R<1> = R([vceqq_u32(t71[0], t1[0])]);
			let t73: R<1> = R([vbicq_u32(t49[0], t72[0])]);
			let mut t74: R<1> = t72;
			if any(&t73) {
				let t75: R<1>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i1235668c851651b1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t77[j]);
						t78[j] = vgetq_lane_u32::<0>(t80[0]);
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t75 = id0c9d755cae0e6e2(l, lid0, t73, x0b, x0i, x6);
				}
				t74 = R([vbslq_u32(t73[0], t75[0], t74[0])]);
			}
			let t81: R<1> = R([vandq_u32(t49[0], t74[0])]);
			if any(&t81) {
				t53 = R([vorrq_u32(t53[0], t81[0])]);
			}
			let t82: R<1> = R([vbicq_u32(vandq_u32(t49[0], live[0]), t53[0])]);
			if any(&t82) {
				let t83: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0], t70[0])]);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t82[0], t83[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				x9 = iff52c081f07cdcc8(l, lid0, t82, t48.as_ptr() as *const u8, 0u32, x6);
				let t84: R<1> = R([vcltq_u32(x9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t85: R<1> = R([vandq_u32(t82[0], t84[0])]);
				{
					(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t85[0], x9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
					x5 = R([vbslq_u32(t85[0], x6[0], x5[0])]);
				}
			}
			let t86: R<1> = R([vandq_u32(t49[0], live[0])]);
			let t87 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		res = R([vbslq_u32(live[0], x5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rx_backreference`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3872c408e79f54fa(l: &Launch, lid0: u32, x0: *const u8) -> R<1> {
	let mut x1 = [[0u8; 64]; 8];
	let mut x2 = [[0u8; 40]; 8];
	let mut x3 = Z1;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = ie66b65b1283b46b7(l, lid0, splat(u32::MAX), x0);
	for j in 0..8 { { core::ptr::copy(t0.as_ptr(), ((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 40); } }
	let t1 = Z1;
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stjf_u32(t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t3[j] as usize * 64));
	let t4 = words1(t2);
	stjf_u32(t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t4[j] as usize * 64));
	let t5 = words1(t2);
	stjf_u32(t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t5[j] as usize * 64));
	let t6 = splat(4294967295u32);
	let t7 = words1(t2);
	stjf_u32(t6, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t7[j] as usize * 64));
	let t8 = splat(1u32);
	let t9 = words1(t2);
	stjf_u32(t8, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t9[j] as usize * 64));
	let t10 = words1(t2);
	stjf_u32(t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t10[j] as usize * 64));
	let t11 = ie66b65b1283b46b7(l, lid0, splat(u32::MAX), x0);
	for j in 0..8 { { core::ptr::copy(t11.as_ptr(), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t12: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(40))]);
	let t13: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(40))]);
	let t14 = cat_w(lo(t12), lo(t13));
	let t15 = splat64((x2.as_mut_ptr() as *const u8) as usize as u64) + t14;
	let t16 = cat_w(lo(t15), hi(t15));
	x3 = i1b547d04eb2a2a8d(l, lid0, splat(u32::MAX), t16);
	let mut t17 = live;
	loop {
		let t18 = splat(0i32 as u32);
		let t19: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t18[0]))]);
		t17 = R([vandq_u32(t17[0], t19[0])]);
		if !any(&t17) { break; }
		let t20 = bits(&t17);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t22 = t20;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23: *const u8 = ((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				i5fffd785e18cc83e(l, lid0, t23, t21[j], x0);
			}
		} else {
			i6a0009e4afa1b264(l, lid0, t17, x1.as_mut_ptr() as *const u8, 0u32, x3, x0);
		}
		let t24: R<1> = R([vandq_u32(t17[0], live[0])]);
		let t25: R<1>;
		let t26 = bits(&t24);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 8];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t30 = i3d2e7eeda0beb197(l, lid0, t29);
				t27[j] = t30 as u32;
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t27);
		} else {
			let t31: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(40))]);
			let t32: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(40))]);
			let t33 = cat_w(lo(t31), lo(t32));
			let t34 = splat64((x2.as_mut_ptr() as *const u8) as usize as u64) + t33;
			let t35 = cat_w(lo(t34), hi(t34));
			t25 = i1b547d04eb2a2a8d(l, lid0, t24, t35);
		}
		x3 = t25;
	}
	let t36 = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t2, 64);
	res = R([vcneq_u32(t36[0], t1[0])]);
	return res;
}

/// `k0_is_shape`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38a8574798026342(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = eq64((*x0)[28], splat64(0i64 as u64));
	let t1: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = i556e993bc294b943(l, lid0, t1, &mut (*x0), x1);
		let t4 = splat(18u32);
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vbslq_u32(t1[0], t5[0], t2[0])]);
	}
	let t6: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		x2 = ic893dc187270bc1e(l, lid0, live, &mut (*x0), x1, 2u32);
		let t8 = splat(4294967295u32);
		let t9: R<1> = R([vcneq_u32(x2[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = i97b09f2a8134fd28(l, lid0, t10, &mut (*x0), x2);
			let t13 = eq64(t12, (*x0)[28]);
			t11 = R([vbslq_u32(t10[0], t13[0], t11[0])]);
		}
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38f8187d371fb9e8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vcleq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(2u32);
		let t5: R<1> = R([vceqq_u32(x1[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i36459058a5d01fbd(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = core::mem::transmute::<[u32; 8], R<1>>(t11);
			} else {
				t7 = ifafffa1b7f841489(l, lid0, t6, x0, x2);
			}
			let t14 = Z1;
			let t15: R<1> = R([vcneq_u32(t7[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t6[0], t15[0])]);
			let mut t17: R<1> = t15;
			if any(&t16) {
				let t18: R<1>;
				let t19 = bits(&t16);
				if t19.count_ones() <= 2 {
					let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t22 = [0u32; 8];
					let mut t23 = t19;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = id118a89769277ec0(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j]);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t18 = core::mem::transmute::<[u32; 8], R<1>>(t22);
				} else {
					t18 = i43453b6cdd336ad2(l, lid0, t16, x0, x2);
				}
				let t25 = splat(4294967295u32);
				let t26: R<1> = R([vcneq_u32(t18[0], t25[0])]);
				t17 = R([vbslq_u32(t16[0], t26[0], t17[0])]);
			}
			res = R([vbslq_u32(t6[0], t17[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t27 = splat(3u32);
			let t28: R<1> = R([vceqq_u32(x1[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
			if any(&t29) {
				let t30: R<1>;
				let t31 = bits(&t29);
				if t31.count_ones() <= 2 {
					let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t34 = [0u32; 8];
					let mut t35 = t31;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = ie2a2cba7e0a1fbb0(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
						t34[j] = vgetq_lane_u32::<0>(t36[0]);
					}
					t30 = core::mem::transmute::<[u32; 8], R<1>>(t34);
				} else {
					t30 = ic4129425cb16892e(l, lid0, t29, x0, x2);
				}
				let t37: R<1> = R([vandq_u32(t29[0], t30[0])]);
				let mut t38: R<1> = t30;
				if any(&t37) {
					let t39: R<1>;
					let t40 = bits(&t37);
					if t40.count_ones() <= 2 {
						let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
						let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t43 = [0u32; 8];
						let mut t44 = t40;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = id118a89769277ec0(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
							t43[j] = vgetq_lane_u32::<0>(t45[0]);
						}
						t39 = core::mem::transmute::<[u32; 8], R<1>>(t43);
					} else {
						t39 = i43453b6cdd336ad2(l, lid0, t37, x0, x2);
					}
					let t46 = splat(4294967295u32);
					let t47: R<1> = R([vcneq_u32(t39[0], t46[0])]);
					t38 = R([vbslq_u32(t37[0], t47[0], t38[0])]);
				}
				res = R([vbslq_u32(t29[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t29[0])]);
			}
			if any(&live) {
				let t48 = splat(4u32);
				let t49: R<1> = R([vceqq_u32(x1[0], t48[0])]);
				let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
				if any(&t50) {
					let t51: R<1>;
					let t52 = bits(&t50);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
						let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t55 = [0u32; 8];
						let mut t56 = t52;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i1cba9b614f67d330(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = t57;
						}
						t51 = core::mem::transmute::<[u32; 8], R<1>>(t55);
					} else {
						t51 = id7ff4ee21ded30b0(l, lid0, t50, x0, x2);
					}
					let t58 = Z1;
					let t59: R<1> = R([vcneq_u32(t51[0], t58[0])]);
					res = R([vbslq_u32(t50[0], t59[0], res[0])]);
					live = R([vbicq_u32(live[0], t50[0])]);
				}
				if any(&live) {
					let t60 = splat(5u32);
					let t61: R<1> = R([vceqq_u32(x1[0], t60[0])]);
					let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
					if any(&t62) {
						x3 = splat64(0i64 as u64);
						let t63 = i43b0716fb8c8bbc3(l, lid0, t62, x0, x2, &mut x3);
						let t64: R<1> = R([vbicq_u32(t62[0], t63[0])]);
						let mut t65: R<1> = t63;
						if any(&t64) {
							let t66: R<1>;
							let t67 = bits(&t64);
							if t67.count_ones() <= 2 {
								let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
								let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
								let mut t70 = [0u32; 8];
								let mut t71 = t67;
								while t71 != 0 {
									let j = t71.trailing_zeros() as usize;
									t71 &= t71 - 1;
									let t72: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t73 = ia8c33ff33ce6becf(l, lid0, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], t72);
									t70[j] = vgetq_lane_u32::<0>(t73[0]);
								}
								t66 = core::mem::transmute::<[u32; 8], R<1>>(t70);
							} else {
								let t74 = iota(0u32);
								let t75: R<1> = R([vmulq_u32(t74[0], vdupq_n_u32(24))]);
								let t76: R<1> = R([vmulhiq_u32(t74[0], vdupq_n_u32(24))]);
								let t77 = cat_w(lo(t75), lo(t76));
								let t78 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t77;
								let t79 = cat_w(lo(t78), hi(t78));
								t66 = ibbaf9df67f54aac7(l, lid0, t64, x0, x2, t79);
							}
							t65 = R([vbslq_u32(t64[0], t66[0], t65[0])]);
						}
						res = R([vbslq_u32(t62[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t62[0])]);
					}
					if any(&live) {
						let t80 = Z1;
						let t81: R<1> = R([vceqq_u32(x2[0], t80[0])]);
						res = R([vbslq_u32(live[0], t81[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `enc_stats`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39241de8744e7968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned((x0.wrapping_add((x1 as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(48u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(60u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(64u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(72u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(80u32) as u64) as usize) as *const i64).read_unaligned());
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i392d22ecb8754221(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = ix_on(t4, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8: R<1> = R([x2[0]]);
		let t9 = t7 + cat_w(t8, Z1);
		let t10 = lda_u8(t9, t4);
		let t11 = splat(123i32 as u32);
		let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
		t5 = R([vbslq_u32(t4[0], t12[0], t5[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t13) {
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(x2[0], t14[0])]);
		x3 = R([vbslq_u32(t13[0], t15[0], x3[0])]);
		x4 = R([vbslq_u32(t13[0], x3[0], x4[0])]);
		let mut t16 = t13;
		loop {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words1(x4);
					t22[j] = x4_j as u32;
					x4 = regs1(t22);
				}
				break;
			}
			let t23 = ix_on(t16, t0);
			let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 24);
			let t25: R<1> = R([vcltq_u32(x4[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t16[0], t25[0])]);
			let mut t27: R<1> = t25;
			if any(&t26) {
				let t28 = ix_on(t26, t0);
				let t29 = ld_u64(x0b as *const u8, t28, 24);
				let t30: R<1> = R([x4[0]]);
				let t31 = t29 + cat_w(t30, Z1);
				let t32 = lda_u8(t31, t26);
				let t33 = splat(125i32 as u32);
				let t34: R<1> = R([vcneq_u32(t32[0], t33[0])]);
				t27 = R([vbslq_u32(t26[0], t34[0], t27[0])]);
			}
			t16 = R([vandq_u32(t16[0], t27[0])]);
			if !any(&t16) { break; }
			let t35: R<1> = R([vandq_u32(t16[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t13, t0);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 24);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t13[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t13[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t14[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t13[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t0);
		let t46 = ld_u64(x0b as *const u8, t45, 24);
		let t47 = ix_on(t44, t0);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 24);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
			let mut t54 = [0u32; 8];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 8], R<1>>(t54);
		} else {
			t49 = i10dfb54ebaf6a1b2(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = R([vbslq_u32(t44[0], t49[0], x5[0])]);
		x4 = R([vbslq_u32(t44[0], t49[0], x4[0])]);
		let t57 = splat(4294967295u32);
		let t58: R<1> = R([vceqq_u32(x4[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t44[0], t58[0])]);
		{
			res = R([vbslq_u32(t59[0], t57[0], res[0])]);
			live = R([vbicq_u32(live[0], t59[0])]);
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t0);
		let t61 = ld_u64(x0b as *const u8, t60, 24);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 8], R<1>>(t67);
		} else {
			t62 = ibf118471dbc77c47(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t70 = splat(4294967295u32);
		let t71: R<1> = R([vceqq_u32(x6[0], t70[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			res = R([vbslq_u32(t72[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t72[0])]);
		}
		if any(&live) {
			let t73 = splat(55296u32);
			let t74: R<1> = R([vcgeq_u32(x6[0], t73[0])]);
			let t75 = splat(56320u32);
			let t76: R<1> = R([vcltq_u32(x6[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(t74[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(live[0], t77[0])]);
			let mut t79: R<1> = t77;
			if any(&t78) {
				let t80 = splat(1u32);
				let t81: R<1> = R([vaddq_u32(x5[0], t80[0])]);
				let t82 = ix_on(t78, t0);
				let t83 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t82, 24);
				let t84: R<1> = R([vcltq_u32(t81[0], t83[0])]);
				t79 = R([vbslq_u32(t78[0], t84[0], t79[0])]);
			}
			let t85: R<1> = R([vandq_u32(live[0], t79[0])]);
			let mut t86: R<1> = t79;
			if any(&t85) {
				let t87 = ix_on(t85, t0);
				let t88 = ld_u64(x0b as *const u8, t87, 24);
				let t89: R<1> = R([x5[0]]);
				let t90 = t88 + cat_w(t89, Z1);
				let t91 = lda_u8(t90, t85);
				let t92 = splat(92i32 as u32);
				let t93: R<1> = R([vceqq_u32(t91[0], t92[0])]);
				t86 = R([vbslq_u32(t85[0], t93[0], t86[0])]);
			}
			let t94: R<1> = R([vandq_u32(live[0], t86[0])]);
			let mut t95: R<1> = t86;
			if any(&t94) {
				let t96 = ix_on(t94, t0);
				let t97 = ld_u64(x0b as *const u8, t96, 24);
				let t98 = splat(1u32);
				let t99: R<1> = R([vaddq_u32(x5[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t97 + cat_w(t100, Z1);
				let t102 = lda_u8(t101, t94);
				let t103 = splat(117i32 as u32);
				let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
				t95 = R([vbslq_u32(t94[0], t104[0], t95[0])]);
			}
			let t105: R<1> = R([vandq_u32(live[0], t95[0])]);
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 24);
				let t108 = splat(2u32);
				let t109: R<1> = R([vaddq_u32(x5[0], t108[0])]);
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 24);
				let t112: R<1>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = core::mem::transmute::<R<2>, [u32; 16]>(t107);
					let t115 = core::mem::transmute::<R<1>, [u32; 8]>(t109);
					let t116 = core::mem::transmute::<R<1>, [u32; 8]>(t111);
					let mut t117 = [0u32; 8];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
						t117[j] = t119;
					}
					t112 = core::mem::transmute::<[u32; 8], R<1>>(t117);
				} else {
					t112 = i10dfb54ebaf6a1b2(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t120: R<1> = R([vceqq_u32(x7[0], t70[0])]);
				let mut t121 = Z1;
				let t122: R<1> = R([vandq_u32(t105[0], t120[0])]);
				let t123: R<1> = R([vbicq_u32(t105[0], t120[0])]);
				{
					t121 = R([vbslq_u32(t122[0], t70[0], t121[0])]);
				}
				if any(&t123) {
					let t124 = ix_on(t123, t0);
					let t125 = ld_u64(x0b as *const u8, t124, 24);
					let t126: R<1> = R([vaddq_u32(x5[0], t108[0])]);
					let t127: R<1>;
					let t128 = bits(&t123);
					if t128.count_ones() <= 2 {
						let t129 = core::mem::transmute::<R<2>, [u32; 16]>(t125);
						let t130 = core::mem::transmute::<R<1>, [u32; 8]>(t126);
						let t131 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t132 = [0u32; 8];
						let mut t133 = t128;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t129[8 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j], t131[j]);
							t132[j] = t134;
						}
						t127 = core::mem::transmute::<[u32; 8], R<1>>(t132);
					} else {
						t127 = ibf118471dbc77c47(l, lid0, t123, t125, t126, x7);
					}
					t121 = R([vbslq_u32(t123[0], t127[0], t121[0])]);
				}
				x8 = t121;
				let t135: R<1> = R([vcgeq_u32(x8[0], t75[0])]);
				let t136 = splat(57344u32);
				let t137: R<1> = R([vcltq_u32(x8[0], t136[0])]);
				let t138: R<1> = R([vandq_u32(t135[0], t137[0])]);
				let t139: R<1> = R([vandq_u32(t105[0], t138[0])]);
				if any(&t139) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t139[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t140: R<1> = R([vsubq_u32(x6[0], t73[0])]);
					let t141: R<1> = R([vshlq_u32(t140[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t142 = splat(65536u32);
					let t143: R<1> = R([vaddq_u32(t142[0], t141[0])]);
					let t144: R<1> = R([vsubq_u32(x8[0], t75[0])]);
					let t145: R<1> = R([vaddq_u32(t143[0], t144[0])]);
					res = R([vbslq_u32(t139[0], t145[0], res[0])]);
					live = R([vbicq_u32(live[0], t139[0])]);
				}
			}
			if any(&live) {
				let t146: R<1>;
				let t147 = bits(&live);
				if t147.count_ones() <= 2 {
					let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t149 = [0u32; 8];
					let mut t150 = t147;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t148[j]);
						t149[j] = if t151 { u32::MAX } else { 0 };
					}
					t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
				} else {
					t146 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t152 = Z1;
				let t153: R<1> = R([vandq_u32(live[0], t146[0])]);
				let t154: R<1> = R([vbicq_u32(live[0], t146[0])]);
				{
					t152 = R([vbslq_u32(t153[0], x6[0], t152[0])]);
				}
				{
					t152 = R([vbslq_u32(t154[0], t70[0], t152[0])]);
				}
				res = R([vbslq_u32(live[0], t152[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `i128_pick`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39424e0107048d74(l: &Launch, lid0: u32, k: R<1>, x0: bool, x1: *const u8, x2: *const u8) -> [u8; 16] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x2 as *const u64).read_unaligned();
    let a2: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x2.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	let t0: u64;
	if x0 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x3_0 = t0;
	let t1: i64;
	if x0 {
		t1 = a2;
	} else {
		t1 = a3;
	}
	x3_8 = t1;
	let mut t2 = [0u8; 16];
	(t2.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	res = (t2.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `stat_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i395bdb0745a0efda(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-10))]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = splat(24u32);
	res = R([vmulq_u32(t3[0], t2[0])]);
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39744ced93c9e87a(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = i1ce004b41c940797(l, lid0, x7, x8);
		if ((x4) as u64 + 7) < ((x8) as u64) {
		} else if (((x4) as u64 + 7) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			{
				let t4 = x7 + x9;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], x7[r])));
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(7u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<1> = R([x7[0]]);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<1> = R([t11[0]]);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t12)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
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
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 8];
	let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x14_0);
	for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[8 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..8 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rel_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i398c60dd4b7562e7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<1>, x4: u32, x5: bool) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = ix_on(live, t1);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcgtq_u32(x6[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		t5 = R([vbslq_u32(t6[0], x6[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x7 = t5;
	let t8: u32;
	if ((x4) > (16u32)) {
		t8 = x4;
	} else {
		t8 = 16u32;
	}
	x8 = t8;
	let t9 = splat(16u32);
	let t10: R<1> = R([vmulq_u32(t9[0], x7[0])]);
	let t11 = splat(8u32);
	x9 = i54fb8c1b97ac96db(l, lid0, live, arg5, x2, t10, t11);
	x10 = ifbf29e6a87ce9f48(l, lid0, live, arg5, x2, 120u32.wrapping_mul(x8), 8u32);
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x9[0], t12[0])]);
	let t14: R<1> = R([vceqq_u32(x10[0], t12[0])]);
	let t15: R<1> = R([vorrq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
	{
		let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t16[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t18 = live;
		loop {
			let t19 = splat(x11);
			let t20: R<1> = R([vcltq_u32(t19[0], x6[0])]);
			t18 = R([vandq_u32(t18[0], t20[0])]);
			if !any(&t18) { break; }
			let t21 = splat(16u32.wrapping_mul(x11));
			let t22: R<1> = R([vaddq_u32(x9[0], t21[0])]);
			let t23 = splat64(9223372036854775807i64 as u64);
			let t24 = words1(t22);
			stj_u64(t18, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
			let t25 = splat(16u32.wrapping_mul(x11));
			let t26: R<1> = R([vaddq_u32(x9[0], t25[0])]);
			let t27: R<1> = R([vaddq_u32(t26[0], t11[0])]);
			let t28 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			let t29 = words1(t27);
			stj_u64(t18, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t31 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 120u32.wrapping_mul(x8)) { break; }
			let t32 = splat(x12);
			let t33: R<1> = R([vaddq_u32(x10[0], t32[0])]);
			let t34 = splat64(0u64);
			let t35 = words1(t33);
			stj_u64(live, t34, |j| (x0 as *mut u8).add(t35[j] as usize * 1));
			x12 = x12.wrapping_add(8u32);
		}
		let t36 = splat(120u32);
		let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t39[j], t40[j], t41[j], 8u32);
			}
		} else {
			i2fda202160dbcb07(l, lid0, live, x0, t37, x9, x6, 8u32);
		}
		let t43 = splat(112u32);
		let t44: R<1> = R([vaddq_u32(x3[0], t43[0])]);
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t46[j], t47[j], x8, 8u32);
			}
		} else {
			let t49 = splat(x8);
			i2fda202160dbcb07(l, lid0, live, x0, t44, x10, t49, 8u32);
		}
		if x5 {
			let t50: R<1> = R([vmulq_u32(t11[0], x7[0])]);
			x13 = i54fb8c1b97ac96db(l, lid0, live, arg5, x2, t50, t11);
			let t51: R<1> = R([vceqq_u32(x13[0], t12[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t52[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t54 = live;
				loop {
					let t55 = splat(x14);
					let t56: R<1> = R([vcltq_u32(t55[0], x7[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = splat(8u32.wrapping_mul(x14));
					let t58: R<1> = R([vaddq_u32(x13[0], t57[0])]);
					let t59 = splat64(0u64);
					let t60 = words1(t58);
					stj_u64(t54, t59, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t63 = splat(216u32);
				let t64: R<1> = R([vaddq_u32(x3[0], t63[0])]);
				let t65: R<1> = R([vmulq_u32(t11[0], x6[0])]);
				let t66 = bits(&live);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 8]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
					let t69 = core::mem::transmute::<R<1>, [u32; 8]>(t65);
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t67[j], t68[j], t69[j], 1u32);
					}
				} else {
					i2fda202160dbcb07(l, lid0, live, x0, t64, x13, t65, 1u32);
				}
			}
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_map_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39950462d9c3b019(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39a4a961c3a90a2e(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i18bd3816eefd2f18(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0 as u64);
	return res;
}

/// `merge_encplan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39bffd854542be58(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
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

/// `runs_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39d22d4a3cbc8516(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = 0u32;
	x4 = i6cd760f636978dbc(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], x3);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			let t11 = splat(x3);
			t3 = ida10d64194e4ab8c(l, lid0, t0, x0, x1, t11);
		}
		let t12: R<2>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], x3);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			let t20 = splat(x3);
			t12 = ida10d64194e4ab8c(l, lid0, t0, x0, x2, t20);
		}
		let t21 = ne64(t3, t12);
		let t22: R<1> = R([vandq_u32(t0[0], t21[0])]);
		{
			let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t22[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		let t24: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t25 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39ddfefbe60e89a1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5bff8852ccb1ac8f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5bff8852ccb1ac8f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_xfits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a06355f6158ba53(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x5);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat(x5);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x6 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<1> = R([x6[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 120);
			let t32 = splat(x5);
			let t33 = i3bd8a1c2c134cf02(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 120);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 120);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 120);
			let t40 = splat(4u32);
			let t41: R<1> = R([vaddq_u32(x6[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t39 + cat_w(t42, Z1);
			let t44 = lda_u32(t43, t27);
			let t45: R<1> = R([vshlq_u32(t44[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t46 = splat(255u32);
			let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
			let t48 = i3bd8a1c2c134cf02(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50: R<1> = R([vandq_u32(t27[0], t49[0])]);
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		let t52: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t52) {
			let t53: R<1>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t56 = [0u32; 8];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = iba64bcb0fbfef3e6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t55[j], x5);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
				}
				t53 = core::mem::transmute::<[u32; 8], R<1>>(t56);
			} else {
				t53 = i4ef99543966baa7e(l, lid0, t52, x0b, x0i, x1, x5);
			}
			let t59: R<1> = R([vandq_u32(t52[0], t53[0])]);
			let mut t60: R<1> = t53;
			if any(&t59) {
				let t61 = ix_on(t59, t1);
				let t62 = ld_u64(x0b as *const u8, t61, 120);
				let t63 = ix_on(t59, t1);
				let t64 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t63, 120);
				let t65 = splat(x5);
				let t66 = i3bd8a1c2c134cf02(l, lid0, t59, t62, t64, x2, x3, x4, t65);
				let t67 = i4c2f5cb5d57016f3(l, lid0, t59, x0b, x0i, x1, x5);
				let t68 = ne64(t66, t67);
				t60 = R([vbslq_u32(t59[0], t68[0], t60[0])]);
			}
			let t69: R<1> = R([vandq_u32(t52[0], t60[0])]);
			{
				let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t69[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], t69[0])]);
			}
		}
		let t71: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t72 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t73[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a3feb5baa73697f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 192);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 192);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i76ba6c18d34bf5db(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 192);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 192);
			let t24 = ie26c776c012e6ba3(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = ie6dfbb56dc12d7be(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a417d984f1399d3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i31f7530610fb2bd1(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `consolidate_encsum_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a552e4c8260414d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `rl_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aa6a4c763945fa8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = i828c124575596902(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = i828c124575596902(l, lid0, live, x0, x3, x4, t4);
			let t6 = x8 as usize;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = i152da2964a08f4dd(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x9[0]);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t19 = icec95f702faee30a(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28: R<1> = R([vaddq_u32(x9[1][0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t19 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t32[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ac55dc66eb1005f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
	let t1 = i094ffa6fb960e195(l, lid0, live, t0);
	let t2: u32;
	if t1 {
		t2 = 5u32;
	} else {
		let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
		t2 = ibac9934e9ebabcf0(l, lid0, live, t3);
	}
	res = t2;
	return res;
}

/// `ix_ordered`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af3ceb5f3563f73(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ia5efe7b374f5c47b(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `wv_map_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af8102230ee64f8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z1;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = ia346d8ac53f5ba74(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = R([vandq_u32(t0[0], t1[0])]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x8[0])]);
		let t6 = splat(328u32);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x10[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			res = R([vbslq_u32(t11[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t12: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t12) {
			let t13: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t14 = splat(7u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vceqq_u32(t15[0], x3[0])]);
			let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = ia1a4bba8491ea60d(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
			}
			let t20: R<1> = R([vandq_u32(t12[0], t18[0])]);
			{
				res = R([vbslq_u32(t20[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			let t21: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t21) {
				let t22 = splat(1u32);
				let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
				let t24 = splat(x7);
				x8 = R([vandq_u32(t23[0], t24[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `shape_ix_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b4fe6801cb6dab9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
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

/// `sk_reg`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3baf8410a39a5cfd(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(56u64 as u32) as u32;
	return res;
}

/// `ord_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bc1f18c01000776(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4 = splat(x1);
	let t5: R<1> = R([vcltq_u32(t3[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		let t10 = splat(x1);
		t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t11 = R([vandq_u32(t11[0], t12[0])]);
		if !any(&t11) { break; }
		let t13: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t14: R<1> = R([vandq_u32(t11[0], t13[0])]);
		let mut t15: R<1> = t13;
		if any(&t14) {
			let t16 = ia09bbbf3a58217a3(l, lid0, t14, x0, x6, x2);
			t15 = R([vbslq_u32(t14[0], t16[0], t15[0])]);
		}
		let mut t17 = Z1;
		let t18: R<1> = R([vandq_u32(t11[0], t15[0])]);
		let t19: R<1> = R([vbicq_u32(t11[0], t15[0])]);
		{
			let t20 = splat(1u32);
			t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
		}
		{
			let t21 = Z1;
			t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
		}
		let t22: R<1> = R([vaddq_u32(x5[0], t17[0])]);
		x5 = R([vbslq_u32(t11[0], t22[0], x5[0])]);
		let t23: R<1> = R([vandq_u32(t11[0], live[0])]);
		let t24 = splat(1u32);
		let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `rl_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bd8a1c2c134cf02(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = if51983b66f5be3e4(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = if51983b66f5be3e4(l, lid0, live, x0, x3, x4, t4);
			let t6 = x8 as usize;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = id370b6b7d97d9de2(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x9[0]);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t19 = icec95f702faee30a(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28: R<1> = R([vaddq_u32(x9[1][0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t19 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t32[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c46e1469933f40d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(40usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_port`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c9670dfa41a49a7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i59f27088b8cc8d38(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = splat64(x2 as usize as u64);
	let t1 = splat(2u32);
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat(0i32 as u32);
	let t6: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t4[0]), vreinterpretq_s32_u32(t5[0]))]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ia86fc9e79bc454af(l, lid0, splat(u32::MAX), x0, x1, x2, t11[j], x4);
				t12[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t9 = i1dfa2587f22159a6(l, lid0, t7, x0, x1, x2, x3, x4);
		}
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(t9[0], t15[0])]);
		t8 = R([vbslq_u32(t7[0], t16[0], t8[0])]);
	}
	x7 = t8;
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], x7[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], x7[0])]);
	{
		let t20 = splat(2147483648u32);
		t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
	}
	{
		let t21 = Z1;
		t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
	}
	res = R([vorrq_u32(x6[0], t17[0])]);
	return res;
}

/// `wave_head_size_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cc019015879edae(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_below`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ceeef90e12ee1bb(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: i64) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(184usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(192usize) as *mut i64).write_unaligned(x2);
}

/// `rr_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d0fc5d036c0fbdf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i8b8f2f81eb506d91(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i36459058a5d01fbd(l, lid0, splat(u32::MAX), x0, t5[j]);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat64(x0 as usize as u64);
			t3 = ifafffa1b7f841489(l, lid0, t0, t9, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), x0, x1, t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x1);
			t14 = iaac5add01b2a5aa3(l, lid0, t13, t20, t21, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d250de784828924(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i88c3c4bed7b97d71(l, lid0, live, x0, x1, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `text_byte`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d2e7eeda0beb197(l: &Launch, lid0: u32, x0: *const u8) -> i32 {
	let mut live = splat(u32::MAX);
	let mut res: i32 = 0;
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = i20314e11e3ac2a15(l, lid0, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
		(x0.wrapping_add(32usize) as *mut u32).write_unaligned(t0);
		(x0.wrapping_add(36usize) as *mut u32).write_unaligned(0u32);
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (0u32)) {
			res = -1i32;
			return res;
		}
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (4294967295u32)) {
			res = -2i32;
			return res;
		}
	}
	let t1 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	(x0.wrapping_add(36usize) as *mut u32).write_unaligned((x0.wrapping_add(36usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_shr(8u32.wrapping_mul(t1) as u32) & 255u32) as i32;
	return res;
}

/// `enc_run_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d49996704c59a86(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11] = [Z1; 7];
	let [mut x3, mut x10, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t1, 192);
	let t2 = addrs_w(x3, live);
	let t3 = Z1;
	x4 = t3;
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 32);
	let t7 = splat(128u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = splat(1u32);
	let t10: R<1> = R([vsubq_u32(t8[0], t9[0])]);
	x5 = R([vshlq_u32(t10[0], vdupq_n_s32(-7))]);
	let mut t11 = live;
	loop {
		let t12 = bits(&t11);
		if t12.count_ones() <= 2 {
			let mut t13 = t12;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t14[j];
				let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let mut x3_j: *const u8 = ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8;
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t16[j];
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t17[j];
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t18[j];
				loop {
					if !(x5_j.wrapping_sub(x4_j) > 1u32) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x6_j).wrapping_mul((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(60u32)) as u64) as usize) as *const u32).read_unaligned()) <= (x2_j)) {
						x4_j = x6_j;
					} else {
						x5_j = x6_j;
					}
				}
				let mut t19 = words1(x4);
				t19[j] = x4_j as u32;
				x4 = regs1(t19);
				let mut t20 = words1(x5);
				t20[j] = x5_j as u32;
				x5 = regs1(t20);
				let mut t21 = words1(x6);
				t21[j] = x6_j as u32;
				x6 = regs1(t21);
			}
			break;
		}
		let t22: R<1> = R([vsubq_u32(x5[0], x4[0])]);
		let t23: R<1> = R([vcgtq_u32(t22[0], t9[0])]);
		t11 = R([vandq_u32(t11[0], t23[0])]);
		if !any(&t11) { break; }
		let t24: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t24[0], vdupq_n_s32(-1))]);
		let t25 = ix_on(t11, t4);
		let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 32);
		let t27 = ix_on(t11, t4);
		let t28 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t27, 32);
		let t29: R<1> = R([vmulq_u32(x6[0], t28[0])]);
		let t30: R<1> = R([vaddq_u32(t26[0], t29[0])]);
		let t31 = splat(60u32);
		let t32: R<1> = R([vaddq_u32(t30[0], t31[0])]);
		let t33: R<1> = R([t32[0]]);
		let t34 = x3 + cat_w(t33, Z1);
		let t35 = lda_u32(t34, t11);
		let t36: R<1> = R([vcleq_u32(t35[0], x2[0])]);
		let t37: R<1> = R([vandq_u32(t11[0], t36[0])]);
		{
			x4 = R([vbslq_u32(t37[0], x6[0], x4[0])]);
		}
		let t38: R<1> = R([vbicq_u32(t11[0], t36[0])]);
		{
			x5 = R([vbslq_u32(t38[0], x6[0], x5[0])]);
		}
	}
	x7 = R([vmulq_u32(x4[0], t7[0])]);
	let t39 = ix_on(live, t4);
	let t40 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t39, 32);
	let t41: R<1> = R([vaddq_u32(x7[0], t7[0])]);
	x8 = i64966da535ac2d9c(l, lid0, live, t40, t41);
	let t42 = ix_on(live, t4);
	let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 32);
	let t44 = ix_on(live, t4);
	let t45 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t44, 32);
	let t46: R<1> = R([vmulq_u32(x4[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t43[0], t46[0])]);
	let t48 = splat(60u32);
	let t49: R<1> = R([vaddq_u32(t47[0], t48[0])]);
	let t50: R<1> = R([t49[0]]);
	let t51 = x3 + cat_w(t50, Z1);
	x9 = lda_u32(t51, live);
	let t52: R<1> = R([vcgtq_u32(x7[0], t3[0])]);
	let mut t53 = Z2;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	if any(&t54) {
		let t56: R<1> = R([vsubq_u32(x7[0], t9[0])]);
		let t57 = iad16421a90c3c03b(l, lid0, t54, x0b, x0i, x1b, x1i, t56);
		t53 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t57[r], t53[r])));
	}
	{
		let t58 = splat64(0i64 as u64);
		t53 = R(core::array::from_fn(|r| vbslq_u32(t55[0], t58[r], t53[r])));
	}
	x10 = t53;
	x11 = x7;
	let mut t59 = live;
	loop {
		let t60: R<1> = R([vcltq_u32(x11[0], x8[0])]);
		t59 = R([vandq_u32(t59[0], t60[0])]);
		if !any(&t59) { break; }
		x12 = iad16421a90c3c03b(l, lid0, t59, x0b, x0i, x1b, x1i, x11);
		let t61: R<1> = R([vceqq_u32(x11[0], t3[0])]);
		let t62 = ne64(x12, x10);
		let t63: R<1> = R([vorrq_u32(t61[0], t62[0])]);
		let t64: R<1> = R([vandq_u32(t59[0], t63[0])]);
		if any(&t64) {
			let t65: R<1> = R([vceqq_u32(x9[0], x2[0])]);
			let t66: R<1> = R([vandq_u32(t64[0], t65[0])]);
			{
				res = R([vbslq_u32(t66[0], x11[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t67: R<1> = R([vandq_u32(t64[0], live[0])]);
			if any(&t67) {
				let t68 = x9;
				x9 = R([vsubq_u32(x9[0], t67[0])]);
			}
		}
		let t69: R<1> = R([vandq_u32(t59[0], live[0])]);
		if any(&t69) {
			x10 = x12;
		}
		let t70: R<1> = R([vandq_u32(t59[0], live[0])]);
		let t71: R<1> = R([vaddq_u32(x11[0], t9[0])]);
		let t72 = x11;
		x11 = t71;
		t59 = R([vandq_u32(t59[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `semi_change_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d5e504d33c391a9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib6dea6191f6242a9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib6dea6191f6242a9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `pl_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d7f4ce18a0168fa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1f: u32, x1s: u32) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	let t1: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(0u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t2[j] as usize * 1));
	let t3: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t4 = words1(t3);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
	let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(408u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t6 = words1(t5);
	stj_u64(live, t0, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
	let t7 = Z1;
	let t8: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t9 = words1(t8);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t9[j] as usize * 1));
	let t10: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(20u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t11 = words1(t10);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(416u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t13 = words1(t12);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
	let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(420u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
	let t15 = words1(t14);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t16 = splat((x2 as u8) as u32);
		let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(24u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t18 = words1(t17);
		stj_u8(live, t16, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
		let t19 = splat(0u8 as u32);
		let t20: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(88u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t21 = words1(t20);
		stj_u8(live, t19, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(152u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t23 = words1(t22);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
		let t24: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(424u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t25 = words1(t24);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
		let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(680u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t27 = words1(t26);
		stj_u32(live, t7, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
		let t28: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(936u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t29 = words1(t28);
		stj_u64(live, t0, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = splat(4294967295u32);
		let t31: R<1> = R([vmlaq_u32(vdupq_n_u32(x1f.wrapping_add(1448u32).wrapping_add(4u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(x1s))]);
		let t32 = words1(t31);
		stj_u32(live, t30, |j| (x0 as *mut u8).add(t32[j] as usize * 1));
		let t33 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `order_fences_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d873504005ab2af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8d88ab761830e461(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8d88ab761830e461(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_rel_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d892b08e7df27b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u8 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3 as u32;
	x9 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x10 = (x9 as i32) as u32;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	x13 = x10.wrapping_mul(8u32);
	x14 = x12.wrapping_add(x13);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	x7 = x14.wrapping_add(x16);
	x17 = (x0.wrapping_add((x7.wrapping_add(36u32) as u64) as usize) as *const u32).read_unaligned();
	x18 = x17 as u64;
	x19 = (x18 == 0u64) as u8;
	if ((((x19) as i32)) != (0i32)) {
		x20 = 0u64;
		x21 = x20;
		x8 = x21;
	} else {
		x22 = (x0.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x23 = x6 & x22;
		x24 = (x0.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned();
		x25 = (x24 as i32) as u32;
		x26 = x7.wrapping_add(32u32);
		x27 = x26 & (18446744073709551612u64 as u32);
		x28 = x25.wrapping_mul(4u32);
		x29 = x27.wrapping_add(x28);
		let t0: u32;
		if ((2u32) < (32u32)) {
			t0 = x23.wrapping_shl(2u32 as u32);
		} else {
			t0 = 0u32;
		}
		x30 = t0;
		x31 = x29.wrapping_add(x30);
		x32 = (x0.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
		x33 = (x0.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x34 = x33.wrapping_sub(x32);
		x35 = x32 as u64;
		x36 = x35.wrapping_shl(32u64 as u32);
		x37 = x34 as u64;
		x38 = x36 | x37;
		x39 = x38;
		x8 = x39;
	}
	res = x8;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e0adb25d7d0ecaf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = if2f75ae2d56bad09(l, lid0, live, x0, x1, x2);
	let t1 = i6822bfd85dc4834e(l, lid0, live, x0, t0);
	res = ie6dfbb56dc12d7be(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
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

/// `consolidate_sort_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e18cb46573c3566(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i4be8b3c344c51e9f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i86f4558e6ca85366(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(8usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `wv_claimant`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e3c362333044b88(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 3u32);
	let mut t1 = splat(if (x6.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned().wrapping_shr(28u32 as u32) != 6u32 { u32::MAX } else { 0 });
	if !(((((x6.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()).wrapping_shr((28u32) as u32)) != (6u32))) {
		let t2 = ia86fc9e79bc454af(l, lid0, live, x1, x4, x6, x8, x9);
		let t3 = splat(4294967295u32);
		t1 = R([vceqq_u32(t2[0], t3[0])]);
	}
	let t4: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t5 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x8, 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 0u32);
			t6 = splat(t11);
		}
		let t12 = ix_on(live, t6);
		let t13 = ld_u32(x6 as *const u8, t12, 1);
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t16[j], x9);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x1 as usize as u64);
			let t21 = splat(x9);
			t14 = if5c1a8d9aa4812fb(l, lid0, live, t20, t13, t21);
		}
		x11 = t14;
		let t22: R<1>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let mut t24 = [0u32; 8];
			let mut t25 = t23;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i50321490c9300ff2(l, lid0, splat(u32::MAX), x1, x4, x6, x8, x9, x10);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t22 = i50321490c9300ff2(l, lid0, live, x1, x4, x6, x8, x9, x10);
		}
		let t27 = splat(x8);
		x12 = if97ba23dd5de751a(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t27, x11, t22, x9, x10);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vcneq_u32(x12[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		let mut t31: R<1> = t29;
		if any(&t30) {
			let t32 = splat(4u32);
			let t33: R<1> = R([vmulq_u32(t32[0], x12[0])]);
			let t34 = Z1;
			let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
			let t36: R<1> = R([vmulq_u32(t32[0], t35[0])]);
			let t37 = splat(384u32);
			let t38: R<1> = R([vaddq_u32(t37[0], t36[0])]);
			let t39 = ix_on(t30, t38);
			let t40 = ld_u32(x7 as *const u8, t39, 1);
			let t41 = splat(x8.wrapping_add(1u32));
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			t31 = R([vbslq_u32(t30[0], t42[0], t31[0])]);
		}
		let mut t43 = Z1;
		let t44: R<1> = R([vandq_u32(live[0], t31[0])]);
		let t45: R<1> = R([vbicq_u32(live[0], t31[0])]);
		{
			t43 = R([vbslq_u32(t44[0], x12[0], t43[0])]);
		}
		{
			t43 = R([vbslq_u32(t45[0], t28[0], t43[0])]);
		}
		res = R([vbslq_u32(live[0], t43[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_guard_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e4fc62858577472(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a5: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a6: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a7: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a8: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a9: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a10: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a11: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5 = [0u8; 32];
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut x4 = Z2;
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
			let t4: R<2>;
			let t5 = bits(&live);
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, a0);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t4 = core::mem::transmute::<[u32; 16], R<2>>(t6);
			x4 = t4;
			let t10 = addrs_w(x4, live);
			if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
			((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a1);
			((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a2);
			((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a3);
			((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(a4);
			((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(a5);
			((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(a6);
			((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(a7);
			((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(a8);
			x6 = 1i32 != 0;
			x7 = 0u32;
			loop {
				let mut t11: bool = x7 < a9;
				if t11 {
					t11 = x7 < 8u32;
				}
				if !t11 { break; }
				let t12 = x4 + splat64(320u64);
				let t13: [usize; 8] = core::array::from_fn(|j| t10[j].wrapping_add(320u64 as u64 as usize));
				let t14 = t12 + splat64(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
				let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64) as u64 as usize));
				let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
				x8 = R([vcneq_u32(t16[0], t1[0])]);
				let t17: R<1> = R([vshrq_n_u32::<31>(x8[0])]);
				let t18 = splat(if (a10.wrapping_shr(x7 as u32) & 1u32) != 0u32 { 1 } else { 0 });
				let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
				let t20: R<1> = R([vandq_u32(t19[0], live[0])]);
				if any(&t20) {
					x6 = 0i32 != 0;
				}
				let t21 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			if x6 {
				return;
			}
			x9 = 0u32;
			loop {
				if !(x9 < a11) { break; }
				x10 = 0u32;
				loop {
					if !(x10 < 32u32) { break; }
					(arg2.wrapping_add((x9.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(32u32).wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t22 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t23 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
	}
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

