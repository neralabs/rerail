//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `atoms_append`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic26131c7e7afed9b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x6, mut x10, mut x11, mut x12] = [Z1; 4];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = ib4824771414547f4(l, lid0, live, x0, 40u32);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = idd064f70cb3cdea1(l, lid0, live, x1);
	x7 = ib4824771414547f4(l, lid0, live, x0, 56u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 16u32);
	let mut t1 = splat(if x3 >= t0 { u32::MAX } else { 0 });
	if !(((x3) >= (t0))) {
		let t2 = splat(x4);
		let t3: R<1> = R([vaddq_u32(t2[0], x6[0])]);
		let t4 = ib4824771414547f4(l, lid0, live, x0, 24u32);
		let t5 = splat(t4);
		t1 = R([vcgtq_u32(t3[0], t5[0])]);
	}
	let t6 = splat(if x7 >= x5.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32) { u32::MAX } else { 0 });
	let t7: R<1> = R([vorrq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], live[0])]);
	if any(&t8) {
		res = 4294967295u32;
		return res;
	}
	let t9 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	x8 = t9.wrapping_add(x3);
	let t10 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	x9 = t10.wrapping_add(x4);
	x10 = splat(a0);
	let mut t11 = live;
	loop {
		let t12 = idc7d0578fbe271c7(l, lid0, t11, x1, &mut x10, &mut x11);
		x12 = t12;
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vcneq_u32(x12[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
		t11 = R([vandq_u32(t11[0], t17[0])]);
		if !any(&t11) { break; }
		x13 = 0u32;
		loop {
			let t18 = splat(x13);
			let t19: R<1> = R([vcltq_u32(t18[0], x12[0])]);
			let t20: R<1> = R([vandq_u32(t19[0], t11[0])]);
			if !any(&t20) { break; }
			let t21: R<1> = R([vshlq_u32(x11[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x13) & 31) as i32)))]);
			let t22: R<1> = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t23 = x9;
			x9 = x9.wrapping_add(1u32);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
			let t25 = bits(&t11);
			if t25 != 0 { let j = 31 - t25.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t23 as u64) as usize) as *mut u8).write_unaligned(t24[j] as u8); }
			let t26 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t27 = splat(x4);
	let t28: R<1> = R([vaddq_u32(t27[0], x6[0])]);
	let t29 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
	let t31 = bits(&live);
	if t31 != 0 { let j = 31 - t31.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t29.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t30[j] as usize).wrapping_mul(1) as u64); }
	let t32 = if4f8b1f886891105(l, lid0, live, x0, 72u32, 8u32);
	let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
	let t34 = bits(&live);
	if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add((t32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned((t33[8 + j] as u64) << 32 | t33[j] as u64); }
	i6bb0d06247a0251e(l, lid0, live, x0, 56u32, x7.wrapping_add(1u32));
	if6cda26ab58397d6(l, lid0, live, x0, x8, x2);
	let t35 = splat(x4);
	let t36: R<1> = R([vaddq_u32(t35[0], x6[0])]);
	i9fd3e3c9393cea65(l, lid0, live, x0, 40u32, t36);
	i6bb0d06247a0251e(l, lid0, live, x0, 32u32, x3.wrapping_add(1u32));
	res = x8;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic274fbf89c80876c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 208]; 8];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i2f205a375607f2a6(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x5 = idbb6018b887d2e5d(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = iec7d8b25d6ee4b51(l, lid0, t7, x0, x1, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = iec7d8b25d6ee4b51(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = iec7d8b25d6ee4b51(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = iec7d8b25d6ee4b51(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = idbb6018b887d2e5d(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_rel_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `wv_xwalk`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2a996f12270afea(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = splat(12u32);
	let t4: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t2 + cat_w(t5, Z1);
	let t7 = lda_u32(t6, live);
	let t8 = splat(536870912u32);
	let t9: R<1> = R([vandq_u32(t7[0], t8[0])]);
	let t10 = Z1;
	let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = i024f94def7fe59fb(l, lid0, t12, x0b, x0i, x1, x2, x3, x4, 0i32 != 0);
		res = R([vbslq_u32(t12[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t14 = ix_on(live, t0);
		let t15 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t14, 144);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t16 = i4e7f85ed6c92bde8(l, lid0, live, t15, x1);
		}
		x5 = t16;
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 144);
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 144);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = t33;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			t27 = i7c06c1558ed043dc(l, lid0, live, t26, x1);
		}
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
			let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			let mut t38 = [0u32; 8];
			let mut t39 = t35;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = i0eef5517b0747716(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j]);
				t38[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			t34 = id5731f759ce68c43(l, lid0, live, t24, t27);
		}
		x6 = t34;
		let t41 = splat(4294967295u32);
		let t42: R<1> = R([vceqq_u32(x6[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		{
			res = R([vbslq_u32(t43[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		if any(&live) {
			let t44 = splat(2u32);
			let t45: R<1> = R([vceqq_u32(x5[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			if any(&t46) {
				let t47 = i024f94def7fe59fb(l, lid0, t46, x0b, x0i, x1, x2, x3, x4, 1i32 != 0);
				res = R([vbslq_u32(t46[0], t47[0], res[0])]);
				live = R([vbicq_u32(live[0], t46[0])]);
			}
			if any(&live) {
				x7 = i024f94def7fe59fb(l, lid0, live, x0b, x0i, x1, x2, x3, x4, 0i32 != 0);
				let t48: R<1> = R([vcgtq_u32(x7[0], t10[0])]);
				let t49: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t48[0])]);
				let t50: R<1> = R([vbicq_u32(live[0], t49[0])]);
				let mut t51: R<1> = t49;
				if any(&t50) {
					let t52 = i7d607948ff57c317(l, lid0, t50, x0b, x0i, x1);
					let t53: R<1> = R([vmvnq_u32(t52[0])]);
					t51 = R([vbslq_u32(t50[0], t53[0], t51[0])]);
				}
				let t54: R<1> = R([vandq_u32(live[0], t51[0])]);
				{
					res = R([vbslq_u32(t54[0], x7[0], res[0])]);
					live = R([vbicq_u32(live[0], t54[0])]);
				}
				if any(&live) {
					let t55 = splat(4u32);
					let t56: R<1> = R([vceqq_u32(x5[0], t55[0])]);
					let mut t57 = Z1;
					let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
					let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
					if any(&t58) {
						let t60: R<1>;
						let t61 = bits(&t58);
						if t61.count_ones() <= 2 {
							let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
							let mut t63 = [0u32; 8];
							let mut t64 = t61;
							while t64 != 0 {
								let j = t64.trailing_zeros() as usize;
								t64 &= t64 - 1;
								let t65 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t62[j], 1u32, 1i32);
								t63[j] = t65;
							}
							t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
						} else {
							let t66 = splat(1u32);
							let t67 = splat(1i32 as u32);
							t60 = if887195a38fa21e0(l, lid0, t58, x0b, x0i, x6, t66, t67);
						}
						let t68 = ia463d18c0a6e6ea4(l, lid0, t58, x0b, x0i, x1, x6, t60, t41, t41);
						let t69: R<1> = R([vmvnq_u32(t68[0])]);
						let t70: R<1> = R([vandq_u32(t58[0], t69[0])]);
						let mut t71: R<1> = t69;
						if any(&t70) {
							let t72: R<1>;
							let t73 = bits(&t70);
							if t73.count_ones() <= 2 {
								let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t75 = [0u32; 8];
								let mut t76 = t73;
								while t76 != 0 {
									let j = t76.trailing_zeros() as usize;
									t76 &= t76 - 1;
									let t77 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t74[j], 0u32, 1i32);
									t75[j] = t77;
								}
								t72 = core::mem::transmute::<[u32; 8], R<1>>(t75);
							} else {
								let t78 = splat(1i32 as u32);
								t72 = if887195a38fa21e0(l, lid0, t70, x0b, x0i, x6, t10, t78);
							}
							let t79 = ia463d18c0a6e6ea4(l, lid0, t70, x0b, x0i, x1, x6, t72, t41, t41);
							let t80: R<1> = R([vmvnq_u32(t79[0])]);
							t71 = R([vbslq_u32(t70[0], t80[0], t71[0])]);
						}
						let t81: R<1> = R([vshrq_n_u32::<31>(t71[0])]);
						t57 = R([vbslq_u32(t58[0], t81[0], t57[0])]);
					}
					if any(&t59) {
						let t82 = ix_on(t59, t0);
						let t83 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t82, 144);
						let t84 = ix_on(t59, t0);
						let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 144);
						let t86 = ix_on(t59, t0);
						let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 144);
						let t88: R<1>;
						let t89 = bits(&t59);
						if t89.count_ones() <= 2 {
							let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
							let t91 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
							let mut t92 = [0u32; 8];
							let mut t93 = t89;
							while t93 != 0 {
								let j = t93.trailing_zeros() as usize;
								t93 &= t93 - 1;
								let t94 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, t91[j], 2u32);
								t92[j] = t94;
							}
							t88 = core::mem::transmute::<[u32; 8], R<1>>(t92);
						} else {
							t88 = i5eb6b67aede8ef98(l, lid0, t59, t85, t87, t44);
						}
						let t95: R<1> = R([t88[0]]);
						let t96 = t83 + cat_w(t95, Z1);
						let t97 = lda_u32(t96, t59);
						let t98: R<1>;
						let t99 = bits(&t59);
						if t99.count_ones() <= 2 {
							let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
							let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
							let t102 = core::mem::transmute::<R<1>, [u32; 8]>(t97);
							let mut t103 = [0u32; 8];
							let mut t104 = t99;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t100[j], t101[j], t102[j] as i32);
								t103[j] = t105;
							}
							t98 = core::mem::transmute::<[u32; 8], R<1>>(t103);
						} else {
							t98 = if887195a38fa21e0(l, lid0, t59, x0b, x0i, x6, x5, t97);
						}
						let t106 = ia463d18c0a6e6ea4(l, lid0, t59, x0b, x0i, x1, x6, t98, t41, t41);
						let t107: R<1> = R([vmvnq_u32(t106[0])]);
						let t108: R<1> = R([vshrq_n_u32::<31>(t107[0])]);
						t57 = R([vbslq_u32(t59[0], t108[0], t57[0])]);
					}
					x8 = R([vtstq_u32(t57[0], t57[0])]);
					let mut t109 = Z1;
					let t110: R<1> = R([vandq_u32(live[0], x8[0])]);
					let t111: R<1> = R([vbicq_u32(live[0], x8[0])]);
					if any(&t110) {
						let t112: R<1>;
						let t113 = bits(&t110);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
							let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
							let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let mut t118 = [0u32; 8];
							let mut t119 = t113;
							while t119 != 0 {
								let j = t119.trailing_zeros() as usize;
								t119 &= t119 - 1;
								let t120 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t114[j], 2147483647u32, 1i32, ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j]);
								t118[j] = t120;
							}
							t112 = core::mem::transmute::<[u32; 8], R<1>>(t118);
						} else {
							let t121 = splat(2147483647u32);
							let t122 = splat(1i32 as u32);
							t112 = ic987ace3c221391a(l, lid0, t110, x0b, x0i, x1, t121, t122, x3, x4, x7);
						}
						t109 = R([vbslq_u32(t110[0], t112[0], t109[0])]);
					}
					{
						t109 = R([vbslq_u32(t111[0], x7[0], t109[0])]);
					}
					res = R([vbslq_u32(live[0], t109[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `chains_place_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d0a0315839dc95(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `blooms_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `ch_fn_pattern`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic30c50c8b55f097b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x11, mut x13] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x6 = R([vsubq_u32(x2[0], t4[0])]);
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t10 = [0u32; 8];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i5b15aa6af28abf99(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64, t9[j]);
				t10[j] = t12;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t5 = ib78d51f9eb30ea9d(l, lid0, live, x0, x1, x6);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
		let t13: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			res = R([vbslq_u32(t14[0], t0[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15: R<1>;
			let t16 = bits(&live);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
				let mut t19 = [0u32; 8];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = idbefb54a0955186d(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
					t19[j] = if t21 { u32::MAX } else { 0 };
				}
				t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
			} else {
				t15 = id448eb15a6b06b6c(l, lid0, live, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
			}
			x7 = t15;
			let t22: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31))))]);
			x8 = R([vsubq_u32(t22[0], t4[0])]);
			x9 = t1;
			x10 = 0u32;
			let mut t23 = live;
			loop {
				let t24 = splat(x10);
				let t25: R<1> = R([vcltq_u32(t24[0], x6[0])]);
				t23 = R([vandq_u32(t23[0], t25[0])]);
				if !any(&t23) { break; }
				let t26: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((x10 & 31) as i32)))]);
				let t27: R<1> = R([vandq_u32(t26[0], t4[0])]);
				let t28: R<1> = R([vcneq_u32(t27[0], t1[0])]);
				let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
				{
					let t30: R<1>;
					let t31 = bits(&t29);
					if t31.count_ones() <= 2 {
						let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t33 = [0u32; 8];
						let mut t34 = t31;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), x10, t32[j] != 0);
							t33[j] = t35;
						}
						t30 = core::mem::transmute::<[u32; 8], R<1>>(t33);
					} else {
						let t36 = splat(x10);
						t30 = i64bf722434a89e9e(l, lid0, t29, t36, x7);
					}
					let t37: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(t30[0], vdupq_n_u32(31))))]);
					let t38: R<1> = R([vorrq_u32(x9[0], t37[0])]);
					x9 = R([vbslq_u32(t29[0], t38[0], x9[0])]);
				}
				let t39: R<1> = R([vandq_u32(t23[0], live[0])]);
				let t40 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t41: R<1> = R([vandq_u32(x4[0], x8[0])]);
			let t42: R<1> = R([vcneq_u32(t41[0], t1[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			{
				res = R([vbslq_u32(t43[0], t0[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t44: R<1> = R([vandq_u32(x9[0], x8[0])]);
				let t45: R<1> = R([vceqq_u32(t44[0], x8[0])]);
				let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
				{
					res = R([vbslq_u32(t46[0], t1[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
				if any(&live) {
					let t47: R<1> = R([vmvnq_u32(x9[0])]);
					x11 = R([vandq_u32(x8[0], t47[0])]);
					let t48: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31)))))]);
					let t49: R<1> = R([vandq_u32(t48[0], t4[0])]);
					let t50: R<1> = R([vceqq_u32(t49[0], t1[0])]);
					let t51: R<1> = R([vsubq_u32(x11[0], t4[0])]);
					let t52: R<1> = R([vandq_u32(x11[0], t51[0])]);
					let t53: R<1> = R([vcneq_u32(t52[0], t1[0])]);
					let t54: R<1> = R([vorrq_u32(t50[0], t53[0])]);
					let t55: R<1> = R([vandq_u32(live[0], t54[0])]);
					{
						res = R([vbslq_u32(t55[0], t0[0], res[0])]);
						live = R([vbicq_u32(live[0], t55[0])]);
					}
					if any(&live) {
						x12 = 1u32;
						let mut t56 = live;
						loop {
							let t57 = splat(if x12 < 3u32 { u32::MAX } else { 0 });
							t56 = R([vandq_u32(t56[0], t57[0])]);
							if !any(&t56) { break; }
							let t58: R<1>;
							let t59 = bits(&t56);
							if t59.count_ones() <= 2 {
								let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
								let t61 = core::mem::transmute::<R<1>, [u32; 8]>((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
								let mut t62 = [0u32; 8];
								let mut t63 = t59;
								while t63 != 0 {
									let j = t63.trailing_zeros() as usize;
									t63 &= t63 - 1;
									let t64 = i620aca10881b087b(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j], 1u32.wrapping_add(x12));
									t62[j] = t64;
								}
								t58 = core::mem::transmute::<[u32; 8], R<1>>(t62);
							} else {
								let t65 = splat(1u32.wrapping_add(x12));
								t58 = i3e91ac5fac0f36e0(l, lid0, t56, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], t65);
							}
							x13 = t58;
							let t66: R<1> = R([vcneq_u32(x13[0], t1[0])]);
							let t67 = splat(15u32);
							let t68: R<1> = R([vandq_u32(x13[0], t67[0])]);
							let t69: R<1> = R([vandq_u32(x9[0], x8[0])]);
							let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
							let t71: R<1> = R([vandq_u32(t66[0], t70[0])]);
							let t72: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))]);
							let t73: R<1> = R([vandq_u32(t72[0], t67[0])]);
							let t74: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(t73[0], vdupq_n_u32(31))))]);
							let t75: R<1> = R([vceqq_u32(x11[0], t74[0])]);
							let t76: R<1> = R([vandq_u32(t71[0], t75[0])]);
							let t77: R<1> = R([vandq_u32(t56[0], t76[0])]);
							{
								let t78 = splat(x12);
								res = R([vbslq_u32(t77[0], t78[0], res[0])]);
								live = R([vbicq_u32(live[0], t77[0])]);
							}
							let t79: R<1> = R([vandq_u32(t56[0], live[0])]);
							let t80 = x12;
							x12 = x12.wrapping_add(1u32);
							t56 = R([vandq_u32(t56[0], live[0])]);
						}
						if any(&live) {
							res = R([vbslq_u32(live[0], t0[0], res[0])]);
							live = R([vbicq_u32(live[0], live[0])]);
						}
					}
				}
			}
		}
	}
	res
}

