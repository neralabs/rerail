//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `intern_hash_items_inner`.
#[inline(never)]
pub(super) unsafe fn i1607ddb0ddf5eb3e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ia4e4ee29cdd255a7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `cache_index_room`.
#[inline(never)]
pub(super) unsafe fn i161a2983fb23b35a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t1 = splat(2u32);
	x1 = mul_r(t1, t0);
	let t2 = ic0f0cd35414bbaff(l, lid0, live, x0);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(16u32);
		let t7 = cgt_r(x1, t6);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x1, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t8);
		let t13 = splat(32u32);
		let t14 = add_r(t13, t12);
		t3 = bsl_r(t4, t14, t3);
	}
	{
		let t15 = [Z; 8];
		t3 = bsl_r(t5, t15, t3);
	}
	res = t3;
	return res;
}

/// `ukl_clz64`.
#[inline(always)]
pub(super) unsafe fn i1627590ea39c2a8c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[r + 8]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[r + 8])));
	return res;
}

/// `delta_stopped`.
#[inline(always)]
pub(super) unsafe fn i162ef67b957a5c7f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `text_ok`.
#[inline(never)]
pub(super) unsafe fn i1683d7da77f4b31c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = ied4bd14356d91481(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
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

/// `merge_segments_items_n`.
#[inline(never)]
pub(super) unsafe fn i171d35c2f5076617(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	res = x6_36;
	return res;
}

/// `shape_ix_key`.
#[inline(never)]
pub(super) unsafe fn i179eb5ff46e9340c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = add64(x0, splat64(x3.wrapping_add(4u32) as u64));
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		let t3 = and_r(t2, live);
		if !any(&t3) { break; }
		let t4 = add64(x0, splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64));
		let t5 = lda_u8(t4, live);
		let t6 = add64(x2, splat64((x5 as u64).wrapping_mul(4u64)));
		sta_u32(t6, live, t5);
		let t7 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
pub(super) unsafe fn i17dbef0e0d90a33e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i180dcd96710880d0(l, lid0, live, x0, x1, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `span_set`.
#[inline(never)]
pub(super) unsafe fn i180bc594eb6abc0e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) {
	let mut x5 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = and_r(x1, t0);
	x5 = cat_w(lo(t1), [Z; 8]);
	let t2 = [Z; 8];
	let t3 = ceq_r(x3, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: [uint32x4_t; 8] = lo(x2);
		let t9 = sub64(cat_w(t8, [Z; 8]), x5);
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[8]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[9]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		vst1q_u32(t13xl.as_mut_ptr().add(8), t9[2]); vst1q_u32(t13xh.as_mut_ptr().add(8), t9[10]); vst1q_u32(t13yl.as_mut_ptr().add(8), t11[2]); vst1q_u32(t13yh.as_mut_ptr().add(8), t12[2]);
		vst1q_u32(t13xl.as_mut_ptr().add(12), t9[3]); vst1q_u32(t13xh.as_mut_ptr().add(12), t9[11]); vst1q_u32(t13yl.as_mut_ptr().add(12), t11[3]); vst1q_u32(t13yh.as_mut_ptr().add(12), t12[3]);
		vst1q_u32(t13xl.as_mut_ptr().add(16), t9[4]); vst1q_u32(t13xh.as_mut_ptr().add(16), t9[12]); vst1q_u32(t13yl.as_mut_ptr().add(16), t11[4]); vst1q_u32(t13yh.as_mut_ptr().add(16), t12[4]);
		vst1q_u32(t13xl.as_mut_ptr().add(20), t9[5]); vst1q_u32(t13xh.as_mut_ptr().add(20), t9[13]); vst1q_u32(t13yl.as_mut_ptr().add(20), t11[5]); vst1q_u32(t13yh.as_mut_ptr().add(20), t12[5]);
		vst1q_u32(t13xl.as_mut_ptr().add(24), t9[6]); vst1q_u32(t13xh.as_mut_ptr().add(24), t9[14]); vst1q_u32(t13yl.as_mut_ptr().add(24), t11[6]); vst1q_u32(t13yh.as_mut_ptr().add(24), t12[6]);
		vst1q_u32(t13xl.as_mut_ptr().add(28), t9[7]); vst1q_u32(t13xh.as_mut_ptr().add(28), t9[15]); vst1q_u32(t13yl.as_mut_ptr().add(28), t11[7]); vst1q_u32(t13yh.as_mut_ptr().add(28), t12[7]);
		for j in 0..32 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: [uint32x4_t; 8] = [vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4)), vld1q_u32(t13xl.as_ptr().add(8)), vld1q_u32(t13xl.as_ptr().add(12)), vld1q_u32(t13xl.as_ptr().add(16)), vld1q_u32(t13xl.as_ptr().add(20)), vld1q_u32(t13xl.as_ptr().add(24)), vld1q_u32(t13xl.as_ptr().add(28))];
		let t15: [uint32x4_t; 8] = [vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4)), vld1q_u32(t13xh.as_ptr().add(8)), vld1q_u32(t13xh.as_ptr().add(12)), vld1q_u32(t13xh.as_ptr().add(16)), vld1q_u32(t13xh.as_ptr().add(20)), vld1q_u32(t13xh.as_ptr().add(24)), vld1q_u32(t13xh.as_ptr().add(28))];
		let t16 = cat_w(t14, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18: [uint32x4_t; 8] = lo(x1);
	let t19 = add64(x0, cat_w(t18, [Z; 8]));
	sta_u32(t19, live, t4);
	let t20 = splat(4u32);
	let t21 = add_r(x1, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(x0, cat_w(t22, [Z; 8]));
	sta_u32(t23, live, x3);
}

/// `clif_f16_view`.
#[inline(always)]
pub(super) unsafe fn i180dcd96710880d0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x1, splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	res = lda_u32(t0, live);
	return res;
}

/// `doc_of`.
#[inline(never)]
pub(super) unsafe fn i1810beb08637554d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia80f21088587b443(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = ia80f21088587b443(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = ia80f21088587b443(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = if4a2a18cf1e31747(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `desc_row`.
#[inline(never)]
pub(super) unsafe fn i18359fdf48c65428(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [[Z; 16]; 5];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		let t5 = lt64(x4, x5);
		let t6 = and_r(t5, live);
		if !any(&t6) { break; }
		let t7 = add64(x4, x5);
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
		let t10: [uint32x4_t; 8] = [vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4)), vld1q_u32(t9xl.as_ptr().add(8)), vld1q_u32(t9xl.as_ptr().add(12)), vld1q_u32(t9xl.as_ptr().add(16)), vld1q_u32(t9xl.as_ptr().add(20)), vld1q_u32(t9xl.as_ptr().add(24)), vld1q_u32(t9xl.as_ptr().add(28))];
		let t11: [uint32x4_t; 8] = [vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4)), vld1q_u32(t9xh.as_ptr().add(8)), vld1q_u32(t9xh.as_ptr().add(12)), vld1q_u32(t9xh.as_ptr().add(16)), vld1q_u32(t9xh.as_ptr().add(20)), vld1q_u32(t9xh.as_ptr().add(24)), vld1q_u32(t9xh.as_ptr().add(28))];
		x6 = cat_w(t10, t11);
		let t12 = mul64(x6, splat64(32u64));
		let t13 = add64(x3, t12);
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = and_r(t15, live);
		if any(&t16) {
			x4 = add64(x6, splat64(1u64));
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = mul64(x4, splat64(32u64));
	let t19 = add64(x3, t18);
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = and_r(t17, t21);
	let mut t23 = [Z; 16];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		let t26 = mul64(x4, splat64(32u64));
		let t27 = add64(x3, t26);
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `order_passes_again_inner`.
#[inline(never)]
pub(super) unsafe fn i1840eee6ecb7bfa0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x10 = id5858dfa9d658fbe(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
								let t28 = iaf9fd41f2b6bc337(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = iaf9fd41f2b6bc337(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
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

/// `merge_stats_items_n`.
#[inline(never)]
pub(super) unsafe fn i18efcdc8fdce919e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = if10ad79210918743(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = i1247c69c0756d331(l, lid0, t14, x8, t16);
		let t18: [uint32x4_t; 8];
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t23 = ia8460821a6031a8c(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i944fd9d5a3b9a4b2(l, lid0, t14, t17.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `clif_bloom_hash`.
#[inline(never)]
pub(super) unsafe fn i192d9cc10e739491(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [[Z; 8]; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = 0u64;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	x6 = shr64(x4, 32u64 as u32);
	x7 = lo(x6);
	let t0 = splat(18446744072069020081u64 as u32);
	x8 = mul_r(x7, t0);
	x9 = eor_r(x5, x8);
	x10 = core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32))));
	x11 = eor_r(x9, x10);
	let t1 = splat(18446744071661406827u64 as u32);
	x12 = mul_r(x11, t1);
	x13 = core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32))));
	x14 = eor_r(x12, x13);
	let t2 = splat(18446744072681074229u64 as u32);
	x15 = mul_r(x14, t2);
	x16 = core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32))));
	x17 = eor_r(x15, x16);
	let t3 = splat(668265263u32);
	x18 = mul_r(x17, t3);
	x19 = core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32))));
	x20 = eor_r(x18, x19);
	x21 = cat_w(lo(x17), [Z; 8]);
	x22 = cat_w(lo(x20), [Z; 8]);
	x23 = shl64(x22, 32u64 as u32);
	x24 = orr_r(x23, x21);
	res = x24;
	return res;
}

