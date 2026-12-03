//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27d7adb93d375ca(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: u32, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = R([vaddq_u32(x14[0], t4[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic28e8299ae6df8b2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	if !any(&live) { return res; }
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z1;
		let t0 = iota(x4);
		x9 = ie48d075a382fb305(l, lid0, live, x0, t0, &mut x8);
		x7_0 = R([vsubq_u32(x9[0], x0[0])]);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 16];
		let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x7_0);
		let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x7_4);
		for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = icd8e507a95feb1e1(l, lid0, live, x0, t4);
	let t5 = splat(15u32);
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x10)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	if ((x6) <= (16u32)) {
		let t9 = splat(x6);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		if any(&t12) {
			let mut t14: R<1>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z1;
				let t19 = words1(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t20 = Z1;
			t11 = R([vbslq_u32(t13[0], t20[0], t11[0])]);
		}
		x11 = t11;
		x12 = icd8e507a95feb1e1(l, lid0, live, x11, t4);
		let t21: R<1> = R([vsubq_u32(x12[0], x11[0])]);
		let t22 = splat(x5);
		let t23 = i598495a9c52a294f(l, lid0, live, t21, t22);
		let t24: R<1> = R([vaddq_u32(t23[0], x10[0])]);
		x7_0 = R([vsubq_u32(t24[0], x0[0])]);
		x7_4 = i598495a9c52a294f(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31: R<1> = R([vaddq_u32(t30[0], x10[0])]);
		x7_0 = R([vsubq_u32(t31[0], x0[0])]);
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i20df2760bcb5ce2d(l, lid0, live);
	let mut t32 = [[0u8; 8]; 16];
	let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x7_0);
	let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x7_4);
	for j in 0..16 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..16 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `ic_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2962ed5f06e45c9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z1; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = x5;
		return res;
	}
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(t8[0], live[0])]);
	if any(&t9) {
		let t10 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t11: R<1> = R([x1[0]]);
		let t12: R<1> = R([x3[0]]);
		let t13 = cat_w(t11, Z1) * cat_w(t12, Z1);
		let t14 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t15 = i800022d4b7c7e079(l, lid0, live, t10, t13, t14);
		res = x5 + t15;
		return res;
	}
	let t16 = splat(2u32);
	let t17: R<1> = R([vceqq_u32(x2[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		x6 = t4;
		let t19 = x0 + splat64(16u64);
		x7 = lda_u32(t19, live);
		let mut t20 = live;
		loop {
			let t21: R<1> = R([vsubq_u32(x7[0], x6[0])]);
			let t22: R<1> = R([vcgtq_u32(t21[0], t7[0])]);
			t20 = R([vandq_u32(t20[0], t22[0])]);
			if !any(&t20) { break; }
			let t23: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t23[0], vdupq_n_s32(-1))]);
			let t24: R<1>;
			let t25 = bits(&t20);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i17b04bd68410dd2f(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i9093d58b20966ed4(l, lid0, t20, x0, x8);
			}
			let t31: R<1> = R([vcleq_u32(t24[0], x1[0])]);
			let t32: R<1> = R([vandq_u32(t20[0], t31[0])]);
			{
				x6 = R([vbslq_u32(t32[0], x8[0], x6[0])]);
			}
			let t33: R<1> = R([vbicq_u32(t20[0], t31[0])]);
			{
				x7 = R([vbslq_u32(t33[0], x8[0], x7[0])]);
			}
		}
		let t34 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t35: R<1> = R([x6[0]]);
		let t36: R<1> = R([x3[0]]);
		let t37 = cat_w(t35, Z1) * cat_w(t36, Z1);
		let t38 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t39 = i800022d4b7c7e079(l, lid0, live, t34, t37, t38);
		res = x5 + t39;
		return res;
	}
	let t40 = splat(3u32);
	let t41: R<1> = R([vceqq_u32(x2[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(t41[0], live[0])]);
	if any(&t42) {
		let t43: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let mut t44 = Z2;
		let t45: R<1> = R([vandq_u32(live[0], t43[0])]);
		let t46: R<1> = R([vbicq_u32(live[0], t43[0])]);
		{
			let t47 = splat64(0u64);
			t44 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t47[r], t44[r])));
		}
		if any(&t46) {
			let t48: R<2>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t51 = [0u32; 32];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t50[16 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8);
					let t54: u64 = t53 as usize as u64;
					t51[j] = t54 as u32;
					t51[16 + j] = (t54 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				t48 = iebac7ddb61a85bb8(l, lid0, t46, x0);
			}
			let t55: R<1> = R([x1[0]]);
			let t56: R<1> = R([x3[0]]);
			let t57 = cat_w(t55, Z1) * cat_w(t56, Z1);
			let t58: R<2>;
			let t59 = bits(&t46);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t61 = [0u32; 32];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t60[j]);
					let t64: u64 = t63;
					t61[j] = t64 as u32;
					t61[16 + j] = (t64 >> 32) as u32;
				}
				t58 = core::mem::transmute::<[u32; 32], R<2>>(t61);
			} else {
				t58 = i5ea57dfc800e1234(l, lid0, t46, x3);
			}
			let t65: R<2>;
			let t66 = bits(&t46);
			if t66.count_ones() <= 2 {
				let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t48);
				let t68 = core::mem::transmute::<R<2>, [u32; 32]>(t57);
				let t69 = core::mem::transmute::<R<2>, [u32; 32]>(t58);
				let mut t70 = [0u32; 32];
				let mut t71 = t66;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, (t68[16 + j] as u64) << 32 | t68[j] as u64, (t69[16 + j] as u64) << 32 | t69[j] as u64);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[16 + j] = (t73 >> 32) as u32;
				}
				t65 = core::mem::transmute::<[u32; 32], R<2>>(t70);
			} else {
				t65 = i800022d4b7c7e079(l, lid0, t46, t48, t57, t58);
			}
			t44 = R(core::array::from_fn(|r| vbslq_u32(t46[0], t65[r], t44[r])));
		}
		x9 = t44;
		let t74 = x0 + splat64(32u64);
		let t75 = lda_u64(t74, live);
		let t76 = ic6522407b9f492f1(l, lid0, live, x1, t75);
		let t77 = x5 + t76;
		let t78 = x0 + splat64(40u64);
		let t79 = lda_u64(t78, live);
		let t80 = t77 + t79;
		res = t80 + x9;
		return res;
	}
	let t81 = splat(4u32);
	let t82: R<1> = R([vceqq_u32(x2[0], t81[0])]);
	let t83: R<1> = R([vandq_u32(t82[0], live[0])]);
	if any(&t83) {
		x10 = ibb3056cac68f2731(l, lid0, live, x0);
		let t84 = addrs_w(x10, live);
		x11 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
		let t85 = x0 + splat64(16u64);
		let t86 = lda_u32(t85, live);
		let t87 = cat_w(lo(t86), Z1);
		let t88 = i2ce8e3cd9b29000f(l, lid0, live, t87, x3);
		x12 = t88 * splat64(64u64);
		let t89: R<1> = R([x11[0]]);
		let t90: R<1> = R([x3[0]]);
		let t91 = cat_w(t89, Z1) * cat_w(t90, Z1);
		let t92 = i5ea57dfc800e1234(l, lid0, live, x3);
		x13 = i800022d4b7c7e079(l, lid0, live, x10, t91, t92);
		let t93: R<1> = R([x11[0]]);
		let t94: R<1> = R([x4[0]]);
		let t95 = cat_w(t93, Z1) * cat_w(t94, Z1);
		let t96 = x12 + t95;
		let t97 = i5ea57dfc800e1234(l, lid0, live, x4);
		x14 = i800022d4b7c7e079(l, lid0, live, x10, t96, t97);
		let t98 = splat(127u32);
		x15 = R([vandq_u32(x14[0], t98[0])]);
		let t99 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t100 = shr64(x14, 7u64 as u32);
		let t101: R<1> = R([vandq_u32(x1[0], t98[0])]);
		let t102: R<1> = R([t101[0]]);
		let t103: R<1> = R([x15[0]]);
		let t104 = cat_w(t102, Z1) * cat_w(t103, Z1);
		let t105 = t100 + t104;
		let t106 = i5ea57dfc800e1234(l, lid0, live, x15);
		x16 = i800022d4b7c7e079(l, lid0, live, t99, t105, t106);
		let t107 = x5 + x13;
		res = t107 + x16;
		return res;
	}
	let t108 = iebac7ddb61a85bb8(l, lid0, live, x0);
	let t109: R<1> = R([x1[0]]);
	let t110: R<1> = R([x4[0]]);
	let t111 = cat_w(t109, Z1) * cat_w(t110, Z1);
	let t112 = i5ea57dfc800e1234(l, lid0, live, x4);
	x17 = i800022d4b7c7e079(l, lid0, live, t108, t111, t112);
	let t113 = ibb3056cac68f2731(l, lid0, live, x0);
	let t114: R<1> = R([x3[0]]);
	let t115 = x17 * cat_w(t114, Z1);
	let t116 = i5ea57dfc800e1234(l, lid0, live, x3);
	let t117 = i800022d4b7c7e079(l, lid0, live, t113, t115, t116);
	res = x5 + t117;
	return res;
}

/// `enc_choice`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2c16e48e902922f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = ib58a6508ce371302(l, lid0, live, x0, x1);
	let t1 = i99ba57168d0dc66d(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i6a3b36628f030456(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `chains_place_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d0a0315839dc95(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `blooms_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2fb3db72f4cba9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic32972c4114a8f9b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = ieb1b7bd2b85dd855(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic34a0ae1053db426(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i08f10f040bc01b3c(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 16] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t17 = [0u32; 32];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t5, t7, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t31 = [0u32; 32];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[16 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 32], R<2>>(t31);
			} else {
				t26 = ifcc406ae282bdf4e(l, lid0, t24, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t51 = [0u32; 32];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					t46 = i6a907a1fd05b018b(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t65 = [0u32; 32];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[16 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 32], R<2>>(t65);
				} else {
					t60 = i3875a2bc9f07d6cd(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic37a8029c1a31fee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x47: u32 = 0;
	let mut x56: u32 = 0;
	let mut x67: u32 = 0;
	let mut x75: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x78, mut x79, mut x80, mut x81] = [Z1; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x49, mut x63, mut x69, mut x77] = [Z2; 18];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i649cf44627ba54aa(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z1;
		x5 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t10);
		x8 = ic53cd14cb31a98dc(l, lid0, live, x0, x1, x5, x6);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 32];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			let t17 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[16 + j] = (t23 >> 32) as u32;
			}
			t18 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			let t24 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i065fb487b6dceb4c(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			x16 = i7d19448374910ed6(l, lid0, t27, x0, x18);
			x17 = i4482cd6f36c0d1a2(l, lid0, t27, x0, x18);
			x15 = 0i32 != 0;
			let t29 = splat(a2);
			let t30 = splat(4u32);
			let t31 = i35c2d45e0abb7129(l, lid0, t27, t5, t29, x18, t30);
			let t32 = ne64(t31, x9);
			let t33: R<1> = R([vandq_u32(t27[0], t32[0])]);
			{
				let t34 = x14;
				x14 = R([vsubq_u32(x14[0], t33[0])]);
				let t35 = splat(x3);
				let t36: R<1> = R([vceqq_u32(x14[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t36[0])]);
				let t38: R<1> = R([vandq_u32(t33[0], t37[0])]);
				{
					x11 = R([vbslq_u32(t38[0], x18[0], x11[0])]);
					x12 = R([vbslq_u32(t38[0], x13[0], x12[0])]);
				}
			}
			let t39 = x13;
			x13 = R([vsubq_u32(x13[0], t27[0])]);
			let t40: R<1> = R([vandq_u32(t27[0], live[0])]);
			let t41 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i065fb487b6dceb4c(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42: R<1> = R([vmvnq_u32(x8[0])]);
		let t43: R<1> = R([vaddq_u32(x14[0], t9[0])]);
		let t44 = splat(x3);
		let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
		x19 = R([vandq_u32(t42[0], t45[0])]);
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = ifbc3ee5a663eedfe(l, lid0, live, x0, x5, x6, t46, t47);
		let t48: R<1> = R([x5[0]]);
		let t49: R<1> = R([vaddq_u32(x4[0], t8[0])]);
		let t50 = words1(t49);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<1> = R([x6[0]]);
		let t52 = splat(4u32);
		let t53: R<1> = R([vaddq_u32(x4[0], t52[0])]);
		let t54 = words1(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55: R<1> = R([x7[0]]);
		let t56 = splat(8u32);
		let t57: R<1> = R([vaddq_u32(x4[0], t56[0])]);
		let t58 = words1(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = i4f7c8ae2af50da73(l, lid0, live, x0, x5);
		let t60 = splat(12u32);
		let t61: R<1> = R([vaddq_u32(x4[0], t60[0])]);
		let t62 = words1(t61);
		stj_u32(live, t59, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let t63 = splat(16u32);
		let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
		let t65 = words1(t64);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t65[j] as usize * 1));
		let mut t66 = Z1;
		let t67: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t68: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t66 = R([vbslq_u32(t67[0], t8[0], t66[0])]);
		}
		{
			let mut t69 = Z1;
			let t70: R<1> = R([vandq_u32(t68[0], x19[0])]);
			let t71: R<1> = R([vbicq_u32(t68[0], x19[0])]);
			{
				t69 = R([vbslq_u32(t70[0], t10[0], t69[0])]);
			}
			{
				t69 = R([vbslq_u32(t71[0], t9[0], t69[0])]);
			}
			t66 = R([vbslq_u32(t68[0], t69[0], t66[0])]);
		}
		let t72 = splat(20u32);
		let t73: R<1> = R([vaddq_u32(x4[0], t72[0])]);
		let t74 = words1(t73);
		stj_u32(live, t66, |j| (x1 as *mut u8).add(t74[j] as usize * 1));
		let mut t75 = Z1;
		let t76: R<1> = R([vandq_u32(live[0], x19[0])]);
		let t77: R<1> = R([vbicq_u32(live[0], x19[0])]);
		{
			t75 = R([vbslq_u32(t76[0], t9[0], t75[0])]);
		}
		{
			t75 = R([vbslq_u32(t77[0], t8[0], t75[0])]);
		}
		let t78: R<1> = R([vaddq_u32(x13[0], t75[0])]);
		let t79 = splat(24u32);
		let t80: R<1> = R([vaddq_u32(x4[0], t79[0])]);
		let t81 = words1(t80);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(28u32);
		let t83: R<1> = R([vaddq_u32(x4[0], t82[0])]);
		let t84 = words1(t83);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(32u32);
		let t86: R<1> = R([vaddq_u32(x4[0], t85[0])]);
		let t87 = words1(t86);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(36u32);
		let t89: R<1> = R([vaddq_u32(x4[0], t88[0])]);
		let t90 = words1(t89);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(40u32);
		let t92: R<1> = R([vaddq_u32(x4[0], t91[0])]);
		let t93 = splat(x3);
		let t94 = words1(t92);
		stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(44u32);
		let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
		let t97 = words1(t96);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		x21 = t60;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t25;
		x26 = t25;
		let t98: R<1> = R([vandq_u32(live[0], x19[0])]);
		if any(&t98) {
			let t99: R<1> = R([vmulq_u32(t52[0], x21[0])]);
			let t100: R<1> = R([vaddq_u32(x4[0], t99[0])]);
			let t101 = splat(7u32);
			let t102 = words1(t100);
			stj_u32(t98, t101, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<1> = R([x7[0]]);
			let t104: R<1> = R([vaddq_u32(x21[0], t9[0])]);
			let t105: R<1> = R([vmulq_u32(t52[0], t104[0])]);
			let t106: R<1> = R([vaddq_u32(x4[0], t105[0])]);
			let t107 = words1(t106);
			stj_u32(t98, t103, |j| (x1 as *mut u8).add(t107[j] as usize * 1));
			let t108: R<1> = R([vaddq_u32(x21[0], t10[0])]);
			let t109: R<1> = R([vmulq_u32(t52[0], t108[0])]);
			let t110: R<1> = R([vaddq_u32(x4[0], t109[0])]);
			let t111 = words1(t110);
			stj_u32(t98, x20, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112 = splat(3u32);
			let t113: R<1> = R([vaddq_u32(x21[0], t112[0])]);
			let t114: R<1> = R([vmulq_u32(t52[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(x4[0], t114[0])]);
			let t116 = splat(511u32);
			let t117 = words1(t115);
			stj_u32(t98, t116, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
			let t118: R<1> = R([vaddq_u32(x21[0], t52[0])]);
			let t119: R<1> = R([vmulq_u32(t52[0], t118[0])]);
			let t120: R<1> = R([vaddq_u32(x4[0], t119[0])]);
			let t121 = words1(t120);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(5u32);
			let t123: R<1> = R([vaddq_u32(x21[0], t122[0])]);
			let t124: R<1> = R([vmulq_u32(t52[0], t123[0])]);
			let t125: R<1> = R([vaddq_u32(x4[0], t124[0])]);
			let t126 = words1(t125);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = splat(6u32);
			let t128: R<1> = R([vaddq_u32(x21[0], t127[0])]);
			let t129: R<1> = R([vmulq_u32(t52[0], t128[0])]);
			let t130: R<1> = R([vaddq_u32(x4[0], t129[0])]);
			let t131 = words1(t130);
			stj_u32(t98, t8, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
			x27 = t8;
			x28 = 0u32;
			let mut t132 = t98;
			loop {
				let t133 = splat(x28);
				let t134: R<1> = R([vcltq_u32(t133[0], x20[0])]);
				t132 = R([vandq_u32(t132[0], t134[0])]);
				if !any(&t132) { break; }
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat64(((-1i32) as i64) as u64);
				let t137 = splat(x28);
				x29 = ied705bb42b4d0310(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138: R<1> = R([vceqq_u32(x29[0], t1[0])]);
				let t139: R<1> = R([vandq_u32(t132[0], t138[0])]);
				{
					res = R([vbslq_u32(t139[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t139[0])]);
				}
				let t140: R<1> = R([vandq_u32(t132[0], live[0])]);
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z1);
					x31 = i7ad5e9c1b9d6e6ec(l, lid0, t140, x0, x5, t141, &mut x30);
					x32 = t8;
					let t142: R<1> = R([vaddq_u32(x21[0], t56[0])]);
					let t143 = splat(4u32.wrapping_mul(x28));
					x33 = R([vaddq_u32(t142[0], t143[0])]);
					let t144: R<1> = R([vmulq_u32(t52[0], x33[0])]);
					let t145: R<1> = R([vaddq_u32(x4[0], t144[0])]);
					let t146 = words1(t145);
					stj_u32(t140, t8, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
					let t147: R<1> = R([vceqq_u32(x31[0], t9[0])]);
					let t148: R<1> = R([vandq_u32(t140[0], t147[0])]);
					if any(&t148) {
						let t149: R<1>;
						let t150 = bits(&t148);
						if t150.count_ones() <= 2 {
							let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
							let t153 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
							let mut t154 = [0u32; 16];
							let mut t155 = t150;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t151[j], t152[j], ((t153[16 + j] as u64) << 32 | t153[j] as u64) as i64);
								t154[j] = t156;
							}
							t149 = core::mem::transmute::<[u32; 16], R<1>>(t154);
						} else {
							t149 = ib4ba6d4e10d9f135(l, lid0, t148, x1, x4, x33, x30);
						}
						x34 = t149;
						let t157: R<1> = R([vcneq_u32(x34[0], t1[0])]);
						let t158: R<1> = R([vandq_u32(t148[0], t157[0])]);
						if any(&t158) {
							x31 = R([vbslq_u32(t158[0], t112[0], x31[0])]);
							let t159: R<1> = R([vaddq_u32(x34[0], t9[0])]);
							let t160: R<1> = R([vmulq_u32(t52[0], t159[0])]);
							let t161: R<1> = R([vaddq_u32(x4[0], t160[0])]);
							let t162 = ix_on(t158, t161);
							let t163 = ld_u32(x1 as *const u8, t162, 1);
							x32 = R([vbslq_u32(t158[0], t163[0], x32[0])]);
						}
						let t164: R<1> = R([vbicq_u32(t148[0], t157[0])]);
						{
							let t165: R<1>;
							let t166 = bits(&t164);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 16];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t167[j] = t169;
								}
								t165 = core::mem::transmute::<[u32; 16], R<1>>(t167);
							} else {
								let t170 = ia74b283322bfa4b0(l, lid0, t164, 0u32, 254u32, x28);
								t165 = splat(t170);
							}
							x32 = R([vbslq_u32(t164[0], t165[0], x32[0])]);
						}
					}
					let t171: R<1> = R([vbicq_u32(t140[0], t147[0])]);
					if any(&t171) {
						let t172: R<1> = R([vceqq_u32(x31[0], t127[0])]);
						let t173: R<1> = R([vandq_u32(t171[0], t172[0])]);
						{
							res = R([vbslq_u32(t173[0], t127[0], res[0])]);
							live = R([vbicq_u32(live[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(t171[0], t172[0])]);
						if any(&t174) {
							let t175: R<1> = R([vceqq_u32(x31[0], t8[0])]);
							let t176: R<1> = R([vandq_u32(t174[0], t175[0])]);
							{
								res = R([vbslq_u32(t176[0], t56[0], res[0])]);
								live = R([vbicq_u32(live[0], t176[0])]);
							}
						}
					}
					let t177: R<1> = R([vandq_u32(t140[0], live[0])]);
					if any(&t177) {
						let t178: R<1> = R([vceqq_u32(x31[0], t52[0])]);
						let t179: R<1> = R([vceqq_u32(x31[0], t122[0])]);
						let t180: R<1> = R([vorrq_u32(t178[0], t179[0])]);
						let t181: R<1> = R([vandq_u32(t177[0], t180[0])]);
						{
							let t182 = splat(1u32.wrapping_shl(x28 as u32));
							let t183: R<1> = R([vorrq_u32(x27[0], t182[0])]);
							x27 = R([vbslq_u32(t181[0], t183[0], x27[0])]);
						}
						let t184: R<1> = R([vmulq_u32(t52[0], x33[0])]);
						let t185: R<1> = R([vaddq_u32(x4[0], t184[0])]);
						let t186 = words1(t185);
						stj_u32(t177, x31, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
						let t187: R<1> = R([vaddq_u32(x33[0], t9[0])]);
						let t188: R<1> = R([vmulq_u32(t52[0], t187[0])]);
						let t189: R<1> = R([vaddq_u32(x4[0], t188[0])]);
						let t190 = words1(t189);
						stj_u32(t177, x32, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191: R<1> = R([x30[0]]);
						let t192: R<1> = R([vaddq_u32(x33[0], t10[0])]);
						let t193: R<1> = R([vmulq_u32(t52[0], t192[0])]);
						let t194: R<1> = R([vaddq_u32(x4[0], t193[0])]);
						let t195 = words1(t194);
						stj_u32(t177, t191, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = shr64(x30, 32u64 as u32);
						let t197: R<1> = R([t196[0]]);
						let t198: R<1> = R([vaddq_u32(x33[0], t112[0])]);
						let t199: R<1> = R([vmulq_u32(t52[0], t198[0])]);
						let t200: R<1> = R([vaddq_u32(x4[0], t199[0])]);
						let t201 = words1(t200);
						stj_u32(t177, t197, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
					}
				}
				let t202: R<1> = R([vandq_u32(t132[0], live[0])]);
				let t203 = x28;
				x28 = x28.wrapping_add(1u32);
				t132 = R([vandq_u32(t132[0], live[0])]);
			}
			let t204: R<1> = R([vandq_u32(t98[0], live[0])]);
			if any(&t204) {
				let t205: R<1> = R([vaddq_u32(x21[0], t101[0])]);
				let t206: R<1> = R([vmulq_u32(t52[0], t205[0])]);
				let t207: R<1> = R([vaddq_u32(x4[0], t206[0])]);
				let t208 = words1(t207);
				stj_u32(t204, x27, |j| (x1 as *mut u8).add(t208[j] as usize * 1));
				let t209: R<1> = R([vmulq_u32(t52[0], x20[0])]);
				let t210: R<1> = R([vaddq_u32(t56[0], t209[0])]);
				let t211: R<1> = R([vaddq_u32(x21[0], t210[0])]);
				x21 = R([vbslq_u32(t204[0], t211[0], x21[0])]);
				x22 = R([vbslq_u32(t204[0], t9[0], x22[0])]);
				let t212 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = R([vbslq_u32(t204[0], t212[0], x24[0])]);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t213 = live;
			loop {
				let t214 = splat(x35);
				let t215: R<1> = R([vcltq_u32(t214[0], x13[0])]);
				t213 = R([vandq_u32(t213[0], t215[0])]);
				if !any(&t213) { break; }
				let t216: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				let t217: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t216[0])]);
				let t218: R<1> = R([vandq_u32(t213[0], t217[0])]);
				{
					x36 = R([vbslq_u32(t218[0], x11[0], x36[0])]);
				}
				let t219: R<1> = R([vbicq_u32(t213[0], t217[0])]);
				if any(&t219) {
					let t220 = i065fb487b6dceb4c(l, lid0, t219, x0, x5, x6, x23, x25, x26);
					x36 = R([vbslq_u32(t219[0], t220[0], x36[0])]);
					let t221: R<1> = R([vceqq_u32(x36[0], x11[0])]);
					let t222: R<1> = R([vandq_u32(t219[0], t221[0])]);
					if any(&t222) {
						let t223 = i7d19448374910ed6(l, lid0, t222, x0, x36);
						x25 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t223[r], x25[r])));
						let t224 = i4482cd6f36c0d1a2(l, lid0, t222, x0, x36);
						x26 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t224[r], x26[r])));
						let t225 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = R([vbslq_u32(t222[0], t225[0], x23[0])]);
						let t226 = i065fb487b6dceb4c(l, lid0, t222, x0, x5, x6, x23, x25, x26);
						x36 = R([vbslq_u32(t222[0], t226[0], x36[0])]);
					}
					let t227 = i7d19448374910ed6(l, lid0, t219, x0, x36);
					x25 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t227[r], x25[r])));
					let t228 = i4482cd6f36c0d1a2(l, lid0, t219, x0, x36);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t228[r], x26[r])));
					let t229 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = R([vbslq_u32(t219[0], t229[0], x23[0])]);
				}
				x37 = i7d19448374910ed6(l, lid0, t213, x0, x36);
				x38 = i4482cd6f36c0d1a2(l, lid0, t213, x0, x36);
				let t230 = splat(a2);
				x39 = i35c2d45e0abb7129(l, lid0, t213, t5, t230, x36, t52);
				let t231 = splat(5u32);
				x40 = i35c2d45e0abb7129(l, lid0, t213, t5, t230, x36, t231);
				x41 = ifbc3ee5a663eedfe(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				x42 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[0])]);
				let t233: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t234 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t235: R<1> = R([vorrq_u32(t233[0], t234[0])]);
				let mut t236 = Z1;
				let t237: R<1> = R([vandq_u32(t213[0], t235[0])]);
				let t238: R<1> = R([vbicq_u32(t213[0], t235[0])]);
				{
					let t239 = splat(x35);
					t236 = R([vbslq_u32(t237[0], t239[0], t236[0])]);
				}
				{
					let t240 = splat(x35);
					let t241: R<1> = R([vcgtq_u32(t240[0], x12[0])]);
					let mut t242 = Z1;
					let t243: R<1> = R([vandq_u32(t238[0], t241[0])]);
					let t244: R<1> = R([vbicq_u32(t238[0], t241[0])]);
					{
						t242 = R([vbslq_u32(t243[0], t9[0], t242[0])]);
					}
					{
						t242 = R([vbslq_u32(t244[0], t8[0], t242[0])]);
					}
					let t245 = splat(x35.wrapping_sub(1u32));
					let t246: R<1> = R([vaddq_u32(t245[0], t242[0])]);
					t236 = R([vbslq_u32(t238[0], t246[0], t236[0])]);
				}
				x43 = t236;
				let t247: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t248 = eq64(x39, x9);
				let t249: R<1> = R([vorrq_u32(t247[0], t248[0])]);
				let mut t250 = Z1;
				let t251: R<1> = R([vandq_u32(t213[0], t249[0])]);
				let t252: R<1> = R([vbicq_u32(t213[0], t249[0])]);
				{
					t250 = R([vbslq_u32(t251[0], t8[0], t250[0])]);
				}
				{
					let mut t253 = Z1;
					let t254: R<1> = R([vandq_u32(t252[0], x42[0])]);
					let t255: R<1> = R([vbicq_u32(t252[0], x42[0])]);
					{
						t253 = R([vbslq_u32(t254[0], t10[0], t253[0])]);
					}
					{
						let t256: R<1> = R([vcltq_u32(x43[0], x12[0])]);
						let mut t257 = Z1;
						let t258: R<1> = R([vandq_u32(t255[0], t256[0])]);
						let t259: R<1> = R([vbicq_u32(t255[0], t256[0])]);
						{
							t257 = R([vbslq_u32(t258[0], t52[0], t257[0])]);
						}
						{
							let t260 = splat(3u32);
							t257 = R([vbslq_u32(t259[0], t260[0], t257[0])]);
						}
						t253 = R([vbslq_u32(t255[0], t257[0], t253[0])]);
					}
					t250 = R([vbslq_u32(t252[0], t253[0], t250[0])]);
				}
				x44 = t250;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t261 = t213;
				loop {
					let t262 = splat(x47);
					let t263: R<1> = R([vcltq_u32(t262[0], x41[0])]);
					t261 = R([vandq_u32(t261[0], t263[0])]);
					if !any(&t261) { break; }
					let t264 = splat(x47);
					x48 = ied705bb42b4d0310(l, lid0, t261, x0, x5, x6, x37, x38, t264);
					let t265: R<1> = R([vceqq_u32(x48[0], t1[0])]);
					let t266: R<1> = R([vandq_u32(t261[0], t265[0])]);
					{
						res = R([vbslq_u32(t266[0], t56[0], res[0])]);
						live = R([vbicq_u32(live[0], t266[0])]);
					}
					let t267: R<1> = R([vandq_u32(t261[0], live[0])]);
					if any(&t267) {
						let t268 = cat_w(lo(x48), Z1);
						x50 = i7ad5e9c1b9d6e6ec(l, lid0, t267, x0, x5, t268, &mut x49);
						let t269: R<1> = R([vceqq_u32(x50[0], t8[0])]);
						let t270: R<1> = R([vandq_u32(t267[0], t269[0])]);
						{
							res = R([vbslq_u32(t270[0], t56[0], res[0])]);
							live = R([vbicq_u32(live[0], t270[0])]);
						}
						let t271: R<1> = R([vandq_u32(t267[0], live[0])]);
						if any(&t271) {
							let t272: R<1> = R([vceqq_u32(x50[0], t9[0])]);
							let t273: R<1> = R([vandq_u32(t271[0], t272[0])]);
							let mut t274: R<1> = t272;
							if any(&t273) {
								let t275: R<1>;
								let t276 = bits(&t273);
								if t276.count_ones() <= 2 {
									let t277 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t278 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t279 = core::mem::transmute::<R<2>, [u32; 32]>(x49);
									let mut t280 = [0u32; 16];
									let mut t281 = t276;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t277[j], t278[j], ((t279[16 + j] as u64) << 32 | t279[j] as u64) as i64);
										t280[j] = t282;
									}
									t275 = core::mem::transmute::<[u32; 16], R<1>>(t280);
								} else {
									t275 = ib4ba6d4e10d9f135(l, lid0, t273, x1, x4, x21, x49);
								}
								let t283: R<1> = R([vceqq_u32(t275[0], t1[0])]);
								t274 = R([vbslq_u32(t273[0], t283[0], t274[0])]);
							}
							let t284: R<1> = R([vandq_u32(t271[0], t274[0])]);
							{
								let t285 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = R([vbslq_u32(t284[0], t285[0], x45[0])]);
							}
							let t286 = splat(6u32);
							let t287: R<1> = R([vceqq_u32(x50[0], t286[0])]);
							let t288: R<1> = R([vandq_u32(t271[0], t287[0])]);
							{
								let t289 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = R([vbslq_u32(t288[0], t289[0], x46[0])]);
							}
						}
					}
					let t290: R<1> = R([vandq_u32(t261[0], live[0])]);
					let t291 = x47;
					x47 = x47.wrapping_add(1u32);
					t261 = R([vandq_u32(t261[0], live[0])]);
				}
				let t292: R<1> = R([vandq_u32(t213[0], live[0])]);
				if any(&t292) {
					let t293 = eq64(x39, x9);
					let mut t294 = Z1;
					let t295: R<1> = R([vandq_u32(t292[0], t293[0])]);
					let t296: R<1> = R([vbicq_u32(t292[0], t293[0])]);
					{
						t294 = R([vbslq_u32(t295[0], t1[0], t294[0])]);
					}
					if any(&t296) {
						let t297: R<1>;
						let t298 = bits(&t296);
						if t298.count_ones() <= 2 {
							let t299 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
							let t300 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
							let mut t301 = [0u32; 16];
							let mut t302 = t298;
							while t302 != 0 {
								let j = t302.trailing_zeros() as usize;
								t302 &= t302 - 1;
								let t303 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t299[16 + j] as u64) << 32 | t299[j] as u64) as i64, t300[j]);
								t301[j] = t303;
							}
							t297 = core::mem::transmute::<[u32; 16], R<1>>(t301);
						} else {
							t297 = i7804de745f772c98(l, lid0, t296, x1, x40, x41);
						}
						t294 = R([vbslq_u32(t296[0], t297[0], t294[0])]);
					}
					x51 = t294;
					x54 = t8;
					let t304 = eq64(x39, x9);
					let t305: R<1> = R([vandq_u32(t292[0], t304[0])]);
					if any(&t305) {
						x55 = t1;
						x56 = 0u32;
						let mut t306 = t305;
						loop {
							let t307: R<1> = R([vceqq_u32(x55[0], t1[0])]);
							let t308: R<1> = R([vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t307[0])]);
							t306 = R([vandq_u32(t306[0], t308[0])]);
							if !any(&t306) { break; }
							let t309: R<2>;
							let t310 = bits(&t306);
							if t310.count_ones() <= 2 {
								let mut t311 = [0u32; 32];
								let mut t312 = t310;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t314: u64 = t313 as u64;
									t311[j] = t314 as u32;
									t311[16 + j] = (t314 >> 32) as u32;
								}
								t309 = core::mem::transmute::<[u32; 32], R<2>>(t311);
							} else {
								let t315 = i33c18fc931fb820f(l, lid0, t306, x1, 7u32.wrapping_add(x56));
								t309 = splat64(t315 as u64);
							}
							let t316 = ne64(t309, splat64(0i64 as u64));
							let t317: R<1> = R([vandq_u32(t306[0], t316[0])]);
							let mut t318: R<1> = t316;
							if any(&t317) {
								let t319: R<2>;
								let t320 = bits(&t317);
								if t320.count_ones() <= 2 {
									let mut t321 = [0u32; 32];
									let mut t322 = t320;
									while t322 != 0 {
										let j = t322.trailing_zeros() as usize;
										t322 &= t322 - 1;
										let t323 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t324: u64 = t323 as u64;
										t321[j] = t324 as u32;
										t321[16 + j] = (t324 >> 32) as u32;
									}
									t319 = core::mem::transmute::<[u32; 32], R<2>>(t321);
								} else {
									let t325 = i33c18fc931fb820f(l, lid0, t317, x1, 7u32.wrapping_add(x56));
									t319 = splat64(t325 as u64);
								}
								let t326 = eq64(t319, x40);
								t318 = R([vbslq_u32(t317[0], t326[0], t318[0])]);
							}
							let t327: R<1> = R([vandq_u32(t306[0], t318[0])]);
							{
								let t328 = splat(x56);
								x55 = R([vbslq_u32(t327[0], t328[0], x55[0])]);
							}
							let t329: R<1> = R([vandq_u32(t306[0], live[0])]);
							let t330 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t331: R<1> = R([vceqq_u32(x55[0], t1[0])]);
						let t332: R<1> = R([vandq_u32(t305[0], t331[0])]);
						{
							let t333 = splat(7u32);
							res = R([vbslq_u32(t332[0], t333[0], res[0])]);
							live = R([vbicq_u32(live[0], t332[0])]);
						}
						let t334: R<1> = R([vandq_u32(t305[0], live[0])]);
						if any(&t334) {
							let t335: R<1> = R([vorrq_u32(x45[0], x46[0])]);
							let t336: R<1> = R([vandq_u32(t334[0], t335[0])]);
							{
								res = R([vbslq_u32(t336[0], t231[0], res[0])]);
								live = R([vbicq_u32(live[0], t336[0])]);
							}
							let t337: R<1> = R([vandq_u32(t334[0], live[0])]);
							if any(&t337) {
								x52 = R([vbslq_u32(t337[0], t231[0], x52[0])]);
								x53 = R([vbslq_u32(t337[0], x55[0], x53[0])]);
							}
						}
					}
					let t338: R<1> = R([vbicq_u32(t292[0], t304[0])]);
					if any(&t338) {
						let t339 = eq64(x39, x10);
						let t340: R<1> = R([vandq_u32(t338[0], t339[0])]);
						if any(&t340) {
							let t341: R<1> = R([vmvnq_u32(x42[0])]);
							let t342: R<1> = R([vandq_u32(t341[0], x45[0])]);
							let t343: R<1> = R([vandq_u32(t340[0], t342[0])]);
							{
								res = R([vbslq_u32(t343[0], t52[0], res[0])]);
								live = R([vbicq_u32(live[0], t343[0])]);
							}
							let t344: R<1> = R([vandq_u32(t340[0], live[0])]);
							if any(&t344) {
								let mut t345 = Z1;
								let t346: R<1> = R([vandq_u32(t344[0], x42[0])]);
								let t347: R<1> = R([vbicq_u32(t344[0], x42[0])]);
								{
									t345 = R([vbslq_u32(t346[0], t9[0], t345[0])]);
								}
								{
									t345 = R([vbslq_u32(t347[0], t52[0], t345[0])]);
								}
								x52 = R([vbslq_u32(t344[0], t345[0], x52[0])]);
								let t348: R<1> = R([vceqq_u32(x51[0], t1[0])]);
								let mut t349 = Z1;
								let t350: R<1> = R([vandq_u32(t344[0], t348[0])]);
								let t351: R<1> = R([vbicq_u32(t344[0], t348[0])]);
								{
									let t352 = splat(255u32);
									t349 = R([vbslq_u32(t350[0], t352[0], t349[0])]);
								}
								{
									t349 = R([vbslq_u32(t351[0], x51[0], t349[0])]);
								}
								x53 = R([vbslq_u32(t344[0], t349[0], x53[0])]);
								x54 = R([vbslq_u32(t344[0], t9[0], x54[0])]);
							}
						}
						let t353: R<1> = R([vbicq_u32(t338[0], t339[0])]);
						if any(&t353) {
							let t354: R<1> = R([vmvnq_u32(x8[0])]);
							let t355: R<1> = R([vandq_u32(x46[0], t354[0])]);
							let t356: R<1> = R([vmvnq_u32(x19[0])]);
							let t357: R<1> = R([vandq_u32(t355[0], t356[0])]);
							let t358: R<1> = R([vorrq_u32(x45[0], t357[0])]);
							let t359: R<1> = R([vbicq_u32(t353[0], t358[0])]);
							let mut t360: R<1> = t358;
							if any(&t359) {
								let t361: R<1> = R([vmvnq_u32(x8[0])]);
								let t362: R<1> = R([vandq_u32(t359[0], t361[0])]);
								let mut t363: R<1> = t361;
								if any(&t362) {
									let t364 = eq64(x40, x7);
									let t365: R<1> = R([vbicq_u32(t362[0], t364[0])]);
									let mut t366: R<1> = t364;
									if any(&t365) {
										let t367 = ia1123f684fd932c7(l, lid0, t365, x0, x40);
										t366 = R([vbslq_u32(t365[0], t367[0], t366[0])]);
									}
									t363 = R([vbslq_u32(t362[0], t366[0], t363[0])]);
								}
								t360 = R([vbslq_u32(t359[0], t363[0], t360[0])]);
							}
							x57 = t360;
							let t368: R<1> = R([vandq_u32(x57[0], x24[0])]);
							let t369: R<1> = R([vorrq_u32(x42[0], t368[0])]);
							let mut t370 = Z1;
							let t371: R<1> = R([vandq_u32(t353[0], t369[0])]);
							let t372: R<1> = R([vbicq_u32(t353[0], t369[0])]);
							{
								t370 = R([vbslq_u32(t371[0], t9[0], t370[0])]);
							}
							{
								let mut t373 = Z1;
								let t374: R<1> = R([vandq_u32(t372[0], x57[0])]);
								let t375: R<1> = R([vbicq_u32(t372[0], x57[0])]);
								{
									t373 = R([vbslq_u32(t374[0], t10[0], t373[0])]);
								}
								{
									let t376 = splat(3u32);
									t373 = R([vbslq_u32(t375[0], t376[0], t373[0])]);
								}
								t370 = R([vbslq_u32(t372[0], t373[0], t370[0])]);
							}
							x52 = R([vbslq_u32(t353[0], t370[0], x52[0])]);
							let t377: R<1> = R([vceqq_u32(x51[0], t1[0])]);
							let mut t378 = Z1;
							let t379: R<1> = R([vandq_u32(t353[0], t377[0])]);
							let t380: R<1> = R([vbicq_u32(t353[0], t377[0])]);
							{
								let t381 = splat(255u32);
								t378 = R([vbslq_u32(t379[0], t381[0], t378[0])]);
							}
							{
								t378 = R([vbslq_u32(t380[0], x51[0], t378[0])]);
							}
							x53 = R([vbslq_u32(t353[0], t378[0], x53[0])]);
						}
					}
					let t382: R<1> = R([vandq_u32(t292[0], live[0])]);
					if any(&t382) {
						x58 = t1;
						x59 = splat(255u32);
						let t383: R<1> = R([vceqq_u32(x52[0], t9[0])]);
						let t384: R<1> = R([vceqq_u32(x52[0], t10[0])]);
						let t385: R<1> = R([vorrq_u32(t383[0], t384[0])]);
						let t386: R<1> = R([vandq_u32(t382[0], t385[0])]);
						if any(&t386) {
							let t387: R<1> = R([vceqq_u32(x51[0], t1[0])]);
							let mut t388 = Z1;
							let t389: R<1> = R([vandq_u32(t386[0], t387[0])]);
							let t390: R<1> = R([vbicq_u32(t386[0], t387[0])]);
							{
								t388 = R([vbslq_u32(t389[0], t1[0], t388[0])]);
							}
							if any(&t390) {
								let t391: R<1>;
								let t392 = bits(&t390);
								if t392.count_ones() <= 2 {
									let t393 = core::mem::transmute::<R<1>, [u32; 16]>(x51);
									let mut t394 = [0u32; 16];
									let mut t395 = t392;
									while t395 != 0 {
										let j = t395.trailing_zeros() as usize;
										t395 &= t395 - 1;
										let t396 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t393[j]);
										t394[j] = t396;
									}
									t391 = core::mem::transmute::<[u32; 16], R<1>>(t394);
								} else {
									t391 = i353605ab1b6da8e1(l, lid0, t390, x51);
								}
								t388 = R([vbslq_u32(t390[0], t391[0], t388[0])]);
							}
							x60 = t388;
							x61 = t1;
							let t397: R<1> = R([vcneq_u32(x60[0], t1[0])]);
							let t398: R<1> = R([vandq_u32(t386[0], t397[0])]);
							if any(&t398) {
								x62 = ied705bb42b4d0310(l, lid0, t398, x0, x5, x6, x37, x38, x60);
								let t399: R<1> = R([vcneq_u32(x62[0], t1[0])]);
								let t400: R<1> = R([vandq_u32(t398[0], t399[0])]);
								let mut t401: R<1> = t399;
								if any(&t400) {
									let t402 = cat_w(lo(x62), Z1);
									let t403 = i7ad5e9c1b9d6e6ec(l, lid0, t400, x0, x5, t402, &mut x63);
									let t404: R<1> = R([vceqq_u32(t403[0], t9[0])]);
									t401 = R([vbslq_u32(t400[0], t404[0], t401[0])]);
								}
								let t405: R<1> = R([vandq_u32(t398[0], t401[0])]);
								if any(&t405) {
									let t406: R<1>;
									let t407 = bits(&t405);
									if t407.count_ones() <= 2 {
										let t408 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t409 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
										let t410 = core::mem::transmute::<R<2>, [u32; 32]>(x63);
										let mut t411 = [0u32; 16];
										let mut t412 = t407;
										while t412 != 0 {
											let j = t412.trailing_zeros() as usize;
											t412 &= t412 - 1;
											let t413 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t408[j], t409[j], ((t410[16 + j] as u64) << 32 | t410[j] as u64) as i64);
											t411[j] = t413;
										}
										t406 = core::mem::transmute::<[u32; 16], R<1>>(t411);
									} else {
										t406 = ib4ba6d4e10d9f135(l, lid0, t405, x1, x4, x21, x63);
									}
									x64 = t406;
									let t414: R<1> = R([vcneq_u32(x64[0], t1[0])]);
									let t415: R<1> = R([vandq_u32(t405[0], t414[0])]);
									if any(&t415) {
										let t416: R<1> = R([vaddq_u32(x64[0], t9[0])]);
										let t417: R<1> = R([vmulq_u32(t52[0], t416[0])]);
										let t418: R<1> = R([vaddq_u32(x4[0], t417[0])]);
										let t419 = ix_on(t415, t418);
										x65 = ld_u32(x1 as *const u8, t419, 1);
										let t420: R<1>;
										let t421 = bits(&t415);
										if t421.count_ones() <= 2 {
											let t422 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
											let mut t423 = [0u32; 16];
											let mut t424 = t421;
											while t424 != 0 {
												let j = t424.trailing_zeros() as usize;
												t424 &= t424 - 1;
												let t425 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t422[j]);
												t423[j] = t425;
											}
											t420 = core::mem::transmute::<[u32; 16], R<1>>(t423);
										} else {
											t420 = i417e6678c131dda1(l, lid0, t415, x65);
										}
										let t426 = splat(6u32);
										let t427: R<1> = R([vcltq_u32(t420[0], t426[0])]);
										let t428: R<1> = R([vandq_u32(t415[0], t427[0])]);
										let mut t429: R<1> = t427;
										if any(&t428) {
											let t430: R<1>;
											let t431 = bits(&t428);
											if t431.count_ones() <= 2 {
												let t432 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
												let mut t433 = [0u32; 16];
												let mut t434 = t431;
												while t434 != 0 {
													let j = t434.trailing_zeros() as usize;
													t434 &= t434 - 1;
													let t435 = iacc2235152d60125(l, lid0, splat(u32::MAX), t432[j]);
													t433[j] = t435;
												}
												t430 = core::mem::transmute::<[u32; 16], R<1>>(t433);
											} else {
												t430 = i8befe95a94bef25a(l, lid0, t428, x65);
											}
											let t436: R<1>;
											let t437 = bits(&t428);
											if t437.count_ones() <= 2 {
												let t438 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
												let mut t439 = [0u32; 16];
												let mut t440 = t437;
												while t440 != 0 {
													let j = t440.trailing_zeros() as usize;
													t440 &= t440 - 1;
													let t441 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t438[j]);
													t439[j] = t441;
												}
												t436 = core::mem::transmute::<[u32; 16], R<1>>(t439);
											} else {
												t436 = i417e6678c131dda1(l, lid0, t428, x65);
											}
											let t442: R<1>;
											let t443 = bits(&t428);
											if t443.count_ones() <= 2 {
												let t444 = core::mem::transmute::<R<1>, [u32; 16]>(t436);
												let mut t445 = [0u32; 16];
												let mut t446 = t443;
												while t446 != 0 {
													let j = t446.trailing_zeros() as usize;
													t446 &= t446 - 1;
													let t447 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t444[j]);
													t445[j] = t447;
												}
												t442 = core::mem::transmute::<[u32; 16], R<1>>(t445);
											} else {
												t442 = i353605ab1b6da8e1(l, lid0, t428, t436);
											}
											let t448: R<1> = R([vceqq_u32(t430[0], t442[0])]);
											t429 = R([vbslq_u32(t428[0], t448[0], t429[0])]);
										}
										let t449: R<1> = R([vandq_u32(t415[0], t429[0])]);
										{
											x61 = R([vbslq_u32(t449[0], x65[0], x61[0])]);
										}
									}
								}
							}
							let t450: R<1> = R([vcneq_u32(x61[0], t1[0])]);
							let t451: R<1> = R([vandq_u32(t386[0], t450[0])]);
							{
								let t452: R<1>;
								let t453 = bits(&t451);
								if t453.count_ones() <= 2 {
									let t454 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
									let mut t455 = [0u32; 16];
									let mut t456 = t453;
									while t456 != 0 {
										let j = t456.trailing_zeros() as usize;
										t456 &= t456 - 1;
										let t457 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t454[j]);
										t455[j] = t457;
									}
									t452 = core::mem::transmute::<[u32; 16], R<1>>(t455);
								} else {
									t452 = iede3aa064b7dd162(l, lid0, t451, x61);
								}
								x59 = R([vbslq_u32(t451[0], t452[0], x59[0])]);
							}
							let t458: R<1> = R([vbicq_u32(t386[0], t450[0])]);
							{
								let t459 = splat(6u32);
								let t460: R<1> = R([vceqq_u32(x51[0], t459[0])]);
								let t461: R<1> = R([vandq_u32(x8[0], t460[0])]);
								let t462: R<1> = R([vmvnq_u32(t461[0])]);
								let t463: R<1> = R([vorrq_u32(t462[0], x42[0])]);
								let t464: R<1> = R([vandq_u32(t458[0], t463[0])]);
								{
									x58 = R([vbslq_u32(t464[0], x22[0], x58[0])]);
									x59 = R([vbslq_u32(t464[0], x22[0], x59[0])]);
									let t465 = x22;
									x22 = R([vsubq_u32(x22[0], t464[0])]);
								}
							}
						}
						let t466: R<1> = R([vmulq_u32(t52[0], x21[0])]);
						let t467: R<1> = R([vaddq_u32(x4[0], t466[0])]);
						let t468 = words1(t467);
						stj_u32(t382, x52, |j| (x1 as *mut u8).add(t468[j] as usize * 1));
						let t469: R<1> = R([x40[0]]);
						let t470: R<1> = R([vaddq_u32(x21[0], t9[0])]);
						let t471: R<1> = R([vmulq_u32(t52[0], t470[0])]);
						let t472: R<1> = R([vaddq_u32(x4[0], t471[0])]);
						let t473 = words1(t472);
						stj_u32(t382, t469, |j| (x1 as *mut u8).add(t473[j] as usize * 1));
						let t474: R<1> = R([vaddq_u32(x21[0], t10[0])]);
						let t475: R<1> = R([vmulq_u32(t52[0], t474[0])]);
						let t476: R<1> = R([vaddq_u32(x4[0], t475[0])]);
						let t477 = words1(t476);
						stj_u32(t382, x41, |j| (x1 as *mut u8).add(t477[j] as usize * 1));
						let t478: R<1> = R([vshlq_u32(x44[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t479: R<1> = R([vorrq_u32(x53[0], t478[0])]);
						let t480: R<1> = R([vshlq_u32(x54[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t481: R<1> = R([vorrq_u32(t479[0], t480[0])]);
						let t482 = splat(3u32);
						let t483: R<1> = R([vaddq_u32(x21[0], t482[0])]);
						let t484: R<1> = R([vmulq_u32(t52[0], t483[0])]);
						let t485: R<1> = R([vaddq_u32(x4[0], t484[0])]);
						let t486 = words1(t485);
						stj_u32(t382, t481, |j| (x1 as *mut u8).add(t486[j] as usize * 1));
						let t487: R<1> = R([x37[0]]);
						let t488: R<1> = R([vaddq_u32(x21[0], t52[0])]);
						let t489: R<1> = R([vmulq_u32(t52[0], t488[0])]);
						let t490: R<1> = R([vaddq_u32(x4[0], t489[0])]);
						let t491 = words1(t490);
						stj_u32(t382, t487, |j| (x1 as *mut u8).add(t491[j] as usize * 1));
						let t492: R<1> = R([x38[0]]);
						let t493: R<1> = R([vaddq_u32(x21[0], t231[0])]);
						let t494: R<1> = R([vmulq_u32(t52[0], t493[0])]);
						let t495: R<1> = R([vaddq_u32(x4[0], t494[0])]);
						let t496 = words1(t495);
						stj_u32(t382, t492, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
						let t497 = splat(6u32);
						let t498: R<1> = R([vaddq_u32(x21[0], t497[0])]);
						let t499: R<1> = R([vmulq_u32(t52[0], t498[0])]);
						let t500: R<1> = R([vaddq_u32(x4[0], t499[0])]);
						let t501 = words1(t500);
						stj_u32(t382, x58, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
						x66 = t8;
						x67 = 0u32;
						let mut t502 = t382;
						loop {
							let t503 = splat(x67);
							let t504: R<1> = R([vcltq_u32(t503[0], x41[0])]);
							t502 = R([vandq_u32(t502[0], t504[0])]);
							if !any(&t502) { break; }
							let t505 = splat(x67);
							x68 = ied705bb42b4d0310(l, lid0, t502, x0, x5, x6, x37, x38, t505);
							let t506 = cat_w(lo(x68), Z1);
							x70 = i7ad5e9c1b9d6e6ec(l, lid0, t502, x0, x5, t506, &mut x69);
							x71 = t8;
							let t507: R<1> = R([vaddq_u32(x21[0], t56[0])]);
							let t508 = splat(4u32.wrapping_mul(x67));
							x72 = R([vaddq_u32(t507[0], t508[0])]);
							let t509: R<1> = R([vmulq_u32(t52[0], x72[0])]);
							let t510: R<1> = R([vaddq_u32(x4[0], t509[0])]);
							let t511 = words1(t510);
							stj_u32(t502, t8, |j| (x1 as *mut u8).add(t511[j] as usize * 1));
							let t512: R<1> = R([vceqq_u32(x70[0], t9[0])]);
							let t513: R<1> = R([vandq_u32(t502[0], t512[0])]);
							if any(&t513) {
								let t514: R<1>;
								let t515 = bits(&t513);
								if t515.count_ones() <= 2 {
									let t516 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t517 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
									let t518 = core::mem::transmute::<R<2>, [u32; 32]>(x69);
									let mut t519 = [0u32; 16];
									let mut t520 = t515;
									while t520 != 0 {
										let j = t520.trailing_zeros() as usize;
										t520 &= t520 - 1;
										let t521 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t516[j], t517[j], ((t518[16 + j] as u64) << 32 | t518[j] as u64) as i64);
										t519[j] = t521;
									}
									t514 = core::mem::transmute::<[u32; 16], R<1>>(t519);
								} else {
									t514 = ib4ba6d4e10d9f135(l, lid0, t513, x1, x4, x72, x69);
								}
								x73 = t514;
								let t522: R<1> = R([vcneq_u32(x73[0], t1[0])]);
								let t523: R<1> = R([vcgeq_u32(x73[0], x21[0])]);
								let t524: R<1> = R([vandq_u32(t522[0], t523[0])]);
								let t525: R<1> = R([vandq_u32(t513[0], t524[0])]);
								if any(&t525) {
									x70 = R([vbslq_u32(t525[0], t482[0], x70[0])]);
									let t526: R<1> = R([vaddq_u32(x73[0], t9[0])]);
									let t527: R<1> = R([vmulq_u32(t52[0], t526[0])]);
									let t528: R<1> = R([vaddq_u32(x4[0], t527[0])]);
									let t529 = ix_on(t525, t528);
									let t530 = ld_u32(x1 as *const u8, t529, 1);
									x71 = R([vbslq_u32(t525[0], t530[0], x71[0])]);
								}
								let t531: R<1> = R([vbicq_u32(t513[0], t524[0])]);
								if any(&t531) {
									let t532: R<1> = R([vcneq_u32(x73[0], t1[0])]);
									let t533: R<1> = R([vandq_u32(t531[0], t532[0])]);
									if any(&t533) {
										x70 = R([vbslq_u32(t533[0], t10[0], x70[0])]);
										let t534: R<1> = R([vaddq_u32(x73[0], t9[0])]);
										let t535: R<1> = R([vmulq_u32(t52[0], t534[0])]);
										let t536: R<1> = R([vaddq_u32(x4[0], t535[0])]);
										let t537 = ix_on(t533, t536);
										let t538 = ld_u32(x1 as *const u8, t537, 1);
										x71 = R([vbslq_u32(t533[0], t538[0], x71[0])]);
									}
									let t539: R<1> = R([vbicq_u32(t531[0], t532[0])]);
									{
										let t540: R<1> = R([vcneq_u32(x51[0], t1[0])]);
										let t541: R<1> = R([vandq_u32(x8[0], t540[0])]);
										let t542 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t543: R<1> = R([vandq_u32(t541[0], t542[0])]);
										let t544: R<1> = R([vandq_u32(t539[0], t543[0])]);
										{
											let t545: R<1>;
											let t546 = bits(&t544);
											if t546.count_ones() <= 2 {
												let mut t547 = [0u32; 16];
												let mut t548 = t546;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t547[j] = t549;
												}
												t545 = core::mem::transmute::<[u32; 16], R<1>>(t547);
											} else {
												let t550 = ia74b283322bfa4b0(l, lid0, t544, 255u32, 255u32, 0u32);
												t545 = splat(t550);
											}
											x71 = R([vbslq_u32(t544[0], t545[0], x71[0])]);
										}
										let t551: R<1> = R([vbicq_u32(t539[0], t543[0])]);
										{
											let t552: R<1> = R([vceqq_u32(x51[0], t1[0])]);
											let mut t553 = Z1;
											let t554: R<1> = R([vandq_u32(t551[0], t552[0])]);
											let t555: R<1> = R([vbicq_u32(t551[0], t552[0])]);
											{
												let t556 = splat(254u32);
												t553 = R([vbslq_u32(t554[0], t556[0], t553[0])]);
											}
											{
												t553 = R([vbslq_u32(t555[0], x51[0], t553[0])]);
											}
											let t557: R<1>;
											let t558 = bits(&t551);
											if t558.count_ones() <= 2 {
												let t559 = core::mem::transmute::<R<1>, [u32; 16]>(x59);
												let t560 = core::mem::transmute::<R<1>, [u32; 16]>(t553);
												let mut t561 = [0u32; 16];
												let mut t562 = t558;
												while t562 != 0 {
													let j = t562.trailing_zeros() as usize;
													t562 &= t562 - 1;
													let t563 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t559[j], t560[j], x67);
													t561[j] = t563;
												}
												t557 = core::mem::transmute::<[u32; 16], R<1>>(t561);
											} else {
												t557 = i0ccbb6aa19eaf48c(l, lid0, t551, x59, t553, x67);
											}
											x71 = R([vbslq_u32(t551[0], t557[0], x71[0])]);
										}
									}
								}
							}
							let t564: R<1> = R([vceqq_u32(x70[0], t10[0])]);
							let t565: R<1> = R([vceqq_u32(x70[0], t52[0])]);
							let t566: R<1> = R([vorrq_u32(t564[0], t565[0])]);
							let t567: R<1> = R([vceqq_u32(x70[0], t231[0])]);
							let t568: R<1> = R([vorrq_u32(t566[0], t567[0])]);
							let t569: R<1> = R([vandq_u32(t502[0], t568[0])]);
							{
								let t570 = splat(1u32.wrapping_shl(x67 as u32));
								let t571: R<1> = R([vorrq_u32(x66[0], t570[0])]);
								x66 = R([vbslq_u32(t569[0], t571[0], x66[0])]);
							}
							let t572: R<1> = R([vmulq_u32(t52[0], x72[0])]);
							let t573: R<1> = R([vaddq_u32(x4[0], t572[0])]);
							let t574 = words1(t573);
							stj_u32(t502, x70, |j| (x1 as *mut u8).add(t574[j] as usize * 1));
							let t575: R<1> = R([vaddq_u32(x72[0], t9[0])]);
							let t576: R<1> = R([vmulq_u32(t52[0], t575[0])]);
							let t577: R<1> = R([vaddq_u32(x4[0], t576[0])]);
							let t578 = words1(t577);
							stj_u32(t502, x71, |j| (x1 as *mut u8).add(t578[j] as usize * 1));
							let t579: R<1> = R([x69[0]]);
							let t580: R<1> = R([vaddq_u32(x72[0], t10[0])]);
							let t581: R<1> = R([vmulq_u32(t52[0], t580[0])]);
							let t582: R<1> = R([vaddq_u32(x4[0], t581[0])]);
							let t583 = words1(t582);
							stj_u32(t502, t579, |j| (x1 as *mut u8).add(t583[j] as usize * 1));
							let t584 = shr64(x69, 32u64 as u32);
							let t585: R<1> = R([t584[0]]);
							let t586: R<1> = R([vaddq_u32(x72[0], t482[0])]);
							let t587: R<1> = R([vmulq_u32(t52[0], t586[0])]);
							let t588: R<1> = R([vaddq_u32(x4[0], t587[0])]);
							let t589 = words1(t588);
							stj_u32(t502, t585, |j| (x1 as *mut u8).add(t589[j] as usize * 1));
							let t590: R<1> = R([vandq_u32(t502[0], live[0])]);
							let t591 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t592 = splat(7u32);
						let t593: R<1> = R([vaddq_u32(x21[0], t592[0])]);
						let t594: R<1> = R([vmulq_u32(t52[0], t593[0])]);
						let t595: R<1> = R([vaddq_u32(x4[0], t594[0])]);
						let t596 = words1(t595);
						stj_u32(t382, x66, |j| (x1 as *mut u8).add(t596[j] as usize * 1));
						let t597: R<1> = R([vmulq_u32(t52[0], x41[0])]);
						let t598: R<1> = R([vaddq_u32(t56[0], t597[0])]);
						let t599: R<1> = R([vaddq_u32(x21[0], t598[0])]);
						x21 = R([vbslq_u32(t382[0], t599[0], x21[0])]);
						let t600 = ne64(x39, x9);
						let t601: R<1> = R([vandq_u32(t382[0], t600[0])]);
						{
							let t602 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = R([vbslq_u32(t601[0], t602[0], x24[0])]);
						}
					}
				}
				let t603: R<1> = R([vandq_u32(t213[0], live[0])]);
				let t604 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = R([vandq_u32(t213[0], live[0])]);
			}
			if any(&live) {
				let t605: R<1> = R([vandq_u32(live[0], x19[0])]);
				if any(&t605) {
					let t606: R<1> = R([vmulq_u32(t52[0], x21[0])]);
					let t607: R<1> = R([vaddq_u32(x4[0], t606[0])]);
					let t608 = words1(t607);
					stj_u32(t605, t56, |j| (x1 as *mut u8).add(t608[j] as usize * 1));
					let t609: R<1> = R([x7[0]]);
					let t610: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t611: R<1> = R([vmulq_u32(t52[0], t610[0])]);
					let t612: R<1> = R([vaddq_u32(x4[0], t611[0])]);
					let t613 = words1(t612);
					stj_u32(t605, t609, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
					let t614: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t615: R<1> = R([vmulq_u32(t52[0], t614[0])]);
					let t616: R<1> = R([vaddq_u32(x4[0], t615[0])]);
					let t617 = words1(t616);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t617[j] as usize * 1));
					let t618 = splat(3u32);
					let t619: R<1> = R([vaddq_u32(x21[0], t618[0])]);
					let t620: R<1> = R([vmulq_u32(t52[0], t619[0])]);
					let t621: R<1> = R([vaddq_u32(x4[0], t620[0])]);
					let t622 = splat(255u32);
					let t623 = words1(t621);
					stj_u32(t605, t622, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
					let t624: R<1> = R([vaddq_u32(x21[0], t52[0])]);
					let t625: R<1> = R([vmulq_u32(t52[0], t624[0])]);
					let t626: R<1> = R([vaddq_u32(x4[0], t625[0])]);
					let t627 = words1(t626);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t627[j] as usize * 1));
					let t628 = splat(5u32);
					let t629: R<1> = R([vaddq_u32(x21[0], t628[0])]);
					let t630: R<1> = R([vmulq_u32(t52[0], t629[0])]);
					let t631: R<1> = R([vaddq_u32(x4[0], t630[0])]);
					let t632 = words1(t631);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t632[j] as usize * 1));
					let t633 = splat(6u32);
					let t634: R<1> = R([vaddq_u32(x21[0], t633[0])]);
					let t635: R<1> = R([vmulq_u32(t52[0], t634[0])]);
					let t636: R<1> = R([vaddq_u32(x4[0], t635[0])]);
					let t637 = words1(t636);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t637[j] as usize * 1));
					let t638 = splat(7u32);
					let t639: R<1> = R([vaddq_u32(x21[0], t638[0])]);
					let t640: R<1> = R([vmulq_u32(t52[0], t639[0])]);
					let t641: R<1> = R([vaddq_u32(x4[0], t640[0])]);
					let t642 = words1(t641);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t642[j] as usize * 1));
					let t643: R<1> = R([vaddq_u32(x4[0], t82[0])]);
					let t644 = words1(t643);
					stj_u32(t605, x22, |j| (x1 as *mut u8).add(t644[j] as usize * 1));
					res = R([vbslq_u32(t605[0], t8[0], res[0])]);
					live = R([vbicq_u32(live[0], t605[0])]);
				}
				if any(&live) {
					let t645: R<1> = R([vmulq_u32(t52[0], x21[0])]);
					let t646: R<1> = R([vaddq_u32(x4[0], t645[0])]);
					let t647 = splat(6u32);
					let t648 = words1(t646);
					stj_u32(live, t647, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649: R<1> = R([x7[0]]);
					let t650: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t651: R<1> = R([vmulq_u32(t52[0], t650[0])]);
					let t652: R<1> = R([vaddq_u32(x4[0], t651[0])]);
					let t653 = words1(t652);
					stj_u32(live, t649, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t655: R<1> = R([vmulq_u32(t52[0], t654[0])]);
					let t656: R<1> = R([vaddq_u32(x4[0], t655[0])]);
					let t657 = words1(t656);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t657[j] as usize * 1));
					let t658 = splat(3u32);
					let t659: R<1> = R([vaddq_u32(x21[0], t658[0])]);
					let t660: R<1> = R([vmulq_u32(t52[0], t659[0])]);
					let t661: R<1> = R([vaddq_u32(x4[0], t660[0])]);
					let t662 = splat(255u32);
					let t663 = words1(t661);
					stj_u32(live, t662, |j| (x1 as *mut u8).add(t663[j] as usize * 1));
					let t664: R<1> = R([vaddq_u32(x21[0], t52[0])]);
					let t665: R<1> = R([vmulq_u32(t52[0], t664[0])]);
					let t666: R<1> = R([vaddq_u32(x4[0], t665[0])]);
					let t667 = words1(t666);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t667[j] as usize * 1));
					let t668 = splat(5u32);
					let t669: R<1> = R([vaddq_u32(x21[0], t668[0])]);
					let t670: R<1> = R([vmulq_u32(t52[0], t669[0])]);
					let t671: R<1> = R([vaddq_u32(x4[0], t670[0])]);
					let t672 = words1(t671);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t672[j] as usize * 1));
					let t673: R<1> = R([vaddq_u32(x21[0], t647[0])]);
					let t674: R<1> = R([vmulq_u32(t52[0], t673[0])]);
					let t675: R<1> = R([vaddq_u32(x4[0], t674[0])]);
					let t676 = words1(t675);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t676[j] as usize * 1));
					x74 = t8;
					x75 = 0u32;
					let mut t677 = live;
					loop {
						let t678 = splat(x75);
						let t679: R<1> = R([vcltq_u32(t678[0], x20[0])]);
						t677 = R([vandq_u32(t677[0], t679[0])]);
						if !any(&t677) { break; }
						let t680 = splat64(((-1i32) as i64) as u64);
						let t681 = splat64(((-1i32) as i64) as u64);
						let t682 = splat(x75);
						x76 = ied705bb42b4d0310(l, lid0, t677, x0, x5, x6, t680, t681, t682);
						let t683: R<1> = R([vceqq_u32(x76[0], t1[0])]);
						let t684: R<1> = R([vandq_u32(t677[0], t683[0])]);
						{
							res = R([vbslq_u32(t684[0], t56[0], res[0])]);
							live = R([vbicq_u32(live[0], t684[0])]);
						}
						let t685: R<1> = R([vandq_u32(t677[0], live[0])]);
						if any(&t685) {
							let t686 = cat_w(lo(x76), Z1);
							x78 = i7ad5e9c1b9d6e6ec(l, lid0, t685, x0, x5, t686, &mut x77);
							x79 = t8;
							let t687: R<1> = R([vaddq_u32(x21[0], t56[0])]);
							let t688 = splat(4u32.wrapping_mul(x75));
							x80 = R([vaddq_u32(t687[0], t688[0])]);
							let t689: R<1> = R([vceqq_u32(x78[0], t9[0])]);
							let t690: R<1> = R([vandq_u32(t685[0], t689[0])]);
							if any(&t690) {
								let t691: R<1>;
								let t692 = bits(&t690);
								if t692.count_ones() <= 2 {
									let t693 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t694 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t695 = core::mem::transmute::<R<2>, [u32; 32]>(x77);
									let mut t696 = [0u32; 16];
									let mut t697 = t692;
									while t697 != 0 {
										let j = t697.trailing_zeros() as usize;
										t697 &= t697 - 1;
										let t698 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t693[j], t694[j], ((t695[16 + j] as u64) << 32 | t695[j] as u64) as i64);
										t696[j] = t698;
									}
									t691 = core::mem::transmute::<[u32; 16], R<1>>(t696);
								} else {
									t691 = ib4ba6d4e10d9f135(l, lid0, t690, x1, x4, x21, x77);
								}
								x81 = t691;
								let t699: R<1> = R([vceqq_u32(x81[0], t1[0])]);
								let t700: R<1> = R([vandq_u32(t690[0], t699[0])]);
								{
									res = R([vbslq_u32(t700[0], t647[0], res[0])]);
									live = R([vbicq_u32(live[0], t700[0])]);
								}
								let t701: R<1> = R([vandq_u32(t690[0], live[0])]);
								if any(&t701) {
									x78 = R([vbslq_u32(t701[0], t10[0], x78[0])]);
									let t702: R<1> = R([vaddq_u32(x81[0], t9[0])]);
									let t703: R<1> = R([vmulq_u32(t52[0], t702[0])]);
									let t704: R<1> = R([vaddq_u32(x4[0], t703[0])]);
									let t705 = ix_on(t701, t704);
									let t706 = ld_u32(x1 as *const u8, t705, 1);
									x79 = R([vbslq_u32(t701[0], t706[0], x79[0])]);
								}
							}
							let t707: R<1> = R([vbicq_u32(t685[0], t689[0])]);
							if any(&t707) {
								let t708: R<1> = R([vceqq_u32(x78[0], t647[0])]);
								let t709: R<1> = R([vandq_u32(t707[0], t708[0])]);
								{
									res = R([vbslq_u32(t709[0], t647[0], res[0])]);
									live = R([vbicq_u32(live[0], t709[0])]);
								}
								let t710: R<1> = R([vbicq_u32(t707[0], t708[0])]);
								if any(&t710) {
									let t711: R<1> = R([vceqq_u32(x78[0], t8[0])]);
									let t712: R<1> = R([vandq_u32(t710[0], t711[0])]);
									{
										res = R([vbslq_u32(t712[0], t56[0], res[0])]);
										live = R([vbicq_u32(live[0], t712[0])]);
									}
								}
							}
							let t713: R<1> = R([vandq_u32(t685[0], live[0])]);
							if any(&t713) {
								let t714 = splat(1u32.wrapping_shl(x75 as u32));
								let t715: R<1> = R([vorrq_u32(x74[0], t714[0])]);
								x74 = R([vbslq_u32(t713[0], t715[0], x74[0])]);
								let t716: R<1> = R([vmulq_u32(t52[0], x80[0])]);
								let t717: R<1> = R([vaddq_u32(x4[0], t716[0])]);
								let t718 = words1(t717);
								stj_u32(t713, x78, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
								let t719: R<1> = R([vaddq_u32(x80[0], t9[0])]);
								let t720: R<1> = R([vmulq_u32(t52[0], t719[0])]);
								let t721: R<1> = R([vaddq_u32(x4[0], t720[0])]);
								let t722 = words1(t721);
								stj_u32(t713, x79, |j| (x1 as *mut u8).add(t722[j] as usize * 1));
								let t723: R<1> = R([x77[0]]);
								let t724: R<1> = R([vaddq_u32(x80[0], t10[0])]);
								let t725: R<1> = R([vmulq_u32(t52[0], t724[0])]);
								let t726: R<1> = R([vaddq_u32(x4[0], t725[0])]);
								let t727 = words1(t726);
								stj_u32(t713, t723, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
								let t728 = shr64(x77, 32u64 as u32);
								let t729: R<1> = R([t728[0]]);
								let t730: R<1> = R([vaddq_u32(x80[0], t658[0])]);
								let t731: R<1> = R([vmulq_u32(t52[0], t730[0])]);
								let t732: R<1> = R([vaddq_u32(x4[0], t731[0])]);
								let t733 = words1(t732);
								stj_u32(t713, t729, |j| (x1 as *mut u8).add(t733[j] as usize * 1));
							}
						}
						let t734: R<1> = R([vandq_u32(t677[0], live[0])]);
						let t735 = x75;
						x75 = x75.wrapping_add(1u32);
						t677 = R([vandq_u32(t677[0], live[0])]);
					}
					if any(&live) {
						let t736 = splat(7u32);
						let t737: R<1> = R([vaddq_u32(x21[0], t736[0])]);
						let t738: R<1> = R([vmulq_u32(t52[0], t737[0])]);
						let t739: R<1> = R([vaddq_u32(x4[0], t738[0])]);
						let t740 = words1(t739);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t740[j] as usize * 1));
						let t741: R<1> = R([vaddq_u32(x4[0], t82[0])]);
						let t742 = words1(t741);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t742[j] as usize * 1));
						res = R([vbslq_u32(live[0], t8[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `kill_place_pass`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic391731326a70e7b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = i0e2a76dc9c2b1481(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic395575d6c67cf6b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if ((x2) == (0u32)) {
		res = splat64(4294967295u64);
		return res;
	}
	x3 = x2.wrapping_sub(1u32);
	x4 = id3957cb2441e3f89(l, lid0, live, x0, x1, x3);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = eq64(cat_w(t1, Z1), splat64(0u64));
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat64(x3 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = shr64(x4, 2u64 as u32);
		x5 = R([t5[0]]);
		let t6: R<1> = R([vsubq_u32(x5[0], t0[0])]);
		let t7 = splat(x2);
		let t8: R<1> = R([vcgeq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		{
			let t10 = splat64(4294967295u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t10[r], res[r])));
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		if any(&live) {
			let t11 = splat(x2);
			x6 = R([vsubq_u32(t11[0], x5[0])]);
			let t12 = splat(2u32);
			let t13: R<1> = R([vandq_u32(x4[0], t12[0])]);
			let t14 = ne64(cat_w(t13, Z1), splat64(0u64));
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16 = cat_w(lo(x6), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t15[0], t16[r], res[r])));
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t17 = Z1;
				let t18: R<1> = R([vceqq_u32(x6[0], t17[0])]);
				let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
				{
					let t20 = splat64(4294967295u64);
					res = R(core::array::from_fn(|r| vbslq_u32(t19[0], t20[r], res[r])));
					live = R([vbicq_u32(live[0], t19[0])]);
				}
				if any(&live) {
					let t21: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t22 = splat(t21 as u32);
					let t23 = splat((t21 >> 32) as u32);
					let t24: R<1> = R([vorrq_u32(t22[0], x6[0])]);
					let t25 = cat_w(t24, lo(t23));
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic39856a46d5322aa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = splat64(a0 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t0, x1, x2);
		return res;
	}
	let t1 = i34b4f86f8f1503f9(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t3) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a2);
		let t7 = if5bd2c2d1f477fb0(l, lid0, t3, t5, t6, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t7[r], t2[r])));
	}
	if any(&t4) {
		let t8 = i81ec57fa4bfb0930(l, lid0, t4, t1.as_ptr() as *const u8, 0u32, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t8[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3bf9e2590c16834(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	res = if8d8ed746820873a(l, lid0, live, x0, t1, x2, x3);
	return res;
}

/// `ukl_stc_u32`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3da5241ecad7a0d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = splat(3u32);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([x2i[0]]);
		let t10 = splat64(x2b as usize as u64) + cat_w(t9, Z1);
		let t11: R<1> = R([t10[0]]);
		let t12: R<2> = R([t8[0], t8[0]]);
		let t13 = x1 & t12;
		let t14 = splat64(x0 as usize as u64) + t13;
		sta_u32(t14, t8, t11);
	}
	let t15: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t16 = bits(&t15);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x2i);
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t17[16 + j] as u64) << 32 | t17[j] as u64, (x2b as *const u8).wrapping_add((t18[j] as usize).wrapping_mul(1)) as usize as u64, 32u32);
			}
		} else {
			let t20: R<1> = R([x2i[0]]);
			let t21 = splat64(x2b as usize as u64) + cat_w(t20, Z1);
			let t22 = cat_w(lo(t21), hi(t21));
			i7fb008987893e92e(l, lid0, t15, x0, x1, t22, 32u32);
		}
	}
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic43cbe625864fe42(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3634710536d86c54(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `wv_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4560c54a33318fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x1);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(5u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t7 = ie3f59bb709e17b41(l, lid0, t5, t13, x1);
		}
		let t14: R<1>;
		let t15 = bits(&t5);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = id46bae68a696b38f(l, lid0, splat(u32::MAX), t16[j]);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			t14 = if6b32ef2b360713a(l, lid0, t5, t7);
		}
		t3 = R([vbslq_u32(t5[0], t14[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `semi_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4745c29d8410f32(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<1>, x4: &mut R<1>) -> R<1> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z1; 4];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba981afb3b278e7a(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i4ecaf2ebb6448d25(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i86a88a7025391838(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i86a88a7025391838(l, lid0, live, t4, t5, x3);
	let t6: R<1> = R([vmvnq_u32(x9[0])]);
	let t7: R<1> = R([vandq_u32(x8[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t8[0], t9[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = i694e1522b53c85dd(l, lid0, t8, t11, t12, x3, t13);
			let t15 = i3e655e42f42b4dd7(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<1> = R([vshrq_n_u32::<31>(t15[0])]);
			let t17 = splat((x7 as i32) as u32);
			t10 = R([vcneq_u32(t16[0], t17[0])]);
		}
		let mut t18 = Z1;
		let t19: R<1> = R([vandq_u32(t8[0], t10[0])]);
		let t20: R<1> = R([vbicq_u32(t8[0], t10[0])]);
		{
			let t21 = splat((-1i32) as u32);
			t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = R([vbslq_u32(t20[0], t22[0], t18[0])]);
		}
		res = R([vbslq_u32(t8[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t23: R<1> = R([vmvnq_u32(x8[0])]);
		let t24: R<1> = R([vandq_u32(x9[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t26[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = i694e1522b53c85dd(l, lid0, t25, t28, t29, x3, t30);
				let t32 = i3e655e42f42b4dd7(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<1> = R([vshrq_n_u32::<31>(t32[0])]);
				let t34 = splat((x7 as i32) as u32);
				t27 = R([vcneq_u32(t33[0], t34[0])]);
			}
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t37: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				let t38 = splat(1i32 as u32);
				t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = R([vbslq_u32(t37[0], t39[0], t35[0])]);
			}
			res = R([vbslq_u32(t25[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vmvnq_u32(x8[0])]);
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42: R<1> = R([vorrq_u32(t40[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			{
				let t44 = splat(0i32 as u32);
				res = R([vbslq_u32(t43[0], t44[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t45[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = i694e1522b53c85dd(l, lid0, live, t46, t47, x3, t48);
				x11 = i3e655e42f42b4dd7(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = i3e655e42f42b4dd7(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
				let t50: R<1> = R([vshrq_n_u32::<31>(x11[0])]);
				let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
				let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
				{
					let t53 = splat(0i32 as u32);
					res = R([vbslq_u32(t52[0], t53[0], res[0])]);
					live = R([vbicq_u32(live[0], t52[0])]);
				}
				if any(&live) {
					let t54: R<1> = R([vshrq_n_u32::<31>(x12[0])]);
					let t55 = splat((x7 as i32) as u32);
					let t56: R<1> = R([vcneq_u32(t54[0], t55[0])]);
					let mut t57 = Z1;
					let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
					let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
					{
						let t60 = splat(1i32 as u32);
						t57 = R([vbslq_u32(t58[0], t60[0], t57[0])]);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = R([vbslq_u32(t59[0], t61[0], t57[0])]);
					}
					res = R([vbslq_u32(live[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `delta_runs_cap`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48bd467b4119623(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	x3 = 0u64;
	x4 = x1;
	loop {
		if !(x3 < x4) { break; }
		x5 = x3.wrapping_add(x4.wrapping_sub(x3).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
		let t0 = i2d39d3493fc836ce(l, lid0, live, x0, x2, x5);
		if (((320u64).wrapping_add((t0).wrapping_sub(320u64))) <= (x1)) {
			x3 = x5;
		} else {
			x4 = x5.wrapping_sub(1u64);
		}
	}
	res = x3 as u32;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a258fd651f7426(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ie8835a0165756e3e(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_52;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ow_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ab9c2c785d21c5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2611923443488327891u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 304);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = icbab8ffa7e9ae6ea(l, lid0, t0, x0b, x0i, x1, t7);
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t5);
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let mut t14 = [0u32; 32];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 0u32, (t12[16 + j] as u64) << 32 | t12[j] as u64, (t13[16 + j] as u64) << 32 | t13[j] as u64);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t9 = i9746db4fcee249a6(l, lid0, t0, t5, 0u32, x4, t8);
		}
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t9[r], x4[r])));
		let t18: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t19 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `ukl_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4e8f11043595ce3(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `sk_clear_form`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic51006b3beebfbb2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
			if !all(&t3) { break; }
			let t4 = Z1;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9: R<1> = R([vcltq_u32(t7[0], t8[0])]);
			t6 = R([vandq_u32(t6[0], t9[0])]);
			if !any(&t6) { break; }
			let t10 = Z1;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15: R<1> = R([vcltq_u32(t13[0], t14[0])]);
			if !all(&t15) { break; }
			let t16 = Z1;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
			t18 = R([vandq_u32(t18[0], t21[0])]);
			if !any(&t18) { break; }
			let t22 = Z1;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24: R<1> = R([vandq_u32(t18[0], live[0])]);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic53750207a546cbd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ie6d18cbf1fdf66ab(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `wv_rhead`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic539ad46c1a64814(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i096e30986a79374c(l, lid0, live, a0, x1, 4u32);
	if ((t0) != (4294967295u32)) {
		res = i096e30986a79374c(l, lid0, live, a0, x1, 2u32);
		return res;
	}
	let t1 = ic95fc8ed205069ce(l, lid0, live, x0.wrapping_add(40usize));
	if !(t1) {
		res = i096e30986a79374c(l, lid0, live, a0, x1, 3u32);
		return res;
	}
	res = i470b51067f3ebedb(l, lid0, live, a0, x1, x2, x3);
	return res;
}

/// `ch_single`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic53cd14cb31a98dc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z1; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	let t1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x10 = i065fb487b6dceb4c(l, lid0, live, x0, x2, x3, t1, t0, t0);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x10[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x7 = i7d19448374910ed6(l, lid0, t2, x0, x10);
		x8 = i4482cd6f36c0d1a2(l, lid0, t2, x0, x10);
		x5 = 0i32 != 0;
		let t6 = splat64(a0 as usize as u64);
		let t7 = splat(a1);
		let t8 = splat(4u32);
		let t9 = i35c2d45e0abb7129(l, lid0, t2, t6, t7, x10, t8);
		let t10: R<2>;
		let t11 = bits(&t2);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 32];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, t2, x1, 23u32);
			t10 = splat64(t16 as u64);
		}
		let t17 = eq64(t9, t10);
		let t18: R<1> = R([vandq_u32(t2[0], t17[0])]);
		if any(&t18) {
			t5 = R([vorrq_u32(t5[0], t18[0])]);
		}
		let t19: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t19) {
			let t20 = splat(5u32);
			let t21 = i35c2d45e0abb7129(l, lid0, t19, t6, t7, x10, t20);
			let t22 = ifbc3ee5a663eedfe(l, lid0, t19, x0, x2, x3, x7, x8);
			let t23: R<1>;
			let t24 = bits(&t19);
			if t24.count_ones() <= 2 {
				let t25 = core::mem::transmute::<R<2>, [u32; 32]>(t21);
				let t26 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
				let mut t27 = [0u32; 16];
				let mut t28 = t24;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t25[16 + j] as u64) << 32 | t25[j] as u64) as i64, t26[j]);
					t27[j] = t29;
				}
				t23 = core::mem::transmute::<[u32; 16], R<1>>(t27);
			} else {
				t23 = i7804de745f772c98(l, lid0, t19, x1, t21, t22);
			}
			let t30: R<1> = R([vceqq_u32(t23[0], t3[0])]);
			let t31: R<1> = R([vandq_u32(t19[0], t30[0])]);
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t31[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			let t33: R<1> = R([vbicq_u32(vandq_u32(t19[0], live[0]), t5[0])]);
			if any(&t33) {
				let t34 = Z1;
				x11 = ied705bb42b4d0310(l, lid0, t33, x0, x2, x3, x7, x8, t34);
				let t35: R<1> = R([vceqq_u32(x11[0], t3[0])]);
				let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
				{
					let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t36[0], t37[0], res[0])]);
					live = R([vbicq_u32(live[0], t36[0])]);
				}
				let t38: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t5[0])]);
				if any(&t38) {
					let t39 = cat_w(lo(x11), Z1);
					let t40 = i7ad5e9c1b9d6e6ec(l, lid0, t38, x0, x2, t39, &mut x12);
					let t41 = splat(1u32);
					let t42: R<1> = R([vcneq_u32(t40[0], t41[0])]);
					let t43: R<1> = R([vandq_u32(t38[0], t42[0])]);
					{
						let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t43[0], t44[0], res[0])]);
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t45: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t5[0])]);
					if any(&t45) {
						let t46 = ne64(x9, x12);
						let t47: R<1> = R([vandq_u32(x6[0], t46[0])]);
						let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
						{
							let t49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t48[0], t49[0], res[0])]);
							live = R([vbicq_u32(live[0], t48[0])]);
						}
						let t50: R<1> = R([vbicq_u32(vandq_u32(t45[0], live[0]), t5[0])]);
						if any(&t50) {
							let t51 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = R([vbslq_u32(t50[0], t51[0], x4[0])]);
							let t52 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = R([vbslq_u32(t50[0], t52[0], x6[0])]);
							x9 = R(core::array::from_fn(|r| vbslq_u32(t50[0], x12[r], x9[r])));
						}
					}
				}
			}
		}
		let t53: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t54 = splat(if x5 { u32::MAX } else { 0 });
		let t55 = i065fb487b6dceb4c(l, lid0, t53, x0, x2, x3, t54, x7, x8);
		x10 = R([vbslq_u32(t53[0], t55[0], x10[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

