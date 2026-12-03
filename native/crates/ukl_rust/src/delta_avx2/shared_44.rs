//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_present`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if25fc9d83935aca0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) -> R<1> {
	let mut x9: [R<2>; 16] = [Z2; 16];
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x12] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = R([vsubq_u32(t0[0], t1[0])]);
	let t2 = i100cc1eab74b242c(l, lid0, live, x2b, x2i);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = i22eb19c988609ed8(l, lid0, t3, x0, x1, x3, x5, x6, x8);
		let t6 = iota(x2i);
		let t7 = ix_on(t3, t6);
		let t8 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t7, 88);
		let t9: R<1> = R([t8[0]]);
		let t10 = ge64s(t5, cat_w(t9, Z1));
		t4 = R([vbslq_u32(t3[0], t10[0], t4[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x10 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x10);
			let t15: R<1> = R([vcltq_u32(t14[0], x8[0])]);
			t13 = R([vandq_u32(t13[0], t15[0])]);
			if !any(&t13) { break; }
			let t16 = splat(x10);
			let t17 = i22eb19c988609ed8(l, lid0, t13, x0, x1, x3, x5, x6, t16);
			let t18 = (x10 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t18] = R(core::array::from_fn(|r| vbslq_u32(t13[0], t17[r], x9[t18][r])));
			let t19: R<1> = R([vandq_u32(t13[0], live[0])]);
			let t20 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x11 = i6eb80789f4778015(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x9, x8);
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x11[0], t21[0])]);
		let t23 = splat(2147483648u32);
		let t24: R<1> = R([vandq_u32(x11[0], t23[0])]);
		let t25: R<1> = R([vcneq_u32(t24[0], t21[0])]);
		let t26: R<1> = R([vorrq_u32(t22[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(live[0], t26[0])]);
		{
			let t28 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t27[0], t28[0], res[0])]);
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		if any(&live) {
			let t29 = splat(268435455u32);
			let t30: R<1> = R([vandq_u32(x11[0], t29[0])]);
			x12 = R([vsubq_u32(t30[0], t1[0])]);
			let t31: R<1> = R([vandq_u32(live[0], x7[0])]);
			let mut t32: R<1> = x7;
			if any(&t31) {
				let t33: R<1>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t36 = [0u32; 8];
					let mut t37 = t34;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = i652e6620f433241a(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t35[j]);
						t36[j] = t38;
					}
					t33 = core::mem::transmute::<[u32; 8], R<1>>(t36);
				} else {
					t33 = i9f7bdbe58f46332b(l, lid0, t31, x2b, x2i, x4);
				}
				let t39: R<1> = R([vcgeq_u32(x12[0], t33[0])]);
				t32 = R([vbslq_u32(t31[0], t39[0], t32[0])]);
			}
			let t40: R<1> = R([vandq_u32(live[0], t32[0])]);
			let mut t41: R<1> = t32;
			if any(&t40) {
				let t42: R<1>;
				let t43 = bits(&t40);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t45 = [0u32; 8];
					let mut t46 = t43;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t44[j]);
						t45[j] = t47;
					}
					t42 = core::mem::transmute::<[u32; 8], R<1>>(t45);
				} else {
					t42 = i96b5d874534095ab(l, lid0, t40, x2b, x2i, x4);
				}
				let t48: R<1> = R([vcltq_u32(x12[0], t42[0])]);
				t41 = R([vbslq_u32(t40[0], t48[0], t41[0])]);
			}
			let t49: R<1> = R([vandq_u32(live[0], t41[0])]);
			let mut t50: R<1> = t41;
			if any(&t49) {
				let t51: R<2>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t55 = [0u32; 16];
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t54[j]);
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t51 = core::mem::transmute::<[u32; 16], R<2>>(t55);
				} else {
					t51 = i102499986f683236(l, lid0, t49, x0, x2b, x2i, x4);
				}
				let t59: R<1>;
				let t60 = bits(&t49);
				if t60.count_ones() <= 2 {
					let t61 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
					let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
					let mut t63 = [0u32; 8];
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j]);
						t63[j] = t65 as u32;
					}
					t59 = core::mem::transmute::<[u32; 8], R<1>>(t63);
				} else {
					t59 = i1c16358baa90b734(l, lid0, t49, t51, x12);
				}
				let t66 = splat(0i32 as u32);
				let t67: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t59[0]), vreinterpretq_s32_u32(t66[0]))]);
				t50 = R([vbslq_u32(t49[0], t67[0], t50[0])]);
			}
			res = R([vbslq_u32(live[0], t50[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_hex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if26bc68000b767d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t6[0], live[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
		let t10 = x1;
		x1 = t9;
	}
	let t11: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t12: R<1> = R([vandq_u32(t11[0], live[0])]);
	if any(&t12) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t13 = live;
	loop {
		let t14: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		t13 = R([vandq_u32(t13[0], t14[0])]);
		if !any(&t13) { break; }
		let t15: R<1> = R([x1[0]]);
		let t16 = x0 + cat_w(t15, Z1);
		x4 = lda_u8(t16, t13);
		let t17 = splat(48u32);
		let t18: R<1> = R([vsubq_u32(x4[0], t17[0])]);
		let t19 = splat(10u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(t13[0], t20[0])]);
		let t23: R<1> = R([vbicq_u32(t13[0], t20[0])]);
		{
			let t24: R<1> = R([vsubq_u32(x4[0], t17[0])]);
			t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
		}
		{
			let t25 = splat(32u32);
			let t26: R<1> = R([vorrq_u32(x4[0], t25[0])]);
			let t27 = splat(97u32);
			let t28: R<1> = R([vsubq_u32(t26[0], t27[0])]);
			let t29 = splat(6u32);
			let t30: R<1> = R([vcltq_u32(t28[0], t29[0])]);
			let mut t31 = Z1;
			let t32: R<1> = R([vandq_u32(t23[0], t30[0])]);
			let t33: R<1> = R([vbicq_u32(t23[0], t30[0])]);
			{
				let t34: R<1> = R([vorrq_u32(x4[0], t25[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], t27[0])]);
				let t36: R<1> = R([vaddq_u32(t35[0], t19[0])]);
				t31 = R([vbslq_u32(t32[0], t36[0], t31[0])]);
			}
			{
				let t37 = splat(16u32);
				t31 = R([vbslq_u32(t33[0], t37[0], t31[0])]);
			}
			t21 = R([vbslq_u32(t23[0], t31[0], t21[0])]);
		}
		x5 = t21;
		let t38 = splat(16u32);
		let t39: R<1> = R([vceqq_u32(x5[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t39[0], t13[0])]);
		if any(&t40) {
			let t41 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t41[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t42: R<1> = R([vandq_u32(t13[0], live[0])]);
		if any(&t42) {
			let t43 = x3 * splat64(16u64);
			let t44: R<1> = R([x5[0]]);
			let t45 = t43 + cat_w(t44, Z1);
			x3 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t45[r], x3[r])));
			let t46 = lt64(splat64(4294967295u64), x3);
			let t47: R<1> = R([vandq_u32(t46[0], t13[0])]);
			if any(&t47) {
				let t48 = splat(4294967295u32);
				res = R([vbslq_u32(t13[0], t48[0], res[0])]);
				live = R([vbicq_u32(live[0], t13[0])]);
			}
		}
		let t49: R<1> = R([vandq_u32(t13[0], live[0])]);
		let t50 = splat(1u32);
		let t51: R<1> = R([vaddq_u32(x1[0], t50[0])]);
		let t52 = x1;
		x1 = t51;
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t53: R<1> = R([x3[0]]);
		res = R([vbslq_u32(live[0], t53[0], res[0])]);
		return res;
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if26cdcc4e3d9b057(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id7315d13f6bff8b2(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = splat64(x1 as usize as u64);
	let t3 = splat(x2);
	res = iee3a3e14b9716773(l, lid0, live, t1, t2, t3, t0);
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if298084b9426c423(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = x0.wrapping_add((x0.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x2 = (x0.wrapping_add(444usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(392usize) as *const u64).read_unaligned() == 0u64;
	}
	if t0 {
		res = i33913ec16f0e851f(l, lid0, live, x1);
		return res;
	}
	let t1 = ie713fe6cb41d6eb5(l, lid0, live, x1);
	let t2: u32;
	if ((x2) == (2u32)) {
		t2 = 4u32;
	} else {
		t2 = 4u32;
	}
	res = t1.wrapping_add((x0.wrapping_add((x0.wrapping_add(392usize) as *const u64).read_unaligned() as usize).wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	return res;
}

/// `wv_given`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2a494feb83f457b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x3 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 88);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 88);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 88);
		let t16: R<1>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i5eb6b67aede8ef98(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28: R<1> = R([vmulq_u32(t27[0], t26[0])]);
		let t29 = Z1;
		let t30: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t31 = splat(4u32);
		let t32: R<1> = R([vmulq_u32(t31[0], t30[0])]);
		let t33 = splat(448u32);
		let t34: R<1> = R([vaddq_u32(t33[0], t32[0])]);
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37: R<1> = R([vcneq_u32(t36[0], x3[0])]);
		t9 = R([vbslq_u32(t8[0], t37[0], t9[0])]);
	}
	let t38: R<1> = R([vbicq_u32(live[0], t9[0])]);
	let mut t39: R<1> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 88);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 88);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 88);
		let t46: R<1>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i5eb6b67aede8ef98(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<1> = R([t46[0]]);
		let t55 = t41 + cat_w(t54, Z1);
		let t56 = lda_u32(t55, t38);
		let t57: R<1>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t63 = i6e091a1103951c8c(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
		} else {
			t57 = iddbc38a0f0a52010(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64: R<1> = R([vmvnq_u32(t57[0])]);
		t39 = R([vbslq_u32(t38[0], t64[0], t39[0])]);
	}
	let t65: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t65[0], t66[0], res[0])]);
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 88);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 8], R<1>>(t73);
		} else {
			t69 = i5fc9e3d704c246fd(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 88);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 88);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 88);
		let t82: R<1>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = core::mem::transmute::<[u32; 8], R<1>>(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i5eb6b67aede8ef98(l, lid0, live, t79, t81, t89);
		}
		let t90: R<1> = R([t82[0]]);
		let t91 = t77 + cat_w(t90, Z1);
		x5 = lda_u32(t91, live);
		let t92: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t93: R<1> = R([vandq_u32(live[0], t92[0])]);
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t93[0], t94[0], res[0])]);
			live = R([vbicq_u32(live[0], t93[0])]);
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 88);
				let t98: R<1>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t97);
					let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = core::mem::transmute::<[u32; 8], R<1>>(t102);
				} else {
					t98 = i6b371e870e33c626(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106: R<1> = R([vcltq_u32(t105[0], t98[0])]);
				t95 = R([vandq_u32(t95[0], t106[0])]);
				if !any(&t95) { break; }
				let t107: R<1>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
				} else {
					let t113 = splat(x6);
					t107 = i76407ef7fb0397e1(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 88);
				let t116: R<1> = R([x7[0]]);
				let t117 = t115 + cat_w(t116, Z1);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119: R<1> = R([vceqq_u32(x8[0], t118[0])]);
				let t120: R<1> = R([vandq_u32(t95[0], t119[0])]);
				let mut t121: R<1> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 88);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 88);
					let t126 = splat(x6);
					let t127 = i22eb19c988609ed8(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 88);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 88);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 88);
					let t134 = splat(4u32);
					let t135: R<1> = R([vaddq_u32(x7[0], t134[0])]);
					let t136: R<1> = R([t135[0]]);
					let t137 = t133 + cat_w(t136, Z1);
					let t138 = lda_u32(t137, t120);
					let t139: R<1> = R([vshlq_u32(t138[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
					let t140 = splat(255u32);
					let t141: R<1> = R([vandq_u32(t139[0], t140[0])]);
					let t142 = i22eb19c988609ed8(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = R([vbslq_u32(t120[0], t143[0], t121[0])]);
				}
				let t144: R<1> = R([vandq_u32(t95[0], t121[0])]);
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t144[0], t145[0], res[0])]);
					live = R([vbicq_u32(live[0], t144[0])]);
				}
				let t146: R<1> = R([vandq_u32(t95[0], live[0])]);
				if any(&t146) {
					let t147 = splat(4u32);
					let t148: R<1> = R([vceqq_u32(x8[0], t147[0])]);
					let t149 = splat(5u32);
					let t150: R<1> = R([vceqq_u32(x8[0], t149[0])]);
					let t151: R<1> = R([vorrq_u32(t148[0], t150[0])]);
					let t152: R<1> = R([vandq_u32(t146[0], t151[0])]);
					let mut t153: R<1> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 88);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 88);
						let t158 = splat(x6);
						let t159 = i22eb19c988609ed8(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 88);
						let t162: R<2>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = core::mem::transmute::<R<2>, [u32; 16]>(t161);
							let t165 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = core::mem::transmute::<[u32; 16], R<2>>(t166);
						} else {
							t162 = i6b87902b078cd66c(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = R([vbslq_u32(t152[0], t170[0], t153[0])]);
					}
					let t171: R<1> = R([vandq_u32(t146[0], t153[0])]);
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t171[0], t172[0], res[0])]);
						live = R([vbicq_u32(live[0], t171[0])]);
					}
				}
				let t173: R<1> = R([vandq_u32(t95[0], live[0])]);
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = R([vandq_u32(t95[0], live[0])]);
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t175[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2b148b56e0cd067(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = i1949ce74b563d1ed(l, lid0, live, x0, x1, 3u32);
	x4 = i232915115eac4db6(l, lid0, live, x0, x1, 4u32, x2.wrapping_shr(7u32 as u32));
	let t0 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, x4, (x2 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32)).wrapping_mul(x3), 8u32);
	let t1 = i23d466352d98c3fc(l, lid0, live, x3);
	res = t0 & t1;
	return res;
}

