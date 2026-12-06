//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_known_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i520f3b4e29864296(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let t3 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t5 = [0u32; 8];
			let mut t6 = t2;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8, t4[j]);
				t5[j] = t7;
			}
			t1 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			t1 = i6b371e870e33c626(l, lid0, t0, x0, x1);
		}
		let t8 = splat(x3);
		let t9: R<1> = R([vcltq_u32(t8[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t9[0])]);
		if !any(&t0) { break; }
		let t10: R<1>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t12[j], x3);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = splat(x3);
			t10 = i76407ef7fb0397e1(l, lid0, t0, x1, t16);
		}
		let t17: R<1>;
		let t18 = bits(&t0);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = if t23 { u32::MAX } else { 0 };
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t17 = i8923314ba697ade8(l, lid0, t0, x0, t10);
		}
		let t24: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t25 = splat(1u32.wrapping_shl(x3 as u32));
			let t26: R<1> = R([vorrq_u32(x2[0], t25[0])]);
			x2 = R([vbslq_u32(t24[0], t26[0], x2[0])]);
		}
		let t27: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t28 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `enc_row`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5214bf92d9ec2f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(184usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(80usize).wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(a2.wrapping_add(x1).wrapping_mul(a3).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned().checked_rem(a3).unwrap_or(0);
	return res;
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524dbc1ccc23b93c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z1; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = R([x4[0]]);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = R([t0[0]]);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = R([vmulq_u32(x7[0], t1[0])]);
	x9 = R([veorq_u32(x5[0], x8[0])]);
	x10 = R([vshlq_u32(x9[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x11 = R([veorq_u32(x9[0], x10[0])]);
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = R([vmulq_u32(x11[0], t2[0])]);
	x13 = R([vshlq_u32(x12[0], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))]);
	x14 = R([veorq_u32(x12[0], x13[0])]);
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = R([vmulq_u32(x14[0], t3[0])]);
	x16 = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x17 = R([veorq_u32(x15[0], x16[0])]);
	let t4 = splat(668265263u32);
	x18 = R([vmulq_u32(x17[0], t4[0])]);
	x19 = R([vshlq_u32(x18[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	x20 = R([veorq_u32(x18[0], x19[0])]);
	x21 = cat_w(lo(x17), Z1);
	x22 = cat_w(lo(x20), Z1);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `ord_a1`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5251d5b53e91f8ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i526ae23348b3e03e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
	res = x6_44;
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i528d0ba5eb22eeb9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i97dca44da4d3ad58(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i8606449c724b172b(l, lid0, t2, x0, x3);
		let t5 = i4e0b300a0bb2f78c(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52b83bc22b9b69be(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i6d22a049d1667427(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 31])), x1);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], t1[0])]);
	let t4 = splat(336u32);
	let t5: R<1> = R([vaddq_u32(t4[0], t3[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = (*x0)[3] + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52e2ee69e4207cd0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `wv_own_set_chain`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52f5e057e1108c9d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(40usize).wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, a0, a1, 0u32);
	x1 = (a0.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = iee1d838fefbc5380(l, lid0, live, a2, x1);
	let t2: u32 = (a2.wrapping_add((t1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x2 = i6c26bb9a131a7cc4(l, lid0, live, a2, x1, t2);
	let t3 = ic848a1b9e59e9e96(l, lid0, live, a2, x2);
	let mut t4: bool = t3 != 6u32;
	if !t4 {
		t4 = if0ed75b927b07bcc(l, lid0, live, a2, x2);
	}
	if t4 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t5 = i45f0b33370fd0a0b(l, lid0, live, a2, x2);
	x3 = i0eef5517b0747716(l, lid0, live, a3, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		t8 = R([vbslq_u32(t9[0], t6[0], t8[0])]);
	}
	if any(&t10) {
		let t11: R<1>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(40usize), t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			let t17 = splat64(a3 as usize as u64);
			t11 = i0634ea037a392563(l, lid0, t10, t17, x0.wrapping_add(40usize), x3);
		}
		t8 = R([vbslq_u32(t10[0], t11[0], t8[0])]);
	}
	x4 = t8;
	let t18: R<1> = R([vcneq_u32(x4[0], t6[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	let mut t20: R<1> = t18;
	if any(&t19) {
		let t21 = splat(a4.wrapping_mul(8u32));
		let t22: R<1> = R([vaddq_u32(t21[0], x4[0])]);
		let t23: R<1>;
		let t24 = bits(&t19);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), a3, t25[j]);
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t23 = core::mem::transmute::<[u32; 8], R<1>>(t26);
		} else {
			let t29 = splat64(a3 as usize as u64);
			t23 = i34384edc517d1117(l, lid0, t19, t29, t22);
		}
		t20 = R([vbslq_u32(t19[0], t23[0], t20[0])]);
	}
	res = t20;
	return res;
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53125de833df590d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i6f740536c8e71488(l, lid0, live, t4, x1);
}

/// `consolidate_ranges_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i532640195bdb3c78(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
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

/// `wv_cemit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i532a60f8ab4a721f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<2>, x8: R<1>, mut x9: R<1>) -> R<1> {
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(x3) {
		res = i44f6a453d4a45f6f(l, lid0, live, x0b, x0i, x1, x4, x5, x7, x8, x9);
		return res;
	}
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = i6b371e870e33c626(l, lid0, live, t2, x1);
	let t4 = splat(1u32);
	x10 = R([vsubq_u32(t3[0], t4[0])]);
	let t5 = iae2fae007774fa78(l, lid0, live, x0b, x0i, x1, x10);
	let t6: R<1> = R([vmvnq_u32(t5[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 120);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 120);
		let t13 = ica9710b0a36b9977(l, lid0, t7, t10, t12, x2, x6, x4, x10);
		let t14 = i8cc62e1a59624979(l, lid0, t7, x0b, x0i, x1, x10);
		let t15 = eq64(t13, t14);
		t8 = R([vbslq_u32(t7[0], t15[0], t8[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t16) {
		let t17: R<1>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t25 = [0u32; 8];
			let mut t26 = t18;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t19[j], t20[j], t21[j] as i32, ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t24[j]);
				t25[j] = t27;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t17 = i44f6a453d4a45f6f(l, lid0, t16, x0b, x0i, x1, x4, x5, x7, x8, x9);
		}
		x9 = R([vbslq_u32(t16[0], t17[0], x9[0])]);
	}
	let t28 = iefb9e84258b50d7d(l, lid0, live, x0b, x0i, x1);
	let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
	let mut t30: R<1> = t28;
	if any(&t29) {
		let t31: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x5[0])))]);
		let t32: R<1>;
		let t33 = bits(&t29);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t34[j], 2u32, t35[j] as i32);
				t36[j] = t38;
			}
			t32 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			let t39 = splat(2u32);
			t32 = i4761ca19c80b7dfd(l, lid0, t29, x0b, x0i, x2, t39, t31);
		}
		let t40 = ice39c35870a31b23(l, lid0, t29, x0b, x0i, x1, x2, t32, x6, x4);
		let t41: R<1> = R([vmvnq_u32(t40[0])]);
		t30 = R([vbslq_u32(t29[0], t41[0], t30[0])]);
	}
	let t42: R<1> = R([vandq_u32(live[0], t30[0])]);
	if any(&t42) {
		let t43 = splat(1073741824u32);
		let t44: R<1> = R([vorrq_u32(x4[0], t43[0])]);
		let t45: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x5[0])))]);
		let t46: R<1>;
		let t47 = bits(&t42);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
			let t51 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t54 = [0u32; 8];
			let mut t55 = t47;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t48[j], t49[j], t50[j] as i32, ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
				t54[j] = t56;
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t54);
		} else {
			t46 = i44f6a453d4a45f6f(l, lid0, t42, x0b, x0i, x1, t44, t45, x7, x8, x9);
		}
		x9 = R([vbslq_u32(t42[0], t46[0], x9[0])]);
	}
	res = x9;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5348256fe4a97a49(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 120);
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
		let t16 = i4bbae0682ccf7f5b(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 120);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 120);
			let t24 = i726eb9c947aab882(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i40203ab05b57a920(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_retract_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i534e0fc25b3b7e31(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iabf9c24c955fa955(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iabf9c24c955fa955(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `probe_open_within`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i534f3298fc56fd59(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(48usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x1 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 17];
	let mut x15 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(184usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
	x3 = Z1;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2: R<1> = R([vcltq_u32(x3[0], t1[0])]);
		let t3 = splat(a0);
		let t4: R<1> = R([vcltq_u32(x3[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(t2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		let mut t7: R<1> = t5;
		if any(&t6) {
			let t8 = ix_on(t6, x3);
			let t9 = ld_u8(a1 as *const u8, t8, 1);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t13 = [0u32; 8];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t12[j]);
					t13[j] = t15;
				}
				t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
			} else {
				let t16 = splat64(x0 as usize as u64);
				t10 = i046cb95311d890c8(l, lid0, t6, t16, x3);
			}
			let t17: R<1> = R([vceqq_u32(t9[0], t10[0])]);
			t7 = R([vbslq_u32(t6[0], t17[0], t7[0])]);
		}
		t0 = R([vandq_u32(t0[0], t7[0])]);
		if !any(&t0) { break; }
		let t18 = x3;
		x3 = R([vsubq_u32(x3[0], t0[0])]);
	}
	let t19 = splat(x2);
	let t20: R<1> = R([vceqq_u32(x3[0], t19[0])]);
	let t21 = splat(if x2 < a0 { u32::MAX } else { 0 });
	let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
	let t23 = splat(if ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as u32) == (x0.wrapping_add(184usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
	let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		x4 = splat(a2);
		let t26 = splat(a3);
		x5 = t26;
		let mut t27 = t25;
		loop {
			let t28: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			let t29: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x6 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			let t30 = splat64(x0 as usize as u64);
			let t31 = splat(x2);
			let t32 = idfc4a587615c9eb8(l, lid0, t27, t30, x1, x6, t31);
			let t33 = splat(0i32 as u32);
			let t34: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t32[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t35: R<1> = R([vandq_u32(t27[0], t34[0])]);
			{
				let t36 = splat(1u32);
				let t37: R<1> = R([vaddq_u32(x6[0], t36[0])]);
				x4 = R([vbslq_u32(t35[0], t37[0], x4[0])]);
			}
			let t38: R<1> = R([vbicq_u32(t27[0], t34[0])]);
			{
				x5 = R([vbslq_u32(t38[0], x6[0], x5[0])]);
			}
		}
		x7 = x4;
		x5 = t26;
		let mut t39 = t25;
		loop {
			let t40: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t39 = R([vandq_u32(t39[0], t40[0])]);
			if !any(&t39) { break; }
			let t41: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x8 = R([vshlq_u32(t41[0], vdupq_n_s32(-1))]);
			let t42 = splat64(x0 as usize as u64);
			let t43 = splat(x2);
			let t44 = idfc4a587615c9eb8(l, lid0, t39, t42, x1, x8, t43);
			let t45 = splat(0i32 as u32);
			let t46: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t45[0]))]);
			let t47: R<1> = R([vandq_u32(t39[0], t46[0])]);
			{
				let t48 = splat(1u32);
				let t49: R<1> = R([vaddq_u32(x8[0], t48[0])]);
				x4 = R([vbslq_u32(t47[0], t49[0], x4[0])]);
			}
			let t50: R<1> = R([vbicq_u32(t39[0], t46[0])]);
			{
				x5 = R([vbslq_u32(t50[0], x8[0], x5[0])]);
			}
		}
		x9 = x4;
		x4 = x7;
		x5 = x9;
		let mut t51 = t25;
		loop {
			let t52: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t51 = R([vandq_u32(t51[0], t52[0])]);
			if !any(&t51) { break; }
			let t53: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x10 = R([vshlq_u32(t53[0], vdupq_n_s32(-1))]);
			let t54 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t55 = i5ed71a725af5884e(l, lid0, t51, x1, x10, t54);
			let t56 = lt64s(t55, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
			let t57: R<1> = R([vandq_u32(t51[0], t56[0])]);
			{
				let t58 = splat(1u32);
				let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
				x4 = R([vbslq_u32(t57[0], t59[0], x4[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t51[0], t56[0])]);
			{
				x5 = R([vbslq_u32(t60[0], x10[0], x5[0])]);
			}
		}
		x11 = x4;
		x5 = x9;
		let mut t61 = t25;
		loop {
			let t62: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t61 = R([vandq_u32(t61[0], t62[0])]);
			if !any(&t61) { break; }
			let t63: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x12 = R([vshlq_u32(t63[0], vdupq_n_s32(-1))]);
			let t64 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t65 = i5ed71a725af5884e(l, lid0, t61, x1, x12, t64);
			let t66 = ge64s(splat64((x0.wrapping_add(200usize) as *const i64).read_unaligned() as u64), t65);
			let t67: R<1> = R([vandq_u32(t61[0], t66[0])]);
			{
				let t68 = splat(1u32);
				let t69: R<1> = R([vaddq_u32(x12[0], t68[0])]);
				x4 = R([vbslq_u32(t67[0], t69[0], x4[0])]);
			}
			let t70: R<1> = R([vbicq_u32(t61[0], t66[0])]);
			{
				x5 = R([vbslq_u32(t70[0], x12[0], x5[0])]);
			}
		}
		if any(&t25) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32); }
		if any(&t25) { (x0.wrapping_add(168usize) as *mut u32).write_unaligned(x2); }
		let t71 = bits(&t25);
		if t71 != 0 {
		    let j = 31 - t71.leading_zeros() as usize;
		    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x11)[j]);
		}
		let t72 = bits(&t25);
		if t72 != 0 {
		    let j = 31 - t72.leading_zeros() as usize;
		    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4)[j]);
		}
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t25[0], t73[0], res[0])]);
		live = R([vbicq_u32(live[0], t25[0])]);
	}
	if any(&live) {
		x13 = 0u32;
		let t74: R<1>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let mut t76 = [0u32; 8];
			let mut t77 = t75;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = id58af15ebada9a13(l, lid0, splat(u32::MAX), x1);
				t76[j] = t78;
			}
			t74 = core::mem::transmute::<[u32; 8], R<1>>(t76);
		} else {
			let t79 = id58af15ebada9a13(l, lid0, live, x1);
			t74 = splat(t79);
		}
		x14 = t74;
		let mut t80 = live;
		loop {
			let t81 = splat(x13);
			let t82: R<1> = R([vcltq_u32(t81[0], x14[0])]);
			t80 = R([vandq_u32(t80[0], t82[0])]);
			if !any(&t80) { break; }
			let mut t83 = Z1;
			let t84: R<2>;
			let t85 = bits(&t80);
			if t85.count_ones() <= 2 {
				let mut t86 = [0u32; 16];
				let mut t87 = t85;
				while t87 != 0 {
					let j = t87.trailing_zeros() as usize;
					t87 &= t87 - 1;
					let t88 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), x1, x13);
					let t89: u64 = t88 as usize as u64;
					t86[j] = t89 as u32;
					t86[8 + j] = (t89 >> 32) as u32;
				}
				t84 = core::mem::transmute::<[u32; 16], R<2>>(t86);
			} else {
				let t90 = i2c591d154bbbacce(l, lid0, t80, x1, x13);
				t84 = splat64(t90 as usize as u64);
			}
			x15 = t84;
			let t91 = addrs_w(x15, t80);
			let t92 = x15 + splat64(4u64);
			let t93: [usize; 8] = core::array::from_fn(|j| t91[j].wrapping_add(4u64 as u64 as usize));
			let t94 = ldj_u32(|j| (t93[j] as *const u8) as *const u8);
			let t95 = splat(2u32);
			let t96: R<1> = R([vceqq_u32(t94[0], t95[0])]);
			let t97 = x15 + splat64(0u64);
			let t98: [usize; 8] = core::array::from_fn(|j| t91[j].wrapping_add(0u64 as u64 as usize));
			let t99 = ldj_u32(|j| (t98[j] as *const u8) as *const u8);
			let t100 = splat(x2);
			let t101: R<1> = R([vcgtq_u32(t99[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(t96[0], t101[0])]);
			let t103: R<1> = R([vandq_u32(t80[0], t102[0])]);
			let mut t104: R<1> = t102;
			if any(&t103) {
				let t105: R<1>;
				let t106 = bits(&t103);
				if t106.count_ones() <= 2 {
					let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
					let mut t108 = [0u32; 8];
					let mut t109 = t106;
					while t109 != 0 {
						let j = t109.trailing_zeros() as usize;
						t109 &= t109 - 1;
						let t110 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, x2);
						t108[j] = t110;
					}
					t105 = core::mem::transmute::<[u32; 8], R<1>>(t108);
				} else {
					let t111 = splat(x2);
					t105 = i71630803d8011a34(l, lid0, t103, x15, t111);
				}
				let t112 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
				let t113: R<1> = R([vceqq_u32(t105[0], t112[0])]);
				t104 = R([vbslq_u32(t103[0], t113[0], t104[0])]);
			}
			x16 = t104;
			x17 = 0u32;
			let mut t114 = t80;
			loop {
				let t115: R<1> = R([vandq_u32(vdupq_n_u32(if x17 < x2 { u32::MAX } else { 0 }), x16[0])]);
				t114 = R([vandq_u32(t114[0], t115[0])]);
				if !any(&t114) { break; }
				let t116: R<1>;
				let t117 = bits(&t114);
				if t117.count_ones() <= 2 {
					let t118 = core::mem::transmute::<R<2>, [u32; 16]>(x15);
					let mut t119 = [0u32; 8];
					let mut t120 = t117;
					while t120 != 0 {
						let j = t120.trailing_zeros() as usize;
						t120 &= t120 - 1;
						let t121 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t118[8 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, x17);
						t119[j] = t121;
					}
					t116 = core::mem::transmute::<[u32; 8], R<1>>(t119);
				} else {
					let t122 = splat(x17);
					t116 = i71630803d8011a34(l, lid0, t114, x15, t122);
				}
				let t123: R<1>;
				let t124 = bits(&t114);
				if t124.count_ones() <= 2 {
					let mut t125 = [0u32; 8];
					let mut t126 = t124;
					while t126 != 0 {
						let j = t126.trailing_zeros() as usize;
						t126 &= t126 - 1;
						let t127 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x17);
						t125[j] = t127;
					}
					t123 = core::mem::transmute::<[u32; 8], R<1>>(t125);
				} else {
					let t128 = ia5c16cbc3ac1a6ed(l, lid0, t114, x0, x17);
					t123 = splat(t128);
				}
				let t129: R<1> = R([vceqq_u32(t116[0], t123[0])]);
				x16 = R([vbslq_u32(t114[0], t129[0], x16[0])]);
				let t130: R<1> = R([vandq_u32(t114[0], live[0])]);
				let t131 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			let t132: R<1> = R([vmvnq_u32(x16[0])]);
			let t133: R<1> = R([vandq_u32(t80[0], t132[0])]);
			if any(&t133) {
				t83 = R([vorrq_u32(t83[0], t133[0])]);
			}
			let t134: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t83[0])]);
			if any(&t134) {
				if any(&t134) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
				if ((x2) != (0u32)) {
					let t135 = splat64(x0 as usize as u64);
					i2bf616801962a084(l, lid0, t134, t135, x15);
				} else {
					x18 = a4;
					let t136 = x15 - splat64((x18 as usize as i64) as u64);
					let t137: u64 = 1i64 as u64;
					let t138 = splat(t137 as u32);
					let t139 = splat((t137 >> 32) as u32);
					let (mut t140xl, mut t140xh, mut t140yl, mut t140yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t140xl.as_mut_ptr().add(0), t136[0]); vst1q_u32(t140xh.as_mut_ptr().add(0), t136[1]); vst1q_u32(t140yl.as_mut_ptr().add(0), t138[0]); vst1q_u32(t140yh.as_mut_ptr().add(0), t139[0]);
					for j in 0..8 { let q = (((t140xh[j] as u64) << 32 | t140xl[j] as u64) as i64).checked_div(((t140yh[j] as u64) << 32 | t140yl[j] as u64) as i64).unwrap_or(0) as u64; t140xl[j] = q as u32; t140xh[j] = (q >> 32) as u32; }
					let t141: R<1> = R([vld1q_u32(t140xl.as_ptr().add(0))]);
					let t142: R<1> = R([vld1q_u32(t140xh.as_ptr().add(0))]);
					let t143 = cat_w(t141, t142);
					x19 = R([t143[0]]);
					let t144 = splat(40u32);
					let t145: R<1> = R([vaddq_u32(x19[0], t144[0])]);
					let t146: R<1>;
					let t147 = bits(&t134);
					if t147.count_ones() <= 2 {
						let t148 = core::mem::transmute::<R<1>, [u32; 8]>(t145);
						let mut t149 = [0u32; 8];
						let mut t150 = t147;
						while t150 != 0 {
							let j = t150.trailing_zeros() as usize;
							t150 &= t150 - 1;
							let t151 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x18, t148[j], 4u32);
							t149[j] = t151;
						}
						t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
					} else {
						let t152 = splat64(x18 as usize as u64);
						t146 = i9b1c3f4b861184ea(l, lid0, t134, t152, t145, 4u32);
					}
					let t153 = bits(&t134);
					if t153 != 0 {
					    let j = 31 - t153.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t146)[j]);
					}
					if any(&t134) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32); }
					let t154: R<1> = R([vaddq_u32(x19[0], t144[0])]);
					let t155: R<1>;
					let t156 = bits(&t134);
					if t156.count_ones() <= 2 {
						let t157 = core::mem::transmute::<R<1>, [u32; 8]>(t154);
						let mut t158 = [0u32; 8];
						let mut t159 = t156;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x18, t157[j]);
							t158[j] = t160;
						}
						t155 = core::mem::transmute::<[u32; 8], R<1>>(t158);
					} else {
						let t161 = splat64(x18 as usize as u64);
						t155 = ia794f45399d118eb(l, lid0, t134, t161, t154);
					}
					let t162 = bits(&t134);
					if t162 != 0 {
					    let j = 31 - t162.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t155)[j]);
					}
				}
				x20 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
				x21 = splat((x0.wrapping_add(164usize) as *const u32).read_unaligned());
				x22 = (x0.wrapping_add(164usize) as *const u32).read_unaligned();
				let mut t163 = t134;
				loop {
					let t164: R<1> = R([vcltq_u32(x20[0], x21[0])]);
					t163 = R([vandq_u32(t163[0], t164[0])]);
					if !any(&t163) { break; }
					let t165: R<1> = R([vaddq_u32(x20[0], x21[0])]);
					x23 = R([vshlq_u32(t165[0], vdupq_n_s32(-1))]);
					let t166: R<1>;
					let t167 = bits(&t163);
					if t167.count_ones() <= 2 {
						let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
						let mut t169 = [0u32; 8];
						let mut t170 = t167;
						while t170 != 0 {
							let j = t170.trailing_zeros() as usize;
							t170 &= t170 - 1;
							let t171 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, t168[j]);
							t169[j] = t171;
						}
						t166 = core::mem::transmute::<[u32; 8], R<1>>(t169);
					} else {
						let t172 = splat64(x0 as usize as u64);
						t166 = i6f93f05bd9060bb2(l, lid0, t163, t172, x23);
					}
					let t173 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t174 = i5ed71a725af5884e(l, lid0, t163, x1, t166, t173);
					let t175 = lt64s(t174, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
					let t176: R<1> = R([vandq_u32(t163[0], t175[0])]);
					{
						let t177 = splat(1u32);
						let t178: R<1> = R([vaddq_u32(x23[0], t177[0])]);
						x20 = R([vbslq_u32(t176[0], t178[0], x20[0])]);
					}
					let t179: R<1> = R([vbicq_u32(t163[0], t175[0])]);
					{
						x21 = R([vbslq_u32(t179[0], x23[0], x21[0])]);
					}
				}
				let t180 = bits(&t134);
				if t180 != 0 {
				    let j = 31 - t180.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x20)[j]);
				}
				x21 = splat(x22);
				let mut t181 = t134;
				loop {
					let t182: R<1> = R([vcltq_u32(x20[0], x21[0])]);
					t181 = R([vandq_u32(t181[0], t182[0])]);
					if !any(&t181) { break; }
					let t183: R<1> = R([vaddq_u32(x20[0], x21[0])]);
					x24 = R([vshlq_u32(t183[0], vdupq_n_s32(-1))]);
					let t184: R<1>;
					let t185 = bits(&t181);
					if t185.count_ones() <= 2 {
						let t186 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let mut t187 = [0u32; 8];
						let mut t188 = t185;
						while t188 != 0 {
							let j = t188.trailing_zeros() as usize;
							t188 &= t188 - 1;
							let t189 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, t186[j]);
							t187[j] = t189;
						}
						t184 = core::mem::transmute::<[u32; 8], R<1>>(t187);
					} else {
						let t190 = splat64(x0 as usize as u64);
						t184 = i6f93f05bd9060bb2(l, lid0, t181, t190, x24);
					}
					let t191 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t192 = i5ed71a725af5884e(l, lid0, t181, x1, t184, t191);
					let t193 = ge64s(splat64((x0.wrapping_add(200usize) as *const i64).read_unaligned() as u64), t192);
					let t194: R<1> = R([vandq_u32(t181[0], t193[0])]);
					{
						let t195 = splat(1u32);
						let t196: R<1> = R([vaddq_u32(x24[0], t195[0])]);
						x20 = R([vbslq_u32(t194[0], t196[0], x20[0])]);
					}
					let t197: R<1> = R([vbicq_u32(t181[0], t193[0])]);
					{
						x21 = R([vbslq_u32(t197[0], x24[0], x21[0])]);
					}
				}
				let t198 = bits(&t134);
				if t198 != 0 {
				    let j = 31 - t198.leading_zeros() as usize;
				    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x20)[j]);
				}
				let t199 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t134[0], t199[0], res[0])]);
				live = R([vbicq_u32(live[0], t134[0])]);
			}
			let t200: R<1> = R([vandq_u32(t80[0], live[0])]);
			let t201 = x13;
			x13 = x13.wrapping_add(1u32);
			t80 = R([vandq_u32(t80[0], live[0])]);
		}
		if any(&live) {
			let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t202[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ic_lower_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5383e6322176828e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = i2e9b44fd035b876b(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x4 = R([vshlq_u32(t2[0], vdupq_n_s32(-1))]);
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			t3 = i2cab3e7538638aa3(l, lid0, t0, x0, x4);
		}
		let t11 = lt64s(t3, x1);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(1u32);
			let t14: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			x2 = R([vbslq_u32(t12[0], t14[0], x2[0])]);
		}
		let t15: R<1> = R([vbicq_u32(t0[0], t11[0])]);
		{
			x3 = R([vbslq_u32(t15[0], x4[0], x3[0])]);
		}
	}
	res = x2;
	return res;
}

