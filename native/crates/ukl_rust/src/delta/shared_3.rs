//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sw_of`.
pub(super) unsafe fn i23ab1fbdaf8fc6fa(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> [[u8; 40]; 32] {
	let mut x3_36: u32 = 0;
	let [mut x4, mut x5, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [Z8; 9];
	let mut x3_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = addrs_w(x3_0, live);
	let t1 = splat(320u32);
	let t2 = ie4f5d4d282b5e53d(l, lid0, live, t1);
	let t3 = splat(4194304u32);
	x4 = t2 + t3;
	let t4 = splat(64u32);
	let t5 = x1 + t4;
	let t6 = splat(1u32);
	let t7 = t5 - t6;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3_8 = x4;
	let t8 = splat(8u32);
	let t9 = t8 * x1;
	let t10 = x4 + t9;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t10);
	x3_12 = x4;
	let t11 = x5 + t6;
	let t12 = t8 * t11;
	let t13 = x4 + t12;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t13);
	x3_16 = x4;
	let t14 = ib8fa665a5a6f0b4e(l, lid0, live, x1);
	let t15 = splat(16u32);
	let t16 = t15 * t14;
	let t17 = x4 + t16;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t17);
	x3_20 = x4;
	let t18 = t8 * x2;
	let t19 = x4 + t18;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t19);
	x3_24 = x4;
	let t20 = splat(4u32);
	let t21 = t20 * x2;
	let t22 = x4 + t21;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t22);
	x3_28 = x4;
	let t23 = t20 * x2;
	let t24 = x4 + t23;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t24);
	x3_32 = x4;
	let mut t25 = [[0u8; 40]; 32];
	let t26 = words16(x3_0);
	let t27 = words8(x3_8);
	let t28 = words8(x3_12);
	let t29 = words8(x3_16);
	let t30 = words8(x3_20);
	let t31 = words8(x3_24);
	let t32 = words8(x3_28);
	let t33 = words8(x3_32);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t30[j]); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `phase_seal`.
pub(super) unsafe fn i23cbd72a58bb4bea(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<16>, x3: R<16>) {
	let [mut x4, mut x5, mut x6] = [Z8; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	x4 = lda_u32(t3, live);
	let t4 = Z8;
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = i634b67ef59769b9f(l, lid0, t6, x2);
		let t8 = i9dc62015e99a40eb(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = i8c5794eed8137f93(l, lid0, t6, x2);
		let t10 = i9dc62015e99a40eb(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = x2 + splat64(360u64);
		sta_u32(t11, t6, x5);
		let t12 = x2 + splat64(364u64);
		sta_u32(t12, t6, x6);
		let t13 = ia7b2768d9569428b(l, lid0, t6, x2);
		let t14 = i9dc62015e99a40eb(l, lid0, t6, x2, t13);
		let t15 = x2 + splat64(368u64);
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = t17 + splat64(40u64);
		let t19 = lda_u64(t18, t6);
		let t20 = x2 + splat64(376u64);
		sta_u64(t20, t6, t19);
		let t21 = x2 + splat64(332u64);
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = live & t23;
	{
		live = live & !t24;
	}
	if any(&live) {
		let t25 = x3 + splat64(320u64);
		let t26 = splat64(48u64);
		sta_u64(t25, live, t26);
		let t27 = x3 + splat64(328u64);
		let t28 = cat_w(lo(x4), Z8);
		sta_u64(t27, live, t28);
		let t29 = i52a33c8f4bf24118(l, lid0, live, x1b, x1i);
		let t30 = x3 + splat64(336u64);
		let t31 = cat_w(lo(t29), Z8);
		sta_u64(t30, live, t31);
		let t32 = x3 + splat64(344u64);
		let t33 = cat_w(lo(x5), Z8);
		sta_u64(t32, live, t33);
		let t34 = x3 + splat64(352u64);
		let t35 = cat_w(lo(x6), Z8);
		sta_u64(t34, live, t35);
		let t36 = ceq_r(x4, t4);
		let mut t37 = Z16;
		let t38 = live & t36;
		let t39 = live & !t36;
		if any(&t38) {
			let t40 = iota(x0i);
			let t41 = ix_on(t38, t40);
			let t42 = ld_u64(x0b as *const u8, t41, 40);
			let t43 = ix_on(t38, t40);
			let t44 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 40);
			let t45: R<8> = lo(x5);
			let t46: R<8> = lo(x6);
			let t47 = cat_w(t45, Z8) + cat_w(t46, Z8);
			let t48: R<16>;
			let t49 = bits(&t38);
			if t49.count_ones() <= 2 {
				let t50 = words16(t42);
				let t51 = words8(t44);
				let t52 = words16(t47);
				let mut t53 = [0u32; 64];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = splat64((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
					let t56 = splat(t51[j]);
					let t57 = splat64((t52[32 + j] as u64) << 32 | t52[j] as u64);
					let t58 = ifdc9a3995d76556d(l, lid0, splat(u32::MAX), t55, t56, t57);
					t53[j] = vgetq_lane_u32::<0>(t58[0]);
					t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
				}
				t48 = regs16(t53);
			} else {
				t48 = ifdc9a3995d76556d(l, lid0, t38, t42, t44, t47);
			}
			t37 = bsl_w(t38, t48, t37);
		}
		{
			let t59 = splat64(0u64);
			t37 = bsl_w(t39, t59, t37);
		}
		let t60 = x3 + splat64(360u64);
		sta_u64(t60, live, t37);
	}
}

/// `sk_page_add`.
pub(super) unsafe fn i24eb667f32a55013(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u64) -> bool {
	let mut x3 = Z8;
	let mut x4 = Z16;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = ia1ba9a3817b3abe4(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = x0 + splat64(2384u64);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), Z8);
	let t9 = eq64(x4, splat64(0u64));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = x0 + splat64(32u64);
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = t12 + splat64(1u64);
		sta_u64(t11, live, t14);
	}
	let t15 = x0 + splat64(40u64);
	let t16 = lda_u64(t15, live);
	let t17 = splat64(2u64) * x4;
	let t18 = t17 * splat64(x2);
	let t19 = t18 + splat64(x2.wrapping_mul(x2));
	let t20 = t16 + t19;
	sta_u64(t15, live, t20);
	let t21 = x0 + splat64(2384u64);
	let t22: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t23: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t24 = cat_w(t22, t23);
	let t25 = t21 + t24;
	let t26 = lda_u32(t25, live);
	let t27 = splat(x2 as u32);
	let t28 = t26 + t27;
	sta_u32(t25, live, t28);
	res = 1i32 != 0;
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn i254340e4809c60ae(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<8>) {
	let mut x4 = Z8;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))]);
	let t4 = i7f46a57c346a0f22(l, lid0, live, x0, x2b, x2i, x4);
	let mut t5 = Z16;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x2b.wrapping_add(184u64 as usize) as *const u8, t9, 200);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t11, 200);
		let mut t13x = [0u32; 32];
		let mut t13y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
		for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
		let t14: R<8> = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))]);
		let t15: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t16: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t21: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t22 = cat_w(t20, t21);
		let t23 = t19 + t22;
		let t24: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t25: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(4u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t30: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33 = lda_u32(t32, t7);
		let t34: R<16>;
		let t35 = bits(&t7);
		if t35.count_ones() <= 2 {
			let t36 = words16(x0);
			let t37 = words8(t10);
			let t38 = words8(t14);
			let t39 = words16(t23);
			let t40 = words8(t33);
			let mut t41 = [0u32; 64];
			let mut t42 = t35;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = splat64((((t36[32 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8) as usize as u64);
				let t44 = splat(t37[j]);
				let t45 = splat(t38[j]);
				let t46 = splat64((t39[32 + j] as u64) << 32 | t39[j] as u64);
				let t47 = splat(t40[j]);
				let t48 = ieed2c3e8c4aa7c87(l, lid0, splat(u32::MAX), t43, t44, t45, t46, t47);
				t41[j] = vgetq_lane_u32::<0>(t48[0]);
				t41[32 + j] = vgetq_lane_u32::<0>(t48[8]);
			}
			t34 = regs16(t41);
		} else {
			t34 = ieed2c3e8c4aa7c87(l, lid0, t7, x0, t10, t14, t23, t33);
		}
		t5 = bsl_w(t7, t34, t5);
	}
	let t49 = iota(x1i);
	let t50 = ix_on(live, t49);
	let t51 = ld_u64(x1b as *const u8, t50, 40);
	let t52 = ix_on(live, t49);
	let t53 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t52, 40);
	let t54 = splat(8u32);
	let t55 = t54 * x3;
	let t56 = t53 + t55;
	let t57: R<8> = lo(t56);
	let t58 = t51 + cat_w(t57, Z8);
	sta_u64(t58, live, t5);
}

