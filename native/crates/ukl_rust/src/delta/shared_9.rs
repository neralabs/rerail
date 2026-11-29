//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_sym_text`.
#[inline(always)]
pub(super) unsafe fn i8c32ce7d867d2f19(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i02002c7a33a06b8c(l, lid0, live, &mut (*x0), x1);
	let t1 = add64((*x0)[2], t0);
	res = lda_u32(t1, live);
	return res;
}

/// `consolidate_place_items_n`.
#[inline(never)]
pub(super) unsafe fn i8c4137f3739dcb67(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, (t6.as_ptr() as *const u8), 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((12u64) as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `sk_rank_put`.
#[inline(never)]
pub(super) unsafe fn i8c54232eb05d9dc9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i819cc91ca6ba0719(l, lid0, live, x1);
	let t0 = add64(x0, splat64(51536u64));
	let t1 = icf173f8932790d5f(l, lid0, live, x3);
	let t2 = if87e9d37db1b46a0(l, lid0, live, x3);
	let t3 = i2de9ff3b0177a601(l, lid0, live, t1, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t0, t6);
	let t8 = lda_u32(t7, live);
	let t9: [uint32x4_t; 8] = lo(x2);
	let t10 = add_r(t8, t9);
	sta_u32(t7, live, t10);
}

/// `k0_atom`.
#[inline(never)]
pub(super) unsafe fn i8cbacf1fa71bbdec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i9605653f572ce159(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = and_r(t0, t2);
		{
			res = bsl_r(t3, x8, res);
			live = bic_r(live, t3);
		}
		t0 = and_r(t0, live);
		if any(&t0) {
			let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			t0 = and_r(t0, t4);
		}
		if !(any(&t0)) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(0u32);
			let t7 = words8(t6);
			stj_u64(live, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t7[j] as usize * 48));
			let t8 = cat_w(lo(x2), [Z; 8]);
			let t9 = words8(t6);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t9[j] as usize * 48));
			let t10 = words8(t6);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t10[j] as usize * 48));
			let t11 = splat64(((((-1i32) as i64)) as u64));
			let t12 = words8(t6);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t6);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t13[j] as usize * 48));
			let t14 = words8(t6);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t14[j] as usize * 48));
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t6[r], vdupq_n_u32(48)));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t6[r], vdupq_n_u32(48)));
			let t17 = cat_w(lo(t15), lo(t16));
			let t18 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t17);
			let t19 = cat_w(lo(t18), hi(t18));
			ib4accc27c4548351(l, lid0, live, x1b, x1i, 1u32, t19);
			if !(((0i32) != 0)) { break; }
		}
		x10 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x5, 30u32);
		let t20 = splat(4294967295u32);
		let t21 = ceq_r(x10, t20);
		let mut t22 = [Z; 8];
		let t23 = and_r(live, t21);
		let t24 = bic_r(live, t21);
		{
			t22 = bsl_r(t23, t20, t22);
		}
		if any(&t24) {
			let t25 = i9bea13e838ca8449(l, lid0, t24, &mut (*x0), x1b, x1i, x2, x3, x10, &mut (*x6));
			t22 = bsl_r(t24, t25, t22);
		}
		res = bsl_r(live, t22, res);
		live = bic_r(live, live);
	}
	res
}

/// `atoms_end`.
#[inline(never)]
pub(super) unsafe fn i8d115fcb7cad6494(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 64u32, 8u32);
	let t4 = mul64(splat64(8u64), x1);
	let t5 = add64(t3, t4);
	let t6 = add64(t2, t5);
	res = lda_u64(t6, live);
	return res;
}

/// `cache_slots_at`.
#[inline(never)]
pub(super) unsafe fn i8d3a53570ff4dfc9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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

