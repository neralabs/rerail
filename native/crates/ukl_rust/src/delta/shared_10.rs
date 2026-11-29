//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_atom`.
pub(super) unsafe fn ia8f3011f2b7d1ebc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i6d3c206988d70abb(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = and_r(t0, t2);
		{
			res = bsl_r(t3, x8, res);
			live = bic_r(live, t3);
		}
		t0 = and_r(t0, live);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = and_r(t0, t4);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(0u32);
			let t7 = words8(t6);
			stj_u64(live, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t7[j] as usize * 48));
			let t8 = cat_w(lo(x2), [Z; 8]);
			let t9 = words8(t6);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t9[j] as usize * 48));
			let t10 = words8(t6);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t10[j] as usize * 48));
			let t11 = splat64(((-1i32) as i64) as u64);
			let t12 = words8(t6);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t6);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t13[j] as usize * 48));
			let t14 = words8(t6);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t14[j] as usize * 48));
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t6[r], vdupq_n_u32(48)));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t6[r], vdupq_n_u32(48)));
			let t17 = cat_w(lo(t15), lo(t16));
			let t18 = add64(splat64((x9.as_mut_ptr() as *const u8) as usize as u64), t17);
			let t19 = cat_w(lo(t18), hi(t18));
			i240b7065c10228f7(l, lid0, live, x1b, x1i, 1u32, t19);
			if !(0i32 != 0) { break; }
		}
		x10 = i0c4f6cf5bafe883b(l, lid0, live, &mut (*x0), x5, 30u32);
		let t20 = splat(4294967295u32);
		let t21 = ceq_r(x10, t20);
		let mut t22 = [Z; 8];
		let t23 = and_r(live, t21);
		let t24 = bic_r(live, t21);
		{
			t22 = bsl_r(t23, t20, t22);
		}
		if any(&t24) {
			let t25 = ifaca1346c52a5be0(l, lid0, t24, &mut (*x0), x1b, x1i, x2, x3, x10, &mut (*x6));
			t22 = bsl_r(t24, t25, t22);
		}
		res = bsl_r(live, t22, res);
		live = bic_r(live, live);
	}
	res
}

/// `bi_kept`.
pub(super) unsafe fn ia97fc08ff9cf3070(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = ife5d9eed14f79788(l, lid0, live, t0, t1, x2);
	let t3 = and_r(live, t2);
	let mut t4: [uint32x4_t; 8] = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = ife5d9eed14f79788(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `cand_key`.
pub(super) unsafe fn ia9d38f32e5be715b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x4, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	if any(&t5) {
		let t7: [uint32x4_t; 8];
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words8(x4);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat(t9[j]);
				let t13 = i39621884ef14baf5(l, lid0, splat(u32::MAX), arg0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24)), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs8(t10);
		} else {
			t7 = i0d77eb39adecdb16(l, lid0, t5, arg0, x1b, x1i, x4);
		}
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t14 = splat(4294967295u32);
		t4 = bsl_r(t6, t14, t4);
	}
	x6 = t4;
	let t15 = splat(4294967295u32);
	let t16 = ceq_r(x6, t15);
	let mut t17 = [Z; 8];
	let t18 = and_r(live, t16);
	let t19 = bic_r(live, t16);
	{
		let t20 = splat(0i32 as u32);
		t17 = bsl_r(t18, t20, t17);
	}
	if any(&t19) {
		let t21 = i1ea0ee35c340f8df(l, lid0, t19, arg0, x2, x3, x6, &mut (*x5));
		t17 = bsl_r(t19, t21, t17);
	}
	res = t17;
	return res;
}

/// `sk_vlen`.
pub(super) unsafe fn iaa18cfc11e03495d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		let t0 = ge64(x0, splat64(128u64));
		let t1 = and_r(t0, live);
		if !any(&t1) { break; }
		let t2 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn iaa2f8b4993a631b0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(352u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn iaa4b86f446625564(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	res = lda_u32(t0, live);
	return res;
}

/// `intern_scan_items_n`.
#[inline]
pub(super) unsafe fn iaaec55c7815c8f8e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn iaaf77e490668ede2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
	let mut x4 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x4 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = i6e57cc9e5a5058e3(l, lid0, live, x0, x2b, x2i, x4);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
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
		let t14: [uint32x4_t; 8] = [vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))];
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = add64(splat64(x2b.wrapping_add(4u64 as usize) as usize as u64), t26);
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t31 = cat_w(t29, t30);
		let t32 = add64(t28, t31);
		let t33 = lda_u32(t32, t7);
		let t34: [uint32x4_t; 16];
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
				let t48 = id0daf3a3045c7a27(l, lid0, splat(u32::MAX), t43, t44, t45, t46, t47);
				t41[j] = vgetq_lane_u32::<0>(t48[0]);
				t41[32 + j] = vgetq_lane_u32::<0>(t48[8]);
			}
			t34 = regs16(t41);
		} else {
			t34 = id0daf3a3045c7a27(l, lid0, t7, x0, t10, t14, t23, t33);
		}
		t5 = bsl_w(t7, t34, t5);
	}
	let t49 = iota(x1i);
	let t50 = ix_on(live, t49);
	let t51 = ld_u64(x1b as *const u8, t50, 40);
	let t52 = ix_on(live, t49);
	let t53 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t52, 40);
	let t54 = splat(8u32);
	let t55 = mul_r(t54, x3);
	let t56 = add_r(t53, t55);
	let t57: [uint32x4_t; 8] = lo(t56);
	let t58 = add64(t51, cat_w(t57, [Z; 8]));
	sta_u64(t58, live, t5);
}