/// `wave_source_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic33d764ed7b2ae05(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(1u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = icb19918e014521c0(l, lid0, live, x11, t19, x12, x10, x14, 1u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x15[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ie9b6294900e29a40(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i6e88b0b4f766674f(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z2;
				let t28: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t29: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t28) {
					let t30: R<2>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 16];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[8 + j] = (t35 >> 32) as u32;
						}
						t30 = core::mem::transmute::<[u32; 16], R<2>>(t32);
					} else {
						let t36 = i23fa898e87babca6(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
				}
				if any(&t29) {
					let t37: R<2>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[8 + j] = (t42 >> 32) as u32;
						}
						t37 = core::mem::transmute::<[u32; 16], R<2>>(t39);
					} else {
						let t43 = i23fa898e87babca6(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t37[r], t27[r])));
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t45[0])]);
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = i80c28ae0c4be5a04(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 1u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i070fe46b8ae13ed8(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 1u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t54 = live;
				loop {
					let t55: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t56: R<1> = R([vcltq_u32(x22[0], t55[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
						let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t54, x18, x22);
					}
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62: R<1> = R([vaddq_u32(x22[0], t16[0])]);
					let t63 = x22;
					x22 = t62;
				}
				let mut t64: bool = 1u32 == 1u32;
				if !t64 {
					t64 = 1u32 == 2u32;
				}
				let t65: R<1> = R([vmvnq_u32(x17[0])]);
				let t66: R<1> = R([vandq_u32(vdupq_n_u32(if t64 { u32::MAX } else { 0 }), t65[0])]);
				let t67 = Z1;
				let t68: R<1> = R([vcneq_u32(x21[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(t66[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
				{
					let t71: R<2>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t76: u64 = t75 as usize as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 16], R<2>>(t73);
					} else {
						let t77 = i23fa898e87babca6(l, lid0, t70, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t71 = splat64(t77 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t70, t71, 328u32, x21);
				}
				let mut t78: bool = 1u32 == 1u32;
				if !t78 {
					t78 = 1u32 == 2u32;
				}
				let t79: R<1> = R([vmvnq_u32(x17[0])]);
				let t80: R<1> = R([vandq_u32(vdupq_n_u32(if t78 { u32::MAX } else { 0 }), t79[0])]);
				let t81: R<1> = R([vcneq_u32(x21[0], t67[0])]);
				let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
				let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
				let mut t84: R<1> = t82;
				if any(&t83) {
					let t85: R<1>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut t88 = [0u32; 8];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = ice186aa41091bec4(l, lid0, splat(u32::MAX), x11, t87[j]);
							t88[j] = if t90 { u32::MAX } else { 0 };
						}
						t85 = core::mem::transmute::<[u32; 8], R<1>>(t88);
					} else {
						t85 = i7748aecea744287c(l, lid0, t83, x11, x15);
					}
					t84 = R([vbslq_u32(t83[0], t85[0], t84[0])]);
				}
				let t91: R<1> = R([vandq_u32(live[0], t84[0])]);
				{
					let t92: R<2>;
					let t93 = bits(&t91);
					if t93.count_ones() <= 2 {
						let mut t94 = [0u32; 16];
						let mut t95 = t93;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t97: u64 = t96 as usize as u64;
							t94[j] = t97 as u32;
							t94[8 + j] = (t97 >> 32) as u32;
						}
						t92 = core::mem::transmute::<[u32; 16], R<2>>(t94);
					} else {
						let t98 = i23fa898e87babca6(l, lid0, t91, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t92 = splat64(t98 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t91, t92, 376u32, x21);
				}
				let t99: R<1> = R([vmvnq_u32(x17[0])]);
				let t100: R<1> = R([vandq_u32(vdupq_n_u32(if 1u32 == 2u32 { u32::MAX } else { 0 }), t99[0])]);
				let mut t101 = Z1;
				let t102: R<1> = R([vandq_u32(live[0], t100[0])]);
				let t103: R<1> = R([vbicq_u32(live[0], t100[0])]);
				if any(&t102) {
					let t104: R<2>;
					let t105 = bits(&t102);
					if t105.count_ones() <= 2 {
						let mut t106 = [0u32; 16];
						let mut t107 = t105;
						while t107 != 0 {
							let j = t107.trailing_zeros() as usize;
							t107 &= t107 - 1;
							let t108 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t109: u64 = t108 as usize as u64;
							t106[j] = t109 as u32;
							t106[8 + j] = (t109 >> 32) as u32;
						}
						t104 = core::mem::transmute::<[u32; 16], R<2>>(t106);
					} else {
						let t110 = i23fa898e87babca6(l, lid0, t102, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t104 = splat64(t110 as usize as u64);
					}
					let t111: R<2>;
					let t112 = bits(&t102);
					if t112.count_ones() <= 2 {
						let mut t113 = [0u32; 16];
						let mut t114 = t112;
						while t114 != 0 {
							let j = t114.trailing_zeros() as usize;
							t114 &= t114 - 1;
							let t115 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t116: u64 = t115 as usize as u64;
							t113[j] = t116 as u32;
							t113[8 + j] = (t116 >> 32) as u32;
						}
						t111 = core::mem::transmute::<[u32; 16], R<2>>(t113);
					} else {
						let t117 = i23fa898e87babca6(l, lid0, t102, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t111 = splat64(t117 as usize as u64);
					}
					let t118: R<2>;
					let t119 = bits(&t102);
					if t119.count_ones() <= 2 {
						let mut t120 = [0u32; 16];
						let mut t121 = t119;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t123: u64 = t122 as usize as u64;
							t120[j] = t123 as u32;
							t120[8 + j] = (t123 >> 32) as u32;
						}
						t118 = core::mem::transmute::<[u32; 16], R<2>>(t120);
					} else {
						let t124 = i23fa898e87babca6(l, lid0, t102, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t118 = splat64(t124 as usize as u64);
					}
					let t125 = if899a0d6fe78e987(l, lid0, t102, arg0, x11, t104, t111, t118, t26.as_ptr(), x12, x10, x15);
					t101 = R([vbslq_u32(t102[0], t125[0], t101[0])]);
				}
				{
					t101 = R([vbslq_u32(t103[0], t67[0], t101[0])]);
				}
				x23 = t101;
				let t126: R<1> = R([vcneq_u32(x23[0], t67[0])]);
				let t127: R<1> = R([vandq_u32(live[0], t126[0])]);
				{
					let t128: R<2>;
					let t129 = bits(&t127);
					if t129.count_ones() <= 2 {
						let mut t130 = [0u32; 16];
						let mut t131 = t129;
						while t131 != 0 {
							let j = t131.trailing_zeros() as usize;
							t131 &= t131 - 1;
							let t132 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t133: u64 = t132 as usize as u64;
							t130[j] = t133 as u32;
							t130[8 + j] = (t133 >> 32) as u32;
						}
						t128 = core::mem::transmute::<[u32; 16], R<2>>(t130);
					} else {
						let t134 = i23fa898e87babca6(l, lid0, t127, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t128 = splat64(t134 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t127, t128, 336u32, x23);
				}
			}
		}
	}
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic35c51273f281402(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ib5260a8b9d41cc80(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i80bbb10da8387740(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `order_seal_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic38a66f70d26360e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i945306a10887187f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i945306a10887187f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `stats_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic38f217fa0734f66(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 120]; 8] {
	let mut x2 = [[0u8; 120]; 8];
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	x3 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let t0 = i7f67053ae8df059c(l, lid0, live, x0b, x0i, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 80); } }
	let t2 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	let t7 = splat(t6);
	let t8 = words1(t4);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = i5f24ed675e925d7d(l, lid0, live, x1);
	let t10 = splat(t9);
	let t11 = words1(t4);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t4);
	stj_u32(live, x3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 120));
	let t13 = splat(6u32);
	let t14 = words1(t4);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 120));
	let t15 = splat(2u32);
	let t16 = words1(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t16[j] as usize * 120));
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t17: R<1>;
		if ((x4) == (0u32)) {
			t17 = i88ff56e119611bbf(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32);
		} else {
			let t18 = ix_on(live, t4);
			let t19 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 120);
			let t20 = splat64(x1 as usize as u64);
			t17 = i3f17f166ad8bc938(l, lid0, live, t20, t19);
		}
		let t21 = splat(1024u32);
		let t22: R<1> = R([vaddq_u32(t17[0], t21[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vsubq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vshlq_u32(t24[0], vdupq_n_s32(-10))]);
		let t26 = words1(t4);
		stj_u32(live, t25, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t26[j] as usize * 120));
		let t27 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `kill_place_pass`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic391731326a70e7b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = i0e2a76dc9c2b1481(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `ch_single`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3c7275db1ca9f10(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<1> {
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
	x10 = ifcf376b0e11d9b4f(l, lid0, live, x0, x2, x3, 1i32 != 0, t0, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x10[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let mut t4 = Z1;
		x7 = i28f2cc2fe7408237(l, lid0, t1, x0, x10);
		x8 = ia88efc4e3f2d8073(l, lid0, t1, x0, x10);
		x5 = 0i32 != 0;
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = ie66e47c31f67939d(l, lid0, t1, t5, t6, x10, t7);
		let t9: R<1>;
		let t10 = bits(&t1);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as i64);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat64(x1 as usize as u64);
			t9 = idc24d06265ef9807(l, lid0, t1, t15, t8);
		}
		let t16: R<1> = R([vbicq_u32(t1[0], t9[0])]);
		let mut t17: R<1> = t9;
		if any(&t16) {
			let t18 = ie66e47c31f67939d(l, lid0, t16, t5, t6, x10, t7);
			let t19: R<2>;
			let t20 = bits(&t16);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 16];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 28u32);
					let t24: u64 = t23 as u64;
					t21[j] = t24 as u32;
					t21[8 + j] = (t24 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 16], R<2>>(t21);
			} else {
				let t25 = i33c18fc931fb820f(l, lid0, t16, x1, 28u32);
				t19 = splat64(t25 as u64);
			}
			let t26 = eq64(t18, t19);
			t17 = R([vbslq_u32(t16[0], t26[0], t17[0])]);
		}
		let t27: R<1> = R([vandq_u32(t1[0], t17[0])]);
		if any(&t27) {
			t4 = R([vorrq_u32(t4[0], t27[0])]);
		}
		let t28: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t4[0])]);
		if any(&t28) {
			let t29 = splat(5u32);
			let t30 = ie66e47c31f67939d(l, lid0, t28, t5, t6, x10, t29);
			let t31 = ie8e949bf2fc88d66(l, lid0, t28, x0, x2, x3, x7, x8);
			let t32: R<1>;
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t30);
				let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
				let mut t36 = [0u32; 8];
				let mut t37 = t33;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t34[8 + j] as u64) << 32 | t34[j] as u64) as i64, t35[j]);
					t36[j] = t38;
				}
				t32 = core::mem::transmute::<[u32; 8], R<1>>(t36);
			} else {
				let t39 = splat64(x1 as usize as u64);
				t32 = if1a36b5535dd44a3(l, lid0, t28, t39, t30, t31);
			}
			let t40: R<1> = R([vceqq_u32(t32[0], t2[0])]);
			let t41: R<1> = R([vandq_u32(t28[0], t40[0])]);
			{
				let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t41[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			let t43: R<1> = R([vbicq_u32(vandq_u32(t28[0], live[0]), t4[0])]);
			if any(&t43) {
				x11 = i8879e90130c64060(l, lid0, t43, x0, x2, x3, x7, x8, t0);
				let t44: R<1> = R([vceqq_u32(x11[0], t2[0])]);
				let t45: R<1> = R([vandq_u32(t43[0], t44[0])]);
				{
					let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t45[0], t46[0], res[0])]);
					live = R([vbicq_u32(live[0], t45[0])]);
				}
				let t47: R<1> = R([vbicq_u32(vandq_u32(t43[0], live[0]), t4[0])]);
				if any(&t47) {
					let t48 = cat_w(lo(x11), Z1);
					let t49 = i3fa33d6c9ecdfd8b(l, lid0, t47, x0, x2, t48, &mut x12);
					let t50 = splat(1u32);
					let t51: R<1> = R([vcneq_u32(t49[0], t50[0])]);
					let t52: R<1> = R([vandq_u32(t47[0], t51[0])]);
					{
						let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t52[0], t53[0], res[0])]);
						live = R([vbicq_u32(live[0], t52[0])]);
					}
					let t54: R<1> = R([vbicq_u32(vandq_u32(t47[0], live[0]), t4[0])]);
					if any(&t54) {
						let t55 = ne64(x9, x12);
						let t56: R<1> = R([vandq_u32(x6[0], t55[0])]);
						let t57: R<1> = R([vandq_u32(t54[0], t56[0])]);
						{
							let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t57[0], t58[0], res[0])]);
							live = R([vbicq_u32(live[0], t57[0])]);
						}
						let t59: R<1> = R([vbicq_u32(vandq_u32(t54[0], live[0]), t4[0])]);
						if any(&t59) {
							let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = R([vbslq_u32(t59[0], t60[0], x4[0])]);
							let t61 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = R([vbslq_u32(t59[0], t61[0], x6[0])]);
							x9 = R(core::array::from_fn(|r| vbslq_u32(t59[0], x12[r], x9[r])));
						}
					}
				}
			}
		}
		let t62: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t63 = ifcf376b0e11d9b4f(l, lid0, t62, x0, x2, x3, x5, x7, x8);
		x10 = R([vbslq_u32(t62[0], t63[0], x10[0])]);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ca8016af313954(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = ib56d9c7a0af815c3(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: i64;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		let t8 = iffeb2d142d338bd9(l, lid0, live, t7, t6, x2);
		let t9 = (bits(&live).trailing_zeros() as usize).min(7);
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
		t4 = { let j = t9; (((t10[8 + j] as u64) << 32 | t10[j] as u64) as i64) };
	} else {
		let t11 = splat(a3);
		let t12: R<1> = R([vsubq_u32(x1[0], t11[0])]);
		let t13 = splat64(a4 as usize as u64);
		let t14 = ibc739953c5838145(l, lid0, live, t13, t12, x2);
		let t15 = (bits(&live).trailing_zeros() as usize).min(7);
		let t16 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
		t4 = { let j = t15; (((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64) };
	}
	res = splat64(t4 as u64);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3cbac88e427dff6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = splat(t0);
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = i40fa696889852631(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let t11 = splat(x5);
			let t12: R<1> = R([vcgeq_u32(x4[0], t11[0])]);
			let t13 = splat(x3);
			let t14: R<1> = R([vaddq_u32(t13[0], x4[0])]);
			let t15 = ix_on(t8, t14);
			let t16 = ld_u8(a1 as *const u8, t15, 1);
			let t17: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t18 = splat(255u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20: R<1> = R([vcneq_u32(t16[0], t19[0])]);
			let t21: R<1> = R([vorrq_u32(t12[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t8[0], t21[0])]);
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t22[0], t23[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t25 = x9;
			x9 = x9.wrapping_add(1u32);
			let t26 = x4;
			x4 = R([vsubq_u32(x4[0], t24[0])]);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(x8[0], t27[0])]);
		let t29 = splat(x5);
		let t30: R<1> = R([vceqq_u32(x4[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(t28[0], t30[0])]);
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3d8fb38c4db8bb7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = Z1;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = i40fa696889852631(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4: R<1> = R([vcneq_u32(t3[0], t1[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t2 = R([vandq_u32(t2[0], t7[0])]);
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10: R<1> = R([vcltq_u32(t9[0], x5[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t15 = splat(8u32);
			let t16: R<1> = R([vmulq_u32(t15[0], t14[0])]);
			let t17: R<1> = R([t13[0]]);
			let t18: R<1> = R([t16[0]]);
			let t19 = shlv64(cat_w(t17, Z1), t18);
			let t20 = x2 | t19;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t20[r], x2[r])));
			let t21: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t22 = splat(7u32);
			let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t8[0], t23[0])]);
			{
				let t25: R<2>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t29 = [0u32; 16];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t27[8 + j] as u64) << 32 | t27[j] as u64, (t28[8 + j] as u64) << 32 | t28[j] as u64);
						let t32: u64 = t31;
						t29[j] = t32 as u32;
						t29[8 + j] = (t32 >> 32) as u32;
					}
					t25 = core::mem::transmute::<[u32; 16], R<2>>(t29);
				} else {
					t25 = i611fd4470fc4c518(l, lid0, t24, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t25[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t0[r], x2[r])));
			}
			let t33: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t34 = x7;
			x7 = x7.wrapping_add(1u32);
			let t35 = x6;
			x6 = R([vsubq_u32(x6[0], t33[0])]);
		}
	}
	let t36: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t37: R<1> = R([vcneq_u32(t36[0], t1[0])]);
	let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
	{
		let t39: R<2>;
		let t40 = bits(&t38);
		if t40.count_ones() <= 2 {
			let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t43 = [0u32; 16];
			let mut t44 = t40;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64, (t42[8 + j] as u64) << 32 | t42[j] as u64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t39 = core::mem::transmute::<[u32; 16], R<2>>(t43);
		} else {
			t39 = i611fd4470fc4c518(l, lid0, t38, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t39[r], x1[r])));
	}
	let t47 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t47);
	return res;
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4129425cb16892e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i437823b8bce0df02(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = ib8c1577fa9db923f(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12: R<1> = R([vcltq_u32(t4[0], t11[0])]);
		t3 = R([vbslq_u32(t2[0], t12[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `k0_args`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic413d919c80d4902(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x7 = splat(0i32 as u32);
	x8 = i04b93537496dee10(l, lid0, live, &mut (*x0), x5);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x8[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i0dc6d326a02aa616(l, lid0, t0, &mut (*x0), x8);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = sx64(x4);
			let t10 = x7;
			x7 = R([vsubq_u32(x7[0], t7[0])]);
			let t11 = sx64(t10);
			let t12 = cat_w(lo(x2), Z1);
			let t13 = cat_w(lo(x8), Z1);
			id3fd4ead39d0f9ab(l, lid0, t7, x1b, x1i, 2u32, (*x0)[22], t12, t8, t9, t11, t13);
			let mut t14 = t7;
			loop {
				x9 = i33033fbfedaafb4e(l, lid0, t14, &mut (*x0), x1b, x1i, x8, &mut (*x6));
				let t15: R<1> = R([vcneq_u32(x9[0], t1[0])]);
				let t16: R<1> = R([vandq_u32(t14[0], t15[0])]);
				{
					res = R([vbslq_u32(t16[0], x9[0], res[0])]);
					live = R([vbicq_u32(live[0], t16[0])]);
				}
				t14 = R([vandq_u32(t14[0], live[0])]);
				if any(&t14) {
					let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t14 = R([vandq_u32(t14[0], t17[0])]);
				}
				if !any(&t14) { break; }
			}
		}
		let t18: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t19 = ic1436fe7db4e6b6f(l, lid0, t18, &mut (*x0), x5, x8);
		x8 = R([vbslq_u32(t18[0], t19[0], x8[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic41e4cae8f18065e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i43865b7f32500065(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i43865b7f32500065(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_semi_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic42e55ba23977c14(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = icb19918e014521c0(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 3u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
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
			x15 = ib5abc2fe73186d81(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 3u32);
			let t23 = splat(805306368u32);
			let t24: R<1> = R([vorrq_u32(t23[0], x15[0])]);
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i5eb6b67aede8ef98(l, lid0, live, t25, t0, t26);
			let t28 = words1(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `wv_end_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic45fcc2ffc47b020(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	x6 = i6c26bb9a131a7cc4(l, lid0, live, x0, x5, x4);
	let t1 = if14f6669d904bb9c(l, lid0, live, x0, x5);
	if ((t1) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t2 = ibd14fec1350702d3(l, lid0, live, x0, x6);
	let t3: u32;
	if t2 {
		let t4 = i45f0b33370fd0a0b(l, lid0, live, x0, x6);
		t3 = t4.wrapping_sub(1u32).wrapping_add(0u32);
	} else {
		t3 = i45f0b33370fd0a0b(l, lid0, live, x0, x6);
	}
	res = i0eef5517b0747716(l, lid0, live, x1, t3);
	return res;
}

/// `sk_sat_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48619a771d6bc6f(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if (((x0).wrapping_add(x1)) < (x0)) {
		t0 = 18446744073709551615u64;
	} else {
		t0 = x0.wrapping_add(x1);
	}
	res = t0;
	return res;
}

/// `delta_runs_cap`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `sk_group_emit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48fcf99ce2b09a1(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z1; 10];
	let mut x11 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[0])]);
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<1>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 8];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14: R<1> = R(core::array::from_fn(|r| vldw_u8((t13 as *const u8).add(8 * r))));
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(t15[0], x7[0])]);
			let t17: R<1> = R([vaddq_u32(t16[0], t10[0])]);
			let t18 = words1(t17);
			stjf_u8(t14, |j| (x1 as *mut u8).add(t18[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t19 = live;
		loop {
			let t20 = iota(x8);
			let t21 = splat(256u32);
			let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
			t19 = R([vandq_u32(t19[0], t22[0])]);
			if !any(&t19) { break; }
			let t23 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t24: R<1>;
			if all(&t19) {
				t24 = R(core::array::from_fn(|r| vldw_u8((t23 as *const u8).add(8 * r))));
			} else {
				let t25 = ix_on(t19, t20);
				t24 = ld_u8(x0.wrapping_add(80usize) as *const u8, t25, 1);
			}
			let t26 = splat(x2);
			let t27: R<1> = R([vaddq_u32(t26[0], x7[0])]);
			let t28: R<1> = R([vaddq_u32(t27[0], t20[0])]);
			let t29 = words1(t28);
			stj_u8(t19, t24, |j| (x1 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t19[0], live[0])]);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t31 = splat(256u32);
	x7 = R([vaddq_u32(x7[0], t31[0])]);
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t32 = iota(x10);
		let t33: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t34 = Z2;
		let t35: R<1> = R([vmvnq_u32(t33[0])]);
		if any(&t33) {
			let mut t36: R<1>;
			if all(&t33) {
				let t37 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t36 = R([vld1q_u32(t37.add(0))]);
			} else {
				let t38 = ix_on(t33, t32);
				let t39 = x0.wrapping_add(336usize) as *const u32;
				let mut t40 = Z1;
				let t41 = words1(t38);
				t40 = ldj_u32(|j| t39.add(t41[j] as usize) as *const u8);
				t36 = t40;
			}
			let t42 = sx64(t36);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i421b93e78ad0d1d4(l, lid0, ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[8 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 16], R<2>>(t46);
			} else {
				t43 = i6754608daadf64a0(l, lid0, t33, t42);
			}
			t34 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t43[r], t34[r])));
		}
		{
			let t50 = splat64(0u64);
			t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t50[r], t34[r])));
		}
		x11 = t34;
		let t51: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54: R<1>;
			let t55 = bits(&t51);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = t59;
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t57);
			} else {
				t54 = ibbee39a3eaa4acd2(l, lid0, t51, x11);
			}
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t2[0], t52[0])]);
		}
		let t60 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t52, x3, x4, arg8);
		let t61 = iota(0u32);
		x12_0 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t61, 8);
		x12_4 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 8);
		let t62: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let t63: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t62[0])]);
		{
			let t64 = splat(x2);
			let t65: R<1> = R([vaddq_u32(t64[0], x7[0])]);
			let t66: R<1> = R([vaddq_u32(t65[0], x12_0[0])]);
			let t67: R<1>;
			let t68 = bits(&t63);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
				let t70 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t71 = [0u32; 8];
				let mut t72 = t68;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = ic5de1b2bef998174(l, lid0, x1, t69[j], (t70[8 + j] as u64) << 32 | t70[j] as u64);
					t71[j] = t73;
				}
				t67 = core::mem::transmute::<[u32; 8], R<1>>(t71);
			} else {
				t67 = iea1ff49f07fdfdc2(l, lid0, t63, x1, t66, x11);
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = ib74f182592f6f703(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t74: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t75 = i421b93e78ad0d1d4(l, lid0, t74);
			let t76 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t75);
			let t77: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t78 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t77);
			x14 = x14.wrapping_add(t76.wrapping_add(t78));
			let t79 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t80: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t81: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t80[0])]);
		{
			let t82 = splat(x2);
			let t83: R<1> = R([vaddq_u32(t82[0], x7[0])]);
			let t84: R<1>;
			let t85 = bits(&t81);
			let t86 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
			let mut t87 = [0u32; 8];
			let mut t88 = t85;
			while t88 != 0 {
				let j = t88.trailing_zeros() as usize;
				t88 &= t88 - 1;
				let t89 = ic5de1b2bef998174(l, lid0, x1, t86[j], x13 as u64);
				t87[j] = t89;
			}
			t84 = core::mem::transmute::<[u32; 8], R<1>>(t87);
			x16 = t84;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t90: R<2>;
				let t91 = bits(&t81);
				let mut t92 = [0u32; 16];
				let mut t93 = t91;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t95 = i421b93e78ad0d1d4(l, lid0, t94);
					let t96: u64 = t95;
					t92[j] = t96 as u32;
					t92[8 + j] = (t96 >> 32) as u32;
				}
				t90 = core::mem::transmute::<[u32; 16], R<2>>(t92);
				let t97: R<1>;
				let t98 = bits(&t81);
				let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t90);
				let mut t101 = [0u32; 8];
				let mut t102 = t98;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ic5de1b2bef998174(l, lid0, x1, t99[j], (t100[8 + j] as u64) << 32 | t100[j] as u64);
					t101[j] = t103;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t101);
				let t104: R<1>;
				let t105 = bits(&t81);
				let t106 = core::mem::transmute::<R<1>, [u32; 8]>(t97);
				let mut t107 = [0u32; 8];
				let mut t108 = t105;
				while t108 != 0 {
					let j = t108.trailing_zeros() as usize;
					t108 &= t108 - 1;
					let t109: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t110 = ic5de1b2bef998174(l, lid0, x1, t106[j], t109);
					t107[j] = t110;
				}
				t104 = core::mem::transmute::<[u32; 8], R<1>>(t107);
				x16 = t104;
				let t111 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t112 = splat(x14);
		res = R([vaddq_u32(x7[0], t112[0])]);
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t113 = iota(x20);
			let t114 = splat(x18);
			let t115: R<1> = R([vcltq_u32(t113[0], t114[0])]);
			if !all(&t115) { break; }
			let t116 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t117 = ne64(t116, splat64((-1i64) as u64));
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t119 = lt64s(splat64(0i64 as u64), t118);
			let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
			let mut t121 = Z1;
			let t122: R<1> = R([vmvnq_u32(t120[0])]);
			{
				let t123 = splat(1u32);
				t121 = R([vbslq_u32(t120[0], t123[0], t121[0])]);
			}
			{
				t121 = R([vbslq_u32(t122[0], t2[0], t121[0])]);
			}
			x19 = R([vaddq_u32(x19[0], t121[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let mut t124 = live;
		loop {
			let t125 = bits(&t124);
			if t125.count_ones() <= 2 {
				let mut t126 = t125;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let mut x19_j: u32 = t127[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t128: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t128 {
							t128 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t129: u32;
						if t128 {
							t129 = 1u32;
						} else {
							t129 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t129);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t130 = words1(x19);
					t130[j] = x19_j as u32;
					x19 = regs1(t130);
				}
				break;
			}
			let t131 = iota(x20);
			let t132 = splat(x18);
			let t133: R<1> = R([vcltq_u32(t131[0], t132[0])]);
			t124 = R([vandq_u32(t124[0], t133[0])]);
			if !any(&t124) { break; }
			let t134 = ix_on(t124, t131);
			let t135 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t134, 16);
			let t136 = ne64(t135, splat64((-1i64) as u64));
			let t137 = ix_on(t124, t131);
			let t138 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t137, 16);
			let t139 = lt64s(splat64(0i64 as u64), t138);
			let t140: R<1> = R([vandq_u32(t136[0], t139[0])]);
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t124[0], t140[0])]);
			let t143: R<1> = R([vbicq_u32(t124[0], t140[0])]);
			{
				let t144 = splat(1u32);
				t141 = R([vbslq_u32(t142[0], t144[0], t141[0])]);
			}
			{
				t141 = R([vbslq_u32(t143[0], t2[0], t141[0])]);
			}
			let t145: R<1> = R([vaddq_u32(x19[0], t141[0])]);
			x19 = R([vbslq_u32(t124[0], t145[0], x19[0])]);
			let t146: R<1> = R([vandq_u32(t124[0], live[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let t147 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t147);
		let t148: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t149: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t148[0])]);
		{
			let t150 = splat(x2);
			let t151: R<1> = R([vaddq_u32(t150[0], x7[0])]);
			let t152: R<1>;
			let t153 = bits(&t149);
			let t154 = core::mem::transmute::<R<1>, [u32; 8]>(t151);
			let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
			let mut t156 = [0u32; 8];
			let mut t157 = t153;
			while t157 != 0 {
				let j = t157.trailing_zeros() as usize;
				t157 &= t157 - 1;
				let t158 = ic5de1b2bef998174(l, lid0, x1, t154[j], (t155[j] as usize).wrapping_mul(1) as u64);
				t156[j] = t158;
			}
			t152 = core::mem::transmute::<[u32; 8], R<1>>(t156);
		}
		let t159 = cat_w(lo(x19), Z1);
		let t160 = ibbee39a3eaa4acd2(l, lid0, splat(u32::MAX), t159);
		x7 = R([vaddq_u32(x7[0], t160[0])]);
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t161 = iota(x22);
			let t162 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t163 = ne64(t162, splat64((-1i64) as u64));
			let t164 = splat(x18);
			let t165: R<1> = R([vcltq_u32(t161[0], t164[0])]);
			let t166: R<1> = R([vandq_u32(t165[0], t163[0])]);
			let t167 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t168 = lt64s(splat64(0i64 as u64), t167);
			x23 = R([vandq_u32(t166[0], t168[0])]);
			let mut t169 = Z1;
			let t170: R<1> = R([vmvnq_u32(x23[0])]);
			if any(&x23) {
				let t171 = ix_on(x23, t161);
				let t172 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t171, 16);
				let t173: R<1>;
				let t174 = bits(&x23);
				if t174.count_ones() <= 2 {
					let t175 = core::mem::transmute::<R<2>, [u32; 16]>(t172);
					let mut t176 = [0u32; 8];
					let mut t177 = t174;
					while t177 != 0 {
						let j = t177.trailing_zeros() as usize;
						t177 &= t177 - 1;
						let t178 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t175[8 + j] as u64) << 32 | t175[j] as u64);
						t176[j] = t178;
					}
					t173 = core::mem::transmute::<[u32; 8], R<1>>(t176);
				} else {
					t173 = ibbee39a3eaa4acd2(l, lid0, x23, t172);
				}
				let t179 = ix_on(x23, t161);
				let t180 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t179, 16);
				let t181: R<1>;
				let t182 = bits(&x23);
				if t182.count_ones() <= 2 {
					let t183 = core::mem::transmute::<R<2>, [u32; 16]>(t180);
					let mut t184 = [0u32; 8];
					let mut t185 = t182;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t183[8 + j] as u64) << 32 | t183[j] as u64);
						t184[j] = t186;
					}
					t181 = core::mem::transmute::<[u32; 8], R<1>>(t184);
				} else {
					t181 = ibbee39a3eaa4acd2(l, lid0, x23, t180);
				}
				let t187: R<1> = R([vaddq_u32(t173[0], t181[0])]);
				t169 = R([vbslq_u32(x23[0], t187[0], t169[0])]);
			}
			{
				t169 = R([vbslq_u32(t170[0], t2[0], t169[0])]);
			}
			let t188 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t169, x3, x4, arg8);
			let t189 = iota(0u32);
			x24_0 = ld_u32((t188.as_ptr() as *const u8) as *const u8, t189, 8);
			x24_4 = ld_u32((t188.as_ptr() as *const u8).wrapping_add(4) as *const u8, t189, 8);
			let t190: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[0])]);
			if any(&t190) {
				let t191 = splat(x2);
				let t192: R<1> = R([vaddq_u32(t191[0], x7[0])]);
				let t193: R<1> = R([vaddq_u32(t192[0], x24_0[0])]);
				let t194 = ix_on(t190, t161);
				let t195 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t194, 16);
				let t196: R<1>;
				let t197 = bits(&t190);
				if t197.count_ones() <= 2 {
					let t198 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
					let t199 = core::mem::transmute::<R<2>, [u32; 16]>(t195);
					let mut t200 = [0u32; 8];
					let mut t201 = t197;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = ic5de1b2bef998174(l, lid0, x1, t198[j], (t199[8 + j] as u64) << 32 | t199[j] as u64);
						t200[j] = t202;
					}
					t196 = core::mem::transmute::<[u32; 8], R<1>>(t200);
				} else {
					t196 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t193, t195);
				}
				let t203 = ix_on(t190, t161);
				let t204 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t203, 16);
				let t205: R<1>;
				let t206 = bits(&t190);
				if t206.count_ones() <= 2 {
					let t207 = core::mem::transmute::<R<1>, [u32; 8]>(t196);
					let t208 = core::mem::transmute::<R<2>, [u32; 16]>(t204);
					let mut t209 = [0u32; 8];
					let mut t210 = t206;
					while t210 != 0 {
						let j = t210.trailing_zeros() as usize;
						t210 &= t210 - 1;
						let t211 = ic5de1b2bef998174(l, lid0, x1, t207[j], (t208[8 + j] as u64) << 32 | t208[j] as u64);
						t209[j] = t211;
					}
					t205 = core::mem::transmute::<[u32; 8], R<1>>(t209);
				} else {
					t205 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t196, t204);
				}
			}
			x7 = R([vaddq_u32(x7[0], x24_4[0])]);
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t212: *const u8;
	if x25 {
		t212 = x0.wrapping_add(2384usize);
	} else {
		t212 = x0.wrapping_add(51536usize);
	}
	x26 = t212;
	let t213: u32;
	if x25 {
		t213 = 4096u32;
	} else {
		t213 = 8192u32;
	}
	x27 = t213;
	x28 = t2;
	x29 = x3;
	loop {
		let t214 = iota(x29);
		let t215 = splat(x27);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		if !all(&t216) { break; }
		let t217 = (x26 as *const u32).add(x29 as usize);
		let t218: R<1> = R([vld1q_u32(t217.add(0))]);
		let t219: R<1> = R([vcneq_u32(t218[0], t2[0])]);
		let mut t220 = Z1;
		let t221: R<1> = R([vmvnq_u32(t219[0])]);
		{
			let t222 = splat(1u32);
			t220 = R([vbslq_u32(t219[0], t222[0], t220[0])]);
		}
		{
			t220 = R([vbslq_u32(t221[0], t2[0], t220[0])]);
		}
		x28 = R([vaddq_u32(x28[0], t220[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let mut t223 = live;
	loop {
		let t224 = bits(&t223);
		if t224.count_ones() <= 2 {
			let mut t225 = t224;
			while t225 != 0 {
				let j = t225.trailing_zeros() as usize;
				t225 &= t225 - 1;
				let t226 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
				let mut x28_j: u32 = t226[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t227: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t227 = 1u32;
					} else {
						t227 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t227);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t228 = words1(x28);
				t228[j] = x28_j as u32;
				x28 = regs1(t228);
			}
			break;
		}
		let t229 = iota(x29);
		let t230 = splat(x27);
		let t231: R<1> = R([vcltq_u32(t229[0], t230[0])]);
		t223 = R([vandq_u32(t223[0], t231[0])]);
		if !any(&t223) { break; }
		let mut t232: R<1>;
		if all(&t223) {
			let t233 = (x26 as *const u32).add(x29 as usize);
			t232 = R([vld1q_u32(t233.add(0))]);
		} else {
			let t234 = ix_on(t223, t229);
			let t235 = x26 as *const u32;
			let mut t236 = Z1;
			let t237 = words1(t234);
			t236 = ldj_u32(|j| t235.add(t237[j] as usize) as *const u8);
			t232 = t236;
		}
		let t238: R<1> = R([vcneq_u32(t232[0], t2[0])]);
		let mut t239 = Z1;
		let t240: R<1> = R([vandq_u32(t223[0], t238[0])]);
		let t241: R<1> = R([vbicq_u32(t223[0], t238[0])]);
		{
			let t242 = splat(1u32);
			t239 = R([vbslq_u32(t240[0], t242[0], t239[0])]);
		}
		{
			t239 = R([vbslq_u32(t241[0], t2[0], t239[0])]);
		}
		let t243: R<1> = R([vaddq_u32(x28[0], t239[0])]);
		x28 = R([vbslq_u32(t223[0], t243[0], x28[0])]);
		let t244: R<1> = R([vandq_u32(t223[0], live[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let t245 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t245);
	let t246: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t247: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t246[0])]);
	{
		let t248 = splat(x2);
		let t249: R<1> = R([vaddq_u32(t248[0], x7[0])]);
		let t250: R<1>;
		let t251 = bits(&t247);
		let t252 = core::mem::transmute::<R<1>, [u32; 8]>(t249);
		let t253 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
		let mut t254 = [0u32; 8];
		let mut t255 = t251;
		while t255 != 0 {
			let j = t255.trailing_zeros() as usize;
			t255 &= t255 - 1;
			let t256 = ic5de1b2bef998174(l, lid0, x1, t252[j], (t253[j] as usize).wrapping_mul(1) as u64);
			t254[j] = t256;
		}
		t250 = core::mem::transmute::<[u32; 8], R<1>>(t254);
		x30 = t250;
		if x25 {
			let t257: R<2>;
			let t258 = bits(&t247);
			let mut t259 = [0u32; 16];
			let mut t260 = t258;
			while t260 != 0 {
				let j = t260.trailing_zeros() as usize;
				t260 &= t260 - 1;
				let t261 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t262: u64 = t261;
				t259[j] = t262 as u32;
				t259[8 + j] = (t262 >> 32) as u32;
			}
			t257 = core::mem::transmute::<[u32; 16], R<2>>(t259);
			let t263: R<1>;
			let t264 = bits(&t247);
			let t265 = core::mem::transmute::<R<1>, [u32; 8]>(x30);
			let t266 = core::mem::transmute::<R<2>, [u32; 16]>(t257);
			let mut t267 = [0u32; 8];
			let mut t268 = t264;
			while t268 != 0 {
				let j = t268.trailing_zeros() as usize;
				t268 &= t268 - 1;
				let t269 = ic5de1b2bef998174(l, lid0, x1, t265[j], (t266[8 + j] as u64) << 32 | t266[j] as u64);
				t267[j] = t269;
			}
			t263 = core::mem::transmute::<[u32; 8], R<1>>(t267);
		}
	}
	let t270 = cat_w(lo(x28), Z1);
	let t271 = ibbee39a3eaa4acd2(l, lid0, splat(u32::MAX), t270);
	let t272: u32;
	if x25 {
		let t273 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t272 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t273);
	} else {
		t272 = 0u32;
	}
	let t274 = splat(t272);
	let t275: R<1> = R([vaddq_u32(t271[0], t274[0])]);
	x7 = R([vaddq_u32(x7[0], t275[0])]);
	res = ia01531419c4b9ef8(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `wave_head_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a44125394da44b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x16 = Z1;
	let mut x18 = Z2;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x16 = i756392b3fc548efc(l, lid0, live, x13, x14, x11, t0, (arg2 as *const u32).read_unaligned(), x15);
		let t11 = ic1ed42fd1b467e8a(l, lid0, live, x16);
		let mut t12 = Z1;
		let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
		let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
		{
			let t15 = splat(1610612737u32);
			t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
		}
		{
			let t16 = Z1;
			t12 = R([vbslq_u32(t14[0], t16[0], t12[0])]);
		}
		let t17 = splat64(x11 as usize as u64);
		let t18 = splat(3u32);
		let t19 = i5eb6b67aede8ef98(l, lid0, live, t17, t0, t18);
		let t20 = words1(t19);
		stj_u32(live, t12, |j| (x11 as *mut u8).add(t20[j] as usize * 1));
		let t21 = splat(4294967294u32);
		let t22: R<1> = R([vceqq_u32(x16[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24: R<2>;
			let t25 = bits(&t23);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t24 = core::mem::transmute::<[u32; 16], R<2>>(t26);
			} else {
				let t30 = i23fa898e87babca6(l, lid0, t23, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31: R<2>;
			let t32 = bits(&t23);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 16];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t31 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				let t37 = i23fa898e87babca6(l, lid0, t23, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t31 = splat64(t37 as usize as u64);
			}
			let t38 = i871c39e838db4d29(l, lid0, t23, arg1, x12, t24, 5u32, x15, 2u32, t31);
			let t39: R<1>;
			let t40 = bits(&t23);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x11, x10.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				let t44 = splat64(x11 as usize as u64);
				let t45 = splat(1u32);
				t39 = i5eb6b67aede8ef98(l, lid0, t23, t44, t0, t45);
			}
			let t46 = ix_on(t23, t39);
			let t47 = ld_u32(x11 as *const u8, t46, 1);
			let t48 = splat(8u32);
			let t49: R<1> = R([vmulq_u32(t48[0], t47[0])]);
			let t50 = splat(2u32);
			let t51: R<1> = R([vaddq_u32(t49[0], t50[0])]);
			let t52 = splat(4u32);
			let t53: R<1> = R([vmulq_u32(t52[0], t51[0])]);
			let t54: R<1> = R([t53[0]]);
			let t55 = splat64(x12.wrapping_add(480usize) as usize as u64) + cat_w(t54, Z1);
			x18 = cat_w(lo(t55), hi(t55));
			let t56 = addrs_w(x18, t23);
			let t57 = i889e002d4b3e62b4(l, lid0, t23, arg0, x13, x14, t38.as_ptr() as *const u8, 0u32, x11, x10);
			let t58: R<1> = R([t57[0]]);
			let t59 = splat(4294967295u32);
			let t60: R<1> = R([vsubq_u32(t59[0], t58[0])]);
			let t61 = i44b6f6fa60418a4c(l, lid0, t23, x18, t60);
		}
		let t62: R<1> = R([vbicq_u32(live[0], t22[0])]);
		{
			let t63 = splat(4294967293u32);
			let t64: R<1> = R([vceqq_u32(x16[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t62[0], t64[0])]);
			{
				ib8e5a06b888390a3(l, lid0, t65, x12, arg5, 1u32);
			}
			let t66: R<1> = R([vbicq_u32(t62[0], t64[0])]);
			{
				let t67 = splat(4294967292u32);
				let t68: R<1> = R([vceqq_u32(x16[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(t66[0], t68[0])]);
				{
					ib8e5a06b888390a3(l, lid0, t69, x12, arg5, 4u32);
				}
			}
		}
	}
}

/// `wn_needs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a8500432579c19(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = x1;
	let t0 = i8dd9a45872524970(l, lid0, splat(u32::MAX), x0);
	if t0 {
		x10 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 44u32);
		x11 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 48u32);
		let t1 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 0u32);
		let mut t2: bool = x1 > t1;
		if !t2 {
			let t3 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 8u32);
			let t4 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 4u32);
			t2 = 2u32.wrapping_mul(t3.wrapping_add(x2)) > t4;
		}
		let mut t5: bool = t2;
		if !t5 {
			let t6 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 20u32);
			let t7 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 16u32);
			t5 = 2u32.wrapping_mul(t6.wrapping_add(x3)) > t7;
		}
		let mut t8: bool = t5;
		if !t8 {
			let t9 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 40u32);
			t8 = x10.wrapping_add(x4) > t9;
		}
		let mut t10: bool = t8;
		if !t10 {
			let t11: u32;
			if ((x11) > (x4)) {
				t11 = x11;
			} else {
				t11 = x4;
			}
			t10 = x10.wrapping_sub(x11) > t11;
		}
		x12 = t10;
		if !(x12) {
			res = 0i32 != 0;
			return res;
		}
		x6 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 12u32);
		x7 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 24u32);
		x8 = x11;
		let t12 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 0u32);
		if ((t12) > (x9)) {
			x9 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 0u32);
		}
	}
	(x5 as *mut u32).write_unaligned(x9);
	let t13 = i3613f6bb128e645b(l, lid0, splat(u32::MAX), 4u32.wrapping_mul(x6.wrapping_add(x2)));
	(x5.wrapping_add(4usize) as *mut u32).write_unaligned(t13);
	let t14 = i3613f6bb128e645b(l, lid0, splat(u32::MAX), 4u32.wrapping_mul(x7.wrapping_add(x3)));
	(x5.wrapping_add(8usize) as *mut u32).write_unaligned(t14);
	let t15: u32;
	if (((2u32).wrapping_mul((x8).wrapping_add(x4))) > (1024u32)) {
		t15 = 2u32.wrapping_mul(x8.wrapping_add(x4));
	} else {
		t15 = 1024u32;
	}
	(x5.wrapping_add(12usize) as *mut u32).write_unaligned(t15);
	res = 1i32 != 0;
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4cea1b766a37e5c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = id29635c653196f5d(l, lid0, live, x0, x1, x2);
	let t0 = i278d7c4ee0d6a800(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `ukl_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

