//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_grp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bdb71eb5cab45d5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: &mut R<1>, x5: &mut R<2>, x6: &mut R<1>, x7: &mut R<2>, x8: &mut R<1>) -> R<1> {
	let [mut x9, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	(*x4) = t0;
	let t1 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	(*x6) = t1;
	let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	(*x8) = t2;
	let t3 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(x2[0], t4[0])]);
	let t6 = splat(8u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8: R<1> = R([vaddq_u32(t3[0], t7[0])]);
	let t9 = ix_on(live, t8);
	let t10 = ld_u64(x0 as *const u8, t9, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t10[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
	let t11 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t12 = splat(7u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14: R<1> = R([vmulq_u32(t6[0], t13[0])]);
	let t15: R<1> = R([vaddq_u32(t11[0], t14[0])]);
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x0 as *const u8, t16, 1);
	(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0].0[r])));
	if ((x3) == (6u32)) {
		res = Z1;
		return res;
	}
	let t18 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t19 = Z1;
	let t20: R<1> = R([vaddq_u32(x2[0], t19[0])]);
	let t21: R<1> = R([vmulq_u32(t6[0], t20[0])]);
	let t22: R<1> = R([vaddq_u32(t18[0], t21[0])]);
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x0 as *const u8, t23, 1);
	let t25 = t24 & splat64(2i64 as u64);
	x9 = ne64(t25, splat64(0i64 as u64));
	let t26 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t27: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t28: R<1> = R([vmulq_u32(t6[0], t27[0])]);
	let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	x10 = R([t31[0]]);
	let t32 = splat(1u32);
	let t33: R<1> = R([vceqq_u32(x10[0], t32[0])]);
	let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
	{
		(*x4) = R([vbslq_u32(t34[0], x9[0], (*x4)[0])]);
	}
	let t35: R<1> = R([vbicq_u32(live[0], t33[0])]);
	{
		let t36 = splat(2u32);
		let t37: R<1> = R([vceqq_u32(x10[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t35[0], t37[0])]);
		{
			let t39 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			(*x8) = R([vbslq_u32(t38[0], t39[0], (*x8)[0])]);
		}
		let t40: R<1> = R([vbicq_u32(t35[0], t37[0])]);
		{
			let t41 = eq64((*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
			let t42: R<1> = R([vandq_u32(x9[0], t41[0])]);
			let t43: R<1> = R([vmvnq_u32(t42[0])]);
			let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
			{
				(*x4) = R([vbslq_u32(t44[0], x9[0], (*x4)[0])]);
				let t45 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				(*x6) = R([vbslq_u32(t44[0], t45[0], (*x6)[0])]);
			}
		}
	}
	let mut t46 = Z1;
	let t47: R<1> = R([vandq_u32(live[0], (*x4)[0])]);
	let t48: R<1> = R([vbicq_u32(live[0], (*x4)[0])]);
	{
		t46 = R([vbslq_u32(t47[0], t32[0], t46[0])]);
	}
	{
		t46 = R([vbslq_u32(t48[0], t19[0], t46[0])]);
	}
	let mut t49 = Z1;
	let t50: R<1> = R([vandq_u32(live[0], (*x6)[0])]);
	let t51: R<1> = R([vbicq_u32(live[0], (*x6)[0])]);
	{
		t49 = R([vbslq_u32(t50[0], t32[0], t49[0])]);
	}
	{
		t49 = R([vbslq_u32(t51[0], t19[0], t49[0])]);
	}
	res = R([vaddq_u32(t46[0], t49[0])]);
	return res;
}

/// `wv_cout`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7be50a7baa4c0922(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ie213c648c1651721(l, lid0, live, x0, x1, x2, x3, x4);
	let t1 = splat64(x1 as usize as u64);
	let t2 = i5fc9e3d704c246fd(l, lid0, live, t1, t0, 4u32);
	res = R([vandq_u32(t2[0], vdupq_n_u32(7u32))]);
	return res;
}

/// `probe_open_within`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bfd12cd3cbafc76(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z1; 19];
	let [mut x15, mut x18] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t7, 208);
		let t8 = Z1;
		x3 = t8;
		let mut t9 = live;
		loop {
			let t10: R<1> = R([vcltq_u32(x3[0], x2[0])]);
			let t11 = iota(x1i);
			let t12 = ix_on(t9, t11);
			let t13 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t12, 80);
			let t14: R<1> = R([vcltq_u32(x3[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t10[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t9[0], t15[0])]);
			let mut t17: R<1> = t15;
			if any(&t16) {
				let t18 = ix_on(t16, t11);
				let t19 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
				let t20: R<1> = R([x3[0]]);
				let t21 = t19 + cat_w(t20, Z1);
				let t22 = lda_u8(t21, t16);
				let t23: R<1>;
				let t24 = bits(&t16);
				if t24.count_ones() <= 2 {
					let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t26 = [0u32; 16];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t25[j]);
						t26[j] = t28;
					}
					t23 = core::mem::transmute::<[u32; 16], R<1>>(t26);
				} else {
					let t29: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
					let t30: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
					let t31 = cat_w(lo(t29), lo(t30));
					let t32 = splat64(x0b as usize as u64) + t31;
					let t33 = cat_w(lo(t32), hi(t32));
					t23 = i046cb95311d890c8(l, lid0, t16, t33, x3);
				}
				let t34: R<1> = R([vceqq_u32(t22[0], t23[0])]);
				t17 = R([vbslq_u32(t16[0], t34[0], t17[0])]);
			}
			t9 = R([vandq_u32(t9[0], t17[0])]);
			if !any(&t9) { break; }
			let t35 = x3;
			x3 = R([vsubq_u32(x3[0], t9[0])]);
		}
		let t36: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t37 = iota(x1i);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t38, 80);
		let t40: R<1> = R([vcltq_u32(x2[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t36[0], t40[0])]);
		let t42 = ix_on(live, t37);
		let t43 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 80);
		let t44: R<1> = R([x2[0]]);
		let t45 = t43 + cat_w(t44, Z1);
		let t46 = lda_u8(t45, live);
		let t47 = ix_on(live, t0);
		let t48 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t47, 208);
		let t49: R<1> = R([vceqq_u32(t46[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(t41[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		if any(&t51) {
			let t52 = ix_on(t51, t37);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 80);
			let t53 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t53, 80);
			let mut t54 = t51;
			loop {
				let t55: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t54 = R([vandq_u32(t54[0], t55[0])]);
				if !any(&t54) { break; }
				let t56: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x6 = R([vshlq_u32(t56[0], vdupq_n_s32(-1))]);
				let t57: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
				let t58: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
				let t59 = cat_w(lo(t57), lo(t58));
				let t60 = splat64(x0b as usize as u64) + t59;
				let t61 = cat_w(lo(t60), hi(t60));
				let t62 = i20874525e34f04d3(l, lid0, t54, t61, x1b, x1i, x6, x2);
				let t63 = splat(0i32 as u32);
				let t64: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t62[0]), vreinterpretq_s32_u32(t63[0]))]);
				let t65: R<1> = R([vandq_u32(t54[0], t64[0])]);
				{
					let t66 = splat(1u32);
					let t67: R<1> = R([vaddq_u32(x6[0], t66[0])]);
					x4 = R([vbslq_u32(t65[0], t67[0], x4[0])]);
				}
				let t68: R<1> = R([vbicq_u32(t54[0], t64[0])]);
				{
					x5 = R([vbslq_u32(t68[0], x6[0], x5[0])]);
				}
			}
			x7 = x4;
			let t69 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t69, 80);
			let mut t70 = t51;
			loop {
				let t71: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t70 = R([vandq_u32(t70[0], t71[0])]);
				if !any(&t70) { break; }
				let t72: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x8 = R([vshlq_u32(t72[0], vdupq_n_s32(-1))]);
				let t73: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
				let t74: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
				let t75 = cat_w(lo(t73), lo(t74));
				let t76 = splat64(x0b as usize as u64) + t75;
				let t77 = cat_w(lo(t76), hi(t76));
				let t78 = i20874525e34f04d3(l, lid0, t70, t77, x1b, x1i, x8, x2);
				let t79 = splat(0i32 as u32);
				let t80: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t78[0]), vreinterpretq_s32_u32(t79[0]))]);
				let t81: R<1> = R([vandq_u32(t70[0], t80[0])]);
				{
					let t82 = splat(1u32);
					let t83: R<1> = R([vaddq_u32(x8[0], t82[0])]);
					x4 = R([vbslq_u32(t81[0], t83[0], x4[0])]);
				}
				let t84: R<1> = R([vbicq_u32(t70[0], t80[0])]);
				{
					x5 = R([vbslq_u32(t84[0], x8[0], x5[0])]);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t85 = t51;
			loop {
				let t86: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t85 = R([vandq_u32(t85[0], t86[0])]);
				if !any(&t85) { break; }
				let t87: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x10 = R([vshlq_u32(t87[0], vdupq_n_s32(-1))]);
				let t88 = ix_on(t85, t0);
				let t89 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t88, 208);
				let t90 = i034dcc8d62770ea2(l, lid0, t85, x1b, x1i, x10, t89);
				let t91 = ix_on(t85, t0);
				let t92 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t91, 208);
				let t93 = lt64s(t90, t92);
				let t94: R<1> = R([vandq_u32(t85[0], t93[0])]);
				{
					let t95 = splat(1u32);
					let t96: R<1> = R([vaddq_u32(x10[0], t95[0])]);
					x4 = R([vbslq_u32(t94[0], t96[0], x4[0])]);
				}
				let t97: R<1> = R([vbicq_u32(t85[0], t93[0])]);
				{
					x5 = R([vbslq_u32(t97[0], x10[0], x5[0])]);
				}
			}
			x11 = x4;
			x5 = x9;
			let mut t98 = t51;
			loop {
				let t99: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t98 = R([vandq_u32(t98[0], t99[0])]);
				if !any(&t98) { break; }
				let t100: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x12 = R([vshlq_u32(t100[0], vdupq_n_s32(-1))]);
				let t101 = ix_on(t98, t0);
				let t102 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t101, 208);
				let t103 = i034dcc8d62770ea2(l, lid0, t98, x1b, x1i, x12, t102);
				let t104 = ix_on(t98, t0);
				let t105 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t104, 208);
				let t106 = ge64s(t105, t103);
				let t107: R<1> = R([vandq_u32(t98[0], t106[0])]);
				{
					let t108 = splat(1u32);
					let t109: R<1> = R([vaddq_u32(x12[0], t108[0])]);
					x4 = R([vbslq_u32(t107[0], t109[0], x4[0])]);
				}
				let t110: R<1> = R([vbicq_u32(t98[0], t106[0])]);
				{
					x5 = R([vbslq_u32(t110[0], x12[0], x5[0])]);
				}
			}
			let t111 = words1(t0);
			stj_u32(t51, t8, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t111[j] as usize * 208));
			let t112 = words1(t0);
			stj_u32(t51, x2, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t112[j] as usize * 208));
			let t113 = words1(t0);
			stj_u32(t51, x11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t113[j] as usize * 208));
			let t114 = words1(t0);
			stj_u32(t51, x4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t114[j] as usize * 208));
			let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t51[0], t115[0], res[0])]);
			live = R([vbicq_u32(live[0], t51[0])]);
		}
		if any(&live) {
			x13 = 0u32;
			let t116: R<1>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let mut t118 = [0u32; 16];
				let mut t119 = t117;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t118[j] = t120;
				}
				t116 = core::mem::transmute::<[u32; 16], R<1>>(t118);
			} else {
				t116 = i1d154bedb7f4de09(l, lid0, live, x1b, x1i);
			}
			x14 = t116;
			let mut t121 = live;
			loop {
				let t122 = splat(x13);
				let t123: R<1> = R([vcltq_u32(t122[0], x14[0])]);
				t121 = R([vandq_u32(t121[0], t123[0])]);
				if !any(&t121) { break; }
				let mut t124 = Z1;
				let t125: R<2>;
				let t126 = bits(&t121);
				if t126.count_ones() <= 2 {
					let mut t127 = [0u32; 32];
					let mut t128 = t126;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x13);
						let t130: u64 = t129 as usize as u64;
						t127[j] = t130 as u32;
						t127[16 + j] = (t130 >> 32) as u32;
					}
					t125 = core::mem::transmute::<[u32; 32], R<2>>(t127);
				} else {
					t125 = i8c672693af5a6bcf(l, lid0, t121, x1b, x1i, x13);
				}
				x15 = t125;
				let t131 = addrs_w(x15, t121);
				let t132 = x15 + splat64(4u64);
				let t133: [usize; 16] = core::array::from_fn(|j| t131[j].wrapping_add(4u64 as u64 as usize));
				let t134 = ldj_u32(|j| (t133[j] as *const u8) as *const u8);
				let t135 = splat(2u32);
				let t136: R<1> = R([vceqq_u32(t134[0], t135[0])]);
				let t137 = x15 + splat64(0u64);
				let t138: [usize; 16] = core::array::from_fn(|j| t131[j].wrapping_add(0u64 as u64 as usize));
				let t139 = ldj_u32(|j| (t138[j] as *const u8) as *const u8);
				let t140: R<1> = R([vcgtq_u32(t139[0], x2[0])]);
				let t141: R<1> = R([vandq_u32(t136[0], t140[0])]);
				let t142: R<1> = R([vandq_u32(t121[0], t141[0])]);
				let mut t143: R<1> = t141;
				if any(&t142) {
					let t144: R<1>;
					let t145 = bits(&t142);
					if t145.count_ones() <= 2 {
						let t146 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t148 = [0u32; 16];
						let mut t149 = t145;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t146[16 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8, t147[j]);
							t148[j] = t150;
						}
						t144 = core::mem::transmute::<[u32; 16], R<1>>(t148);
					} else {
						t144 = i71630803d8011a34(l, lid0, t142, x15, x2);
					}
					let t151 = ix_on(t142, t0);
					let t152 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t151, 208);
					let t153: R<1> = R([vceqq_u32(t144[0], t152[0])]);
					t143 = R([vbslq_u32(t142[0], t153[0], t143[0])]);
				}
				x16 = t143;
				x17 = 0u32;
				let mut t154 = t121;
				loop {
					let t155 = splat(x17);
					let t156: R<1> = R([vcltq_u32(t155[0], x2[0])]);
					let t157: R<1> = R([vandq_u32(t156[0], x16[0])]);
					t154 = R([vandq_u32(t154[0], t157[0])]);
					if !any(&t154) { break; }
					let t158: R<1>;
					let t159 = bits(&t154);
					if t159.count_ones() <= 2 {
						let t160 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let mut t161 = [0u32; 16];
						let mut t162 = t159;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t160[16 + j] as u64) << 32 | t160[j] as u64) as usize as *const u8, x17);
							t161[j] = t163;
						}
						t158 = core::mem::transmute::<[u32; 16], R<1>>(t161);
					} else {
						let t164 = splat(x17);
						t158 = i71630803d8011a34(l, lid0, t154, x15, t164);
					}
					let t165: R<1>;
					let t166 = bits(&t154);
					if t166.count_ones() <= 2 {
						let mut t167 = [0u32; 16];
						let mut t168 = t166;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
							t167[j] = t169;
						}
						t165 = core::mem::transmute::<[u32; 16], R<1>>(t167);
					} else {
						let t170: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
						let t171: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = splat64(x0b as usize as u64) + t172;
						let t174 = cat_w(lo(t173), hi(t173));
						let t175 = splat(x17);
						t165 = i046cb95311d890c8(l, lid0, t154, t174, t175);
					}
					let t176: R<1> = R([vceqq_u32(t158[0], t165[0])]);
					x16 = R([vbslq_u32(t154[0], t176[0], x16[0])]);
					let t177: R<1> = R([vandq_u32(t154[0], live[0])]);
					let t178 = x17;
					x17 = x17.wrapping_add(1u32);
				}
				let t179: R<1> = R([vmvnq_u32(x16[0])]);
				let t180: R<1> = R([vandq_u32(t121[0], t179[0])]);
				if any(&t180) {
					t124 = R([vorrq_u32(t124[0], t180[0])]);
				}
				let t181: R<1> = R([vbicq_u32(vandq_u32(t121[0], live[0]), t124[0])]);
				if any(&t181) {
					let t182 = splat(4u32);
					let t183 = words1(t0);
					stj_u32(t181, t182, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t183[j] as usize * 208));
					let t184: R<1> = R([vcneq_u32(x2[0], t8[0])]);
					let t185: R<1> = R([vandq_u32(t181[0], t184[0])]);
					{
						let t186: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
						let t187: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
						let t188 = cat_w(lo(t186), lo(t187));
						let t189 = splat64(x0b as usize as u64) + t188;
						let t190 = cat_w(lo(t189), hi(t189));
						icd2ffb5d024fa7d7(l, lid0, t185, t190, x15);
					}
					let t191: R<1> = R([vbicq_u32(t181[0], t184[0])]);
					if any(&t191) {
						let t192 = ix_on(t191, t37);
						x18 = ld_u64(x1b as *const u8, t192, 80);
						let t193 = addrs_w(x18, t191);
						let t194 = x15 - x18;
						let t195: u64 = 1i64 as u64;
						let t196 = splat(t195 as u32);
						let t197 = splat((t195 >> 32) as u32);
						let (mut t198xl, mut t198xh, mut t198yl, mut t198yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t198xl.as_mut_ptr().add(0), t194[0]); vst1q_u32(t198xh.as_mut_ptr().add(0), t194[1]); vst1q_u32(t198yl.as_mut_ptr().add(0), t196[0]); vst1q_u32(t198yh.as_mut_ptr().add(0), t197[0]);
						for j in 0..16 { let q = (((t198xh[j] as u64) << 32 | t198xl[j] as u64) as i64).checked_div(((t198yh[j] as u64) << 32 | t198yl[j] as u64) as i64).unwrap_or(0) as u64; t198xl[j] = q as u32; t198xh[j] = (q >> 32) as u32; }
						let t199: R<1> = R([vld1q_u32(t198xl.as_ptr().add(0))]);
						let t200: R<1> = R([vld1q_u32(t198xh.as_ptr().add(0))]);
						let t201 = cat_w(t199, t200);
						x19 = R([t201[0]]);
						let t202 = splat(40u32);
						let t203: R<1> = R([vaddq_u32(x19[0], t202[0])]);
						let t204: R<1>;
						let t205 = bits(&t191);
						if t205.count_ones() <= 2 {
							let t206 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
							let t207 = core::mem::transmute::<R<1>, [u32; 16]>(t203);
							let mut t208 = [0u32; 16];
							let mut t209 = t205;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t206[16 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8, t207[j], 4u32);
								t208[j] = t210;
							}
							t204 = core::mem::transmute::<[u32; 16], R<1>>(t208);
						} else {
							t204 = i9b1c3f4b861184ea(l, lid0, t191, x18, t203, 4u32);
						}
						let t211 = words1(t0);
						stj_u32(t191, t204, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t211[j] as usize * 208));
						let t212 = words1(t0);
						stj_u32(t191, t8, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t212[j] as usize * 208));
						let t213: R<1> = R([vaddq_u32(x19[0], t202[0])]);
						let t214: R<1>;
						let t215 = bits(&t191);
						if t215.count_ones() <= 2 {
							let t216 = core::mem::transmute::<R<2>, [u32; 32]>(x18);
							let t217 = core::mem::transmute::<R<1>, [u32; 16]>(t213);
							let mut t218 = [0u32; 16];
							let mut t219 = t215;
							while t219 != 0 {
								let j = t219.trailing_zeros() as usize;
								t219 &= t219 - 1;
								let t220 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t216[16 + j] as u64) << 32 | t216[j] as u64) as usize as *const u8, t217[j]);
								t218[j] = t220;
							}
							t214 = core::mem::transmute::<[u32; 16], R<1>>(t218);
						} else {
							t214 = ia794f45399d118eb(l, lid0, t191, x18, t213);
						}
						let t221 = words1(t0);
						stj_u32(t191, t214, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t221[j] as usize * 208));
					}
					let t222 = ix_on(t181, t0);
					x20 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t222, 208);
					let t223 = ix_on(t181, t0);
					x21 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t223, 208);
					let t224 = ix_on(t181, t0);
					x22 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t224, 208);
					let mut t225 = t181;
					loop {
						let t226: R<1> = R([vcltq_u32(x20[0], x21[0])]);
						t225 = R([vandq_u32(t225[0], t226[0])]);
						if !any(&t225) { break; }
						let t227: R<1> = R([vaddq_u32(x20[0], x21[0])]);
						x23 = R([vshlq_u32(t227[0], vdupq_n_s32(-1))]);
						let t228: R<1>;
						let t229 = bits(&t225);
						if t229.count_ones() <= 2 {
							let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
							let mut t231 = [0u32; 16];
							let mut t232 = t229;
							while t232 != 0 {
								let j = t232.trailing_zeros() as usize;
								t232 &= t232 - 1;
								let t233 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t230[j]);
								t231[j] = t233;
							}
							t228 = core::mem::transmute::<[u32; 16], R<1>>(t231);
						} else {
							let t234: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
							let t235: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
							let t236 = cat_w(lo(t234), lo(t235));
							let t237 = splat64(x0b as usize as u64) + t236;
							let t238 = cat_w(lo(t237), hi(t237));
							t228 = i6f93f05bd9060bb2(l, lid0, t225, t238, x23);
						}
						let t239 = ix_on(t225, t0);
						let t240 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t239, 208);
						let t241 = i034dcc8d62770ea2(l, lid0, t225, x1b, x1i, t228, t240);
						let t242 = ix_on(t225, t0);
						let t243 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t242, 208);
						let t244 = lt64s(t241, t243);
						let t245: R<1> = R([vandq_u32(t225[0], t244[0])]);
						{
							let t246 = splat(1u32);
							let t247: R<1> = R([vaddq_u32(x23[0], t246[0])]);
							x20 = R([vbslq_u32(t245[0], t247[0], x20[0])]);
						}
						let t248: R<1> = R([vbicq_u32(t225[0], t244[0])]);
						{
							x21 = R([vbslq_u32(t248[0], x23[0], x21[0])]);
						}
					}
					let t249 = words1(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t249[j] as usize * 208));
					x21 = x22;
					let mut t250 = t181;
					loop {
						let t251: R<1> = R([vcltq_u32(x20[0], x21[0])]);
						t250 = R([vandq_u32(t250[0], t251[0])]);
						if !any(&t250) { break; }
						let t252: R<1> = R([vaddq_u32(x20[0], x21[0])]);
						x24 = R([vshlq_u32(t252[0], vdupq_n_s32(-1))]);
						let t253: R<1>;
						let t254 = bits(&t250);
						if t254.count_ones() <= 2 {
							let t255 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let mut t256 = [0u32; 16];
							let mut t257 = t254;
							while t257 != 0 {
								let j = t257.trailing_zeros() as usize;
								t257 &= t257 - 1;
								let t258 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t255[j]);
								t256[j] = t258;
							}
							t253 = core::mem::transmute::<[u32; 16], R<1>>(t256);
						} else {
							let t259: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
							let t260: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
							let t261 = cat_w(lo(t259), lo(t260));
							let t262 = splat64(x0b as usize as u64) + t261;
							let t263 = cat_w(lo(t262), hi(t262));
							t253 = i6f93f05bd9060bb2(l, lid0, t250, t263, x24);
						}
						let t264 = ix_on(t250, t0);
						let t265 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t264, 208);
						let t266 = i034dcc8d62770ea2(l, lid0, t250, x1b, x1i, t253, t265);
						let t267 = ix_on(t250, t0);
						let t268 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t267, 208);
						let t269 = ge64s(t268, t266);
						let t270: R<1> = R([vandq_u32(t250[0], t269[0])]);
						{
							let t271 = splat(1u32);
							let t272: R<1> = R([vaddq_u32(x24[0], t271[0])]);
							x20 = R([vbslq_u32(t270[0], t272[0], x20[0])]);
						}
						let t273: R<1> = R([vbicq_u32(t250[0], t269[0])]);
						{
							x21 = R([vbslq_u32(t273[0], x24[0], x21[0])]);
						}
					}
					let t274 = words1(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t274[j] as usize * 208));
					let t275 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t181[0], t275[0], res[0])]);
					live = R([vbicq_u32(live[0], t181[0])]);
				}
				let t276: R<1> = R([vandq_u32(t121[0], live[0])]);
				let t277 = x13;
				x13 = x13.wrapping_add(1u32);
				t121 = R([vandq_u32(t121[0], live[0])]);
			}
			if any(&live) {
				let t278 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t278[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `st_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c06c1558ed043dc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `runs_keys`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c3f3de696de4968(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `member_serves`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c4a209fa4d65fa7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t5, 80);
		let t7: R<1> = R([vtstq_u32(t6[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
		if any(&t9) {
			let t11 = ix_on(t9, t4);
			let t12 = ld_u64(x0b as *const u8, t11, 80);
			let t13: R<1> = R([x1[0]]);
			let t14 = splat(15u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16 = splat(8u32);
			let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
			let t18 = splat(648u32);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20: R<1> = R([t19[0]]);
			let t21 = t12 + cat_w(t20, Z1);
			let t22 = lda_u64(t21, t9);
			let t23 = ne64(t22, splat64(0u64));
			let t24: R<1> = R([vshrq_n_u32::<31>(t23[0])]);
			t8 = R([vbslq_u32(t9[0], t24[0], t8[0])]);
		}
		if any(&t10) {
			let t25: R<1>;
			let t26 = bits(&t10);
			if t26.count_ones() <= 2 {
				let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t29 = [0u32; 16];
				let mut t30 = t26;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), (t27[16 + j] as u64) << 32 | t27[j] as u64, t28[j]);
					t29[j] = if t31 { u32::MAX } else { 0 };
				}
				t25 = core::mem::transmute::<[u32; 16], R<1>>(t29);
			} else {
				t25 = i17fc8fd2b6bee53b(l, lid0, t10, x0b, x0i, x1, x2);
			}
			let t32: R<1> = R([vshrq_n_u32::<31>(t25[0])]);
			t8 = R([vbslq_u32(t10[0], t32[0], t8[0])]);
		}
		let t33: R<1> = R([vtstq_u32(t8[0], t8[0])]);
		res = R([vbslq_u32(live[0], t33[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rl_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c5854f00846a4b7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x0, x1, 5u32);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = Z1;
		let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			t6 = R([vbslq_u32(t7[0], t4[0], t6[0])]);
		}
		{
			let t9: R<1> = R([vceqq_u32(x2[0], t1[0])]);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t8[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t8[0], t9[0])]);
			{
				t10 = R([vbslq_u32(t11[0], t1[0], t10[0])]);
			}
			{
				let t13 = splat(4294967295u32);
				t10 = R([vbslq_u32(t12[0], t13[0], t10[0])]);
			}
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c76c7b0229cf34c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x2 = ld_u32(x1b as *const u8, t1, 40);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 40);
	let t5: R<1> = R([vcltq_u32(x2[0], t4[0])]);
	let t6 = ix_on(live, t2);
	let t7 = ld_u64(x0b as *const u8, t6, 40);
	let t8: R<1> = R([x2[0]]);
	let t9 = t7 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = splat(123i32 as u32);
	let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	if any(&t14) {
		let t15 = splat(1u32);
		let t16: R<1> = R([vaddq_u32(x2[0], t15[0])]);
		x3 = R([vbslq_u32(t14[0], t16[0], x3[0])]);
		x4 = R([vbslq_u32(t14[0], x3[0], x4[0])]);
		let mut t17 = t14;
		loop {
			let t18 = bits(&t17);
			if t18.count_ones() <= 2 {
				let mut t19 = t18;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t20[j];
					loop {
						let mut t21: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t21 {
							t21 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t21 { break; }
						let t22 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t23 = words1(x4);
					t23[j] = x4_j as u32;
					x4 = regs1(t23);
				}
				break;
			}
			let t24 = ix_on(t17, t2);
			let t25 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t24, 40);
			let t26: R<1> = R([vcltq_u32(x4[0], t25[0])]);
			let t27 = ix_on(t17, t2);
			let t28 = ld_u64(x0b as *const u8, t27, 40);
			let t29: R<1> = R([x4[0]]);
			let t30 = t28 + cat_w(t29, Z1);
			let t31 = lda_u8(t30, t17);
			let t32 = splat(125i32 as u32);
			let t33: R<1> = R([vcneq_u32(t31[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t26[0], t33[0])]);
			t17 = R([vandq_u32(t17[0], t34[0])]);
			if !any(&t17) { break; }
			let t35: R<1> = R([vandq_u32(t17[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t14, t2);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 40);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t14[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t14[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t15[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t14[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t13[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t2);
		let t46 = ld_u64(x0b as *const u8, t45, 40);
		let t47 = ix_on(t44, t2);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
			let mut t54 = [0u32; 16];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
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
		let t60 = ix_on(live, t2);
		let t61 = ld_u64(x0b as *const u8, t60, 40);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t67 = [0u32; 16];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t62 = i44b6451f94dd9343(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		let t70 = words1(t0);
		stj_u32(live, x5, |j| (x1b as *mut u8).add(t70[j] as usize * 40));
		let t71 = splat(4294967295u32);
		let t72: R<1> = R([vceqq_u32(x6[0], t71[0])]);
		let t73: R<1> = R([vandq_u32(live[0], t72[0])]);
		{
			res = R([vbslq_u32(t73[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], t73[0])]);
		}
		if any(&live) {
			let t74 = splat(55296u32);
			let t75: R<1> = R([vcgeq_u32(x6[0], t74[0])]);
			let t76 = splat(56320u32);
			let t77: R<1> = R([vcltq_u32(x6[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(t75[0], t77[0])]);
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t81 = ix_on(live, t2);
			let t82 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t81, 40);
			let t83: R<1> = R([vcltq_u32(t80[0], t82[0])]);
			let t84: R<1> = R([vandq_u32(t78[0], t83[0])]);
			let t85 = ix_on(live, t2);
			let t86 = ld_u64(x0b as *const u8, t85, 40);
			let t87: R<1> = R([x5[0]]);
			let t88 = t86 + cat_w(t87, Z1);
			let t89 = lda_u8(t88, live);
			let t90 = splat(92i32 as u32);
			let t91: R<1> = R([vceqq_u32(t89[0], t90[0])]);
			let t92: R<1> = R([vandq_u32(t84[0], t91[0])]);
			let t93 = ix_on(live, t2);
			let t94 = ld_u64(x0b as *const u8, t93, 40);
			let t95: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t96: R<1> = R([t95[0]]);
			let t97 = t94 + cat_w(t96, Z1);
			let t98 = lda_u8(t97, live);
			let t99 = splat(117i32 as u32);
			let t100: R<1> = R([vceqq_u32(t98[0], t99[0])]);
			let t101: R<1> = R([vandq_u32(t92[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(live[0], t101[0])]);
			if any(&t102) {
				let t103 = ix_on(t102, t2);
				let t104 = ld_u64(x0b as *const u8, t103, 40);
				let t105 = splat(2u32);
				let t106: R<1> = R([vaddq_u32(x5[0], t105[0])]);
				let t107 = ix_on(t102, t2);
				let t108 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t107, 40);
				let t109: R<1>;
				let t110 = bits(&t102);
				if t110.count_ones() <= 2 {
					let t111 = core::mem::transmute::<R<2>, [u32; 32]>(t104);
					let t112 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
					let t113 = core::mem::transmute::<R<1>, [u32; 16]>(t108);
					let mut t114 = [0u32; 16];
					let mut t115 = t110;
					while t115 != 0 {
						let j = t115.trailing_zeros() as usize;
						t115 &= t115 - 1;
						let t116 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], t113[j], 4u32);
						t114[j] = t116;
					}
					t109 = core::mem::transmute::<[u32; 16], R<1>>(t114);
				} else {
					t109 = i10dfb54ebaf6a1b2(l, lid0, t102, t104, t106, t108, 4u32);
				}
				x7 = t109;
				let t117: R<1> = R([vceqq_u32(x7[0], t71[0])]);
				let mut t118 = Z1;
				let t119: R<1> = R([vandq_u32(t102[0], t117[0])]);
				let t120: R<1> = R([vbicq_u32(t102[0], t117[0])]);
				{
					t118 = R([vbslq_u32(t119[0], t71[0], t118[0])]);
				}
				if any(&t120) {
					let t121 = ix_on(t120, t2);
					let t122 = ld_u64(x0b as *const u8, t121, 40);
					let t123: R<1> = R([vaddq_u32(x5[0], t105[0])]);
					let t124: R<1>;
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(t123);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t129 = [0u32; 16];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t126[16 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], t128[j]);
							t129[j] = t131;
						}
						t124 = core::mem::transmute::<[u32; 16], R<1>>(t129);
					} else {
						t124 = i44b6451f94dd9343(l, lid0, t120, t122, t123, x7);
					}
					t118 = R([vbslq_u32(t120[0], t124[0], t118[0])]);
				}
				x8 = t118;
				let t132: R<1> = R([vcgeq_u32(x8[0], t76[0])]);
				let t133 = splat(57344u32);
				let t134: R<1> = R([vcltq_u32(x8[0], t133[0])]);
				let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
				let t136: R<1> = R([vandq_u32(t102[0], t135[0])]);
				if any(&t136) {
					let t137 = words1(t0);
					stj_u32(t136, x7, |j| (x1b as *mut u8).add(t137[j] as usize * 40));
					let t138: R<1> = R([vsubq_u32(x6[0], t74[0])]);
					let t139: R<1> = R([vshlq_u32(t138[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t140 = splat(65536u32);
					let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
					let t142: R<1> = R([vsubq_u32(x8[0], t76[0])]);
					let t143: R<1> = R([vaddq_u32(t141[0], t142[0])]);
					res = R([vbslq_u32(t136[0], t143[0], res[0])]);
					live = R([vbicq_u32(live[0], t136[0])]);
				}
			}
			if any(&live) {
				let t144: R<1>;
				let t145 = bits(&live);
				if t145.count_ones() <= 2 {
					let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t147 = [0u32; 16];
					let mut t148 = t145;
					while t148 != 0 {
						let j = t148.trailing_zeros() as usize;
						t148 &= t148 - 1;
						let t149 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t146[j]);
						t147[j] = if t149 { u32::MAX } else { 0 };
					}
					t144 = core::mem::transmute::<[u32; 16], R<1>>(t147);
				} else {
					t144 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t150 = Z1;
				let t151: R<1> = R([vandq_u32(live[0], t144[0])]);
				let t152: R<1> = R([vbicq_u32(live[0], t144[0])]);
				{
					t150 = R([vbslq_u32(t151[0], x6[0], t150[0])]);
				}
				{
					t150 = R([vbslq_u32(t152[0], t71[0], t150[0])]);
				}
				res = R([vbslq_u32(live[0], t150[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_xv`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c801f889fef729a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, x2);
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3: R<1> = R([x3[0]]);
	let t4 = t2 + cat_w(t3, Z1);
	let t5 = lda_u32(t4, live);
	let t6 = splat(1u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = ix_on(t8, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 144);
		let t11 = ix_on(t8, t0);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 144);
		let t13 = ix_on(t8, t0);
		let t14 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t13, 144);
		let t15 = ix_on(t8, t0);
		let t16 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t15, 144);
		let t17 = ix_on(t8, t0);
		let t18 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t17, 144);
		let t19: R<1>;
		let t20 = bits(&t8);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i8407bdd35e619786(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			t19 = ibd9b665ce0185527(l, lid0, t8, x0b, x0i, x2);
		}
		let t25 = i207e83a83be27c4a(l, lid0, t8, t10, t12, t14, t16, t18, t19);
		res = R(core::array::from_fn(|r| vbslq_u32(t8[0], t25[r], res[r])));
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t26 = ic94bb583a9623314(l, lid0, live, x0b, x0i, x3);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t26[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c8a71a5198880cf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 208] {
	let mut x2 = [0u8; 208];
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ca02a28801a0d22(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 144);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 144);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i019732591ee018c1(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i79be5bd5b616780b(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 144);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t69 = [0u32; 16];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 16], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = i1966d1ad3e359e55(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t86);
						let mut t91 = [0u32; 16];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[16 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t102 = [0u32; 16];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t110 = [0u32; 16];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 16], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t118 = [0u32; 16];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 16], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cc9cf5165dd269a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x7 = Z1;
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t2 = addrs_w(x4, live);
	let t3 = Z1;
	let t4 = i76407ef7fb0397e1(l, lid0, live, x3, t3);
	x5 = i71c03438120cb035(l, lid0, live, x0b, x0i, x1, x2, t4);
	let t5 = splat(1u32);
	let t6 = i76407ef7fb0397e1(l, lid0, live, x3, t5);
	x6 = i71c03438120cb035(l, lid0, live, x0b, x0i, x1, x2, t6);
	x7 = i1501218a68f73c85(l, lid0, live, x4, x3);
	let t7: R<1> = R([vceqq_u32(x7[0], t3[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = eq64(x5, x6);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10: R<1> = R([vceqq_u32(x7[0], t5[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		{
			let t12 = ne64(x5, x6);
			res = R([vbslq_u32(t11[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t13 = splat(2u32);
			let t14: R<1> = R([vceqq_u32(x7[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16 = lt64s(x5, x6);
				res = R([vbslq_u32(t15[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t17 = splat(3u32);
				let t18: R<1> = R([vceqq_u32(x7[0], t17[0])]);
				let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
				{
					let t20 = ge64s(x6, x5);
					res = R([vbslq_u32(t19[0], t20[0], res[0])]);
					live = R([vbicq_u32(live[0], t19[0])]);
				}
				if any(&live) {
					let t21 = splat(4u32);
					let t22: R<1> = R([vceqq_u32(x7[0], t21[0])]);
					let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
					{
						let t24 = lt64s(x6, x5);
						res = R([vbslq_u32(t23[0], t24[0], res[0])]);
						live = R([vbicq_u32(live[0], t23[0])]);
					}
					if any(&live) {
						let t25 = ge64s(x5, x6);
						res = R([vbslq_u32(live[0], t25[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `probe_built`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ce3273883cb67e5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>, x4b: *const u8, x4i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(x4i);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| (x4b as *mut u8).add(t2[j] as usize * 48));
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(x3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6: R<2>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t11 = [0u32; 32];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = id2125bb75ce53e17(l, lid0, splat(u32::MAX), x0, t8[j], (t9[16 + j] as u64) << 32 | t9[j] as u64, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[16 + j] = vgetq_lane_u32::<0>(t13[1]);
			}
			t6 = core::mem::transmute::<[u32; 32], R<2>>(t11);
		} else {
			t6 = i51e18dc31a715d4e(l, lid0, t5, x0, x1, x2, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x5 = t0;
		x6 = x1;
		let mut t14 = live;
		loop {
			let t15 = splat(4294967295u32);
			let t16: R<1> = R([vcneq_u32(x6[0], t15[0])]);
			t14 = R([vandq_u32(t14[0], t16[0])]);
			if !any(&t14) { break; }
			let t17 = splat64(x0 as usize as u64);
			let t18 = i134db8613b1ab0de(l, lid0, t14, t17, x6);
			let t19 = x5 + splat64(1u64);
			x5 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t19[r], x5[r])));
			let t20: R<1>;
			let t21 = bits(&t14);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t24 = [0u32; 16];
				let mut t25 = t21;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26: *const u8 = ((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t27 = ib057a6b042aa3e15(l, lid0, splat(u32::MAX), t26, (t22[16 + j] as u64) << 32 | t22[j] as u64, t23[j]);
					t24[j] = if t27 { u32::MAX } else { 0 };
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				t20 = i7c4a209fa4d65fa7(l, lid0, t14, t18.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t28: R<1> = R([vmvnq_u32(t20[0])]);
			let t29: R<1> = R([vandq_u32(t14[0], t28[0])]);
			if any(&t29) {
				let t30 = ix_on(t29, t1);
				let t31 = ld_u64(x4b as *const u8, t30, 48);
				let t32 = iota(0u32);
				let t33 = ix_on(t29, t32);
				let t34 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t33, 80);
				let t35 = ix_on(t29, t32);
				let t36 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t35, 80);
				let t37: R<1> = R([vsubq_u32(t34[0], t36[0])]);
				let t38: R<1> = R([t37[0]]);
				let t39 = t31 + cat_w(t38, Z1);
				let t40 = words1(t1);
				stj_u64(t29, t39, |j| (x4b as *mut u8).add(t40[j] as usize * 48));
			}
			let t41 = iota(0u32);
			let t42 = ix_on(t14, t41);
			x6 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t42, 80);
			let t43: R<1> = R([vandq_u32(t14[0], live[0])]);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], x5[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_xknown`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d10cabd64bf9f34(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, x2);
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3: R<1> = R([x3[0]]);
	let t4 = t2 + cat_w(t3, Z1);
	x4 = lda_u32(t4, live);
	let t5 = splat(1u32);
	let t6: R<1> = R([vceqq_u32(x4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8: R<1>;
		let t9 = bits(&t7);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i8407bdd35e619786(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t8 = ibd9b665ce0185527(l, lid0, t7, x0b, x0i, x2);
		}
		let t14 = splat(4294967295u32);
		let t15: R<1> = R([vcneq_u32(t8[0], t14[0])]);
		res = R([vbslq_u32(t7[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t16 = splat(2u32);
		let t17: R<1> = R([vceqq_u32(x4[0], t16[0])]);
		let t18 = ix_on(live, t0);
		let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 144);
		let t20 = splat(4u32);
		let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
		let t22: R<1> = R([t21[0]]);
		let t23 = t19 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, live);
		let t25 = splat(255u32);
		let t26: R<1> = R([vandq_u32(t24[0], t25[0])]);
		let t27 = ix_on(live, t0);
		let t28 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t27, 144);
		let t29: R<1> = R([vceqq_u32(t26[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(t17[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		{
			let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t31[0], t32[0], res[0])]);
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 144);
			let t35: R<1>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t39 = [0u32; 16];
				let mut t40 = t36;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
					t39[j] = if t41 { u32::MAX } else { 0 };
				}
				t35 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				t35 = i8923314ba697ade8(l, lid0, live, t34, x3);
			}
			res = R([vbslq_u32(live[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `sk_rank_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d180aa8a3427080(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t0 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	let t1 = ie4bbd2ef4cb219d2(l, lid0, live, x3);
	let t2 = if322c36acae7367f(l, lid0, live, t0, t1);
	let t3 = ix_on(live, t2);
	let t4 = x0.wrapping_add(51536usize) as *const u32;
	let mut t5 = Z1;
	let t6 = words1(t3);
	t5 = ldj_u32(|j| t4.add(t6[j] as usize) as *const u8);
	let t7 = splat(x2 as u32);
	let t8: R<1> = R([vaddq_u32(t5[0], t7[0])]);
	let t9 = words1(t2);
	stj_u32(live, t8, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t9[j] as usize) as *mut u8);
}

/// `ch_sk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d19448374910ed6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(2u32);
	res = i35c2d45e0abb7129(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d881ea48724f194(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t2[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5: R<1> = R([vcltq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t8 = splat(192u32);
			let t9: R<1> = R([vorrq_u32(t8[0], t7[0])]);
			let t10 = splat(63u32);
			let t11: R<1> = R([vandq_u32(x0[0], t10[0])]);
			let t12: R<1> = R([vorrq_u32(t0[0], t11[0])]);
			let t13: R<1> = R([vshlq_u32(t12[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t14: R<1> = R([vorrq_u32(t9[0], t13[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t6[0], t14[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t15 = splat(2u32);
			res = R([vbslq_u32(t6[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17: R<1> = R([vcltq_u32(x0[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			if any(&t18) {
				let t19: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t20 = splat(224u32);
				let t21: R<1> = R([vorrq_u32(t20[0], t19[0])]);
				let t22: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t23 = splat(63u32);
				let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
				let t25: R<1> = R([vorrq_u32(t0[0], t24[0])]);
				let t26: R<1> = R([vshlq_u32(t25[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
				let t28: R<1> = R([vandq_u32(x0[0], t23[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t27[0], t30[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t18[0], t31[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t32 = splat(3u32);
				res = R([vbslq_u32(t18[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			if any(&live) {
				let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t34 = splat(240u32);
				let t35: R<1> = R([vorrq_u32(t34[0], t33[0])]);
				let t36: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t37 = splat(63u32);
				let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
				let t39: R<1> = R([vorrq_u32(t0[0], t38[0])]);
				let t40: R<1> = R([vshlq_u32(t39[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t41: R<1> = R([vorrq_u32(t35[0], t40[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t43: R<1> = R([vandq_u32(t42[0], t37[0])]);
				let t44: R<1> = R([vorrq_u32(t0[0], t43[0])]);
				let t45: R<1> = R([vshlq_u32(t44[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t46: R<1> = R([vorrq_u32(t41[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(x0[0], t37[0])]);
				let t48: R<1> = R([vorrq_u32(t0[0], t47[0])]);
				let t49: R<1> = R([vshlq_u32(t48[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t50: R<1> = R([vorrq_u32(t46[0], t49[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t50[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t51 = splat(4u32);
				res = R([vbslq_u32(live[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_rows_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dbd28fc899b0f43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = icfa297f5b042d1cb(l, lid0, live, x0, x4, x6);
	x9 = i5c06cd8fdc5c23b4(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de927e637aaac8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
	let mut t3 = [0u32; 16];
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `wv_dvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e0313c538600822(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x5 & 255u32;
	x7 = x5.wrapping_shr(8u32 as u32) & 255u32;
	x8 = x5.wrapping_shr(16u32 as u32) & 255u32;
	if ((x7) == (255u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x7) == (253u32)) {
		let t0 = ida1ddee9d697f8f3(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		let t1 = i358eb926e38b5413(l, lid0, live, (x1.wrapping_add(32usize) as *const *const u8).read_unaligned(), (x3.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned());
		res = splat64(t1 as u64);
		return res;
	}
	if ((x7) == (252u32)) {
		let t2 = ida1ddee9d697f8f3(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		res = splat64(((x3.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned() as i64) as u64);
		return res;
	}
	let mut t3: bool = x7 == 6u32;
	if !t3 {
		t3 = x6 == 255u32;
	}
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = ida1ddee9d697f8f3(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		t4 = (x3.wrapping_add((t5 as u64) as usize) as *const u32).read_unaligned();
	}
	x9 = t4;
	res = i80422062e351790f(l, lid0, live, x0, x1, x2, x7, x9, x8);
	return res;
}

/// `keys_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e18a80d14e51ea7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 216] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 216];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 216] = [0u8; 216];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = icc6aaa53443cdadb(l, lid0, live, x0);
	x3 = (a0.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0i32 != 0;
	x5 = 0u32;
	't0: loop {
		if !(x5 < x3) { break; }
		't1: {
			let t2 = i369924d78e255c9f(l, lid0, live, a0, x5);
			if ((t2) != (8u32)) {
				break 't1;
			}
			let t3: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			x6 = i3b4fe6801cb6dab9(l, lid0, live, a0, x5, t3);
			x7 = x6 == x2;
			x8 = 0u32;
			loop {
				let mut t4: bool = x8 < x6;
				if t4 {
					t4 = x7;
				}
				if !t4 { break; }
				x7 = ((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x8;
				let t5 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let mut t6: bool = x4;
			if !t6 {
				t6 = x7;
			}
			x4 = t6;
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
			let t7 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
		}
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let mut t9: bool = x2 <= 8u32;
	if t9 {
		t9 = !x4;
	}
	if t9 {
		x9 = 0u32;
		loop {
			if !(x9 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
			let t10 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
		let t11 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(4usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned());
	x10 = 0u32;
	't12: loop {
		if !(x10 < x3) { break; }
		't13: {
			x11 = i369924d78e255c9f(l, lid0, live, a0, x10);
			if ((((x11) & (1u32))) == (0u32)) {
				break 't13;
			}
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x11);
			let t14: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			let t15 = i3b4fe6801cb6dab9(l, lid0, live, a0, x10, t14);
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		}
		let t17 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(0u32);
	x12 = 0u32;
	loop {
		if !(x12 < x3) { break; }
		let mut t18: bool = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
		if t18 {
			let t19 = i369924d78e255c9f(l, lid0, live, a0, x12);
			t18 = t19 == 32u32;
		}
		let t20: u32;
		if t18 {
			t20 = 1u32;
		} else {
			t20 = 0u32;
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t20));
		let t21 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t22: u32;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (3u32)) {
		t22 = x2;
	} else {
		t22 = 0u32;
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t22));
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 216]).read_unaligned();
	return res;
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5ffe48d8d65498(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i5dc4dbab765c1694(l, lid0, live, x0, x1.wrapping_add(40u32), x2, x3);
	return res;
}

/// `ch_loc_fcol`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6f951f51af87ab(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0 & 255u32;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e7bbe8b12d4ace3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i675c70e02f16f571(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i20d035f540849a2c(l, lid0, live, x0, &mut (*x1), x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e8ff1caf6def2b8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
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
		let t4 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, x2, a0, 4u32);
		x5 = t4;
		x4 = t4;
		if ((x4) == (4294967295u32)) {
			res = 4294967295u32;
			return res;
		}
	}
	x6 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, x3, x4);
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
		x7 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, x5.wrapping_add(2u32), a0, 4u32);
		let t9: u32;
		if ((x7) == (4294967295u32)) {
			t9 = 4294967295u32;
		} else {
			t9 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, x5.wrapping_add(2u32), x7);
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
	let t11 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), x6);
	let t12: u32;
	if t11 {
		t12 = x6;
	} else {
		t12 = 4294967295u32;
	}
	res = t12;
	return res;
}

/// `wave_head_groups_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea18c3ed9c8d736(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x22: [R<1>; 6] = [Z1; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x23, mut x24] = [Z1; 2];
	let [mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 5];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x20 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ie9b6294900e29a40(l, lid0, live, arg1, t11, t12, 5u32, x19, 2u32, t13);
		let t15 = t14.as_ptr();
		x23 = i4b0e5e39abfa084d(l, lid0, live, arg0, x11, x12, x13, x14, t15, x15, x16, t0, x18, x19, &mut x22);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(x23[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = ifdc3e647ce911520(l, lid0, live, x20);
			let t20: R<1>;
			if t19 {
				let t21 = i2566268ce603d243(l, lid0, live, x16, x23);
				t20 = ie2aff8f1643826b0(l, lid0, live, x17, x16, t21, x22[2], x22[1]);
			} else {
				t20 = t16;
			}
			x24 = t20;
			let t22 = splat64(0i64 as u64);
			x25 = t22;
			x26 = t22;
			let t23: R<1> = R([x22[5][0]]);
			x27 = cat_w(t23, Z1);
			x28 = t22;
			x29 = t22;
			let t24: R<1> = R([vcneq_u32(x24[0], t16[0])]);
			let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
			if any(&t25) {
				let t26 = splat(8u32);
				let t27: R<1> = R([vaddq_u32(x24[0], t26[0])]);
				let t28: R<1>;
				let t29 = bits(&t25);
				if t29.count_ones() <= 2 {
					let mut t30 = [0u32; 16];
					let mut t31 = t29;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
						t30[j] = t32;
					}
					t28 = core::mem::transmute::<[u32; 16], R<1>>(t30);
				} else {
					let t33 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
					t28 = splat(t33);
				}
				let t34: R<1> = R([vmulq_u32(t26[0], t28[0])]);
				let t35: R<1> = R([vaddq_u32(t27[0], t34[0])]);
				let t36 = splat(24u32);
				let t37: R<1> = R([vaddq_u32(t35[0], t36[0])]);
				let t38 = ix_on(t25, t37);
				let t39 = ld_u32(x17 as *const u8, t38, 1);
				let t40 = splat(1u32);
				let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
				let t42 = Z1;
				let t43: R<1> = R([vcneq_u32(t41[0], t42[0])]);
				let mut t44 = Z2;
				let t45: R<1> = R([vandq_u32(t25[0], t43[0])]);
				let t46: R<1> = R([vbicq_u32(t25[0], t43[0])]);
				{
					let t47 = splat64(2i64 as u64);
					t44 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t47[r], t44[r])));
				}
				{
					t44 = R(core::array::from_fn(|r| vbslq_u32(t46[0], t22[r], t44[r])));
				}
				let t48 = splat64(1i64 as u64) | t44;
				x25 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t48[r], x25[r])));
				let t49: R<1> = R([vaddq_u32(x24[0], t26[0])]);
				let t50: R<1>;
				let t51 = bits(&t25);
				if t51.count_ones() <= 2 {
					let mut t52 = [0u32; 16];
					let mut t53 = t51;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
						t52[j] = t54;
					}
					t50 = core::mem::transmute::<[u32; 16], R<1>>(t52);
				} else {
					let t55 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
					t50 = splat(t55);
				}
				let t56: R<1> = R([vmulq_u32(t26[0], t50[0])]);
				let t57: R<1> = R([vaddq_u32(t49[0], t56[0])]);
				let t58: R<1> = R([vaddq_u32(t57[0], t26[0])]);
				let t59 = ix_on(t25, t58);
				let t60 = ld_u32(x17 as *const u8, t59, 1);
				let t61 = cat_w(lo(t60), Z1);
				x27 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t61[r], x27[r])));
				let t62: R<1> = R([vaddq_u32(x24[0], t26[0])]);
				let t63: R<1>;
				let t64 = bits(&t25);
				if t64.count_ones() <= 2 {
					let mut t65 = [0u32; 16];
					let mut t66 = t64;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
						t65[j] = t67;
					}
					t63 = core::mem::transmute::<[u32; 16], R<1>>(t65);
				} else {
					let t68 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
					t63 = splat(t68);
				}
				let t69: R<1> = R([vmulq_u32(t26[0], t63[0])]);
				let t70: R<1> = R([vaddq_u32(t62[0], t69[0])]);
				let t71 = splat(32u32);
				let t72: R<1> = R([vaddq_u32(t70[0], t71[0])]);
				let t73 = ix_on(t25, t72);
				let t74 = ld_u64(x17 as *const u8, t73, 1);
				x29 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t74[r], x29[r])));
				if ((x20) == (5u32)) {
					let t75 = x27 * splat64(2i64 as u64);
					x27 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t75[r], x27[r])));
				} else {
					let t76: R<1> = R([vaddq_u32(x24[0], t26[0])]);
					let t77: R<1>;
					let t78 = bits(&t25);
					if t78.count_ones() <= 2 {
						let mut t79 = [0u32; 16];
						let mut t80 = t78;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t79[j] = t81;
						}
						t77 = core::mem::transmute::<[u32; 16], R<1>>(t79);
					} else {
						let t82 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
						t77 = splat(t82);
					}
					let t83: R<1> = R([vmulq_u32(t26[0], t77[0])]);
					let t84: R<1> = R([vaddq_u32(t76[0], t83[0])]);
					let t85: R<1> = R([vaddq_u32(t84[0], t42[0])]);
					let t86 = ix_on(t25, t85);
					let t87 = ld_u32(x17 as *const u8, t86, 1);
					let t88: R<1> = R([vaddq_u32(x24[0], t26[0])]);
					let t89: R<1>;
					let t90 = bits(&t25);
					if t90.count_ones() <= 2 {
						let mut t91 = [0u32; 16];
						let mut t92 = t90;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t91[j] = t93;
						}
						t89 = core::mem::transmute::<[u32; 16], R<1>>(t91);
					} else {
						let t94 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
						t89 = splat(t94);
					}
					let t95: R<1> = R([vmulq_u32(t26[0], t89[0])]);
					let t96: R<1> = R([vaddq_u32(t88[0], t95[0])]);
					let t97 = splat(4u32);
					let t98: R<1> = R([vaddq_u32(t96[0], t97[0])]);
					let t99 = ix_on(t25, t98);
					let t100 = ld_u32(x17 as *const u8, t99, 1);
					let t101: R<1> = R([t100[0]]);
					let t102 = shl64(cat_w(t101, Z1), 32u64 as u32);
					let t103: R<1> = R([t87[0]]);
					let t104 = cat_w(t103, Z1) | t102;
					x26 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t104[r], x26[r])));
					let t105: R<1> = R([vaddq_u32(x24[0], t26[0])]);
					let t106: R<1>;
					let t107 = bits(&t25);
					if t107.count_ones() <= 2 {
						let mut t108 = [0u32; 16];
						let mut t109 = t107;
						while t109 != 0 {
							let j = t109.trailing_zeros() as usize;
							t109 &= t109 - 1;
							let t110 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t108[j] = t110;
						}
						t106 = core::mem::transmute::<[u32; 16], R<1>>(t108);
					} else {
						let t111 = i10464fd7240d0ad5(l, lid0, t25, x17, 0u32);
						t106 = splat(t111);
					}
					let t112: R<1> = R([vmulq_u32(t26[0], t106[0])]);
					let t113: R<1> = R([vaddq_u32(t105[0], t112[0])]);
					let t114 = splat(40u32);
					let t115: R<1> = R([vaddq_u32(t113[0], t114[0])]);
					let t116 = ix_on(t25, t115);
					let t117 = ld_u64(x17 as *const u8, t116, 1);
					x28 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t117[r], x28[r])));
				}
			}
			let t118 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t119 = Z1;
			let t120: R<1> = R([vaddq_u32(x22[1][0], t119[0])]);
			let t121 = splat(8u32);
			let t122: R<1> = R([vmulq_u32(t121[0], t120[0])]);
			let t123: R<1> = R([vaddq_u32(t118[0], t122[0])]);
			let t124 = words1(t123);
			stj_u64(live, x25, |j| (x16 as *mut u8).add(t124[j] as usize * 1));
			let t125 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t126 = splat(1u32);
			let t127: R<1> = R([vaddq_u32(x22[1][0], t126[0])]);
			let t128: R<1> = R([vmulq_u32(t121[0], t127[0])]);
			let t129: R<1> = R([vaddq_u32(t125[0], t128[0])]);
			let t130 = words1(t129);
			stj_u64(live, x26, |j| (x16 as *mut u8).add(t130[j] as usize * 1));
			let t131 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t132 = splat(2u32);
			let t133: R<1> = R([vaddq_u32(x22[1][0], t132[0])]);
			let t134: R<1> = R([vmulq_u32(t121[0], t133[0])]);
			let t135: R<1> = R([vaddq_u32(t131[0], t134[0])]);
			let t136 = words1(t135);
			stj_u64(live, x27, |j| (x16 as *mut u8).add(t136[j] as usize * 1));
			let t137 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t138 = splat(3u32);
			let t139: R<1> = R([vaddq_u32(x22[1][0], t138[0])]);
			let t140: R<1> = R([vmulq_u32(t121[0], t139[0])]);
			let t141: R<1> = R([vaddq_u32(t137[0], t140[0])]);
			let t142 = words1(t141);
			stj_u64(live, x28, |j| (x16 as *mut u8).add(t142[j] as usize * 1));
			let t143 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t144 = splat(4u32);
			let t145: R<1> = R([vaddq_u32(x22[1][0], t144[0])]);
			let t146: R<1> = R([vmulq_u32(t121[0], t145[0])]);
			let t147: R<1> = R([vaddq_u32(t143[0], t146[0])]);
			let t148 = words1(t147);
			stj_u64(live, x29, |j| (x16 as *mut u8).add(t148[j] as usize * 1));
			let t149 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t150 = splat(5u32);
			let t151: R<1> = R([vaddq_u32(x22[1][0], t150[0])]);
			let t152: R<1> = R([vmulq_u32(t121[0], t151[0])]);
			let t153: R<1> = R([vaddq_u32(t149[0], t152[0])]);
			let t154 = words1(t153);
			stj_u64(live, t22, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
		}
	}
}

/// `px_word`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eaadaf05cc83777(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i6014be497089977a(l, lid0, live, x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = splat(5u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x2[0])]);
	let t5 = splat(x3);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vmulq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vaddq_u32(t2[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = x0 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `wave_source_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eb97d739d0d0ad8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z1; 2];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6dea267b55dfbfaa(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 1u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
		let t12 = splat(4294967295u32);
		let t13: R<1> = R([vceqq_u32(x13[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = ie9b6294900e29a40(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t17);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i37721da62ce43ae1(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 1u32);
			let t23 = splat(268435456u32);
			let t24: R<1> = R([vorrq_u32(t23[0], x15[0])]);
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i5eb6b67aede8ef98(l, lid0, live, t25, t0, t26);
			let t28 = words1(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ed221bf93505af1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 312);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = ibfd096453a42b336(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 312);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 312);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f1d3f308074c023(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ice2c97a2e3df69ac(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = id1e6d6f514178b21(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = id592e9fd1849dd25(l, lid0, t4, x0, x6);
			let t7 = i0cb6125acced8fae(l, lid0, t4, t6.as_ptr(), x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				x6 = splat((t6.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
			}
			let t11: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wn_needs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f3c0ad095c1ae29(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = t0;
	x9 = x1;
	let t1 = ie183ab45b5b0188a(l, lid0, live, x0);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3: R<1>;
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, 44u32);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t3 = i5f297755dbfa6683(l, lid0, t2, x0, 44u32);
		}
		x10 = t3;
		let t9: R<1>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 48u32);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			t9 = i5f297755dbfa6683(l, lid0, t2, x0, 48u32);
		}
		x11 = t9;
		let t15: R<1>;
		let t16 = bits(&t2);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t18 = [0u32; 16];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, 0u32);
				t18[j] = t20;
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			t15 = i5f297755dbfa6683(l, lid0, t2, x0, 0u32);
		}
		let t21: R<1> = R([vcgtq_u32(x1[0], t15[0])]);
		let t22: R<1> = R([vbicq_u32(t2[0], t21[0])]);
		let mut t23: R<1> = t21;
		if any(&t22) {
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t27 = [0u32; 16];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, 8u32);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
			} else {
				t24 = i5f297755dbfa6683(l, lid0, t22, x0, 8u32);
			}
			let t30: R<1> = R([vaddq_u32(t24[0], x2[0])]);
			let t31 = splat(2u32);
			let t32: R<1> = R([vmulq_u32(t31[0], t30[0])]);
			let t33: R<1>;
			let t34 = bits(&t22);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t36 = [0u32; 16];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t35[16 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, 4u32);
					t36[j] = t38;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t33 = i5f297755dbfa6683(l, lid0, t22, x0, 4u32);
			}
			let t39: R<1> = R([vcgtq_u32(t32[0], t33[0])]);
			t23 = R([vbslq_u32(t22[0], t39[0], t23[0])]);
		}
		let t40: R<1> = R([vbicq_u32(t2[0], t23[0])]);
		let mut t41: R<1> = t23;
		if any(&t40) {
			let t42: R<1>;
			let t43 = bits(&t40);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t45 = [0u32; 16];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, 20u32);
					t45[j] = t47;
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t45);
			} else {
				t42 = i5f297755dbfa6683(l, lid0, t40, x0, 20u32);
			}
			let t48: R<1> = R([vaddq_u32(t42[0], x3[0])]);
			let t49 = splat(2u32);
			let t50: R<1> = R([vmulq_u32(t49[0], t48[0])]);
			let t51: R<1>;
			let t52 = bits(&t40);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t54 = [0u32; 16];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t53[16 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, 16u32);
					t54[j] = t56;
				}
				t51 = core::mem::transmute::<[u32; 16], R<1>>(t54);
			} else {
				t51 = i5f297755dbfa6683(l, lid0, t40, x0, 16u32);
			}
			let t57: R<1> = R([vcgtq_u32(t50[0], t51[0])]);
			t41 = R([vbslq_u32(t40[0], t57[0], t41[0])]);
		}
		let t58: R<1> = R([vbicq_u32(t2[0], t41[0])]);
		let mut t59: R<1> = t41;
		if any(&t58) {
			let t60: R<1> = R([vaddq_u32(x10[0], x4[0])]);
			let t61: R<1>;
			let t62 = bits(&t58);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t64 = [0u32; 16];
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, 40u32);
					t64[j] = t66;
				}
				t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
			} else {
				t61 = i5f297755dbfa6683(l, lid0, t58, x0, 40u32);
			}
			let t67: R<1> = R([vcgtq_u32(t60[0], t61[0])]);
			t59 = R([vbslq_u32(t58[0], t67[0], t59[0])]);
		}
		let t68: R<1> = R([vsubq_u32(x10[0], x11[0])]);
		let t69: R<1> = R([vcgtq_u32(x11[0], x4[0])]);
		let mut t70 = Z1;
		let t71: R<1> = R([vandq_u32(t2[0], t69[0])]);
		let t72: R<1> = R([vbicq_u32(t2[0], t69[0])]);
		{
			t70 = R([vbslq_u32(t71[0], x11[0], t70[0])]);
		}
		{
			t70 = R([vbslq_u32(t72[0], x4[0], t70[0])]);
		}
		let t73: R<1> = R([vcgtq_u32(t68[0], t70[0])]);
		x12 = R([vorrq_u32(t59[0], t73[0])]);
		let t74: R<1> = R([vmvnq_u32(x12[0])]);
		let t75: R<1> = R([vandq_u32(t2[0], t74[0])]);
		{
			let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t75[0], t76[0], res[0])]);
			live = R([vbicq_u32(live[0], t75[0])]);
		}
		let t77: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t77) {
			let t78: R<1>;
			let t79 = bits(&t77);
			if t79.count_ones() <= 2 {
				let t80 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t81 = [0u32; 16];
				let mut t82 = t79;
				while t82 != 0 {
					let j = t82.trailing_zeros() as usize;
					t82 &= t82 - 1;
					let t83 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t80[16 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, 12u32);
					t81[j] = t83;
				}
				t78 = core::mem::transmute::<[u32; 16], R<1>>(t81);
			} else {
				t78 = i5f297755dbfa6683(l, lid0, t77, x0, 12u32);
			}
			x6 = R([vbslq_u32(t77[0], t78[0], x6[0])]);
			let t84: R<1>;
			let t85 = bits(&t77);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t87 = [0u32; 16];
				let mut t88 = t85;
				while t88 != 0 {
					let j = t88.trailing_zeros() as usize;
					t88 &= t88 - 1;
					let t89 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, 24u32);
					t87[j] = t89;
				}
				t84 = core::mem::transmute::<[u32; 16], R<1>>(t87);
			} else {
				t84 = i5f297755dbfa6683(l, lid0, t77, x0, 24u32);
			}
			x7 = R([vbslq_u32(t77[0], t84[0], x7[0])]);
			x8 = R([vbslq_u32(t77[0], x11[0], x8[0])]);
			let t90: R<1>;
			let t91 = bits(&t77);
			if t91.count_ones() <= 2 {
				let t92 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t93 = [0u32; 16];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t92[16 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8, 0u32);
					t93[j] = t95;
				}
				t90 = core::mem::transmute::<[u32; 16], R<1>>(t93);
			} else {
				t90 = i5f297755dbfa6683(l, lid0, t77, x0, 0u32);
			}
			let t96: R<1> = R([vcgtq_u32(t90[0], x9[0])]);
			let t97: R<1> = R([vandq_u32(t77[0], t96[0])]);
			{
				let t98: R<1>;
				let t99 = bits(&t97);
				if t99.count_ones() <= 2 {
					let t100 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut t101 = [0u32; 16];
					let mut t102 = t99;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t100[16 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, 0u32);
						t101[j] = t103;
					}
					t98 = core::mem::transmute::<[u32; 16], R<1>>(t101);
				} else {
					t98 = i5f297755dbfa6683(l, lid0, t97, x0, 0u32);
				}
				x9 = R([vbslq_u32(t97[0], t98[0], x9[0])]);
			}
		}
	}
	if any(&live) {
		let t104 = bits(&live);
		if t104 != 0 {
		    let j = 31 - t104.leading_zeros() as usize;
		    (x5 as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x9)[j]);
		}
		let t105: R<1> = R([vaddq_u32(x6[0], x2[0])]);
		let t106 = splat(4u32);
		let t107: R<1> = R([vmulq_u32(t106[0], t105[0])]);
		let t108: R<1>;
		let t109 = bits(&live);
		if t109.count_ones() <= 2 {
			let t110 = core::mem::transmute::<R<1>, [u32; 16]>(t107);
			let mut t111 = [0u32; 16];
			let mut t112 = t109;
			while t112 != 0 {
				let j = t112.trailing_zeros() as usize;
				t112 &= t112 - 1;
				let t113 = i3613f6bb128e645b(l, lid0, splat(u32::MAX), t110[j]);
				t111[j] = t113;
			}
			t108 = core::mem::transmute::<[u32; 16], R<1>>(t111);
		} else {
			t108 = i610b54ded8048437(l, lid0, live, t107);
		}
		let t114 = bits(&live);
		if t114 != 0 {
		    let j = 31 - t114.leading_zeros() as usize;
		    (x5.wrapping_add(4usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t108)[j]);
		}
		let t115: R<1> = R([vaddq_u32(x7[0], x3[0])]);
		let t116: R<1> = R([vmulq_u32(t106[0], t115[0])]);
		let t117: R<1>;
		let t118 = bits(&live);
		if t118.count_ones() <= 2 {
			let t119 = core::mem::transmute::<R<1>, [u32; 16]>(t116);
			let mut t120 = [0u32; 16];
			let mut t121 = t118;
			while t121 != 0 {
				let j = t121.trailing_zeros() as usize;
				t121 &= t121 - 1;
				let t122 = i3613f6bb128e645b(l, lid0, splat(u32::MAX), t119[j]);
				t120[j] = t122;
			}
			t117 = core::mem::transmute::<[u32; 16], R<1>>(t120);
		} else {
			t117 = i610b54ded8048437(l, lid0, live, t116);
		}
		let t123 = bits(&live);
		if t123 != 0 {
		    let j = 31 - t123.leading_zeros() as usize;
		    (x5.wrapping_add(8usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t117)[j]);
		}
		let t124: R<1> = R([vaddq_u32(x8[0], x4[0])]);
		let t125 = splat(2u32);
		let t126: R<1> = R([vmulq_u32(t125[0], t124[0])]);
		let t127 = splat(1024u32);
		let t128: R<1> = R([vcgtq_u32(t126[0], t127[0])]);
		let mut t129 = Z1;
		let t130: R<1> = R([vandq_u32(live[0], t128[0])]);
		let t131: R<1> = R([vbicq_u32(live[0], t128[0])]);
		{
			let t132: R<1> = R([vaddq_u32(x8[0], x4[0])]);
			let t133: R<1> = R([vmulq_u32(t125[0], t132[0])]);
			t129 = R([vbslq_u32(t130[0], t133[0], t129[0])]);
		}
		{
			t129 = R([vbslq_u32(t131[0], t127[0], t129[0])]);
		}
		let t134 = bits(&live);
		if t134 != 0 {
		    let j = 31 - t134.leading_zeros() as usize;
		    (x5.wrapping_add(12usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t129)[j]);
		}
		let t135 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t135[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_head_settle_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4a136e325143d7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `consolidate_digests_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f51195f2d5f0254(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