/// `sk_label_add`.
#[inline(never)]
pub(super) unsafe fn i19fb0875364a59a1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) -> bool {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i3075e09cf99736d9(l, lid0, live, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = add64(x0, splat64(56u64));
	let t4 = lda_u64(t3, live);
	let t5 = ge64(t4, splat64(1024u64));
	let t6 = and_r(live, t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = add64(x0, splat64(18768u64));
		let t9 = i2c52a3f3060df2cf(l, lid0, t6, x0, x1);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t9[r]));
		let t12 = cat_w(t10, t11);
		let t13 = add64(t8, t12);
		let t14 = add64(t13, splat64(0u64.wrapping_mul(8u64)));
		let t15 = lda_u64(t14, t6);
		let t16 = eq64(t15, splat64((-1i64) as u64));
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = and_r(t7, live);
	if any(&t17) {
		res = 0i32 != 0;
		return res;
	}
	ifc1a06c5580543be(l, lid0, live, x0);
	x3 = i2c52a3f3060df2cf(l, lid0, live, x0, x1);
	let t18 = add64(x0, splat64(18768u64));
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t21 = cat_w(t19, t20);
	let t22 = add64(t18, t21);
	let t23 = add64(t22, splat64(0u64.wrapping_mul(8u64)));
	let t24 = lda_u64(t23, live);
	let t25 = eq64(t24, splat64((-1i64) as u64));
	let t26 = and_r(t25, live);
	if any(&t26) {
		let t27 = add64(x0, splat64(18768u64));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t30 = cat_w(t28, t29);
		let t31 = add64(t27, t30);
		let t32 = add64(t31, splat64(0u64.wrapping_mul(8u64)));
		sta_u64(t32, live, x1);
		let t33 = add64(x0, splat64(18768u64));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t36 = cat_w(t34, t35);
		let t37 = add64(t33, t36);
		let t38 = add64(t37, splat64(1u64.wrapping_mul(8u64)));
		let t39 = splat64(0i64 as u64);
		sta_u64(t38, live, t39);
		let t40 = add64(x0, splat64(56u64));
		let t41 = lda_u64(t40, live);
		let t42 = t41;
		let t43 = add64(t41, splat64(1u64));
		sta_u64(t40, live, t43);
	} else {
		let t44 = add64(x0, splat64(18768u64));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t47 = cat_w(t45, t46);
		let t48 = add64(t44, t47);
		let t49 = add64(t48, splat64(1u64.wrapping_mul(8u64)));
		let t50 = lda_u64(t49, live);
		let t51 = eq64(t50, splat64(0i64 as u64));
		let t52 = and_r(t51, live);
		if any(&t52) {
			let t53 = add64(x0, splat64(72u64));
			let t54 = lda_u64(t53, live);
			let t55 = t54;
			let t56 = sub64(t54, splat64(1u64));
			sta_u64(t53, live, t56);
		}
	}
	let t57 = add64(x0, splat64(18768u64));
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t60 = cat_w(t58, t59);
	let t61 = add64(t57, t60);
	let t62 = add64(t61, splat64(1u64.wrapping_mul(8u64)));
	x4 = lda_u64(t62, live);
	let t63 = add64(x0, splat64(64u64));
	let t64 = lda_u64(t63, live);
	let t65 = mul64(splat64(2u64), x4);
	let t66 = mul64(t65, splat64(x2));
	let t67 = add64(t66, splat64(x2.wrapping_mul(x2)));
	let t68 = add64(t64, t67);
	sta_u64(t63, live, t68);
	let t69 = add64(x0, splat64(18768u64));
	let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t72 = cat_w(t70, t71);
	let t73 = add64(t69, t72);
	let t74 = add64(t73, splat64(1u64.wrapping_mul(8u64)));
	let t75 = lda_u64(t74, live);
	let t76 = add64(t75, splat64((x2 as i64) as u64));
	sta_u64(t74, live, t76);
	res = 1i32 != 0;
	return res;
}

/// `refused`.
#[inline(never)]
pub(super) unsafe fn i1a6450ccb336631b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = lda_u32(t3, live);
	let t5 = [Z; 8];
	res = cne_r(t4, t5);
	return res;
}

/// `rel_get`.
#[inline(always)]
pub(super) unsafe fn i1aae886c4512f3bb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i97737303c8819697(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i1b3563d1c740f171(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i5ecb9fc1db2c1ef7(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i2ca38d97a4f6c7a6(l, lid0, live, t4, x1, x2);
	return res;
}

/// `rr_counted`.
#[inline(never)]
pub(super) unsafe fn i1bb3a740d48c2770(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i3dcd0291c597b7f1(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = i068857783951e6bd(l, lid0, t2, x0, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `k0_item`.
#[inline(never)]
pub(super) unsafe fn i1bbf7b298dd7e82f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: [uint32x4_t; 8], x4: &mut [[uint32x4_t; 16]; 25], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = ia80f21088587b443(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = ibc33ca054547fb87(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	let t7 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t8 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = mul_r(t9, t8);
	let t11 = add_r(t7, t10);
	let t12 = splat(2u32);
	let t13 = mul_r(t12, x3);
	let t14 = [Z; 8];
	let t15 = add_r(t13, t14);
	let t16 = splat(4u32);
	let t17 = mul_r(t16, t15);
	let t18 = add_r(t11, t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(x6, cat_w(t19, [Z; 8]));
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t22 = i5e34ef8aac590d6b(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t23 = iota(0u32);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t24, 168);
	(*x4)[0] = bsl_w(live, t25, (*x4)[0]);
	let t26 = ix_on(live, t23);
	let t27 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t26, 168);
	(*x4)[1] = bsl_w(live, t27, (*x4)[1]);
	let t28 = ix_on(live, t23);
	let t29 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 168);
	(*x4)[2] = bsl_w(live, t29, (*x4)[2]);
	let t30 = ix_on(live, t23);
	let t31 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(24) as *const u8, t30, 168);
	(*x4)[3] = bsl_w(live, t31, (*x4)[3]);
	let t32 = ix_on(live, t23);
	let t33 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(32) as *const u8, t32, 168);
	(*x4)[4] = bsl_w(live, t33, (*x4)[4]);
	let t34 = ix_on(live, t23);
	let t35 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(40) as *const u8, t34, 168);
	(*x4)[5] = bsl_w(live, t35, (*x4)[5]);
	let t36 = ix_on(live, t23);
	let t37 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(48) as *const u8, t36, 168);
	(*x4)[6] = bsl_w(live, t37, (*x4)[6]);
	let t38 = ix_on(live, t23);
	let t39 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(56) as *const u8, t38, 168);
	(*x4)[7] = bsl_w(live, t39, (*x4)[7]);
	let t40 = ix_on(live, t23);
	let t41 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(64) as *const u8, t40, 168);
	(*x4)[8] = bsl_w(live, t41, (*x4)[8]);
	let t42 = ix_on(live, t23);
	let t43 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(72) as *const u8, t42, 168);
	(*x4)[9] = bsl_w(live, t43, (*x4)[9]);
	let t44 = ix_on(live, t23);
	let t45 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(80) as *const u8, t44, 168);
	(*x4)[10] = bsl_w(live, t45, (*x4)[10]);
	let t46 = ix_on(live, t23);
	let t47 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(88) as *const u8, t46, 168);
	(*x4)[11] = bsl_w(live, t47, (*x4)[11]);
	let t48 = ix_on(live, t23);
	let t49 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(96) as *const u8, t48, 168);
	(*x4)[12] = bsl_w(live, t49, (*x4)[12]);
	let t50 = ix_on(live, t23);
	let t51 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(104) as *const u8, t50, 168);
	(*x4)[13] = bsl_w(live, t51, (*x4)[13]);
	let t52 = ix_on(live, t23);
	let t53 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(112) as *const u8, t52, 168);
	(*x4)[14] = bsl_w(live, t53, (*x4)[14]);
	let t54 = ix_on(live, t23);
	let t55 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(120) as *const u8, t54, 168);
	(*x4)[15] = bsl_w(live, t55, (*x4)[15]);
	let t56 = ix_on(live, t23);
	let t57 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(128) as *const u8, t56, 168);
	(*x4)[16] = bsl_w(live, t57, (*x4)[16]);
	let t58 = ix_on(live, t23);
	let t59 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(136) as *const u8, t58, 168);
	(*x4)[17] = bsl_w(live, t59, (*x4)[17]);
	let t60 = ix_on(live, t23);
	let t61 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(144) as *const u8, t60, 168);
	(*x4)[18] = bsl_w(live, t61, (*x4)[18]);
	let t62 = ix_on(live, t23);
	let t63 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(152) as *const u8, t62, 168);
	(*x4)[19] = bsl_w(live, t63, (*x4)[19]);
	let t64 = ix_on(live, t23);
	let t65 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(160) as *const u8, t64, 168);
	(*x4)[20] = bsl_w(live, t65, (*x4)[20]);
	let t66 = ie796b11575408d11(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	(*x4)[21] = bsl_w(live, t66, (*x4)[21]);
	let t67 = add64(x6, splat64(384u64));
	let t68: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t69 = ldj_u32(|j| (t68[j] as *const u8) as *const u8);
	let t70 = cat_w(lo(t69), [Z; 8]);
	(*x4)[22] = bsl_w(live, t70, (*x4)[22]);
	let t71 = add64(x6, splat64(388u64));
	let t72: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t73 = ldj_u32(|j| (t72[j] as *const u8) as *const u8);
	let t74 = cat_w(lo(t73), [Z; 8]);
	(*x4)[23] = bsl_w(live, t74, (*x4)[23]);
	let t75 = add64(x6, splat64(392u64));
	let t76: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = cat_w(lo(t77), [Z; 8]);
	(*x4)[24] = bsl_w(live, t78, (*x4)[24]);
	let t79 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t80 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t81 = mul_r(t9, t80);
	let t82 = add_r(t79, t81);
	let t83 = mul_r(t12, x3);
	let t84 = splat(1u32);
	let t85 = add_r(t83, t84);
	let t86 = mul_r(t16, t85);
	let t87 = add_r(t82, t86);
	let t88: [uint32x4_t; 8] = lo(t87);
	let t89 = add64(x6, cat_w(t88, [Z; 8]));
	res = lda_u32(t89, live);
	return res;
}

