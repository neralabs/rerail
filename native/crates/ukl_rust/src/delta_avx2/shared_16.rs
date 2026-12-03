//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d7f94ac7aa9952b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	if7e9bece56f26c96(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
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
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t31);
			} else {
				t26 = i8662c43f4e55a1aa(l, lid0, t24, t25, x1, x2);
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
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t46 = i22e1dc45614ecf98(l, lid0, t39, t42, t45, x2);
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
					let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 16], R<2>>(t65);
				} else {
					t60 = i87ee83fcd475e0d9(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `intern_hash_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e0ae8cd6d6e8ce2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6_16: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6_16 = (x2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0d692dfd4793cfb8(l, lid0, live, t0.wrapping_add(x6_16 as usize), 24u64);
	return res;
}

/// `wv_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e3cab80d71b48eb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<1>, x5: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x5);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(x0 as *const u8, t9, 1);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let mut t17 = [0u32; 16];
			let mut t18 = t12;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i5198fa1aac9d4476(l, lid0, splat(u32::MAX), x0, ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64, x3, t15[j], t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
				t17[8 + j] = vgetq_lane_u32::<0>(t19[1]);
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t11 = if038dd2411e548cf(l, lid0, t5, x0, x1, x2, x3, x4, t10);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t20: R<2>;
		let t21 = bits(&t6);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), x0, t22[j]);
				let t26: u64 = t25 as u64;
				t23[j] = t26 as u32;
				t23[8 + j] = (t26 >> 32) as u32;
			}
			t20 = core::mem::transmute::<[u32; 16], R<2>>(t23);
		} else {
			let t27 = splat64(x0 as usize as u64);
			t20 = i6b87902b078cd66c(l, lid0, t6, t27, x5);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t20[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `runs_claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e3ec8b09dba24e5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i71bb1b75f391f696(l, lid0, live, t1, x1);
	let t2: R<1> = R([vaddq_u32(x3[0], x1[0])]);
	let t3: R<1> = R([vcgtq_u32(t2[0], x2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6: R<1> = R([vaddq_u32(x3[0], x1[0])]);
		let t7: R<1> = R([vcgtq_u32(x3[0], x2[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			t8 = R([vbslq_u32(t9[0], x3[0], t8[0])]);
		}
		{
			t8 = R([vbslq_u32(t10[0], x2[0], t8[0])]);
		}
		let t11: R<1> = R([vsubq_u32(t6[0], t8[0])]);
		let t12 = i71bb1b75f391f696(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e634edca2e8a489(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32, x3: R<1>) -> R<2> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z1; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t4 = ic446c714f591ebb4(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = R([t4[0]]);
	let t5: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], t2[0])]);
	let t7 = ic446c714f591ebb4(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = R([t7[0]]);
	let t8 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	x9 = R([vshlq_u32(t10[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t11: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t12: R<1> = R([vsubq_u32(x9[0], t11[0])]);
	x10 = idac1e0f63776b4cc(l, lid0, live, t2, t12);
	let t13: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t14 = splat(3u32);
	x11 = R([vandq_u32(t13[0], t14[0])]);
	let t15 = Z1;
	let t16: R<1> = R([vceqq_u32(x11[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		t17 = R([vbslq_u32(t18[0], t15[0], t17[0])]);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21: R<1> = R([vsubq_u32(x11[0], t20[0])]);
		let t22 = splat(2u32);
		let t23: R<1> = R([vmulq_u32(t22[0], t21[0])]);
		let t24: R<1> = R([vaddq_u32(x7[0], t23[0])]);
		let t25: R<1>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
			let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			t25 = idac1e0f63776b4cc(l, lid0, t19, t24, x8);
		}
		let t32 = ic446c714f591ebb4(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<1> = R([t32[0]]);
		t17 = R([vbslq_u32(t19[0], t33[0], t17[0])]);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35: R<1> = R([vmulq_u32(t34[0], x11[0])]);
	let t36: R<1> = R([vaddq_u32(x7[0], t35[0])]);
	let t37 = idac1e0f63776b4cc(l, lid0, live, t36, x8);
	let t38 = ic446c714f591ebb4(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = R([t38[0]]);
	let t39: R<1> = R([vmulq_u32(t34[0], x10[0])]);
	x14 = R([vaddq_u32(x7[0], t39[0])]);
	x15 = R([vandq_u32(x3[0], t9[0])]);
	x16 = 9259542123273814144u64;
	let t40: R<1> = R([x15[0]]);
	x17 = cat_w(t40, Z1) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42: R<1> = R([vcltq_u32(x19[0], x13[0])]);
		t41 = R([vandq_u32(t41[0], t42[0])]);
		if !any(&t41) { break; }
		let t43: R<1> = R([vaddq_u32(x14[0], x19[0])]);
		let t44: R<1>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
		} else {
			t44 = idac1e0f63776b4cc(l, lid0, t41, t43, x8);
		}
		x20 = ic446c714f591ebb4(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = R([vsubq_u32(x13[0], x19[0])]);
		let t60 = splat(8u32);
		let t61: R<1> = R([vcgeq_u32(x23[0], t60[0])]);
		let mut t62 = Z2;
		let t63: R<1> = R([vandq_u32(t41[0], t61[0])]);
		let t64: R<1> = R([vbicq_u32(t41[0], t61[0])]);
		{
			t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], x22[r], t62[r])));
		}
		{
			let t65: R<1> = R([vmulq_u32(t60[0], x23[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
		}
		let t70: R<1>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = core::mem::transmute::<R<2>, [u32; 16]>(t62);
			let mut t73 = [0u32; 8];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i810d938260f55650(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = core::mem::transmute::<[u32; 8], R<1>>(t73);
		} else {
			t70 = i20c3911fd564d54f(l, lid0, t41, t62);
		}
		let t76: R<1> = R([vaddq_u32(x18[0], t70[0])]);
		x18 = R([vbslq_u32(t41[0], t76[0], x18[0])]);
		let t77: R<1> = R([vandq_u32(t41[0], live[0])]);
		x19 = R([vaddq_u32(x19[0], t60[0])]);
	}
	x12 = x18;
	let t78 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<1> = R([vshlq_u32(t78[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t80 = splat(15u32);
	x24 = R([vandq_u32(t79[0], t80[0])]);
	let t81 = splat(1u32);
	let t82: R<1> = R([vsubq_u32(x10[0], t81[0])]);
	let t83: R<1> = R([vmulq_u32(t34[0], t82[0])]);
	let t84: R<1> = R([vaddq_u32(x7[0], t83[0])]);
	let t85 = idac1e0f63776b4cc(l, lid0, live, t84, x8);
	let t86 = ic446c714f591ebb4(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = R([t86[0]]);
	let t87: R<1> = R([vaddq_u32(x14[0], x25[0])]);
	let t88: R<1> = R([vmulq_u32(x12[0], x24[0])]);
	let t89: R<1> = R([vaddq_u32(t87[0], t88[0])]);
	x26 = idac1e0f63776b4cc(l, lid0, live, t89, x8);
	let t90 = ic446c714f591ebb4(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = i021962cfc8765814(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `ix_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e6d90e3415c0d45(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z1; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 112);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 112);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 112);
		let t12: R<1> = R([vcgeq_u32(x3[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 112);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 112);
			let t18: R<1> = R([vsubq_u32(x3[0], t17[0])]);
			let t19: R<1>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t19 = i501176d0a0a78123(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 112);
			let mut t28x = [0u32; 8];
			let mut t28y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t28x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(8 * r), t27[r]); }
			for j in 0..8 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<1> = R([vld1q_u32(t28x.as_ptr().add(0))]);
			x6 = i1f30bd1ec63b4a69(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 112);
			let mut t32x = [0u32; 8];
			let mut t32y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t32x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(8 * r), t31[r]); }
			for j in 0..8 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<1> = R([vld1q_u32(t32x.as_ptr().add(0))]);
			x7 = i1f30bd1ec63b4a69(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t13[0], t34[0])]);
			let t37: R<1> = R([vbicq_u32(t13[0], t34[0])]);
			{
				let t38 = lt64s(x6, x7);
				let t39: R<1> = R([vshrq_n_u32::<31>(t38[0])]);
				t35 = R([vbslq_u32(t36[0], t39[0], t35[0])]);
			}
			{
				let t40: R<1> = R([vcltq_u32(x1[0], x2[0])]);
				let t41: R<1> = R([vshrq_n_u32::<31>(t40[0])]);
				t35 = R([vbslq_u32(t37[0], t41[0], t35[0])]);
			}
			let t42: R<1> = R([vtstq_u32(t35[0], t35[0])]);
			res = R([vbslq_u32(t13[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 112);
			let t45: R<1> = R([vcgeq_u32(x3[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 112);
				let t49 = splat(120u32);
				let t50: R<1> = R([vmulq_u32(x3[0], t49[0])]);
				x8 = R([vaddq_u32(t48[0], t50[0])]);
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 112);
				let t53 = Z1;
				let t54: R<1> = R([vaddq_u32(x8[0], t53[0])]);
				let t55: R<1> = R([t54[0]]);
				let t56 = t52 + cat_w(t55, Z1);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59: R<1> = R([vcltq_u32(t58[0], x9[0])]);
					t57 = R([vandq_u32(t57[0], t59[0])]);
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 112);
					let t62: R<1> = R([x8[0]]);
					let t63 = t61 + cat_w(t62, Z1);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 112);
					let mut t68x = [0u32; 8];
					let mut t68y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t68x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(8 * r), t67[r]); }
					for j in 0..8 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<1> = R([vld1q_u32(t68x.as_ptr().add(0))]);
					x12 = i1f30bd1ec63b4a69(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 112);
					let mut t72x = [0u32; 8];
					let mut t72y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t72x.as_mut_ptr().add(8 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(8 * r), t71[r]); }
					for j in 0..8 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<1> = R([vld1q_u32(t72x.as_ptr().add(0))]);
					x13 = i1f30bd1ec63b4a69(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75: R<1> = R([vandq_u32(t57[0], t74[0])]);
					{
						let t76 = lt64s(x12, x13);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
					}
					let t77: R<1> = R([vandq_u32(t57[0], live[0])]);
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = R([vandq_u32(t57[0], live[0])]);
				}
				let t79: R<1> = R([vandq_u32(t46[0], live[0])]);
				if any(&t79) {
					let t80: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(t79[0], t80[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 112);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 112);
				let t85 = splat(8u32);
				let t86: R<1> = R([vmulq_u32(t85[0], x1[0])]);
				let t87: R<1> = R([vaddq_u32(t84[0], t86[0])]);
				let t88: R<1> = R([t87[0]]);
				let t89 = t82 + cat_w(t88, Z1);
				let t90 = lda_u64(t89, live);
				let t91: R<1> = R([t90[0]]);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 112);
				x14 = R([vandq_u32(t91[0], t93[0])]);
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 112);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 112);
				let t98: R<1> = R([vmulq_u32(t85[0], x2[0])]);
				let t99: R<1> = R([vaddq_u32(t97[0], t98[0])]);
				let t100: R<1> = R([t99[0]]);
				let t101 = t95 + cat_w(t100, Z1);
				let t102 = lda_u64(t101, live);
				let t103: R<1> = R([t102[0]]);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 112);
				x15 = R([vandq_u32(t103[0], t105[0])]);
				let t106: R<1> = R([vcneq_u32(x14[0], x15[0])]);
				let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
				{
					let t108: R<1> = R([vcltq_u32(x14[0], x15[0])]);
					res = R([vbslq_u32(t107[0], t108[0], res[0])]);
					live = R([vbicq_u32(live[0], t107[0])]);
				}
				if any(&live) {
					let t109: R<1> = R([vcltq_u32(x1[0], x2[0])]);
					res = R([vbslq_u32(live[0], t109[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `ic_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ea57dfc800e1234(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(0u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6 = splat(64u32);
		let t7: R<1> = R([vcgeq_u32(x0[0], t6[0])]);
		let mut t8 = Z2;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			let t11 = splat64(!0u64);
			t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t8[r])));
		}
		{
			let t12: R<1> = R([x0[0]]);
			let t13 = shlv64(splat64(1u64), t12);
			let t14 = t13 - splat64(1u64);
			t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], t8[r])));
		}
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t8[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `ft_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5eb6b67aede8ef98(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if5adf496533b22be(l, lid0, live, x0);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2: R<1> = R([vaddq_u32(t1[0], x2[0])]);
	let t3 = splat(4u32);
	let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
	let t5 = splat(384u32);
	res = R([vaddq_u32(t5[0], t4[0])]);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ed71a725af5884e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i468a533547b74c1d(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = i8662c43f4e55a1aa(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i22e1dc45614ecf98(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i87ee83fcd475e0d9(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `gone_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f24ed675e925d7d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `cache_sizes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f4830cc04e63d03(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res = Z1;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = id784ef1eaf21fd18(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `ukl_sg_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f5b605a7e82c285(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i4932fbab06ffa229(l, lid0, live, x0);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f7ddcc6f233f9f8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iccf92246b536d40a(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t3: R<1>;
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), x4.as_mut_ptr() as *const u8);
				t5[j] = t7;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			let t8 = iee711960cdf35c4e(l, lid0, t1, x4.as_mut_ptr() as *const u8);
			t3 = splat(t8);
		}
		x7 = t3;
		let t9 = splat(x6);
		let t10: R<1> = R([vaddq_u32(t9[0], x7[0])]);
		let t11: R<1> = R([vcltq_u32(x1[0], t10[0])]);
		let t12 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t13: R<1> = R([vorrq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t1[0], t13[0])]);
		if any(&t14) {
			let t15 = splat(x6);
			let t16: R<1> = R([vcgeq_u32(x1[0], t15[0])]);
			(*x3) = R([vbslq_u32(t14[0], t16[0], (*x3)[0])]);
			let mut t17 = Z1;
			let t18: R<1> = R([vandq_u32(t14[0], (*x3)[0])]);
			let t19: R<1> = R([vbicq_u32(t14[0], (*x3)[0])]);
			if any(&t18) {
				let t20: R<1>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t25 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), t24);
						t22[j] = t25;
					}
					t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
				} else {
					let t26: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t27 = ie713fe6cb41d6eb5(l, lid0, t18, t26);
					t20 = splat(t27);
				}
				let t28: R<1> = R([vaddq_u32(t20[0], x1[0])]);
				let t29 = splat(x6);
				let t30: R<1> = R([vsubq_u32(t28[0], t29[0])]);
				let t31: R<2>;
				let t32 = bits(&t18);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
					let mut t34 = [0u32; 16];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t37 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), t36, t33[j], 1u32);
						t34[j] = vgetq_lane_u32::<0>(t37[0]);
						t34[8 + j] = vgetq_lane_u32::<0>(t37[1]);
					}
					t31 = core::mem::transmute::<[u32; 16], R<2>>(t34);
				} else {
					let t38: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t39 = splat64(t38 as usize as u64);
					let t40 = splat(1u32);
					t31 = i8662c43f4e55a1aa(l, lid0, t18, t39, t30, t40);
				}
				let t41: R<1> = R([t31[0]]);
				t17 = R([vbslq_u32(t18[0], t41[0], t17[0])]);
			}
			{
				let t42 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t43: R<1> = R([vaddq_u32(t42[0], x1[0])]);
				t17 = R([vbslq_u32(t19[0], t43[0], t17[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t14[0], t17[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			for j in 0..8 { if t44[j] != 0 { res[j] = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t45: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t45) {
			let t46 = splat(x6);
			let t47: R<1> = R([vaddq_u32(t46[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t47[0])]);
			let t48 = iccf92246b536d40a(l, lid0, t45, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			if any(&t45) { core::ptr::copy(t48.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		}
		let t49: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t50 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	res
}

/// `phase_encwords`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f7fff3d3ad101e0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: u32) {
	let mut x14 = [[0u8; 32]; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15] = [Z1; 12];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x3 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t2, 184);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(60u64 as usize) as *const u8, t4, 184);
	let t6: R<1> = R([t5[0]]);
	let t7 = t3 + cat_w(t6, Z1);
	x4 = lda_u32(t7, live);
	let mut t8 = live;
	loop {
		let t9 = bits(&t8);
		if t9.count_ones() <= 2 {
			let mut t10 = t9;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: u32 = t11[j];
				let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t12[j];
				let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t13[j];
				loop {
					if !(x4_j.wrapping_sub(x3_j) > 1u32) { break; }
					x5_j = x3_j.wrapping_add(x4_j).checked_div(2u32).unwrap_or(0);
					if ((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(184))) as usize as u64)) as u64)).wrapping_add(72u64) as *const *const u8).read_unaligned().wrapping_add((((((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(184))) as usize as u64)) as u64)).wrapping_add(72u64)).wrapping_add(60u64) as *const u32).read_unaligned()).wrapping_add(64u32)).wrapping_add((x5_j).wrapping_mul(32u32))).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) <= ((x2).wrapping_add(j as u32))) {
						x3_j = x5_j;
					} else {
						x4_j = x5_j;
					}
				}
				let mut t14 = words1(x3);
				t14[j] = x3_j as u32;
				x3 = regs1(t14);
				let mut t15 = words1(x4);
				t15[j] = x4_j as u32;
				x4 = regs1(t15);
				let mut t16 = words1(x5);
				t16[j] = x5_j as u32;
				x5 = regs1(t16);
			}
			break;
		}
		let t17: R<1> = R([vsubq_u32(x4[0], x3[0])]);
		let t18 = splat(1u32);
		let t19: R<1> = R([vcgtq_u32(t17[0], t18[0])]);
		t8 = R([vandq_u32(t8[0], t19[0])]);
		if !any(&t8) { break; }
		let t20: R<1> = R([vaddq_u32(x3[0], x4[0])]);
		x5 = R([vshlq_u32(t20[0], vdupq_n_s32(-1))]);
		let t21 = ix_on(t8, t1);
		let t22 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t21, 184);
		let t23 = ix_on(t8, t1);
		let t24 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(60u64 as usize) as *const u8, t23, 184);
		let t25 = splat(64u32);
		let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
		let t27 = splat(32u32);
		let t28: R<1> = R([vmulq_u32(x5[0], t27[0])]);
		let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
		let t30 = splat(8u32);
		let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([t31[0]]);
		let t33 = t22 + cat_w(t32, Z1);
		let t34 = lda_u32(t33, t8);
		let t35 = iota(x2);
		let t36: R<1> = R([vcleq_u32(t34[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(t8[0], t36[0])]);
		{
			x3 = R([vbslq_u32(t37[0], x5[0], x3[0])]);
		}
		let t38: R<1> = R([vbicq_u32(t8[0], t36[0])]);
		{
			x4 = R([vbslq_u32(t38[0], x5[0], x4[0])]);
		}
	}
	let t39 = ix_on(live, t1);
	let t40 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(60u64 as usize) as *const u8, t39, 184);
	let t41 = splat(64u32);
	let t42: R<1> = R([vaddq_u32(t40[0], t41[0])]);
	let t43 = splat(32u32);
	let t44: R<1> = R([vmulq_u32(x3[0], t43[0])]);
	x6 = R([vaddq_u32(t42[0], t44[0])]);
	let t45 = ix_on(live, t1);
	let t46 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t45, 184);
	let t47: R<1> = R([x6[0]]);
	let t48 = t46 + cat_w(t47, Z1);
	x7 = lda_u32(t48, live);
	let t49 = ix_on(live, t1);
	let t50 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t49, 184);
	let t51 = splat(12u32);
	let t52: R<1> = R([vaddq_u32(x6[0], t51[0])]);
	let t53: R<1> = R([t52[0]]);
	let t54 = t50 + cat_w(t53, Z1);
	x8 = lda_u32(t54, live);
	let t55 = ix_on(live, t1);
	let t56 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t55, 184);
	let t57 = splat(16u32);
	let t58: R<1> = R([vaddq_u32(x6[0], t57[0])]);
	let t59: R<1> = R([t58[0]]);
	let t60 = t56 + cat_w(t59, Z1);
	x9 = lda_u32(t60, live);
	let t61 = ix_on(live, t1);
	let t62 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t61, 184);
	let t63 = splat(20u32);
	let t64: R<1> = R([vaddq_u32(x6[0], t63[0])]);
	let t65: R<1> = R([t64[0]]);
	let t66 = t62 + cat_w(t65, Z1);
	x10 = lda_u32(t66, live);
	let t67 = ix_on(live, t1);
	let t68 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t67, 184);
	let t69 = splat(24u32);
	let t70: R<1> = R([vaddq_u32(x6[0], t69[0])]);
	let t71: R<1> = R([t70[0]]);
	let t72 = t68 + cat_w(t71, Z1);
	x11 = lda_u32(t72, live);
	let t73 = ix_on(live, t1);
	let t74 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t73, 184);
	let t75 = splat(28u32);
	let t76: R<1> = R([vaddq_u32(x6[0], t75[0])]);
	let t77: R<1> = R([t76[0]]);
	let t78 = t74 + cat_w(t77, Z1);
	x12 = lda_u32(t78, live);
	let t79 = ix_on(live, t1);
	let t80 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t79, 184);
	let t81 = splat(8u32);
	let t82: R<1> = R([vaddq_u32(x6[0], t81[0])]);
	let t83: R<1> = R([t82[0]]);
	let t84 = t80 + cat_w(t83, Z1);
	let t85 = lda_u32(t84, live);
	let t86 = iota(x2);
	x13 = R([vsubq_u32(t86[0], t85[0])]);
	let t87 = splat(1u32);
	let t88: R<1> = R([vceqq_u32(x9[0], t87[0])]);
	let mut t89 = Z1;
	let t90: R<1> = R([vandq_u32(live[0], t88[0])]);
	let t91: R<1> = R([vbicq_u32(live[0], t88[0])]);
	{
		t89 = R([vbslq_u32(t90[0], t0[0], t89[0])]);
	}
	{
		t89 = R([vbslq_u32(t91[0], x10[0], t89[0])]);
	}
	let t92 = splat(2u32);
	let t93: R<1> = R([vceqq_u32(x9[0], t92[0])]);
	let mut t94 = Z1;
	let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
	let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
	{
		t94 = R([vbslq_u32(t95[0], t0[0], t94[0])]);
	}
	{
		t94 = R([vbslq_u32(t96[0], x11[0], t94[0])]);
	}
	let t97 = i8edce1dafe3b507a(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t89, t94, x12);
	let t98 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t98[j] != 0 { core::ptr::copy(((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	let t99: R<1> = R([vceqq_u32(x9[0], t87[0])]);
	let t100: R<1> = R([vandq_u32(live[0], t99[0])]);
	if any(&t100) {
		let t101 = ic6469ea64ed99794(l, lid0, t100, x0b.wrapping_add(72u64 as usize), x0i, x10, x11);
		let t102 = core::mem::transmute::<R<1>, [u32; 8]>(t100);
		for j in 0..8 { if t102[j] != 0 { core::ptr::copy(((t101.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	}
	let t103: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let mut t104 = Z1;
	let t105: R<1> = R([vandq_u32(live[0], t103[0])]);
	let t106: R<1> = R([vbicq_u32(live[0], t103[0])]);
	{
		let t107 = splat(48u32);
		t104 = R([vbslq_u32(t105[0], t107[0], t104[0])]);
	}
	{
		let t108 = splat(56u32);
		t104 = R([vbslq_u32(t106[0], t108[0], t104[0])]);
	}
	let t109: R<1> = R([vaddq_u32(x7[0], t104[0])]);
	let t110 = splat64(x1 as usize as u64);
	x15 = i9b1c3f4b861184ea(l, lid0, live, t110, t109, 8u32);
	let t111: R<1> = R([vceqq_u32(x9[0], t92[0])]);
	let mut t112 = Z1;
	let t113: R<1> = R([vandq_u32(live[0], t111[0])]);
	let t114: R<1> = R([vbicq_u32(live[0], t111[0])]);
	{
		t112 = R([vbslq_u32(t113[0], x11[0], t112[0])]);
	}
	{
		t112 = R([vbslq_u32(t114[0], t0[0], t112[0])]);
	}
	let t115 = i4f8a0dfec85bbcc4(l, lid0, live, x0b, x0i, x1, x7, x14.as_mut_ptr() as *const u8, 0u32, x8, t112, x13);
	let t116: R<1> = R([vmulq_u32(t81[0], x13[0])]);
	let t117: R<1> = R([vaddq_u32(x15[0], t116[0])]);
	let t118 = words1(t117);
	stj_u64(live, t115, |j| (x1 as *mut u8).add(t118[j] as usize * 1));
}

/// `order_fences_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fc8e3d0a6306032(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<1>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(8 * r))));
		} else {
			let mut t14 = Z1;
			if ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
				let t16 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))]);
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x12 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19: u32 = (t11.as_ptr().wrapping_add(80usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t20 = splat(t19);
		let t21 = i4e99dd696fd2ddd3(l, lid0, live, t11.as_ptr(), t12, t20);
		let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add((t11.as_ptr().wrapping_add(124usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
		let t23 = words1(t22);
		stj_u64(live, t21, |j| (x12 as *mut u8).add(t23[j] as usize * 1));
	}
}

/// `rl`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fc9e3d704c246fd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(x2);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], t3[0])]);
	let t6 = splat(384u32);
	let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	res = lda_u32(t9, live);
	return res;
}

/// `cache_is_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fdcc3a4e723e22d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: *const u8) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2: R<1> = R([vcneq_u32(t1[0], x2[0])]);
	let t3 = splat(4u32);
	let t4: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x0 as *const u8, t5, 1);
	let t7 = splat(x3);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(t2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t12 = live;
		loop {
			let t13 = splat(if x5 < x3 { u32::MAX } else { 0 });
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = iedeb92724043aa38(l, lid0, splat(u32::MAX), x0, t16[j], x5);
					t17[j] = t19;
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t14 = i76a13cc84f2dae8f(l, lid0, t12, x0, x1, x5);
			}
			let t20 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21: R<1> = R([vcneq_u32(t14[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t12[0], t21[0])]);
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t22[0], t23[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t24: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5fdf03a2f2800d07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<1>, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = ifaeaa7447b81b56f(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t12[0], x3[0])]);
		let t14 = splat(x4);
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t6[0], t17[0])]);
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = R([vbslq_u32(t4[0], t20[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `px_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6014be497089977a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x0[0])]);
	let t2 = splat(328u32);
	res = R([vaddq_u32(t2[0], t1[0])]);
	return res;
}

/// `merge_rowsout_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60d720b5d60e9d28(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t13 = i05d2dbd38ed457a9(l, lid0, live, t12);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `phase_scan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60e4fcb998168fd8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = splat(u32::MAX);
	x4 = i14e38df6703a19c8(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(28usize) as *const u32).read_unaligned(), (x0.wrapping_add(12usize) as *const u32).read_unaligned(), x1, x2, arg8);
	x5 = i14e38df6703a19c8(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(32usize) as *const u32).read_unaligned(), (x0.wrapping_add(12usize) as *const u32).read_unaligned(), x1, x2, arg8);
	if (((x1) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(x1);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			let t4 = bits(&live);
			if t4 != 0 {
			    let j = 31 - t4.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul((x0.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4)[j]);
			}
			let t5 = bits(&live);
			if t5 != 0 {
			    let j = 31 - t5.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(32usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul((x0.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x5)[j]);
			}
			let t6 = bits(&live);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(0usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4)[j]);
			}
			let t7 = bits(&live);
			if t7 != 0 {
			    let j = 31 - t7.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(4usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x5)[j]);
			}
			let t8 = splat(4u32);
			let t9: R<1> = R([vmulq_u32(t8[0], x4[0])]);
			let t10 = splat((x0.wrapping_add(48usize) as *const u32).read_unaligned());
			let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
			let t12 = words1(t11);
			stj_u32(live, x5, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t12[j] as usize * 1));
		}
	}
}

/// `house_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i611ba8f650014b99(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(16usize), 16u32);
		if ((((((arg2.wrapping_add(144usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(7u32);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(4294967295u32);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(16843009u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(65792u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(394500u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i611fd4470fc4c518(l: &Launch, lid0: u32, k: R<1>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64(11400714819323198485u64);
	let t1 = shr64(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}

/// `enc_choice`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i612216985ae4b04f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = i6ce02311172e468e(l, lid0, live, x0, x1);
	let t1 = i99ba57168d0dc66d(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i6a3b36628f030456(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `enc_form`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i612bc30ef97ed4f9(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z2;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], x1[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = splat(1u32);
		let t4: R<1> = R([vceqq_u32(x0[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t6 = sar64(x1, 18i64 as u32);
			res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t7 = splat(2u32);
			let t8: R<1> = R([vceqq_u32(x0[0], t7[0])]);
			let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
			{
				let t10 = x1 & splat64(x3 as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t10[r], res[r])));
				live = R([vbicq_u32(live[0], t9[0])]);
			}
			if any(&live) {
				let t11 = splat(3u32);
				let t12: R<1> = R([vceqq_u32(x0[0], t11[0])]);
				let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
				{
					let t14 = x1 - x2;
					res = R(core::array::from_fn(|r| vbslq_u32(t13[0], t14[r], res[r])));
					live = R([vbicq_u32(live[0], t13[0])]);
				}
				if any(&live) {
					let t15 = splat(4u32);
					let t16: R<1> = R([vceqq_u32(x0[0], t15[0])]);
					let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
					{
						let t18 = sar64(x1, 18i64 as u32);
						let t19 = sar64(x2, 18i64 as u32);
						let t20 = t18 - t19;
						res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t20[r], res[r])));
						live = R([vbicq_u32(live[0], t17[0])]);
					}
					if any(&live) {
						let t21 = x1 & splat64(x3 as u64);
						let t22 = x2 & splat64(x3 as u64);
						let t23 = t21 - t22;
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6148a07b8f20122b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i4f1e80375c560e64(l, lid0, live, x0, x1, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `consolidate_ranges_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i616e74c1fa308039(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `ukl_clz64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61797481f6227663(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = R([vbslq_u32(vceqzq_u32(x0[1]), vaddq_u32(vclzq_u32(x0[0]), vdupq_n_u32(32)), vclzq_u32(x0[1]))]);
	return res;
}

/// `ukl_stc_window`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61a0e71d612ff442(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = iff8cac079a8055fb(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61ac4058412499c8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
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
	x2_8 = id29635c653196f5d(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = ic4cea1b766a37e5c(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `ukl_tg_sum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6223205258cc3a4b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i82364be371bf28a3(l, lid0, live, x0);
		return res;
	}
	x7 = i82364be371bf28a3(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t8 = words1(x8);
				t8[j] = x8_j as u32;
				x8 = regs1(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
		t4 = R([vandq_u32(t4[0], t11[0])]);
		if !any(&t4) { break; }
		let mut t12: R<1>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z1;
			let t17 = words1(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18: R<1> = R([vaddq_u32(x8[0], t12[0])]);
		x8 = R([vbslq_u32(t4[0], t18[0], x8[0])]);
		let t19: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i82364be371bf28a3(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6254dc6f3fd1a3f8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `delta_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62d8bbccd25488cd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(64usize) as *const u32).read_unaligned() == 809911634u32;
	if t0 {
		t0 = (x0.wrapping_add(68usize) as *const u32).read_unaligned() > 0u32;
	}
	let t1: u32;
	if t0 {
		t1 = (x0.wrapping_add(72usize) as *const u32).read_unaligned();
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `k0_pass_docs_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62fa60536f8b12c6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x22, mut x24] = [Z1; 2];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	let t15 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
	let t16 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z1;
	let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[0])]);
	if any(&t20) {
		let t21: R<2>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = core::mem::transmute::<[u32; 16], R<2>>(t23);
		let t27 = i29dfa8ef7b602867(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t28: R<1>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			let t33 = splat(3u32);
			let t34: R<1> = R([vsubq_u32(t28[0], t33[0])]);
			let t35 = splat(x20);
			let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
			let t37 = ia6b5768d1d484c62(l, lid0, t20, x17, t36);
			let t38: R<2>;
			let t39 = bits(&t20);
			let mut t40 = [0u32; 16];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t43 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
				t40[8 + j] = vgetq_lane_u32::<0>(t43[1]);
			}
			t38 = core::mem::transmute::<[u32; 16], R<2>>(t40);
			let t44: R<1>;
			let t45 = bits(&t20);
			let t46 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t50: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t49, t50, (t46[8 + j] as u64) << 32 | t46[j] as u64);
				t47[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
			x22 = t44;
			let t52 = splat(4294967295u32);
			let t53: R<1> = R([vceqq_u32(x22[0], t52[0])]);
			let mut t54 = Z1;
			let t55: R<1> = R([vandq_u32(t20[0], t53[0])]);
			let t56: R<1> = R([vbicq_u32(t20[0], t53[0])]);
			{
				t54 = R([vbslq_u32(t55[0], t18[0], t54[0])]);
			}
			{
				t54 = R([vbslq_u32(t56[0], x22[0], t54[0])]);
			}
			let t57 = bits(&t20);
			if t57 != 0 {
			    let j = 31 - t57.leading_zeros() as usize;
			    (x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t54)[j]);
			}
			let t58 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t59 = i0f3d26cd9a417fea(l, lid0, arg0, x16, x17, x13);
	x24 = t18;
	x25 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x26 = x9;
	loop {
		let t60 = iota(x26);
		let t61 = splat(x25);
		let t62: R<1> = R([vcltq_u32(t60[0], t61[0])]);
		if !all(&t62) { break; }
		let t63 = ib5666a7e303404ca(l, lid0, splat(u32::MAX), t59.as_ptr(), x26);
		let mut t64 = Z1;
		let t65: R<1> = R([vmvnq_u32(t63[0])]);
		{
			let t66 = splat(1u32);
			t64 = R([vbslq_u32(t63[0], t66[0], t64[0])]);
		}
		{
			t64 = R([vbslq_u32(t65[0], t18[0], t64[0])]);
		}
		x24 = R([vaddq_u32(x24[0], t64[0])]);
		x26 = x26.wrapping_add(x10);
	}
	let mut t67 = live;
	loop {
		let t68 = iota(x26);
		let t69 = splat(x25);
		let t70: R<1> = R([vcltq_u32(t68[0], t69[0])]);
		t67 = R([vandq_u32(t67[0], t70[0])]);
		if !any(&t67) { break; }
		let t71: R<1>;
		let t72 = bits(&t67);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 8];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i98e3ad2f343f8c34(l, lid0, t59.as_ptr(), x26.wrapping_add(j as u32));
				t73[j] = vgetq_lane_u32::<0>(t75[0]);
			}
			t71 = core::mem::transmute::<[u32; 8], R<1>>(t73);
		} else {
			t71 = ib5666a7e303404ca(l, lid0, t67, t59.as_ptr(), x26);
		}
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t67[0], t71[0])]);
		let t78: R<1> = R([vbicq_u32(t67[0], t71[0])]);
		{
			let t79 = splat(1u32);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], t18[0], t76[0])]);
		}
		let t80: R<1> = R([vaddq_u32(x24[0], t76[0])]);
		x24 = R([vbslq_u32(t67[0], t80[0], x24[0])]);
		let t81: R<1> = R([vandq_u32(t67[0], live[0])]);
		x26 = x26.wrapping_add(x10);
	}
	let t82 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t82);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t83: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
		{
			let t85 = bits(&t84);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x24)[j]);
			}
		}
	}
}

/// `semi_change_semi_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i637c6c7e1d66d0e4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id2ecb3c4445ceaac(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id2ecb3c4445ceaac(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6399917cc34b4fba(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_pscan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6403b45b47a5236d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `i128_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i641311186bea05e9(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> [[u8; 16]; 8] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0: R<1> = R([x0[0]]);
	x2 = cat_w(t0, Z1) * x1;
	let t1 = cat_w(lo(x0), Z1);
	let t2 = i71132898cbc0984b(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = cat_w(lo(x0), Z1);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	{
		let t8 = splat64(0u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t4[r])));
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 8];
	let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
	let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x4_8);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64234ed1b34703ba(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i843ec1208e80c34d(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = i0482d33391214f16(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_reaches`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64636761eb6ea6c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = i25f768ffde258994(l, lid0, live, x0, x5);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i7bf2f0baf37b246f(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = i25f768ffde258994(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i7bf2f0baf37b246f(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = i25f768ffde258994(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = ibe35eb0c1eeabde3(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = i25f768ffde258994(l, lid0, live, x0, x7);
						(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = i25f768ffde258994(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = i25f768ffde258994(l, lid0, live, x0, x11);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `order_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i648440efc5569bad(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i5251d5b53e91f8ab(l, lid0, live, t11.as_ptr());
		ifcff0feaf7c64376(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
	}
}

/// `enc_min`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64966da535ac2d9c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e9bf741cfb7e87(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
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
		loop {
			let t20: R<1> = R([vsubq_u32(x7[0], x6[0])]);
			let t21: R<1> = R([vcgtq_u32(t20[0], t7[0])]);
			let t22: R<1> = R([vandq_u32(t21[0], live[0])]);
			if !any(&t22) { break; }
			let t23: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t23[0], vdupq_n_s32(-1))]);
			let t24 = i8975444dc3212fe9(l, lid0, live, x0, x8);
			let t25: R<1> = R([vcleq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], live[0])]);
			if any(&t26) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t27 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t28: R<1> = R([x6[0]]);
		let t29: R<1> = R([x3[0]]);
		let t30 = cat_w(t28, Z1) * cat_w(t29, Z1);
		let t31 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t32 = i800022d4b7c7e079(l, lid0, live, t27, t30, t31);
		res = x5 + t32;
		return res;
	}
	let t33 = splat(3u32);
	let t34: R<1> = R([vceqq_u32(x2[0], t33[0])]);
	let t35: R<1> = R([vandq_u32(t34[0], live[0])]);
	if any(&t35) {
		let t36: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let mut t37 = Z2;
		let t38: R<1> = R([vandq_u32(live[0], t36[0])]);
		let t39: R<1> = R([vbicq_u32(live[0], t36[0])]);
		{
			let t40 = splat64(0u64);
			t37 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], t37[r])));
		}
		if any(&t39) {
			let t41: R<2>;
			let t42 = bits(&t39);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t44 = [0u32; 16];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8);
					let t47: u64 = t46 as usize as u64;
					t44[j] = t47 as u32;
					t44[8 + j] = (t47 >> 32) as u32;
				}
				t41 = core::mem::transmute::<[u32; 16], R<2>>(t44);
			} else {
				t41 = iebac7ddb61a85bb8(l, lid0, t39, x0);
			}
			let t48: R<1> = R([x1[0]]);
			let t49: R<1> = R([x3[0]]);
			let t50 = cat_w(t48, Z1) * cat_w(t49, Z1);
			let t51: R<2>;
			let t52 = bits(&t39);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t54 = [0u32; 16];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t53[j]);
					let t57: u64 = t56;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t51 = core::mem::transmute::<[u32; 16], R<2>>(t54);
			} else {
				t51 = i5ea57dfc800e1234(l, lid0, t39, x3);
			}
			let t58: R<2>;
			let t59 = bits(&t39);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
				let t61 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
				let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
				let mut t63 = [0u32; 16];
				let mut t64 = t59;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, (t61[8 + j] as u64) << 32 | t61[j] as u64, (t62[8 + j] as u64) << 32 | t62[j] as u64);
					let t66: u64 = t65;
					t63[j] = t66 as u32;
					t63[8 + j] = (t66 >> 32) as u32;
				}
				t58 = core::mem::transmute::<[u32; 16], R<2>>(t63);
			} else {
				t58 = i800022d4b7c7e079(l, lid0, t39, t41, t50, t51);
			}
			t37 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t58[r], t37[r])));
		}
		x9 = t37;
		let t67 = x0 + splat64(32u64);
		let t68 = lda_u64(t67, live);
		let t69 = ic6522407b9f492f1(l, lid0, live, x1, t68);
		let t70 = x5 + t69;
		let t71 = x0 + splat64(40u64);
		let t72 = lda_u64(t71, live);
		let t73 = t70 + t72;
		res = t73 + x9;
		return res;
	}
	let t74 = splat(4u32);
	let t75: R<1> = R([vceqq_u32(x2[0], t74[0])]);
	let t76: R<1> = R([vandq_u32(t75[0], live[0])]);
	if any(&t76) {
		x10 = ibb3056cac68f2731(l, lid0, live, x0);
		let t77 = addrs_w(x10, live);
		x11 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
		let t78 = x0 + splat64(16u64);
		let t79 = lda_u32(t78, live);
		let t80 = cat_w(lo(t79), Z1);
		let t81 = if6dd6dcdac8c3b8a(l, lid0, live, t80, x3);
		x12 = t81 * splat64(64u64);
		let t82: R<1> = R([x11[0]]);
		let t83: R<1> = R([x3[0]]);
		let t84 = cat_w(t82, Z1) * cat_w(t83, Z1);
		let t85 = i5ea57dfc800e1234(l, lid0, live, x3);
		x13 = i800022d4b7c7e079(l, lid0, live, x10, t84, t85);
		let t86: R<1> = R([x11[0]]);
		let t87: R<1> = R([x4[0]]);
		let t88 = cat_w(t86, Z1) * cat_w(t87, Z1);
		let t89 = x12 + t88;
		let t90 = i5ea57dfc800e1234(l, lid0, live, x4);
		x14 = i800022d4b7c7e079(l, lid0, live, x10, t89, t90);
		let t91 = splat(127u32);
		x15 = R([vandq_u32(x14[0], t91[0])]);
		let t92 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t93 = shr64(x14, 7u64 as u32);
		let t94: R<1> = R([vandq_u32(x1[0], t91[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96: R<1> = R([x15[0]]);
		let t97 = cat_w(t95, Z1) * cat_w(t96, Z1);
		let t98 = t93 + t97;
		let t99 = i5ea57dfc800e1234(l, lid0, live, x15);
		x16 = i800022d4b7c7e079(l, lid0, live, t92, t98, t99);
		let t100 = x5 + x13;
		res = t100 + x16;
		return res;
	}
	let t101 = iebac7ddb61a85bb8(l, lid0, live, x0);
	let t102: R<1> = R([x1[0]]);
	let t103: R<1> = R([x4[0]]);
	let t104 = cat_w(t102, Z1) * cat_w(t103, Z1);
	let t105 = i5ea57dfc800e1234(l, lid0, live, x4);
	x17 = i800022d4b7c7e079(l, lid0, live, t101, t104, t105);
	let t106 = ibb3056cac68f2731(l, lid0, live, x0);
	let t107: R<1> = R([x3[0]]);
	let t108 = x17 * cat_w(t107, Z1);
	let t109 = i5ea57dfc800e1234(l, lid0, live, x3);
	let t110 = i800022d4b7c7e079(l, lid0, live, t106, t108, t109);
	res = x5 + t110;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i651eefa97f099607(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let mut x3_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t9[j];
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t11[j];
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((x6_j) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u32);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t12 = words1(x4);
				t12[j] = x4_j as u32;
				x4 = regs1(t12);
				let mut t13 = words1(x5);
				t13[j] = x5_j as u32;
				x5 = regs1(t13);
				let mut t14 = words1(x6);
				t14[j] = x6_j as u32;
				x6 = regs1(t14);
			}
			break;
		}
		let t15: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		t4 = R([vandq_u32(t4[0], t15[0])]);
		if !any(&t4) { break; }
		let t16: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t16[0], vdupq_n_s32(-1))]);
		let t17: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t18: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t19 = cat_w(t17, t18);
		let t20 = x3 + t19;
		let t21 = lda_u32(t20, t4);
		let t22: R<1> = R([vcltq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([vandq_u32(t4[0], t22[0])]);
		{
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
			x4 = R([vbslq_u32(t23[0], t25[0], x4[0])]);
		}
		let t26: R<1> = R([vbicq_u32(t4[0], t22[0])]);
		{
			x5 = R([vbslq_u32(t26[0], x6[0], x5[0])]);
		}
	}
	let t27: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t28: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t29: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t30 = cat_w(t28, t29);
	let t31 = x3 + t30;
	let t32 = lda_u32(t31, live);
	let t33: R<1> = R([vceqq_u32(t32[0], x1[0])]);
	let t34: R<1> = R([vandq_u32(t27[0], t33[0])]);
	let mut t35 = Z2;
	let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
	let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
	{
		let t38: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = x3 + t40;
		t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t41[r], t35[r])));
	}
	{
		let t42 = splat64(0u64);
		t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t42[r], t35[r])));
	}
	res = t35;
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65225fd7f82dc69b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i88e5986025fa4661(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `fx_lo`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e6620f433241a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_label_slot`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6530994c99f3902c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = splat(x2);
	x3 = R([vandq_u32(t1[0], t2[0])]);
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: i64 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words1(x3);
				t9[j] = x3_j as u32;
				x3 = regs1(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = ix_on(t3, x3);
		let t14 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t13, 16);
		let t15 = ne64(t14, x1);
		let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
		t3 = R([vandq_u32(t3[0], t16[0])]);
		if !any(&t3) { break; }
		let t17 = splat(1u32);
		let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
		let t19 = splat(x2);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		x3 = R([vbslq_u32(t3[0], t20[0], x3[0])]);
	}
	res = x3;
	return res;
}

/// `delta_sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6531413071c4047c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1 as u64);
	let t1 = lda_u32(t0, live);
	let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x2[0], t3[0])]);
	}
	{
		let t6 = Z1;
		t3 = R([vbslq_u32(t5[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `wv_px_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6557885f8ded1b3a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: R<1>) -> R<1> {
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
			let t29: R<1> = R([vceqq_u32(t24[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t18[0], t29[0])]);
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t33 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t34: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t35 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t36 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

