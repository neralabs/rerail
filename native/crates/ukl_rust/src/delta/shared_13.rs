//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn idba2ae007eae9950(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i1cbab2a2d5c772d9(l, lid0, live, x0b, x0i, x1);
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
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i1aae886c4512f3bb(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i1aae886c4512f3bb(l, lid0, live, t14, x3, t15);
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
			ia0b96b35010500eb(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i1aae886c4512f3bb(l, lid0, t17, t23, x8, t24);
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
			let t38 = i1aae886c4512f3bb(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_order`.
#[inline(never)]
pub(super) unsafe fn idbb101980534bd19(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(splat64(x2b.wrapping_add(64u64 as usize) as usize as u64), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	res = i4d462fd20ec2dedc(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
pub(super) unsafe fn idbcfc6e26d9707bc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 8) as *mut [uint32x4_t; 8]);
	return res;
}

/// `row_before`.
#[inline(never)]
pub(super) unsafe fn idcbf43dad4947ae1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t2, 4160);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t6, 4160);
		let t8 = add64(t7, splat64(x4 as u64));
		x5 = lda_u8(t8, t0);
		x6 = i9fbf1f101bbc96f5(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = id1e83762397676af(l, lid0, t0, x2, x3, x5);
		let t9 = ne64(x6, x7);
		let t10 = and_r(t0, t9);
		{
			let t11 = lt64s(x6, x7);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t0, live);
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = bic_r(live, live);
	}
	res
}

/// `kctx`.
#[inline(never)]
pub(super) unsafe fn iddb03e660143dd16(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 16]; 32] {
	let [mut x1_8, mut x1_12] = [[Z; 8]; 2];
	let mut x1_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 32];
	let t6 = words16(x1_0);
	let t7 = words8(x1_8);
	let t8 = words8(x1_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `sk_page_at`.
#[inline(never)]
pub(super) unsafe fn iddfb8d58ea0104a1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(24u64));
	let t1 = lda_u64(t0, live);
	x2 = sub64(x1, t1);
	let t2 = add64(x0, splat64(24u64));
	let t3 = lda_u64(t2, live);
	let t4 = ge64s(x1, t3);
	let t5 = ge64s(x2, splat64(0i64 as u64));
	let t6 = and_r(t4, t5);
	let t7 = lt64s(x2, splat64(4096i64 as u64));
	let t8 = and_r(t6, t7);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, t8);
	let t11 = bic_r(live, t8);
	{
		let t12: [uint32x4_t; 8] = lo(x2);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = splat(4294967295u32);
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `merge_place_items_n`.
#[inline(never)]
pub(super) unsafe fn ide06f76ad30745d4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = i98ee053a308c1eb4(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `blob_find`.
#[inline(never)]
pub(super) unsafe fn idec75711a6cf3615(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = icf438ac840cbeaca(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i6bd205b451bb5546(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = and_r(t8, t10);
		if !any(&t8) { break; }
		let mut t11 = [Z; 8];
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r]));
			t12 = and_r(t12, t13);
			if !any(&t12) { break; }
			let t14 = splat64(arg0 as usize as u64);
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = ic97b78eb45abbf14(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = and_r(t12, live);
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = mvn_r(x6);
		let t23 = and_r(t8, t22);
		if any(&t23) {
			t11 = orr_r(t11, t23);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r]));
		if any(&t24) {
			let t25 = splat64(arg0 as usize as u64);
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = ic97b78eb45abbf14(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = iota(x3i);
			let t31 = words8(t30);
			stj_u32(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64(arg0 as usize as u64);
			let t33 = splat(x1);
			let t34 = splat(5u32);
			let t35 = ic97b78eb45abbf14(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words8(t30);
			stj_u64(t24, t35, |j| (x3b.wrapping_add(8u64 as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64(arg0 as usize as u64);
			let t38 = splat(x1);
			let t39 = splat(6u32);
			let t40 = ic97b78eb45abbf14(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words8(t30);
			stj_u64(t24, t40, |j| (x3b.wrapping_add(16u64 as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = bic_r(live, t24);
		}
		let t43 = and_r(t8, live);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t46);
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = i6bd205b451bb5546(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = bic_r(live, live);
	}
	res
}

/// `src_of`.
#[inline(never)]
pub(super) unsafe fn idf3d83862567450d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [[Z; 8]; 2];
	let [mut x4_8, mut x4_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = ia80f21088587b443(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = add64(x4_8, splat64(344u64));
		let t4: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i2a3b7ca4d8c93477(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 32];
		let t7 = words16(x4_8);
		let t8 = words16(x4_16);
		let t9 = words8(x4_36);
		for j in 0..32 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..32 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(arg0 as usize as u64);
	let t12 = splat(x5_0);
	let t13 = ia80f21088587b443(l, lid0, live, t11, t12);
	x4_16 = add64(t13, splat64(424u64));
	let t14 = addrs_w(x4_16, live);
	x4_36 = [Z; 8];
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = i82077382454d6ac7(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = sub_r(t19, t21);
		let t23 = if50e7ae5de1ee75d(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = add_r(t22, t23);
		x4_36 = add_r(x4_36, t24);
		let t25 = ix_on(live, t17);
		x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 32];
	let t28 = words16(x4_8);
	let t29 = words16(x4_16);
	let t30 = words8(x4_36);
	for j in 0..32 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t29[32 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..32 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `consolidate_digests_items_inner`.
#[inline(never)]
pub(super) unsafe fn idf400e02b4adcaa7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = i8da2e729b771e586(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `atoms_word`.
#[inline(never)]
pub(super) unsafe fn idf6a1afc47b8bfd1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = add64(t4, splat64(x1 as u64));
	let t6 = add64(t2, t5);
	res = lda_u64(t6, live);
	return res;
}

/// `order_rank_inner`.
#[inline(never)]
pub(super) unsafe fn idfe1f87294251996(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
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
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i152034257eaa98e4(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t15, 128);
		let t17 = add_r(t16, x9);
		let t18 = i308bb20cdd67a760(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		let t21 = i3fc381b694a3bd6a(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t20, x9);
		let t22 = splat(4u32);
		let t23 = mul_r(t22, t21);
		let t24 = add_r(t18, t23);
		let t25: [uint32x4_t; 8] = lo(t24);
		let t26 = add64(x11, cat_w(t25, [Z; 8]));
		sta_u32(t26, live, t17);
	}
}

/// `clif_f16_start`.
#[inline(always)]
pub(super) unsafe fn ie07bdefa585e067a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i810d6c5a38c637a5(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = ic66877c3eb8a5d9c(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	return res;
}

/// `sk_varint`.
#[inline(never)]
pub(super) unsafe fn ie0ab2c57b85bed50(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut x1 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	't1: loop {
		if !(x2 < 64u32) { break; }
		x3 = i60f5b2e84e61a3fc(l, lid0, live, x0b, x0i);
		let t2 = splat(127u32);
		let t3 = and_r(x3, t2);
		let t4: [uint32x4_t; 8] = lo(t3);
		let t5 = shl64(cat_w(t4, [Z; 8]), (x2 as u64) as u32);
		x1 = orr_r(x1, t5);
		let t6 = splat(128u32);
		let t7 = and_r(x3, t6);
		let t8 = [Z; 8];
		let t9 = ceq_r(t7, t8);
		let t10 = and_r(t9, live);
		if any(&t10) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	let t11 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t12 = iota(x0i);
	let t13 = words8(t12);
	stj_u8(live, t11, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t13[j] as usize * 24));
	res = t0;
	return res;
}

/// `ukl_sg_shuffle_up`.
#[inline(never)]
pub(super) unsafe fn ie1c7fb03cd3b9ffd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let t2 = splat(x1);
	let t3 = words8(t2);
	let mut t4 = [0u32; 32];
	for j in 0..32 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs8(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

/// `ix_less`.
#[inline(never)]
pub(super) unsafe fn ie205e8dc2e30352b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 24);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	let t7 = cne_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = splat(8u32);
		let t15 = mul_r(t14, x1);
		let t16 = add_r(t13, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(t11, cat_w(t17, [Z; 8]));
		let t19 = lda_u64(t18, live);
		let t20: [uint32x4_t; 8] = lo(t19);
		let t21 = ix_on(live, t0);
		let t22 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t21, 24);
		x5 = and_r(t20, t22);
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 24);
		let t25 = ix_on(live, t0);
		let t26 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 24);
		let t27 = mul_r(t14, x2);
		let t28 = add_r(t26, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		let t30 = add64(t24, cat_w(t29, [Z; 8]));
		let t31 = lda_u64(t30, live);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = ix_on(live, t0);
		let t34 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 24);
		x6 = and_r(t32, t34);
		let t35 = cne_r(x5, x6);
		let t36 = and_r(live, t35);
		{
			let t37 = clt_r(x5, x6);
			res = bsl_r(t36, t37, res);
			live = bic_r(live, t36);
		}
		if any(&live) {
			let t38 = clt_r(x1, x2);
			res = bsl_r(live, t38, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `order_seal_inner`.
#[inline(never)]
pub(super) unsafe fn ie25db123185c411a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9, mut x10_100, mut x10_112] = [[Z; 8]; 4];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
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
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i152034257eaa98e4(l, lid0, live, arg0, arg1, arg2);
		let t11 = iota(0u32);
		let t12 = ix_on(live, t11);
		x10_100 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(100) as *const u8, t12, 128);
		let t13 = ix_on(live, t11);
		x10_112 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(112) as *const u8, t13, 128);
		let t14 = splat64(arg0 as usize as u64);
		let t15 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifc3b415854bb4f11(l, lid0, live, t14, t15);
		let t16 = addrs_w(x11, live);
		let t17 = splat(384u32);
		let t18 = sub_r(x10_112, t17);
		let t19 = add64(x11, splat64(352u64));
		let t20: [usize; 32] = core::array::from_fn(|j| t16[j].wrapping_add(352u64 as u64 as usize));
		let t21 = cat_w(lo(t18), [Z; 8]);
		sta_u64(t19, live, t21);
		i684c01982c996425(l, lid0, live, x11, x10_100);
	}
}

/// `consolidate_xpasses_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie2a3af7f5bd5d27d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = ibebe3bbd165a2900(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `rows_init`.
#[inline(never)]
pub(super) unsafe fn ie3030d7edea4f94c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !any(&t2) { break; }
		let t3 = add64(x3, splat64((x6 as u64).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, live);
		let t5 = splat(255u32);
		let t6 = and_r(t4, t5);
		let t7 = splat(x6.wrapping_mul(776u32));
		let t8 = add_r(x2, t7);
		let t9 = [Z; 8];
		let t10 = add_r(t8, t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = add64(x0, cat_w(t11, [Z; 8]));
		sta_u32(t12, live, t6);
		let t13 = add64(x3, splat64((x6 as u64).wrapping_mul(4u64)));
		let t14 = lda_u32(t13, live);
		let t15 = splat(65540u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = [Z; 8];
		let t18 = and_r(live, t16);
		let t19 = bic_r(live, t16);
		{
			let t20 = splat((-2147483648i32) as u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = splat(0i32 as u32);
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = splat(x6.wrapping_mul(776u32));
		let t23 = add_r(x2, t22);
		let t24 = splat(4u32);
		let t25 = add_r(t23, t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27 = add64(x0, cat_w(t26, [Z; 8]));
		sta_u32(t27, live, t17);
		let t28 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t29 = splat(8u32);
	let t30 = add_r(x1, t29);
	let t31: [uint32x4_t; 8] = lo(t30);
	let t32 = add64(x0, cat_w(t31, [Z; 8]));
	let t33 = splat(x5);
	sta_u32(t32, live, t33);
	let t34 = splat(20u32);
	let t35 = add_r(x1, t34);
	let t36: [uint32x4_t; 8] = lo(t35);
	let t37 = add64(x0, cat_w(t36, [Z; 8]));
	sta_u32(t37, live, x4);
	let t38 = splat(24u32);
	let t39 = add_r(x1, t38);
	i180bc594eb6abc0e(l, lid0, live, x0, t39, x2, x4, 8u32);
}

/// `kill_rank`.
#[inline(never)]
pub(super) unsafe fn ie36315d0f6b51101(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!63u32);
	x3 = and_r(x2, t0);
	let t1 = splat(64u32);
	let t2 = add_r(x3, t1);
	let t3 = clt_r(t2, x1);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = add_r(x3, t1);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = and_r(t8, t9);
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = id95c8e310f74ce64(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = [Z; 8];
		let t15 = and_r(t8, t12);
		let t16 = bic_r(t8, t12);
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = [Z; 8];
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = add_r(x5, t14);
		x5 = bsl_r(t8, t19, x5);
		let t20 = and_r(t8, live);
		let t21 = splat(1u32);
		let t22 = add_r(x6, t21);
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `drop_parts_drop_inner`.
#[inline(never)]
pub(super) unsafe fn ie36bb05e5d0cbf6e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [[0u8; 4160]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [[Z; 8]; 8];
	let [mut x16, mut x17] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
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
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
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
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ia80f21088587b443(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x19 = ia4f7e102ffc63169(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8, 0u32);
	x20 = i3c6dc8bcdedbe1e6(l, lid0, splat(u32::MAX), x16);
	x21 = t0;
	x22 = x9;
	let mut t22 = live;
	loop {
		let t23 = iota(x22);
		let t24 = clt_r(t23, x20);
		t22 = and_r(t22, t24);
		if !any(&t22) { break; }
		let t25 = if618bfd2adfeebd2(l, lid0, t22, x16, t23);
		let t26 = splat64(0u64);
		let t27 = i9d601b5d3c1b2aaa(l, lid0, t22, x18.as_mut_ptr() as *const u8, 0u32, x19, t25, t26, t0, 0i32);
		let t28 = add_r(x21, t27);
		x21 = bsl_r(t22, t28, x21);
		let t29 = and_r(t22, live);
		x22 = x22.wrapping_add(x10);
	}
	let t30 = ia79d546f711e5d39(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t30);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t31 = iota(x9);
		let t32 = ceq_r(t31, t0);
		let t33 = and_r(live, t32);
		{
			let t34 = i882a38ad4f27d9df(l, lid0, t33, x17, x21);
			let t35 = bits(&t33);
			if t35 != 0 {
			    let j = 31 - t35.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t34)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t0;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		let t36 = splat(x25);
		let t37 = clt_r(t36, x20);
		if !any(&t37) { break; }
		x26 = x9.wrapping_add(x25);
		let t38 = iota(x26);
		let t39 = clt_r(t38, x20);
		let mut t40 = [Z; 8];
		let t41 = mvn_r(t39);
		if any(&t39) {
			let t42 = if618bfd2adfeebd2(l, lid0, t39, x16, t38);
			let t43 = splat64(0u64);
			let t44 = i9d601b5d3c1b2aaa(l, lid0, t39, x18.as_mut_ptr() as *const u8, 0u32, x19, t42, t43, t0, 0i32);
			t40 = bsl_r(t39, t44, t40);
		}
		{
			t40 = bsl_r(t41, t0, t40);
		}
		x27 = t40;
		let t45 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t46 = iota(0u32);
		x28_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t46, 8);
		x28_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t46, 8);
		let t47 = cne_r(x27, t0);
		if any(&t47) {
			let t48 = if618bfd2adfeebd2(l, lid0, t47, x16, t38);
			let t49 = splat(x23);
			let t50 = add_r(t49, x24);
			let t51 = add_r(t50, x28_0);
			let t52 = i9d601b5d3c1b2aaa(l, lid0, t47, x18.as_mut_ptr() as *const u8, 0u32, x19, t48, x17, t51, x15_8 as i32);
		}
		x24 = add_r(x24, x28_4);
		x25 = x25.wrapping_add(x10);
	}
}

/// `clif_rows_col`.
#[inline(never)]
pub(super) unsafe fn ie3ebcf7546d715cd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 9];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = [Z; 8];
	x3 = x1;
	x4 = x2;
	let t0 = add64(x3, splat64(24u64));
	let t1 = add64(x0, t0);
	x5 = lda_u32(t1, live);
	x6 = sx64(x5);
	x7 = add64(x3, splat64(24u64));
	x8 = and_r(x7, splat64(18446744073709551608u64));
	x9 = mul64(x6, splat64(8u64));
	x10 = add64(x8, x9);
	x11 = cat_w(lo(x4), [Z; 8]);
	x12 = mul64(x11, splat64(776u64));
	x13 = add64(x10, x12);
	res = x13;
	return res;
}

/// `consolidate_pscan_items_n`.
#[inline(never)]
pub(super) unsafe fn ie472d385f784aee2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = i98ee053a308c1eb4(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `order_passes_inner`.
#[inline(never)]
pub(super) unsafe fn ie598596bd297a8b8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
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
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i152034257eaa98e4(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t15, 128);
		let t17 = i308bb20cdd67a760(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t18 = ib6e6ca07b42c56b3(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		i8d5ec1097e69653b(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11, t16, x11, t17, t18, t20, x9);
	}
}

/// `k0_relation`.
#[inline(never)]
pub(super) unsafe fn ie5a7eff1d31cc571(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i5f15ef987445f3b3(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = bic_r(live, t3);
			t3 = and_r(t3, live);
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = and_r(t3, t5);
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = i530d8a85a5625b49(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_stc_u64`.
#[inline(never)]
pub(super) unsafe fn ie5d2dccb7b45cf0f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = [Z; 8];
	let t4 = ceq_r(t2, t3);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r]));
	let t6 = and_r(live, t5);
	{
		let t7 = add64(x0, x1);
		sta_u64(t7, t6, x2);
	}
	let t8 = bic_r(live, t5);
	{
		ibf2acc44c1393ba8(l, lid0, t8, x0, x1, x2, 64u32);
	}
}

/// `chunk_rows`.
#[inline(always)]
pub(super) unsafe fn ie60d4b65558cb02c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2)));
	let t1 = add_r(x1, t0);
	let t2 = splat(2u32);
	let t3 = sub_r(t1, t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `phase_stats`.
#[inline(never)]
pub(super) unsafe fn ie6c75640d3f0c7b3(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [[Z; 8]; 6];
	let [mut x13, mut x14, mut x16] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		let t0 = iota(x2i);
		let t1 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t2 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t3 = mul_r(t1, t2);
		let t4 = cge_r(x8, t3);
		if !any(&t4) { break; }
		let t5 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t6 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t7 = mul_r(t5, t6);
		x8 = sub_r(x8, t7);
		let t8 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t9 = iota(x2i);
	let t10 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t11x = [0u32; 32];
	let mut t11y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..32 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x9 = [vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4)), vld1q_u32(t11x.as_ptr().add(8)), vld1q_u32(t11x.as_ptr().add(12)), vld1q_u32(t11x.as_ptr().add(16)), vld1q_u32(t11x.as_ptr().add(20)), vld1q_u32(t11x.as_ptr().add(24)), vld1q_u32(t11x.as_ptr().add(28))];
	let t12 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t13x = [0u32; 32];
	let mut t13y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
	x10 = [vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))];
	let t14 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	x11 = iee18d63e4ba89977(l, lid0, splat(u32::MAX), x0, t14);
	let t15 = splat(1u32);
	let t16 = add_r(x10, t15);
	let t17 = splat(1024u32);
	let t18 = mul_r(t16, t17);
	let t19 = clt_r(t18, x11);
	let mut t20 = [Z; 8];
	let t21 = mvn_r(t19);
	{
		let t22 = add_r(x10, t15);
		let t23 = mul_r(t22, t17);
		t20 = bsl_r(t19, t23, t20);
	}
	{
		t20 = bsl_r(t21, x11, t20);
	}
	x12 = t20;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t24 = mul_r(x10, t17);
	let t25 = iota(x4);
	x15 = add_r(t24, t25);
	let mut t26 = live;
	loop {
		let t27 = clt_r(x15, x12);
		t26 = and_r(t26, t27);
		if !any(&t26) { break; }
		let t28 = ix_on(t26, t9);
		let t29 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 36);
		x16 = i5b3b4a8a979cbf4c(l, lid0, t26, x0, t29, x15, x9);
		let t30 = lt64s(x16, x13);
		let mut t31 = [Z; 16];
		let t32 = and_r(t26, t30);
		let t33 = bic_r(t26, t30);
		{
			t31 = bsl_w(t32, x16, t31);
		}
		{
			t31 = bsl_w(t33, x13, t31);
		}
		x13 = bsl_w(t26, t31, x13);
		let t34 = lt64s(x14, x16);
		let mut t35 = [Z; 16];
		let t36 = and_r(t26, t34);
		let t37 = bic_r(t26, t34);
		{
			t35 = bsl_w(t36, x16, t35);
		}
		{
			t35 = bsl_w(t37, x14, t35);
		}
		x14 = bsl_w(t26, t35, x14);
		let t38 = and_r(t26, live);
		let t39 = splat(x5);
		x15 = add_r(x15, t39);
	}
	x13 = ieda8363d569e1d6c(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = ieda8363d569e1d6c(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
		return;
	} else {
		let t40 = [Z; 8];
		let t41 = cne_r(t25, t40);
		let t42 = and_r(live, t41);
		{
			live = bic_r(live, t42);
		}
		if any(&live) {
			let t43 = iota(x1i);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x1b as *const u8, t44, 40);
			let t46 = ix_on(live, t43);
			let t47 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t46, 40);
			let t48 = splat(16u32);
			let t49 = mul_r(t48, x3);
			let t50 = add_r(t47, t49);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = add64(t45, cat_w(t51, [Z; 8]));
			sta_u64(t52, live, x13);
			let t53 = ix_on(live, t43);
			let t54 = ld_u64(x1b as *const u8, t53, 40);
			let t55 = ix_on(live, t43);
			let t56 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t55, 40);
			let t57 = mul_r(t48, x3);
			let t58 = add_r(t56, t57);
			let t59 = splat(8u32);
			let t60 = add_r(t58, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(t54, cat_w(t61, [Z; 8]));
			sta_u64(t62, live, x14);
		}
	}
}

/// `sk_clear_form`.
#[inline(never)]
pub(super) unsafe fn ie6fcd337d6af80ff(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = sub_r(x3, x2);
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = mvn_r(t2);
	{
		let t5 = splat(1u32);
		let t6 = add_r(x2, t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = add64(x1, cat_w(t7, [Z; 8]));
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
			let t16 = add64(x0, splat64(2384u64));
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r]));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r]));
			let t19 = cat_w(t17, t18);
			let t20 = add64(t16, t19);
			let t21 = [Z; 8];
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = and_r(t22, t25);
			if !any(&t22) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r]));
			let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r]));
			let t29 = cat_w(t27, t28);
			let t30 = add64(t26, t29);
			let t31 = [Z; 8];
			sta_u32(t30, t22, t31);
			let t32 = and_r(t22, live);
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
			let t38 = add64(x0, splat64(51536u64));
			let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r]));
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r]));
			let t41 = cat_w(t39, t40);
			let t42 = add64(t38, t41);
			let t43 = [Z; 8];
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = and_r(t44, t47);
			if !any(&t44) { break; }
			let t48 = add64(x0, splat64(51536u64));
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
			let t51 = cat_w(t49, t50);
			let t52 = add64(t48, t51);
			let t53 = [Z; 8];
			sta_u32(t52, t44, t53);
			let t54 = and_r(t44, live);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `cache_commit_commit_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie71770f12aaf71f7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					t6 = i08c36dd80146bed0(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_reduce64`.
#[inline(never)]
pub(super) unsafe fn ie71897ca453534d2(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		res = add64(x1, x2);
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: [uint32x4_t; 16];
	if ((x0) == (1u32)) {
		let mut t1 = [Z; 16];
		let t2 = mvn_r(x3);
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = [Z; 16];
		let t4 = mvn_r(x3);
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

/// `ukl_sg_sum_native`.
#[inline(always)]
pub(super) unsafe fn ie7442337e4762b4d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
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

/// `live_row`.
#[inline(never)]
pub(super) unsafe fn ie79248d1a61bd64a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = id98c1ebc14e880b5(l, lid0, t0, t5, x3);
		x5 = iff0d056f2ac55cfa(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = and_r(t0, t7);
		let mut t9: [uint32x4_t; 8] = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 40);
			let t12 = i2e8bb99f78829f2b(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = and_r(t0, t9);
		{
			res = bsl_r(t13, x5, res);
			live = bic_r(live, t13);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t16, 64);
		}
		let t17 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = bic_r(live, live);
	}
	res
}

/// `docs_module`.
#[inline(never)]
pub(super) unsafe fn ie796b11575408d11(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x1);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	res = lda_u64(t8, live);
	return res;
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn ie7f36f9b45c52ad8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 8]; 4]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t4: [uint32x4_t; 8] = lo((*x2)[t3]);
		let t5 = shl64(cat_w(t4, [Z; 8]), (16u32.wrapping_mul(x4) as u64) as u32);
		let t6 = orr_r(x3, t5);
		x3 = bsl_w(t0, t6, x3);
		let t7 = and_r(t0, live);
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t9: [uint32x4_t; 8] = lo(x1);
	let t10 = shl64(cat_w(t9, [Z; 8]), 40u64 as u32);
	let t11: [uint32x4_t; 8] = lo(x0);
	let t12 = eor_r(cat_w(t11, [Z; 8]), t10);
	x5 = mul64(t12, splat64(11400714819323198485u64));
	let t13 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t13);
	let t14 = shr64(x5, 29u64 as u32);
	x5 = eor_r(x5, t14);
	let t15 = shr64(x5, 32u64 as u32);
	res = lo(t15);
	return res;
}

/// `span_at`.
#[inline(never)]
pub(super) unsafe fn ie820b1b77c50be08(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1 = and_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(x1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64((x2 as i64) as u64));
	let t7: [uint32x4_t; 8] = lo(t1);
	let t8 = add64(cat_w(t7, [Z; 8]), t6);
	res = lo(t8);
	return res;
}

/// `merge_ranges_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie8e066251b033774(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = iadfe0ca961228a6e(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_columns`.
#[inline(always)]
pub(super) unsafe fn ie928adbf378edc63(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = i180dcd96710880d0(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `rr_sym_at`.
#[inline(never)]
pub(super) unsafe fn ie9b48a665d7ba739(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64((*x0)[2], splat64(344u64));
	let t1 = lda_u32(t0, live);
	let t2 = add64((*x0)[2], splat64(348u64));
	let t3 = lda_u32(t2, live);
	let t4 = add_r(t1, t3);
	let t5 = splat(7u32);
	let t6 = add_r(t4, t5);
	let t7 = splat(!7u32);
	let t8 = and_r(t6, t7);
	let t9 = splat(488u32);
	let t10 = add_r(t9, t8);
	let t11 = splat(8u32);
	let t12 = mul_r(t11, x1);
	let t13 = add_r(t10, t12);
	res = cat_w(lo(t13), [Z; 8]);
	return res;
}

/// `ukl_max`.
#[inline(never)]
pub(super) unsafe fn iea075fc73dd7856a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `merge_ranks_items_inner`.
#[inline(never)]
pub(super) unsafe fn iea35c7472ca644eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = i5b95137bd2953379(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn ieaaf5b06b0f88926(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 128);
	if632f7a3d9b781d3(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 128);
	res = i1aae886c4512f3bb(l, lid0, live, t4, x1, x2);
	return res;
}

/// `merge_xpasses_items_n`.
#[inline(never)]
pub(super) unsafe fn ieab8625e25830326(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = i8f5c2dc3a8947b95(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t19 = splat(24u32);
		let t20 = ief2a7f47b6ddd250(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i700a268a2eaa4296(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t27 = mul_r(t25, t26);
		let t28 = splat(32u32);
		let t29 = ief2a7f47b6ddd250(l, lid0, t14, t22, t28, t27);
		let t30 = add_r(t20, t29);
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[inline(never)]
pub(super) unsafe fn ieac2013e8e57999d(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = i3e23bf9611865431(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = i3e23bf9611865431(l, lid0, t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), 32u64 as u32);
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `clif_f16_first_child`.
#[inline(never)]
pub(super) unsafe fn ieb153e3e9dbe5727(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = iaf7869dd668e0a0c(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = add_r(x2, t1);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `clif_rows_put`.
#[inline(never)]
pub(super) unsafe fn ieb23b87bcbfa71d7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: u32, x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x24, mut x27] = [[Z; 8]; 13];
	let [mut x5, mut x8, mut x10, mut x25] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x5 = t0;
	let t1 = [Z; 8];
	x6 = t1;
	x7 = 0u32;
	x8 = t0;
	x9 = t1;
	x10 = t0;
	x11 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = add64(x5, splat64(4u64));
	let t3 = add64(x0, t2);
	x12 = lda_u32(t3, live);
	let t4 = add64(x5, splat64(20u64));
	let t5 = add64(x0, t4);
	x13 = lda_u32(t5, live);
	let t6 = clt_r(x6, x12);
	x14 = core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r]));
	let t7 = splat(x7);
	let t8 = clt_r(t7, x13);
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r]));
	let t9 = and_r(x14, x15);
	x16 = core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255)));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x16, t10);
	let t12 = and_r(live, t11);
	{
		x10 = i0549d62d66d33aa2(l, lid0, t12, x0, x5, x6, x7);
		x17 = i9357a3303732992f(l, lid0, t12, x0, x5, x7);
		let t13 = splat(4u32);
		let t14 = ceq_r(x17, t13);
		x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
		let t15 = cne_r(x18, t10);
		let t16 = and_r(t12, t15);
		{
			x19 = lo(x8);
			let t17 = cat_w(lo(x19), [Z; 8]);
			ieb4acc37d7ac470f(l, lid0, t16, x0, x10, t17);
			x20 = 1u32;
			x21 = x20;
			let t18 = splat(x21);
			x11 = bsl_r(t16, t18, x11);
		}
		let t19 = bic_r(t12, t15);
		{
			ie5d2dccb7b45cf0f(l, lid0, t19, x0, x10, x8);
			x22 = 1u32;
			x23 = x22;
			let t20 = splat(x23);
			x11 = bsl_r(t19, t20, x11);
		}
		x24 = x11;
		x9 = bsl_r(t12, x24, x9);
	}
	let t21 = bic_r(live, t11);
	{
		x25 = add64(x5, splat64(16u64));
		x26 = 1u32;
		x27 = i89b03f22fd0297ac(l, lid0, t21, x0, x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t22 = splat(x29);
		x9 = bsl_r(t21, t22, x9);
	}
	res = x9;
	return res;
}

/// `ukl_stc_u32`.
#[inline(never)]
pub(super) unsafe fn ieb4acc37d7ac470f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = splat(3u32);
	let t4 = and_r(t2, t3);
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[r]));
	let t8 = and_r(live, t7);
	{
		let t9: [uint32x4_t; 8] = lo(x2);
		let t10 = add64(x0, x1);
		sta_u32(t10, t8, t9);
	}
	let t11 = bic_r(live, t7);
	{
		ibf2acc44c1393ba8(l, lid0, t11, x0, x1, x2, 32u32);
	}
}

/// `k0_is_statement`.
#[inline(never)]
pub(super) unsafe fn ieb4b311b818146b3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = cne_r(x1, t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = add64(x0, splat64(8u64));
		let t5 = lda_u64(t4, t2);
		let t6 = add64(x0, splat64(32u64));
		let t7 = if1f71561a1805cdc(l, lid0, t2, t5, t6, x1);
		let t8 = ceq_r(t7, t0);
		t3 = bsl_r(t2, t8, t3);
	}
	let t9 = and_r(live, t3);
	let mut t10: [uint32x4_t; 8] = t3;
	if any(&t9) {
		let t11 = i1bb3a740d48c2770(l, lid0, t9, x0, x1);
		t10 = bsl_r(t9, t11, t10);
	}
	res = t10;
	return res;
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn ied4bd14356d91481(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t14[r]));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = orr_r(t15, t17);
		let t19 = and_r(live, t18);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = [Z; 8];
			let t23 = and_r(t19, t21);
			let t24 = bic_r(t19, t21);
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = [Z; 8];
				let t28 = and_r(t24, t26);
				let t29 = bic_r(t24, t26);
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = [Z; 8];
					let t34 = and_r(t29, t32);
					let t35 = bic_r(t29, t32);
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t48 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t49: [uint32x4_t; 8] = lo(t47);
				let t50 = add64(t46, cat_w(t49, [Z; 8]));
				let t51 = lda_u8(t50, t38);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32)));
				let t53 = orr_r((*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0], t52);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t54 = and_r(t38, live);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = bic_r(live, t19);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i4741ef940fca6ace(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t64 = add_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t65: [uint32x4_t; 8] = lo(t63);
				let t66 = add64(t62, cat_w(t65, [Z; 8]));
				x6 = lda_u8(t66, live);
				let t67 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r]));
				let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r]));
				let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r]));
				let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r]));
				let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r]));
				let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r]));
				let t74 = t73;
				't75: {
					let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z)));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i4741ef940fca6ace(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = bic_r(live, t76);
					}
					let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1))));
					if any(&t79) {
						let t80 = i4741ef940fca6ace(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = bic_r(live, t79);
					}
					let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i4741ef940fca6ace(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = bic_r(live, t81);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i4741ef940fca6ace(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i4741ef940fca6ace(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = bic_r(live, t87);
					}
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5))));
					if any(&t90) {
						let t91 = i6e33c392e724a9ad(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = [Z; 8];
						let t95 = and_r(t90, t93);
						let t96 = bic_r(t90, t93);
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i4741ef940fca6ace(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = bic_r(live, t90);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t100 = sub_r((*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t101 = i4741ef940fca6ace(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = bic_r(live, t98);
					}
				}
			}
		}
	}
	res
}

/// `consolidate_passes_again_inner`.
#[inline(never)]
pub(super) unsafe fn ieda5272348c4ba1f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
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
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = i162ef67b957a5c7f(l, lid0, live, x9);
					}
					if t6 {
						i946c266680bdb192(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = ic9243e90932ea270(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = [Z; 8];
					let t12 = and_r(live, x10);
					let t13 = bic_r(live, x10);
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
					let t16 = and_r(x10, live);
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = [Z; 8];
					let t18 = and_r(live, x10);
					let t19 = bic_r(live, x10);
					if any(&t18) {
						let t20: [uint32x4_t; 8];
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
								let t28 = i0872134287bc177c(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i0872134287bc177c(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i946c266680bdb192(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_tg_reduce64`.
#[inline(never)]
pub(super) unsafe fn ieda8363d569e1d6c(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8_x4: *const u8) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x5 = x2 & 31u32;
	x6 = x2 >> 5;
	x7 = x3.checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		let t0 = ieac2013e8e57999d(l, lid0, x1, x8);
		x1 = ie71897ca453534d2(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 31))) {
	} else {
		let t1 = iota(x5);
		let t2 = [Z; 8];
		let t3 = ceq_r(t1, t2);
		let t4 = and_r(live, t3);
		{
			let t5: [uint32x4_t; 8] = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: [uint32x4_t; 8] = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = i7b7c85acc02c2f8d(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn iedb63978d41a393d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
	let t3 = i51041ce61cd8c0d0(l, lid0, live, x1, x2, x3);
	let t4 = splat(1u32);
	let t5 = sub_r(x4, t4);
	x6 = and_r(t3, t5);
	't6: loop {
		if !true { break; }
		let t7 = splat(4u32);
		let t8 = mul_r(t7, x6);
		let t9 = add_r(x5, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		x7 = lda_u32(t11, live);
		let t12 = ceq_r(x7, t0);
		let t13 = and_r(t12, live);
		if any(&t13) {
			res = splat(4294967295u32);
			return res;
		}
		let t14 = i2dc17c806da2c5ca(l, lid0, live, x0, x7, x1, x2, x3);
		let t15 = and_r(t14, live);
		if any(&t15) {
			res = x7;
			return res;
		}
		let t16 = add_r(x6, t4);
		let t17 = sub_r(x4, t4);
		x6 = and_r(t16, t17);
	}
	res
}

/// `rel_own_len`.
#[inline(never)]
pub(super) unsafe fn iee18d63e4ba89977(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	res = lda_u32(t5, live);
	return res;
}

/// `merge_passes_more`.
#[inline(never)]
pub(super) unsafe fn iee21cf95bbc612a6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = i98ee053a308c1eb4(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = i11425e1f0f4cc7b9(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `rel_claim_rows`.
#[inline(never)]
pub(super) unsafe fn iee351d72c0be3306(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [[Z; 8]; 9];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = add_r(x3, t0);
	let t1 = splat(8u32);
	let t2 = add_r(x5, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	x6 = lda_u32(t4, live);
	let t5 = splat(20u32);
	let t6 = add_r(x5, t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	x7 = lda_u32(t8, live);
	let t9 = splat(24u32);
	let t10 = add_r(x5, t9);
	x8 = ie820b1b77c50be08(l, lid0, live, x0, t10, 8u32);
	let t11 = splat(12u32);
	let t12 = add_r(x5, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x0, cat_w(t13, [Z; 8]));
	x9 = lda_u32(t14, live);
	let mut t15 = live;
	loop {
		let t16 = i530af99b2357cceb(l, lid0, t15, x9, x6);
		let t17: [uint32x4_t; 8] = lo(x4);
		let t18 = lt64(t16, cat_w(t17, [Z; 8]));
		t15 = and_r(t15, t18);
		if !any(&t15) { break; }
		let t19 = ie60d4b65558cb02c(l, lid0, t15, x9, x6);
		x10 = lo(t19);
		x11 = 0u32;
		let mut t20 = t15;
		loop {
			let t21 = splat(x11);
			let t22 = clt_r(t21, x7);
			t20 = and_r(t20, t22);
			if !any(&t20) { break; }
			let t23 = splat(x11.wrapping_mul(776u32));
			x12 = add_r(x8, t23);
			let t24 = [Z; 8];
			let t25 = add_r(x12, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = add64(x0, cat_w(t26, [Z; 8]));
			let t28 = lda_u32(t27, t20);
			x13 = mul_r(x10, t28);
			let t29 = splat(16384u32);
			let t30 = cge_r(x13, t29);
			let mut t31 = [Z; 8];
			let t32 = and_r(t20, t30);
			let t33 = bic_r(t20, t30);
			{
				t31 = bsl_r(t32, t29, t31);
			}
			{
				let t34 = splat(64u32);
				t31 = bsl_r(t33, t34, t31);
			}
			x14 = i5d08ca41c921edbb(l, lid0, t20, arg5, x2, x13, t31);
			let t35 = splat(4294967295u32);
			let t36 = ceq_r(x14, t35);
			let t37 = and_r(t20, t36);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t20, live);
			if any(&t39) {
				let t40: [uint32x4_t; 8] = lo(x14);
				let t41: [uint32x4_t; 8] = lo(x12);
				let t42 = sub64(cat_w(t40, [Z; 8]), cat_w(t41, [Z; 8]));
				let t43 = add_r(x12, t1);
				let t44 = mul_r(t1, x9);
				let t45 = add_r(t43, t44);
				let t46: [uint32x4_t; 8] = lo(t45);
				let t47 = add64(x0, cat_w(t46, [Z; 8]));
				sta_u64(t47, t39, t42);
			}
			let t48 = and_r(t20, live);
			let t49 = x11;
			x11 = x11.wrapping_add(1u32);
			t20 = and_r(t20, live);
		}
		let t50 = and_r(t15, live);
		if any(&t50) {
			let t51 = splat(1u32);
			let t52 = add_r(x9, t51);
			let t53 = add_r(x5, t11);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55 = add64(x0, cat_w(t54, [Z; 8]));
			sta_u32(t55, t50, t52);
			let t56 = add_r(x9, t51);
			let t57 = i530af99b2357cceb(l, lid0, t50, t56, x6);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = splat(4u32);
			let t60 = add_r(x5, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			sta_u32(t62, t50, t58);
		}
		let t63 = and_r(t15, live);
		let t64 = splat(1u32);
		let t65 = add_r(x9, t64);
		let t66 = x9;
		x9 = t65;
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t67 = [Z; 8];
		let t68 = add_r(x5, t67);
		let t69: [uint32x4_t; 8] = lo(t68);
		let t70 = add64(x0, cat_w(t69, [Z; 8]));
		let t71 = lda_u32(t70, live);
		let t72 = add_r(t71, x4);
		sta_u32(t70, live, t72);
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_add`.
#[inline(never)]
pub(super) unsafe fn iee88836117525813(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x7] = [[Z; 8]; 2];
	let [mut x3, mut x9] = [[Z; 16]; 2];
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = idb267e377e4a1a09(l, lid0, live, x1);
	x4 = i79b42e497948876f(l, lid0, live, x3);
	x5 = i8e2a41469f5b260a(l, lid0, live, x3);
	let t0 = add64(x0, splat64(80u64));
	let t1: [uint32x4_t; 8] = lo(x4);
	let t2 = add64(t0, cat_w(t1, [Z; 8]));
	let t3 = lda_u8(t2, live);
	let t4 = splat(x5);
	let t5 = cgt_r(t4, t3);
	let t6 = and_r(t5, live);
	if any(&t6) {
		let t7 = add64(x0, splat64(80u64));
		let t8: [uint32x4_t; 8] = lo(x4);
		let t9 = add64(t7, cat_w(t8, [Z; 8]));
		let t10 = splat((x5 as u8) as u32);
		sta_u8(t9, live, t10);
	}
	let t11 = add64(x0, splat64(8u64));
	let t12 = lda_u64(t11, live);
	let t13 = eq64(t12, splat64(3u64));
	let t14 = and_r(t13, live);
	if any(&t14) {
		let t15 = add64(x0, splat64(51536u64));
		let t16 = i2de9ff3b0177a601(l, lid0, live, x4, x5);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t16[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t16[r]));
		let t19 = cat_w(t17, t18);
		let t20 = add64(t15, t19);
		let t21 = lda_u32(t20, live);
		let t22 = splat(x2 as u32);
		let t23 = add_r(t21, t22);
		sta_u32(t20, live, t23);
	}
	let t24 = splat64((x2 as i64) as u64);
	ic69a0750aba2244d(l, lid0, live, x0, x3, t24);
	let t25 = addrs_w(x0, live);
	let t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27 = add64(t26, splat64(x2));
	sta_u64(x0, live, t27);
	let t28 = add64(x0, splat64(8u64));
	let t29: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
	let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
	let t31 = eq64(t30, splat64(2u64));
	let t32 = and_r(t31, live);
	if any(&t32) {
		let t33 = i19fb0875364a59a1(l, lid0, live, x0, x1, x2);
		if t33 {
			return;
		}
		i72518e0056b2782a(l, lid0, live, x0);
		x6 = 0u32;
		loop {
			let t34 = add64(x0, splat64(48u64));
			let t35: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(48u64 as u64 as usize));
			let t36 = ldj_u64(|j| (t35[j] as *const u8) as *const u8);
			let t37 = lt64(splat64(x6 as u64), t36);
			let t38 = and_r(t37, live);
			if !any(&t38) { break; }
			let t39 = add64(x0, splat64(18768u64));
			let t40: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t41 = add64(t39, splat64((x6 as u64).wrapping_mul(16u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t40[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t43 = add64(t41, splat64(0u64.wrapping_mul(8u64)));
			let t44: [usize; 32] = core::array::from_fn(|j| t42[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
			let t46 = ne64(t45, splat64((-1i64) as u64));
			let t47 = add64(x0, splat64(18768u64));
			let t48: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t49 = add64(t47, splat64((x6 as u64).wrapping_mul(16u64)));
			let t50: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t51 = add64(t49, splat64(1u64.wrapping_mul(8u64)));
			let t52: [usize; 32] = core::array::from_fn(|j| t50[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
			let t54 = lt64s(splat64(0i64 as u64), t53);
			let t55 = and_r(t46, t54);
			let t56 = and_r(t55, live);
			if any(&t56) {
				let t57 = add64(x0, splat64(18768u64));
				let t58: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t59 = add64(t57, splat64((x6 as u64).wrapping_mul(16u64)));
				let t60: [usize; 32] = core::array::from_fn(|j| t58[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t61 = add64(t59, splat64(0u64.wrapping_mul(8u64)));
				let t62: [usize; 32] = core::array::from_fn(|j| t60[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t63 = ldj_u64(|j| (t62[j] as *const u8) as *const u8);
				let t64 = add64(x0, splat64(18768u64));
				let t65: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t66 = add64(t64, splat64((x6 as u64).wrapping_mul(16u64)));
				let t67: [usize; 32] = core::array::from_fn(|j| t65[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t68 = add64(t66, splat64(1u64.wrapping_mul(8u64)));
				let t69: [usize; 32] = core::array::from_fn(|j| t67[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
				i7ed8198f9c79434c(l, lid0, live, x0, t63, t70);
			}
			let t71 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t72 = splat64(x2);
		i7ed8198f9c79434c(l, lid0, live, x0, x1, t72);
		i9d305223bc518521(l, lid0, live, x0);
	} else {
		let t73 = add64(x0, splat64(8u64));
		let t74: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
		let t75 = ldj_u64(|j| (t74[j] as *const u8) as *const u8);
		let t76 = eq64(t75, splat64(1u64));
		let t77 = and_r(t76, live);
		if any(&t77) {
			let t78 = i98fe92dfe15cb438(l, lid0, live, x0, x1, x2);
			if t78 {
				return;
			}
			let t79 = i3075e09cf99736d9(l, lid0, live, x1);
			let t80 = add64(x0, splat64(32u64));
			let t81: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(32u64 as u64 as usize));
			let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
			let t83 = lt64(t82, splat64(1024u64));
			x7 = and_r(t79, t83);
			let t84 = and_r(x7, live);
			if any(&t84) {
				i6906c8b0920887e2(l, lid0, live, x0);
			} else {
				i72518e0056b2782a(l, lid0, live, x0);
			}
			x8 = 0u32;
			't85: loop {
				if !(x8 < 4096u32) { break; }
				't86: {
					let t87 = add64(x0, splat64(2384u64));
					let t88: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(2384u64 as u64 as usize));
					let t89 = add64(t87, splat64((x8 as u64).wrapping_mul(4u64)));
					let t90: [usize; 32] = core::array::from_fn(|j| t88[j].wrapping_add((x8 as u64).wrapping_mul(4u64) as u64 as usize));
					let t91 = ldj_u32(|j| (t90[j] as *const u8) as *const u8);
					x9 = cat_w(lo(t91), [Z; 8]);
					let t92 = eq64(x9, splat64(0u64));
					let t93 = and_r(t92, live);
					if any(&t93) {
						break 't86;
					}
					let t94 = and_r(x7, live);
					if any(&t94) {
						let t95 = add64(x0, splat64(24u64));
						let t96: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t97 = ldj_u64(|j| (t96[j] as *const u8) as *const u8);
						let t98 = add64(t97, splat64((x8 as i64) as u64));
						if32244bc652fe3f7(l, lid0, live, x0, t98, x9);
					} else {
						let t99 = add64(x0, splat64(24u64));
						let t100: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t101 = ldj_u64(|j| (t100[j] as *const u8) as *const u8);
						let t102 = add64(t101, splat64((x8 as i64) as u64));
						i7ed8198f9c79434c(l, lid0, live, x0, t102, x9);
					}
				}
				let t103 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t104 = and_r(x7, live);
			if any(&t104) {
				let t105 = i19fb0875364a59a1(l, lid0, live, x0, x1, x2);
			} else {
				let t106 = splat64(x2);
				i7ed8198f9c79434c(l, lid0, live, x0, x1, t106);
				i9d305223bc518521(l, lid0, live, x0);
			}
		} else {
			let t107 = add64(x0, splat64(8u64));
			let t108: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
			let t109 = ldj_u64(|j| (t108[j] as *const u8) as *const u8);
			let t110 = eq64(t109, splat64(0u64));
			let t111 = and_r(t110, live);
			if any(&t111) {
				let t112 = i49511caec6b500b5(l, lid0, live, x0, x1, x2 as i64);
				let t113 = mvn_r(t112);
				let t114 = and_r(t113, live);
				if any(&t114) {
					if0e17bae6634c658(l, lid0, live, x0, x1, x2);
				}
			}
		}
	}
}

/// `named_blocks_named_blocks_inner`.
#[inline(never)]
pub(super) unsafe fn ieef9d7b2cfd2a568(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [[Z; 8]; 13];
	let [mut x16, mut x17] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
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
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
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
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x18 = x15_0 as u32;
	x19 = t0;
	x20 = t0;
	x21 = 0u32;
	x22 = ic4531d786b6ebe07(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..32 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t22 = iota(0u32);
		let t23 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 12));
		let t24 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t24[j] as usize * 12));
		let t25 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 12));
		x25 = t0;
		let t26 = iota(x23);
		let t27 = splat(x22);
		let t28 = clt_r(t26, t27);
		let mut t29: [uint32x4_t; 8] = t28;
		if any(&t28) {
			let t30 = splat64(arg0 as usize as u64);
			let t31 = splat(x18);
			let t32 = i2e8bb99f78829f2b(l, lid0, t28, t30, t31, t26);
			t29 = bsl_r(t28, t32, t29);
		}
		x26 = t29;
		if any(&x26) {
			let mut t33 = [0u8; 40];
			(t33.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t33.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t33.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t33.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t33.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t33.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t33.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t33.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t33.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t34 = i8fbc250914868ea9(l, lid0, x26, arg0, t33.as_ptr(), t26, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = bsl_r(x26, t34, x25);
		}
		let t35 = splat(1u32);
		let t36 = and_r(x25, t35);
		let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))));
		let t38 = and_r(t37, t35);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32))));
		let t41 = and_r(t40, t35);
		x27 = add_r(t39, t41);
		let t42 = splat(3u32);
		let t43 = and_r(x25, t42);
		let t44 = cne_r(t43, t42);
		x28 = and_r(x26, t44);
		let t45 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t22, 8);
		x29_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(x28);
		{
			t46 = bsl_r(x28, t35, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t48 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x30_0 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t22, 8);
		x30_4 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		x31 = 0u32;
		x32 = t0;
		loop {
			if !(x31 < 3u32) { break; }
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((x31 & 31) as i32))));
			let t50 = and_r(t49, t35);
			let t51 = cne_r(t50, t0);
			if any(&t51) {
				let t52 = add_r(x19, x29_0);
				let t53 = x32;
				x32 = sub_r(x32, t51);
				let t54 = add_r(t52, t53);
				let t55 = ix_on(t51, t22);
				let t56 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t55, 12);
				let t57 = cat_w(lo(t56), [Z; 8]);
				i570362f56da570fd(l, lid0, t51, x16, t54, t57);
			}
			let t58 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t59 = add_r(x20, x30_0);
			let t60 = splat64(arg0 as usize as u64);
			let t61 = splat(x18);
			let t62 = splat(x15_20);
			let t63 = i67a5a0cc289dbe8d(l, lid0, x28, t60, t61, t26, t62);
			i570362f56da570fd(l, lid0, x28, x17, t59, t63);
		}
		x19 = add_r(x19, x29_4);
		x20 = add_r(x20, x30_4);
		x21 = x21.wrapping_add(x10);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		let t64 = iota(x9);
		let t65 = cne_r(t64, t0);
		let t66 = and_r(live, t65);
		{
			live = bic_r(live, t66);
		}
		if any(&live) {
			let t67 = i0a03755f3a000acc(l, lid0, live, x16, x19);
			let t68 = i0a03755f3a000acc(l, lid0, live, x17, x20);
		}
	}
}