/// `runs_sign`.
#[inline(never)]
pub(super) unsafe fn i1bcaf7f851e93a68(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(600u64));
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(t1, cat_w(t4, [Z; 8]));
	let t6 = add64(x0, t5);
	res = lda_u32(t6, live);
	return res;
}

/// `state_end`.
#[inline(never)]
pub(super) unsafe fn i1bef39072917c230(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(arg0 as usize as u64);
		let t2 = splat(x1);
		let t3 = i82077382454d6ac7(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(31);
		let t8 = words8(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `k0_pass_keep_inner`.
#[inline(never)]
pub(super) unsafe fn i1c7ed86cf6e488a8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [[Z; 8]; 14];
	let [mut x10, mut x11, mut x12, mut x16] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		let t14 = add64(x10, splat64(320u64));
		let t15: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = ne64(t16, splat64(18446744073709551615u64));
		let t18 = and_r(live, t17);
		{
			live = bic_r(live, t18);
		}
		if any(&live) {
			let t19 = splat64(arg0 as usize as u64);
			let t20 = splat((arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = ifc3b415854bb4f11(l, lid0, live, t19, t20);
			let t21 = addrs_w(x11, live);
			let t22 = splat64(arg0 as usize as u64);
			let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x12 = ifc3b415854bb4f11(l, lid0, live, t22, t23);
			let t24 = addrs_w(x12, live);
			x13 = 0u32;
			let mut t25 = live;
			loop {
				let t26 = i3c6dc8bcdedbe1e6(l, lid0, t25, x12);
				let t27 = splat(x13);
				let t28 = clt_r(t27, t26);
				t25 = and_r(t25, t28);
				if !any(&t25) { break; }
				let mut t29 = [Z; 8];
				let t30 = splat(x13);
				let t31 = if618bfd2adfeebd2(l, lid0, t25, x12, t30);
				let t32: [uint32x4_t; 8] = lo(t31);
				x14 = i6d9827d475a11cdb(l, lid0, t25, x11, t32);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x14, t33);
				let t35 = and_r(t25, t34);
				if any(&t35) {
					t29 = orr_r(t29, t35);
				}
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t29[r]));
				if any(&t36) {
					let t37: [uint32x4_t; 8] = lo(x14);
					let t38 = add64(x11, cat_w(t37, [Z; 8]));
					sta_u32(t38, t36, t33);
					let t39 = add64(x11, splat64(376u64));
					let t40: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
					let t42: [uint32x4_t; 8] = lo(t41);
					let t43 = splat(8u32);
					let t44 = add_r(x14, t43);
					let t45: [uint32x4_t; 8] = lo(t44);
					let t46 = add64(x11, cat_w(t45, [Z; 8]));
					sta_u32(t46, t36, t42);
					let t47 = add64(x11, splat64(376u64));
					let t48: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t49 = cat_w(lo(x14), [Z; 8]);
					sta_u64(t47, t36, t49);
				}
				let t50 = and_r(t25, live);
				let t51 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			x15 = 0u32;
			let mut t52 = live;
			loop {
				let t53 = splat(if x15 < 8u32 { u32::MAX } else { 0 });
				t52 = and_r(t52, t53);
				if !any(&t52) { break; }
				let t54 = add64(x10, splat64(352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64));
				let t55: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64) as u64 as usize));
				let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
				let t57 = splat(4294967295u32);
				let t58 = ceq_r(t56, t57);
				let t59 = and_r(t52, t58);
				{
					live = bic_r(live, t59);
				}
				let t60 = and_r(t52, live);
				let t61 = x15;
				x15 = x15.wrapping_add(1u32);
				t52 = and_r(t52, live);
			}
			if any(&live) {
				x16 = i65978f932063dead(l, lid0, live, arg0, arg2);
				let t62 = addrs_w(x16, live);
				x17 = ifa3c062e7d5a68c9(l, lid0, live, x16);
				x18 = i394eac75ede6698c(l, lid0, live, x10, x17);
				x19 = t0;
				x20 = 0u32;
				let mut t63 = live;
				loop {
					let t64 = splat(x20);
					let t65 = clt_r(t64, x17);
					t63 = and_r(t63, t65);
					if !any(&t63) { break; }
					let t66 = add64(x10, splat64(400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64));
					let t67: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
					x21 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
					let t68 = splat(x20);
					let t69 = ie796b11575408d11(l, lid0, t63, x16, t68);
					x22 = lo(t69);
					x23 = 64u32;
					x24 = i6d9827d475a11cdb(l, lid0, t63, x11, x22);
					let t70 = add64(x11, splat64(376u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t72 = ldj_u64(|j| (t71[j] as *const u8) as *const u8);
					x25 = lo(t72);
					let t73 = splat(4294967295u32);
					let t74 = cne_r(x24, t73);
					let t75 = splat(24u32);
					let t76 = add_r(x24, t75);
					let t77: [uint32x4_t; 8] = lo(t76);
					let t78 = add64(x11, cat_w(t77, [Z; 8]));
					let t79 = lda_u32(t78, t63);
					let t80 = splat(8u32);
					let t81 = cne_r(t79, t80);
					let t82 = and_r(t74, t81);
					let t83 = and_r(t63, t82);
					{
						x24 = bsl_r(t83, t73, x24);
					}
					let t84 = ceq_r(x24, t73);
					let t85 = cne_r(x25, t0);
					let t86 = and_r(t84, t85);
					let t87 = add_r(x25, t75);
					let t88: [uint32x4_t; 8] = lo(t87);
					let t89 = add64(x11, cat_w(t88, [Z; 8]));
					let t90 = lda_u32(t89, t63);
					let t91 = ceq_r(t90, t80);
					let t92 = and_r(t86, t91);
					let mut t93 = [Z; 8];
					let t94 = and_r(t63, t92);
					let t95 = bic_r(t63, t92);
					{
						t93 = bsl_r(t94, x25, t93);
					}
					{
						t93 = bsl_r(t95, t73, t93);
					}
					x26 = t93;
					let t96 = cne_r(x24, t73);
					let mut t97 = [Z; 8];
					let t98 = and_r(t63, t96);
					let t99 = bic_r(t63, t96);
					{
						t97 = bsl_r(t98, t0, t97);
					}
					if any(&t99) {
						let t100 = i161a2983fb23b35a(l, lid0, t99, x11);
						let t101 = cne_r(x26, t73);
						let mut t102 = [Z; 8];
						let t103 = and_r(t99, t101);
						let t104 = bic_r(t99, t101);
						{
							t102 = bsl_r(t103, t0, t102);
						}
						{
							let t105 = splat(x23);
							t102 = bsl_r(t104, t105, t102);
						}
						let t106 = add_r(t100, t102);
						t97 = bsl_r(t99, t106, t97);
					}
					x27 = t97;
					let t107 = cgt_r(x27, t0);
					let t108 = and_r(t63, t107);
					let mut t109: [uint32x4_t; 8] = t107;
					if any(&t108) {
						let t110 = add64(x11, splat64(352u64));
						let t111: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
						let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
						let t113: [uint32x4_t; 8] = lo(t112);
						let t114 = splat(384u32);
						let t115 = add_r(t114, t113);
						let t116 = add_r(t115, x27);
						let t117 = cat_w(lo(t116), [Z; 8]);
						let t118 = i76669831f2634dac(l, lid0, t108, arg5, 12u32, t117);
						let t119 = mvn_r(t118);
						t109 = bsl_r(t108, t119, t109);
					}
					let t120 = and_r(t63, t109);
					{
						live = bic_r(live, t120);
					}
					let t121 = and_r(t63, live);
					if any(&t121) {
						let t122 = ceq_r(x24, t73);
						let t123 = and_r(t121, t122);
						{
							i4595f955e583f12d(l, lid0, t123, x11);
						}
						let t124 = cne_r(x26, t73);
						let t125 = and_r(t121, t124);
						{
							let t126 = add_r(x26, t80);
							let t127: [uint32x4_t; 8] = lo(t126);
							let t128 = add64(x11, cat_w(t127, [Z; 8]));
							let t129 = lda_u32(t128, t125);
							let t130 = add64(x11, splat64(376u64));
							let t131: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
							let t132 = cat_w(lo(t129), [Z; 8]);
							sta_u64(t130, t125, t132);
						}
						let t133 = ceq_r(x24, t73);
						let t134 = ceq_r(x26, t73);
						x28 = and_r(t133, t134);
						let t135 = cne_r(x24, t73);
						let mut t136 = [Z; 8];
						let t137 = and_r(t121, t135);
						let t138 = bic_r(t121, t135);
						{
							t136 = bsl_r(t137, x24, t136);
						}
						{
							let t139 = cne_r(x26, t73);
							let mut t140 = [Z; 8];
							let t141 = and_r(t138, t139);
							let t142 = bic_r(t138, t139);
							{
								t140 = bsl_r(t141, x26, t140);
							}
							{
								let t143 = add64(x11, splat64(352u64));
								let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
								let t145 = ldj_u64(|j| (t144[j] as *const u8) as *const u8);
								let t146: [uint32x4_t; 8] = lo(t145);
								let t147 = splat(384u32);
								let t148 = add_r(t147, t146);
								t140 = bsl_r(t142, t148, t140);
							}
							t136 = bsl_r(t138, t140, t136);
						}
						x29 = t136;
						let t149 = splat(4u32);
						let t150 = add_r(x29, t149);
						let t151: [uint32x4_t; 8] = lo(t150);
						let t152 = add64(x11, cat_w(t151, [Z; 8]));
						sta_u32(t152, t121, t0);
						x30 = 0u32;
						loop {
							if !(x30 < 4u32) { break; }
							let t153: [uint32x4_t; 8] = lo(x29);
							let t154 = add64(x11, cat_w(t153, [Z; 8]));
							let t155 = add64(t154, splat64(8u64));
							let t156 = add64(t155, splat64(2u32.wrapping_mul(x30) as u64));
							let t157 = splat(0u16 as u32);
							sta_u16(t156, t121, t157);
							let t158 = x30;
							x30 = x30.wrapping_add(1u32);
						}
						let t159 = add_r(x29, t75);
						let t160: [uint32x4_t; 8] = lo(t159);
						let t161 = add64(x11, cat_w(t160, [Z; 8]));
						sta_u32(t161, t121, t80);
						let t162 = splat(28u32);
						let t163 = add_r(x29, t162);
						let t164: [uint32x4_t; 8] = lo(t163);
						let t165 = add64(x11, cat_w(t164, [Z; 8]));
						sta_u32(t165, t121, t0);
						x31 = 0u32;
						loop {
							if !(x31 < 8u32) { break; }
							let t166 = add_r(x19, x21);
							let t167 = i514e8b7c7d65246f(l, lid0, t121, x10, x17, x18, t166, x31);
							let t168 = i514e8b7c7d65246f(l, lid0, t121, x10, x17, x18, x19, x31);
							let t169 = sub_r(t167, t168);
							let t170 = add_r(x29, t2);
							let t171 = splat(4u32.wrapping_mul(x31));
							let t172 = add_r(t170, t171);
							let t173: [uint32x4_t; 8] = lo(t172);
							let t174 = add64(x11, cat_w(t173, [Z; 8]));
							sta_u32(t174, t121, t169);
							let t175 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let t176: [uint32x4_t; 8] = lo(x29);
						let t177 = add64(x11, cat_w(t176, [Z; 8]));
						sta_u32(t177, t121, x22);
						let t178 = and_r(t121, x28);
						{
							let t179 = splat(x23);
							let t180 = add_r(x29, t179);
							let t181 = splat(384u32);
							let t182 = sub_r(t180, t181);
							let t183 = add64(x11, splat64(352u64));
							let t184: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
							let t185 = cat_w(lo(t182), [Z; 8]);
							sta_u64(t183, t178, t185);
						}
						let t186 = ceq_r(x24, t73);
						let t187 = and_r(t121, t186);
						{
							i684c01982c996425(l, lid0, t187, x11, x29);
						}
						x19 = add_r(x19, x21);
					}
					let t188 = and_r(t63, live);
					let t189 = x20;
					x20 = x20.wrapping_add(1u32);
					t63 = and_r(t63, live);
				}
			}
		}
	}
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i1c90f52535a6cb13(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = i1627590ea39c2a8c(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, 3u64 as u32);
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = and_r(t25, live);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i54e549701f24facb(l, lid0, live, x0, x44, x45);
		x47 = x46;
		x9 = x47;
	} else {
		let t27 = add64(x0, x4);
		x48 = lda_u32(t27, live);
		x10 = i22d747af56b4ed5e(l, lid0, live, x0, x4, x5, x6);
		let t28 = splat(4u32);
		let t29 = ceq_r(x48, t28);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r]));
		let t30 = cne_r(x49, t24);
		let t31 = and_r(t30, live);
		if any(&t31) {
			let t32 = add64(x0, x10);
			x12 = lda_u32(t32, live);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t33 = add64(x4, splat64(4u64));
			let t34 = add64(x0, t33);
			x14 = lda_u32(t34, live);
			let t35 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r]));
			let t36 = cne_r(x50, t24);
			let t37 = and_r(t36, live);
			if any(&t37) {
				x51 = x13;
				x15 = x51;
			} else {
				let t38 = splat(18446744071562067968u64 as u32);
				let t39 = ceq_r(x14, t38);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r]));
				let t40 = cne_r(x52, t24);
				let t41 = and_r(t40, live);
				if any(&t41) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = add64(x4, x56);
					let t42 = add64(x0, x17);
					x57 = lda_u32(t42, live);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					't43: loop {
						if !(1i32 != 0) { break; }
						't44: {
							let t45 = clt_r(x18, x19);
							x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r]));
							let t46 = cne_r(x61, t24);
							let t47 = and_r(t46, live);
							if any(&t47) {
								x62 = sub_r(x19, x18);
								x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))));
								x64 = add_r(x18, x63);
								x65 = cat_w(lo(x64), [Z; 8]);
								x66 = shl64(x65, 3u64 as u32);
								x67 = add64(x17, x66);
								let t48 = add64(x67, splat64(8u64));
								let t49 = add64(x0, t48);
								x68 = lda_u32(t49, live);
								let t50 = cle_r(x68, x6);
								x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r]));
								x70 = add_r(x64, t21);
								let t51 = cne_r(x69, t24);
								let mut t52 = [Z; 8];
								let t53 = and_r(live, t51);
								let t54 = bic_r(live, t51);
								{
									t52 = bsl_r(t53, x70, t52);
								}
								{
									t52 = bsl_r(t54, x18, t52);
								}
								x71 = t52;
								let t55 = cne_r(x69, t24);
								let mut t56 = [Z; 8];
								let t57 = and_r(live, t55);
								let t58 = bic_r(live, t55);
								{
									t56 = bsl_r(t57, x19, t56);
								}
								{
									t56 = bsl_r(t58, x64, t56);
								}
								x72 = t56;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't44;
							} else {
								x75 = x18;
								x20 = x75;
								break 't43;
							}
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, 3u64 as u32);
					x78 = add64(x17, x77);
					let t59 = add64(x78, splat64(4u64));
					let t60 = add64(x0, t59);
					x79 = lda_u32(t60, live);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, 32u64 as u32);
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t61 = add64(x0, x10);
			x86 = lda_u64(t61, live);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `k0_pass_keep_items_inner`.