/// `doc_of`.
#[inline(never)]
pub(super) unsafe fn i8d7dde8d0b56227c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = splat64(((arg0) as usize as u64));
	let t7 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = i335cdf2d5e145d93(l, lid0, live, t6, t7);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((arg1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = iefe777c103654daa(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `delta_work`.
#[inline(never)]
pub(super) unsafe fn i8d90988cbf443f8a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	let t3 = sub64(x1, splat64(1u64));
	let t4 = mul64(t3, splat64(32u64));
	x2 = add64(t1, t4);
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = and_r(t6, t9);
	let mut t11 = [Z; 16];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = add64(x2, splat64(16u64));
		let t15: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add((16u64) as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = add64(t16, splat64(320u64));
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `consolidate_sketch_items_inner`.
#[inline(never)]
pub(super) unsafe fn i8da6fa4088af377d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i0d23156e3f0d3365(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_docs`.
#[inline(always)]
pub(super) unsafe fn i8e0ded937e120bda(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((((x1 as *const u64).read_unaligned()) as u32));
	res = if7427150a26a82ee(l, lid0, live, t0, t1);
	return res;
}

/// `src_place_pass`.
#[inline(never)]
pub(super) unsafe fn i8e465b846854d116(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7576c41317915b29(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x7);
	let t4 = add_r(x8, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x3, cat_w(t5, [Z; 8]));
	let t7 = lda_u32(t6, live);
	let t8 = add64(x1, splat64(((x2) as u64)));
	let t9 = lda_u32(t8, live);
	let t10 = i728d00b48ba91033(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `ukl_sg_shuffle`.
#[inline(never)]
pub(super) unsafe fn i8f398e0b44c7a106(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(31u32);
	let t1 = and_r(x1, t0);
	let t2 = bits(&live);
	let t3 = words8(x0);
	let t4 = words8(t1);
	let mut t5 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some(t4[j] as usize & 31) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs8(t5);
	return res;
}

/// `n_out`.
#[inline(never)]
pub(super) unsafe fn i8f5c2dc3a8947b95(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(0u64));
	res = lda_u32(t3, live);
	return res;
}

/// `rows_init`.
#[inline(never)]
pub(super) unsafe fn i8f69ab107e58b32d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: &mut [[uint32x4_t; 8]; 16], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t4 = splat(255u32);
		let t5 = and_r((*x3)[t3], t4);
		let t6 = splat((x6).wrapping_mul(776u32));
		let t7 = add_r(x2, t6);
		let t8 = [Z; 8];
		let t9 = add_r(t7, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		sta_u32(t11, live, t5);
		let t12 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*x3)[t12], t13);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
		{
			let t18 = splat(((-2147483648i32) as u32));
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(((0i32) as u32));
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat((x6).wrapping_mul(776u32));
		let t21 = add_r(x2, t20);
		let t22 = splat(4u32);
		let t23 = add_r(t21, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(x0, cat_w(t24, [Z; 8]));
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = add_r(x1, t27);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = add64(x0, cat_w(t29, [Z; 8]));
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = add_r(x1, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(x0, cat_w(t34, [Z; 8]));
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = add_r(x1, t36);
	i4dd4f7cf869276c5(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `clif_col_at`.
#[inline(never)]
pub(super) unsafe fn i8f7e2b042a67635c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t6 = i9dbcb51de1196870(l, lid0, live, x11);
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
	x22 = shl64(x13, ((2u64) as u32));
	x23 = add64(x22, x21);
	let t16: [uint32x4_t; 8] = lo(x20);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x24 = shlv64(splat64(x14), t18);
	x25 = add64(x24, splat64(18446744073709551615u64));
	x26 = and_r(x18, x25);
	x27 = shl64(x23, ((3u64) as u32));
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

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i8fcf44acd6d1542d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = i1e3995083095dd67(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `merge_places_items_n`.
#[inline(never)]
pub(super) unsafe fn i904b047ac611557b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i8f5c2dc3a8947b95(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t17 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t21 = mul_r(t19, t20);
		let t22 = i2c2ad28c3ac66fa3(l, lid0, t14, t16, t21);
		let t23 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = ieaf7b6b0948fa158(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32(((t26.as_ptr() as *const u8)).wrapping_add((196u64) as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = add_r(t28, t29);
		let t31 = mul_r(t25, t30);
		let t32: [uint32x4_t; 8];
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
				let t40 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = i2c2ad28c3ac66fa3(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `merge_ranks_inner`.
#[inline(never)]
pub(super) unsafe fn i907ea589e1ef81a1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((0i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = add64(t33, splat64(20u64));
		let t35 = lda_u32(t34, live);
		let t36 = clt_r(x9, t35);
		let t37 = and_r(live, t36);
		if any(&t37) {
			i241f4af007e3967c(l, lid0, t37, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, (t31.as_ptr() as *const u8), 0u32, x12, x9);
		}
		let t38 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			let t41 = ix_on(t40, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t40, t14);
			let t44 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t43, 64);
			let t45 = ieea71350138890cb(l, lid0, t40, (t17.as_ptr() as *const u8), 0u32);
			let t46 = i8f5c2dc3a8947b95(l, lid0, t40, (t17.as_ptr() as *const u8), 0u32);
			let t47 = ic4bbcff312f5ae85(l, lid0, t40, (t45.as_ptr() as *const u8), 0u32, t46, x9);
			let t48 = splat(4u32);
			let t49 = mul_r(t48, t47);
			let t50 = add_r(t44, t49);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = add64(t42, cat_w(t51, [Z; 8]));
			sta_u32(t52, t40, x9);
		}
		let t53 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 184);
		let t56 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t57 = mul_r(t55, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = ix_on(t59, t14);
			let t61 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t60, 40);
			let t62 = ix_on(t59, t14);
			let t63 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t62, 40);
			let t64 = i1f937ad230ade49f(l, lid0, t59, (t10.as_ptr() as *const u8), 0u32, x12);
			let t65 = i0e149bdfb55197f2(l, lid0, t59, (t31.as_ptr() as *const u8), 0u32, (t64.as_ptr() as *const u8), 0u32);
			let t66 = i59cad0beffe4ce0c(l, lid0, t59, (t10.as_ptr() as *const u8), 0u32);
			let t67 = ix_on(t59, t14);
			let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
			let t69 = i700a268a2eaa4296(l, lid0, t59, (t17.as_ptr() as *const u8), 0u32);
			let t70 = mul_r(t68, t69);
			let t71 = i47f96667c9a515f7(l, lid0, t59, (t65.as_ptr() as *const u8), 0u32, t70, x9);
			let t72 = splat(4u32);
			let t73 = mul_r(t72, t71);
			let t74 = add_r(t63, t73);
			let t75: [uint32x4_t; 8] = lo(t74);
			let t76 = add64(t61, cat_w(t75, [Z; 8]));
			sta_u32(t76, t59, x9);
		}
	}
}

/// `merge_stats_items_n`.
#[inline(never)]
pub(super) unsafe fn i90a86e4b62283e86(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i9225d9aea2f3d601(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t17 = i5b6da504ba9f24fe(l, lid0, t14, x8, t16);
		let t18: [uint32x4_t; 8];
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(36));
				let t23 = iaa1c5ac16ab33bdf(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i6e6b453e20e54496(l, lid0, t14, (t17.as_ptr() as *const u8), 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `phase_digests`.
#[inline(never)]
pub(super) unsafe fn i90dda0016e4c3a65(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11] = [[Z; 8]; 3];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	x7 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (64u32))) { break; }
		let t1 = splat(64u32);
		let t2 = mul_r(x3, t1);
		let t3 = splat(x9);
		let t4 = add_r(t2, t3);
		let t5 = iota(x4);
		x10 = add_r(t4, t5);
		let t6 = clt_r(x10, x7);
		let t7 = iota(x4.wrapping_add(x9));
		let t8 = clt_r(t7, t1);
		x11 = and_r(t8, t6);
		x12 = t0;
		if any(&x11) {
			let t9 = iota(x1i);
			let t10 = ix_on(x11, t9);
			let t11 = ld_u64(x1b as *const u8, t10, 64);
			let t12 = ix_on(x11, t9);
			let t13 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t12, 64);
			let t14 = splat(4u32);
			let t15 = mul_r(t14, x10);
			let t16 = add_r(t13, t15);
			let t17: [uint32x4_t; 8] = lo(t16);
			let t18 = add64(t11, cat_w(t17, [Z; 8]));
			let t19 = lda_u32(t18, x11);
			let t20 = icff51f614dce44ca(l, lid0, x11, x0b, x0i, t19);
			x12 = bsl_w(x11, t20, x12);
			let t21 = ix_on(x11, t9);
			let t22 = ld_u64(x1b as *const u8, t21, 64);
			let t23 = ix_on(x11, t9);
			let t24 = ld_u32((x1b).wrapping_add((40u64) as usize) as *const u8, t23, 64);
			let t25 = mul_r(t14, x10);
			let t26 = add_r(t24, t25);
			let t27: [uint32x4_t; 8] = lo(t26);
			let t28 = add64(t22, cat_w(t27, [Z; 8]));
			let t29 = lda_u32(t28, x11);
			let t30 = splat(1u32);
			let t31 = ceq_r(t29, t30);
			let mut t32 = [Z; 16];
			let t33 = and_r(x11, t31);
			let t34 = bic_r(x11, t31);
			{
				t32 = bsl_w(t33, x12, t32);
			}
			{
				let t35 = sub64(splat64(0u64), x12);
				t32 = bsl_w(t34, t35, t32);
			}
			x12 = bsl_w(x11, t32, x12);
		}
		let t36 = ic2068e7040612fbd(l, lid0, x12, x4, x5, arg8_x6);
		let t37 = iota(0u32);
		x13_0 = ld_u64((t36.as_ptr() as *const u8) as *const u8, t37, 16);
		x13_8 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(8) as *const u8, t37, 16);
		if any(&x11) {
			let t38 = add64(x8, x13_0);
			let t39 = iota(x2i);
			let t40 = ix_on(x11, t39);
			let t41 = ld_u64(x2b as *const u8, t40, 40);
			let t42 = ix_on(x11, t39);
			let t43 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = mul_r(t44, x10);
			let t46 = add_r(t43, t45);
			let t47: [uint32x4_t; 8] = lo(t46);
			let t48 = add64(t41, cat_w(t47, [Z; 8]));
			sta_u64(t48, x11, t38);
		}
		x8 = add64(x8, x13_8);
		x9 = (x9).wrapping_add(x5);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t49 = iota(x4);
		let t50 = [Z; 8];
		let t51 = ceq_r(t49, t50);
		let t52 = and_r(live, t51);
		if any(&t52) {
			let t53 = iota(x2i);
			let t54 = ix_on(t52, t53);
			let t55 = ld_u64(x2b as *const u8, t54, 40);
			let t56 = ix_on(t52, t53);
			let t57 = ld_u32((x2b).wrapping_add((12u64) as usize) as *const u8, t56, 40);
			let t58 = splat(8u32);
			let t59 = mul_r(t58, x3);
			let t60 = add_r(t57, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(t55, cat_w(t61, [Z; 8]));
			sta_u64(t62, t52, x8);
		}
	}
}

/// `desc_row`.
#[inline(never)]
pub(super) unsafe fn i90e9652dd92ad881(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [[Z; 16]; 5];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words8(x1);
				let mut x1_j: u32 = t8[j];
				let t9 = words16(x3);
				let mut x3_j: *const u8 = (((t9[32 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				let t10 = words16(x4);
				let mut x4_j: u64 = ((t10[32 + j] as u64) << 32 | t10[j] as u64);
				let t11 = words16(x5);
				let mut x5_j: u64 = ((t11[32 + j] as u64) << 32 | t11[j] as u64);
				let t12 = words16(x6);
				let mut x6_j: u64 = ((t12[32 + j] as u64) << 32 | t12[j] as u64);
				loop {
					if !(((x4_j) < (x5_j))) { break; }
					x6_j = ((x4_j).wrapping_add(x5_j)).checked_div(2u64).unwrap_or(0);
					if (((x3_j.wrapping_add((x6_j).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = (x6_j).wrapping_add(1u64);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t13 = words16(x4);
				t13[j] = x4_j as u32;
				t13[32 + j] = (x4_j as u64 >> 32) as u32;
				x4 = regs16(t13);
				let mut t14 = words16(x5);
				t14[j] = x5_j as u32;
				t14[32 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs16(t14);
				let mut t15 = words16(x6);
				t15[j] = x6_j as u32;
				t15[32 + j] = (x6_j as u64 >> 32) as u32;
				x6 = regs16(t15);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t16 = lt64(x4, x5);
		t5 = and_r(t5, t16);
		if !(any(&t5)) { break; }
		let t17 = add64(x4, x5);
		let t18 = splat(2u32);
		let (mut t19xl, mut t19xh, mut t19yl, mut t19yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t19xl.as_mut_ptr().add(0), t17[0]); vst1q_u32(t19xh.as_mut_ptr().add(0), t17[8]); vst1q_u32(t19yl.as_mut_ptr().add(0), t18[0]); vst1q_u32(t19yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(4), t17[1]); vst1q_u32(t19xh.as_mut_ptr().add(4), t17[9]); vst1q_u32(t19yl.as_mut_ptr().add(4), t18[1]); vst1q_u32(t19yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(8), t17[2]); vst1q_u32(t19xh.as_mut_ptr().add(8), t17[10]); vst1q_u32(t19yl.as_mut_ptr().add(8), t18[2]); vst1q_u32(t19yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(12), t17[3]); vst1q_u32(t19xh.as_mut_ptr().add(12), t17[11]); vst1q_u32(t19yl.as_mut_ptr().add(12), t18[3]); vst1q_u32(t19yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(16), t17[4]); vst1q_u32(t19xh.as_mut_ptr().add(16), t17[12]); vst1q_u32(t19yl.as_mut_ptr().add(16), t18[4]); vst1q_u32(t19yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(20), t17[5]); vst1q_u32(t19xh.as_mut_ptr().add(20), t17[13]); vst1q_u32(t19yl.as_mut_ptr().add(20), t18[5]); vst1q_u32(t19yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(24), t17[6]); vst1q_u32(t19xh.as_mut_ptr().add(24), t17[14]); vst1q_u32(t19yl.as_mut_ptr().add(24), t18[6]); vst1q_u32(t19yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(28), t17[7]); vst1q_u32(t19xh.as_mut_ptr().add(28), t17[15]); vst1q_u32(t19yl.as_mut_ptr().add(28), t18[7]); vst1q_u32(t19yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t19xh[j] as u64) << 32 | t19xl[j] as u64) as u64).checked_div(((t19yh[j] as u64) << 32 | t19yl[j] as u64) as u64).unwrap_or(0) as u64; t19xl[j] = q as u32; t19xh[j] = (q >> 32) as u32; }
		let t20: [uint32x4_t; 8] = [vld1q_u32(t19xl.as_ptr().add(0)), vld1q_u32(t19xl.as_ptr().add(4)), vld1q_u32(t19xl.as_ptr().add(8)), vld1q_u32(t19xl.as_ptr().add(12)), vld1q_u32(t19xl.as_ptr().add(16)), vld1q_u32(t19xl.as_ptr().add(20)), vld1q_u32(t19xl.as_ptr().add(24)), vld1q_u32(t19xl.as_ptr().add(28))];
		let t21: [uint32x4_t; 8] = [vld1q_u32(t19xh.as_ptr().add(0)), vld1q_u32(t19xh.as_ptr().add(4)), vld1q_u32(t19xh.as_ptr().add(8)), vld1q_u32(t19xh.as_ptr().add(12)), vld1q_u32(t19xh.as_ptr().add(16)), vld1q_u32(t19xh.as_ptr().add(20)), vld1q_u32(t19xh.as_ptr().add(24)), vld1q_u32(t19xh.as_ptr().add(28))];
		x6 = cat_w(t20, t21);
		let t22 = mul64(x6, splat64(32u64));
		let t23 = add64(x3, t22);
		let t24 = lda_u32(t23, t5);
		let t25 = clt_r(t24, x1);
		let t26 = and_r(t5, t25);
		{
			let t27 = add64(x6, splat64(1u64));
			x4 = bsl_w(t26, t27, x4);
		}
		let t28 = bic_r(t5, t25);
		{
			x5 = bsl_w(t28, x6, x5);
		}
	}
	let t29 = lt64(x4, x2);
	let t30 = mul64(x4, splat64(32u64));
	let t31 = add64(x3, t30);
	let t32 = lda_u32(t31, live);
	let t33 = ceq_r(t32, x1);
	let t34 = and_r(t29, t33);
	let mut t35 = [Z; 16];
	let t36 = and_r(live, t34);
	let t37 = bic_r(live, t34);
	{
		let t38 = mul64(x4, splat64(32u64));
		let t39 = add64(x3, t38);
		t35 = bsl_w(t36, t39, t35);
	}
	{
		t35 = bsl_w(t37, t4, t35);
	}
	res = t35;
	return res;
}

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn i9217b549b893b8f7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x10 = [Z; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [[Z; 16]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 32u32);
	x4 = add64(x3, t0);
	x5 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 48u32);
	x6 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, x5);
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = mul64(splat64(8u64), x8);
		let t7 = add64(x6, t6);
		let t8 = add64(t5, t7);
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = and_r(t1, t9);
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t1, live);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = lo(x9);
			let t14 = splat(1u32);
			x10 = sub_r(t13, t14);
			let t15 = and_r(x9, splat64(18446744069414584320u64));
			let t16 = eq64(t15, x7);
			let t17: [uint32x4_t; 8] = lo(x10);
			let t18 = ge64(cat_w(t17, [Z; 8]), x3);
			let t19 = and_r(t16, t18);
			let t20: [uint32x4_t; 8] = lo(x10);
			let t21 = lt64(cat_w(t20, [Z; 8]), x4);
			let t22 = and_r(t19, t21);
			let t23 = and_r(t12, t22);
			let mut t24: [uint32x4_t; 8] = t22;
			if any(&t23) {
				let t25: [uint32x4_t; 8] = lo(x10);
				let t26 = sub64(cat_w(t25, [Z; 8]), x3);
				let t27 = i68e4a083831a1a80(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = and_r(t12, t24);
			{
				res = bsl_r(t28, x10, res);
				live = bic_r(live, t28);
			}
		}
		let t29 = and_r(t1, live);
		let t30 = add64(x8, splat64(1u64));
		x8 = and_r(t30, x5);
		t1 = and_r(t1, live);
	}
	res
}

/// `src_arity`.
#[inline(never)]
pub(super) unsafe fn i9225d9aea2f3d601(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(0u64));
	res = lda_u32(t3, live);
	return res;
}

/// `k0_term`.
#[inline(never)]
pub(super) unsafe fn i92f9918e1d5b3e41(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i0517f1dee7f62eee(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		loop {
			let t3 = words8(t2);
			for j in 0..32 { if t3[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t4 = iota(0u32);
			let t5 = words8(t4);
			stj_u64(t2, (*x0)[21], |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 24));
			let t6 = cat_w(lo(x2), [Z; 8]);
			let t7 = words8(t4);
			stj_u64(t2, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 24));
			let t8 = ifdf99fc770e05264(l, lid0, t2, &mut (*x0), x2);
			let t9 = words8(t4);
			stj_u64(t2, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t9[j] as usize * 24));
			let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(24)));
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(24)));
			let t12 = cat_w(lo(t10), lo(t11));
			let t13 = add64(splat64((((x6.as_mut_ptr() as *const u8)) as usize as u64)), t12);
			let t14 = cat_w(lo(t13), hi(t13));
			ib4accc27c4548351(l, lid0, t2, x1b, x1i, 3u32, t14);
			if !(((0i32) != 0)) { break; }
		}
	}
	let t15 = bic_r(live, t1);
	if any(&t15) {
		let t16 = splat(46u32);
		let t17 = ceq_r(x4, t16);
		let t18 = and_r(t15, t17);
		if any(&t18) {
			let t19 = i88a389af1c06711e(l, lid0, t18, &mut (*x0), x2);
			let t20 = [Z; 8];
			let t21 = ceq_r(t19, t20);
			let t22 = and_r(t18, t21);
			if any(&t22) {
				let mut t23 = t22;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t23, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t23, t20, res);
					live = bic_r(live, t23);
					t23 = and_r(t23, live);
					if any(&t23) {
						let t24 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t23 = and_r(t23, t24);
					}
					if !(any(&t23)) { break; }
				}
			}
			let t25 = and_r(t18, live);
			if any(&t25) {
				loop {
					let t26 = words8(t25);
					for j in 0..32 { if t26[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t27 = iota(0u32);
					let t28 = words8(t27);
					stj_u64(t25, (*x0)[21], |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t28[j] as usize * 24));
					let t29 = cat_w(lo(x2), [Z; 8]);
					let t30 = words8(t27);
					stj_u64(t25, t29, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t30[j] as usize * 24));
					let t31 = i88a389af1c06711e(l, lid0, t25, &mut (*x0), x2);
					let t32 = cat_w(lo(t31), [Z; 8]);
					let t33 = words8(t27);
					stj_u64(t25, t32, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t33[j] as usize * 24));
					let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t27[r], vdupq_n_u32(24)));
					let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t27[r], vdupq_n_u32(24)));
					let t36 = cat_w(lo(t34), lo(t35));
					let t37 = add64(splat64((((x7.as_mut_ptr() as *const u8)) as usize as u64)), t36);
					let t38 = cat_w(lo(t37), hi(t37));
					ib4accc27c4548351(l, lid0, t25, x1b, x1i, 4u32, t38);
					if !(((0i32) != 0)) { break; }
				}
			}
		}
		let t39 = bic_r(t15, t17);
		if any(&t39) {
			let t40 = splat(44u32);
			let t41 = ceq_r(x4, t40);
			let t42 = and_r(t39, t41);
			if any(&t42) {
				let t43 = ib660548da04d8878(l, lid0, t42, &mut (*x0), x2, &mut x5);
				let t44 = mvn_r(t43);
				let t45 = and_r(t42, t44);
				if any(&t45) {
					let mut t46 = t45;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t46, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t47 = splat(1u32);
						res = bsl_r(t46, t47, res);
						live = bic_r(live, t46);
						t46 = and_r(t46, live);
						if any(&t46) {
							let t48 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t46 = and_r(t46, t48);
						}
						if !(any(&t46)) { break; }
					}
				}
				let t49 = and_r(t42, live);
				if any(&t49) {
					loop {
						let t50 = words8(t49);
						for j in 0..32 { if t50[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t51 = iota(0u32);
						let t52 = words8(t51);
						stj_u64(t49, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 24));
						let t53 = cat_w(lo(x2), [Z; 8]);
						let t54 = words8(t51);
						stj_u64(t49, t53, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t54[j] as usize * 24));
						let t55 = words8(t51);
						stj_u64(t49, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t55[j] as usize * 24));
						let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t51[r], vdupq_n_u32(24)));
						let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t51[r], vdupq_n_u32(24)));
						let t58 = cat_w(lo(t56), lo(t57));
						let t59 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t58);
						let t60 = cat_w(lo(t59), hi(t59));
						ib4accc27c4548351(l, lid0, t49, x1b, x1i, 5u32, t60);
						if !(((0i32) != 0)) { break; }
					}
				}
			}
			let t61 = bic_r(t39, t41);
			if any(&t61) {
				let t62 = splat(43u32);
				let t63 = ceq_r(x4, t62);
				let t64 = and_r(t61, t63);
				if any(&t64) {
					loop {
						let t65 = words8(t64);
						for j in 0..32 { if t65[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t66 = iota(0u32);
						let t67 = words8(t66);
						stj_u64(t64, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t67[j] as usize * 16));
						let t68 = cat_w(lo(x2), [Z; 8]);
						let t69 = words8(t66);
						stj_u64(t64, t68, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t69[j] as usize * 16));
						let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t66[r]));
						let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t66[r]));
						let t72 = cat_w(t70, t71);
						let t73 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t72);
						let t74 = cat_w(lo(t73), hi(t73));
						ib4accc27c4548351(l, lid0, t64, x1b, x1i, 6u32, t74);
						if !(((0i32) != 0)) { break; }
					}
				}
				let t75 = bic_r(t61, t63);
				if any(&t75) {
					let mut t76 = t75;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t76, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t77 = splat(2u32);
						res = bsl_r(t76, t77, res);
						live = bic_r(live, t76);
						t76 = and_r(t76, live);
						if any(&t76) {
							let t78 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t76 = and_r(t76, t78);
						}
						if !(any(&t76)) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t79 = splat(4294967295u32);
		res = bsl_r(live, t79, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn i930dc5d5fcad72db(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = lda_u32(x1, live);
	let t0 = add64(x0, splat64(12u64));
	let t1 = lda_u32(t0, live);
	let t2 = clt_r(x2, t1);
	let t3 = addrs_w(x0, live);
	let t4 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
	let t5: [uint32x4_t; 8] = lo(x2);
	let t6 = add64(t4, cat_w(t5, [Z; 8]));
	let t7 = lda_u8(t6, live);
	let t8 = splat(((123i32) as u32));
	let t9 = ceq_r(t7, t8);
	let t10 = and_r(t2, t9);
	let t11 = and_r(live, t10);
	if any(&t11) {
		let t12 = splat(1u32);
		let t13 = add_r(x2, t12);
		x3 = bsl_r(t11, t13, x3);
		x4 = bsl_r(t11, x3, x4);
		let mut t14 = t11;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = words16(x0);
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = ((x4_j) < (((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8).wrapping_add(12u64 as usize) as *const u32).read_unaligned()));
						if t19 {
							t19 = (((((((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t19) { break; }
						let t20 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t22 = add64(x0, splat64(12u64));
			let t23: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((12u64) as u64 as usize));
			let t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
			let t25 = clt_r(x4, t24);
			let t26 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t14);
			let t30 = splat(((125i32) as u32));
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t25, t31);
			t14 = and_r(t14, t32);
			if !(any(&t14)) { break; }
			let t33 = and_r(t14, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = add64(x0, splat64(12u64));
		let t36: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((12u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = clt_r(x4, t37);
		let mut t39 = [Z; 8];
		let t40 = and_r(t11, t38);
		let t41 = bic_r(t11, t38);
		{
			let t42 = add_r(x4, t12);
			t39 = bsl_r(t40, t42, t39);
		}
		{
			t39 = bsl_r(t41, x4, t39);
		}
		x5 = bsl_r(t11, t39, x5);
	}
	let t43 = bic_r(live, t10);
	if any(&t43) {
		x3 = bsl_r(t43, x2, x3);
		let t44 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		let t45 = add64(x0, splat64(12u64));
		let t46: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((12u64) as u64 as usize));
		let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
		let t48 = i41956e23d237f1ef(l, lid0, t43, t44, x2, t47, 4u32);
		x5 = bsl_r(t43, t48, x5);
		x4 = bsl_r(t43, t48, x4);
		let t49 = splat(4294967295u32);
		let t50 = ceq_r(x4, t49);
		let t51 = and_r(t43, t50);
		{
			res = bsl_r(t51, t49, res);
			live = bic_r(live, t51);
		}
	}
	if any(&live) {
		let t52 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		x6 = i1f7d6104ba746771(l, lid0, live, t52, x3, x4);
		sta_u32(x1, live, x5);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = add64(x0, splat64(12u64));
			let t64: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((12u64) as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = clt_r(t62, t65);
			let t67 = and_r(t60, t66);
			let t68 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(((92i32) as u32));
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t67, t73);
			let t75 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t76 = add_r(x5, t61);
			let t77: [uint32x4_t; 8] = lo(t76);
			let t78 = add64(t75, cat_w(t77, [Z; 8]));
			let t79 = lda_u8(t78, live);
			let t80 = splat(((117i32) as u32));
			let t81 = ceq_r(t79, t80);
			let t82 = and_r(t74, t81);
			let t83 = and_r(live, t82);
			if any(&t83) {
				let t84 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
				let t85 = splat(2u32);
				let t86 = add_r(x5, t85);
				let t87 = add64(x0, splat64(12u64));
				let t88: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((12u64) as u64 as usize));
				let t89 = ldj_u32(|j| (t88[j] as *const u8) as *const u8);
				x7 = i41956e23d237f1ef(l, lid0, t83, t84, t86, t89, 4u32);
				let t90 = ceq_r(x7, t53);
				let mut t91 = [Z; 8];
				let t92 = and_r(t83, t90);
				let t93 = bic_r(t83, t90);
				{
					t91 = bsl_r(t92, t53, t91);
				}
				if any(&t93) {
					let t94 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
					let t95 = add_r(x5, t85);
					let t96: [uint32x4_t; 8];
					let t97 = bits(&t93);
					if t97.count_ones() <= 2 {
						let t98 = words16(t94);
						let t99 = words8(t95);
						let t100 = words8(x7);
						let mut t101 = [0u32; 32];
						let mut t102 = t97;
						while t102 != 0 {
							let j = t102.trailing_zeros() as usize;
							t102 &= t102 - 1;
							let t103 = splat64((((((t98[32 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8)) as usize as u64));
							let t104 = splat(t99[j]);
							let t105 = splat(t100[j]);
							let t106 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t103, t104, t105);
							t101[j] = vgetq_lane_u32::<0>(t106[0]);
						}
						t96 = regs8(t101);
					} else {
						t96 = i1f7d6104ba746771(l, lid0, t93, t94, t95, x7);
					}
					t91 = bsl_r(t93, t96, t91);
				}
				x8 = t91;
				let t107 = cge_r(x8, t58);
				let t108 = splat(57344u32);
				let t109 = clt_r(x8, t108);
				let t110 = and_r(t107, t109);
				let t111 = and_r(t83, t110);
				if any(&t111) {
					sta_u32(x1, t111, x7);
					let t112 = sub_r(x6, t56);
					let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t112[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t114 = splat(65536u32);
					let t115 = add_r(t114, t113);
					let t116 = sub_r(x8, t58);
					let t117 = add_r(t115, t116);
					res = bsl_r(t111, t117, res);
					live = bic_r(live, t111);
				}
			}
			if any(&live) {
				let t118 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t119 = [Z; 8];
				let t120 = and_r(live, t118);
				let t121 = bic_r(live, t118);
				{
					t119 = bsl_r(t120, x6, t119);
				}
				{
					t119 = bsl_r(t121, t53, t119);
				}
				res = bsl_r(live, t119, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `rr_kind`.
#[inline(always)]
pub(super) unsafe fn i93348e91ec15e7a7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4e95620788e18839(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = and_r(t0, t1);
	return res;
}

/// `probe_of`.
#[inline(never)]
pub(super) unsafe fn i934bee8f0ae348a1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 16]) -> [[u8; 112]; 32] {
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: u32 = 0;
	let mut x4_20: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut x4_64: u32 = 0;
	let mut x4_68: u32 = 0;
	let mut x4_80: u32 = 0;
	let mut x4_84: u32 = 0;
	let mut x4_88: u32 = 0;
	let mut x4_92: u32 = 0;
	let mut x4_96: u32 = 0;
	let mut x4_100: u32 = 0;
	let mut x4_104: u32 = 0;
	let mut x4_108: u32 = 0;
	let mut x4_72 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 112]; 32] = [[0u8; 112]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	x4_80 = x1;
	x4_84 = 4294967295u32;
	x4_88 = x1;
	x4_92 = x2;
	x4_72 = x3;
	x4_96 = 2u32;
	x4_100 = 4294967295u32;
	x4_104 = 0u32;
	x4_108 = 0u32;
	let mut t0 = [[0u8; 112]; 32];
	let t1 = words16(x4_72);
	for j in 0..32 { (t0[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t0[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8); (t0[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12); (t0[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x4_16); (t0[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); (t0[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t0[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t0[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t0[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t0[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t0[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44); (t0[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48); (t0[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52); (t0[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56); (t0[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60); (t0[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(x4_64); (t0[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(x4_68); (t0[j].as_mut_ptr().add(72) as *mut i64).write_unaligned((((t1[32 + j] as u64) << 32 | t1[j] as u64) as i64)); (t0[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(x4_80); (t0[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(x4_84); (t0[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(x4_88); (t0[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(x4_92); (t0[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(x4_96); (t0[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(x4_100); (t0[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(x4_104); (t0[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(x4_108); }
	for j in 0..32 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `clif_rows_width`.
#[inline(never)]
pub(super) unsafe fn i9357a3303732992f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x6 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat(x4);
	x5 = ie3ebcf7546d715cd(l, lid0, live, x0, x3, t0);
	let t1 = add64(x0, x5);
	x6 = lda_u32(t1, live);
	res = x6;
	return res;
}

/// `rr_string`.
#[inline(never)]
pub(super) unsafe fn i935eaaf066f0bf12(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [[Z; 8]; 4];
	let [mut x3_0, mut x4_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ibf2760d840ca6527(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i93348e91ec15e7a7(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = sub_r(x3_12, x3_8);
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = orr_r(t8, t11);
	let t13: [uint32x4_t; 8] = lo(x3_8);
	let t14 = add64(x3_0, cat_w(t13, [Z; 8]));
	let t15 = lda_u8(t14, live);
	let t16 = splat(((34i32) as u32));
	let t17 = cne_r(t15, t16);
	let t18 = orr_r(t12, t17);
	let t19 = splat(1u32);
	let t20 = sub_r(x3_12, t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = add64(x3_0, cat_w(t21, [Z; 8]));
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = orr_r(t18, t24);
	let t26 = and_r(live, t25);
	{
		let t27 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = bic_r(live, t26);
	}
	if any(&live) {
		x4_0 = splat64((((0usize as *const u8)) as usize as u64));
		let t28 = addrs_w(x4_0, live);
		let t29 = [Z; 8];
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = add_r(x3_8, t19);
		x4_12 = sub_r(x3_12, t19);
		x4_16 = ((1i32) != 0);
		let t31 = iota(x2i);
		let t32 = words8(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words8(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words8(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words8(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(((x4_17) as u32));
		let t38 = words8(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(((x4_18) as u32));
		let t40 = words8(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words8(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 32];
		let t44 = words16(x4_0);
		let t45 = words8(x4_8);
		let t46 = words8(x4_12);
		for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t44[32 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8)); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = ic807467c954a1f6e(l, lid0, live, (t43.as_ptr() as *const u8), 0u32);
		res = bsl_r(live, t47, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_open_open_items_inner`.
#[inline(never)]
pub(super) unsafe fn i93c8f16cae04fd76(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i14fa43374e97afce(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_view`.
#[inline(always)]
pub(super) unsafe fn i93ea146c657b2597(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x1, splat64(((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	res = lda_u32(t0, live);
	return res;
}

/// `cache_order`.
#[inline(never)]
pub(super) unsafe fn i941f9256f4985a15(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((80u64) as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(splat64((((x2b).wrapping_add((64u64) as usize)) as usize as u64)), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	res = i3e558069f4f5f7f3(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `src_rank`.
#[inline(never)]
pub(super) unsafe fn i945f0336e06a8f9e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!(63u32));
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
		// Lanes part: each its own rounds.
		let t9 = clt_r(x6, x4);
		t8 = and_r(t8, t9);
		if !(any(&t8)) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = i512e681fe0a7b4fa(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `sk_label_grow`.
#[inline(never)]
pub(super) unsafe fn i9483e46a87f9a6ed(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x1, mut x9] = [[Z; 8]; 2];
	let [mut x4, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = add64(x0, splat64(56u64));
	let t3 = lda_u64(t2, live);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = splat(1u32);
	let t6 = add_r(t4, t5);
	let t7 = splat(2u32);
	let t8 = mul_r(t7, t6);
	let t9 = cle_r(t8, x1);
	let t10 = splat(2048u32);
	let t11 = cge_r(x1, t10);
	let t12 = orr_r(t9, t11);
	let t13 = and_r(t12, live);
	if any(&t13) {
		return;
	}
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t14 = splat(x2);
		let t15 = clt_r(t14, x1);
		let t16 = and_r(t15, live);
		if !(any(&t16)) { break; }
		x3 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x3) < (2u32))) { break; }
			let t17 = add64(x0, splat64(18768u64));
			let t18 = add64(t17, splat64((((x2) as u64)).wrapping_mul(16u64)));
			let t19 = add64(t18, splat64((((x3) as u64)).wrapping_mul(8u64)));
			x4 = lda_u64(t19, live);
			let t20: [uint32x4_t; 8] = lo(x4);
			let t21 = add64(x0, splat64(51536u64));
			let t22 = add64(t21, splat64((((((4u32).wrapping_mul(x2)).wrapping_add((2u32).wrapping_mul(x3))) as u64)).wrapping_mul(4u64)));
			sta_u32(t22, live, t20);
			let t23 = shr64(x4, ((32u64) as u32));
			let t24: [uint32x4_t; 8] = lo(t23);
			let t25 = add64(x0, splat64(51536u64));
			let t26 = add64(t25, splat64(((((((4u32).wrapping_mul(x2)).wrapping_add((2u32).wrapping_mul(x3))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
			sta_u32(t26, live, t24);
			let t27 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t28 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	let t29 = mul_r(t7, x1);
	let t30 = add64(x0, splat64(48u64));
	let t31 = cat_w(lo(t29), [Z; 8]);
	sta_u64(t30, live, t31);
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t32 = mul_r(t7, x1);
		let t33 = splat(x5);
		let t34 = clt_r(t33, t32);
		let t35 = and_r(t34, live);
		if !(any(&t35)) { break; }
		let t36 = add64(x0, splat64(18768u64));
		let t37 = add64(t36, splat64((((x5) as u64)).wrapping_mul(16u64)));
		let t38 = add64(t37, splat64((0u64).wrapping_mul(8u64)));
		let t39 = splat64(((-1i64) as u64));
		sta_u64(t38, live, t39);
		let t40 = add64(x0, splat64(18768u64));
		let t41 = add64(t40, splat64((((x5) as u64)).wrapping_mul(16u64)));
		let t42 = add64(t41, splat64((1u64).wrapping_mul(8u64)));
		let t43 = splat64(((0i64) as u64));
		sta_u64(t42, live, t43);
		let t44 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	let t45 = add64(x0, splat64(56u64));
	let t46 = splat64(0u64);
	sta_u64(t45, live, t46);
	x6 = 0u32;
	let mut t47 = live;
	loop {
		// Lanes part: each its own rounds.
		let t48 = splat(x6);
		let t49 = clt_r(t48, x1);
		t47 = and_r(t47, t49);
		if !(any(&t47)) { break; }
		let mut t50 = [Z; 8];
		let t51 = add64(x0, splat64(51536u64));
		let t52 = add64(t51, splat64(((((4u32).wrapping_mul(x6)) as u64)).wrapping_mul(4u64)));
		let t53 = lda_u32(t52, t47);
		let t54 = add64(x0, splat64(51536u64));
		let t55 = add64(t54, splat64((((((4u32).wrapping_mul(x6)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		let t56 = lda_u32(t55, t47);
		let t57: [uint32x4_t; 8] = lo(t56);
		let t58 = shl64(cat_w(t57, [Z; 8]), ((32u64) as u32));
		let t59: [uint32x4_t; 8] = lo(t53);
		x7 = orr_r(cat_w(t59, [Z; 8]), t58);
		let t60 = add64(x0, splat64(51536u64));
		let t61 = add64(t60, splat64((((((4u32).wrapping_mul(x6)).wrapping_add(2u32)) as u64)).wrapping_mul(4u64)));
		let t62 = lda_u32(t61, t47);
		let t63 = add64(x0, splat64(51536u64));
		let t64 = add64(t63, splat64((((((4u32).wrapping_mul(x6)).wrapping_add(3u32)) as u64)).wrapping_mul(4u64)));
		let t65 = lda_u32(t64, t47);
		let t66: [uint32x4_t; 8] = lo(t65);
		let t67 = shl64(cat_w(t66, [Z; 8]), ((32u64) as u32));
		let t68: [uint32x4_t; 8] = lo(t62);
		x8 = orr_r(cat_w(t68, [Z; 8]), t67);
		let t69 = eq64(x7, splat64(((-1i64) as u64)));
		let t70 = and_r(t69, t47);
		if any(&t70) {
			t50 = orr_r(t50, t47);
		}
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t50[r]));
		if any(&t71) {
			x9 = i968bbc1ecc30423a(l, lid0, t47, x0, x7);
			let t72 = add64(x0, splat64(18768u64));
			let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r]));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r]));
			let t75 = cat_w(t73, t74);
			let t76 = add64(t72, t75);
			let t77 = add64(t76, splat64((0u64).wrapping_mul(8u64)));
			sta_u64(t77, t47, x7);
			let t78 = add64(x0, splat64(18768u64));
			let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r]));
			let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r]));
			let t81 = cat_w(t79, t80);
			let t82 = add64(t78, t81);
			let t83 = add64(t82, splat64((1u64).wrapping_mul(8u64)));
			sta_u64(t83, t47, x8);
			let t84 = add64(x0, splat64(56u64));
			let t85 = lda_u64(t84, t47);
			let t86 = t85;
			let t87 = add64(t85, splat64(1u64));
			sta_u64(t84, t47, t87);
		}
		let t88 = and_r(t47, live);
		let t89 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
}

/// `cache_slots`.
#[inline(never)]
pub(super) unsafe fn i957dd3e86c77cd55(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(360u64));
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = [Z; 8];
	let t3 = ceq_r(x1, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_r(t5, t2, t4);
	}
	{
		let t7 = splat(24u32);
		let t8 = add_r(x1, t7);
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10 = add64(x0, cat_w(t9, [Z; 8]));
		let t11 = lda_u32(t10, t6);
		t4 = bsl_r(t6, t11, t4);
	}
	res = t4;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline(always)]
pub(super) unsafe fn i95a17e88e8279b5e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = i7a473c1352933413(l, lid0, live, x0, x1);
	return res;
}

/// `clif_f16_size`.
#[inline(never)]
pub(super) unsafe fn i96013961d338e66c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i2bdece6ee0a799c1(l, lid0, live, x0, x1, x2);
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
		let t6 = shr64(x3, ((1u64) as u32));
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
				let t14 = iea075fc73dd7856a(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs8(t11);
		} else {
			t8 = iea075fc73dd7856a(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `k0_relation`.
#[inline(never)]
pub(super) unsafe fn i9605653f572ce159(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = bic_r(live, t3);
			t3 = and_r(t3, live);
			if any(&t3) {
				let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t3 = and_r(t3, t5);
			}
			if !(any(&t3)) { break; }
		}
	}
	if any(&live) {
		let t6 = ifdf99fc770e05264(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_passes_inner`.
#[inline(never)]
pub(super) unsafe fn i962f03daa1d823fa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [[Z; 8]; 4];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((1i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x11_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64(((arg0) as usize as u64));
		let t23 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t25, 40);
		i8e465b846854d116(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
}

/// `merge_count_items_inner`.
#[inline(never)]
pub(super) unsafe fn i96341696ab90861e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i1a8c1dec7d507172(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_label_slot`.
#[inline(never)]
pub(super) unsafe fn i968bbc1ecc30423a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = lda_u64(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = splat(1u32);
	x2 = sub_r(t2, t3);
	let t4 = i819cc91ca6ba0719(l, lid0, live, x1);
	let t5: [uint32x4_t; 8] = lo(t4);
	x3 = and_r(t5, x2);
	loop {
		// Rounds of one condition: every lane goes on.
		let t6 = add64(x0, splat64(18768u64));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t9 = cat_w(t7, t8);
		let t10 = add64(t6, t9);
		let t11 = add64(t10, splat64((0u64).wrapping_mul(8u64)));
		let t12 = lda_u64(t11, live);
		let t13 = ne64(t12, splat64(((-1i64) as u64)));
		let t14 = add64(x0, splat64(18768u64));
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t17 = cat_w(t15, t16);
		let t18 = add64(t14, t17);
		let t19 = add64(t18, splat64((0u64).wrapping_mul(8u64)));
		let t20 = lda_u64(t19, live);
		let t21 = ne64(t20, x1);
		let t22 = and_r(t13, t21);
		let t23 = and_r(t22, live);
		if !(any(&t23)) { break; }
		let t24 = add_r(x3, t3);
		x3 = and_r(t24, x2);
	}
	res = x3;
	return res;
}

/// `change_rows_change_items_inner`.
#[inline(never)]
pub(super) unsafe fn i96dd2e81a6d67c6f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i2c3a5325d44b9233(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_open_items_inner`.
#[inline(never)]
pub(super) unsafe fn i97031d113bf6669f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = icd7c39f3f068c6bf(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `claim`.
#[inline(never)]
pub(super) unsafe fn i97468fdabc6304b3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add(((((60u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = add_r(x5, x3);
		let t3 = splat(1u32);
		let t4 = sub_r(t2, t3);
		let t5 = sub_r(x3, t3);
		let t6 = mvn_r(t5);
		x6 = and_r(t4, t6);
		let t7: [uint32x4_t; 8] = lo(x6);
		let t8: [uint32x4_t; 8] = lo(x2);
		let t9 = add64(cat_w(t7, [Z; 8]), cat_w(t8, [Z; 8]));
		let t10 = i877373b799177294(l, lid0, t0, arg5, x1, t9);
		let t11 = mvn_r(t10);
		let t12 = and_r(t0, t11);
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = bic_r(live, t12);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			let t15 = add_r(x6, x2);
			let t16 = splat64(((x4) as usize as u64));
			x7 = if57ad32f328e3f88(l, lid0, t14, t16, x5, t15);
			let t17 = ceq_r(x7, x5);
			let t18 = and_r(t14, t17);
			{
				res = bsl_r(t18, x6, res);
				live = bic_r(live, t18);
			}
			let t19 = and_r(t14, live);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `cand_id`.
#[inline(never)]
pub(super) unsafe fn i978453dceee00dc1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1b: *const u8, x1i: u32, mut x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [[Z; 8]; 5];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8((x1b).wrapping_add((20u64) as usize) as *const u8, t1, 24);
	let t3 = tst_r(t2, t2);
	let t4 = and_r(t3, live);
	if any(&t4) {
		res = x2;
		return res;
	}
	let t5 = ix_on(live, t0);
	let t6 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t5, 24);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t7, 24);
	let t9 = sub_r(t6, t8);
	let t10 = clt_r(x2, t9);
	let t11 = and_r(live, t10);
	if any(&t11) {
		let t12 = ix_on(t11, t0);
		let t13 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t12, 24);
		let t14 = add_r(t13, x2);
		res = bsl_r(t11, t14, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t15, 24);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t17, 24);
		let t19 = sub_r(t16, t18);
		x2 = sub_r(x2, t19);
		let t20 = ix_on(live, t0);
		x3 = ld_u32((x1b).wrapping_add((4u64) as usize) as *const u8, t20, 24);
		let mut t21 = live;
		loop {
			// Lanes part: each its own rounds.
			let t22 = ix_on(t21, t0);
			let t23 = ld_u32(x1b as *const u8, t22, 24);
			let t24 = cne_r(x3, t23);
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x3, t25);
			let t27 = and_r(t24, t26);
			t21 = and_r(t21, t27);
			if !(any(&t21)) { break; }
			let t28 = splat64(((arg0) as usize as u64));
			let t29 = if8422deec4cd9356(l, lid0, t21, t28, x3);
			let t30 = iota(0u32);
			let t31 = ix_on(t21, t30);
			x4_16 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(16) as *const u8, t31, 64);
			let t32 = addrs_w(x4_16, t21);
			let t33 = ix_on(t21, t30);
			x4_40 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(40) as *const u8, t33, 64);
			x5 = i37fe9192d745a96a(l, lid0, t21, x4_16);
			let t34 = ic9090804ad4f297b(l, lid0, t21, x4_16);
			x6 = sub_r(t34, x5);
			let t35 = clt_r(x2, x6);
			let t36 = and_r(t21, t35);
			if any(&t36) {
				let t37 = add_r(x5, x2);
				let t38 = splat(1u32);
				let t39 = i29bf871469ed5a6c(l, lid0, t36, x4_16, t37, t38);
				x7 = lo(t39);
				let t40 = ix_on(t36, t0);
				let t41 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t40, 24);
				let t42 = clt_r(x7, t41);
				let mut t43 = [Z; 8];
				let t44 = and_r(t36, t42);
				let t45 = bic_r(t36, t42);
				{
					t43 = bsl_r(t44, x7, t43);
				}
				{
					t43 = bsl_r(t45, t25, t43);
				}
				res = bsl_r(t36, t43, res);
				live = bic_r(live, t36);
			}
			let t46 = and_r(t21, live);
			if any(&t46) {
				x2 = sub_r(x2, x6);
				x3 = x4_40;
			}
			let t47 = and_r(t21, live);
			t21 = and_r(t21, live);
		}
		if any(&live) {
			let t48 = splat(4294967295u32);
			res = bsl_r(live, t48, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `k0_nodes`.
#[inline(never)]
pub(super) unsafe fn i98000ec6418ffc60(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = i335cdf2d5e145d93(l, lid0, live, t11, t10);
	let t13 = add64(t12, splat64(328u64));
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `sk_ranks_begin`.
#[inline(never)]
pub(super) unsafe fn i98021750544c2fd9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (8192u32))) { break; }
		let t0 = add64(x0, splat64(51536u64));
		let t1 = add64(t0, splat64((((x1) as u64)).wrapping_mul(4u64)));
		let t2 = [Z; 8];
		sta_u32(t1, live, t2);
		let t3 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
}

/// `consolidate_passes_more`.
#[inline(never)]
pub(super) unsafe fn i983e54ea43d92f2a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = i1841cd4003c69111(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `clif_rows_at`.
#[inline(never)]
pub(super) unsafe fn i99236b729e9b6154(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [[Z; 8]; 2];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = [Z; 8];
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t0 = add64(x4, splat64(8u64));
	let t1 = add64(x0, t0);
	x7 = lda_u32(t1, live);
	let t2 = splat(x6);
	x8 = ie3ebcf7546d715cd(l, lid0, live, x0, x4, t2);
	x9 = i8f7e2b042a67635c(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `ord_passes`.
#[inline(never)]
pub(super) unsafe fn i9955f07181bb42fb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x1 = [Z; 8];
	x2 = 64u64;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x0);
				let mut x0_j: u32 = t3[j];
				let t4 = words8(x1);
				let mut x1_j: u32 = t4[j];
				let mut x2_j: u64 = x2;
				loop {
					if !(((x2_j) < (((x0_j) as u64)))) { break; }
					let t5 = x1_j;
					x1_j = (x1_j).wrapping_add(1u32);
					x2_j = (x2_j).wrapping_mul(16u64);
				}
				let mut t6 = words8(x1);
				t6[j] = x1_j as u32;
				x1 = regs8(t6);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t7: [uint32x4_t; 8] = lo(x0);
		let t8 = lt64(splat64(x2), cat_w(t7, [Z; 8]));
		t0 = and_r(t0, t8);
		if !(any(&t0)) { break; }
		let t9 = x1;
		x1 = sub_r(x1, t0);
		let t10 = and_r(t0, live);
		x2 = (x2).wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i9a61e454f3864757(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ic77ca99ea6de7a9e(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 4160);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 4160);
		let t10 = splat(5u32);
		let t11 = i29bf871469ed5a6c(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 4160);
		let t15 = splat(3u32);
		let t16 = i29bf871469ed5a6c(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			// Lanes part: each its own rounds.
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !(any(&t17)) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 4160);
			i54d201653c56da02(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 4160);
			let t24 = splat(1u32);
			let t25 = i29bf871469ed5a6c(l, lid0, t17, t23, x8, t24);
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
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 4160);
			let t37 = splat(1u32);
			let t38 = i29bf871469ed5a6c(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `order_rank_items_inner`.
#[inline(never)]
pub(super) unsafe fn i9a64de78e23daaa9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ic3c23283288f4f6d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `rows_init`.
#[inline(never)]
pub(super) unsafe fn i9a96693cefb47d7c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = add64(x3, splat64((((x6) as u64)).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, live);
		let t5 = splat(255u32);
		let t6 = and_r(t4, t5);
		let t7 = splat((x6).wrapping_mul(776u32));
		let t8 = add_r(x2, t7);
		let t9 = [Z; 8];
		let t10 = add_r(t8, t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = add64(x0, cat_w(t11, [Z; 8]));
		sta_u32(t12, live, t6);
		let t13 = add64(x3, splat64((((x6) as u64)).wrapping_mul(4u64)));
		let t14 = lda_u32(t13, live);
		let t15 = splat(65540u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = [Z; 8];
		let t18 = and_r(live, t16);
		let t19 = bic_r(live, t16);
		{
			let t20 = splat(((-2147483648i32) as u32));
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = splat(((0i32) as u32));
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = splat((x6).wrapping_mul(776u32));
		let t23 = add_r(x2, t22);
		let t24 = splat(4u32);
		let t25 = add_r(t23, t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27 = add64(x0, cat_w(t26, [Z; 8]));
		sta_u32(t27, live, t17);
		let t28 = x6;
		x6 = (x6).wrapping_add(1u32);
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
	i4dd4f7cf869276c5(l, lid0, live, x0, t39, x2, x4, 8u32);
}

/// `cache_commit_commit_items_inner`.
#[inline(never)]
pub(super) unsafe fn i9ba78d8941264a87(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i08c36dd80146bed0(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_args`.
#[inline(never)]
pub(super) unsafe fn i9bea13e838ca8449(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 48]; 32];
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x6 = splat64(((0i64) as u64));
	x7 = idf6e021c1225d93c(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x7, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let mut t3 = [Z; 8];
		let t4 = i6089c86cbfa644a9(l, lid0, t0, &mut (*x0), x7);
		let t5 = mvn_r(t4);
		let t6 = and_r(t0, t5);
		if any(&t6) {
			t3 = orr_r(t3, t6);
		}
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r]));
		if any(&t7) {
			loop {
				let t8 = words8(t7);
				for j in 0..32 { if t8[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t9 = iota(0u32);
				let t10 = words8(t9);
				stj_u64(t7, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
				let t11 = cat_w(lo(x2), [Z; 8]);
				let t12 = words8(t9);
				stj_u64(t7, t11, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
				let t13 = words8(t9);
				stj_u64(t7, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
				let t14 = splat64(((((-1i32) as i64)) as u64));
				let t15 = words8(t9);
				stj_u64(t7, t14, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
				let t16 = add64(x6, splat64(((1i64) as u64)));
				let t17 = x6;
				x6 = bsl_w(t7, t16, x6);
				let t18 = words8(t9);
				stj_u64(t7, t17, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 48));
				let t19 = cat_w(lo(x7), [Z; 8]);
				let t20 = words8(t9);
				stj_u64(t7, t19, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t20[j] as usize * 48));
				let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48)));
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48)));
				let t23 = cat_w(lo(t21), lo(t22));
				let t24 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t23);
				let t25 = cat_w(lo(t24), hi(t24));
				ib4accc27c4548351(l, lid0, t7, x1b, x1i, 2u32, t25);
				if !(((0i32) != 0)) { break; }
			}
			let mut t26 = t7;
			loop {
				x9 = i92f9918e1d5b3e41(l, lid0, t26, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t27 = cne_r(x9, t1);
				let t28 = and_r(t26, t27);
				{
					res = bsl_r(t28, x9, res);
					live = bic_r(live, t28);
				}
				t26 = and_r(t26, live);
				if any(&t26) {
					let t29 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t26 = and_r(t26, t29);
				}
				if !(any(&t26)) { break; }
			}
		}
		let t30 = and_r(t0, live);
		let t31 = i887486117567ae7f(l, lid0, t30, &mut (*x0), x4, x7);
		x7 = bsl_r(t30, t31, x7);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t32 = splat(4294967295u32);
		res = bsl_r(live, t32, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_char`.
#[inline(never)]
pub(super) unsafe fn i9bf4c3f9b1f97555(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