/// `keys_of`.
pub(super) unsafe fn iab5d927c3ba020ce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = i37147ea1b8c0618a(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64(24u64));
		let t7 = lda_u32(t6, live);
		let t8 = splat(x4);
		let t9 = clt_r(t8, t7);
		let t10 = and_r(t9, live);
		if !any(&t10) { break; }
		let t11 = ix_on(live, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(live, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		x5 = i3df1647a615bb8d1(l, lid0, live, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		loop {
			let t24 = splat(x7);
			let t25 = clt_r(t24, x5);
			let t26 = and_r(t25, x6);
			let t27 = and_r(t26, live);
			if !any(&t27) { break; }
			let t28 = ix_on(live, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t32);
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r]));
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r]));
			let t37 = cat_w(t35, t36);
			let t38 = add64(t34, t37);
			let t39 = add64(t38, splat64((x7 as u64).wrapping_mul(4u64)));
			let t40 = lda_u32(t39, live);
			let t41 = splat(x7);
			x6 = ceq_r(t40, t41);
			let t42 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x3 = orr_r(x3, x6);
		let t43 = ix_on(live, t1);
		let t44 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = t44;
		let t46 = splat(1u32);
		let t47 = add_r(t44, t46);
		let t48 = words8(t1);
		stj_u32(live, t47, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 184));
		let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t51 = cat_w(lo(t49), lo(t50));
		let t52 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64), t51);
		let t53 = cat_w(lo(t52), hi(t52));
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
		let t56 = cat_w(t54, t55);
		let t57 = add64(t53, t56);
		sta_u32(t57, live, x5);
		let t58 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t59 = splat(8u32);
	let t60 = cle_r(x2, t59);
	let t61 = mvn_r(x3);
	let t62 = and_r(t60, t61);
	let t63 = and_r(t62, live);
	if any(&t63) {
		x8 = 0u32;
		loop {
			let t64 = splat(x8);
			let t65 = clt_r(t64, x2);
			let t66 = and_r(t65, live);
			if !any(&t66) { break; }
			let t67 = ix_on(live, t1);
			let t68 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t67, 184);
			let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t71 = cat_w(lo(t69), lo(t70));
			let t72 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t71);
			let t73 = cat_w(lo(t72), hi(t72));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t68[r]));
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t68[r]));
			let t76 = cat_w(t74, t75);
			let t77 = add64(t73, t76);
			let t78 = add64(t77, splat64((x8 as u64).wrapping_mul(4u64)));
			let t79 = splat(x8);
			sta_u32(t78, live, t79);
			let t80 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t81 = ix_on(live, t1);
		let t82 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t81, 184);
		let t83 = t82;
		let t84 = splat(1u32);
		let t85 = add_r(t82, t84);
		let t86 = words8(t1);
		stj_u32(live, t85, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t86[j] as usize * 184));
		let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64), t89);
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t83[r]));
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t83[r]));
		let t94 = cat_w(t92, t93);
		let t95 = add64(t91, t94);
		sta_u32(t95, live, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `cache_slots_at`.
pub(super) unsafe fn iabc9d291156ba946(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(360u64));
	let t1 = lda_u64(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = splat(32u32);
	res = add_r(t2, t3);
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn iabfdc80c732a2e90(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
	let t1 = i88b8f65aea6959eb(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = idce874f47629a28d(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = and_r(live, t5);
	{
		res = bsl_r(t6, x3, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t7 = i7f8817a55ec199c9(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = sub_r(x3, x4);
		let t9 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = mul_r(t8, t9);
		let t11 = add_r(x4, t10);
		let t12 = add_r(t11, x5);
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_vlen`.
pub(super) unsafe fn iac5494b1e7f66672(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words16(x0);
				let mut x0_j: u64 = (t3[32 + j] as u64) << 32 | t3[j] as u64;
				let t4 = words8(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words16(x0);
				t6[j] = x0_j as u32;
				t6[32 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs16(t6);
				let mut t7 = words8(x1);
				t7[j] = x1_j as u32;
				x1 = regs8(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = and_r(t0, t8);
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = sub_r(x1, t0);
		let t10 = and_r(t0, live);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn iac6328847eb958b4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i8d9c649eff7b3de5(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = if603fa5a2cbdef92(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i3aa3db96d2048988(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = i3aa3db96d2048988(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = if446697f461d4b94(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ie56fccb7fd9ac568(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t35 = splat(24u32);
		x14 = i586c31f8b5cdc305(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = and_r(live, t36);
		if any(&t37) {
			let t38 = i6ec95f82969cc5c1(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			let t39 = ix_on(t37, t14);
			let t40 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on(t37, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t37, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = ix_on(t37, t14);
			let t46 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t45, 64);
			let t47 = ie56fccb7fd9ac568(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			if20c5e367a162b43(l, lid0, t37, t38.as_ptr() as *const u8, 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = bic_r(live, t36);
		if any(&t48) {
			let t49 = i6ddc94641ac60ef4(l, lid0, t48, t10.as_ptr() as *const u8, 0u32, x12);
			let t50 = i4d752c00c001b9f6(l, lid0, t48, t31.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32);
			let t51 = ix_on(t48, t14);
			let t52 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t14);
			let t54 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on(t48, t14);
			let t56 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 40);
			let t57 = ix_on(t48, t14);
			let t58 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 40);
			let t59 = ifbe08c4a43bfefb1(l, lid0, t48, t10.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t14);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = ib0396d47fde2d2b9(l, lid0, t48, t17.as_ptr() as *const u8, 0u32);
			let t63 = mul_r(t61, t62);
			let t64 = sub_r(x9, x14);
			i9328c59da79d1038(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn iac6e7531e691d6ee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = eor_r(x5, x6);
	x8 = mul64(x7, splat64(11400714819323198485u64));
	x9 = shr64(x8, 29u64 as u32);
	x10 = eor_r(x8, x9);
	res = x10;
	return res;
}

/// `phase_ixoffs`.
pub(super) unsafe fn iacdcfa3ce88a45d8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 8]; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t1, 200);
	let t3 = splat(1u32);
	let t4 = add_r(t2, t3);
	let mut t5x = [0u32; 32];
	let mut t5y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t5x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t5y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..32 { t5x[j] = (t5x[j] as u32).checked_div(t5y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t5x.as_ptr().add(0)), vld1q_u32(t5x.as_ptr().add(4)), vld1q_u32(t5x.as_ptr().add(8)), vld1q_u32(t5x.as_ptr().add(12)), vld1q_u32(t5x.as_ptr().add(16)), vld1q_u32(t5x.as_ptr().add(20)), vld1q_u32(t5x.as_ptr().add(24)), vld1q_u32(t5x.as_ptr().add(28))];
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = add_r(t7, t3);
	let mut t9x = [0u32; 32];
	let mut t9y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t8[r]); }
	for j in 0..32 { t9x[j] = (t9x[j] as u32).checked_rem(t9y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4)), vld1q_u32(t9x.as_ptr().add(8)), vld1q_u32(t9x.as_ptr().add(12)), vld1q_u32(t9x.as_ptr().add(16)), vld1q_u32(t9x.as_ptr().add(20)), vld1q_u32(t9x.as_ptr().add(24)), vld1q_u32(t9x.as_ptr().add(28))];
	x7 = ibec3ddd9b3b20463(l, lid0, live, x0, x2b, x2i, x5);
	let t10 = i6e57cc9e5a5058e3(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = and_r(live, t10);
	{
		live = bic_r(live, t11);
	}
	if any(&live) {
		x8 = [Z; 8];
		let t12 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t12, 200);
		let mut t13 = live;
		loop {
			let t14 = bits(&t13);
			if t14.count_ones() <= 2 {
				let mut t15 = t14;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = words8(x3);
					let mut x3_j: u32 = t16[j];
					let t17 = words8(x5);
					let mut x5_j: u32 = t17[j];
					let t18 = words8(x6);
					let mut x6_j: u32 = t18[j];
					let t19 = words8(x8);
					let mut x8_j: u32 = t19[j];
					let t20 = words8(x9);
					let mut x9_j: u32 = t20[j];
					let t21 = words8(x10);
					let mut x10_j: u32 = t21[j];
					let t22 = words8(x11);
					let mut x11_j: u32 = t22[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64) as u64).wrapping_add(188u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(196u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t23 = words8(x8);
					t23[j] = x8_j as u32;
					x8 = regs8(t23);
					let mut t24 = words8(x9);
					t24[j] = x9_j as u32;
					x9 = regs8(t24);
					let mut t25 = words8(x10);
					t25[j] = x10_j as u32;
					x10 = regs8(t25);
					let mut t26 = words8(x11);
					t26[j] = x11_j as u32;
					x11 = regs8(t26);
				}
				break;
			}
			let t27 = clt_r(x8, x9);
			t13 = and_r(t13, t27);
			if !any(&t13) { break; }
			let t28 = add_r(x8, x9);
			x10 = core::array::from_fn(|r| vshlq_u32(t28[r], vdupq_n_s32(-1)));
			let t29 = iota(x1i);
			let t30 = ix_on(t13, t29);
			let t31 = ld_u64(x1b as *const u8, t30, 40);
			let t32 = ix_on(t13, t0);
			let t33 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t32, 200);
			let t34 = mul_r(x5, t33);
			let t35 = add_r(t34, x10);
			let t36 = splat(4u32);
			let t37 = mul_r(t36, t35);
			let t38 = add_r(x3, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = add64(t31, cat_w(t39, [Z; 8]));
			x11 = lda_u32(t40, t13);
			let t41 = ix_on(t13, t29);
			let t42 = ld_u64(x1b as *const u8, t41, 40);
			let t43 = ix_on(t13, t29);
			let t44 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t43, 40);
			let t45 = splat(8u32);
			let t46 = mul_r(t45, x11);
			let t47 = add_r(t44, t46);
			let t48: [uint32x4_t; 8] = lo(t47);
			let t49 = add64(t42, cat_w(t48, [Z; 8]));
			let t50 = lda_u64(t49, t13);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = ix_on(t13, t0);
			let t53 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t52, 200);
			let t54 = sub_r(t53, t3);
			let t55 = and_r(t51, t54);
			let t56 = clt_r(t55, x6);
			let t57 = and_r(t13, t56);
			{
				let t58 = add_r(x10, t3);
				x8 = bsl_r(t57, t58, x8);
			}
			let t59 = bic_r(t13, t56);
			{
				x9 = bsl_r(t59, x10, x9);
			}
		}
		let t60 = splat(32u32);
		let t61 = add_r(x7, t60);
		let t62 = i6772e0ee8726ad63(l, lid0, live, x0, t61, 4u32);
		let t63 = splat(4u32);
		let t64 = mul_r(t63, x6);
		let t65 = add_r(t62, t64);
		let t66: [uint32x4_t; 8] = lo(t65);
		let t67 = add64(x0, cat_w(t66, [Z; 8]));
		sta_u32(t67, live, x8);
	}
}

/// `reach`.
pub(super) unsafe fn iad46648e97b560da(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = and_r(t0, live);
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: [uint32x4_t; 8] = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = i7b32a62d965d1f0f(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `src_less`.
pub(super) unsafe fn iad5db1410d14d40a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = ib49d012c004632f4(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t0[r])));
	let t2 = ceq_r(x3, t0);
	let t3 = clt_r(x1, x2);
	let t4 = and_r(t2, t3);
	res = orr_r(t1, t4);
	return res;
}

/// `text_len`.
pub(super) unsafe fn iaed5db08cce573f1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = [Z; 8];
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i16f7d3ff32201b3a(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = and_r(t3, t5);
		t1 = and_r(t1, t6);
		if !any(&t1) { break; }
		let t7 = add_r(x4, x3);
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn iaeed08c78ce76a7e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 0u64;
	x2 = x1;
	x3 = x2.wrapping_add(40u64);
	x4 = i33671ffa77abe8e5(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn iaefd4c9faa29964a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = id40ccba59a3915ab(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = i1078e0cef239de12(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i24ece5afc9166e0f(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i24ece5afc9166e0f(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !any(&t17) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			i190b117db48276b6(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i24ece5afc9166e0f(l, lid0, t17, t23, x8, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = and_r(t17, t27);
			{
				let t29 = add_r(x8, t24);
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = bic_r(t17, t27);
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = add_r(x4, x5);
		let t32 = clt_r(x6, t31);
		let t33 = and_r(live, t32);
		let mut t34: [uint32x4_t; 8] = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i24ece5afc9166e0f(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn iaf72eb613d02cd50(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = i49603b0f526519b5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_size`.
pub(super) unsafe fn iafab7ef9b7ca4694(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i2325e05cfa4047cc(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = and_r(lo(x3), t0);
	let t2 = ne64(cat_w(t1, [Z; 8]), splat64(0u64));
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8: [uint32x4_t; 8];
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words8(t7);
			let mut t11 = [0u32; 32];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat(t10[j]);
				let t14 = i578e66c9c8169abb(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs8(t11);
		} else {
			t8 = i578e66c9c8169abb(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn iafcba6ee3104507b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = ic7527255a05b3484(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = and_r(t0, t2);
		{
			res = bsl_r(t3, x8, res);
			live = bic_r(live, t3);
		}
		t0 = and_r(t0, live);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = and_r(t0, t4);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			let t8 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t7, 200);
			let t9 = iota(0u32);
			let t10 = words8(t9);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w(lo(x2), [Z; 8]);
			let t12 = words8(t9);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t9);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64(((-1i32) as i64) as u64);
			let t15 = words8(t9);
			stj_u64(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words8(t9);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words8(t9);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((x9.as_mut_ptr() as *const u8) as usize as u64), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			i240b7065c10228f7(l, lid0, live, x1b, x1i, 1u32, t22);
			if !(0i32 != 0) { break; }
		}
		let t23 = iota(x0i);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(200)));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(200)));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = add64(splat64(x0b as usize as u64), t26);
		let t28 = cat_w(lo(t27), hi(t27));
		x10 = ibf4b9647280c1141(l, lid0, live, t28, x5, 30u32);
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let mut t31 = [Z; 8];
		let t32 = and_r(live, t30);
		let t33 = bic_r(live, t30);
		{
			t31 = bsl_r(t32, t29, t31);
		}
		if any(&t33) {
			let t34 = i07e11dd88f2dcd56(l, lid0, t33, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t31 = bsl_r(t33, t34, t31);
		}
		res = bsl_r(live, t31, res);
		live = bic_r(live, live);
	}
	res
}

/// `n_add`.
pub(super) unsafe fn ib0396d47fde2d2b9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(4u64));
	res = lda_u32(t3, live);
	return res;
}

/// `consolidate_stats_items_inner`.
pub(super) unsafe fn ib03f020ba45b9999(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = i05b9d71dd3c35479(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `scan_item`.
pub(super) unsafe fn ib07687cfdf1a2f72(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], mut x3: [uint32x4_t; 8]) -> [[u8; 32]; 32] {
	let mut x11 = [[0u8; 56]; 32];
	let mut x4_26: u16 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [[Z; 8]; 15];
	let mut live = k;
	let mut res: [[u8; 32]; 32] = [[0u8; 32]; 32];
	if !any(&live) { return res; }
	x4_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x4_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1 = clt_r(x3, x2);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let t3 = add64(x0, splat64(24u64));
		let t4 = lda_u64(t3, t2);
		let t5 = i818e22e34af1cf2a(l, lid0, t2, t4, x3);
		let t6 = iota(0u32);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		x4_0 = bsl_r(t2, t8, x4_0);
		let t9 = ix_on(t2, t6);
		let t10 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t9, 24);
		x4_4 = bsl_r(t2, t10, x4_4);
		let t11 = ix_on(t2, t6);
		let t12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t11, 24);
		x4_8 = bsl_r(t2, t12, x4_8);
		let t13 = ix_on(t2, t6);
		let t14 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t13, 24);
		x4_12 = bsl_r(t2, t14, x4_12);
		let t15 = ix_on(t2, t6);
		let t16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 24);
		x4_16 = bsl_r(t2, t16, x4_16);
		let t17 = ix_on(t2, t6);
		let t18 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t17, 24);
		x4_20 = bsl_r(t2, t18, x4_20);
		let mut t19 = [[0u8; 32]; 32];
		let t20 = words8(x4_0);
		let t21 = words8(x4_4);
		let t22 = words8(x4_8);
		let t23 = words8(x4_12);
		let t24 = words8(x4_16);
		let t25 = words8(x4_20);
		let t26 = words8(x4_24);
		let t27 = words8(x4_25);
		let t28 = words8(x4_28);
		for j in 0..32 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t26[j] != 0); (t19[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t27[j] != 0); (t19[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words8(t2);
		for j in 0..32 { if t29[j] != 0 { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = bic_r(live, t2);
	}
	if any(&live) {
		x3 = sub_r(x3, x2);
		let t30 = add64(x1, splat64(344u64));
		x5 = lda_u32(t30, live);
		let t31 = add64(x1, splat64(348u64));
		x6 = lda_u32(t31, live);
		let t32 = [Z; 8];
		let t33 = ceq_r(x3, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			let t35 = splat(488u32);
			let t36 = add_r(t35, x5);
			let t37 = if16703491b7286e9(l, lid0, t34, x1, t35, t36);
			let t38 = iota(0u32);
			let t39 = ix_on(t34, t38);
			let t40 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t39, 24);
			x4_0 = bsl_r(t34, t40, x4_0);
			let t41 = ix_on(t34, t38);
			let t42 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 24);
			x4_4 = bsl_r(t34, t42, x4_4);
			let t43 = ix_on(t34, t38);
			let t44 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(8) as *const u8, t43, 24);
			x4_8 = bsl_r(t34, t44, x4_8);
			let t45 = ix_on(t34, t38);
			let t46 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(12) as *const u8, t45, 24);
			x4_12 = bsl_r(t34, t46, x4_12);
			let t47 = ix_on(t34, t38);
			let t48 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(16) as *const u8, t47, 24);
			x4_16 = bsl_r(t34, t48, x4_16);
			let t49 = ix_on(t34, t38);
			let t50 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(20) as *const u8, t49, 24);
			x4_20 = bsl_r(t34, t50, x4_20);
			let t51 = splat(336u32);
			x4_28 = bsl_r(t34, t51, x4_28);
			let mut t52 = [[0u8; 32]; 32];
			let t53 = words8(x4_0);
			let t54 = words8(x4_4);
			let t55 = words8(x4_8);
			let t56 = words8(x4_12);
			let t57 = words8(x4_16);
			let t58 = words8(x4_20);
			let t59 = words8(x4_24);
			let t60 = words8(x4_25);
			let t61 = words8(x4_28);
			for j in 0..32 { (t52[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t53[j]); (t52[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t54[j]); (t52[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t55[j]); (t52[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t56[j]); (t52[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t57[j]); (t52[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t58[j]); (t52[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t59[j] != 0); (t52[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t60[j] != 0); (t52[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t52[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t61[j]); }
			let t62 = words8(t34);
			for j in 0..32 { if t62[j] != 0 { res[j] = (((t52.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = bic_r(live, t34);
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64 = ceq_r(x3, t63);
			let t65 = and_r(live, t64);
			if any(&t65) {
				let t66 = splat(488u32);
				let t67 = add_r(t66, x5);
				let t68 = add_r(t66, x5);
				let t69 = add_r(t68, x6);
				let t70 = if16703491b7286e9(l, lid0, t65, x1, t67, t69);
				let t71 = iota(0u32);
				let t72 = ix_on(t65, t71);
				let t73 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t72, 24);
				x4_0 = bsl_r(t65, t73, x4_0);
				let t74 = ix_on(t65, t71);
				let t75 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(4) as *const u8, t74, 24);
				x4_4 = bsl_r(t65, t75, x4_4);
				let t76 = ix_on(t65, t71);
				let t77 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(8) as *const u8, t76, 24);
				x4_8 = bsl_r(t65, t77, x4_8);
				let t78 = ix_on(t65, t71);
				let t79 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(12) as *const u8, t78, 24);
				x4_12 = bsl_r(t65, t79, x4_12);
				let t80 = ix_on(t65, t71);
				let t81 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(16) as *const u8, t80, 24);
				x4_16 = bsl_r(t65, t81, x4_16);
				let t82 = ix_on(t65, t71);
				let t83 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(20) as *const u8, t82, 24);
				x4_20 = bsl_r(t65, t83, x4_20);
				let t84 = splat(340u32);
				x4_28 = bsl_r(t65, t84, x4_28);
				let mut t85 = [[0u8; 32]; 32];
				let t86 = words8(x4_0);
				let t87 = words8(x4_4);
				let t88 = words8(x4_8);
				let t89 = words8(x4_12);
				let t90 = words8(x4_16);
				let t91 = words8(x4_20);
				let t92 = words8(x4_24);
				let t93 = words8(x4_25);
				let t94 = words8(x4_28);
				for j in 0..32 { (t85[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t86[j]); (t85[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t87[j]); (t85[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t88[j]); (t85[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t89[j]); (t85[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t90[j]); (t85[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t91[j]); (t85[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t92[j] != 0); (t85[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t93[j] != 0); (t85[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t85[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
				let t95 = words8(t65);
				for j in 0..32 { if t95[j] != 0 { res[j] = (((t85.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = bic_r(live, t65);
			}
			if any(&live) {
				let t96 = splat(2u32);
				let t97 = sub_r(x3, t96);
				x7 = core::array::from_fn(|r| vshlq_u32(t97[r], vdupq_n_s32(-1)));
				let t98 = i5103b4c9a40ad0c8(l, lid0, live, x0, x7);
				x8 = lo(t98);
				let t99 = sub_r(x3, t96);
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t99[r], vdupq_n_u32(1u32)));
				let t101 = splat(4u32);
				let t102 = mul_r(t101, t100);
				let t103 = add_r(x8, t102);
				let t104: [uint32x4_t; 8] = lo(t103);
				let t105 = add64(x1, cat_w(t104, [Z; 8]));
				x9 = lda_u32(t105, live);
				let t106 = sub_r(x3, t96);
				let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t106[r], vdupq_n_u32(1u32)));
				x10 = ceq_r(t107, t63);
				let mut t108 = [Z; 8];
				let t109 = and_r(live, x10);
				let t110 = bic_r(live, x10);
				{
					t108 = bsl_r(t109, t101, t108);
				}
				{
					t108 = bsl_r(t110, t32, t108);
				}
				x4_28 = add_r(x8, t108);
				let mut t111 = [Z; 8];
				let t112 = and_r(live, x10);
				let t113 = bic_r(live, x10);
				{
					let t114 = ceq_r(x9, t0);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r]));
					t111 = bsl_r(t112, t115, t111);
				}
				{
					let t116 = ceq_r(x9, t0);
					let t117 = splat(4294967294u32);
					let t118 = ceq_r(x9, t117);
					let t119 = orr_r(t116, t118);
					let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t119[r]));
					t111 = bsl_r(t113, t120, t111);
				}
				x4_24 = tst_r(t111, t111);
				let t121 = mvn_r(x4_24);
				let t122 = and_r(live, t121);
				if any(&t122) {
					let t123 = if16703491b7286e9(l, lid0, t122, x1, t32, t32);
					let t124 = iota(0u32);
					let t125 = ix_on(t122, t124);
					let t126 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t125, 24);
					x4_0 = bsl_r(t122, t126, x4_0);
					let t127 = ix_on(t122, t124);
					let t128 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t127, 24);
					x4_4 = bsl_r(t122, t128, x4_4);
					let t129 = ix_on(t122, t124);
					let t130 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(8) as *const u8, t129, 24);
					x4_8 = bsl_r(t122, t130, x4_8);
					let t131 = ix_on(t122, t124);
					let t132 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(12) as *const u8, t131, 24);
					x4_12 = bsl_r(t122, t132, x4_12);
					let t133 = ix_on(t122, t124);
					let t134 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(16) as *const u8, t133, 24);
					x4_16 = bsl_r(t122, t134, x4_16);
					let t135 = ix_on(t122, t124);
					let t136 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(20) as *const u8, t135, 24);
					x4_20 = bsl_r(t122, t136, x4_20);
					let mut t137 = [[0u8; 32]; 32];
					let t138 = words8(x4_0);
					let t139 = words8(x4_4);
					let t140 = words8(x4_8);
					let t141 = words8(x4_12);
					let t142 = words8(x4_16);
					let t143 = words8(x4_20);
					let t144 = words8(x4_24);
					let t145 = words8(x4_25);
					let t146 = words8(x4_28);
					for j in 0..32 { (t137[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t138[j]); (t137[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t139[j]); (t137[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t140[j]); (t137[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t141[j]); (t137[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t142[j]); (t137[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t143[j]); (t137[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t144[j] != 0); (t137[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t145[j] != 0); (t137[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t137[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t146[j]); }
					let t147 = words8(t122);
					for j in 0..32 { if t147[j] != 0 { res[j] = (((t137.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, t122);
				}
				if any(&live) {
					let t148 = ic155944f13f14c6a(l, lid0, live, x0, x7);
					let t149 = words8(live);
					for j in 0..32 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t150 = [Z; 8];
					let t151 = and_r(live, x10);
					let t152 = bic_r(live, x10);
					if any(&t151) {
						let t153 = iota(0u32);
						let t154 = ix_on(t151, t153);
						let t155 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t154, 56);
						t150 = bsl_r(t151, t155, t150);
					}
					if any(&t152) {
						let t156 = iota(0u32);
						let t157 = ix_on(t152, t156);
						let t158 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t157, 56);
						t150 = bsl_r(t152, t158, t150);
					}
					x4_24 = tst_r(t150, t150);
					let t159 = ceq_r(x9, t0);
					x4_25 = orr_r(x10, t159);
					let mut t160 = [Z; 16];
					let t161 = and_r(live, x10);
					let t162 = bic_r(live, x10);
					{
						let t163 = iota(0u32);
						let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t163[r], vdupq_n_u32(56)));
						let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t163[r], vdupq_n_u32(56)));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = add64(splat64((x11.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t166);
						let t168 = cat_w(lo(t167), hi(t167));
						t160 = bsl_w(t161, t168, t160);
					}
					{
						let t169 = iota(0u32);
						let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t169[r], vdupq_n_u32(56)));
						let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t169[r], vdupq_n_u32(56)));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = add64(splat64((x11.as_mut_ptr() as *const u8) as usize as u64), t172);
						let t174 = cat_w(lo(t173), hi(t173));
						t160 = bsl_w(t162, t174, t160);
					}
					x4_0 = lda_u32(t160, live);
					let t175 = add64(t160, splat64(4u64));
					x4_4 = lda_u32(t175, live);
					let t176 = add64(t160, splat64(8u64));
					x4_8 = lda_u32(t176, live);
					let t177 = add64(t160, splat64(12u64));
					x4_12 = lda_u32(t177, live);
					let t178 = add64(t160, splat64(16u64));
					x4_16 = lda_u32(t178, live);
					let t179 = add64(t160, splat64(20u64));
					x4_20 = lda_u32(t179, live);
					let mut t180 = [[0u8; 32]; 32];
					let t181 = words8(x4_0);
					let t182 = words8(x4_4);
					let t183 = words8(x4_8);
					let t184 = words8(x4_12);
					let t185 = words8(x4_16);
					let t186 = words8(x4_20);
					let t187 = words8(x4_24);
					let t188 = words8(x4_25);
					let t189 = words8(x4_28);
					for j in 0..32 { (t180[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t181[j]); (t180[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t182[j]); (t180[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t183[j]); (t180[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t184[j]); (t180[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t185[j]); (t180[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t186[j]); (t180[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t187[j] != 0); (t180[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t188[j] != 0); (t180[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t180[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
					let t190 = words8(live);
					for j in 0..32 { if t190[j] != 0 { res[j] = (((t180.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn ib0d84a49cf7143b0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x10 = [Z; 8];
	let [mut x7, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ida6b89001df3deee(l, lid0, live, x0, 0u32);
	let t0 = ida6b89001df3deee(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ida6b89001df3deee(l, lid0, live, x0, 48u32);
	x6 = i8874ab52f845d036(l, lid0, live, x0, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, splat64(x5));
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !any(&t1) { break; }
		let t3 = mul64(splat64(8u64), x8);
		let t4 = add64(splat64(x6), t3);
		let t5 = cat_w(t1, t1);
		let t6 = and_r(t4, t5);
		let t7 = add64(splat64(a0 as usize as u64), t6);
		x9 = lda_u64(t7, t1);
		let t8 = eq64(x9, splat64(0u64));
		let t9 = and_r(t1, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t1, live);
		if any(&t11) {
			let t12: [uint32x4_t; 8] = lo(x9);
			let t13 = splat(1u32);
			x10 = sub_r(t12, t13);
			let t14 = and_r(x9, splat64(18446744069414584320u64));
			let t15 = eq64(t14, x7);
			let t16: [uint32x4_t; 8] = lo(x10);
			let t17 = ge64(cat_w(t16, [Z; 8]), splat64(x3));
			let t18 = and_r(t15, t17);
			let t19: [uint32x4_t; 8] = lo(x10);
			let t20 = lt64(cat_w(t19, [Z; 8]), splat64(x4));
			let t21 = and_r(t18, t20);
			let t22 = and_r(t11, t21);
			let mut t23: [uint32x4_t; 8] = t21;
			if any(&t22) {
				let t24: [uint32x4_t; 8] = lo(x10);
				let t25 = sub64(cat_w(t24, [Z; 8]), splat64(x3));
				let t26 = i8c4512e14c811b93(l, lid0, t22, x0, t25, x1);
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = and_r(t11, t23);
			{
				res = bsl_r(t27, x10, res);
				live = bic_r(live, t27);
			}
		}
		let t28 = and_r(t1, live);
		let t29 = add64(x8, splat64(1u64));
		x8 = and_r(t29, splat64(x5));
		t1 = and_r(t1, live);
	}
	res
}

/// `text_ok`.
pub(super) unsafe fn ib0de14a1d33581d2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = ie32bc0c1b30dd40b(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = [Z; 8];
		let t5 = cne_r(t3, t4);
		t2 = and_r(t2, t5);
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = and_r(t2, t7);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = bic_r(live, t8);
		}
		t2 = and_r(t2, live);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `own_row`.
pub(super) unsafe fn ib11c4795ac25a6c6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [[Z; 8]; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5 = ceq_r(t2, t4);
	let t6 = and_r(live, t5);
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 64);
		let t10 = add64(t9, splat64(36u64));
		let t11 = lda_u32(t10, live);
		let t12 = [Z; 8];
		let t13 = ceq_r(t11, t12);
		let t14 = and_r(live, t13);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t15, 64);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t17, 64);
				let t19 = clt_r(x3, t18);
				t16 = and_r(t16, t19);
				if !any(&t16) { break; }
				let t20 = i1f1abb2ef6df4a76(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21 = and_r(t16, t20);
				{
					res = bsl_r(t21, x3, res);
					live = bic_r(live, t21);
				}
				let t22 = and_r(t16, live);
				let t23 = splat(1u32);
				let t24 = add_r(x3, t23);
				let t25 = x3;
				x3 = t24;
				t16 = and_r(t16, live);
			}
			let t26 = and_r(t14, live);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = bsl_r(t26, t27, res);
				live = bic_r(live, t26);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 64);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 64);
			let t32 = splat(112u32);
			let t33 = i6772e0ee8726ad63(l, lid0, live, t31, t32, 8u32);
			let t34: [uint32x4_t; 8] = lo(t33);
			x4 = add64(t29, cat_w(t34, [Z; 8]));
			let t35 = addrs_w(x4, live);
			let t36 = add64(x4, splat64(0u64));
			let t37: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
			let t38 = add64(x4, splat64(4u64));
			let t39: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add(4u64 as u64 as usize));
			let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
			let t41 = cne_r(t40, t12);
			let t42 = and_r(live, t41);
			if any(&t42) {
				let t43 = add64(x4, splat64(8u64));
				let t44: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t44[j] as *const u8) as *const u8);
				x7 = i8b71e643293adeae(l, lid0, t42, x0b, x0i, x2, x6);
				let t45 = ix_on(t42, t0);
				x8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t45, 64);
				let t46 = ix_on(t42, t0);
				x9 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t46, 64);
				let mut t47 = t42;
				loop {
					let t48 = clt_r(x8, x9);
					t47 = and_r(t47, t48);
					if !any(&t47) { break; }
					let t49 = add_r(x8, x9);
					x10 = core::array::from_fn(|r| vshlq_u32(t49[r], vdupq_n_s32(-1)));
					let t50 = i0d8f27951cfc1642(l, lid0, t47, x1b, x1i, x10, x6);
					let t51 = lt64s(t50, x7);
					let t52 = and_r(t47, t51);
					{
						let t53 = splat(1u32);
						let t54 = add_r(x10, t53);
						x8 = bsl_r(t52, t54, x8);
					}
					let t55 = bic_r(t47, t51);
					{
						x9 = bsl_r(t55, x10, x9);
					}
				}
				let mut t56 = t42;
				loop {
					let t57 = ix_on(t56, t0);
					let t58 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t57, 64);
					let t59 = clt_r(x8, t58);
					let t60 = and_r(t56, t59);
					let mut t61: [uint32x4_t; 8] = t59;
					if any(&t60) {
						let t62 = i0d8f27951cfc1642(l, lid0, t60, x1b, x1i, x8, x6);
						let t63 = eq64(t62, x7);
						t61 = bsl_r(t60, t63, t61);
					}
					t56 = and_r(t56, t61);
					if !any(&t56) { break; }
					let t64 = i1f1abb2ef6df4a76(l, lid0, t56, x0b, x0i, x1b, x1i, x8, x2);
					let t65 = and_r(t56, t64);
					{
						res = bsl_r(t65, x8, res);
						live = bic_r(live, t65);
					}
					let t66 = and_r(t56, live);
					let t67 = splat(1u32);
					let t68 = add_r(x8, t67);
					let t69 = x8;
					x8 = t68;
					t56 = and_r(t56, live);
				}
				let t70 = and_r(t42, live);
				if any(&t70) {
					let t71 = splat(4294967295u32);
					res = bsl_r(t70, t71, res);
					live = bic_r(live, t70);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t72 = live;
				loop {
					let t73 = splat(x12);
					let t74 = clt_r(t73, x5);
					t72 = and_r(t72, t74);
					if !any(&t72) { break; }
					let t75 = ix_on(t72, t0);
					let t76 = ld_u64(x1b as *const u8, t75, 64);
					let t77 = add64(x4, splat64(8u64));
					let t78: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add(8u64 as u64 as usize));
					let t79 = add64(t77, splat64(2u32.wrapping_mul(x12) as u64));
					let t80: [usize; 32] = core::array::from_fn(|j| t78[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t81 = ldj_u16(|j| (t80[j] as *const u8) as *const u8);
					let t82 = i8b71e643293adeae(l, lid0, t72, x0b, x0i, x2, t81);
					let t83 = iac6e7531e691d6ee(l, lid0, t72, t76, 0u64, x11, t82);
					x11 = bsl_w(t72, t83, x11);
					let t84 = and_r(t72, live);
					let t85 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t86 = ix_on(live, t0);
				let t87 = ld_u64(x1b as *const u8, t86, 64);
				x13 = i9cf411e824a32088(l, lid0, live, t87, 0u64, t12, x11);
				x14 = 0u32;
				let mut t88 = live;
				loop {
					let t89: [uint32x4_t; 8] = lo(x13);
					let t90 = splat(x14);
					let t91 = clt_r(t90, t89);
					t88 = and_r(t88, t91);
					if !any(&t88) { break; }
					let t92 = ix_on(t88, t0);
					let t93 = ld_u64(x1b as *const u8, t92, 64);
					let t94 = shr64(x13, 32u64 as u32);
					let t95: [uint32x4_t; 8] = lo(t94);
					let t96 = splat(x14);
					let t97 = add_r(t95, t96);
					x15 = i68314f1d514d00fb(l, lid0, t88, t93, 0u64, t12, t97);
					let t98 = i1f1abb2ef6df4a76(l, lid0, t88, x0b, x0i, x1b, x1i, x15, x2);
					let t99 = and_r(t88, t98);
					{
						res = bsl_r(t99, x15, res);
						live = bic_r(live, t99);
					}
					let t100 = and_r(t88, live);
					let t101 = x14;
					x14 = x14.wrapping_add(1u32);
					t88 = and_r(t88, live);
				}
				if any(&live) {
					let t102 = splat(4294967295u32);
					res = bsl_r(live, t102, res);
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ib133475e4fc69744(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 8) as *mut [uint32x4_t; 8]);
	return res;
}

/// `sk_byte`.
pub(super) unsafe fn ib13bbd315701ff0b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		let t7 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words8(t0);
		stj_u8(live, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		res = splat(0u8 as u32);
		return res;
	}
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 24);
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 24);
	let t13 = t12;
	let t14 = splat(1u32);
	let t15 = add_r(t12, t14);
	let t16 = words8(t0);
	stj_u32(live, t15, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t16[j] as usize * 24));
	let t17: [uint32x4_t; 8] = lo(t13);
	let t18 = add64(t10, cat_w(t17, [Z; 8]));
	res = lda_u8(t18, live);
	return res;
}

/// `merge_sketch_items_inner`.
pub(super) unsafe fn ib1f1ef907a1f7c42(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = i19dbf6113774fb51(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_vput`.
pub(super) unsafe fn ib27d42b5bebf3632(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	loop {
		let t0 = ge64(x2, splat64(128u64));
		let t1 = and_r(t0, live);
		if !any(&t1) { break; }
		let t2 = orr_r(x2, splat64(128u64));
		let t3: [uint32x4_t; 8] = lo(t2);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255)));
		let t5 = splat(1u32);
		let t6 = add_r(x1, t5);
		let t7 = x1;
		x1 = t6;
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x0, cat_w(t8, [Z; 8]));
		sta_u8(t9, live, t4);
		x2 = shr64(x2, 7u64 as u32);
	}
	let t10: [uint32x4_t; 8] = lo(x2);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
	let t12 = splat(1u32);
	let t13 = add_r(x1, t12);
	let t14 = x1;
	x1 = t13;
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = add64(x0, cat_w(t15, [Z; 8]));
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `consolidate_sketch_items_n`.
pub(super) unsafe fn ib2eb5e49c160001b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = id3009ad437822de7(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = if603fa5a2cbdef92(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i560f8a67448c17b2(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: [uint32x4_t; 8];
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 32];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = ia595ffd59c75bb53(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = i37147ea1b8c0618a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `stat_items`.
pub(super) unsafe fn ib42380613e834edd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t1, 36);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t3, 36);
	let t5 = mul_r(t2, t4);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t6, 36);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t8, 36);
	let t10 = mul_r(t7, t9);
	let t11 = add_r(t5, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t12, 36);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t14, 36);
	let t16 = mul_r(t13, t15);
	res = add_r(t11, t16);
	return res;
}

/// `text_char`.
pub(super) unsafe fn ib44fb10c6030d74e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = and_r(t3, t5);
	res = orr_r(t1, t6);
	return res;
}

/// `src_cmp`.
pub(super) unsafe fn ib49d012c004632f4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i37147ea1b8c0618a(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64(48u32.wrapping_add(x3) as u64));
		x5 = lda_u8(t6, t0);
		x6 = i8b71e643293adeae(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i8b71e643293adeae(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = and_r(t0, t7);
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = [Z; 8];
			let t11 = and_r(t8, t9);
			let t12 = bic_r(t8, t9);
			{
				let t13 = splat((-1i32) as u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = bic_r(live, t8);
		}
		let t15 = and_r(t0, live);
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = bsl_r(live, t17, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_end`.
pub(super) unsafe fn ib4d16ba61ec51f7d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i27737839abb40460(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = i8f2b249b5b92c015(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i578e66c9c8169abb(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idbca84e620c455c9(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	return res;
}

/// `src_diff`.
pub(super) unsafe fn ib4efe1c3f9fc9bc8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i7bdfe0ba808e2787(l, lid0, t4, t6, x1);
		res = bsl_r(t4, t7, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t8 = i8748bb9d779c85cd(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let mut t9 = [Z; 8];
		let t10 = and_r(live, x3);
		let t11 = bic_r(live, x3);
		{
			let t12 = splat((-1i32) as u32);
			t9 = bsl_r(t10, t12, t9);
		}
		{
			let t13 = splat(1i32 as u32);
			t9 = bsl_r(t11, t13, t9);
		}
		res = bsl_r(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_cell`.
pub(super) unsafe fn ib50306baa963eac6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(32u32);
	let t1 = mul_r(x0, t0);
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = add_r(t1, t3);
	let t5 = splat(1u32);
	res = sub_r(t4, t5);
	return res;
}

/// `delta_instance`.
pub(super) unsafe fn ib511a4fd62fcbfa1(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i92de7959789bac49(l, lid0, splat(u32::MAX), arg5, x1);
	x4 = t0.wrapping_add(3u64.wrapping_mul(4u64) as usize);
	if ((x2) >= ((x4.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x5 = 0u32;
	loop {
		if !((x4.wrapping_add((x5.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() <= x2) { break; }
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t2 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = t2;
	res = x5;
	return res;
}

/// `k0_nodes`.
pub(super) unsafe fn ib5c3af579cb3caf0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x2);
	let t2 = splat(3u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = id3009ad437822de7(l, lid0, live, t11, t10);
	let t13 = add64(t12, splat64(328u64));
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `merge_place_inner`.
pub(super) unsafe fn ib656f8fa9b59a00b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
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
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8d9c649eff7b3de5(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	idab0f539f06cd61f(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `phase_pstarts`.
pub(super) unsafe fn ib6914b1a71457aa2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = bic_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = ie2bc5e7f57c4cffb(l, lid0, t2, x0b, x0i, x1b, x1i, x2);
		let t5 = splat(1u32);
		let t6 = sub_r(x2, t5);
		let t7 = ie2bc5e7f57c4cffb(l, lid0, t2, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t4, t7);
		t3 = bsl_r(t2, t8, t3);
	}
	let mut t9 = [Z; 8];
	let t10 = and_r(live, t3);
	let t11 = bic_r(live, t3);
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19 = mul_r(t18, x2);
	let t20 = add_r(t17, t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = add64(t15, cat_w(t21, [Z; 8]));
	sta_u32(t22, live, t9);
}

/// `merge_stats_items_inner`.
pub(super) unsafe fn ib766052fe4f6b83f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = if7ad45608f72368d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_open_items_inner`.
pub(super) unsafe fn ib7de60a9f4bd9a0e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = id84b89f2634d3dfb(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `atoms_end`.
pub(super) unsafe fn ib85fb53811211d6f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ic47ea85c887326d9(l, lid0, live, x0b, x0i, 64u32, 8u32);
	let t4 = mul64(splat64(8u64), x1);
	let t5 = add64(t3, t4);
	let t6 = add64(t2, t5);
	res = lda_u64(t6, live);
	return res;
}

/// `phase_dscan`.
pub(super) unsafe fn ib92441d69bd926be(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = ie56fccb7fd9ac568(l, lid0, splat(u32::MAX), x0b, x0i);
	let t1 = splat(64u32);
	let t2 = add_r(t0, t1);
	let t3 = splat(1u32);
	let t4 = sub_r(t2, t3);
	x5 = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6)));
	let t5 = splat64(0u64);
	x6 = t5;
	x7 = 0u32;
	loop {
		let t6 = splat(x7);
		let t7 = clt_r(t6, x5);
		if !any(&t7) { break; }
		x8 = x2.wrapping_add(x7);
		let t8 = iota(x8);
		let t9 = clt_r(t8, x5);
		let mut t10 = [Z; 16];
		let t11 = mvn_r(t9);
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 40);
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t18 = add_r(t16, t17);
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20 = add64(t14, cat_w(t19, [Z; 8]));
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = i3be7c90ae2edef57(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		x10_0 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_8 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		let t24 = clt_r(t8, x5);
		if any(&t24) {
			let t25 = add64(x6, x10_0);
			let t26 = iota(x1i);
			let t27 = ix_on(t24, t26);
			let t28 = ld_u64(x1b as *const u8, t27, 40);
			let t29 = ix_on(t24, t26);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 40);
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t32 = add_r(t30, t31);
			let t33: [uint32x4_t; 8] = lo(t32);
			let t34 = add64(t28, cat_w(t33, [Z; 8]));
			sta_u64(t34, t24, t25);
		}
		x6 = add64(x6, x10_8);
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		let t35 = iota(x2);
		let t36 = [Z; 8];
		let t37 = cne_r(t35, t36);
		let t38 = and_r(live, t37);
		{
			live = bic_r(live, t38);
		}
		if any(&live) {
			let t39 = iota(x1i);
			let t40 = ix_on(live, t39);
			let t41 = ld_u64(x1b as *const u8, t40, 40);
			let t42 = ix_on(live, t39);
			let t43 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = mul_r(t44, x5);
			let t46 = add_r(t43, t45);
			let t47: [uint32x4_t; 8] = lo(t46);
			let t48 = add64(t41, cat_w(t47, [Z; 8]));
			sta_u64(t48, live, x6);
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = add64(t51, splat64(40u64));
			sta_u64(t52, live, x6);
		}
	}
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ib92b121bf453a12e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(live, t0);
	{
		let t2 = splat(x1);
		let t3 = i4d5a6c6a683752ed(l, lid0, t1, x0, t2);
	}
}

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn ib935d4a129d331eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = i255277e0789ba802(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `room_of_room_of_inner`.
pub(super) unsafe fn ib9fcfeaa1f77fc4d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [[uint32x4_t; 16]; 8] = [[Z; 16]; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x22, mut x23] = [[Z; 8]; 4];
	let [mut x15, mut x16, mut x17, mut x18, mut x20, mut x27] = [[Z; 16]; 6];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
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
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x16, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x17, splat(u32::MAX));
	let t25 = splat64(arg0 as usize as u64);
	let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t25, t26);
	let t27 = addrs_w(x18, splat(u32::MAX));
	let t28 = splat64(0u64);
	x20 = t28;
	x21 = 0u32;
	loop {
		if !(x21 < 8u32) { break; }
		let t29 = (x21 as u64).wrapping_mul(8u64) as usize / 8;
		x19[t29] = t28;
		let t30 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = ifbc0c8b0d6778c3e(l, lid0, splat(u32::MAX), x16);
	x23 = i17587a25461bf575(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t31 = live;
	loop {
		let t32 = iota(x24);
		let t33 = clt_r(t32, x22);
		t31 = and_r(t31, t33);
		if !any(&t31) { break; }
		let t34 = ic47fc76738f77e93(l, lid0, t31, x16, t32);
		let t35: [uint32x4_t; 8] = lo(t34);
		ibc7f9f1b15fa92d0(l, lid0, t31, x15, t35, &mut x19);
		let t36 = and_r(t31, live);
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t37 = live;
	loop {
		let t38 = iota(x25);
		let t39 = clt_r(t38, x23);
		t37 = and_r(t37, t39);
		if !any(&t37) { break; }
		let t40 = i0964692ead4045a7(l, lid0, t37, arg0, x17, t38);
		let t41: [uint32x4_t; 8] = lo(t40);
		let t42 = add64(x20, cat_w(t41, [Z; 8]));
		x20 = bsl_w(t37, t42, x20);
		let t43 = and_r(t37, live);
		x25 = x25.wrapping_add(x10);
	}
	x20 = i63385846c05ae678(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		if !(x26 < 8u32) { break; }
		let t44 = (x26 as u64).wrapping_mul(8u64) as usize / 8;
		x27 = i63385846c05ae678(l, lid0, 0u32, x19[t44], x9, x10, arg8);
		if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		} else {
			let t45 = iota(x9);
			let t46 = ceq_r(t45, t0);
			let t47 = and_r(live, t46);
			{
				let t48 = add64(x27, x20);
				let t49 = add64(x18, splat64(320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64));
				let t50: [usize; 32] = core::array::from_fn(|j| t27[j].wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64) as u64 as usize));
				sta_u64(t49, t47, t48);
			}
		}
		let t51 = x26;
		x26 = x26.wrapping_add(1u32);
	}
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn iba54db7570ccd00e(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = i73b915218d3733dc(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = i73b915218d3733dc(l, lid0, splat(u32::MAX), t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), 32u64 as u32);
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `sk_decode_cleared`.
pub(super) unsafe fn ibaa0a4c2d83dc0a4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x4 = i6af05320d45dfd1c(l, lid0, live, x0, x1, x2, x3, 1i32 != 0);
	let t0 = mvn_r(x4);
	let t1 = and_r(t0, live);
	if any(&t1) {
		i0b832ba3c10f7279(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