/// `clif_f16_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i538cfcccd179dc19(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: u32, x3: R<1>) -> R<2> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z1; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t4 = ia7725bb0e3ff11f9(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = R([t4[0]]);
	let t5: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], t2[0])]);
	let t7 = ia7725bb0e3ff11f9(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = R([t7[0]]);
	let t8 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), 4u32);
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
		let t32 = ia7725bb0e3ff11f9(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<1> = R([t32[0]]);
		t17 = R([vbslq_u32(t19[0], t33[0], t17[0])]);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35: R<1> = R([vmulq_u32(t34[0], x11[0])]);
	let t36: R<1> = R([vaddq_u32(x7[0], t35[0])]);
	let t37 = idac1e0f63776b4cc(l, lid0, live, t36, x8);
	let t38 = ia7725bb0e3ff11f9(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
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
		x20 = ia7725bb0e3ff11f9(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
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
	let t78 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<1> = R([vshlq_u32(t78[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t80 = splat(15u32);
	x24 = R([vandq_u32(t79[0], t80[0])]);
	let t81 = splat(1u32);
	let t82: R<1> = R([vsubq_u32(x10[0], t81[0])]);
	let t83: R<1> = R([vmulq_u32(t34[0], t82[0])]);
	let t84: R<1> = R([vaddq_u32(x7[0], t83[0])]);
	let t85 = idac1e0f63776b4cc(l, lid0, live, t84, x8);
	let t86 = ia7725bb0e3ff11f9(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = R([t86[0]]);
	let t87: R<1> = R([vaddq_u32(x14[0], x25[0])]);
	let t88: R<1> = R([vmulq_u32(x12[0], x24[0])]);
	let t89: R<1> = R([vaddq_u32(t87[0], t88[0])]);
	x26 = idac1e0f63776b4cc(l, lid0, live, t89, x8);
	let t90 = ia7725bb0e3ff11f9(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = i021962cfc8765814(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53e79f537ab194e8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic3cbac88e427dff6(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
				} else {
					t35 = i38edf6e557f26fd9(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `wv_xvalue`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53f2f2d7984e522b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = splat(253u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = iota(x0i);
		let t8 = ix_on(t6, t7);
		let t9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t8, 120);
		let t10 = ix_on(t6, t7);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t6, t7);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t6, t7);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16 = splat(4u32);
		let t17: R<1> = R([vaddq_u32(t16[0], x2[0])]);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t17);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t18 = i5eb6b67aede8ef98(l, lid0, t6, t13, t15, t17);
		}
		let t26: R<1> = R([t18[0]]);
		let t27 = t11 + cat_w(t26, Z1);
		let t28 = lda_u32(t27, t6);
		let t29: R<2>;
		let t30 = bits(&t6);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
			let mut t33 = [0u32; 16];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[8 + j] = (t36 >> 32) as u32;
			}
			t29 = core::mem::transmute::<[u32; 16], R<2>>(t33);
		} else {
			t29 = i161679ae21517bdb(l, lid0, t6, t9, t28);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t29[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t37 = iota(x0i);
		let t38 = ix_on(live, t37);
		let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 120);
		let t40 = ix_on(live, t37);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(live, t37);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(live, t37);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 0u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
		} else {
			let t53 = Z1;
			t46 = i5eb6b67aede8ef98(l, lid0, live, t43, t45, t53);
		}
		let t54: R<1> = R([t46[0]]);
		let t55 = t41 + cat_w(t54, Z1);
		let t56 = lda_u32(t55, live);
		let t57: R<1>;
		let t58 = bits(&live);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
			let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t62 = [0u32; 8];
			let mut t63 = t58;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = ia06e5af14cd1ace5(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], t61[j]);
				t62[j] = t64;
			}
			t57 = core::mem::transmute::<[u32; 8], R<1>>(t62);
		} else {
			t57 = i2719a3e073455259(l, lid0, live, t39, t56, x2);
		}
		x4 = t57;
		let t65 = ix_on(live, t37);
		let t66 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t65, 120);
		let t67 = ix_on(live, t37);
		let t68 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t67, 120);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j]);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 8], R<1>>(t73);
		} else {
			t69 = i7c06c1558ed043dc(l, lid0, live, t68, x4);
		}
		let t76: R<1>;
		let t77 = bits(&live);
		if t77.count_ones() <= 2 {
			let t78 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(t69);
			let mut t80 = [0u32; 8];
			let mut t81 = t77;
			while t81 != 0 {
				let j = t81.trailing_zeros() as usize;
				t81 &= t81 - 1;
				let t82 = i0eef5517b0747716(l, lid0, splat(u32::MAX), ((t78[8 + j] as u64) << 32 | t78[j] as u64) as usize as *const u8, t79[j]);
				t80[j] = vgetq_lane_u32::<0>(t82[0]);
			}
			t76 = core::mem::transmute::<[u32; 8], R<1>>(t80);
		} else {
			t76 = id5731f759ce68c43(l, lid0, live, t66, t69);
		}
		x5 = t76;
		let t83 = ix_on(live, t37);
		let t84 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t83, 120);
		let t85: R<1>;
		let t86 = bits(&live);
		if t86.count_ones() <= 2 {
			let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
			let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t89 = [0u32; 8];
			let mut t90 = t86;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
				t89[j] = t91;
			}
			t85 = core::mem::transmute::<[u32; 8], R<1>>(t89);
		} else {
			t85 = i4e7f85ed6c92bde8(l, lid0, live, t84, x4);
		}
		let t92 = splat(2u32);
		let t93: R<1> = R([vceqq_u32(t85[0], t92[0])]);
		let mut t94 = Z1;
		let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
		let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
		if any(&t95) {
			let t97 = ix_on(t95, t37);
			let t98 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t97, 120);
			let t99: R<1>;
			let t100 = bits(&t95);
			if t100.count_ones() <= 2 {
				let t101 = core::mem::transmute::<R<2>, [u32; 16]>(t98);
				let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t103 = [0u32; 8];
				let mut t104 = t100;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t106 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t105, t102[j]);
					t103[j] = t106;
				}
				t99 = core::mem::transmute::<[u32; 8], R<1>>(t103);
			} else {
				t99 = i173f440489d068de(l, lid0, t95, t98, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			t94 = R([vbslq_u32(t95[0], t99[0], t94[0])]);
		}
		{
			let t107 = splat(4294967295u32);
			t94 = R([vbslq_u32(t96[0], t107[0], t94[0])]);
		}
		x6 = t94;
		let t108 = splat(4294967295u32);
		let t109: R<1> = R([vcneq_u32(x6[0], t108[0])]);
		let t110: R<1> = R([vandq_u32(live[0], t109[0])]);
		if any(&t110) {
			let t111 = ix_on(t110, t37);
			let t112 = ld_u64(x0b as *const u8, t111, 120);
			let t113: R<2>;
			let t114 = bits(&t110);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(t112);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t117 = [0u32; 16];
				let mut t118 = t114;
				while t118 != 0 {
					let j = t118.trailing_zeros() as usize;
					t118 &= t118 - 1;
					let t119: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t120 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t119, t116[j]);
					let t121: u64 = t120 as usize as u64;
					t117[j] = t121 as u32;
					t117[8 + j] = (t121 >> 32) as u32;
				}
				t113 = core::mem::transmute::<[u32; 16], R<2>>(t117);
			} else {
				t113 = i47e8eb63fcaf4db5(l, lid0, t110, t112, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			let t122 = ix_on(t110, t37);
			let t123 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t122, 120);
			let t124 = ix_on(t110, t37);
			let t125 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t124, 120);
			let t126 = ix_on(t110, t37);
			let t127 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t126, 120);
			let t128 = splat(4u32);
			let t129: R<1> = R([vaddq_u32(t128[0], x2[0])]);
			let t130: R<1>;
			let t131 = bits(&t110);
			if t131.count_ones() <= 2 {
				let t132 = core::mem::transmute::<R<2>, [u32; 16]>(t125);
				let t133 = core::mem::transmute::<R<1>, [u32; 8]>(t127);
				let t134 = core::mem::transmute::<R<1>, [u32; 8]>(t129);
				let mut t135 = [0u32; 8];
				let mut t136 = t131;
				while t136 != 0 {
					let j = t136.trailing_zeros() as usize;
					t136 &= t136 - 1;
					let t137 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, t133[j], t134[j]);
					t135[j] = t137;
				}
				t130 = core::mem::transmute::<[u32; 8], R<1>>(t135);
			} else {
				t130 = i5eb6b67aede8ef98(l, lid0, t110, t125, t127, t129);
			}
			let t138: R<1> = R([t130[0]]);
			let t139 = t123 + cat_w(t138, Z1);
			let t140 = lda_u32(t139, t110);
			let t141: R<2>;
			let t142 = bits(&t110);
			if t142.count_ones() <= 2 {
				let t143 = core::mem::transmute::<R<2>, [u32; 16]>(t113);
				let t144 = core::mem::transmute::<R<1>, [u32; 8]>(t140);
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t146 = [0u32; 16];
				let mut t147 = t142;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j], t145[j]);
					let t149: u64 = t148 as u64;
					t146[j] = t149 as u32;
					t146[8 + j] = (t149 >> 32) as u32;
				}
				t141 = core::mem::transmute::<[u32; 16], R<2>>(t146);
			} else {
				t141 = ida10d64194e4ab8c(l, lid0, t110, t113, t140, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t110[0], t141[r], res[r])));
			live = R([vbicq_u32(live[0], t110[0])]);
		}
		if any(&live) {
			let t150 = ix_on(live, t37);
			let t151 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t150, 120);
			let t152 = ix_on(live, t37);
			let t153 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t152, 120);
			let t154 = ix_on(live, t37);
			let t155 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t154, 120);
			let t156: R<1>;
			let t157 = bits(&live);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 16]>(t153);
				let t159 = core::mem::transmute::<R<1>, [u32; 8]>(t155);
				let mut t160 = [0u32; 8];
				let mut t161 = t157;
				while t161 != 0 {
					let j = t161.trailing_zeros() as usize;
					t161 &= t161 - 1;
					let t162 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j], 2u32);
					t160[j] = t162;
				}
				t156 = core::mem::transmute::<[u32; 8], R<1>>(t160);
			} else {
				t156 = i5eb6b67aede8ef98(l, lid0, live, t153, t155, t92);
			}
			let t163: R<1> = R([t156[0]]);
			let t164 = t151 + cat_w(t163, Z1);
			x7 = lda_u32(t164, live);
			let t165 = ix_on(live, t37);
			let t166 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t165, 120);
			let t167: R<1>;
			let t168 = bits(&live);
			if t168.count_ones() <= 2 {
				let t169 = core::mem::transmute::<R<2>, [u32; 16]>(t166);
				let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t171 = [0u32; 8];
				let mut t172 = t168;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t169[8 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j]);
					t171[j] = t173;
				}
				t167 = core::mem::transmute::<[u32; 8], R<1>>(t171);
			} else {
				t167 = i4e7f85ed6c92bde8(l, lid0, live, t166, x4);
			}
			let t174: R<1> = R([vceqq_u32(t167[0], t92[0])]);
			let t175: R<1> = R([vandq_u32(live[0], t174[0])]);
			let mut t176: R<1> = t174;
			if any(&t175) {
				let t177 = ix_on(t175, t37);
				let t178 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t177, 120);
				let t179: R<1>;
				let t180 = bits(&t175);
				if t180.count_ones() <= 2 {
					let t181 = core::mem::transmute::<R<2>, [u32; 16]>(t178);
					let t182 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t183 = [0u32; 8];
					let mut t184 = t180;
					while t184 != 0 {
						let j = t184.trailing_zeros() as usize;
						t184 &= t184 - 1;
						let t185 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t181[8 + j] as u64) << 32 | t181[j] as u64) as usize as *const u8, t182[j]);
						t183[j] = if t185 { u32::MAX } else { 0 };
					}
					t179 = core::mem::transmute::<[u32; 8], R<1>>(t183);
				} else {
					t179 = i9b718872bf565273(l, lid0, t175, t178, x4);
				}
				t176 = R([vbslq_u32(t175[0], t179[0], t176[0])]);
			}
			let t186: R<1> = R([vandq_u32(live[0], t176[0])]);
			{
				let t187: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t186[0], t187[0], x7[0])]);
			}
			let t188 = ix_on(live, t37);
			let t189 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t188, 120);
			let t190 = ix_on(live, t37);
			let t191 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t190, 120);
			let t192 = ix_on(live, t37);
			let t193 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t192, 120);
			let t194 = splat(4u32);
			let t195: R<1> = R([vaddq_u32(t194[0], x2[0])]);
			let t196: R<1>;
			let t197 = bits(&live);
			if t197.count_ones() <= 2 {
				let t198 = core::mem::transmute::<R<2>, [u32; 16]>(t191);
				let t199 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
				let t200 = core::mem::transmute::<R<1>, [u32; 8]>(t195);
				let mut t201 = [0u32; 8];
				let mut t202 = t197;
				while t202 != 0 {
					let j = t202.trailing_zeros() as usize;
					t202 &= t202 - 1;
					let t203 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t198[8 + j] as u64) << 32 | t198[j] as u64) as usize as *const u8, t199[j], t200[j]);
					t201[j] = t203;
				}
				t196 = core::mem::transmute::<[u32; 8], R<1>>(t201);
			} else {
				t196 = i5eb6b67aede8ef98(l, lid0, live, t191, t193, t195);
			}
			let t204: R<1> = R([t196[0]]);
			let t205 = t189 + cat_w(t204, Z1);
			x8 = lda_u32(t205, live);
			let t206 = ix_on(live, t37);
			let t207 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t206, 120);
			let t208: R<1>;
			let t209 = bits(&live);
			if t209.count_ones() <= 2 {
				let t210 = core::mem::transmute::<R<2>, [u32; 16]>(t207);
				let t211 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t212 = [0u32; 8];
				let mut t213 = t209;
				while t213 != 0 {
					let j = t213.trailing_zeros() as usize;
					t213 &= t213 - 1;
					let t214: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t215 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t210[8 + j] as u64) << 32 | t210[j] as u64) as usize as *const u8, t214, t211[j]);
					t212[j] = t215;
				}
				t208 = core::mem::transmute::<[u32; 8], R<1>>(t212);
			} else {
				t208 = i072e3a104ad87eb0(l, lid0, live, t207, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x9 = t208;
			let t216 = splat(2147483648u32);
			let t217: R<1> = R([vandq_u32(x8[0], t216[0])]);
			let t218 = Z1;
			let t219: R<1> = R([vcneq_u32(t217[0], t218[0])]);
			let t220: R<1> = R([vcneq_u32(x9[0], t108[0])]);
			let t221: R<1> = R([vandq_u32(t219[0], t220[0])]);
			let t222: R<1> = R([vandq_u32(live[0], t221[0])]);
			if any(&t222) {
				let t223 = ix_on(t222, t37);
				let t224 = ld_u64(x0b as *const u8, t223, 120);
				let t225: R<2>;
				let t226 = bits(&t222);
				if t226.count_ones() <= 2 {
					let t227 = core::mem::transmute::<R<2>, [u32; 16]>(t224);
					let t228 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t231 = [0u32; 16];
					let mut t232 = t226;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t234 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t227[8 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8, t233, t228[j], t229[j], t230[j]);
						let t235: u64 = t234 as u64;
						t231[j] = t235 as u32;
						t231[8 + j] = (t235 >> 32) as u32;
					}
					t225 = core::mem::transmute::<[u32; 16], R<2>>(t231);
				} else {
					t225 = ief62f7af39599230(l, lid0, t222, t224, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t222[0], t225[r], res[r])));
				live = R([vbicq_u32(live[0], t222[0])]);
			}
			if any(&live) {
				let t236 = ix_on(live, t37);
				let t237 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t236, 120);
				let t238 = splat(12u32);
				let t239: R<1> = R([vaddq_u32(x4[0], t238[0])]);
				let t240: R<1> = R([t239[0]]);
				let t241 = t237 + cat_w(t240, Z1);
				let t242 = lda_u32(t241, live);
				let t243 = splat(536870912u32);
				let t244: R<1> = R([vandq_u32(t242[0], t243[0])]);
				let t245: R<1> = R([vcneq_u32(t244[0], t218[0])]);
				let t246 = splat(1073741824u32);
				let t247: R<1> = R([vandq_u32(x8[0], t246[0])]);
				let t248: R<1> = R([vcneq_u32(t247[0], t218[0])]);
				let t249: R<1> = R([vandq_u32(t245[0], t248[0])]);
				let t250: R<1> = R([vandq_u32(live[0], t249[0])]);
				if any(&t250) {
					let t251 = ix_on(t250, t37);
					let t252 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t251, 120);
					let t253: R<1>;
					let t254 = bits(&t250);
					if t254.count_ones() <= 2 {
						let t255 = core::mem::transmute::<R<2>, [u32; 16]>(t252);
						let t256 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t257 = [0u32; 8];
						let mut t258 = t254;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t255[8 + j] as u64) << 32 | t255[j] as u64) as usize as *const u8, t256[j]);
							t257[j] = t259;
						}
						t253 = core::mem::transmute::<[u32; 8], R<1>>(t257);
					} else {
						t253 = i6b371e870e33c626(l, lid0, t250, t252, x4);
					}
					let t260 = splat(1u32);
					let t261: R<1> = R([vsubq_u32(t253[0], t260[0])]);
					let t262: R<1> = R([vceqq_u32(x3[0], t261[0])]);
					let t263 = splat(2147483647u32);
					let t264: R<1> = R([vceqq_u32(x8[0], t263[0])]);
					let t265: R<1> = R([vorrq_u32(t262[0], t264[0])]);
					let t266: R<1> = R([vandq_u32(t250[0], t265[0])]);
					{
						let t267 = splat64(0i64 as u64);
						res = R(core::array::from_fn(|r| vbslq_u32(t266[0], t267[r], res[r])));
						live = R([vbicq_u32(live[0], t266[0])]);
					}
					let t268: R<1> = R([vandq_u32(t250[0], live[0])]);
					if any(&t268) {
						let t269: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
						x7 = R([vbslq_u32(t268[0], t269[0], x7[0])]);
						let t270 = splat(1073741823u32);
						let t271: R<1> = R([vandq_u32(x8[0], t270[0])]);
						x8 = R([vbslq_u32(t268[0], t271[0], x8[0])]);
					}
				}
				if any(&live) {
					let t272 = ix_on(live, t37);
					let t273 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t272, 120);
					let t274: R<1>;
					let t275 = bits(&live);
					if t275.count_ones() <= 2 {
						let t276 = core::mem::transmute::<R<2>, [u32; 16]>(t273);
						let t277 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t278 = [0u32; 8];
						let mut t279 = t275;
						while t279 != 0 {
							let j = t279.trailing_zeros() as usize;
							t279 &= t279 - 1;
							let t280 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t276[8 + j] as u64) << 32 | t276[j] as u64) as usize as *const u8, t277[j]);
							t278[j] = t280;
						}
						t274 = core::mem::transmute::<[u32; 8], R<1>>(t278);
					} else {
						t274 = i4e7f85ed6c92bde8(l, lid0, live, t273, x4);
					}
					let t281: R<1>;
					let t282 = bits(&live);
					if t282.count_ones() <= 2 {
						let t283 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let t284 = core::mem::transmute::<R<1>, [u32; 8]>(t274);
						let t285 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t286 = [0u32; 8];
						let mut t287 = t282;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t283[j], t284[j], t285[j] as i32);
							t286[j] = t288;
						}
						t281 = core::mem::transmute::<[u32; 8], R<1>>(t286);
					} else {
						t281 = i4761ca19c80b7dfd(l, lid0, live, x0b, x0i, x5, t274, x7);
					}
					x10 = t281;
					let t289 = ix_on(live, t37);
					let t290 = ld_u64(x0b as *const u8, t289, 120);
					let t291 = ix_on(live, t37);
					let t292 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t291, 120);
					let t293 = i196a5e0c77c40832(l, lid0, live, t290, t292, x5, x10, x8, x3);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t293[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53f67c9294f978b8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	if7e9bece56f26c96(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vsubq_u32(x1[0], t9[0])]);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			t11 = ida10d64194e4ab8c(l, lid0, t5, t7, t10, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<2>;
			let t27 = bits(&t23);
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
				t26 = i8662c43f4e55a1aa(l, lid0, t23, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t23[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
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
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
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

/// `src_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54ce8d1602b191d5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `member_kills_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54e2521cc0e44927(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t7, 80);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(t8[0], t10[0])]);
		t4 = R([vbslq_u32(t5[0], t11[0], t4[0])]);
	}
	if any(&t6) {
		let t12 = ix_on(t6, t0);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 80);
		let t14: R<1>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			t14 = i4ea0ba58beddf592(l, lid0, t6, t13);
		}
		let t20 = ix_on(t6, t0);
		let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 80);
		let t22: R<1>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t21);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
				t25[j] = t27;
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t22 = i802454d4e888592b(l, lid0, t6, t21);
		}
		let t28: R<1> = R([vsubq_u32(t14[0], t22[0])]);
		t4 = R([vbslq_u32(t6[0], t28[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54fb8c1b97ac96db(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1> = R([vaddq_u32(x5[0], x3[0])]);
		let t3 = splat(1u32);
		let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
		let t5: R<1> = R([vsubq_u32(x3[0], t3[0])]);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		x6 = R([vandq_u32(t4[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t7, Z1) + cat_w(t8, Z1);
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15: R<1> = R([vaddq_u32(x6[0], x2[0])]);
			let t16 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t16, x5, t15);
			let t17: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			{
				res = R([vbslq_u32(t18[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			let t19: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `po_key_order`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i552d74c646e1f3d0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t0 = splat(24u32);
		let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
		let t2 = splat(x2);
		let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
		let t4 = splat((x2 as u8) as u32);
		let t5 = words1(t3);
		stj_u8(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6 = splat(88u32);
		let t7: R<1> = R([vaddq_u32(x1[0], t6[0])]);
		let t8 = splat(x2);
		let t9: R<1> = R([vaddq_u32(t7[0], t8[0])]);
		let t10 = splat(0u8 as u32);
		let t11 = words1(t9);
		stj_u8(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(152u32);
		let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
		let t14 = splat(4u32.wrapping_mul(x2));
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = Z1;
		let t17 = words1(t15);
		stj_u32(live, t16, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		let t18 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `atoms_append`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5548e8819529d566(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u64) -> u32 {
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
	((x0 as *const *const u8).read_unaligned().wrapping_add((t32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u64).write_unaligned(x2);
	i6bb0d06247a0251e(l, lid0, live, x0, 56u32, x7.wrapping_add(1u32));
	icfec4711ccae5f52(l, lid0, live, x0, x8, x2);
	let t33 = splat(x4);
	let t34: R<1> = R([vaddq_u32(t33[0], x6[0])]);
	i9fd3e3c9393cea65(l, lid0, live, x0, 40u32, t34);
	i6bb0d06247a0251e(l, lid0, live, x0, 32u32, x3.wrapping_add(1u32));
	res = x8;
	return res;
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55fab4fe745dd830(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5616f881f1d09f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = if6c95a7c3fe7bfbf(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = i811c2976aac694ba(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `wave_map_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5656c37d649a3662(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i39950462d9c3b019(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i39950462d9c3b019(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_enckeys_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56621dd61f351bb8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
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
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `wv_compare`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i567d57b89b0971a2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = eq64(x1, x2);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		let t5: R<1> = R([vceqq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			let t7 = ne64(x1, x2);
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t8 = splat(2u32);
			let t9: R<1> = R([vceqq_u32(x0[0], t8[0])]);
			let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
			{
				let t11 = lt64s(x1, x2);
				res = R([vbslq_u32(t10[0], t11[0], res[0])]);
				live = R([vbicq_u32(live[0], t10[0])]);
			}
			if any(&live) {
				let t12 = splat(3u32);
				let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
				let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
				{
					let t15 = ge64s(x2, x1);
					res = R([vbslq_u32(t14[0], t15[0], res[0])]);
					live = R([vbicq_u32(live[0], t14[0])]);
				}
				if any(&live) {
					let t16 = splat(4u32);
					let t17: R<1> = R([vceqq_u32(x0[0], t16[0])]);
					let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
					{
						let t19 = lt64s(x2, x1);
						res = R([vbslq_u32(t18[0], t19[0], res[0])]);
						live = R([vbicq_u32(live[0], t18[0])]);
					}
					if any(&live) {
						let t20 = ge64s(x1, x2);
						res = R([vbslq_u32(live[0], t20[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `plan_order_order_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i569a5f440bea8a94(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14 = Z1;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(484usize) as *const u32).read_unaligned();
		let t11: R<1>;
		if (((arg2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
			let t12: R<1>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
				let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
				t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(8 * r))));
			} else {
				let mut t14 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
					let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
					let t16 = (4u32 as usize) * 1;
					t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
				} else {
					let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13)))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t18 = ix_on(live, t17);
					t14 = ld_u32(x12 as *const u8, t18, 1);
				}
				t12 = t14;
			}
			t11 = t12;
		} else {
			t11 = t0;
		}
		x14 = t11;
		let t19 = ideb53d7c30006c60(l, lid0, live, arg0, arg2);
		let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i721d9048bb66e948(l, lid0, live, t19.as_ptr(), x11, x12, t20, t21, x14, (arg2.wrapping_add(72usize) as *const u64).read_unaligned());
	}
}

/// `wv_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56d3038266ff5ea4(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = splat(2u32);
		let t4: R<1> = R([vceqq_u32(x1[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		if any(&t5) {
			let t6: R<1>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i8b8f2f81eb506d91(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), t8[j]);
					t9[j] = vgetq_lane_u32::<0>(t11[0]);
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t9);
			} else {
				let t12 = iota(x0i);
				let t13: R<1> = R([vmulq_u32(t12[0], vdupq_n_u32(176))]);
				let t14: R<1> = R([vmulhiq_u32(t12[0], vdupq_n_u32(176))]);
				let t15 = cat_w(lo(t13), lo(t14));
				let t16 = splat64(x0b as usize as u64) + t15;
				let t17 = cat_w(lo(t16), hi(t16));
				t6 = i48200f3fbc85d630(l, lid0, t5, t17, x2);
			}
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t18 = splat(3u32);
			let t19: R<1> = R([vceqq_u32(x1[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t21 = Z1;
				res = R([vbslq_u32(t20[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			if any(&live) {
				let t22 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_claimant`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56f1537613d1ed03(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 3u32);
	let mut t1 = splat(if (x6.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned().wrapping_shr(28u32 as u32) != 6u32 { u32::MAX } else { 0 });
	if !(((((x6.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()).wrapping_shr((28u32) as u32)) != (6u32))) {
		let t2 = i335ddd22ba69a4e6(l, lid0, live, x1, x4, x6, x8, x9);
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
				let t19 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x1, t16[j], x9);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x1 as usize as u64);
			let t21 = splat(x9);
			t14 = ibc0c30cbf3bd0e8e(l, lid0, live, t20, t13, t21);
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
				let t26 = i08d587eb04dd3d78(l, lid0, splat(u32::MAX), x1, x4, x6, x8, x9, x10);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t22 = i08d587eb04dd3d78(l, lid0, live, x1, x4, x6, x8, x9, x10);
		}
		let t27 = splat(x8);
		x12 = if48505ec4cf1a4f3(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t27, x11, t22, x9, x10);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vcneq_u32(x12[0], t28[0])]);
		let t30 = splat(4u32);
		let t31: R<1> = R([vmulq_u32(t30[0], x12[0])]);
		let t32 = Z1;
		let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vmulq_u32(t30[0], t33[0])]);
		let t35 = splat(384u32);
		let t36: R<1> = R([vaddq_u32(t35[0], t34[0])]);
		let t37 = ix_on(live, t36);
		let t38 = ld_u32(x7 as *const u8, t37, 1);
		let t39 = splat(x8.wrapping_add(1u32));
		let t40: R<1> = R([vceqq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t29[0], t40[0])]);
		let mut t42 = Z1;
		let t43: R<1> = R([vandq_u32(live[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], t41[0])]);
		{
			t42 = R([vbslq_u32(t43[0], x12[0], t42[0])]);
		}
		{
			t42 = R([vbslq_u32(t44[0], t28[0], t42[0])]);
		}
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_keys`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57147dbb4485bbdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(616u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `sk_rank_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5762d2261d77eb42(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i39a4a961c3a90a2e(l, lid0, live, x1);
	let t0 = i3baf8410a39a5cfd(l, lid0, live, x3);
	let t1 = i1b82f67f19904546(l, lid0, live, x3);
	let t2 = i02c133942fbd0384(l, lid0, live, t0, t1);
	(x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
}

/// `own_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i578af9ccf29b120d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i610e5ce143c83d76(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = id592426fc17609d1(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i8606449c724b172b(l, lid0, t4, x0, x6);
			let t7 = i863d5b6ee26a6541(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_held_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57a0ebdc66a1f0c6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3: R<1>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t3 = ibd061457d81b382a(l, lid0, live, x1, x2);
		}
		let t9 = i22aa461a083dab99(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t11 = i2b3b70dd274c23c8(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_docs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57debe07090db760(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = i23fa898e87babca6(l, lid0, live, arg0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57ef608a83d7655c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(5u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], t3[0])]);
	let t6 = splat(480u32);
	let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
	let t8 = ix_on(live, t7);
	x2 = ld_u32(a0 as *const u8, t8, 1);
	let mut t9: bool = a1 == 4u32;
	if t9 {
		t9 = a2 == 1u32;
	}
	if t9 {
		let t10 = splat(1u32);
		let t11: R<1> = R([vceqq_u32(x2[0], t10[0])]);
		let t12: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t4[0])]);
		let t14: R<1> = R([vmulq_u32(t4[0], t13[0])]);
		let t15: R<1> = R([vaddq_u32(t6[0], t14[0])]);
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(a0 as *const u8, t16, 1);
		let t18 = splat(a3);
		let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		res = R([vandq_u32(t11[0], t19[0])]);
		return res;
	}
	if ((a1) == (4u32)) {
		let t20 = splat(3u32);
		res = R([vceqq_u32(x2[0], t20[0])]);
		return res;
	}
	let t21 = Z1;
	res = R([vceqq_u32(x2[0], t21[0])]);
	return res;
}

/// `ch_free`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58156637776396cc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
		if (((x0.wrapping_add((((x1).wrapping_add((4u32).wrapping_mul((8u32).wrapping_add((4u32).wrapping_mul(x2))))) as u64) as usize) as *const u32).read_unaligned()) == (6u32)) {
			res = 1i32 != 0;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