/// `k0_relation`.
pub(super) unsafe fn i25b6e433711e782c(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: &mut R<16>, x3: &mut R<8>) -> R<8> {
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i9f2ea8f352e68f8d(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
			let t10 = splat(3u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
			t9 = t9 & live;
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = t9 & t11;
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12 = ia2a85b24047262f8(l, lid0, live, x0b, x0i, x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<16>; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<16>; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `clif_rows_col`.
pub(super) unsafe fn i2611d476ee2d1e54(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<16> {
	let [mut x4, mut x5] = [Z8; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z16; 9];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = Z8;
	x3 = x1;
	x4 = x2;
	let t0 = x3 + splat64(24u64);
	let t1 = x0 + t0;
	x5 = lda_u32(t1, live);
	x6 = sx64(x5);
	x7 = x3 + splat64(24u64);
	x8 = x7 & splat64(18446744073709551608u64);
	x9 = x6 * splat64(8u64);
	x10 = x8 + x9;
	x11 = cat_w(lo(x4), Z8);
	x12 = x11 * splat64(776u64);
	x13 = x10 + x12;
	res = x13;
	return res;
}

/// `drop_parts_drop_items_inner`.
pub(super) unsafe fn i26477af58a912996(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = i48d315e70bc1fd91(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_few_remove`.
pub(super) unsafe fn i264bff052c7e5ed0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) -> R<16> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(16u64);
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let mut t4 = Z8;
		let t5 = x0 + splat64(1360u64);
		let t6 = t5 + splat64((x3 as u64).wrapping_mul(16u64));
		let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
		let t8 = lda_u64(t7, t0);
		let t9 = ne64(t8, x1);
		let t10 = t9 & t0;
		if any(&t10) {
			t4 = t4 | t0;
		}
		let t11: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r])));
		if any(&t11) {
			let t12 = x0 + splat64(1360u64);
			let t13 = t12 + splat64((x3 as u64).wrapping_mul(16u64));
			let t14 = t13 + splat64(1u64.wrapping_mul(8u64));
			let t15 = lda_u64(t14, t0);
			let t16 = ge64s(splat64(0i64 as u64), t15);
			let t17 = t16 & t0;
			if any(&t17) {
				let t18 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t0, t18, res);
				live = live & !t0;
			}
			let t19: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r])));
			if any(&t19) {
				let t20 = x0 + splat64(1360u64);
				let t21 = t20 + splat64((x3 as u64).wrapping_mul(16u64));
				let t22 = t21 + splat64(1u64.wrapping_mul(8u64));
				let t23 = lda_u64(t22, t0);
				let t24 = t23 - x2;
				let t25 = lt64s(splat64(0i64 as u64), t24);
				let mut t26 = Z16;
				let t27 = t0 & t25;
				let t28 = t0 & !t25;
				{
					let t29 = x0 + splat64(1360u64);
					let t30 = t29 + splat64((x3 as u64).wrapping_mul(16u64));
					let t31 = t30 + splat64(1u64.wrapping_mul(8u64));
					let t32 = lda_u64(t31, t27);
					let t33 = t32 - x2;
					t26 = bsl_w(t27, t33, t26);
				}
				{
					let t34 = splat64(0i64 as u64);
					t26 = bsl_w(t28, t34, t26);
				}
				let t35 = x0 + splat64(1360u64);
				let t36 = t35 + splat64((x3 as u64).wrapping_mul(16u64));
				let t37 = t36 + splat64(1u64.wrapping_mul(8u64));
				sta_u64(t37, t0, t26);
				let t38 = x0 + splat64(1360u64);
				let t39 = t38 + splat64((x3 as u64).wrapping_mul(16u64));
				let t40 = t39 + splat64(1u64.wrapping_mul(8u64));
				let t41 = lda_u64(t40, t0);
				res = bsl_w(t0, t41, res);
				live = live & !t0;
			}
		}
		let t42 = t0 & live;
		let t43 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t44 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t44, res);
		return res;
	}
	res
}

/// `sk_reg`.
#[inline]
pub(super) unsafe fn i26b8899bbd894cbb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = shr64(x0, 56u64 as u32);
	res = lo(t0);
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i288d9609b903dff8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i3ab814a9fa019e6a(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = Z8;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn i288e31ac571692e0(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_passes_inner`.
pub(super) unsafe fn i28e5f768e73f0818(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [Z8; 4];
	let [mut x12, mut x11_0] = [Z16; 2];
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x11_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 40);
		i5347406a31a706ac(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn i2900c82d76ce33ec(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [Z8; 9];
	let [mut x15, mut x16, mut x17] = [Z16; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i6faf95624718c2a6(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = i5666b9a2c516bdc8(l, lid0, splat(u32::MAX), x16);
	x19 = i59e26fd0a64bf471(l, lid0, splat(u32::MAX), x15, x18);
	let t23 = i2e6e3deea1f06701(l, lid0, splat(u32::MAX), x18);
	let t24 = cgt_r(x19, t0);
	let mut t25 = Z8;
	let t26 = !t24;
	{
		t25 = bsl_r(t24, x19, t25);
	}
	{
		let t27 = splat(1u32);
		t25 = bsl_r(t26, t27, t25);
	}
	let t28 = splat(40u32);
	let t29 = t28 * t25;
	let t30 = t23 + t29;
	let t31 = cat_w(lo(t30), Z8);
	let t32 = ida023589e87e34fb(l, lid0, splat(u32::MAX), arg5, 2u32, t31);
	if !(t32) {
		return;
	}
	x20 = t0;
	x21 = 0u32;
	loop {
		let t33 = splat(x21);
		let t34 = clt_r(t33, x13);
		if !any(&t34) { break; }
		let t35 = x15 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64);
		let t36: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		x20 = x20 + t37;
		let t38 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t39 = i593ba73f8ced2c7b(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x23 = i89857f9d7f93f602(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x24 = 0u32;
	loop {
		let t40 = splat(x24);
		let t41 = clt_r(t40, x23);
		if !any(&t41) { break; }
		x25 = x9.wrapping_add(x24);
		let t42 = iota(x25);
		let t43 = clt_r(t42, x23);
		let mut t44: R<8> = t43;
		if any(&t43) {
			let t45 = iota(0u32);
			let t46: R<8> = R(core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(168))));
			let t47: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(168))));
			let t48 = cat_w(lo(t46), lo(t47));
			let t49 = splat64((t39.as_ptr() as *const u8) as usize as u64) + t48;
			let t50 = cat_w(lo(t49), hi(t49));
			let t51 = iefbbdf0acd43a834(l, lid0, t43, t50, t42);
			t44 = bsl_r(t43, t51, t44);
		}
		x26 = t44;
		let mut t52 = Z8;
		let t53 = !x26;
		{
			let t54 = splat(1u32);
			t52 = bsl_r(x26, t54, t52);
		}
		{
			t52 = bsl_r(t53, t0, t52);
		}
		let t55 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t52, x9, x10, arg8);
		let t56 = iota(0u32);
		x27_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x27_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		{
			let t57 = i2e6e3deea1f06701(l, lid0, x26, x18);
			let t58 = i59e26fd0a64bf471(l, lid0, x26, x15, x18);
			let t59 = splat(32u32);
			let t60 = t59 * t58;
			let t61 = t57 + t60;
			let t62 = x20 + x27_0;
			let t63 = splat(2u32);
			let t64 = t63 * t62;
			let t65 = t64 + t0;
			let t66 = splat(4u32);
			let t67 = t66 * t65;
			let t68 = t61 + t67;
			let t69: R<8> = lo(t68);
			let t70 = x15 + cat_w(t69, Z8);
			sta_u32(t70, x26, x13);
			let t71 = i2e6e3deea1f06701(l, lid0, x26, x18);
			let t72 = i59e26fd0a64bf471(l, lid0, x26, x15, x18);
			let t73 = t59 * t72;
			let t74 = t71 + t73;
			let t75 = x20 + x27_0;
			let t76 = t63 * t75;
			let t77 = splat(1u32);
			let t78 = t76 + t77;
			let t79 = t66 * t78;
			let t80 = t74 + t79;
			let t81: R<8> = lo(t80);
			let t82 = x15 + cat_w(t81, Z8);
			sta_u32(t82, x26, t42);
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `sk_label_slot`.
pub(super) unsafe fn i2949c9afe1bb9537(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>) -> R<8> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u64(t0, live);
	let t2: R<8> = lo(t1);
	let t3 = splat(1u32);
	x2 = t2 - t3;
	let t4 = ie470f66fecb60874(l, lid0, live, x1);
	let t5: R<8> = lo(t4);
	x3 = t5 & x2;
	loop {
		let t6 = x0 + splat64(18768u64);
		let t7: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t8: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t9 = cat_w(t7, t8);
		let t10 = t6 + t9;
		let t11 = t10 + splat64(0u64.wrapping_mul(8u64));
		let t12 = lda_u64(t11, live);
		let t13 = ne64(t12, splat64((-1i64) as u64));
		let t14 = x0 + splat64(18768u64);
		let t15: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t16: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = t18 + splat64(0u64.wrapping_mul(8u64));
		let t20 = lda_u64(t19, live);
		let t21 = ne64(t20, x1);
		let t22 = t13 & t21;
		let t23 = t22 & live;
		if !any(&t23) { break; }
		let t24 = x3 + t3;
		x3 = t24 & x2;
	}
	res = x3;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i295a28542955cc84(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i003052df39505918(l, lid0, live, x0, x1, x2);
	let t0 = i0eb0249c05870c3d(l, lid0, live, x0, x1, x2);
	let t1 = i520caa401f923901(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = i564707fa4b421b4f(l, lid0, live, t1, t3);
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn i296acb2791c43ba4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i15206524237ec63b(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z8;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i15206524237ec63b(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `src_item`.
pub(super) unsafe fn i296d6b0bc70df6d9(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, mut x1: R<8>, x2: &mut R<8>, x3: &mut R<8>) -> [[u8; 64]; 32] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z8; 16];
	let mut x4_16 = Z16;
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 40);
	let t5 = i3ab814a9fa019e6a(l, lid0, live, t2, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = ix_on(live, t6);
	x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
	let t9 = ix_on(live, t6);
	x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
	let t10 = ix_on(live, t6);
	x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
	let t11 = ix_on(live, t6);
	x4_16 = ld_u64((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
	let t12 = addrs_w(x4_16, live);
	let t13 = ix_on(live, t6);
	x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
	let t14 = ix_on(live, t6);
	x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
	let t15 = ix_on(live, t6);
	x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
	let t16 = ix_on(live, t6);
	x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
	let t17 = ix_on(live, t6);
	x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
	let t18 = ix_on(live, t6);
	x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
	let t19 = ix_on(live, t6);
	x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
	let t20 = ix_on(live, t6);
	x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
	let t21 = ix_on(live, t6);
	x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
	let t22 = ix_on(live, t6);
	x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
	x5 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = t23 & t24;
		if !any(&t23) { break; }
		x6 = x4_36 - x4_32;
		let mut t25 = [[0u8; 64]; 32];
		let t26 = words8(x4_0);
		let t27 = words8(x4_4);
		let t28 = words8(x4_8);
		let t29 = words8(x4_12);
		let t30 = words16(x4_16);
		let t31 = words8(x4_24);
		let t32 = words8(x4_28);
		let t33 = words8(x4_32);
		let t34 = words8(x4_36);
		let t35 = words8(x4_40);
		let t36 = words8(x4_44);
		let t37 = words8(x4_48);
		let t38 = words8(x4_52);
		let t39 = words8(x4_56);
		let t40 = words8(x4_60);
		for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t26[j]); (t25[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t30[32 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t34[j]); (t25[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t35[j]); (t25[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t36[j]); (t25[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t37[j]); (t25[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t38[j]); (t25[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t39[j]); (t25[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t40[j]); }
		x7 = ic464e8e9a76a3c88(l, lid0, t23, t25.as_ptr() as *const u8, 0u32);
		let t41 = x6 + x7;
		let t42 = clt_r(x1, t41);
		let t43 = ix_on(t23, t0);
		let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 40);
		let t45 = splat(x5.wrapping_add(1u32));
		let t46 = ceq_r(t45, t44);
		let t47 = t42 | t46;
		let t48 = t23 & t47;
		if any(&t48) {
			let t49 = cge_r(x1, x6);
			(*x3) = bsl_r(t48, t49, *x3);
			let mut t50 = Z8;
			let t51 = t48 & (*x3);
			let t52 = t48 & !(*x3);
			if any(&t51) {
				let t53 = if47e88e206054137(l, lid0, t51, x4_16);
				let t54 = t53 + x1;
				let t55 = t54 - x6;
				let t56 = splat(1u32);
				let t57 = i9f4b759c72a7bdff(l, lid0, t51, x4_16, t55, t56);
				let t58: R<8> = lo(t57);
				t50 = bsl_r(t51, t58, t50);
			}
			{
				let t59 = x4_32 + x1;
				t50 = bsl_r(t52, t59, t50);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t48, t50, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
			let mut t60 = [[0u8; 64]; 32];
			let t61 = words8(x4_0);
			let t62 = words8(x4_4);
			let t63 = words8(x4_8);
			let t64 = words8(x4_12);
			let t65 = words16(x4_16);
			let t66 = words8(x4_24);
			let t67 = words8(x4_28);
			let t68 = words8(x4_32);
			let t69 = words8(x4_36);
			let t70 = words8(x4_40);
			let t71 = words8(x4_44);
			let t72 = words8(x4_48);
			let t73 = words8(x4_52);
			let t74 = words8(x4_56);
			let t75 = words8(x4_60);
			for j in 0..32 { (t60[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t61[j]); (t60[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t62[j]); (t60[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t63[j]); (t60[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t64[j]); (t60[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t65[32 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8); (t60[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t66[j]); (t60[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t67[j]); (t60[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t68[j]); (t60[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t69[j]); (t60[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t70[j]); (t60[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t71[j]); (t60[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t72[j]); (t60[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t73[j]); (t60[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t74[j]); (t60[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t75[j]); }
			let t76 = words8(t48);
			for j in 0..32 { if t76[j] != 0 { res[j] = (((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = live & !t48;
		}
		let t77 = t23 & live;
		if any(&t77) {
			let t78 = x6 + x7;
			x1 = x1 - t78;
			let t79 = ix_on(t77, t0);
			let t80 = ld_u64(x0b as *const u8, t79, 40);
			let t81 = i3ab814a9fa019e6a(l, lid0, t77, t80, x4_40);
			let t82 = ix_on(t77, t6);
			x4_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t82, 64);
			let t83 = ix_on(t77, t6);
			x4_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t83, 64);
			let t84 = ix_on(t77, t6);
			x4_8 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(8) as *const u8, t84, 64);
			let t85 = ix_on(t77, t6);
			x4_12 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(12) as *const u8, t85, 64);
			let t86 = ix_on(t77, t6);
			x4_16 = ld_u64((t81.as_ptr() as *const u8).wrapping_add(16) as *const u8, t86, 64);
			let t87 = addrs_w(x4_16, t77);
			let t88 = ix_on(t77, t6);
			x4_24 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(24) as *const u8, t88, 64);
			let t89 = ix_on(t77, t6);
			x4_28 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(28) as *const u8, t89, 64);
			let t90 = ix_on(t77, t6);
			x4_32 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(32) as *const u8, t90, 64);
			let t91 = ix_on(t77, t6);
			x4_36 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(36) as *const u8, t91, 64);
			let t92 = ix_on(t77, t6);
			x4_40 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(40) as *const u8, t92, 64);
			let t93 = ix_on(t77, t6);
			x4_44 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(44) as *const u8, t93, 64);
			let t94 = ix_on(t77, t6);
			x4_48 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(48) as *const u8, t94, 64);
			let t95 = ix_on(t77, t6);
			x4_52 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(52) as *const u8, t95, 64);
			let t96 = ix_on(t77, t6);
			x4_56 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(56) as *const u8, t96, 64);
			let t97 = ix_on(t77, t6);
			x4_60 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(60) as *const u8, t97, 64);
		}
		let t98 = t23 & live;
		let t99 = x5;
		x5 = x5.wrapping_add(1u32);
		t23 = t23 & live;
	}
	res
}

/// `ukl_tg_exclusive_max`.
pub(super) unsafe fn i2a1babb70acd0c91(l: &Launch, lid0: u32, x0: R<8>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z8; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		x9 = i8ad9ca34aaa548ae(l, lid0, splat(u32::MAX), x7, x8);
		let t0 = cgt_r(x9, x7);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3 = cge_r(t1, t2);
		let t4 = t3 & t0;
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = i8ad9ca34aaa548ae(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z8;
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			x10 = bsl_r(t8, t6, x10);
		}
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(31u32);
		let t11 = ceq_r(t9, t10);
		let t12 = live & t11;
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x7)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (arg8.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17 = cgt_r(t16, x10);
	let mut t18 = Z8;
	let t19 = !t17;
	{
		let t20 = splat(x11);
		t18 = bsl_r(t17, t20, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 32];
	let t22 = words8(x15_0);
	for j in 0..32 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..32 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `own_live`.
pub(super) unsafe fn i2aad1194bc3854f8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<16>, x4: R<8>) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6 = Z8;
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x5 = i0cba2264dbfaccfc(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = i3ab814a9fa019e6a(l, lid0, t0, x0, x6);
		let t3 = i3ea98e78b403d03a(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i2ad8ce84b6a27182(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = i4406fdc793b5f108(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z8);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i2b3c891a1ebf2e24(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z8; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z16; 6];
	let mut live = k;
	let mut res = Z8;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = ib4bdd4627174fc5d(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z8;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<8> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i4d19d0b713370abe(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<8> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i9d629a2c63ae4274(l, lid0, t8, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = icd6e635f34d0715f(l, lid0, t8, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<8> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z8) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<8> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = i9ca70abf4755cbd7(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<8> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_doc`.
pub(super) unsafe fn i2bdd7fc62ab67cc4(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: R<16>, x2: R<16>, x3: R<8>) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<8> = lo(t6);
	let t8 = x1 + cat_w(t7, Z8);
	let t9 = lda_u64(t8, live);
	let t10: R<8> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = id82e3f7ba45cd0d0(l, lid0, live, t11, t10);
	let t13 = t0 * x3;
	let t14 = splat(4u32);
	let t15 = t13 + t14;
	let t16 = t0 * t15;
	let t17 = t5 + t16;
	let t18: R<8> = lo(t17);
	let t19 = x1 + cat_w(t18, Z8);
	let t20 = lda_u64(t19, live);
	let t21 = t0 * x3;
	let t22 = splat(2u32);
	let t23 = t21 + t22;
	let t24 = t0 * t23;
	let t25 = t5 + t24;
	let t26: R<8> = lo(t25);
	let t27 = x1 + cat_w(t26, Z8);
	let t28 = lda_u64(t27, live);
	let t29: R<8> = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = id82e3f7ba45cd0d0(l, lid0, live, t30, t29);
	let t32 = t0 * x3;
	let t33 = splat(6u32);
	let t34 = t32 + t33;
	let t35 = t0 * t34;
	let t36 = t5 + t35;
	let t37: R<8> = lo(t36);
	let t38 = x1 + cat_w(t37, Z8);
	let t39 = lda_u64(t38, live);
	let t40 = t0 * x3;
	let t41 = splat(3u32);
	let t42 = t40 + t41;
	let t43 = t0 * t42;
	let t44 = t5 + t43;
	let t45: R<8> = lo(t44);
	let t46 = x1 + cat_w(t45, Z8);
	let t47 = lda_u64(t46, live);
	let t48: R<8> = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = id82e3f7ba45cd0d0(l, lid0, live, t49, t48);
	let t51 = id8ae0fef815d7d2c(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn i2c0bac028ddc62eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i3021422fab473a0a(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `src_diff`.
pub(super) unsafe fn i2d2c7354e7de19b9(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<8> {
	let [mut x2, mut x3] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i692add01555605f3(l, lid0, t4, t6, x1);
		res = bsl_r(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t8 = i296d6b0bc70df6d9(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let mut t9 = Z8;
		let t10 = live & x3;
		let t11 = live & !x3;
		{
			let t12 = splat((-1i32) as u32);
			t9 = bsl_r(t10, t12, t9);
		}
		{
			let t13 = splat(1i32 as u32);
			t9 = bsl_r(t11, t13, t9);
		}
		res = bsl_r(live, t9, res);
		live = live & !live;
	}
	res
}

/// `merge_stats_items_inner`.
pub(super) unsafe fn i2d6a55603a220c8d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i595cc01f1126dbf6(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `replace_rows_replace_inner`.
pub(super) unsafe fn i2e034fa93b52ca9a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x16: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [Z8; 8];
	let [mut x17, mut x18] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x16 = x15_0 as u32;
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x17, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x18, splat(u32::MAX));
	x19 = i112ab5d1cad8a56e(l, lid0, splat(u32::MAX), x17);
	x20 = t0;
	x21 = x9;
	let mut t22 = live;
	loop {
		let t23 = iota(x21);
		let t24 = clt_r(t23, x19);
		t22 = t22 & t24;
		if !any(&t22) { break; }
		let t25 = splat64(0u64);
		let t26 = i0b70d9eead094989(l, lid0, t22, arg0, x16, x17, t23, x15_8, x15_12, t25, t0);
		let t27 = x20 + t26;
		x20 = bsl_r(t22, t27, x20);
		let t28 = t22 & live;
		x21 = x21.wrapping_add(x10);
	}
	let t29 = i72356638ef934b81(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t29);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t30 = iota(x9);
		let t31 = ceq_r(t30, t0);
		let t32 = live & t31;
		{
			let t33 = i296acb2791c43ba4(l, lid0, t32, x18, x20);
			let t34 = bits(&t32);
			if t34 != 0 {
			    let j = 31 - t34.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t33)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x23 = t0;
	x24 = 0u32;
	let mut t35 = live;
	loop {
		let t36 = splat(x24);
		let t37 = clt_r(t36, x19);
		t35 = t35 & t37;
		if !any(&t35) { break; }
		x25 = x9.wrapping_add(x24);
		let t38 = iota(x25);
		let t39 = clt_r(t38, x19);
		let mut t40 = Z8;
		let t41 = t35 & t39;
		let t42 = t35 & !t39;
		if any(&t41) {
			let t43 = splat64(0u64);
			let t44 = i0b70d9eead094989(l, lid0, t41, arg0, x16, x17, t38, x15_8, x15_12, t43, t0);
			t40 = bsl_r(t41, t44, t40);
		}
		{
			t40 = bsl_r(t42, t0, t40);
		}
		x26 = t40;
		let t45 = i3ebf1609fc7aaec5(l, lid0, t35, x26, x9, x10, arg8);
		let t46 = iota(0u32);
		let t47 = ix_on(t35, t46);
		x27_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t47, 8);
		let t48 = ix_on(t35, t46);
		x27_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t48, 8);
		let t49 = cne_r(x26, t0);
		let t50 = splat(if x22 != 4294967295u32 { u32::MAX } else { 0 });
		let t51 = t49 & t50;
		let t52 = t35 & t51;
		if any(&t52) {
			let t53 = splat(x22);
			let t54 = t53 + x23;
			let t55 = t54 + x27_0;
			let t56 = i4f2001f47aaf6ffa(l, lid0, t52, arg0, x16, x17, t38, x15_8, x15_12, x18, t55);
		}
		x23 = x23 + x27_4;
		let t57 = t35 & live;
		x24 = x24.wrapping_add(x10);
	}
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn i2e6e3deea1f06701(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(1u32);
	let t1 = x0 + t0;
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(400u32);
	res = t4 + t3;
	return res;
}

/// `claim`.
pub(super) unsafe fn i2eae0f7f2024913d(l: &Launch, lid0: u32, k: R<8>, arg5: *const u8, x1: u32, x2: R<8>, x3: R<8>) -> R<8> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x5 + x3;
		let t3 = splat(1u32);
		let t4 = t2 - t3;
		let t5 = x3 - t3;
		let t6 = !t5;
		x6 = t4 & t6;
		let t7: R<8> = lo(x6);
		let t8: R<8> = lo(x2);
		let t9 = cat_w(t7, Z8) + cat_w(t8, Z8);
		let t10 = i8f193d3a8e64f642(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = x6 + x2;
			let t16 = splat64(x4 as usize as u64);
			x7 = i30ea9693f124dffb(l, lid0, t14, t16, x5, t15);
			let t17 = ceq_r(x7, x5);
			let t18 = t14 & t17;
			{
				res = bsl_r(t18, x6, res);
				live = live & !t18;
			}
			let t19 = t14 & live;
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `cache_commit_commit_inner`.
pub(super) unsafe fn i2ef66eaa344c2cf1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x10 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = splat64(arg0 as usize as u64);
		let t11 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = id82e3f7ba45cd0d0(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = x10 + splat64(328u64);
		let t14: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		let t15 = splat64((arg2 as *const u64).read_unaligned());
		sta_u64(t13, live, t15);
		let t16 = x10 + splat64(336u64);
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t18 = splat64(0u64);
		sta_u64(t16, live, t18);
	}
}

/// `k0_pass_place_items_n`.
pub(super) unsafe fn i2f612c3872f74583(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x9 = Z8;
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i6faf95624718c2a6(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	let t7 = x6 + splat64(320u64);
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(320u64 as u64 as usize));
	let t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10 = ne64(t9, splat64(18446744073709551615u64));
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15: R<8>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words16(x6);
			let t18 = words8(x9);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as usize as u64);
				let t22 = splat(t18[j]);
				let t23 = i59e26fd0a64bf471(l, lid0, splat(u32::MAX), t21, t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t15 = regs8(t19);
		} else {
			t15 = i59e26fd0a64bf471(l, lid0, t13, x6, x9);
		}
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `merge_sort_items_n`.
pub(super) unsafe fn i3021422fab473a0a(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = idafc51b2bb995be7(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i3030b5bb4997407d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<16> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<8> = lo(t7);
	let t9 = x0 + cat_w(t8, Z8);
	let t10 = lda_u8(t9, live);
	let t11 = Z8;
	let t12 = cne_r(t10, t11);
	let mut t13 = Z16;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		let t16 = t0 * x1;
		let t17: R<8> = lo(t16);
		let t18 = x3 + cat_w(t17, Z8);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = t21 * x1;
		let t23: R<8> = lo(t22);
		let t24 = x3 + cat_w(t23, Z8);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i30393d867bff4f74(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z16; 5];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		let t5 = lt64(x4, x5);
		let t6 = t5 & live;
		if !any(&t6) { break; }
		let t7 = x4 + x5;
		let t8 = splat(2u32);
		let (mut t9xl, mut t9xh, mut t9yl, mut t9yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t9xl.as_mut_ptr().add(0), t7[0]); vst1q_u32(t9xh.as_mut_ptr().add(0), t7[8]); vst1q_u32(t9yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t9yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(4), t7[1]); vst1q_u32(t9xh.as_mut_ptr().add(4), t7[9]); vst1q_u32(t9yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t9yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(8), t7[2]); vst1q_u32(t9xh.as_mut_ptr().add(8), t7[10]); vst1q_u32(t9yl.as_mut_ptr().add(8), t8[2]); vst1q_u32(t9yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(12), t7[3]); vst1q_u32(t9xh.as_mut_ptr().add(12), t7[11]); vst1q_u32(t9yl.as_mut_ptr().add(12), t8[3]); vst1q_u32(t9yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(16), t7[4]); vst1q_u32(t9xh.as_mut_ptr().add(16), t7[12]); vst1q_u32(t9yl.as_mut_ptr().add(16), t8[4]); vst1q_u32(t9yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(20), t7[5]); vst1q_u32(t9xh.as_mut_ptr().add(20), t7[13]); vst1q_u32(t9yl.as_mut_ptr().add(20), t8[5]); vst1q_u32(t9yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(24), t7[6]); vst1q_u32(t9xh.as_mut_ptr().add(24), t7[14]); vst1q_u32(t9yl.as_mut_ptr().add(24), t8[6]); vst1q_u32(t9yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(28), t7[7]); vst1q_u32(t9xh.as_mut_ptr().add(28), t7[15]); vst1q_u32(t9yl.as_mut_ptr().add(28), t8[7]); vst1q_u32(t9yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t9xh[j] as u64) << 32 | t9xl[j] as u64) as u64).checked_div(((t9yh[j] as u64) << 32 | t9yl[j] as u64) as u64).unwrap_or(0) as u64; t9xl[j] = q as u32; t9xh[j] = (q >> 32) as u32; }
		let t10: R<8> = R([vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4)), vld1q_u32(t9xl.as_ptr().add(8)), vld1q_u32(t9xl.as_ptr().add(12)), vld1q_u32(t9xl.as_ptr().add(16)), vld1q_u32(t9xl.as_ptr().add(20)), vld1q_u32(t9xl.as_ptr().add(24)), vld1q_u32(t9xl.as_ptr().add(28))]);
		let t11: R<8> = R([vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4)), vld1q_u32(t9xh.as_ptr().add(8)), vld1q_u32(t9xh.as_ptr().add(12)), vld1q_u32(t9xh.as_ptr().add(16)), vld1q_u32(t9xh.as_ptr().add(20)), vld1q_u32(t9xh.as_ptr().add(24)), vld1q_u32(t9xh.as_ptr().add(28))]);
		x6 = cat_w(t10, t11);
		let t12 = x6 * splat64(32u64);
		let t13 = x3 + t12;
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = t15 & live;
		if any(&t16) {
			x4 = x6 + splat64(1u64);
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = x4 * splat64(32u64);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t17 & t21;
	let mut t23 = Z16;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26 = x4 * splat64(32u64);
		let t27 = x3 + t26;
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `ukl_atomic_cas`.
pub(super) unsafe fn i30ea9693f124dffb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let t2 = words8(x2);
	let mut t3 = [0u32; 32];
	let t4 = words8(live);
	for j in 0..32 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4)), vld1q_u32(t3.as_ptr().add(8)), vld1q_u32(t3.as_ptr().add(12)), vld1q_u32(t3.as_ptr().add(16)), vld1q_u32(t3.as_ptr().add(20)), vld1q_u32(t3.as_ptr().add(24)), vld1q_u32(t3.as_ptr().add(28))]);
	return res;
}

/// `k0_pass_count_items_n`.
pub(super) unsafe fn i31231b97ab777833(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x9 = Z8;
	let [mut x6, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i6faf95624718c2a6(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i5666b9a2c516bdc8(l, lid0, live, x7);
	res = i59e26fd0a64bf471(l, lid0, live, x6, x9);
	return res;
}

/// `stat_items`.
pub(super) unsafe fn i315b21c8ed3259c4(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t1, 36);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t3, 36);
	let t5 = t2 * t4;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t6, 36);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t8, 36);
	let t10 = t7 * t9;
	let t11 = t5 + t10;
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t12, 36);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t14, 36);
	let t16 = t13 * t15;
	res = t11 + t16;
	return res;
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn i31689b67a3518fc5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = ie5864b40441d90c9(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = if446495c980f9979(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = if641a39680684fdd(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t28, t29, t33);
	i6d724a9d46288502(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn i3178496b69a16f39(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z8;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = iac1e5aade7120a4a(l, lid0, live, x9);
					}
					if t6 {
						i9d87fe6f1590986e(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = ie085129e4fb6e3a7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z8;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z8;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<8>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i729803cf1fbf4178(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i729803cf1fbf4178(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i9d87fe6f1590986e(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rows_init`.
pub(super) unsafe fn i31f7ecf9f658f00d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: R<16>, x4: R<8>, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, live);
		let t5 = splat(255u32);
		let t6 = t4 & t5;
		let t7 = splat(x6.wrapping_mul(776u32));
		let t8 = x2 + t7;
		let t9 = Z8;
		let t10 = t8 + t9;
		let t11: R<8> = lo(t10);
		let t12 = x0 + cat_w(t11, Z8);
		sta_u32(t12, live, t6);
		let t13 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t14 = lda_u32(t13, live);
		let t15 = splat(65540u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = Z8;
		let t18 = live & t16;
		let t19 = live & !t16;
		{
			let t20 = splat((-2147483648i32) as u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = splat(0i32 as u32);
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = splat(x6.wrapping_mul(776u32));
		let t23 = x2 + t22;
		let t24 = splat(4u32);
		let t25 = t23 + t24;
		let t26: R<8> = lo(t25);
		let t27 = x0 + cat_w(t26, Z8);
		sta_u32(t27, live, t17);
		let t28 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t29 = splat(8u32);
	let t30 = x1 + t29;
	let t31: R<8> = lo(t30);
	let t32 = x0 + cat_w(t31, Z8);
	let t33 = splat(x5);
	sta_u32(t32, live, t33);
	let t34 = splat(20u32);
	let t35 = x1 + t34;
	let t36: R<8> = lo(t35);
	let t37 = x0 + cat_w(t36, Z8);
	sta_u32(t37, live, x4);
	let t38 = splat(24u32);
	let t39 = x1 + t38;
	i0bd272bbcaad3414(l, lid0, live, x0, t39, x2, x4, 8u32);
}

/// `delta_sort_start`.
pub(super) unsafe fn i32d7399e96adb9dd(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<8> = lo(x1);
	let t1 = x0 + cat_w(t0, Z8);
	let t2 = splat(64u32);
	sta_u32(t1, live, t2);
	let t3 = splat(4u32);
	let t4 = x1 + t3;
	let t5: R<8> = lo(t4);
	let t6 = x0 + cat_w(t5, Z8);
	let t7 = Z8;
	sta_u32(t6, live, t7);
}

/// `rr_next`.
pub(super) unsafe fn i32e31affdd7f14a0(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = i5542a65e67b32c5c(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = i5542a65e67b32c5c(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	let t3 = clt_r(x3, t2);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `ukl_reduce64`.
pub(super) unsafe fn i334935b70a5f8446(l: &Launch, lid0: u32, x0: u32, x1: R<16>, x2: R<16>) -> R<16> {
	let mut x3 = Z8;
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<16>;
	if ((x0) == (1u32)) {
		let mut t1 = Z16;
		let t2 = !x3;
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = Z16;
		let t4 = !x3;
		{
			t3 = bsl_w(x3, x2, t3);
		}
		{
			t3 = bsl_w(t4, x1, t3);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn i3538d1813139b185(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t1 = x1 + t0;
	let t2 = splat(2u32);
	let t3 = t1 - t2;
	let t4: R<8> = lo(t3);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `sk_count`.
pub(super) unsafe fn i363ca48f3b8439de(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>) {
	let mut x3 = Z8;
	let mut live = k;
	if !any(&live) { return; }
	x3 = iec9625c22b56c515(l, lid0, live, x1);
	let t0 = x0 + splat64(336u64);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t2: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	let t5 = lda_u32(t4, live);
	let t6 = i2283e16197af4ab3(l, lid0, live, x1);
	let t7: R<8> = lo(x2);
	let t8 = t6 * t7;
	let t9 = t5 + t8;
	let t10 = x0 + splat64(336u64);
	let t11: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t12: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t13 = cat_w(t11, t12);
	let t14 = t10 + t13;
	sta_u32(t14, live, t9);
}

/// `cache_sizes`.
pub(super) unsafe fn i36844aa0e66f1b26(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = Z8;
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = Z8;
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r])));
	let t8: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r])));
	let t9 = cat_w(t7, t8);
	let t10 = splat64((x2.as_mut_ptr() as *const u8) as usize as u64) + t9;
	let t11 = cat_w(lo(t10), hi(t10));
	res = i677c37294be3a55d(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i37bd73fb32ab1aa1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x5 = Z8;
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
		x3 = lda_u64(t3, t0);
		x4 = x2;
		loop {
			let mut t4 = splat(if x4 > 0u32 { u32::MAX } else { 0 });
			if (((x4) > (0u32))) {
				let t5 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64);
				let t6 = lda_u64(t5, t0);
				t4 = lt64s(x3, t6);
			}
			let t7 = t4 & t0;
			if !any(&t7) { break; }
			let t8 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64);
			let t9 = lda_u64(t8, t0);
			let t10 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
			sta_u64(t10, t0, t9);
			let t11 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t12 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		sta_u64(t12, t0, x3);
		let t13 = t0 & live;
		let t14 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t15 = Z8;
	x5 = t15;
	x6 = 0u32;
	let mut t16 = live;
	loop {
		let t17 = splat(x6);
		let t18 = clt_r(t17, x1);
		t16 = t16 & t18;
		if !any(&t16) { break; }
		let t19 = ceq_r(x5, t15);
		let t20 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
		let t21 = lda_u64(t20, t16);
		let t22 = splat(1u32);
		let t23 = x5 - t22;
		let t24 = splat(8u32);
		let t25 = t24 * t23;
		let t26 = splat(336u32);
		let t27 = t26 + t25;
		let t28: R<8> = lo(t27);
		let t29 = x0 + cat_w(t28, Z8);
		let t30 = lda_u64(t29, t16);
		let t31 = ne64(t21, t30);
		let t32 = t19 | t31;
		let t33 = t32 & t16;
		if any(&t33) {
			let t34 = x0 + splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64);
			let t35 = lda_u64(t34, t16);
			let t36 = x5;
			x5 = x5 - t16;
			let t37 = t24 * t36;
			let t38 = t26 + t37;
			let t39: R<8> = lo(t38);
			let t40 = x0 + cat_w(t39, Z8);
			sta_u64(t40, t16, t35);
		}
		let t41 = t16 & live;
		let t42 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t43 = splat(8u32);
	let t44 = t43 * x5;
	let t45 = splat(16u32);
	let t46 = t45 + t44;
	let t47 = x0 + splat64(320u64);
	let t48 = cat_w(lo(t46), Z8);
	sta_u64(t47, live, t48);
	let t49 = x0 + splat64(328u64);
	let t50 = cat_w(lo(x5), Z8);
	sta_u64(t49, live, t50);
	res = x5;
	return res;
}

/// `ord_a1`.
pub(super) unsafe fn i37f58540a19f5c26(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i197cfc02a2d88f23(l, lid0, live, t2);
	let t4: R<8> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32))));
	let t5 = Z8;
	let t6 = ceq_r(t4, t5);
	let mut t7 = Z8;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `consolidate_places_items_n`.
pub(super) unsafe fn i3869badf4e4e934a(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22 = iec923a33b47f9a1a(l, lid0, t14, t16, t21);
		let t23 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i1defd55ba1c63eef(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = t28 + t29;
		let t31 = t25 * t30;
		let t32: R<8>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words8(t22);
			let t35 = words8(t31);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = iec923a33b47f9a1a(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `k0_args`.
pub(super) unsafe fn i38ed46862e2b93bb(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>, x3: R<16>, x4: R<8>, x5: &mut R<8>) -> R<8> {
	let mut x8 = [[0u8; 48]; 32];
	let [mut x7, mut x9] = [Z8; 2];
	let mut x6 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x6 = splat64(0i64 as u64);
	let t0 = iota(x0i);
	let t1: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = i51ed1dabe5a19435(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = t6 & t8;
		if !any(&t6) { break; }
		let mut t9 = Z8;
		let t10: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t11: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x0b as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15 = i90ac1a6ee9ffe6d1(l, lid0, t6, t14, x7);
		let t16 = !t15;
		let t17 = t6 & t16;
		if any(&t17) {
			t9 = t9 | t17;
		}
		let t18: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
		if any(&t18) {
			loop {
				let t19 = words8(t18);
				for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t20 = ix_on(t18, t0);
				let t21 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t20, 200);
				let t22 = iota(0u32);
				let t23 = words8(t22);
				stj_u64(t18, t21, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 48));
				let t24 = cat_w(lo(x2), Z8);
				let t25 = words8(t22);
				stj_u64(t18, t24, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 48));
				let t26 = words8(t22);
				stj_u64(t18, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 48));
				let t27 = splat64(((-1i32) as i64) as u64);
				let t28 = words8(t22);
				stj_u64(t18, t27, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t28[j] as usize * 48));
				let t29 = x6 + splat64(1i64 as u64);
				let t30 = x6;
				x6 = bsl_w(t18, t29, x6);
				let t31 = words8(t22);
				stj_u64(t18, t30, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t31[j] as usize * 48));
				let t32 = cat_w(lo(x7), Z8);
				let t33 = words8(t22);
				stj_u64(t18, t32, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t33[j] as usize * 48));
				let t34: R<8> = R(core::array::from_fn(|r| vmulq_u32(t22[r], vdupq_n_u32(48))));
				let t35: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t22[r], vdupq_n_u32(48))));
				let t36 = cat_w(lo(t34), lo(t35));
				let t37 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t36;
				let t38 = cat_w(lo(t37), hi(t37));
				i6ca2dbef85233c18(l, lid0, t18, x1b, x1i, 2u32, t38);
				if !(0i32 != 0) { break; }
			}
			let mut t39 = t18;
			loop {
				x9 = ieba878a06f28fe39(l, lid0, t39, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t40 = cne_r(x9, t7);
				let t41 = t39 & t40;
				{
					res = bsl_r(t41, x9, res);
					live = live & !t41;
				}
				t39 = t39 & live;
				if any(&t39) {
					let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t39 = t39 & t42;
				}
				if !any(&t39) { break; }
			}
		}
		let t43 = t6 & live;
		let t44: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t45: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = splat64(x0b as usize as u64) + t46;
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = id33a55ee11405020(l, lid0, t43, t48, x4, x7);
		x7 = bsl_r(t43, t49, x7);
		t6 = t6 & live;
	}
	if any(&live) {
		let t50 = splat(4294967295u32);
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `merge_count_items_inner`.
pub(super) unsafe fn i38ef12e840dce19c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ida79c5b0ee1d25d2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_get`.
pub(super) unsafe fn i3973a44b69655956(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 128);
	i4020ca69da67609f(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 128);
	res = i9f4b759c72a7bdff(l, lid0, live, t4, x1, x2);
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
pub(super) unsafe fn i39bca867ad0e1653(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `intern_scan_items_n`.
#[inline]
pub(super) unsafe fn i3a115c8a34f3b4c5(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `refused`.
pub(super) unsafe fn i3a9ca5f6474f16e3(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = lda_u32(t3, live);
	let t5 = Z8;
	res = cne_r(t4, t5);
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i3ab814a9fa019e6a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z8; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z16; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	x2 = id82e3f7ba45cd0d0(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = if47e88e206054137(l, lid0, live, x3_0);
	x3_36 = i5c582d5f67deb08d(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = t15 & t16;
	let t18 = Z8;
	let t19 = cne_r(t17, t18);
	let mut t20 = Z8;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = id92fc9a4024f45f1(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 32];
	let t38 = words16(x3_0);
	let t39 = words16(x3_8);
	let t40 = words16(x3_16);
	let t41 = words16(x3_24);
	let t42 = words8(x3_32);
	let t43 = words8(x3_36);
	let t44 = words8(x3_40);
	let t45 = words8(x3_44);
	let t46 = words8(x3_48);
	let t47 = words16(x3_56);
	for j in 0..32 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[32 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[32 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[32 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..32 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `sk_few_add`.
pub(super) unsafe fn i3aec422fb0d8957c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: i64) -> R<8> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(16u64);
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = x0 + splat64(1360u64);
		let t5 = t4 + splat64((x3 as u64).wrapping_mul(16u64));
		let t6 = t5 + splat64(0u64.wrapping_mul(8u64));
		let t7 = lda_u64(t6, t0);
		let t8 = eq64(t7, x1);
		let t9 = t8 & t0;
		if any(&t9) {
			let t10 = x0 + splat64(1360u64);
			let t11 = t10 + splat64((x3 as u64).wrapping_mul(16u64));
			let t12 = t11 + splat64(1u64.wrapping_mul(8u64));
			let t13 = lda_u64(t12, t0);
			let t14 = t13 + splat64(x2 as u64);
			sta_u64(t12, t0, t14);
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t0, t15, res);
			live = live & !t0;
		}
		let t16 = t0 & live;
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = x0 + splat64(16u64);
		let t19 = lda_u64(t18, live);
		let t20 = eq64(t19, splat64(64u64));
		let t21 = t20 & live;
		if any(&t21) {
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t22, res);
			return res;
		}
		let t23 = x0 + splat64(1360u64);
		let t24 = x0 + splat64(16u64);
		let t25 = lda_u64(t24, live);
		let t26 = t25 * splat64(16u64);
		let t27 = t23 + t26;
		let t28 = t27 + splat64(0u64.wrapping_mul(8u64));
		sta_u64(t28, live, x1);
		let t29 = x0 + splat64(1360u64);
		let t30 = x0 + splat64(16u64);
		let t31 = lda_u64(t30, live);
		let t32 = t31 * splat64(16u64);
		let t33 = t29 + t32;
		let t34 = t33 + splat64(1u64.wrapping_mul(8u64));
		let t35 = splat64(x2 as u64);
		sta_u64(t34, live, t35);
		let t36 = x0 + splat64(16u64);
		let t37 = lda_u64(t36, live);
		let t38 = t37;
		let t39 = t37 + splat64(1u64);
		sta_u64(t36, live, t39);
		let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t40, res);
		return res;
	}
	res
}

/// `sk_clear_form`.
pub(super) unsafe fn i3b6795fd19491958(l: &Launch, lid0: u32, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>, x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = Z8;
	let mut live = splat(u32::MAX);
	let t0 = x3 - x2;
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = Z8;
	let t4 = !t2;
	{
		let t5 = splat(1u32);
		let t6 = x2 + t5;
		let t7: R<8> = lo(t6);
		let t8 = x1 + cat_w(t7, Z8);
		let t9 = lda_u8(t8, t2);
		t3 = bsl_r(t2, t9, t3);
	}
	{
		let t10 = splat(4294967295u32);
		t3 = bsl_r(t4, t10, t3);
	}
	x6 = t3;
	let t11 = splat(1u32);
	let t12 = ceq_r(x6, t11);
	if any(&t12) {
		x7 = x4;
		loop {
			let t13 = iota(x7);
			let t14 = splat(4096u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = x0 + splat64(2384u64);
			let t17: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r])));
			let t18: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r])));
			let t19 = cat_w(t17, t18);
			let t20 = t16 + t19;
			let t21 = Z8;
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = t22 & t25;
			if !any(&t22) { break; }
			let t26 = x0 + splat64(2384u64);
			let t27: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r])));
			let t28: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r])));
			let t29 = cat_w(t27, t28);
			let t30 = t26 + t29;
			let t31 = Z8;
			sta_u32(t30, t22, t31);
			let t32 = t22 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x6, t33);
	if any(&t34) {
		x8 = x4;
		loop {
			let t35 = iota(x8);
			let t36 = splat(8192u32);
			let t37 = clt_r(t35, t36);
			if !all(&t37) { break; }
			let t38 = x0 + splat64(51536u64);
			let t39: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r])));
			let t40: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r])));
			let t41 = cat_w(t39, t40);
			let t42 = t38 + t41;
			let t43 = Z8;
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = t44 & t47;
			if !any(&t44) { break; }
			let t48 = x0 + splat64(51536u64);
			let t49: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r])));
			let t50: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r])));
			let t51 = cat_w(t49, t50);
			let t52 = t48 + t51;
			let t53 = Z8;
			sta_u32(t52, t44, t53);
			let t54 = t44 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `rr_child`.
pub(super) unsafe fn i3c514a24a5552fbd(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>, x2: u32) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x3 = ia6f162907a62499a(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i877fb0a514748ef1(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i32e31affdd7f14a0(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `ukl_sg_sum_native`.
#[inline]
pub(super) unsafe fn i3c8129a70acec6d3(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let mut t2: u32 = 0;
	for j in 0..32 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `sk_vput`.
pub(super) unsafe fn i3d04a19cad9993a6(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, mut x1: R<8>, mut x2: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	loop {
		let t0 = ge64(x2, splat64(128u64));
		let t1 = t0 & live;
		if !any(&t1) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<8> = lo(t2);
		let t4: R<8> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = splat(1u32);
		let t6 = x1 + t5;
		let t7 = x1;
		x1 = t6;
		let t8: R<8> = lo(t7);
		let t9 = x0 + cat_w(t8, Z8);
		sta_u8(t9, live, t4);
		x2 = shr64(x2, 7u64 as u32);
	}
	let t10: R<8> = lo(x2);
	let t11: R<8> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t12 = splat(1u32);
	let t13 = x1 + t12;
	let t14 = x1;
	x1 = t13;
	let t15: R<8> = lo(t14);
	let t16 = x0 + cat_w(t15, Z8);
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