/// `enc_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2bb1c37882e3a77(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `sk_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if322c36acae7367f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(32u32);
	let t1: R<1> = R([vmulq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x1[0], t0[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], t0[0], t3[0])]);
	}
	let t6: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t7 = splat(1u32);
	res = R([vsubq_u32(t6[0], t7[0])]);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if325f35c9109947f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i389452a28542088e(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = i8606449c724b172b(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i4e0b300a0bb2f78c(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = R([vbslq_u32(t2[0], t9[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `i128_pick`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if32cc50cc3789836(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> [[u8; 16]; 8] {
	let [mut x3_0, mut x3_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let mut t0 = Z2;
	let t1: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t1) {
		let t3 = iota(x1i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x1b as *const u8, t4, 16);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t5[r], t0[r])));
	}
	if any(&t2) {
		let t6 = iota(x2i);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u64(x2b as *const u8, t7, 88);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t8[r], t0[r])));
	}
	x3_0 = t0;
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t10) {
		let t12 = iota(x1i);
		let t13 = ix_on(t10, t12);
		let t14 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t13, 16);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], t9[r])));
	}
	if any(&t11) {
		let t15 = iota(x2i);
		let t16 = ix_on(t11, t15);
		let t17 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t16, 88);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t17[r], t9[r])));
	}
	x3_8 = t9;
	let mut t18 = [[0u8; 16]; 8];
	let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
	let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
	for j in 0..8 { (t18[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); (t18[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_cout`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if32fd5c7eb1b1666(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x3);
	let t1 = i1dfa2587f22159a6(l, lid0, live, x0, x1, x2, t0, x4);
	let t2 = splat64(x1 as usize as u64);
	let t3 = i5fc9e3d704c246fd(l, lid0, live, t2, t1, 4u32);
	res = R([vandq_u32(t3[0], vdupq_n_u32(7u32))]);
	return res;
}

/// `rel_seal`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if34c62a603e7e2dc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iae1f517d99912b43(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `wave_filter_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if352d85262c0d3d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `merge_seal_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if35e1a0d8dddc37a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if385bced4e495a9d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let mut x22 = Z1;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	x15_36 = (t15.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, x15_36);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let t21 = iota(x21);
		let t22 = splat(x15_36);
		let t23: R<1> = R([vcltq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
		let mut t25 = Z1;
		let t26: R<1> = R([vmvnq_u32(t24[0])]);
		if any(&t24) {
			let t27: R<1>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(8 * r))));
			} else {
				let mut t29 = Z1;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = R([vbslq_u32(t24[0], t27[0], t25[0])]);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = R([vbslq_u32(t26[0], t34[0], t25[0])]);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36: R<1> = R([vcneq_u32(x22[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		{
			let t39 = splat(1u32);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			let t40 = Z1;
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		let t41 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x22[0]), vreinterpretq_s32_u32(t35[0]))]);
		let mut t43 = Z1;
		let t44: R<1> = R([vmvnq_u32(t42[0])]);
		{
			let t45 = splat(1u32);
			t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
		}
		{
			let t46 = Z1;
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		let t47 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z1;
		let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3dd915c981a8c52(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `phase_enckeys`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3efb7834012820c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z1; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 184);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 184);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x3 = R([vandq_u32(t8[0], vdupq_n_u32(1u32))]);
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 184);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(8 * r), t10[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	x4 = R([vshlq_u32(t12[0], vdupq_n_s32(-1))]);
	let t13 = ic6469ea64ed99794(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = R([vmulq_u32(x2[0], t14[0])]);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	x7 = i64966da535ac2d9c(l, lid0, live, t17, t18);
	let t19: R<1> = R([vcgeq_u32(x6[0], x7[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	{
		live = R([vbicq_u32(live[0], t20[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		x8 = i1ce374d351124efc(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
		let t26 = i1ce374d351124efc(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = i8173a8c2b63de0e2(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29: R<1> = R([vcgtq_u32(x6[0], t21[0])]);
		let mut t30 = Z2;
		let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
		let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
		if any(&t31) {
			let t33: R<1> = R([vsubq_u32(x6[0], t24[0])]);
			let t34 = i1ce374d351124efc(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t34[r], t30[r])));
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t35[r], t30[r])));
		}
		x12 = t30;
		let t36 = i657546445d0f8f16(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i80c55c8148687ae7(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39: R<1> = R([vcltq_u32(x16[0], x7[0])]);
			t38 = R([vandq_u32(t38[0], t39[0])]);
			if !any(&t38) { break; }
			x17 = i1ce374d351124efc(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z2;
			let t42: R<1> = R([vandq_u32(t38[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t38[0], t40[0])]);
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t42[0], x17[r], t41[r])));
			}
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x10[r], t41[r])));
			}
			x10 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t41[r], x10[r])));
			let t44 = lt64s(x11, x17);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t38[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t38[0], t44[0])]);
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], x17[r], t45[r])));
			}
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], t45[r])));
			}
			x11 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t45[r], x11[r])));
			let t48: R<1> = R([vceqq_u32(x16[0], t21[0])]);
			let t49 = ne64(x17, x12);
			let t50: R<1> = R([vorrq_u32(t48[0], t49[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(t38[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(t38[0], t50[0])]);
			{
				t51 = R([vbslq_u32(t52[0], t24[0], t51[0])]);
			}
			{
				t51 = R([vbslq_u32(t53[0], t21[0], t51[0])]);
			}
			let t54: R<1> = R([vaddq_u32(x15[0], t51[0])]);
			x15 = R([vbslq_u32(t38[0], t54[0], x15[0])]);
			x12 = x17;
			let t55 = i07eca2b3f0d3f7ef(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 8];
			let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x13_0);
			let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x13_8);
			for j in 0..8 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = iaa4a33f2b90f3199(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t61[r], x13_0[r])));
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t63[r], x13_8[r])));
			let mut t64 = [[0u8; 16]; 8];
			let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x14_0);
			let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x14_8);
			for j in 0..8 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[8 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i4d053d48d59f3043(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t69[r], x14_0[r])));
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t71[r], x14_8[r])));
			let t72: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t73: R<1> = R([vaddq_u32(x16[0], t24[0])]);
			let t74 = x16;
			x16 = t73;
		}
		x19 = i6b142eaf1d8bd264(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t75, 184);
		let t77: R<1> = R([x19[0]]);
		let t78 = t76 + cat_w(t77, Z1);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t79, 184);
		let t81 = splat(8u32);
		let t82: R<1> = R([vaddq_u32(x19[0], t81[0])]);
		let t83: R<1> = R([t82[0]]);
		let t84 = t80 + cat_w(t83, Z1);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t85, 184);
		let t87 = splat(16u32);
		let t88: R<1> = R([vaddq_u32(x19[0], t87[0])]);
		let t89: R<1> = R([t88[0]]);
		let t90 = t86 + cat_w(t89, Z1);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t91, 184);
		let t93 = splat(24u32);
		let t94: R<1> = R([vaddq_u32(x19[0], t93[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96 = t92 + cat_w(t95, Z1);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t97, 184);
		let t99 = splat(32u32);
		let t100: R<1> = R([vaddq_u32(x19[0], t99[0])]);
		let t101: R<1> = R([t100[0]]);
		let t102 = t98 + cat_w(t101, Z1);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t103, 184);
		let t105 = splat(40u32);
		let t106: R<1> = R([vaddq_u32(x19[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t104 + cat_w(t107, Z1);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t109, 184);
		let t111 = splat(56u32);
		let t112: R<1> = R([vaddq_u32(x19[0], t111[0])]);
		let t113: R<1> = R([t112[0]]);
		let t114 = t110 + cat_w(t113, Z1);
		sta_u32(t114, live, x15);
	}
}

/// `k0_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3f1a9374d8e26e1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: i64, x6: R<2>, x7: R<2>) {
	let mut x8 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], t6[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10: R<1>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i0e2f8fc94ddb5f59(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = i0e2f8fc94ddb5f59(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 136);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 136);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t17);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z1;
			ieada0311f9031904(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 136);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			ieada0311f9031904(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37: R<1> = R([vcgtq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t37[0], t9[0])]);
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 136);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 136);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t42);
				let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49: R<1> = R([vcgtq_u32(x8[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(t49[0], t9[0])]);
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 136);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 136);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t52);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(t54);
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, x5);
				}
			} else {
				let t59 = splat64(x5 as u64);
				ieada0311f9031904(l, lid0, t9, t52, t54, t48, t59);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 136);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 136);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				ieada0311f9031904(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 136);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 136);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t71);
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				ieada0311f9031904(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 136);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 136);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t84, 136);
		iaee5656c67a2d849(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 136);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90: R<1> = R([vaddq_u32(t87[0], t89[0])]);
		let t91 = words1(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 136));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 136);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96: R<1> = R([vaddq_u32(t93[0], t95[0])]);
	let t97 = words1(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 136));
}

