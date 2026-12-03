//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_sketch`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc3e02585eeebcb(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg29: *const u8, arg29_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z1;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i8e57f017c4174f5f(l, lid0, x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		ic51006b3beebfbb2(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x15 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x1);
	x16 = i5f24ed675e925d7d(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z1;
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<1>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ibf0c11b4d563f5fb(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
				t10 = R([vmvnq_u32(t11[0])]);
			}
			let t16: R<1> = R([vandq_u32(t10[0], t7[0])]);
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	i4a728f636104b0b9(l, lid0, x9, x1, x15, x3, x4, x5, arg29);
	ie7af2062bbd561ef(l, lid0, x9, x0, a0, x1, x16, x3, x4, x5, arg29);
	x17 = i5e50ee44a45543c7(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg29);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t19 = iota(x4);
		let t20 = Z1;
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		{
			let t23 = splat(8u32);
			let t24 = i54fb8c1b97ac96db(l, lid0, t22, arg5, 1u32, x17, t23);
			let t25 = bits(&t22);
			if t25 != 0 {
			    let j = 31 - t25.leading_zeros() as usize;
			    (arg29_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x18 = (arg29_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t26 = i5e50ee44a45543c7(l, lid0, x9, x1, x18, x4, x5, arg29);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t27 = iota(x4);
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31: R<1>;
			let t32 = bits(&t30);
			let mut t33 = [0u32; 8];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t33[j] = t35;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			let t36 = splat(8u32.wrapping_mul(x3));
			let t37: R<1> = R([vaddq_u32(t31[0], t36[0])]);
			let t38 = bits(&t30);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
			let mut t41 = t38;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t39[j], x18, t40[j], 1u32);
			}
		}
	}
}