#[inline(never)]
pub(super) unsafe fn i1cac8189542ac0f8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = ic69c9fefbe79b9ed(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `layer_part`.
#[inline(never)]
pub(super) unsafe fn i1cbab2a2d5c772d9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 64);
	x2 = i37fe9192d745a96a(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 64);
	x3 = i7af55189104a6a9d(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = and_r(t5, t6);
		if !any(&t5) { break; }
		let t7 = add_r(x2, x3);
		x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1)));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = [Z; 8];
		let t11 = i1aae886c4512f3bb(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = and_r(t5, t12);
		{
			let t14 = splat(1u32);
			let t15 = add_r(x5, t14);
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = bic_r(t5, t12);
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = and_r(live, t17);
	let mut t19: [uint32x4_t; 8] = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 64);
		let t22 = [Z; 8];
		let t23 = i1aae886c4512f3bb(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = [Z; 8];
	let t26 = and_r(live, t19);
	let t27 = bic_r(live, t19);
	{
		t25 = bsl_r(t26, x2, t25);
	}
	{
		let t28 = splat(4294967295u32);
		t25 = bsl_r(t27, t28, t25);
	}
	res = t25;
	return res;
}

/// `sk_group_emit`.
#[inline(never)]
pub(super) unsafe fn i1d5c98cbc64401cd(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x7, mut x13, mut x16, mut x18, mut x19, mut x23, mut x25, mut x27, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [[Z; 8]; 15];
	let [mut x11, mut x26] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, splat(u32::MAX));
	x6 = lo(t1);
	let t2 = addrs_w(x0, splat(u32::MAX));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4 = i65691894e97b70aa(l, lid0, splat(u32::MAX), t3);
	x7 = splat(2u32.wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = [Z; 8];
	let t8 = ceq_r(t6, t7);
	let t9 = and_r(t5, t8);
	{
		let t10 = add64(x1, splat64(x2 as u64));
		let t11 = splat(1u8 as u32);
		sta_u8(t10, t9, t11);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255)));
		let t13 = add64(x1, splat64(x2.wrapping_add(1u32) as u64));
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15 = splat(x2.wrapping_add(2u32));
		let t16 = i38bec69584f304fd(l, lid0, t9, x1, t15, t14);
	}
	let t17 = ne64(x1, splat64(0u64));
	if any(&t17) {
		x8 = x3;
		loop {
			let t18 = iota(x8);
			let t19 = splat(256u32);
			let t20 = clt_r(t18, t19);
			if !all(&t20) { break; }
			let t21 = add64(x0, splat64(80u64));
			let t22: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t23: [uint32x4_t; 8] = lo(t18);
			let t24 = add64(t21, cat_w(t23, [Z; 8]));
			let t25 = lda_u8(t24, splat(u32::MAX));
			let t26 = splat(x2);
			let t27 = add_r(t26, x7);
			let t28 = add_r(t27, t18);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = add64(x1, cat_w(t29, [Z; 8]));
			staf_u8(t30, t25);
			x8 = x8.wrapping_add(x4);
		}
		let mut t31 = live;
		loop {
			let t32 = iota(x8);
			let t33 = splat(256u32);
			let t34 = clt_r(t32, t33);
			t31 = and_r(t31, t34);
			if !any(&t31) { break; }
			let t35 = add64(x0, splat64(80u64));
			let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t37: [uint32x4_t; 8] = lo(t32);
			let t38 = add64(t35, cat_w(t37, [Z; 8]));
			let t39 = lda_u8(t38, t31);
			let t40 = splat(x2);
			let t41 = add_r(t40, x7);
			let t42 = add_r(t41, t32);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x1, cat_w(t43, [Z; 8]));
			sta_u8(t44, t31, t39);
			let t45 = and_r(t31, live);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t46 = splat(256u32);
	x7 = add_r(x7, t46);
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t47 = iota(x10);
		let t48 = clt_r(t47, t46);
		let mut t49 = [Z; 16];
		let t50 = mvn_r(t48);
		if any(&t48) {
			let t51 = add64(x0, splat64(336u64));
			let t52: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(336u64 as u64 as usize));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t47[r]));
			let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t47[r]));
			let t55 = cat_w(t53, t54);
			let t56 = add64(t51, t55);
			let t57 = lda_u32(t56, t48);
			let t58 = sx64(t57);
			let t59: [uint32x4_t; 16];
			let t60 = bits(&t48);
			if t60.count_ones() <= 2 {
				let t61 = words16(t58);
				let mut t62 = [0u32; 64];
				let mut t63 = t60;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = splat64((((t61[32 + j] as u64) << 32 | t61[j] as u64) as i64) as u64);
					let t65 = i98d36738a8d8554a(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[32 + j] = vgetq_lane_u32::<0>(t65[8]);
				}
				t59 = regs16(t62);
			} else {
				t59 = i98d36738a8d8554a(l, lid0, t48, t58);
			}
			t49 = bsl_w(t48, t59, t49);
		}
		{
			let t66 = splat64(0u64);
			t49 = bsl_w(t50, t66, t49);
		}
		x11 = t49;
		let t67 = clt_r(t47, t46);
		let mut t68 = [Z; 8];
		let t69 = mvn_r(t67);
		if any(&t67) {
			let t70: [uint32x4_t; 8];
			let t71 = bits(&t67);
			if t71.count_ones() <= 2 {
				let t72 = words16(x11);
				let mut t73 = [0u32; 32];
				let mut t74 = t71;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = splat64((t72[32 + j] as u64) << 32 | t72[j] as u64);
					let t76 = iacebe593eac14019(l, lid0, splat(u32::MAX), t75);
					t73[j] = vgetq_lane_u32::<0>(t76[0]);
				}
				t70 = regs8(t73);
			} else {
				t70 = iacebe593eac14019(l, lid0, t67, x11);
			}
			t68 = bsl_r(t67, t70, t68);
		}
		{
			t68 = bsl_r(t69, t7, t68);
		}
		let t77 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t68, x3, x4, arg8);
		let t78 = iota(0u32);
		x12_0 = ld_u32((t77.as_ptr() as *const u8) as *const u8, t78, 8);
		x12_4 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(4) as *const u8, t78, 8);
		let t79 = ne64(x1, splat64(0u64));
		let t80 = clt_r(t47, t46);
		let t81 = and_r(t79, t80);
		{
			let t82 = splat(x2);
			let t83 = add_r(t82, x7);
			let t84 = add_r(t83, x12_0);
			let t85 = i619ad887c3397b6e(l, lid0, t81, x1, t84, x11);
		}
		x7 = add_r(x7, x12_4);
		x9 = x9.wrapping_add(x4);
	}
	let t86 = ceq_r(x6, t7);
	if any(&t86) {
		let t87 = add64(x0, splat64(16u64));
		let t88: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(16u64 as u64 as usize));
		let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
		x13 = lo(t89);
		let t90 = cat_w(lo(x13), [Z; 8]);
		x14 = i65691894e97b70aa(l, lid0, splat(u32::MAX), t90);
		x15 = 0u32;
		loop {
			let t91 = splat(x15);
			let t92 = clt_r(t91, x13);
			if !any(&t92) { break; }
			let t93 = add64(x0, splat64(1360u64));
			let t94: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t95 = add64(t93, splat64((x15 as u64).wrapping_mul(16u64)));
			let t96: [usize; 32] = core::array::from_fn(|j| t94[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t97 = add64(t95, splat64(0u64.wrapping_mul(8u64)));
			let t98: [usize; 32] = core::array::from_fn(|j| t96[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = i98d36738a8d8554a(l, lid0, splat(u32::MAX), t99);
			let t101 = i65691894e97b70aa(l, lid0, splat(u32::MAX), t100);
			let t102 = add64(x0, splat64(1360u64));
			let t103: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t104 = add64(t102, splat64((x15 as u64).wrapping_mul(16u64)));
			let t105: [usize; 32] = core::array::from_fn(|j| t103[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t106 = add64(t104, splat64(1u64.wrapping_mul(8u64)));
			let t107: [usize; 32] = core::array::from_fn(|j| t105[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
			let t109 = i65691894e97b70aa(l, lid0, splat(u32::MAX), t108);
			x14 = x14.wrapping_add(t101.wrapping_add(t109));
			let t110 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t111 = ne64(x1, splat64(0u64));
		let t112 = ceq_r(t6, t7);
		let t113 = and_r(t111, t112);
		{
			let t114 = splat(x2);
			let t115 = add_r(t114, x7);
			let t116 = cat_w(lo(x13), [Z; 8]);
			x16 = i38bec69584f304fd(l, lid0, t113, x1, t115, t116);
			x17 = 0u32;
			loop {
				let t117 = splat(x17);
				let t118 = clt_r(t117, x13);
				let t119 = and_r(t118, t113);
				if !any(&t119) { break; }
				let t120 = add64(x0, splat64(1360u64));
				let t121: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t122 = add64(t120, splat64((x17 as u64).wrapping_mul(16u64)));
				let t123: [usize; 32] = core::array::from_fn(|j| t121[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t124 = add64(t122, splat64(0u64.wrapping_mul(8u64)));
				let t125: [usize; 32] = core::array::from_fn(|j| t123[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t126 = ldj_u64(|j| (t125[j] as *const u8) as *const u8);
				let t127 = i98d36738a8d8554a(l, lid0, t113, t126);
				let t128 = i38bec69584f304fd(l, lid0, t113, x1, x16, t127);
				let t129 = add64(x0, splat64(1360u64));
				let t130: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t131 = add64(t129, splat64((x17 as u64).wrapping_mul(16u64)));
				let t132: [usize; 32] = core::array::from_fn(|j| t130[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t133 = add64(t131, splat64(1u64.wrapping_mul(8u64)));
				let t134: [usize; 32] = core::array::from_fn(|j| t132[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t135 = ldj_u64(|j| (t134[j] as *const u8) as *const u8);
				x16 = i38bec69584f304fd(l, lid0, t113, x1, t128, t135);
				let t136 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t137 = splat(x14);
		res = add_r(x7, t137);
		return res;
	}
	let t138 = splat(2u32);
	let t139 = ceq_r(x6, t138);
	if any(&t139) {
		let t140 = add64(x0, splat64(48u64));
		let t141: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(48u64 as u64 as usize));
		let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
		x18 = lo(t142);
		x19 = t7;
		x20 = x3;
		let mut t143 = live;
		loop {
			let t144 = bits(&t143);
			if t144.count_ones() <= 2 {
				let mut t145 = t144;
				while t145 != 0 {
					let j = t145.trailing_zeros() as usize;
					t145 &= t145 - 1;
					let t146 = words16(x0);
					let mut x0_j: *const u8 = ((t146[32 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8;
					let t147 = words8(x18);
					let mut x18_j: u32 = t147[j];
					let t148 = words8(x19);
					let mut x19_j: u32 = t148[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18_j) { break; }
						let mut t149: bool = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t149 {
							t149 = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t150: u32;
						if t149 {
							t150 = 1u32;
						} else {
							t150 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t150);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t151 = words8(x19);
					t151[j] = x19_j as u32;
					x19 = regs8(t151);
				}
				break;
			}
			let t152 = iota(x20);
			let t153 = clt_r(t152, x18);
			t143 = and_r(t143, t153);
			if !any(&t143) { break; }
			let t154 = add64(x0, splat64(18768u64));
			let t155: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t156: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t157: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t158 = cat_w(t156, t157);
			let t159 = add64(t154, t158);
			let t160 = add64(t159, splat64(0u64.wrapping_mul(8u64)));
			let t161 = lda_u64(t160, t143);
			let t162 = ne64(t161, splat64((-1i64) as u64));
			let t163 = add64(x0, splat64(18768u64));
			let t164: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t166: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t167 = cat_w(t165, t166);
			let t168 = add64(t163, t167);
			let t169 = add64(t168, splat64(1u64.wrapping_mul(8u64)));
			let t170 = lda_u64(t169, t143);
			let t171 = lt64s(splat64(0i64 as u64), t170);
			let t172 = and_r(t162, t171);
			let mut t173 = [Z; 8];
			let t174 = and_r(t143, t172);
			let t175 = bic_r(t143, t172);
			{
				let t176 = splat(1u32);
				t173 = bsl_r(t174, t176, t173);
			}
			{
				t173 = bsl_r(t175, t7, t173);
			}
			let t177 = add_r(x19, t173);
			x19 = bsl_r(t143, t177, x19);
			let t178 = and_r(t143, live);
			x20 = x20.wrapping_add(x4);
		}
		let t179 = ia79d546f711e5d39(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t179);
		let t180 = ne64(x1, splat64(0u64));
		let t181 = ceq_r(t6, t7);
		let t182 = and_r(t180, t181);
		{
			let t183 = splat(x2);
			let t184 = add_r(t183, x7);
			let t185 = cat_w(lo(x19), [Z; 8]);
			let t186 = i619ad887c3397b6e(l, lid0, t182, x1, t184, t185);
		}
		let t187 = cat_w(lo(x19), [Z; 8]);
		let t188 = iacebe593eac14019(l, lid0, splat(u32::MAX), t187);
		x7 = add_r(x7, t188);
		x21 = 0u32;
		loop {
			let t189 = splat(x21);
			let t190 = clt_r(t189, x18);
			if !any(&t190) { break; }
			x22 = x3.wrapping_add(x21);
			let t191 = iota(x22);
			let t192 = clt_r(t191, x18);
			let t193 = add64(x0, splat64(18768u64));
			let t194: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t195: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t196: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t197 = cat_w(t195, t196);
			let t198 = add64(t193, t197);
			let t199 = add64(t198, splat64(0u64.wrapping_mul(8u64)));
			let t200 = lda_u64(t199, splat(u32::MAX));
			let t201 = ne64(t200, splat64((-1i64) as u64));
			let t202 = and_r(t192, t201);
			let t203 = add64(x0, splat64(18768u64));
			let t204: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t205: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t207 = cat_w(t205, t206);
			let t208 = add64(t203, t207);
			let t209 = add64(t208, splat64(1u64.wrapping_mul(8u64)));
			let t210 = lda_u64(t209, splat(u32::MAX));
			let t211 = lt64s(splat64(0i64 as u64), t210);
			x23 = and_r(t202, t211);
			let mut t212 = [Z; 8];
			let t213 = mvn_r(x23);
			if any(&x23) {
				let t214 = add64(x0, splat64(18768u64));
				let t215: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t216: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t217: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t218 = cat_w(t216, t217);
				let t219 = add64(t214, t218);
				let t220 = add64(t219, splat64(0u64.wrapping_mul(8u64)));
				let t221 = lda_u64(t220, x23);
				let t222 = iacebe593eac14019(l, lid0, x23, t221);
				let t223 = add64(x0, splat64(18768u64));
				let t224: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t227 = cat_w(t225, t226);
				let t228 = add64(t223, t227);
				let t229 = add64(t228, splat64(1u64.wrapping_mul(8u64)));
				let t230 = lda_u64(t229, x23);
				let t231 = iacebe593eac14019(l, lid0, x23, t230);
				let t232 = add_r(t222, t231);
				t212 = bsl_r(x23, t232, t212);
			}
			{
				t212 = bsl_r(t213, t7, t212);
			}
			let t233 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t212, x3, x4, arg8);
			let t234 = iota(0u32);
			x24_0 = ld_u32((t233.as_ptr() as *const u8) as *const u8, t234, 8);
			x24_4 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(4) as *const u8, t234, 8);
			let t235 = ne64(x1, splat64(0u64));
			let t236 = and_r(t235, x23);
			{
				let t237 = splat(x2);
				let t238 = add_r(t237, x7);
				let t239 = add_r(t238, x24_0);
				let t240 = add64(x0, splat64(18768u64));
				let t241: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t243: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t244 = cat_w(t242, t243);
				let t245 = add64(t240, t244);
				let t246 = add64(t245, splat64(0u64.wrapping_mul(8u64)));
				let t247 = lda_u64(t246, t236);
				let t248 = i619ad887c3397b6e(l, lid0, t236, x1, t239, t247);
				let t249 = add64(x0, splat64(18768u64));
				let t250: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t253 = cat_w(t251, t252);
				let t254 = add64(t249, t253);
				let t255 = add64(t254, splat64(1u64.wrapping_mul(8u64)));
				let t256 = lda_u64(t255, t236);
				let t257 = i619ad887c3397b6e(l, lid0, t236, x1, t248, t256);
			}
			x7 = add_r(x7, x24_4);
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t258 = splat(1u32);
	x25 = ceq_r(x6, t258);
	let mut t259 = [Z; 16];
	let t260 = mvn_r(x25);
	{
		let t261 = add64(x0, splat64(2384u64));
		let t262: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(2384u64 as u64 as usize));
		t259 = bsl_w(x25, t261, t259);
	}
	{
		let t263 = add64(x0, splat64(51536u64));
		let t264: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(51536u64 as u64 as usize));
		t259 = bsl_w(t260, t263, t259);
	}
	x26 = t259;
	let t265 = addrs_w(x26, splat(u32::MAX));
	let mut t266 = [Z; 8];
	let t267 = mvn_r(x25);
	{
		let t268 = splat(4096u32);
		t266 = bsl_r(x25, t268, t266);
	}
	{
		let t269 = splat(8192u32);
		t266 = bsl_r(t267, t269, t266);
	}
	x27 = t266;
	x28 = t7;
	x29 = x3;
	let mut t270 = live;
	loop {
		let t271 = bits(&t270);
		if t271.count_ones() <= 2 {
			let mut t272 = t271;
			while t272 != 0 {
				let j = t272.trailing_zeros() as usize;
				t272 &= t272 - 1;
				let t273 = words16(x26);
				let mut x26_j: *const u8 = ((t273[32 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8;
				let t274 = words8(x27);
				let mut x27_j: u32 = t274[j];
				let t275 = words8(x28);
				let mut x28_j: u32 = t275[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27_j) { break; }
					let t276: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t276 = 1u32;
					} else {
						t276 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t276);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t277 = words8(x28);
				t277[j] = x28_j as u32;
				x28 = regs8(t277);
			}
			break;
		}
		let t278 = iota(x29);
		let t279 = clt_r(t278, x27);
		t270 = and_r(t270, t279);
		if !any(&t270) { break; }
		let t280: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t278[r]));
		let t281: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t278[r]));
		let t282 = cat_w(t280, t281);
		let t283 = add64(x26, t282);
		let t284 = lda_u32(t283, t270);
		let t285 = cne_r(t284, t7);
		let mut t286 = [Z; 8];
		let t287 = and_r(t270, t285);
		let t288 = bic_r(t270, t285);
		{
			t286 = bsl_r(t287, t258, t286);
		}
		{
			t286 = bsl_r(t288, t7, t286);
		}
		let t289 = add_r(x28, t286);
		x28 = bsl_r(t270, t289, x28);
		let t290 = and_r(t270, live);
		x29 = x29.wrapping_add(x4);
	}
	let t291 = ia79d546f711e5d39(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t291);
	let t292 = ne64(x1, splat64(0u64));
	let t293 = ceq_r(t6, t7);
	let t294 = and_r(t292, t293);
	{
		let t295 = splat(x2);
		let t296 = add_r(t295, x7);
		let t297 = cat_w(lo(x28), [Z; 8]);
		x30 = i619ad887c3397b6e(l, lid0, t294, x1, t296, t297);
		let t298 = and_r(x25, t294);
		if any(&t298) {
			let t299 = add64(x0, splat64(24u64));
			let t300: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
			let t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302 = i98d36738a8d8554a(l, lid0, t294, t301);
			let t303 = i38bec69584f304fd(l, lid0, t294, x1, x30, t302);
		}
	}
	let t304 = cat_w(lo(x28), [Z; 8]);
	let t305 = iacebe593eac14019(l, lid0, splat(u32::MAX), t304);
	let mut t306 = [Z; 8];
	let t307 = mvn_r(x25);
	if any(&x25) {
		let t308 = add64(x0, splat64(24u64));
		let t309: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
		let t310 = ldj_u64(|j| (t309[j] as *const u8) as *const u8);
		let t311 = i98d36738a8d8554a(l, lid0, x25, t310);
		let t312: [uint32x4_t; 8];
		let t313 = bits(&x25);
		if t313.count_ones() <= 2 {
			let t314 = words16(t311);
			let mut t315 = [0u32; 32];
			let mut t316 = t313;
			while t316 != 0 {
				let j = t316.trailing_zeros() as usize;
				t316 &= t316 - 1;
				let t317 = splat64((t314[32 + j] as u64) << 32 | t314[j] as u64);
				let t318 = i65691894e97b70aa(l, lid0, splat(u32::MAX), t317);
				t315[j] = t318;
			}
			t312 = regs8(t315);
		} else {
			let t319 = i65691894e97b70aa(l, lid0, x25, t311);
			t312 = splat(t319);
		}
		t306 = bsl_r(x25, t312, t306);
	}
	{
		t306 = bsl_r(t307, t7, t306);
	}
	let t320 = add_r(t305, t306);
	x7 = add_r(x7, t320);
	res = i525282adfbaf41b4(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `clif_f16_length`.
#[inline(always)]
pub(super) unsafe fn i1d8f6df6885ef918(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i34488f804126bff2(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `part_of`.
#[inline(never)]
pub(super) unsafe fn i1de32444731d2e2f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(4u64));
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = mul_r(t15, x2);
		let t17 = add_r(t14, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(t12, cat_w(t18, [Z; 8]));
		let t20 = lda_u32(t19, t8);
		let t21 = if86de6c19dcaa840(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i1ecc5eea615cef97(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = iacc9df14adc5a623(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !any(&t10) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32))));
			let t14 = splat(255u32);
			let t15 = and_r(t13, t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t17 = splat(8u32);
			let t18 = mul_r(t17, t16);
			let t19: [uint32x4_t; 8] = lo(t15);
			let t20: [uint32x4_t; 8] = lo(t18);
			let t21 = shlv64(cat_w(t19, [Z; 8]), t20);
			let t22 = orr_r(x2, t21);
			x2 = bsl_w(t10, t22, x2);
			let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = and_r(t10, t25);
			{
				let t27 = i4e3f06b1e8c7ace3(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = i4e3f06b1e8c7ace3(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = i4e3f06b1e8c7ace3(l, lid0, live, x1, t35);
	return res;
}

/// `phase_sketch`.
#[inline(never)]
pub(super) unsafe fn i1ee3d1860dca5ab8(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x21] = [[Z; 8]; 9];
	let [mut x9, mut x10] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = add64(x2, splat64((383u32 & (!63u32)) as u64));
	let t1 = splat(84352u32);
	let t2 = mul_r(x3, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	x9 = add64(t0, cat_w(t3, [Z; 8]));
	let t4 = addrs_w(x9, splat(u32::MAX));
	let t5 = splat64(0u64);
	x10 = t5;
	let t6 = addrs_w(x10, splat(u32::MAX));
	let t7 = splat(4294967295u32);
	x11 = t7;
	let t8 = [Z; 8];
	x12 = t8;
	let t9 = iota(x0i);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
	let t11 = cne_r(t10, t7);
	if any(&t11) {
		let t12 = ld_u64(x0b as *const u8, t9, 40);
		let t13 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
		x10 = ia80f21088587b443(l, lid0, splat(u32::MAX), t12, t13);
		let t14 = addrs_w(x10, splat(u32::MAX));
		let t15 = add64(x10, splat64(336u64));
		let t16: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(336u64 as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		x13 = lo(t17);
		let t18 = splat(216u32);
		let t19 = add_r(x13, t18);
		x14 = ie820b1b77c50be08(l, lid0, splat(u32::MAX), x10, t19, 1u32);
		let t20 = add_r(x13, t18);
		let t21 = i0b4d1a0b8240c5f7(l, lid0, splat(u32::MAX), x10, t20);
		let t22 = splat(8u32);
		let t23 = mul_r(t22, x3);
		let t24 = cgt_r(t21, t23);
		let mut t25: [uint32x4_t; 8] = t24;
		if any(&t24) {
			let t26 = mul_r(t22, x3);
			let t27 = add_r(x14, t26);
			let t28 = i0b4d1a0b8240c5f7(l, lid0, t24, x10, t27);
			let t29 = cgt_r(t28, t8);
			t25 = bsl_r(t24, t29, t25);
		}
		if any(&t25) {
			let t30 = mul_r(t22, x3);
			let t31 = add_r(x14, t30);
			x11 = ie820b1b77c50be08(l, lid0, splat(u32::MAX), x10, t31, 1u32);
			let t32 = mul_r(t22, x3);
			let t33 = add_r(x14, t32);
			let t34 = i0b4d1a0b8240c5f7(l, lid0, splat(u32::MAX), x10, t33);
			x12 = add_r(x11, t34);
		}
	}
	let t35 = cne_r(x11, t7);
	if any(&t35) {
		ie6fcd337d6af80ff(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x15 = i21aa605487e56a14(l, lid0, splat(u32::MAX), x1);
	x16 = id9cd7abb8bfde04c(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t36 = iota(x4);
		let t37 = ceq_r(t36, t8);
		let t38 = and_r(live, t37);
		if any(&t38) {
			i769e57a0a3b89a76(l, lid0, t38, x9);
			let t39 = cne_r(x11, t7);
			let t40 = and_r(t38, t39);
			let mut t41: [uint32x4_t; 8] = t39;
			if any(&t40) {
				let t42 = i63cc125fe7784318(l, lid0, t40, x9, x10, x11, x12);
				let t43 = mvn_r(t42);
				t41 = bsl_r(t40, t43, t41);
			}
			let t44 = and_r(t41, t38);
			if any(&t44) {
				i769e57a0a3b89a76(l, lid0, t38, x9);
			}
			x17 = 0u32;
			x18 = iee18d63e4ba89977(l, lid0, t38, x1, x15);
			loop {
				let t45 = splat(x17);
				let t46 = clt_r(t45, x18);
				let t47 = and_r(t46, t38);
				if !any(&t47) { break; }
				let t48 = splat(x17);
				let t49 = i15a6c470cbc4be7d(l, lid0, t38, x1, x15, t48, x3);
				iee88836117525813(l, lid0, t38, x9, t49, 1u64);
				let t50 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x19 = 0u32;
			x20 = iee18d63e4ba89977(l, lid0, t38, x1, x16);
			loop {
				let t51 = splat(x19);
				let t52 = clt_r(t51, x20);
				let t53 = and_r(t52, t38);
				if !any(&t53) { break; }
				let t54 = ix_on(t38, t9);
				let t55 = ld_u64(x0b as *const u8, t54, 40);
				let t56 = ix_on(t38, t9);
				let t57 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 40);
				let t58 = splat(x19);
				let t59 = splat(1u32);
				let t60 = i15a6c470cbc4be7d(l, lid0, t38, x1, x16, t58, t59);
				let t61: [uint32x4_t; 8] = lo(t60);
				let t62 = i981e296eb9ca17db(l, lid0, t38, t55, t57, t61, x3);
				i7e761e4029fe30ec(l, lid0, t38, x9, t62, 1u64);
				let t63 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x21 = i1d5c98cbc64401cd(l, lid0, x9, t5, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t64 = iota(x4);
		let t65 = ceq_r(t64, t8);
		let t66 = and_r(live, t65);
		{
			let t67 = splat(8u32);
			let t68 = i5d08ca41c921edbb(l, lid0, t66, arg5, 1u32, x21, t67);
			let t69 = bits(&t66);
			if t69 != 0 {
			    let j = 31 - t69.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t68)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t70 = i1d5c98cbc64401cd(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t71 = iota(x4);
		let t72 = ceq_r(t71, t8);
		let t73 = and_r(live, t72);
		{
			let t74 = splat(216u32);
			let t75 = add_r(x15, t74);
			let t76 = ie820b1b77c50be08(l, lid0, t73, x1, t75, 1u32);
			let t77 = splat(8u32);
			let t78 = mul_r(t77, x3);
			let t79 = add_r(t76, t78);
			let t80 = splat(x22);
			i180bc594eb6abc0e(l, lid0, t73, x1, t79, t80, x21, 1u32);
		}
	}
}

/// `clif_rows_len`.
#[inline(never)]
pub(super) unsafe fn i1fcb4fc3c4652dbc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = add64(x0, splat64(x2));
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `clif_rel_group`.
#[inline(never)]
pub(super) unsafe fn i202cb95d92141903(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x9, mut x17, mut x19, mut x24, mut x32, mut x33, mut x34] = [[Z; 8]; 8];
	let [mut x6, mut x7, mut x8, mut x10, mut x13, mut x14, mut x15, mut x16, mut x18, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x35, mut x36, mut x37, mut x38, mut x39] = [[Z; 16]; 23];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = 0u64;
	x5 = [Z; 8];
	let t0 = splat64(0u64);
	x6 = t0;
	x7 = t0;
	x8 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x0, splat64(x4.wrapping_add(112u64)));
	x9 = lda_u32(t1, live);
	x10 = sx64(x9);
	x11 = x4.wrapping_add(112u64);
	x12 = x11 & 18446744073709551608u64;
	x13 = mul64(x10, splat64(8u64));
	x14 = add64(splat64(x12), x13);
	x15 = cat_w(lo(x5), [Z; 8]);
	x16 = mul64(x15, splat64(120u64));
	x7 = add64(x14, x16);
	let t2 = add64(x7, splat64(36u64));
	let t3 = add64(x0, t2);
	x17 = lda_u32(t3, live);
	x18 = cat_w(lo(x17), [Z; 8]);
	let t4 = eq64(x18, splat64(0u64));
	x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r]));
	let t5 = splat(0i32 as u32);
	let t6 = cne_r(x19, t5);
	let t7 = and_r(live, t6);
	{
		x20 = 0u64;
		x21 = x20;
		let t8 = splat64(x21);
		x8 = bsl_w(t7, t8, x8);
	}
	let t9 = bic_r(live, t6);
	{
		let t10 = add64(x7, splat64(24u64));
		let t11 = add64(x0, t10);
		x22 = lda_u64(t11, t9);
		x23 = and_r(x6, x22);
		let t12 = add64(x7, splat64(32u64));
		let t13 = add64(x0, t12);
		x24 = lda_u32(t13, t9);
		x25 = sx64(x24);
		x26 = add64(x7, splat64(32u64));
		x27 = and_r(x26, splat64(18446744073709551612u64));
		x28 = mul64(x25, splat64(4u64));
		x29 = add64(x27, x28);
		x30 = shl64(x23, 2u64 as u32);
		x31 = add64(x29, x30);
		let t14 = add64(x0, x31);
		x32 = lda_u32(t14, t9);
		let t15 = add64(x31, splat64(4u64));
		let t16 = add64(x0, t15);
		x33 = lda_u32(t16, t9);
		x34 = sub_r(x33, x32);
		x35 = cat_w(lo(x32), [Z; 8]);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), [Z; 8]);
		x38 = orr_r(x36, x37);
		x39 = x38;
		x8 = bsl_w(t9, x39, x8);
	}
	res = x8;
	return res;
}

/// `semi_change_semi_items_n`.
#[inline(always)]
pub(super) unsafe fn i208a905d179fe71c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `blob_find`.
#[inline(never)]
pub(super) unsafe fn i20cab8b1cf1fde71(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3: &mut [[uint32x4_t; 8]; 6]) -> [uint32x4_t; 8] {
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
			let t17 = i67a5a0cc289dbe8d(l, lid0, t12, t14, t15, x5, t16);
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
			let t28 = i67a5a0cc289dbe8d(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			(*x3)[0] = bsl_r(t24, t29, (*x3)[0]);
			let t30 = splat64(arg0 as usize as u64);
			let t31 = splat(x1);
			let t32 = splat(5u32);
			let t33 = i67a5a0cc289dbe8d(l, lid0, t24, t30, t31, x5, t32);
			(*((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16])) = bsl_w(t24, t33, *((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16]));
			let t34 = splat64(arg0 as usize as u64);
			let t35 = splat(x1);
			let t36 = splat(6u32);
			let t37 = i67a5a0cc289dbe8d(l, lid0, t24, t34, t35, x5, t36);
			(*((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16])) = bsl_w(t24, t37, *((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16]));
			let t38 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t38, res);
			live = bic_r(live, t24);
		}
		let t39 = and_r(t8, live);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t42 = cat_w(lo(t40), lo(t41));
		let t43 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t42);
		let t44 = cat_w(lo(t43), hi(t43));
		let t45 = i6bd205b451bb5546(l, lid0, t39, t44);
		x5 = bsl_r(t39, t45, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `room_of_room_of_items_inner`.
#[inline(never)]
pub(super) unsafe fn i215c0c79d7076088(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i4e0560843ed06c21(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `atoms_of`.
#[inline(never)]
pub(super) unsafe fn i215c4c27d5178dbd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [[u8; 16]; 32] {
	let [mut x1_0, mut x1_8] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = splat64(0u64);
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = add64(x0, splat64(40u64));
	x1_8 = lda_u64(t2, live);
	let mut t3 = [[0u8; 16]; 32];
	let t4 = words16(x1_0);
	let t5 = words16(x1_8);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t5[32 + j] as u64) << 32 | t5[j] as u64); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `semi_change_semi_inner`.
#[inline(never)]
pub(super) unsafe fn i216cdfc6a21df389(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [[Z; 8]; 2];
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
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = ia80f21088587b443(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = ia80f21088587b443(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = ia80f21088587b443(l, lid0, splat(u32::MAX), t22, t23);
	i1328d9d2ceadca7b(l, lid0, arg0, arg2, 1i32 != 0, t18, t21, t24, x9, x10, arg8, arg8_x7);
}

/// `rows_rel`.
#[inline(always)]
pub(super) unsafe fn i21aa605487e56a14(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `k0_args`.
#[inline(never)]
pub(super) unsafe fn i21b67cbd2af3e668(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x6 = splat64(0i64 as u64);
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(x0b as usize as u64), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = i7c3eabb075c88ea4(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = and_r(t6, t8);
		if !any(&t6) { break; }
		let mut t9 = [Z; 8];
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64(x0b as usize as u64), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		let t15 = i1bb3a740d48c2770(l, lid0, t6, t14, x7);
		let t16 = mvn_r(t15);
		let t17 = and_r(t6, t16);
		if any(&t17) {
			t9 = orr_r(t9, t17);
		}
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r]));
		if any(&t18) {
			loop {
				let t19 = words8(t18);
				for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t20 = ix_on(t18, t0);
				let t21 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t20, 200);
				let t22 = iota(0u32);
				let t23 = words8(t22);
				stj_u64(t18, t21, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 48));
				let t24 = cat_w(lo(x2), [Z; 8]);
				let t25 = words8(t22);
				stj_u64(t18, t24, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 48));
				let t26 = words8(t22);
				stj_u64(t18, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 48));
				let t27 = splat64(((-1i32) as i64) as u64);
				let t28 = words8(t22);
				stj_u64(t18, t27, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t28[j] as usize * 48));
				let t29 = add64(x6, splat64(1i64 as u64));
				let t30 = x6;
				x6 = bsl_w(t18, t29, x6);
				let t31 = words8(t22);
				stj_u64(t18, t30, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t31[j] as usize * 48));
				let t32 = cat_w(lo(x7), [Z; 8]);
				let t33 = words8(t22);
				stj_u64(t18, t32, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t33[j] as usize * 48));
				let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t22[r], vdupq_n_u32(48)));
				let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t22[r], vdupq_n_u32(48)));
				let t36 = cat_w(lo(t34), lo(t35));
				let t37 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t36);
				let t38 = cat_w(lo(t37), hi(t37));
				i7699cd3d2b62b791(l, lid0, t18, x1b, x1i, 2u32, t38);
				if !(0i32 != 0) { break; }
			}
			let mut t39 = t18;
			loop {
				x9 = i83f0d1400517514b(l, lid0, t39, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t40 = cne_r(x9, t7);
				let t41 = and_r(t39, t40);
				{
					res = bsl_r(t41, x9, res);
					live = bic_r(live, t41);
				}
				t39 = and_r(t39, live);
				if any(&t39) {
					let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t39 = and_r(t39, t42);
				}
				if !any(&t39) { break; }
			}
		}
		let t43 = and_r(t6, live);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = add64(splat64(x0b as usize as u64), t46);
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = id76cf2400a00975b(l, lid0, t43, t48, x4, x7);
		x7 = bsl_r(t43, t49, x7);
		t6 = and_r(t6, live);
	}
	if any(&live) {
		let t50 = splat(4294967295u32);
		res = bsl_r(live, t50, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_col_at`.
#[inline(never)]
pub(super) unsafe fn i22d747af56b4ed5e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x14: u64 = 0;
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [[Z; 16]; 26];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x0, x4);
	x7 = lda_u32(t1, live);
	x8 = cat_w(lo(x5), [Z; 8]);
	x9 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x8);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x10 = shrv64(x9, t5);
	x11 = add64(x10, splat64(1u64));
	let t6 = i1627590ea39c2a8c(l, lid0, live, x11);
	x12 = cat_w(lo(t6), [Z; 8]);
	x13 = sub64(splat64(63u64), x12);
	x14 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x13);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x15 = shlv64(splat64(x14), t9);
	x16 = add64(x15, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x8);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x17 = shlv64(x16, t12);
	x18 = sub64(x9, x17);
	x19 = add64(x8, x13);
	x20 = add64(x19, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x20);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x21 = shrv64(x18, t15);
	x22 = shl64(x13, 2u64 as u32);
	x23 = add64(x22, x21);
	let t16: [uint32x4_t; 8] = lo(x20);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x24 = shlv64(splat64(x14), t18);
	x25 = add64(x24, splat64(18446744073709551615u64));
	x26 = and_r(x18, x25);
	x27 = shl64(x23, 3u64 as u32);
	x28 = add64(x4, x27);
	let t19 = add64(x28, splat64(8u64));
	let t20 = add64(x0, t19);
	x29 = lda_u64(t20, live);
	x30 = add64(x4, x29);
	x31 = cat_w(lo(x7), [Z; 8]);
	x32 = mul64(x26, x31);
	x33 = add64(x30, x32);
	res = x33;
	return res;
}

/// `rr_child`.
#[inline(never)]
pub(super) unsafe fn i2380493c96f13000(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i7c3eabb075c88ea4(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = i44b5feef9c27bd7b(l, lid0, t0, x0, x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = and_r(t0, t5);
		{
			res = bsl_r(t6, x3, res);
			live = bic_r(live, t6);
		}
		let t7 = and_r(t0, live);
		x3 = id76cf2400a00975b(l, lid0, t7, x0, x1, x3);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_ld_window`.
#[inline(never)]
pub(super) unsafe fn i23f2febeb8465a22(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = add64(x0, x1);
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = add64(x0, x1);
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = add64(x0, x1);
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = add64(x0, x1);
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), [Z; 8]);
		return res;
	}
	let t7 = add64(x0, x1);
	let t8 = add64(x0, x1);
	let t9 = splat(7u32);
	let t10 = and_r(lo(t8), t9);
	let t11: [uint32x4_t; 8] = lo(t10);
	x3 = sub64(t7, cat_w(t11, [Z; 8]));
	let t12 = addrs_w(x3, live);
	let t13 = add64(x0, x1);
	let t14 = and_r(lo(t13), t9);
	let t15 = splat(8u32);
	x4 = mul_r(t14, t15);
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = [Z; 8];
	let t19 = cne_r(x4, t18);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21 = add_r(x4, t20);
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = and_r(t19, t23);
	let mut t25 = [Z; 16];
	let t26 = and_r(live, t24);
	let t27 = bic_r(live, t24);
	{
		let t28 = add64(x3, splat64(1u64.wrapping_mul(8u64)));
		let t29: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = sub_r(t22, x4);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = orr_r(x5, t33);
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
pub(super) unsafe fn i23f49c2ce71ec9be(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i34488f804126bff2(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