/// `uglycl_op`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3f4c0877d9a70e0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = R([vaddq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 1u32 {
			res = R([vsubq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 2u32 {
			res = R([vmulq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 3u32 {
			let t2 = Z1;
			let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
			let mut t4 = Z1;
			let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
			let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
			{
				t4 = R([vbslq_u32(t5[0], t2[0], t4[0])]);
			}
			{
				let mut t7x = [0u32; 8];
				let mut t7y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), x2[r]); }
				for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
				let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
				t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
			}
			res = t4;
			return res;
		}
		if t0 <= 4u32 {
			let t9 = Z1;
			let t10: R<1> = R([vceqq_u32(x2[0], t9[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], t9[0], t11[0])]);
			}
			{
				let mut t14x = [0u32; 8];
				let mut t14y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t14y.as_mut_ptr().add(8 * r), x2[r]); }
				for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_div(t14y[j] as u32).unwrap_or(0) as u32; }
				let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
				let mut t16x = [0u32; 8];
				let mut t16y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t16x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t16y.as_mut_ptr().add(8 * r), x2[r]); }
				for j in 0..8 { t16x[j] = (t16x[j] as u32).checked_rem(t16y[j] as u32).unwrap_or(0) as u32; }
				let t17: R<1> = R([vld1q_u32(t16x.as_ptr().add(0))]);
				let t18: R<1> = R([vcneq_u32(t17[0], t9[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t13[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t13[0], t18[0])]);
				{
					let t22 = splat(1u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					t19 = R([vbslq_u32(t21[0], t9[0], t19[0])]);
				}
				let t23: R<1> = R([vaddq_u32(t15[0], t19[0])]);
				t11 = R([vbslq_u32(t13[0], t23[0], t11[0])]);
			}
			res = t11;
			return res;
		}
		if t0 <= 5u32 {
			let t24: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x1[0], t25[0])]);
			}
			{
				t25 = R([vbslq_u32(t27[0], x2[0], t25[0])]);
			}
			res = t25;
			return res;
		}
		if t0 <= 6u32 {
			let t28: R<1> = R([vcgtq_u32(x1[0], x2[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(live[0], t28[0])]);
			let t31: R<1> = R([vbicq_u32(live[0], t28[0])]);
			{
				t29 = R([vbslq_u32(t30[0], x1[0], t29[0])]);
			}
			{
				t29 = R([vbslq_u32(t31[0], x2[0], t29[0])]);
			}
			res = t29;
			return res;
		}
		if t0 <= 7u32 {
			let t32: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			let mut t33 = Z1;
			let t34: R<1> = R([vandq_u32(live[0], t32[0])]);
			let t35: R<1> = R([vbicq_u32(live[0], t32[0])]);
			{
				let t36 = splat(1u32);
				t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
			}
			{
				let t37 = Z1;
				t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
			}
			res = t33;
			return res;
		}
		if t0 <= 8u32 {
			let t38: R<1> = R([vcleq_u32(x1[0], x2[0])]);
			let mut t39 = Z1;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			{
				let t42 = splat(1u32);
				t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
			}
			{
				let t43 = Z1;
				t39 = R([vbslq_u32(t41[0], t43[0], t39[0])]);
			}
			res = t39;
			return res;
		}
		if t0 <= 9u32 {
			let t44: R<1> = R([vceqq_u32(x1[0], x2[0])]);
			let mut t45 = Z1;
			let t46: R<1> = R([vandq_u32(live[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(live[0], t44[0])]);
			{
				let t48 = splat(1u32);
				t45 = R([vbslq_u32(t46[0], t48[0], t45[0])]);
			}
			{
				let t49 = Z1;
				t45 = R([vbslq_u32(t47[0], t49[0], t45[0])]);
			}
			res = t45;
			return res;
		}
		if t0 <= 10u32 {
			let t50: R<1> = R([vcneq_u32(x1[0], x2[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(live[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(live[0], t50[0])]);
			{
				let t54 = splat(1u32);
				t51 = R([vbslq_u32(t52[0], t54[0], t51[0])]);
			}
			{
				let t55 = Z1;
				t51 = R([vbslq_u32(t53[0], t55[0], t51[0])]);
			}
			res = t51;
			return res;
		}
		if t0 <= 11u32 {
			let t56: R<1> = R([vcgtq_u32(x1[0], x2[0])]);
			let mut t57 = Z1;
			let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
			let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
			{
				let t60 = splat(1u32);
				t57 = R([vbslq_u32(t58[0], t60[0], t57[0])]);
			}
			{
				let t61 = Z1;
				t57 = R([vbslq_u32(t59[0], t61[0], t57[0])]);
			}
			res = t57;
			return res;
		}
		if t0 <= 12u32 {
			let t62: R<1> = R([vcgeq_u32(x1[0], x2[0])]);
			let mut t63 = Z1;
			let t64: R<1> = R([vandq_u32(live[0], t62[0])]);
			let t65: R<1> = R([vbicq_u32(live[0], t62[0])]);
			{
				let t66 = splat(1u32);
				t63 = R([vbslq_u32(t64[0], t66[0], t63[0])]);
			}
			{
				let t67 = Z1;
				t63 = R([vbslq_u32(t65[0], t67[0], t63[0])]);
			}
			res = t63;
			return res;
		}
		if t0 <= 13u32 {
			let t68 = Z1;
			let t69: R<1> = R([vcneq_u32(x1[0], t68[0])]);
			let t70: R<1> = R([vcneq_u32(x2[0], t68[0])]);
			let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
			let mut t72 = Z1;
			let t73: R<1> = R([vandq_u32(live[0], t71[0])]);
			let t74: R<1> = R([vbicq_u32(live[0], t71[0])]);
			{
				let t75 = splat(1u32);
				t72 = R([vbslq_u32(t73[0], t75[0], t72[0])]);
			}
			{
				t72 = R([vbslq_u32(t74[0], t68[0], t72[0])]);
			}
			res = t72;
			return res;
		}
		if t0 <= 14u32 {
			let t76 = Z1;
			let t77: R<1> = R([vcneq_u32(x1[0], t76[0])]);
			let t78: R<1> = R([vcneq_u32(x2[0], t76[0])]);
			let t79: R<1> = R([vorrq_u32(t77[0], t78[0])]);
			let mut t80 = Z1;
			let t81: R<1> = R([vandq_u32(live[0], t79[0])]);
			let t82: R<1> = R([vbicq_u32(live[0], t79[0])]);
			{
				let t83 = splat(1u32);
				t80 = R([vbslq_u32(t81[0], t83[0], t80[0])]);
			}
			{
				t80 = R([vbslq_u32(t82[0], t76[0], t80[0])]);
			}
			res = t80;
			return res;
		}
		if t0 <= 15u32 {
			res = Z1;
			return res;
		}
	}
	res
}

/// `wv_map_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if44e89344188198e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
		let t11 = splat(8u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t5[0])]);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(448u32);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t10 + cat_w(t18, Z1);
		x8 = lda_u32(t19, t7);
		let t20: R<1>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 88);
		let t29: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t30: R<1> = R([vaddq_u32(t29[0], t2[0])]);
		let t31: R<1> = R([vmulq_u32(t14[0], t30[0])]);
		let t32: R<1> = R([vaddq_u32(t16[0], t31[0])]);
		let t33: R<1> = R([t32[0]]);
		let t34 = t28 + cat_w(t33, Z1);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37: R<1> = R([vcltq_u32(t36[0], x6[0])]);
			t35 = R([vandq_u32(t35[0], t37[0])]);
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i22eb19c988609ed8(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42: R<1> = R([vandq_u32(t35[0], t41[0])]);
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t42[0], t43[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t44: R<1> = R([vandq_u32(t35[0], live[0])]);
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = R([vandq_u32(t35[0], live[0])]);
		}
		let t46: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t46[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
	}
	if any(&live) {
		let t48: R<2>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t52 = [0u32; 16];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = core::mem::transmute::<[u32; 16], R<2>>(t52);
		} else {
			t48 = i102499986f683236(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59: R<1> = R([vcltq_u32(t58[0], x6[0])]);
			t57 = R([vandq_u32(t57[0], t59[0])]);
			if !any(&t57) { break; }
			let t60: R<2>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[8 + j] = (t67 >> 32) as u32;
				}
				t60 = core::mem::transmute::<[u32; 16], R<2>>(t64);
			} else {
				let t68 = splat(x13);
				t60 = ida10d64194e4ab8c(l, lid0, t57, x12, x7, t68);
			}
			let t69 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71: R<1> = R([vandq_u32(t57[0], t70[0])]);
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t71[0], t72[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
			let t73: R<1> = R([vandq_u32(t57[0], live[0])]);
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = R([vandq_u32(t57[0], live[0])]);
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t75[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if45976d7e82444e8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = splat(a1);
	x2 = R([vsubq_u32(x1[0], t0[0])]);
	let t1 = splat64(a2 as usize as u64);
	let t2 = i2af5ae17bf97d19d(l, lid0, live, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t7[j]);
				t8[j] = t10 as u32;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = i04388703f7e34912(l, lid0, t3, t1, x2);
		}
		let t11 = splat(0i32 as u32);
		let t12: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t5[0]), vreinterpretq_s32_u32(t11[0]))]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if46d1f2ab5c86547(l: &Launch, lid0: u32, x0: u32, x1: u64, x2: u64) -> u64 {
	let mut x3: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	if ((x0) == (0u32)) {
		res = x1.wrapping_add(x2);
		return res;
	}
	x3 = (x1 as i64) < (x2 as i64);
	let t0: u64;
	if ((x0) == (1u32)) {
		let t1: u64;
		if x3 {
			t1 = x1;
		} else {
			t1 = x2;
		}
		t0 = t1;
	} else {
		let t2: u64;
		if x3 {
			t2 = x2;
		} else {
			t2 = x1;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `wave_join_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if476cb716f02f478(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i2c55cc5cea730e3f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2c55cc5cea730e3f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a548d2324559dc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4: R<1> = R([vcltq_u32(x0[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		let t6: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t7 = splat(192u32);
		let t8: R<1> = R([vorrq_u32(t7[0], t6[0])]);
		let t9 = splat(63u32);
		let t10: R<1> = R([vandq_u32(x0[0], t9[0])]);
		let t11: R<1> = R([vorrq_u32(t0[0], t10[0])]);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t13: R<1> = R([vorrq_u32(t8[0], t12[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t13[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15: R<1> = R([vcltq_u32(x0[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(t15[0], live[0])]);
	if any(&t16) {
		let t17: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		let t18 = splat(224u32);
		let t19: R<1> = R([vorrq_u32(t18[0], t17[0])]);
		let t20: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t21 = splat(63u32);
		let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vorrq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vshlq_u32(t23[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t25: R<1> = R([vorrq_u32(t19[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(x0[0], t21[0])]);
		let t27: R<1> = R([vorrq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vshlq_u32(t27[0], vdupq_n_s32((16u32 & 31) as i32))]);
		let t29: R<1> = R([vorrq_u32(t25[0], t28[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t29[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 3u32;
		return res;
	}
	let t30: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
	let t31 = splat(240u32);
	let t32: R<1> = R([vorrq_u32(t31[0], t30[0])]);
	let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t34 = splat(63u32);
	let t35: R<1> = R([vandq_u32(t33[0], t34[0])]);
	let t36: R<1> = R([vorrq_u32(t0[0], t35[0])]);
	let t37: R<1> = R([vshlq_u32(t36[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t38: R<1> = R([vorrq_u32(t32[0], t37[0])]);
	let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
	let t40: R<1> = R([vandq_u32(t39[0], t34[0])]);
	let t41: R<1> = R([vorrq_u32(t0[0], t40[0])]);
	let t42: R<1> = R([vshlq_u32(t41[0], vdupq_n_s32((16u32 & 31) as i32))]);
	let t43: R<1> = R([vorrq_u32(t38[0], t42[0])]);
	let t44: R<1> = R([vandq_u32(x0[0], t34[0])]);
	let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
	let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((24u32 & 31) as i32))]);
	let t47: R<1> = R([vorrq_u32(t43[0], t46[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	res = 4u32;
	return res;
}

/// `k0_free_count`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a789fdf7d52a3e(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = (x0.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
	loop {
		let mut t0: bool = x3 != 0u32;
		if t0 {
			t0 = x2 < x1;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
		}
		if !t1 { break; }
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
		x3 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = x2;
	return res;
}

/// `house_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4d426973962cfca(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4dfdfe503a36bd1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i4ce8cec11fe88405(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i1144b816ec9d5567(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `atoms_span`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4f8b1f886891105(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `sk_few_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4ff76c662f2ffb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		if any(&t4) {
			t2 = R([vorrq_u32(t2[0], t4[0])]);
		}
		let t5: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
				live = R([vbicq_u32(live[0], t5[0])]);
			}
			let t7: R<1> = R([vbicq_u32(vandq_u32(t5[0], live[0]), t2[0])]);
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], res[r])));
				live = R([vbicq_u32(live[0], t7[0])]);
			}
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if567056383183118(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5718bfe1b5c8a0ec(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = icc415fb23895d727(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `text_it`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if580de80def9e568(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1_0);
	let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1_4);
	let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1_12);
	let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1_16);
	let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x1_20);
	let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `square_map_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if586444d27485466(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z2;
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
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<2>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			t12 = R([t13.0, t13.1]);
		} else {
			let t14 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t14, 8);
		}
		x14 = t12;
		let t15 = x14 * x14;
		let t16 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t16 as *mut u32).add(0), Reg2(t15[0], t15[1]));
		} else {
			stj_u64(live, t15, |j| (t16 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `fr_stride`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5adf496533b22be(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	res = lda_u32(t0, live);
	return res;
}

/// `wv_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5c1a8d9aa4812fb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = R([vaddq_u32(x3[0], t4[0])]);
	x6 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut x0_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t9[j];
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t11[j];
				let mut x6_j: u32 = x6;
				loop {
					let mut t12: bool = x6_j < x2_j;
					if t12 {
						t12 = x6_j < x4_j;
					}
					if !t12 { break; }
					x5_j = x5_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0_j.wrapping_add((x5_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
					let t13 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t14 = words1(x5);
				t14[j] = x5_j as u32;
				x5 = regs1(t14);
			}
			break;
		}
		let t15 = splat(x6);
		let t16: R<1> = R([vcltq_u32(t15[0], x2[0])]);
		let t17 = splat(x6);
		let t18: R<1> = R([vcltq_u32(t17[0], x4[0])]);
		let t19: R<1> = R([vandq_u32(t16[0], t18[0])]);
		t5 = R([vandq_u32(t5[0], t19[0])]);
		if !any(&t5) { break; }
		let t20 = splat(8u32);
		let t21: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		let t22: R<1> = R([t21[0]]);
		let t23 = x0 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t5);
		let t25 = splat(4u32);
		let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
		let t27: R<1> = R([vaddq_u32(t20[0], t26[0])]);
		let t28: R<1> = R([vmulq_u32(t25[0], t27[0])]);
		let t29: R<1> = R([vaddq_u32(x5[0], t28[0])]);
		x5 = R([vbslq_u32(t5[0], t29[0], x5[0])]);
		let t30: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t31 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if634d5080aaf3d46(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 88);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 88);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17: R<1> = R([vandq_u32(t11[0], t16[0])]);
	res = R([vorrq_u32(t6[0], t17[0])]);
	return res;
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if66b0e80e72c1c57(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i2d2e0f5a1e97a046(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `ch_head`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6753cef51633a2d(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (18446744073709551615u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x0 as u32;
	}
	res = t0;
	return res;
}

/// `wv_kernel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6b32ef2b360713a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(3u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(7u32);
		let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			let t11 = splat(1u32);
			t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
		}
		{
			let t12 = splat(8u32);
			let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t10[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t10[0], t13[0])]);
			{
				let t17 = splat(6u32);
				t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
			}
			{
				t14 = R([vbslq_u32(t16[0], x0[0], t14[0])]);
			}
			t8 = R([vbslq_u32(t10[0], t14[0], t8[0])]);
		}
		t2 = R([vbslq_u32(t4[0], t8[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6c3e6fcc4c559bd(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x10 = R([veorq_u32(t0[0], x9[0])]);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<1>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = i6b371e870e33c626(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10: R<1> = R([vcltq_u32(t9[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x12 = i7e397160fb54ee68(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<1> = R([x12[0]]);
		let t12: R<1> = R([veorq_u32(x10[0], t11[0])]);
		let t13 = splat(2246822519u32);
		let t14: R<1> = R([vmulq_u32(t12[0], t13[0])]);
		x10 = R([vbslq_u32(t1[0], t14[0], x10[0])]);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([veorq_u32(x10[0], t16[0])]);
		let t18 = splat(3266489917u32);
		let t19: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		x10 = R([vbslq_u32(t1[0], t19[0], x10[0])]);
		let t20: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x10[0], t22[0])]);
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6c95a7c3fe7bfbf(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x5 = ((x0 as u64) ^ (x1 as u64).wrapping_shl(40u64 as u32)).wrapping_mul(11400714819323198485u64);
	x5 = x5 ^ x3.wrapping_mul(14029467366897019727u64);
	x5 = x5 ^ x5.wrapping_shr(29u64 as u32);
	res = x5.wrapping_shr(32u64 as u32) as u32;
	return res;
}

/// `ic_words`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6dd6dcdac8c3b8a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 * cat_w(t0, Z1);
	let t2 = t1 + splat64(63u64);
	let t3 = splat(64u32);
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t4yl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<1> = R([vld1q_u32(t4xl.as_ptr().add(0))]);
	let t6: R<1> = R([vld1q_u32(t4xh.as_ptr().add(0))]);
	let t7 = cat_w(t5, t6);
	res = t7 + splat64(1u64);
	return res;
}

/// `enc_dict`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if701eb9e5f1a40d5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 8] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12] = [Z1; 3];
	let [mut x4, mut x5, mut x2_48, mut x2_56] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = splat((t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
	x2_12 = splat((t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = splat64((t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned());
	x2_56 = splat64((t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned());
	let t1 = splat(2u32);
	let t2: R<1> = R([vcltq_u32(x1[0], t1[0])]);
	let t3: R<1> = R([vorrq_u32(vdupq_n_u32(if a2 { u32::MAX } else { 0 }), t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let mut t5 = [[0u8; 64]; 8];
		let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
		let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
		let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
		let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
		for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t5[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t6[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t5[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t5[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t5[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t5[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t5[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t5[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t5[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t8[8 + j] as u64) << 32 | t8[j] as u64); (t5[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t9[8 + j] as u64) << 32 | t9[j] as u64); }
		for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	let t10 = splat(1u32);
	let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
	let t12 = cat_w(lo(t11), Z1);
	x3 = i36ce1f07c91d220a(l, lid0, live, t12);
	let t13 = splat64(a0 as u64);
	x4 = if6dd6dcdac8c3b8a(l, lid0, live, t13, x3);
	let t14 = cat_w(lo(x1), Z1);
	let t15 = splat(a3);
	x5 = if6dd6dcdac8c3b8a(l, lid0, live, t14, t15);
	let t16 = x4 + x5;
	let t17 = ge64(t16, splat64(a4));
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let mut t19 = [[0u8; 64]; 8];
		let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
		let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
		let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
		for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t19[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t19[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t19[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t22[8 + j] as u64) << 32 | t22[j] as u64); (t19[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t23[8 + j] as u64) << 32 | t23[j] as u64); }
		for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t24 = [[0u8; 64]; 8];
	let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
	let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
	for j in 0..8 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t24[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t24[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t24[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t24[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t24[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t24[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t24[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t24[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t27[8 + j] as u64) << 32 | t27[j] as u64); (t24[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t28[8 + j] as u64) << 32 | t28[j] as u64); }
	for j in 0..8 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `st_side`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7097213ed0d2a53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7de10d30ee36032(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = idcc264b50ac979e0(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = idb2b372f05ad580c(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	res = x3;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7e9bece56f26c96(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = i71bb1b75f391f696(l, lid0, t1, x0, t2);
	}
}

/// `enc_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8019d6e66fbc845(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: *const u8, x4: R<1>, x5: u32, x6: R<1>, x7: u32, arg5: *const u8) -> R<1> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2 = splat(a0);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(x2[0], t4[0])]);
	let t6 = splat(a1);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(8u32);
	let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
	let t10 = splat(a2);
	let t11 = words1(t9);
	stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(12u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14 = splat(a3);
	let t15 = words1(t13);
	stj_u32(live, t14, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = splat(16u32);
	let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
	let t18 = splat(a4);
	let t19 = words1(t17);
	stj_u32(live, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
	let t20: R<1> = R([vaddq_u32(x2[0], t16[0])]);
	let t21: R<1> = R([vaddq_u32(t20[0], t4[0])]);
	let t22 = words1(t21);
	stj_u32(live, t0, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	let t23 = splat(24u32);
	let t24: R<1> = R([vaddq_u32(x2[0], t23[0])]);
	let t25 = splat64(a5 as u64);
	let t26 = words1(t24);
	stj_u64(live, t25, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
	let t27 = splat(32u32);
	let t28: R<1> = R([vaddq_u32(x2[0], t27[0])]);
	let t29 = splat64(a6 as u64);
	let t30 = words1(t28);
	stj_u64(live, t29, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
	let t31 = splat(40u32);
	let t32: R<1> = R([vaddq_u32(x2[0], t31[0])]);
	let t33 = splat64(a7 as u64);
	let t34 = words1(t32);
	stj_u64(live, t33, |j| (x0 as *mut u8).add(t34[j] as usize * 1));
	let t35 = splat(48u32);
	let t36: R<1> = R([vaddq_u32(x2[0], t35[0])]);
	i2fda202160dbcb07(l, lid0, live, x0, t36, t0, t0, 8u32);
	let t37 = splat(56u32);
	let t38: R<1> = R([vaddq_u32(x2[0], t37[0])]);
	i2fda202160dbcb07(l, lid0, live, x0, t38, t0, t0, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t39 = splat(4294967295u32);
	let t40: R<1> = R([vceqq_u32(x11[0], t39[0])]);
	let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
	{
		let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t41[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], t41[0])]);
	}
	if any(&live) {
		let t43: R<1> = R([vaddq_u32(x2[0], t35[0])]);
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t45[j], t46[j], x9, 8u32);
			}
		} else {
			let t48 = splat(x9);
			i2fda202160dbcb07(l, lid0, live, x0, t43, x11, t48, 8u32);
		}
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t50[j], x9, 0u32, t51[j], x5, t52[j], x7);
			}
		} else {
			let t54 = splat(x9);
			i91c9cea29e1987fd(l, lid0, live, x1, x2, t54, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t56: R<1> = R([vaddq_u32(x2[0], t37[0])]);
			let t57 = splat(8u32.wrapping_mul(x9));
			let t58: R<1> = R([vaddq_u32(x11[0], t57[0])]);
			let t59 = bits(&live);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
				let t61 = core::mem::transmute::<R<1>, [u32; 8]>(t58);
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t60[j], t61[j], x10, 8u32);
				}
			} else {
				let t63 = splat(x10);
				i2fda202160dbcb07(l, lid0, live, x0, t56, t58, t63, 8u32);
			}
			let t64 = bits(&live);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t65[j], x10, 1u32, t66[j], x5, t67[j], x7);
				}
			} else {
				let t69 = splat(x10);
				i91c9cea29e1987fd(l, lid0, live, x1, x2, t69, 1u32, x4, x5, x6, x7);
			}
			let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8061a102af042cd(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `merge_stats_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if80d733d920be1a1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i2e8a740feb0b898f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia88c326129157283(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ib593f34075ff0641(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	let t23 = ia66e7d43388637c2(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	ia10fb468e451b7fb(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `sk_label_slot`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83b8e17a12650f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i39a4a961c3a90a2e(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