/// `phase_ranges`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fd2ed423a87bfe5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x4 = t0;
	x5 = iota(x3);
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= (x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x4);
				t8[j] = x4_j as u32;
				x4 = regs1(t8);
				let mut t9 = words1(x5);
				t9[j] = x5_j as u32;
				x5 = regs1(t9);
				let mut t10 = words1(x6);
				t10[j] = x6_j as u32;
				x6 = regs1(t10);
			}
			break;
		}
		let t11 = ix_on(t1, x4);
		let t12 = x2.wrapping_add(12usize) as *const u32;
		let mut t13 = Z1;
		let t14 = words1(t11);
		t13 = ldj_u32(|j| t12.add(t14[j] as usize) as *const u8);
		let t15: R<1> = R([vcgeq_u32(x5[0], t13[0])]);
		t1 = R([vandq_u32(t1[0], t15[0])]);
		if !any(&t1) { break; }
		let t16 = ix_on(t1, x4);
		let t17 = x2.wrapping_add(12usize) as *const u32;
		let mut t18 = Z1;
		let t19 = words1(t16);
		t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
		let t20 = ix_on(t1, x4);
		let t21 = x2.wrapping_add(24usize) as *const u32;
		let mut t22 = Z1;
		let t23 = words1(t20);
		t22 = ldj_u32(|j| t21.add(t23[j] as usize) as *const u8);
		let t24: R<1> = R([vmulq_u32(t18[0], t22[0])]);
		let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		x6 = R([vbslq_u32(t1[0], t25[0], x6[0])]);
		let t26 = ix_on(t1, x4);
		let t27 = x2.wrapping_add(12usize) as *const u32;
		let mut t28 = Z1;
		let t29 = words1(t26);
		t28 = ldj_u32(|j| t27.add(t29[j] as usize) as *const u8);
		let t30: R<1> = R([vsubq_u32(x5[0], t28[0])]);
		x5 = R([vbslq_u32(t1[0], t30[0], x5[0])]);
		let t31 = x4;
		x4 = R([vsubq_u32(x4[0], t1[0])]);
	}
	let t32 = ix_on(live, x4);
	let t33 = x2.wrapping_add(24usize) as *const u32;
	let mut t34 = Z1;
	let t35 = words1(t32);
	t34 = ldj_u32(|j| t33.add(t35[j] as usize) as *const u8);
	let t36: R<1> = R([vmulq_u32(x5[0], t34[0])]);
	x6 = R([vaddq_u32(x6[0], t36[0])]);
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t37 = live;
	loop {
		let t38 = bits(&t37);
		if t38.count_ones() <= 2 {
			let mut t39 = t38;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t40[j];
				let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t41[j];
				let t42 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut x7_j: i64 = ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64;
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let mut x8_j: i64 = ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
				let mut x10_j: i64 = ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64;
				let t45 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut x11_j: i64 = ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64;
				loop {
					if !(x9_j < (x2.wrapping_add(24usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
					x10_j = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t46: i64;
					if ((x10_j) < (x7_j)) {
						t46 = x10_j;
					} else {
						t46 = x7_j;
					}
					x7_j = t46;
					let t47: i64;
					if ((x11_j) > (x8_j)) {
						t47 = x11_j;
					} else {
						t47 = x8_j;
					}
					x8_j = t47;
					let t48 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t49 = words2(x7);
				t49[j] = x7_j as u32;
				t49[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs2(t49);
				let mut t50 = words2(x8);
				t50[j] = x8_j as u32;
				t50[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs2(t50);
				let mut t51 = words2(x10);
				t51[j] = x10_j as u32;
				t51[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs2(t51);
				let mut t52 = words2(x11);
				t52[j] = x11_j as u32;
				t52[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs2(t52);
			}
			break;
		}
		let t53 = ix_on(t37, x4);
		let t54 = x2.wrapping_add(24usize) as *const u32;
		let mut t55 = Z1;
		let t56 = words1(t53);
		t55 = ldj_u32(|j| t54.add(t56[j] as usize) as *const u8);
		let t57 = splat(x9);
		let t58: R<1> = R([vcltq_u32(t57[0], t55[0])]);
		t37 = R([vandq_u32(t37[0], t58[0])]);
		if !any(&t37) { break; }
		let t59 = splat(x9);
		let t60: R<1> = R([vaddq_u32(x6[0], t59[0])]);
		let t61 = splat(16u32);
		let t62: R<1> = R([vmulq_u32(t61[0], t60[0])]);
		let t63 = splat(a1);
		let t64: R<1> = R([vaddq_u32(t63[0], t62[0])]);
		let t65 = ix_on(t37, t64);
		x10 = ld_u64(a0 as *const u8, t65, 1);
		let t66 = splat(x9);
		let t67: R<1> = R([vaddq_u32(x6[0], t66[0])]);
		let t68: R<1> = R([vmulq_u32(t61[0], t67[0])]);
		let t69: R<1> = R([vaddq_u32(t63[0], t68[0])]);
		let t70 = splat(8u32);
		let t71: R<1> = R([vaddq_u32(t69[0], t70[0])]);
		let t72 = ix_on(t37, t71);
		x11 = ld_u64(a0 as *const u8, t72, 1);
		let t73 = lt64s(x10, x7);
		let mut t74 = Z2;
		let t75: R<1> = R([vandq_u32(t37[0], t73[0])]);
		let t76: R<1> = R([vbicq_u32(t37[0], t73[0])]);
		{
			t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], x10[r], t74[r])));
		}
		{
			t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], x7[r], t74[r])));
		}
		x7 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t74[r], x7[r])));
		let t77 = lt64s(x8, x11);
		let mut t78 = Z2;
		let t79: R<1> = R([vandq_u32(t37[0], t77[0])]);
		let t80: R<1> = R([vbicq_u32(t37[0], t77[0])]);
		{
			t78 = R(core::array::from_fn(|r| vbslq_u32(t79[0], x11[r], t78[r])));
		}
		{
			t78 = R(core::array::from_fn(|r| vbslq_u32(t80[0], x8[r], t78[r])));
		}
		x8 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t78[r], x8[r])));
		let t81: R<1> = R([vandq_u32(t37[0], live[0])]);
		let t82 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t83 = ix_on(live, x4);
	let t84 = x2 as *const u32;
	let mut t85 = Z1;
	let t86 = words1(t83);
	t85 = ldj_u32(|j| t84.add(t86[j] as usize) as *const u8);
	let t87 = splat(120u32);
	let t88: R<1> = R([vaddq_u32(t85[0], t87[0])]);
	let t89 = splat64(x0 as usize as u64);
	x12 = i9b1c3f4b861184ea(l, lid0, live, t89, t88, 8u32);
	let t90 = splat(16u32);
	let t91: R<1> = R([vmulq_u32(t90[0], x5[0])]);
	let t92: R<1> = R([vaddq_u32(x12[0], t91[0])]);
	let t93 = words1(t92);
	stj_u64(live, x7, |j| (x0 as *mut u8).add(t93[j] as usize * 1));
	let t94: R<1> = R([vmulq_u32(t90[0], x5[0])]);
	let t95: R<1> = R([vaddq_u32(x12[0], t94[0])]);
	let t96 = splat(8u32);
	let t97: R<1> = R([vaddq_u32(t95[0], t96[0])]);
	let t98 = words1(t97);
	stj_u64(live, x8, |j| (x0 as *mut u8).add(t98[j] as usize * 1));
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fdad80c997058cd(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ica645cd4132c08db(l, lid0, live, &mut (*x0), x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = ic9deee825a866634(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6: R<1> = R([vcltq_u32(t4[0], t5[0])]);
		t3 = R([vbslq_u32(t2[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802454d4e888592b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `order_rank_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i809fd9b5b5425d59(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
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
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i8356c93e4887a387(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i8356c93e4887a387(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `order_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80cb2fd2e22724b3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x33 = [0u8; 128];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i862f2b8e72c398b1(l, lid0, live, t0.as_ptr(), arg1, arg2);
		if any(&live) { core::ptr::copy(t12.as_ptr(), (x33.as_mut_ptr() as *const u8) as *mut u8, 128); }
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i09bfa32b7b3a4511(l, lid0, live, x34);
		let t14: u64 = ((x33.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x33.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned())).wrapping_add(t13) as u64;
		let t15 = ia847df80af381a4b(l, lid0, live, arg5, 1u32, t14);
		if !(t15) {
			return;
		}
		i82f4f665ae52fb72(l, lid0, live, x34);
		let t16 = i862f2b8e72c398b1(l, lid0, live, t0.as_ptr(), arg1, arg2);
		if any(&live) { core::ptr::copy(t16.as_ptr(), (x33.as_mut_ptr() as *const u8) as *mut u8, 128); }
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned());
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		x35 = 0u32;
		loop {
			if !(x35 < 4u32) { break; }
			(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x35) as u64) as usize) as *mut u16).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(64usize).wrapping_add((x35 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t17 = x35;
			x35 = x35.wrapping_add(1u32);
		}
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned());
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		i15b47feaab53df79(l, lid0, live, x34, ((x33.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
	}
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d297bd6c8e7a1c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: &mut [R<1>; 4]) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t1: R<1> = R([(*x2)[t0][0]]);
		let t2 = shl64(cat_w(t1, Z1), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7: R<1> = R([veorq_u32(x0[0], t5[0])]);
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = R([t11[0]]);
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ebbc824f838156(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810d938260f55650(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `cache_is_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811c2976aac694ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = iedeb92724043aa38(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814a10425bec4c3e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

/// `own_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i816857345af47b5a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z1; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5: R<1> = R([vceqq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 64);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, live);
		let t12 = Z1;
		let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t15, 64);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t17, 64);
				let t19: R<1> = R([vcltq_u32(x3[0], t18[0])]);
				t16 = R([vandq_u32(t16[0], t19[0])]);
				if !any(&t16) { break; }
				let t20 = i3435b2954392cf11(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21: R<1> = R([vandq_u32(t16[0], t20[0])]);
				{
					res = R([vbslq_u32(t21[0], x3[0], res[0])]);
					live = R([vbicq_u32(live[0], t21[0])]);
				}
				let t22: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t23 = splat(1u32);
				let t24: R<1> = R([vaddq_u32(x3[0], t23[0])]);
				let t25 = x3;
				x3 = t24;
				t16 = R([vandq_u32(t16[0], live[0])]);
			}
			let t26: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = R([vbslq_u32(t26[0], t27[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 64);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 64);
			let t32: R<1>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, 112u32, 8u32);
					t35[j] = t37;
				}
				t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				let t38 = splat(112u32);
				t32 = i9b1c3f4b861184ea(l, lid0, live, t31, t38, 8u32);
			}
			let t39: R<1> = R([t32[0]]);
			x4 = t29 + cat_w(t39, Z1);
			let t40 = addrs_w(x4, live);
			let t41 = x4 + splat64(0u64);
			let t42: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t43 = x4 + splat64(4u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(4u64 as u64 as usize));
			let t45 = ldj_u32(|j| (t44[j] as *const u8) as *const u8);
			let t46: R<1> = R([vcneq_u32(t45[0], t12[0])]);
			let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
			if any(&t47) {
				let t48 = x4 + splat64(8u64);
				let t49: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t49[j] as *const u8) as *const u8);
				x7 = i3e1e20e0f8c6a35d(l, lid0, t47, x0b, x0i, x2, x6);
				let t50 = ix_on(t47, t0);
				x8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t50, 64);
				let t51 = ix_on(t47, t0);
				x9 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t51, 64);
				let mut t52 = t47;
				loop {
					let t53: R<1> = R([vcltq_u32(x8[0], x9[0])]);
					t52 = R([vandq_u32(t52[0], t53[0])]);
					if !any(&t52) { break; }
					let t54: R<1> = R([vaddq_u32(x8[0], x9[0])]);
					x10 = R([vshlq_u32(t54[0], vdupq_n_s32(-1))]);
					let t55 = i709c37d14276f459(l, lid0, t52, x1b, x1i, x10, x6);
					let t56 = lt64s(t55, x7);
					let t57: R<1> = R([vandq_u32(t52[0], t56[0])]);
					{
						let t58 = splat(1u32);
						let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
						x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
					}
					let t60: R<1> = R([vbicq_u32(t52[0], t56[0])]);
					{
						x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
					}
				}
				let mut t61 = t47;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t62, 64);
					let t64: R<1> = R([vcltq_u32(x8[0], t63[0])]);
					let t65: R<1> = R([vandq_u32(t61[0], t64[0])]);
					let mut t66: R<1> = t64;
					if any(&t65) {
						let t67 = i709c37d14276f459(l, lid0, t65, x1b, x1i, x8, x6);
						let t68 = eq64(t67, x7);
						t66 = R([vbslq_u32(t65[0], t68[0], t66[0])]);
					}
					t61 = R([vandq_u32(t61[0], t66[0])]);
					if !any(&t61) { break; }
					let t69 = i3435b2954392cf11(l, lid0, t61, x0b, x0i, x1b, x1i, x8, x2);
					let t70: R<1> = R([vandq_u32(t61[0], t69[0])]);
					{
						res = R([vbslq_u32(t70[0], x8[0], res[0])]);
						live = R([vbicq_u32(live[0], t70[0])]);
					}
					let t71: R<1> = R([vandq_u32(t61[0], live[0])]);
					let t72 = splat(1u32);
					let t73: R<1> = R([vaddq_u32(x8[0], t72[0])]);
					let t74 = x8;
					x8 = t73;
					t61 = R([vandq_u32(t61[0], live[0])]);
				}
				let t75: R<1> = R([vandq_u32(t47[0], live[0])]);
				if any(&t75) {
					let t76 = splat(4294967295u32);
					res = R([vbslq_u32(t75[0], t76[0], res[0])]);
					live = R([vbicq_u32(live[0], t75[0])]);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t77 = live;
				loop {
					let t78 = splat(x12);
					let t79: R<1> = R([vcltq_u32(t78[0], x5[0])]);
					t77 = R([vandq_u32(t77[0], t79[0])]);
					if !any(&t77) { break; }
					let t80 = ix_on(t77, t0);
					let t81 = ld_u64(x1b as *const u8, t80, 64);
					let t82 = x4 + splat64(8u64);
					let t83: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
					let t84 = t82 + splat64(2u32.wrapping_mul(x12) as u64);
					let t85: [usize; 8] = core::array::from_fn(|j| t83[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t86 = ldj_u16(|j| (t85[j] as *const u8) as *const u8);
					let t87 = i3e1e20e0f8c6a35d(l, lid0, t77, x0b, x0i, x2, t86);
					let t88: R<2>;
					let t89 = bits(&t77);
					if t89.count_ones() <= 2 {
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t81);
						let t91 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t92 = core::mem::transmute::<R<2>, [u32; 16]>(t87);
						let mut t93 = [0u32; 16];
						let mut t94 = t89;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = idca0ce2b1f0451bc(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, 0u32, (t91[8 + j] as u64) << 32 | t91[j] as u64, (t92[8 + j] as u64) << 32 | t92[j] as u64);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[8 + j] = (t96 >> 32) as u32;
						}
						t88 = core::mem::transmute::<[u32; 16], R<2>>(t93);
					} else {
						t88 = i39655ea548907860(l, lid0, t77, t81, 0u32, x11, t87);
					}
					x11 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t88[r], x11[r])));
					let t97: R<1> = R([vandq_u32(t77[0], live[0])]);
					let t98 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t99 = ix_on(live, t0);
				let t100 = ld_u64(x1b as *const u8, t99, 64);
				let t101: R<2>;
				let t102 = bits(&live);
				if t102.count_ones() <= 2 {
					let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
					let t104 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let mut t105 = [0u32; 16];
					let mut t106 = t102;
					while t106 != 0 {
						let j = t106.trailing_zeros() as usize;
						t106 &= t106 - 1;
						let t107 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, 0u32, 0u32, (t104[8 + j] as u64) << 32 | t104[j] as u64);
						let t108: u64 = t107;
						t105[j] = t108 as u32;
						t105[8 + j] = (t108 >> 32) as u32;
					}
					t101 = core::mem::transmute::<[u32; 16], R<2>>(t105);
				} else {
					t101 = i28ef393274f5b594(l, lid0, live, t100, 0u32, t12, x11);
				}
				x13 = t101;
				x14 = 0u32;
				let mut t109 = live;
				loop {
					let t110: R<1> = R([x13[0]]);
					let t111 = splat(x14);
					let t112: R<1> = R([vcltq_u32(t111[0], t110[0])]);
					t109 = R([vandq_u32(t109[0], t112[0])]);
					if !any(&t109) { break; }
					let t113 = ix_on(t109, t0);
					let t114 = ld_u64(x1b as *const u8, t113, 64);
					let t115 = shr64(x13, 32u64 as u32);
					let t116: R<1> = R([t115[0]]);
					let t117 = splat(x14);
					let t118: R<1> = R([vaddq_u32(t116[0], t117[0])]);
					let t119: R<1>;
					let t120 = bits(&t109);
					if t120.count_ones() <= 2 {
						let t121 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t118);
						let mut t123 = [0u32; 8];
						let mut t124 = t120;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, 0u32, 0u32, t122[j]);
							t123[j] = t125;
						}
						t119 = core::mem::transmute::<[u32; 8], R<1>>(t123);
					} else {
						t119 = ibaa008ab1e0cd56f(l, lid0, t109, t114, 0u32, t12, t118);
					}
					x15 = t119;
					let t126 = i3435b2954392cf11(l, lid0, t109, x0b, x0i, x1b, x1i, x15, x2);
					let t127: R<1> = R([vandq_u32(t109[0], t126[0])]);
					{
						res = R([vbslq_u32(t127[0], x15[0], res[0])]);
						live = R([vbicq_u32(live[0], t127[0])]);
					}
					let t128: R<1> = R([vandq_u32(t109[0], live[0])]);
					let t129 = x14;
					x14 = x14.wrapping_add(1u32);
					t109 = R([vandq_u32(t109[0], live[0])]);
				}
				if any(&live) {
					let t130 = splat(4294967295u32);
					res = R([vbslq_u32(live[0], t130[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `kctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8193aa3baa35a18f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = a0;
	x1_8 = a1;
	x1_12 = a2;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `sk_labels_begin`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81cd153d6211179d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `ukl_sg_sum`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82364be371bf28a3(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ifdfcf46e126f7f02(l, lid0, live, x0);
	return res;
}

/// `clif_f17_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82a6b01227cd8da8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i45610019b75a131f(l, lid0, live, x0, x1, x2, x3);
	res = i1b13eaf0f2dbf263(l, lid0, live, x0, x1, x2, x3, t0);
	return res;
}

/// `clif_f17_length`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82c1ad7c78d343c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = i766c683189b45e5c(l, lid0, live, x0, x1, x2, x3);
	res = ib61d20ad46213fc8(l, lid0, live, x0, x1, x2, x4.wrapping_shr(32u64 as u32) as u32, x4 as u32, 2u32, 3u32, x3);
	return res;
}

/// `ukl_tg_exclusive_max`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82cfedaa1ab632b4(l: &Launch, lid0: u32, x0: R<1>, x1: u32, x2: u32, arg29: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), x7, x8);
		let t0: R<1> = R([vcgtq_u32(x9[0], x7[0])]);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t3[0], t0[0])]);
		{
			x7 = R([vbslq_u32(t4[0], x9[0], x7[0])]);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z1;
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			x10 = R([vbslq_u32(t8[0], t6[0], x10[0])]);
		}
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(7u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg29.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x7)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (arg29.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17: R<1> = R([vcgtq_u32(t16[0], x10[0])]);
	let mut t18 = Z1;
	let t19: R<1> = R([vmvnq_u32(t17[0])]);
	{
		let t20 = splat(x11);
		t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
	}
	{
		t18 = R([vbslq_u32(t19[0], x10[0], t18[0])]);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 8];
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x15_0);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `cache_reindex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82f4f665ae52fb72(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i12904d9fceec0513(l, lid0, live, x0);
	if !(t0) {
		return;
	}
	let t1 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t1);
	x2 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	let t2: u32;
	if ((x1) > (16u32)) {
		t2 = x1;
	} else {
		t2 = 16u32;
	}
	x1 = t2;
	(x0.wrapping_add((x2 as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32);
	x3 = 0u32;
	loop {
		if !(x3 < 4u32) { break; }
		(x0.wrapping_add((x2 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x3) as u64) as usize) as *mut u16).write_unaligned(0u16);
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add((x2.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		(x0.wrapping_add((x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(352usize) as *mut u64).write_unaligned(x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64);
	(x0.wrapping_add(360usize) as *mut u64).write_unaligned(x2 as u64);
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
	x5 = 384u32;
	loop {
		if !(x5 < x2) { break; }
		let mut t5: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() <= 4u32;
		if t5 {
			t5 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		if t5 {
			id6889acb74cad66e(l, lid0, live, x0, x5);
		}
		x5 = icfbf9a2ce19e136f(l, lid0, live, x0, x5);
	}
}

/// `runs_sign`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i831f1dd950df02ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i832571e07e236597(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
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
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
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
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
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
						let t91 = i17d75b1609337e35(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `order_rank_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8356c93e4887a387(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92: u32 = 0;
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i862f2b8e72c398b1(l, lid0, live, x0, x1, x2);
	x6_92 = (t0.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = x6_92;
	}
	res = t1;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83da525bde00701d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 8] {
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z1; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24] = [Z2; 5];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	x2 = iddf9ca741f902454(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = i802454d4e888592b(l, lid0, live, x3_0);
	x3_36 = i4ea0ba58beddf592(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
	let t18 = Z1;
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = R([vbslq_u32(t21[0], t25[0], t20[0])]);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = R([vbslq_u32(t22[0], t26[0], t20[0])]);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let mut t36 = [[0u8; 64]; 8];
	let t37 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
	let t38 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
	let t39 = core::mem::transmute::<R<2>, [u32; 16]>(x3_16);
	let t40 = core::mem::transmute::<R<2>, [u32; 16]>(x3_24);
	let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x3_32);
	let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x3_36);
	let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x3_40);
	let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x3_44);
	let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x3_48);
	for j in 0..8 { (t36[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t36[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t41[j]); (t36[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t42[j]); (t36[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t43[j]); (t36[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t44[j]); (t36[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t45[j]); (t36[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t36[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56); }
	for j in 0..8 { { res[j] = (((t36.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `ord_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i862f2b8e72c398b1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> [u8; 128] {
	let mut x5 = [0u8; 128];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 128] = [0u8; 128];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	x4 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t0 = i923e9125912f276d(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 64); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x3_8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t1: u32;
		if ((x6) < (x3_8)) {
			t1 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t1 = 0u32;
		}
		((x5.as_mut_ptr() as *const u8).wrapping_add(64usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	((x5.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x3_12);
	let t3 = i62312bc9f1c3a77f(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut bool).write_unaligned(t3 != 4294967295u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub(((x5.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const u32).read_unaligned()));
	((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	((x5.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(384u32.wrapping_add((x4.wrapping_add(352usize) as *const u64).read_unaligned() as u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(32u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)));
	((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned())));
	((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned().wrapping_add(16u32));
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 128]).read_unaligned();
	return res;
}

/// `consolidate_stats_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8653d506a93cfbcb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = if564251c6af5ebfb(l, lid0, live, t0.as_ptr());
		let t6 = i3d894787257a3a37(l, lid0, live, x8, t5);
		t4 = i98854e79d964f87d(l, lid0, live, t6.as_ptr());
	}
	res = t4;
	return res;
}

/// `intern_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865f47c4c01fb40a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: *const u8 = core::ptr::null();
	let mut x49: *const u8 = core::ptr::null();
	let mut x50: u32 = 0;
	let mut x51: u64 = 0;
	let mut x58: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x42, mut x43, mut x52, mut x55, mut x56, mut x57, mut x59, mut x60, mut x63, mut x64, mut x65, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x75, mut x76, mut x53_0, mut x61_0, mut x62_0, mut x53_4, mut x53_8, mut x53_12, mut x53_16, mut x53_20, mut x53_24, mut x53_25, mut x53_26, mut x53_28] = [Z1; 31];
	let mut x54 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i25c40bb3719e985a(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t17);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i45693f05a5128d5e(l, lid0, (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	let t19 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x40.wrapping_sub(1u32));
	let t20 = i23d5485692146a8e(l, lid0, splat(u32::MAX), t19.as_ptr());
	let t21 = i8b9f583bcaa74dcc(l, lid0, splat(u32::MAX), t18.as_ptr(), t19.as_ptr(), t20);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
	let mut t24 = Z1;
	let t25: R<1> = R([vmvnq_u32(t23[0])]);
	{
		let t26 = splat(x40);
		t24 = R([vbslq_u32(t23[0], t26[0], t24[0])]);
	}
	{
		let t27 = Z1;
		t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
	}
	x42 = t24;
	let t28 = splat(2u32);
	let t29: R<1> = R([vaddq_u32(x42[0], t28[0])]);
	let t30 = ibcbfef696fbc0c02(l, lid0, splat(u32::MAX), x39);
	let t31 = splat(2u32.wrapping_mul(t30));
	x43 = R([vaddq_u32(t29[0], t31[0])]);
	x44 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 0u32);
	x45 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 16u32);
	x46 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 24u32);
	let t32 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 48u32);
	x47 = t32.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x48 = arg29_x28.wrapping_add((2u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x49 = arg29_x28.wrapping_add((3u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x50 = 0u32;
	let mut t33 = live;
	loop {
		let t34 = splat(x50);
		let t35: R<1> = R([vcltq_u32(t34[0], x43[0])]);
		t33 = R([vandq_u32(t33[0], t35[0])]);
		if !any(&t33) { break; }
		x51 = i166a1cc1abc37300(l, lid0, t33, t16.as_ptr(), x39, x42, x43, x50, x49, x30, x31, arg29);
		x50 = x51.wrapping_shr(32u64 as u32) as u32;
		let t36 = iota(x30);
		let t37 = splat(x51 as u32);
		let t38: R<1> = R([vcltq_u32(t36[0], t37[0])]);
		let mut t39 = Z1;
		let t40: R<1> = R([vandq_u32(t33[0], t38[0])]);
		let t41: R<1> = R([vbicq_u32(t33[0], t38[0])]);
		if any(&t40) {
			let mut t42: R<1>;
			if all(&t40) {
				let t43 = (x49 as *const u32).add(x30 as usize);
				t42 = R([vld1q_u32(t43.add(0))]);
			} else {
				let t44 = ix_on(t40, t36);
				let t45 = x49 as *const u32;
				let mut t46 = Z1;
				let t47 = words1(t44);
				t46 = ldj_u32(|j| t45.add(t47[j] as usize) as *const u8);
				t42 = t46;
			}
			t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
		}
		{
			t39 = R([vbslq_u32(t41[0], t22[0], t39[0])]);
		}
		x52 = t39;
		x53_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x53_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x53_28 = t22;
		let t48: R<1> = R([vcneq_u32(x52[0], t22[0])]);
		let t49: R<1> = R([vandq_u32(t33[0], t48[0])]);
		if any(&t49) {
			let t50 = i09a326857403bec3(l, lid0, t49, t16.as_ptr(), x39, x42, x52);
			let t51 = iota(0u32);
			let t52 = ix_on(t49, t51);
			let t53 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t52, 32);
			x53_0 = R([vbslq_u32(t49[0], t53[0], x53_0[0])]);
			let t54 = ix_on(t49, t51);
			let t55 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 32);
			x53_4 = R([vbslq_u32(t49[0], t55[0], x53_4[0])]);
			let t56 = ix_on(t49, t51);
			let t57 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(8) as *const u8, t56, 32);
			x53_8 = R([vbslq_u32(t49[0], t57[0], x53_8[0])]);
			let t58 = ix_on(t49, t51);
			let t59 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(12) as *const u8, t58, 32);
			x53_12 = R([vbslq_u32(t49[0], t59[0], x53_12[0])]);
			let t60 = ix_on(t49, t51);
			let t61 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(16) as *const u8, t60, 32);
			x53_16 = R([vbslq_u32(t49[0], t61[0], x53_16[0])]);
			let t62 = ix_on(t49, t51);
			let t63 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(20) as *const u8, t62, 32);
			x53_20 = R([vbslq_u32(t49[0], t63[0], x53_20[0])]);
			let t64 = ix_on(t49, t51);
			let t65 = ld_u8((t50.as_ptr() as *const u8).wrapping_add(24) as *const u8, t64, 32);
			let t66: R<1> = R([vtstq_u32(t65[0], t65[0])]);
			x53_24 = R([vbslq_u32(t49[0], t66[0], x53_24[0])]);
			let t67 = ix_on(t49, t51);
			let t68 = ld_u8((t50.as_ptr() as *const u8).wrapping_add(25) as *const u8, t67, 32);
			let t69: R<1> = R([vtstq_u32(t68[0], t68[0])]);
			x53_25 = R([vbslq_u32(t49[0], t69[0], x53_25[0])]);
			let t70 = ix_on(t49, t51);
			let t71 = ld_u16((t50.as_ptr() as *const u8).wrapping_add(26) as *const u8, t70, 32);
			x53_26 = R([vbslq_u32(t49[0], t71[0], x53_26[0])]);
			let t72 = ix_on(t49, t51);
			let t73 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(28) as *const u8, t72, 32);
			x53_28 = R([vbslq_u32(t49[0], t73[0], x53_28[0])]);
		}
		let mut t74 = Z2;
		let t75: R<1> = R([vandq_u32(t33[0], x53_24[0])]);
		let t76: R<1> = R([vbicq_u32(t33[0], x53_24[0])]);
		if any(&t75) {
			let mut t77 = [[0u8; 32]; 8];
			let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
			let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
			let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
			let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
			let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
			let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
			let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
			for j in 0..8 { (t77[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t78[j]); (t77[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t79[j]); (t77[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t80[j]); (t77[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t81[j]); (t77[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t82[j]); (t77[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t83[j]); (t77[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t84[j] != 0); (t77[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t85[j] != 0); (t77[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t86[j] as u16); (t77[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t87[j]); }
			let t88: R<2>;
			let t89 = bits(&t75);
			if t89.count_ones() <= 2 {
				let mut t90 = [0u32; 16];
				let mut t91 = t89;
				while t91 != 0 {
					let j = t91.trailing_zeros() as usize;
					t91 &= t91 - 1;
					let t92: *const u8 = ((t77.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t93 = i23d5485692146a8e(l, lid0, splat(u32::MAX), t92);
					t90[j] = vgetq_lane_u32::<0>(t93[0]);
					t90[8 + j] = vgetq_lane_u32::<0>(t93[1]);
				}
				t88 = core::mem::transmute::<[u32; 16], R<2>>(t90);
			} else {
				t88 = i6fdf706fa0ed334d(l, lid0, t75, t77.as_ptr() as *const u8, 0u32);
			}
			t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t88[r], t74[r])));
		}
		{
			let t94 = splat64(0u64);
			t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], t94[r], t74[r])));
		}
		x54 = t74;
		let mut t95 = Z1;
		let t96: R<1> = R([vandq_u32(t33[0], x53_24[0])]);
		let t97: R<1> = R([vbicq_u32(t33[0], x53_24[0])]);
		if any(&t96) {
			let mut t98 = [[0u8; 32]; 8];
			let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
			let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
			let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
			let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
			let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
			let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
			let t105 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
			let t106 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
			let t107 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
			let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
			for j in 0..8 { (t98[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t99[j]); (t98[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t100[j]); (t98[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t101[j]); (t98[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t102[j]); (t98[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t103[j]); (t98[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t104[j]); (t98[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t105[j] != 0); (t98[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t106[j] != 0); (t98[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t107[j] as u16); (t98[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t108[j]); }
			let t109: R<1>;
			let t110 = bits(&t96);
			if t110.count_ones() <= 2 {
				let t111 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
				let mut t112 = [0u32; 8];
				let mut t113 = t110;
				while t113 != 0 {
					let j = t113.trailing_zeros() as usize;
					t113 &= t113 - 1;
					let t114: *const u8 = ((t98.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t115 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t18.as_ptr(), t114, (t111[8 + j] as u64) << 32 | t111[j] as u64);
					t112[j] = vgetq_lane_u32::<0>(t115[0]);
				}
				t109 = core::mem::transmute::<[u32; 8], R<1>>(t112);
			} else {
				t109 = ib1927813117edc68(l, lid0, t96, t18.as_ptr(), t98.as_ptr() as *const u8, 0u32, x54);
			}
			t95 = R([vbslq_u32(t96[0], t109[0], t95[0])]);
		}
		{
			t95 = R([vbslq_u32(t97[0], t22[0], t95[0])]);
		}
		x55 = t95;
		let t116: R<1> = R([vandq_u32(x53_24[0], x53_25[0])]);
		let t117: R<1> = R([vceqq_u32(x55[0], t22[0])]);
		x56 = R([vandq_u32(t116[0], t117[0])]);
		let mut t118 = Z1;
		let t119: R<1> = R([vandq_u32(t33[0], x56[0])]);
		let t120: R<1> = R([vbicq_u32(t33[0], x56[0])]);
		{
			t118 = R([vbslq_u32(t119[0], x52[0], t118[0])]);
		}
		{
			t118 = R([vbslq_u32(t120[0], t22[0], t118[0])]);
		}
		if ((x30.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t121 = (arg29_x28 as *mut u32).add(x30.wrapping_mul(2u32) as usize);
			let t122 = 2u32 as usize;
			stj_u32(t33, t118, |j| t121.add(j * t122) as *mut u8);
		} else {
			let t123: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t124 = words1(t123);
			stj_u32(t33, t118, |j| (arg29_x28 as *mut u32).add(t124[j] as usize) as *mut u8);
		}
		let t125: R<1> = R([x54[0]]);
		if ((x30.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t126 = (arg29_x28 as *mut u32).add(x30.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t127 = 2u32 as usize;
			stj_u32(t33, t125, |j| t126.add(j * t127) as *mut u8);
		} else {
			let t128: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t129 = words1(t128);
			stj_u32(t33, t125, |j| (arg29_x28 as *mut u32).add(t129[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t33);
		x57 = t22;
		x58 = 0u32;
		let mut t130 = t33;
		loop {
			let t131 = splat(x58);
			let t132: R<1> = R([vcgtq_u32(t36[0], t131[0])]);
			let t133: R<1> = R([vandq_u32(x56[0], t132[0])]);
			let t134: R<1> = R([vceqq_u32(x57[0], t22[0])]);
			let t135: R<1> = R([vandq_u32(t133[0], t134[0])]);
			t130 = R([vandq_u32(t130[0], t135[0])]);
			if !any(&t130) { break; }
			let mut t136 = splat(if (arg29_x28.wrapping_add((2u32.wrapping_mul(x58) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg29_x28.wrapping_add(((((2u32).wrapping_mul(x58)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t137: R<1> = R([x54[0]]);
				let t138 = splat((arg29_x28.wrapping_add((2u32.wrapping_mul(x58).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t136 = R([vceqq_u32(t138[0], t137[0])]);
			}
			let t139: R<1> = R([vandq_u32(t130[0], t136[0])]);
			let mut t140: R<1> = t136;
			if any(&t139) {
				let t141: u32 = (arg29_x28.wrapping_add((2u32.wrapping_mul(x58) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t142 = splat(t141);
				let t143 = i09a326857403bec3(l, lid0, t139, t16.as_ptr(), x39, x42, t142);
				let mut t144 = [[0u8; 32]; 8];
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
				let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
				let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
				let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
				let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
				let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
				let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
				let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
				let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
				for j in 0..8 { (t144[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t145[j]); (t144[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t146[j]); (t144[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t147[j]); (t144[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t148[j]); (t144[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t149[j]); (t144[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t150[j]); (t144[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t151[j] != 0); (t144[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t152[j] != 0); (t144[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t153[j] as u16); (t144[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t154[j]); }
				let t155: R<1>;
				let t156 = bits(&t139);
				if t156.count_ones() <= 2 {
					let mut t157 = [0u32; 8];
					let mut t158 = t156;
					while t158 != 0 {
						let j = t158.trailing_zeros() as usize;
						t158 &= t158 - 1;
						let t159: *const u8 = ((t143.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t160: *const u8 = ((t144.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t161 = id83049e4b6fbd206(l, lid0, splat(u32::MAX), t159, t160);
						t157[j] = if t161 { u32::MAX } else { 0 };
					}
					t155 = core::mem::transmute::<[u32; 8], R<1>>(t157);
				} else {
					t155 = if17d4af2348a5d8c(l, lid0, t139, t143.as_ptr() as *const u8, 0u32, t144.as_ptr() as *const u8, 0u32);
				}
				t140 = R([vbslq_u32(t139[0], t155[0], t140[0])]);
			}
			let t162: R<1> = R([vandq_u32(t130[0], t140[0])]);
			{
				let t163 = splat(x58);
				x57 = R([vbslq_u32(t162[0], t163[0], x57[0])]);
			}
			let t164: R<1> = R([vandq_u32(t130[0], live[0])]);
			let t165 = x58;
			x58 = x58.wrapping_add(1u32);
		}
		let t166: R<1> = R([vceqq_u32(x57[0], t22[0])]);
		x59 = R([vandq_u32(x56[0], t166[0])]);
		let mut t167 = Z1;
		let t168: R<1> = R([vandq_u32(t33[0], x59[0])]);
		let t169: R<1> = R([vbicq_u32(t33[0], x59[0])]);
		if any(&t168) {
			let mut t170 = [[0u8; 32]; 8];
			let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
			let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
			let t173 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
			let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
			let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
			let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
			let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
			let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
			let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
			let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
			for j in 0..8 { (t170[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t171[j]); (t170[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t172[j]); (t170[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t173[j]); (t170[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t174[j]); (t170[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t175[j]); (t170[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t176[j]); (t170[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t177[j] != 0); (t170[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t178[j] != 0); (t170[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t179[j] as u16); (t170[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t180[j]); }
			let t181: R<1>;
			let t182 = bits(&t168);
			if t182.count_ones() <= 2 {
				let mut t183 = [0u32; 8];
				let mut t184 = t182;
				while t184 != 0 {
					let j = t184.trailing_zeros() as usize;
					t184 &= t184 - 1;
					let t185: *const u8 = ((t170.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t186 = i4e49c56be9947465(l, lid0, t185);
					t183[j] = vgetq_lane_u32::<0>(t186[0]);
				}
				t181 = core::mem::transmute::<[u32; 8], R<1>>(t183);
			} else {
				t181 = i9b26401d099d4eb7(l, lid0, t168, t170.as_ptr() as *const u8, 0u32);
			}
			t167 = R([vbslq_u32(t168[0], t181[0], t167[0])]);
		}
		{
			let t187 = Z1;
			t167 = R([vbslq_u32(t169[0], t187[0], t167[0])]);
		}
		x60 = t167;
		let mut t188 = Z1;
		let t189: R<1> = R([vandq_u32(t33[0], x59[0])]);
		let t190: R<1> = R([vbicq_u32(t33[0], x59[0])]);
		{
			let t191 = splat(1u32);
			t188 = R([vbslq_u32(t189[0], t191[0], t188[0])]);
		}
		{
			let t192 = Z1;
			t188 = R([vbslq_u32(t190[0], t192[0], t188[0])]);
		}
		let t193 = i018b428c2fa13817(l, lid0, t33, t188, x30, x31, arg29);
		let t194 = iota(0u32);
		let t195 = ix_on(t33, t194);
		x61_0 = ld_u32((t193.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196 = i018b428c2fa13817(l, lid0, t33, x60, x30, x31, arg29);
		let t197 = ix_on(t33, t194);
		x62_0 = ld_u32((t196.as_ptr() as *const u8) as *const u8, t197, 8);
		let t198: R<1>;
		let t199 = bits(&t33);
		if t199.count_ones() <= 2 {
			let mut t200 = [0u32; 8];
			let mut t201 = t199;
			while t201 != 0 {
				let j = t201.trailing_zeros() as usize;
				t201 &= t201 - 1;
				let t202 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 32u32);
				t200[j] = t202;
			}
			t198 = core::mem::transmute::<[u32; 8], R<1>>(t200);
		} else {
			let t203 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 32u32);
			t198 = splat(t203);
		}
		x63 = t198;
		let t204: R<1>;
		let t205 = bits(&t33);
		if t205.count_ones() <= 2 {
			let mut t206 = [0u32; 8];
			let mut t207 = t205;
			while t207 != 0 {
				let j = t207.trailing_zeros() as usize;
				t207 &= t207 - 1;
				let t208 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 40u32);
				t206[j] = t208;
			}
			t204 = core::mem::transmute::<[u32; 8], R<1>>(t206);
		} else {
			let t209 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 40u32);
			t204 = splat(t209);
		}
		x64 = t204;
		let t210: R<1>;
		let t211 = bits(&t33);
		if t211.count_ones() <= 2 {
			let mut t212 = [0u32; 8];
			let mut t213 = t211;
			while t213 != 0 {
				let j = t213.trailing_zeros() as usize;
				t213 &= t213 - 1;
				let t214 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 56u32);
				t212[j] = t214;
			}
			t210 = core::mem::transmute::<[u32; 8], R<1>>(t212);
		} else {
			let t215 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 56u32);
			t210 = splat(t215);
		}
		x65 = t210;
		let t216: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
		let t217 = splat(x45);
		let t218: R<1> = R([vcltq_u32(t216[0], t217[0])]);
		let t219: R<1> = R([vandq_u32(x59[0], t218[0])]);
		let t220: R<1> = R([vaddq_u32(x64[0], x62_0[0])]);
		let t221: R<1> = R([vaddq_u32(t220[0], x60[0])]);
		let t222 = splat(x46);
		let t223: R<1> = R([vcleq_u32(t221[0], t222[0])]);
		let t224: R<1> = R([vandq_u32(t219[0], t223[0])]);
		let t225: R<1> = R([vaddq_u32(x65[0], x61_0[0])]);
		let t226 = splat(x47);
		let t227: R<1> = R([vcltq_u32(t225[0], t226[0])]);
		x66 = R([vandq_u32(t224[0], t227[0])]);
		x67 = t22;
		let t228: R<1> = R([vandq_u32(t33[0], x66[0])]);
		if any(&t228) {
			let t229: R<1>;
			let t230 = bits(&t228);
			if t230.count_ones() <= 2 {
				let mut t231 = [0u32; 8];
				let mut t232 = t230;
				while t232 != 0 {
					let j = t232.trailing_zeros() as usize;
					t232 &= t232 - 1;
					let t233 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 88u32, 1u32);
					t231[j] = t233;
				}
				t229 = core::mem::transmute::<[u32; 8], R<1>>(t231);
			} else {
				let t234 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 88u32, 1u32);
				t229 = splat(t234);
			}
			let t235: R<1> = R([vaddq_u32(t229[0], x64[0])]);
			x68 = R([vaddq_u32(t235[0], x62_0[0])]);
			x69 = x53_8;
			let mut t236 = t228;
			loop {
				let mut t237 = [[0u8; 32]; 8];
				let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
				let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
				let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
				let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
				let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
				let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
				let t244 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
				let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
				let t246 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
				let t247 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
				for j in 0..8 { (t237[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t238[j]); (t237[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t239[j]); (t237[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t240[j]); (t237[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t241[j]); (t237[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t242[j]); (t237[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t243[j]); (t237[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t244[j] != 0); (t237[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t245[j] != 0); (t237[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t246[j] as u16); (t237[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t247[j]); }
				let t248 = t237.as_ptr() as *const u8;
				let t249 = ib57779e0cfac104c(l, lid0, t236, t248, 0u32, &mut x69, &mut x70);
				x71 = R([vbslq_u32(t236[0], t249[0], x71[0])]);
				let t250 = Z1;
				let t251: R<1> = R([vcneq_u32(t249[0], t250[0])]);
				let t252: R<1> = R([vcneq_u32(x71[0], t22[0])]);
				let t253: R<1> = R([vandq_u32(t251[0], t252[0])]);
				t236 = R([vandq_u32(t236[0], t253[0])]);
				if !any(&t236) { break; }
				x72 = 0u32;
				let mut t254 = t236;
				loop {
					let t255 = splat(x72);
					let t256: R<1> = R([vcltq_u32(t255[0], x71[0])]);
					t254 = R([vandq_u32(t254[0], t256[0])]);
					if !any(&t254) { break; }
					let t257: R<1> = R([vshlq_u32(x70[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x72) & 31) as i32)))]);
					let t258: R<1> = R([vandq_u32(t257[0], vdupq_n_u32(255))]);
					let t259 = x68;
					x68 = R([vsubq_u32(x68[0], t254[0])]);
					let t260 = words1(t259);
					stj_u8(t254, t258, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t260[j] as usize * 1));
					let t261: R<1> = R([vandq_u32(t254[0], live[0])]);
					let t262 = x72;
					x72 = x72.wrapping_add(1u32);
				}
			}
			let t263: R<1> = R([vaddq_u32(x64[0], x62_0[0])]);
			let t264: R<1> = R([vaddq_u32(t263[0], x60[0])]);
			let t265: R<1>;
			let t266 = bits(&t228);
			if t266.count_ones() <= 2 {
				let mut t267 = [0u32; 8];
				let mut t268 = t266;
				while t268 != 0 {
					let j = t268.trailing_zeros() as usize;
					t268 &= t268 - 1;
					let t269 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 64u32, 8u32);
					t267[j] = t269;
				}
				t265 = core::mem::transmute::<[u32; 8], R<1>>(t267);
			} else {
				let t270 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 64u32, 8u32);
				t265 = splat(t270);
			}
			let t271: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
			let t272 = splat(8u32);
			let t273: R<1> = R([vmulq_u32(t272[0], t271[0])]);
			let t274: R<1> = R([vaddq_u32(t265[0], t273[0])]);
			let t275 = cat_w(lo(t264), Z1);
			let t276 = words1(t274);
			stj_u64(t228, t275, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t276[j] as usize * 1));
			let t277: R<1>;
			let t278 = bits(&t228);
			if t278.count_ones() <= 2 {
				let mut t279 = [0u32; 8];
				let mut t280 = t278;
				while t280 != 0 {
					let j = t280.trailing_zeros() as usize;
					t280 &= t280 - 1;
					let t281 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 72u32, 8u32);
					t279[j] = t281;
				}
				t277 = core::mem::transmute::<[u32; 8], R<1>>(t279);
			} else {
				let t282 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 72u32, 8u32);
				t277 = splat(t282);
			}
			let t283: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
			let t284: R<1> = R([vmulq_u32(t272[0], t283[0])]);
			let t285: R<1> = R([vaddq_u32(t277[0], t284[0])]);
			let t286 = words1(t285);
			stj_u64(t228, x54, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t286[j] as usize * 1));
			let t287 = splat(x44);
			let t288: R<1> = R([vaddq_u32(t287[0], x63[0])]);
			let t289: R<1> = R([vaddq_u32(t288[0], x61_0[0])]);
			x67 = R([vbslq_u32(t228[0], t289[0], x67[0])]);
		}
		let t290 = (x48 as *mut u32).add(x30 as usize);
		if all(&t33) {
			vst1q_u32(t290.add(0), x67[0]);
		} else {
			stj_u32(t33, x67, |j| t290.add(j) as *mut u8);
		}
		let mut t291 = Z1;
		let t292: R<1> = R([vandq_u32(t33[0], x66[0])]);
		let t293: R<1> = R([vbicq_u32(t33[0], x66[0])]);
		{
			let t294 = splat(1u32);
			t291 = R([vbslq_u32(t292[0], t294[0], t291[0])]);
		}
		{
			let t295 = Z1;
			t291 = R([vbslq_u32(t293[0], t295[0], t291[0])]);
		}
		x73 = iff7496fbc7e43228(l, lid0, t33, t291, x30, x31, arg29);
		let mut t296 = Z1;
		let t297: R<1> = R([vandq_u32(t33[0], x66[0])]);
		let t298: R<1> = R([vbicq_u32(t33[0], x66[0])]);
		{
			t296 = R([vbslq_u32(t297[0], x60[0], t296[0])]);
		}
		{
			let t299 = Z1;
			t296 = R([vbslq_u32(t298[0], t299[0], t296[0])]);
		}
		x74 = iff7496fbc7e43228(l, lid0, t33, t296, x30, x31, arg29);
		i1524a186ede64168(l, lid0, t33);
		let t300 = Z1;
		let t301: R<1> = R([vceqq_u32(t36[0], t300[0])]);
		let t302: R<1> = R([vandq_u32(t33[0], t301[0])]);
		{
			let t303 = bits(&t302);
			let t304 = core::mem::transmute::<R<1>, [u32; 8]>(x63);
			let t305 = core::mem::transmute::<R<1>, [u32; 8]>(x65);
			let t306 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
			let mut t307 = t303;
			while t307 != 0 {
				let j = t307.trailing_zeros() as usize;
				t307 &= t307 - 1;
				i3246a152ca54efa6(l, lid0, t18.as_ptr(), x44, t304[j], x73, t305[j], t306[j], x74);
			}
		}
		i1524a186ede64168(l, lid0, t33);
		let t308: R<1> = R([vcneq_u32(x53_28[0], t22[0])]);
		let t309: R<1> = R([vandq_u32(x53_24[0], t308[0])]);
		let t310: R<1> = R([vandq_u32(t33[0], t309[0])]);
		if any(&t310) {
			x75 = x55;
			let t311: R<1> = R([vmvnq_u32(x53_25[0])]);
			let t312: R<1> = R([vceqq_u32(x55[0], t22[0])]);
			let t313: R<1> = R([vandq_u32(t311[0], t312[0])]);
			let t314: R<1> = R([vandq_u32(t310[0], t313[0])]);
			if any(&t314) {
				let mut t315 = [[0u8; 32]; 8];
				let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
				let t317 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
				let t318 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
				let t319 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
				let t320 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
				let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
				let t322 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
				let t323 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
				let t324 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
				let t325 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
				for j in 0..8 { (t315[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t316[j]); (t315[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t317[j]); (t315[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t318[j]); (t315[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t319[j]); (t315[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t320[j]); (t315[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t321[j]); (t315[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t322[j] != 0); (t315[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t323[j] != 0); (t315[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t324[j] as u16); (t315[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t325[j]); }
				let t326: R<1>;
				let t327 = bits(&t314);
				if t327.count_ones() <= 2 {
					let t328 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
					let mut t329 = [0u32; 8];
					let mut t330 = t327;
					while t330 != 0 {
						let j = t330.trailing_zeros() as usize;
						t330 &= t330 - 1;
						let t331: *const u8 = ((t315.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t332 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t18.as_ptr(), t331, (t328[8 + j] as u64) << 32 | t328[j] as u64);
						t329[j] = vgetq_lane_u32::<0>(t332[0]);
					}
					t326 = core::mem::transmute::<[u32; 8], R<1>>(t329);
				} else {
					t326 = ib1927813117edc68(l, lid0, t314, t18.as_ptr(), t315.as_ptr() as *const u8, 0u32, x54);
				}
				x76 = t326;
				let t333: R<1> = R([vcneq_u32(x76[0], t22[0])]);
				let t334 = splat(x44);
				let t335: R<1> = R([vaddq_u32(t334[0], x63[0])]);
				let t336: R<1> = R([vaddq_u32(t335[0], x61_0[0])]);
				let t337: R<1> = R([vcltq_u32(x76[0], t336[0])]);
				let t338: R<1> = R([vandq_u32(t333[0], t337[0])]);
				let mut t339 = Z1;
				let t340: R<1> = R([vandq_u32(t314[0], t338[0])]);
				let t341: R<1> = R([vbicq_u32(t314[0], t338[0])]);
				{
					t339 = R([vbslq_u32(t340[0], x76[0], t339[0])]);
				}
				{
					t339 = R([vbslq_u32(t341[0], t300[0], t339[0])]);
				}
				x75 = R([vbslq_u32(t314[0], t339[0], x75[0])]);
			}
			let t342: R<1> = R([vbicq_u32(t310[0], t313[0])]);
			if any(&t342) {
				let t343: R<1> = R([vandq_u32(t342[0], x59[0])]);
				{
					x75 = R([vbslq_u32(t343[0], x67[0], x75[0])]);
				}
				let t344: R<1> = R([vbicq_u32(t342[0], x59[0])]);
				if any(&t344) {
					let t345: R<1> = R([vandq_u32(t344[0], x56[0])]);
					if any(&t345) {
						let t346 = ix_on(t345, x57);
						let t347 = x48 as *const u32;
						let mut t348 = Z1;
						let t349 = words1(t346);
						t348 = ldj_u32(|j| t347.add(t349[j] as usize) as *const u8);
						x75 = R([vbslq_u32(t345[0], t348[0], x75[0])]);
					}
				}
			}
			let t350 = words1(x53_28);
			stj_u32(t310, x75, |j| (x39 as *mut u8).add(t350[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t33);
		let t351: R<1> = R([vandq_u32(t33[0], live[0])]);
	}
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865fa900732b7e2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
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
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = (x7 as i32) as u32;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	x11 = x8.wrapping_mul(8u32);
	x12 = x10.wrapping_add(x11);
	x13 = x5;
	x14 = x13.wrapping_mul(120u32);
	x15 = x12.wrapping_add(x14);
	x16 = (x0.wrapping_add((x15.wrapping_add(40u32) as u64) as usize) as *const u32).read_unaligned();
	x17 = (x16 as i32) as u32;
	x18 = x15.wrapping_add(40u32);
	x19 = x18 & (18446744073709551612u64 as u32);
	x20 = x17.wrapping_mul(4u32);
	x21 = x19.wrapping_add(x20);
	x22 = x6;
	x23 = x22.wrapping_mul(4u32);
	x24 = x21.wrapping_add(x23);
	x25 = (x0.wrapping_add((x24 as u64) as usize) as *const u32).read_unaligned();
	res = x25;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8662c43f4e55a1aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i8cdcd4922b1d51e5(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `change_rows_change_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86749b3297f732de(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if6182b4dd31ffaaf(l, lid0, t0.as_ptr(), arg2, 0i32 != 0, t16, t17, 0u64 as u64 as usize as *const u8, x30, x31, arg29, arg29_x28);
}

/// `delta_sort_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869658fcd4733343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z1;
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x2[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `square_map_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86b0a8430147bf9f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u64 = 0;
	let mut x36 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = (x33.wrapping_add(328usize) as *const u64).read_unaligned();
		(x34.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x35)));
		(x34.wrapping_add(328usize) as *mut u64).write_unaligned(x35);
		let t12 = (x33.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		let mut t13: R<2>;
		if all(&live) {
			let t14 = vld2q_u32((t12 as *const u32).add(0));
			t13 = R([t14.0, t14.1]);
		} else {
			let t15 = ix_on(live, t1);
			t13 = ld_u64(x33.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x36 = t13;
		let t16 = x36 * x36;
		let t17 = t16 * x36;
		let t18 = (x34.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		if all(&live) {
			vst2q_u32((t18 as *mut u32).add(0), Reg2(t17[0], t17[1]));
		} else {
			stj_u64(live, t17, |j| (t18 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86bd19840e42dfa3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `kctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86bfd904adce98a5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z1; 2];
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87f4d24a03d4a985(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i542dd618bd791b93(l, lid0, live, x0, x1, x2, 0u32, x3.wrapping_shr(10u32 as u32));
	let t1 = i9c6c934080944aa7(l, lid0, live, x0, x1, x2, t0, x3 & 1023u32, 1u32);
	x4 = t1 as u32;
	x5 = i038efe0b189c8eaa(l, lid0, live, x0, x1, x2, 76u32);
	if ((x4) < (x5)) {
		res = splat(x4);
		return res;
	}
	let t2: R<2>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 16];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = ib42f6084e5d3d392(l, lid0, x0, x1, x2, 0u32, x3);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[8 + j] = (t7 >> 32) as u32;
	}
	t2 = core::mem::transmute::<[u32; 16], R<2>>(t4);
	x6 = R([t2[0]]);
	let t8 = i038efe0b189c8eaa(l, lid0, live, x0, x1, x2, 80u32);
	let t9 = splat(x5.wrapping_add(x4.wrapping_sub(x5).wrapping_mul(t8)));
	res = R([vaddq_u32(t9[0], x6[0])]);
	return res;
}

/// `k0_index_for`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i882a268fddb8d7ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `merge_ranges_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i883e9bc8db4dc51f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = if564251c6af5ebfb(l, lid0, live, t0.as_ptr());
		let t6 = idf15d465efeb3803(l, lid0, live, t0.as_ptr());
		let t7 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88b045b8c4a7c05e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = i3e1e20e0f8c6a35d(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `k0_pass_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a694a4b2a16fbe7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, x2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i6874341529fc457a(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
}

