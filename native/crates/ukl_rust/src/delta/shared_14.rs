//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `order_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie84b6b301087cadc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i86427b73feddd6bc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `merge_sketch_items_n`.
#[inline(never)]
pub(super) unsafe fn ie883693ec580b33d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16: [uint32x4_t; 8];
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 32];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40));
				let t21 = i1b542b302d69b857(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = i9225d9aea2f3d601(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `sk_varint`.
#[inline(never)]
pub(super) unsafe fn ie8a067fcd916e5eb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
		if !(((x2) < (64u32))) { break; }
		x3 = iec0402a1514b7152(l, lid0, live, x0b, x0i);
		let t2 = splat(127u32);
		let t3 = and_r(x3, t2);
		let t4: [uint32x4_t; 8] = lo(t3);
		let t5 = shl64(cat_w(t4, [Z; 8]), ((((x2) as u64)) as u32));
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
		x2 = (x2).wrapping_add(7u32);
	}
	let t11 = splat(if ((0i32) != 0) { 1 } else { 0 });
	let t12 = iota(x0i);
	let t13 = words8(t12);
	stj_u8(live, t11, |j| ((x0b).wrapping_add((16u64) as usize) as *mut u8).add(t13[j] as usize * 24));
	res = t0;
	return res;
}

/// `consolidate_xpasses_items_n`.
#[inline(never)]
pub(super) unsafe fn ie8e2209fe7d4f21e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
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
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = i8f5c2dc3a8947b95(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t19 = splat(24u32);
		let t20 = ief2a7f47b6ddd250(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t27 = mul_r(t25, t26);
		let t28 = splat(32u32);
		let t29 = ief2a7f47b6ddd250(l, lid0, t14, t22, t28, t27);
		let t30 = add_r(t20, t29);
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `clif_f16_end`.
#[inline(never)]
pub(super) unsafe fn ie953d231643409a4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ieeaa495cb2751c60(l, lid0, live, x0, x1, x2);
	let t0 = i7e279af59b2055ab(l, lid0, live, x0, x1, x2);
	let t1 = iea075fc73dd7856a(l, lid0, live, t0, x3);
	let t2 = add64(x1, splat64(((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t1, t3);
	return res;
}

/// `merge_sketch_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie9f853c5fbedf8ed(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ie883693ec580b33d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_atom`.
#[inline(never)]
pub(super) unsafe fn iea4f9ea94bcd560a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i5c84745ac56dd044(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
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
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			let t8 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t7, 200);
			let t9 = iota(0u32);
			let t10 = words8(t9);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w(lo(x2), [Z; 8]);
			let t12 = words8(t9);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t9);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64(((((-1i32) as i64)) as u64));
			let t15 = words8(t9);
			stj_u64(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words8(t9);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words8(t9);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			ib4accc27c4548351(l, lid0, live, x1b, x1i, 1u32, t22);
			if !(((0i32) != 0)) { break; }
		}
		let t23 = iota(x0i);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(200)));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(200)));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = add64(splat64(((x0b) as usize as u64)), t26);
		let t28 = cat_w(lo(t27), hi(t27));
		x10 = i76c547392e2e63f0(l, lid0, live, t28, x5, 30u32);
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let mut t31 = [Z; 8];
		let t32 = and_r(live, t30);
		let t33 = bic_r(live, t30);
		{
			t31 = bsl_r(t32, t29, t31);
		}
		if any(&t33) {
			let t34 = ia723c6160b82215d(l, lid0, t33, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t31 = bsl_r(t33, t34, t31);
		}
		res = bsl_r(live, t31, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_len`.
#[inline(never)]
pub(super) unsafe fn iea80ac9899539f25(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 32);
	let t2 = [Z; 8];
	x4 = t2;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = i2c1faffbd69db481(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = and_r(t5, t7);
		t3 = and_r(t3, t8);
		if !(any(&t3)) { break; }
		let t9 = add_r(x4, x3);
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `layer_kills_n`.
#[inline(never)]
pub(super) unsafe fn ieade5784f75a55bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 64);
	let t3 = ic9090804ad4f297b(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 64);
	let t6 = i37fe9192d745a96a(l, lid0, live, t5);
	res = sub_r(t3, t6);
	return res;
}

/// `ix_of`.
#[inline(never)]
pub(super) unsafe fn ieaf7b6b0948fa158(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let mut x2_196: u32 = 0;
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60, mut x2_64, mut x2_68, mut x2_72, mut x2_76, mut x2_80, mut x2_84, mut x2_88, mut x2_92, mut x2_96, mut x2_100, mut x2_104, mut x2_108, mut x2_112, mut x2_116, mut x2_120, mut x2_124, mut x2_128, mut x2_132, mut x2_136, mut x2_140, mut x2_144, mut x2_148, mut x2_152, mut x2_156, mut x2_160, mut x2_164, mut x2_168, mut x2_172, mut x2_176, mut x2_180, mut x2_184, mut x2_188, mut x2_192] = [[Z; 8]; 49];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = ia870210322eed996(l, lid0, live, x0b, x0i);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 184);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 184);
	let t4 = ix_on(live, t1);
	x2_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 184);
	let t5 = ix_on(live, t1);
	x2_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 184);
	let t6 = ix_on(live, t1);
	x2_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 184);
	let t7 = ix_on(live, t1);
	x2_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 184);
	let t8 = ix_on(live, t1);
	x2_24 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(24) as *const u8, t8, 184);
	let t9 = ix_on(live, t1);
	x2_28 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(28) as *const u8, t9, 184);
	let t10 = ix_on(live, t1);
	x2_32 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(32) as *const u8, t10, 184);
	let t11 = ix_on(live, t1);
	x2_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t11, 184);
	let t12 = ix_on(live, t1);
	x2_40 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40) as *const u8, t12, 184);
	let t13 = ix_on(live, t1);
	x2_44 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44) as *const u8, t13, 184);
	let t14 = ix_on(live, t1);
	x2_48 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48) as *const u8, t14, 184);
	let t15 = ix_on(live, t1);
	x2_52 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52) as *const u8, t15, 184);
	let t16 = ix_on(live, t1);
	x2_56 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56) as *const u8, t16, 184);
	let t17 = ix_on(live, t1);
	x2_60 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(60) as *const u8, t17, 184);
	let t18 = ix_on(live, t1);
	x2_64 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(64) as *const u8, t18, 184);
	let t19 = ix_on(live, t1);
	x2_68 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(68) as *const u8, t19, 184);
	let t20 = ix_on(live, t1);
	x2_72 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(72) as *const u8, t20, 184);
	let t21 = ix_on(live, t1);
	x2_76 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(76) as *const u8, t21, 184);
	let t22 = ix_on(live, t1);
	x2_80 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(80) as *const u8, t22, 184);
	let t23 = ix_on(live, t1);
	x2_84 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(84) as *const u8, t23, 184);
	let t24 = ix_on(live, t1);
	x2_88 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(88) as *const u8, t24, 184);
	let t25 = ix_on(live, t1);
	x2_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t25, 184);
	let t26 = ix_on(live, t1);
	x2_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t26, 184);
	let t27 = ix_on(live, t1);
	x2_100 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(100) as *const u8, t27, 184);
	let t28 = ix_on(live, t1);
	x2_104 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(104) as *const u8, t28, 184);
	let t29 = ix_on(live, t1);
	x2_108 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(108) as *const u8, t29, 184);
	let t30 = ix_on(live, t1);
	x2_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t30, 184);
	let t31 = ix_on(live, t1);
	x2_116 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(116) as *const u8, t31, 184);
	let t32 = ix_on(live, t1);
	x2_120 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t32, 184);
	let t33 = ix_on(live, t1);
	x2_124 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(124) as *const u8, t33, 184);
	let t34 = ix_on(live, t1);
	x2_128 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(128) as *const u8, t34, 184);
	let t35 = ix_on(live, t1);
	x2_132 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(132) as *const u8, t35, 184);
	let t36 = ix_on(live, t1);
	x2_136 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(136) as *const u8, t36, 184);
	let t37 = ix_on(live, t1);
	x2_140 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(140) as *const u8, t37, 184);
	let t38 = ix_on(live, t1);
	x2_144 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(144) as *const u8, t38, 184);
	let t39 = ix_on(live, t1);
	x2_148 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(148) as *const u8, t39, 184);
	let t40 = ix_on(live, t1);
	x2_152 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(152) as *const u8, t40, 184);
	let t41 = ix_on(live, t1);
	x2_156 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(156) as *const u8, t41, 184);
	let t42 = ix_on(live, t1);
	x2_160 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(160) as *const u8, t42, 184);
	let t43 = ix_on(live, t1);
	x2_164 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(164) as *const u8, t43, 184);
	let t44 = ix_on(live, t1);
	x2_168 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(168) as *const u8, t44, 184);
	let t45 = ix_on(live, t1);
	x2_172 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(172) as *const u8, t45, 184);
	let t46 = ix_on(live, t1);
	x2_176 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(176) as *const u8, t46, 184);
	let t47 = ix_on(live, t1);
	x2_180 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(180) as *const u8, t47, 184);
	x2_184 = i21aa605487e56a14(l, lid0, live, x1);
	x2_188 = iee18d63e4ba89977(l, lid0, live, x1, x2_184);
	let t48 = splat(8u32);
	let t49 = add_r(x2_184, t48);
	let t50: [uint32x4_t; 8] = lo(t49);
	let t51 = add64(x1, cat_w(t50, [Z; 8]));
	x2_192 = lda_u32(t51, live);
	x2_196 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t52 = splat(x2_196);
		let t53 = clt_r(t52, x2_188);
		let t54 = and_r(t53, live);
		if !(any(&t54)) { break; }
		x2_196 = (x2_196).wrapping_mul(2u32);
	}
	let mut t55 = [[0u8; 200]; 32];
	let t56 = words8(x2_0);
	let t57 = words8(x2_4);
	let t58 = words8(x2_8);
	let t59 = words8(x2_12);
	let t60 = words8(x2_16);
	let t61 = words8(x2_20);
	let t62 = words8(x2_24);
	let t63 = words8(x2_28);
	let t64 = words8(x2_32);
	let t65 = words8(x2_36);
	let t66 = words8(x2_40);
	let t67 = words8(x2_44);
	let t68 = words8(x2_48);
	let t69 = words8(x2_52);
	let t70 = words8(x2_56);
	let t71 = words8(x2_60);
	let t72 = words8(x2_64);
	let t73 = words8(x2_68);
	let t74 = words8(x2_72);
	let t75 = words8(x2_76);
	let t76 = words8(x2_80);
	let t77 = words8(x2_84);
	let t78 = words8(x2_88);
	let t79 = words8(x2_92);
	let t80 = words8(x2_96);
	let t81 = words8(x2_100);
	let t82 = words8(x2_104);
	let t83 = words8(x2_108);
	let t84 = words8(x2_112);
	let t85 = words8(x2_116);
	let t86 = words8(x2_120);
	let t87 = words8(x2_124);
	let t88 = words8(x2_128);
	let t89 = words8(x2_132);
	let t90 = words8(x2_136);
	let t91 = words8(x2_140);
	let t92 = words8(x2_144);
	let t93 = words8(x2_148);
	let t94 = words8(x2_152);
	let t95 = words8(x2_156);
	let t96 = words8(x2_160);
	let t97 = words8(x2_164);
	let t98 = words8(x2_168);
	let t99 = words8(x2_172);
	let t100 = words8(x2_176);
	let t101 = words8(x2_180);
	let t102 = words8(x2_184);
	let t103 = words8(x2_188);
	let t104 = words8(x2_192);
	for j in 0..32 { (t55[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t56[j]); (t55[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t57[j]); (t55[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t58[j]); (t55[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t59[j]); (t55[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t60[j]); (t55[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t61[j]); (t55[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t62[j]); (t55[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t63[j]); (t55[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t64[j]); (t55[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t65[j]); (t55[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t66[j]); (t55[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t67[j]); (t55[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t68[j]); (t55[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t69[j]); (t55[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t70[j]); (t55[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t71[j]); (t55[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(t72[j]); (t55[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(t73[j]); (t55[j].as_mut_ptr().add(72) as *mut u32).write_unaligned(t74[j]); (t55[j].as_mut_ptr().add(76) as *mut u32).write_unaligned(t75[j]); (t55[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(t76[j]); (t55[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(t77[j]); (t55[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(t78[j]); (t55[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(t79[j]); (t55[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(t80[j]); (t55[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(t81[j]); (t55[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(t82[j]); (t55[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(t83[j]); (t55[j].as_mut_ptr().add(112) as *mut u32).write_unaligned(t84[j]); (t55[j].as_mut_ptr().add(116) as *mut u32).write_unaligned(t85[j]); (t55[j].as_mut_ptr().add(120) as *mut u32).write_unaligned(t86[j]); (t55[j].as_mut_ptr().add(124) as *mut u32).write_unaligned(t87[j]); (t55[j].as_mut_ptr().add(128) as *mut u32).write_unaligned(t88[j]); (t55[j].as_mut_ptr().add(132) as *mut u32).write_unaligned(t89[j]); (t55[j].as_mut_ptr().add(136) as *mut u32).write_unaligned(t90[j]); (t55[j].as_mut_ptr().add(140) as *mut u32).write_unaligned(t91[j]); (t55[j].as_mut_ptr().add(144) as *mut u32).write_unaligned(t92[j]); (t55[j].as_mut_ptr().add(148) as *mut u32).write_unaligned(t93[j]); (t55[j].as_mut_ptr().add(152) as *mut u32).write_unaligned(t94[j]); (t55[j].as_mut_ptr().add(156) as *mut u32).write_unaligned(t95[j]); (t55[j].as_mut_ptr().add(160) as *mut u32).write_unaligned(t96[j]); (t55[j].as_mut_ptr().add(164) as *mut u32).write_unaligned(t97[j]); (t55[j].as_mut_ptr().add(168) as *mut u32).write_unaligned(t98[j]); (t55[j].as_mut_ptr().add(172) as *mut u32).write_unaligned(t99[j]); (t55[j].as_mut_ptr().add(176) as *mut u32).write_unaligned(t100[j]); (t55[j].as_mut_ptr().add(180) as *mut u32).write_unaligned(t101[j]); (t55[j].as_mut_ptr().add(184) as *mut u32).write_unaligned(t102[j]); (t55[j].as_mut_ptr().add(188) as *mut u32).write_unaligned(t103[j]); (t55[j].as_mut_ptr().add(192) as *mut u32).write_unaligned(t104[j]); (t55[j].as_mut_ptr().add(196) as *mut u32).write_unaligned(x2_196); }
	for j in 0..32 { { res[j] = (((t55.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `consolidate_ranks_inner`.
#[inline(never)]
pub(super) unsafe fn ieb89dbe4bc8efaf1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((1i32) != 0));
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
		let t22 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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
			i3eb2be7b33640ab2(l, lid0, t37, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, (t31.as_ptr() as *const u8), 0u32, x12, x9);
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

/// `sk_byte`.
#[inline(never)]
pub(super) unsafe fn iec0402a1514b7152(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		let t7 = splat(if ((0i32) != 0) { 1 } else { 0 });
		let t8 = words8(t0);
		stj_u8(live, t7, |j| ((x0b).wrapping_add((16u64) as usize) as *mut u8).add(t8[j] as usize * 24));
		res = splat(((0u8) as u32));
		return res;
	}
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 24);
	let t11 = ix_on(live, t0);
	let t12 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t11, 24);
	let t13 = t12;
	let t14 = splat(1u32);
	let t15 = add_r(t12, t14);
	let t16 = words8(t0);
	stj_u32(live, t15, |j| ((x0b).wrapping_add((8u64) as usize) as *mut u8).add(t16[j] as usize * 24));
	let t17: [uint32x4_t; 8] = lo(t13);
	let t18 = add64(t10, cat_w(t17, [Z; 8]));
	res = lda_u8(t18, live);
	return res;
}

/// `src_place`.
#[inline(never)]
pub(super) unsafe fn iec08c8d2f0581460(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [[Z; 8]; 10];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = mul_r(x4, t0);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	x7 = mul_r(t2, x6);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x8 = mul_r(t4, x4);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x5);
	let t7 = add_r(x2, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x1, cat_w(t8, [Z; 8]));
	x9 = lda_u32(t9, live);
	let t10 = sub_r(x5, x8);
	x10 = add_r(x7, t10);
	let t11 = sub_r(x3, x7);
	let t12 = clt_r(t11, x6);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = add_r(x7, x6);
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		// Lanes part: each its own rounds.
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
		let mut t19 = [Z; 8];
		let t20 = ceq_r(x12, x8);
		let t21 = and_r(t17, t20);
		if any(&t21) {
			t19 = orr_r(t19, t21);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r]));
		if any(&t22) {
			x13 = x12;
			let t23 = sub_r(x11, x12);
			let t24 = clt_r(t23, x4);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = add_r(x12, x4);
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !(any(&t29)) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = if3f6b202569f1748(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = and_r(t29, t37);
				{
					let t39 = splat(1u32);
					let t40 = add_r(x15, t39);
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = bic_r(t29, t37);
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = sub_r(x13, x12);
			let t43 = add_r(x10, t42);
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = and_r(t17, live);
		let t45 = add_r(x12, x4);
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `clif_f16_size`.
#[inline(never)]
pub(super) unsafe fn iec1effbfcc6bf521(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = id39cca0e7166dc82(l, lid0, live, x0, &mut (*x1), x2);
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

/// `merge_xpasses_inner`.
#[inline(never)]
pub(super) unsafe fn iec24f1ea20f2f7da(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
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
		let t34 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t35 = splat(24u32);
		x14 = ief2a7f47b6ddd250(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = and_r(live, t36);
		if any(&t37) {
			let t38 = ieea71350138890cb(l, lid0, t37, (t17.as_ptr() as *const u8), 0u32);
			let t39 = ix_on(t37, t14);
			let t40 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on(t37, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t37, t14);
			let t44 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t43, 64);
			let t45 = ix_on(t37, t14);
			let t46 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t45, 64);
			let t47 = i8f5c2dc3a8947b95(l, lid0, t37, (t17.as_ptr() as *const u8), 0u32);
			i5409ea1fad2bcd55(l, lid0, t37, (t38.as_ptr() as *const u8), 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = bic_r(live, t36);
		if any(&t48) {
			let t49 = i1f937ad230ade49f(l, lid0, t48, (t10.as_ptr() as *const u8), 0u32, x12);
			let t50 = i0e149bdfb55197f2(l, lid0, t48, (t31.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32);
			let t51 = ix_on(t48, t14);
			let t52 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t14);
			let t54 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on(t48, t14);
			let t56 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t55, 40);
			let t57 = ix_on(t48, t14);
			let t58 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t57, 40);
			let t59 = i59cad0beffe4ce0c(l, lid0, t48, (t10.as_ptr() as *const u8), 0u32);
			let t60 = ix_on(t48, t14);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = i700a268a2eaa4296(l, lid0, t48, (t17.as_ptr() as *const u8), 0u32);
			let t63 = mul_r(t61, t62);
			let t64 = sub_r(x9, x14);
			i3ecb84f9659182c1(l, lid0, t48, (t50.as_ptr() as *const u8), 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `phase_seal`.
#[inline(never)]
pub(super) unsafe fn iec32ba20d202fa3e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	x4 = lda_u32(t3, live);
	let t4 = [Z; 8];
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		let t7 = i21aa605487e56a14(l, lid0, t6, x2);
		let t8 = iee18d63e4ba89977(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = id9cd7abb8bfde04c(l, lid0, t6, x2);
		let t10 = iee18d63e4ba89977(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = add64(x2, splat64(360u64));
		sta_u32(t11, t6, x5);
		let t12 = add64(x2, splat64(364u64));
		sta_u32(t12, t6, x6);
		let t13 = i336ea059f4954a88(l, lid0, t6, x2);
		let t14 = iee18d63e4ba89977(l, lid0, t6, x2, t13);
		let t15 = add64(x2, splat64(368u64));
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = add64(t17, splat64(40u64));
		let t19 = lda_u64(t18, t6);
		let t20 = add64(x2, splat64(376u64));
		sta_u64(t20, t6, t19);
		let t21 = add64(x2, splat64(332u64));
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = and_r(t23, live);
	if any(&t24) {
		return;
	}
	let t25 = add64(x3, splat64(320u64));
	let t26 = splat64(48u64);
	sta_u64(t25, live, t26);
	let t27 = add64(x3, splat64(328u64));
	let t28 = cat_w(lo(x4), [Z; 8]);
	sta_u64(t27, live, t28);
	let t29 = i8f5c2dc3a8947b95(l, lid0, live, x1b, x1i);
	let t30 = add64(x3, splat64(336u64));
	let t31 = cat_w(lo(t29), [Z; 8]);
	sta_u64(t30, live, t31);
	let t32 = add64(x3, splat64(344u64));
	let t33 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t32, live, t33);
	let t34 = add64(x3, splat64(352u64));
	let t35 = cat_w(lo(x6), [Z; 8]);
	sta_u64(t34, live, t35);
	let t36 = ceq_r(x4, t4);
	let mut t37 = [Z; 16];
	let t38 = and_r(live, t36);
	let t39 = bic_r(live, t36);
	if any(&t38) {
		let t40 = iota(x0i);
		let t41 = ix_on(t38, t40);
		let t42 = ld_u64(x0b as *const u8, t41, 40);
		let t43 = ix_on(t38, t40);
		let t44 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t43, 40);
		let t45: [uint32x4_t; 8] = lo(x5);
		let t46: [uint32x4_t; 8] = lo(x6);
		let t47 = add64(cat_w(t45, [Z; 8]), cat_w(t46, [Z; 8]));
		let t48: [uint32x4_t; 16];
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
				let t55 = splat64((((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8)) as usize as u64));
				let t56 = splat(t51[j]);
				let t57 = splat64(((t52[32 + j] as u64) << 32 | t52[j] as u64));
				let t58 = i3ad43e02cbfd80dc(l, lid0, splat(u32::MAX), t55, t56, t57);
				t53[j] = vgetq_lane_u32::<0>(t58[0]);
				t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
			}
			t48 = regs16(t53);
		} else {
			t48 = i3ad43e02cbfd80dc(l, lid0, t38, t42, t44, t47);
		}
		t37 = bsl_w(t38, t48, t37);
	}
	{
		let t59 = splat64(0u64);
		t37 = bsl_w(t39, t59, t37);
	}
	let t60 = add64(x3, splat64(360u64));
	sta_u64(t60, live, t37);
}

/// `sk_end_few`.
#[inline(never)]
pub(super) unsafe fn iec69ae34ba4796d5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = and_r(x1, splat64(((!((4096i64).wrapping_sub(1i64))) as u64)));
	let t0 = add64(x0, splat64(16u64));
	let t1 = lda_u64(t0, live);
	x4 = lo(t1);
	x5 = i7f54ce1435ba8d27(l, lid0, live, x1);
	x6 = i7f54ce1435ba8d27(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t2 = splat(x7);
		let t3 = clt_r(t2, x4);
		let t4 = and_r(t3, live);
		if !(any(&t4)) { break; }
		let t5 = add64(x0, splat64(1360u64));
		let t6 = add64(t5, splat64((((x7) as u64)).wrapping_mul(16u64)));
		let t7 = add64(t6, splat64((0u64).wrapping_mul(8u64)));
		let t8 = lda_u64(t7, live);
		let t9 = ge64s(t8, x3);
		let t10 = and_r(x5, t9);
		let t11 = add64(x0, splat64(1360u64));
		let t12 = add64(t11, splat64((((x7) as u64)).wrapping_mul(16u64)));
		let t13 = add64(t12, splat64((0u64).wrapping_mul(8u64)));
		let t14 = lda_u64(t13, live);
		let t15 = sub64(t14, x3);
		let t16 = lt64s(t15, splat64(((4096i64) as u64)));
		x5 = and_r(t10, t16);
		let t17 = and_r(live, x6);
		let mut t18: [uint32x4_t; 8] = x6;
		if any(&t17) {
			let t19 = add64(x0, splat64(1360u64));
			let t20 = add64(t19, splat64((((x7) as u64)).wrapping_mul(16u64)));
			let t21 = add64(t20, splat64((0u64).wrapping_mul(8u64)));
			let t22 = lda_u64(t21, t17);
			let t23 = i7f54ce1435ba8d27(l, lid0, t17, t22);
			t18 = bsl_r(t17, t23, t18);
		}
		x6 = t18;
		let t24 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let t25 = and_r(x5, live);
	if any(&t25) {
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x8) < (4096u32))) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27 = add64(t26, splat64((((x8) as u64)).wrapping_mul(4u64)));
			let t28 = [Z; 8];
			sta_u32(t27, live, t28);
			let t29 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t30 = add64(x0, splat64(24u64));
		sta_u64(t30, live, x3);
		let t31 = add64(x0, splat64(32u64));
		let t32 = splat64(0u64);
		sta_u64(t31, live, t32);
		let t33 = add64(x0, splat64(40u64));
		sta_u64(t33, live, t32);
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t34 = splat(x9);
			let t35 = clt_r(t34, x4);
			let t36 = and_r(t35, live);
			if !(any(&t36)) { break; }
			let t37 = add64(x0, splat64(32u64));
			let t38 = lda_u64(t37, live);
			let t39 = add64(x0, splat64(1360u64));
			let t40 = add64(t39, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t41 = add64(t40, splat64((1u64).wrapping_mul(8u64)));
			let t42 = lda_u64(t41, live);
			let t43 = lt64s(splat64(((0i64) as u64)), t42);
			let mut t44 = [Z; 8];
			let t45 = and_r(live, t43);
			let t46 = bic_r(live, t43);
			{
				let t47 = splat(1u32);
				t44 = bsl_r(t45, t47, t44);
			}
			{
				let t48 = [Z; 8];
				t44 = bsl_r(t46, t48, t44);
			}
			let t49: [uint32x4_t; 8] = lo(t44);
			let t50 = add64(t38, cat_w(t49, [Z; 8]));
			sta_u64(t37, live, t50);
			let t51 = add64(x0, splat64(1360u64));
			let t52 = add64(t51, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t53 = add64(t52, splat64((1u64).wrapping_mul(8u64)));
			let t54 = lda_u64(t53, live);
			let t55: [uint32x4_t; 8] = lo(t54);
			let t56 = add64(x0, splat64(2384u64));
			let t57 = add64(x0, splat64(1360u64));
			let t58 = add64(t57, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t59 = add64(t58, splat64((0u64).wrapping_mul(8u64)));
			let t60 = lda_u64(t59, live);
			let t61 = sub64(t60, x3);
			let t62: [uint32x4_t; 8] = lo(t61);
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t62[r]));
			let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t62[r]));
			let t65 = cat_w(t63, t64);
			let t66 = add64(t56, t65);
			sta_u32(t66, live, t55);
			let t67 = add64(x0, splat64(40u64));
			let t68 = lda_u64(t67, live);
			let t69 = add64(x0, splat64(1360u64));
			let t70 = add64(t69, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t71 = add64(t70, splat64((1u64).wrapping_mul(8u64)));
			let t72 = lda_u64(t71, live);
			let t73 = add64(x0, splat64(1360u64));
			let t74 = add64(t73, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t75 = add64(t74, splat64((1u64).wrapping_mul(8u64)));
			let t76 = lda_u64(t75, live);
			let t77 = mul64(t72, t76);
			let t78 = add64(t68, t77);
			sta_u64(t67, live, t78);
			let t79 = x9;
			x9 = (x9).wrapping_add(1u32);
		}
		let t80 = i5f12cfc23a61b623(l, lid0, live, x0, x1, x2);
		let t81 = add64(x0, splat64(8u64));
		let t82 = splat64(1u64);
		sta_u64(t81, live, t82);
		let t83 = add64(x0, splat64(16u64));
		let t84 = splat64(18446744073709551615u64);
		sta_u64(t83, live, t84);
	} else {
		let t85 = and_r(x6, live);
		if any(&t85) {
			ibf92febd3aae6df2(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t86 = splat(x10);
				let t87 = clt_r(t86, x4);
				let t88 = and_r(t87, live);
				if !(any(&t88)) { break; }
				let t89 = add64(x0, splat64(1360u64));
				let t90 = add64(t89, splat64((((x10) as u64)).wrapping_mul(16u64)));
				let t91 = add64(t90, splat64((0u64).wrapping_mul(8u64)));
				let t92 = lda_u64(t91, live);
				let t93 = add64(x0, splat64(1360u64));
				let t94 = add64(t93, splat64((((x10) as u64)).wrapping_mul(16u64)));
				let t95 = add64(t94, splat64((1u64).wrapping_mul(8u64)));
				let t96 = lda_u64(t95, live);
				i7eaaba2fde60dbe7(l, lid0, live, x0, t92, t96);
				let t97 = x10;
				x10 = (x10).wrapping_add(1u32);
			}
			let t98 = ie0a46ac87e9a4b7b(l, lid0, live, x0, x1, x2);
		} else {
			i98021750544c2fd9(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t99 = splat(x11);
				let t100 = clt_r(t99, x4);
				let t101 = and_r(t100, live);
				if !(any(&t101)) { break; }
				let t102 = add64(x0, splat64(1360u64));
				let t103 = add64(t102, splat64((((x11) as u64)).wrapping_mul(16u64)));
				let t104 = add64(t103, splat64((0u64).wrapping_mul(8u64)));
				let t105 = lda_u64(t104, live);
				let t106 = add64(x0, splat64(1360u64));
				let t107 = add64(t106, splat64((((x11) as u64)).wrapping_mul(16u64)));
				let t108 = add64(t107, splat64((1u64).wrapping_mul(8u64)));
				let t109 = lda_u64(t108, live);
				i8c54232eb05d9dc9(l, lid0, live, x0, t105, t109);
				let t110 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t111 = splat64(x2);
			i8c54232eb05d9dc9(l, lid0, live, x0, x1, t111);
			id24d18b079c6d29a(l, lid0, live, x0);
		}
	}
}

/// `sk_few_add`.
#[inline(never)]
pub(super) unsafe fn iec7a7d7252a587f1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: i64) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = add64(x0, splat64(16u64));
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(((x3) as u64)), t2);
		t0 = and_r(t0, t3);
		if !(any(&t0)) { break; }
		let t4 = add64(x0, splat64(1360u64));
		let t5 = add64(t4, splat64((((x3) as u64)).wrapping_mul(16u64)));
		let t6 = add64(t5, splat64((0u64).wrapping_mul(8u64)));
		let t7 = lda_u64(t6, t0);
		let t8 = eq64(t7, x1);
		let t9 = and_r(t8, t0);
		if any(&t9) {
			let t10 = add64(x0, splat64(1360u64));
			let t11 = add64(t10, splat64((((x3) as u64)).wrapping_mul(16u64)));
			let t12 = add64(t11, splat64((1u64).wrapping_mul(8u64)));
			let t13 = lda_u64(t12, t0);
			let t14 = add64(t13, splat64(((x2) as u64)));
			sta_u64(t12, t0, t14);
			let t15 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t0, t15, res);
			live = bic_r(live, t0);
		}
		let t16 = and_r(t0, live);
		let t17 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t18 = add64(x0, splat64(16u64));
		let t19 = lda_u64(t18, live);
		let t20 = eq64(t19, splat64(64u64));
		let t21 = and_r(t20, live);
		if any(&t21) {
			let t22 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t22, res);
			return res;
		}
		let t23 = add64(x0, splat64(1360u64));
		let t24 = add64(x0, splat64(16u64));
		let t25 = lda_u64(t24, live);
		let t26 = mul64(t25, splat64(16u64));
		let t27 = add64(t23, t26);
		let t28 = add64(t27, splat64((0u64).wrapping_mul(8u64)));
		sta_u64(t28, live, x1);
		let t29 = add64(x0, splat64(1360u64));
		let t30 = add64(x0, splat64(16u64));
		let t31 = lda_u64(t30, live);
		let t32 = mul64(t31, splat64(16u64));
		let t33 = add64(t29, t32);
		let t34 = add64(t33, splat64((1u64).wrapping_mul(8u64)));
		let t35 = splat64(((x2) as u64));
		sta_u64(t34, live, t35);
		let t36 = add64(x0, splat64(16u64));
		let t37 = lda_u64(t36, live);
		let t38 = t37;
		let t39 = add64(t37, splat64(1u64));
		sta_u64(t36, live, t39);
		let t40 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t40, res);
		return res;
	}
	res
}

/// `src_rank`.
#[inline(never)]
pub(super) unsafe fn ied293ae59d4d89ef(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
			let t13 = if3f6b202569f1748(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `src_get`.
#[inline(never)]
pub(super) unsafe fn ied49d28601f98cf4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t5, 40);
		let t7 = i660936b70cfa89db(l, lid0, t4, t6, x1, x2);
		res = bsl_w(t4, t7, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t8 = i8f257991d8bab0a4(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = [Z; 16];
		let t10 = and_r(live, x4);
		let t11 = bic_r(live, x4);
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t14, 40);
			let t16 = i9f2ffbe713b476ba(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = i54e62b1a024ac89f(l, lid0, t11, (t8.as_ptr() as *const u8), 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `replaced_one`.
#[inline(never)]
pub(super) unsafe fn ied954bd9782dead3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, x6: [uint32x4_t; 16], x7: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 112]; 32];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i1bcaf7f851e93a68(l, lid0, live, x2, x3);
	let t1 = splat(((0i32) as u32));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r])));
	let t3 = and_r(live, t2);
	{
		let t4 = [Z; 8];
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = [Z; 8];
		let t6 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
		let t7 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = id09c552fb8163599(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			// Lanes part: each its own rounds.
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = and_r(t15, t17);
			if !(any(&t15)) { break; }
			let t18 = i6136fd50f573e18e(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = and_r(t15, t18);
			{
				res = bsl_r(t19, t5, res);
				live = bic_r(live, t19);
			}
			let t20 = and_r(t15, live);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t23);
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = id09c552fb8163599(l, lid0, t20, t25);
			t15 = and_r(t15, live);
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
				let t27 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t31);
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = id09c552fb8163599(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					// Lanes part: each its own rounds.
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = and_r(t34, t36);
					if !(any(&t34)) { break; }
					let t37 = i6136fd50f573e18e(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = and_r(t34, t37);
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = and_r(t39, t38);
						if any(&t40) {
							x12 = 0u32;
							loop {
								// Rounds of one condition: every lane goes on.
								if !(((x12) < (x4))) { break; }
								let t41 = add_r(x7, x10);
								let t42 = splat64(((arg0) as usize as u64));
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = i2baecd35aab42d39(l, lid0, t38, t42, t43, x11, t44);
								id90aa6635912d5e6(l, lid0, t38, x6, t41, x12, t45);
								let t46 = x12;
								x12 = (x12).wrapping_add(1u32);
							}
							let t47 = add_r(x7, x10);
							let t48 = splat(((-1i32) as u32));
							i8354c0011105e940(l, lid0, t38, x6, t47, t48);
						}
						let t49 = x10;
						x10 = sub_r(x10, t38);
					}
					let t50 = and_r(t34, live);
					let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t53);
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = id09c552fb8163599(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = if4695f1dfdeae7e0(l, lid0, live, arg0, x1);
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x13) < (x14))) { break; }
					let t56 = splat64(((arg0) as usize as u64));
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = i462db0721699d22d(l, lid0, live, t56, t57, t58);
					let t60 = and_r(live, t59);
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = and_r(t61, t60);
						if any(&t62) {
							x15 = 0u32;
							loop {
								// Rounds of one condition: every lane goes on.
								if !(((x15) < (x4))) { break; }
								let t63 = add_r(x7, x10);
								let t64 = splat64(((arg0) as usize as u64));
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = i2baecd35aab42d39(l, lid0, t60, t64, t65, t66, t67);
								id90aa6635912d5e6(l, lid0, t60, x6, t63, x15, t68);
								let t69 = x15;
								x15 = (x15).wrapping_add(1u32);
							}
							let t70 = add_r(x7, x10);
							let t71 = splat(((-1i32) as u32));
							i8354c0011105e940(l, lid0, t60, x6, t70, t71);
						}
						let t72 = x10;
						x10 = sub_r(x10, t60);
					}
					let t73 = x13;
					x13 = (x13).wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = and_r(t74, live);
			if any(&t75) {
				x16 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x16) < (x4))) { break; }
					let t76 = add_r(x7, x10);
					let t77 = splat(x16);
					let t78 = i660936b70cfa89db(l, lid0, live, x2, x3, t77);
					id90aa6635912d5e6(l, lid0, live, x6, t76, x16, t78);
					let t79 = x16;
					x16 = (x16).wrapping_add(1u32);
				}
				let t80 = add_r(x7, x10);
				let t81 = splat(((1i32) as u32));
				i8354c0011105e940(l, lid0, live, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = add_r(x10, t82);
			res = bsl_r(live, t83, res);
			live = bic_r(live, live);
		}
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

/// `semi_group`.
#[inline(never)]
pub(super) unsafe fn iee485a6fd257a607(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 16], x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x13, mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [[Z; 8]; 28];
	let [mut x26, mut x42] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = ib9306cf2fa62a21e(l, lid0, splat(u32::MAX), arg2);
	let t1 = i0572970afe3f5df6(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (((t0.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32));
	if t2 {
		let mut t3: bool = !(x2);
		if !t3 {
			t3 = (((t1.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32));
		}
		t2 = t3;
	}
	x12 = t2;
	let t4 = ne64(x5, splat64(0u64));
	let t5 = splat(if (((t1.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32)) { u32::MAX } else { 0 });
	x13 = and_r(t4, t5);
	let t6 = i3a27f8f2f7e794a1(l, lid0, arg0, t0.as_ptr());
	let t7 = i3a27f8f2f7e794a1(l, lid0, arg0, t1.as_ptr());
	let t8: u32;
	if x12 {
		let t9 = iota(0u32);
		let t10 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t9, 24);
		let t11 = words8(t10);
		t8 = { let j = 0usize; t11[j] };
	} else {
		t8 = 0u32;
	}
	x16 = t8;
	let mut t12 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t13 = splat(if x12 { u32::MAX } else { 0 });
		if (x12) {
			let t14 = iota(0u32);
			let t15 = ld_u8(((t6.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t14, 24);
			t13 = core::array::from_fn(|r| vceqzq_u32(t15[r]));
		}
		t12 = orr_r(x13, t13);
	}
	let mut t16 = [Z; 8];
	let t17 = mvn_r(t12);
	if any(&t12) {
		let t18 = iota(0u32);
		let t19 = ix_on(t12, t18);
		let t20 = ld_u32(((t7.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t19, 24);
		t16 = bsl_r(t12, t20, t16);
	}
	{
		let t21 = [Z; 8];
		t16 = bsl_r(t17, t21, t16);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8(((t6.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t24, 24);
		t23 = core::array::from_fn(|r| vceqzq_u32(t25[r]));
	}
	x18 = t23;
	x19 = (((arg2.wrapping_add(52u64 as usize) as *const i32).read_unaligned()) as u32);
	let t26 = [Z; 8];
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		// Full rounds: every lane goes on.
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29 = clt_r(t27, t28);
		if !all(&t29) { break; }
		x24 = i547a4a67a41f0f15(l, lid0, splat(u32::MAX), arg0, (t6.as_ptr() as *const u8), 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: [uint32x4_t; 8] = t31;
		if any(&t31) {
			let t33 = ice875158efe0195e(l, lid0, t31, arg0, arg2, x2, x24, &mut x23);
			let t34 = splat(((0i32) as u32));
			let t35 = cne_r(t33, t34);
			t32 = bsl_r(t31, t35, t32);
		}
		let mut t36 = [Z; 8];
		let t37 = mvn_r(t32);
		{
			let t38 = splat(1u32);
			t36 = bsl_r(t32, t38, t36);
		}
		{
			t36 = bsl_r(t37, t26, t36);
		}
		x20 = add_r(x20, t36);
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		// Lanes part: each its own rounds.
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42 = clt_r(t40, t41);
		t39 = and_r(t39, t42);
		if !(any(&t39)) { break; }
		x24 = i547a4a67a41f0f15(l, lid0, t39, arg0, (t6.as_ptr() as *const u8), 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44 = cne_r(x24, t43);
		let t45 = and_r(t39, t44);
		let mut t46: [uint32x4_t; 8] = t44;
		if any(&t45) {
			let t47 = ice875158efe0195e(l, lid0, t45, arg0, arg2, x2, x24, &mut x23);
			let t48 = splat(((0i32) as u32));
			let t49 = cne_r(t47, t48);
			t46 = bsl_r(t45, t49, t46);
		}
		let mut t50 = [Z; 8];
		let t51 = and_r(t39, t46);
		let t52 = bic_r(t39, t46);
		{
			let t53 = splat(1u32);
			t50 = bsl_r(t51, t53, t50);
		}
		{
			t50 = bsl_r(t52, t26, t50);
		}
		let t54 = add_r(x20, t50);
		x20 = bsl_r(t39, t54, x20);
		let t55 = and_r(t39, live);
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		// Lanes part: each its own rounds.
		let t58 = clt_r(x25, x17);
		t57 = and_r(t57, t58);
		if !(any(&t57)) { break; }
		let mut t59 = [Z; 8];
		let t60 = (t7.as_ptr() as *const u8);
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned();
		x27 = i71589c25bcaf786c(l, lid0, t57, arg0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(((0i32) as u32));
		let t64 = ceq_r(x27, t63);
		let t65 = and_r(t57, t64);
		if any(&t65) {
			t59 = orr_r(t59, t65);
		}
		let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t59[r]));
		if any(&t66) {
			let mut t67 = [Z; 8];
			let t68 = and_r(t66, x13);
			let t69 = bic_r(t66, x13);
			{
				let t70 = splat(1u32);
				t67 = bsl_r(t68, t70, t67);
			}
			{
				t67 = bsl_r(t69, t26, t67);
			}
			let t71 = add_r(x21, t67);
			x21 = bsl_r(t66, t71, x21);
			let t72 = and_r(x18, t66);
			if any(&t72) {
				let t73 = splat64(0u64);
				let t74 = i07fc90b4d4f0b6cc(l, lid0, t66, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x26, t63, ((0u64) as u64 as usize as *const u8), t26, t73, t26, x19);
				let t75 = add_r(x20, t74);
				x20 = bsl_r(t66, t75, x20);
			}
		}
		let t76 = and_r(t57, live);
		let t77 = splat(x7);
		let t78 = add_r(x25, t77);
		x25 = bsl_r(t76, t78, x25);
	}
	let t79 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t79);
	let t80 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t80);
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t81 = ceq_r(t56, t26);
		let t82 = and_r(live, t81);
		{
			let t83: [uint32x4_t; 8];
			if x12 {
				t83 = i453bbed9668886f2(l, lid0, t82, x3, x20);
			} else {
				t83 = splat(4294967295u32);
			}
			let t84 = bits(&t82);
			if t84 != 0 {
			    let j = 31 - t84.leading_zeros() as usize;
			    (arg8_x9.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t83)[j]);
			}
			let mut t85 = [Z; 8];
			let t86 = and_r(t82, x13);
			let t87 = bic_r(t82, x13);
			if any(&t86) {
				let t88 = i453bbed9668886f2(l, lid0, t86, x5, x21);
				t85 = bsl_r(t86, t88, t85);
			}
			{
				let t89 = splat(4294967295u32);
				t85 = bsl_r(t87, t89, t85);
			}
			let t90 = bits(&t82);
			if t90 != 0 {
			    let j = 31 - t90.leading_zeros() as usize;
			    (arg8_x9.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t85)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x33) < (x16))) { break; }
		x34 = x6.wrapping_add(x33);
		let t91 = splat(4294967295u32);
		x35 = t91;
		let t92 = iota(x34);
		let t93 = splat(x16);
		let t94 = clt_r(t92, t93);
		let mut t95 = [Z; 8];
		let t96 = mvn_r(t94);
		if any(&t94) {
			let t97: [uint32x4_t; 8];
			let t98 = bits(&t94);
			if t98.count_ones() <= 2 {
				let mut t99 = [0u32; 32];
				let mut t100 = t98;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24));
					let t102 = splat((x34).wrapping_add(j as u32));
					let t103 = iaaf7170c2f9642d6(l, lid0, splat(u32::MAX), arg0, t101, t102);
					t99[j] = vgetq_lane_u32::<0>(t103[0]);
				}
				t97 = regs8(t99);
			} else {
				t97 = i547a4a67a41f0f15(l, lid0, t94, arg0, (t6.as_ptr() as *const u8), 0u32, t92);
			}
			t95 = bsl_r(t94, t97, t95);
		}
		{
			t95 = bsl_r(t96, t91, t95);
		}
		x36 = t95;
		let t104 = cne_r(x36, t91);
		let mut t105 = [Z; 8];
		let t106 = mvn_r(t104);
		if any(&t104) {
			let t107 = ice875158efe0195e(l, lid0, t104, arg0, arg2, x2, x36, &mut x35);
			t105 = bsl_r(t104, t107, t105);
		}
		{
			let t108 = splat(((0i32) as u32));
			t105 = bsl_r(t106, t108, t105);
		}
		x37 = t105;
		let t109 = splat(((0i32) as u32));
		let t110 = cne_r(x37, t109);
		let mut t111 = [Z; 8];
		let t112 = mvn_r(t110);
		{
			let t113 = splat(1u32);
			t111 = bsl_r(t110, t113, t111);
		}
		{
			t111 = bsl_r(t112, t26, t111);
		}
		let t114 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t111, x6, x7, arg8);
		let t115 = iota(0u32);
		x38_0 = ld_u32((t114.as_ptr() as *const u8) as *const u8, t115, 8);
		x38_4 = ld_u32((t114.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t116 = cne_r(x37, t109);
		let t117 = splat(x19);
		let t118 = ceq_r(x37, t117);
		let t119 = and_r(t116, t118);
		let mut t120 = [Z; 8];
		let t121 = mvn_r(t119);
		{
			let t122 = splat(1u32);
			t120 = bsl_r(t119, t122, t120);
		}
		{
			t120 = bsl_r(t121, t26, t120);
		}
		let t123 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t120, x6, x7, arg8);
		x39_0 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t115, 8);
		x39_4 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t124 = cne_r(x37, t109);
		let t125 = splat(if ((x28) != (4294967295u32)) { u32::MAX } else { 0 });
		let t126 = and_r(t124, t125);
		if any(&t126) {
			x40 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x40) < ((arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned()))) { break; }
				let t127 = splat(x28);
				let t128 = add_r(t127, x30);
				let t129 = add_r(t128, x38_0);
				let t130 = splat64(((arg0) as usize as u64));
				let t131 = splat(x40);
				let t132 = i11f3aa412345dafa(l, lid0, t126, t130, x35, x36, t131);
				i7849c5cca2f2af3c(l, lid0, t126, x3, t129, x40, t132);
				let t133 = x40;
				x40 = (x40).wrapping_add(1u32);
			}
			let t134 = splat(x28);
			let t135 = add_r(t134, x30);
			let t136 = add_r(t135, x38_0);
			i8354c0011105e940(l, lid0, t126, x3, t136, x37);
		}
		let t137 = cne_r(x37, t109);
		let t138 = splat(x19);
		let t139 = ceq_r(x37, t138);
		let t140 = and_r(t137, t139);
		if any(&t140) {
			let t141 = add_r(x31, x39_0);
			let t142 = splat64(((arg0) as usize as u64));
			let t143 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
			let t144 = i11f3aa412345dafa(l, lid0, t140, t142, x35, x36, t143);
			i570362f56da570fd(l, lid0, t140, x4, t141, t144);
		}
		x30 = add_r(x30, x38_4);
		x31 = add_r(x31, x39_4);
		x33 = (x33).wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t145 = splat(x41);
		let t146 = clt_r(t145, x17);
		if !(any(&t146)) { break; }
		x42 = splat64(((0i64) as u64));
		let t147 = iota(x6.wrapping_add(x41));
		let t148 = splat(u32::MAX);
		let t149 = (t7.as_ptr() as *const u8);
		let t150 = t1.as_ptr();
		let t151 = (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned();
		x43 = i71589c25bcaf786c(l, lid0, t148, arg0, t149, 0u32, t150, t151, t147, &mut x42);
		let t152 = splat(((1i32) as u32));
		let t153 = ceq_r(x43, t152);
		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t153[r]));
		let t155 = splat(if (((arg2.wrapping_add(48u64 as usize) as *const u32).read_unaligned()) != (0u32)) { 1 } else { 0 });
		let t156 = cne_r(t154, t155);
		let mut t157 = [Z; 8];
		let t158 = mvn_r(t156);
		{
			t157 = bsl_r(t156, t152, t157);
		}
		{
			let t159 = splat(((-1i32) as u32));
			t157 = bsl_r(t158, t159, t157);
		}
		x44 = t157;
		let t160 = splat(((0i32) as u32));
		let t161 = cne_r(x43, t160);
		let t162 = and_r(x18, t161);
		let mut t163 = [Z; 8];
		let t164 = mvn_r(t162);
		if any(&t162) {
			let t165 = splat64(0u64);
			let t166 = i20005f66b7a06cd1(l, lid0, t162, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x42, x44, ((0u64) as u64 as usize as *const u8), t26, t165, t26, x19);
			t163 = bsl_r(t162, t166, t163);
		}
		{
			t163 = bsl_r(t164, t26, t163);
		}
		x45 = t163;
		let t167 = cne_r(x43, t160);
		let t168 = and_r(x13, t167);
		let mut t169 = [Z; 8];
		let t170 = mvn_r(t168);
		{
			let t171 = splat(1u32);
			t169 = bsl_r(t168, t171, t169);
		}
		{
			t169 = bsl_r(t170, t26, t169);
		}
		let t172 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t169, x6, x7, arg8);
		let t173 = iota(0u32);
		x46_0 = ld_u32((t172.as_ptr() as *const u8) as *const u8, t173, 8);
		x46_4 = ld_u32((t172.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t174 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t174.as_ptr() as *const u8) as *const u8, t173, 8);
		x47_4 = ld_u32((t174.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t175 = splat(x19);
		let t176 = ceq_r(x44, t175);
		let mut t177 = [Z; 8];
		let t178 = mvn_r(t176);
		{
			t177 = bsl_r(t176, x45, t177);
		}
		{
			t177 = bsl_r(t178, t26, t177);
		}
		let t179 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t177, x6, x7, arg8);
		x48_0 = ld_u32((t179.as_ptr() as *const u8) as *const u8, t173, 8);
		x48_4 = ld_u32((t179.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t180 = cne_r(x43, t160);
		let t181 = and_r(x13, t180);
		let t182 = splat(if ((x29) != (4294967295u32)) { u32::MAX } else { 0 });
		let t183 = and_r(t181, t182);
		{
			let t184 = splat(x29);
			let t185 = add_r(t184, x32);
			let t186 = add_r(t185, x46_0);
			i7849c5cca2f2af3c(l, lid0, t183, x5, t186, 0u32, x42);
			let t187 = splat(x29);
			let t188 = add_r(t187, x32);
			let t189 = add_r(t188, x46_0);
			i8354c0011105e940(l, lid0, t183, x5, t189, x43);
		}
		let t190 = cne_r(x45, t26);
		if any(&t190) {
			let t191: *const u8;
			if ((x28) != (4294967295u32)) {
				let t192 = (bits(&t190).trailing_zeros() as usize).min(31);
				let t193 = words16(x3);
				t191 = { let j = t192; (((t193[32 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8) };
			} else {
				t191 = ((0u64) as u64 as usize as *const u8);
			}
			let t194 = splat(x28);
			let t195 = add_r(t194, x30);
			let t196 = add_r(t195, x47_0);
			let t197 = add_r(x31, x48_0);
			let t198 = i20005f66b7a06cd1(l, lid0, t190, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x42, x44, t191, t196, x4, t197, x19);
		}
		x32 = add_r(x32, x46_4);
		x30 = add_r(x30, x47_4);
		x31 = add_r(x31, x48_4);
		x41 = (x41).wrapping_add(x7);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t199 = ceq_r(t56, t26);
		let t200 = and_r(live, t199);
		{
			let t201 = icfad14f70f956f27(l, lid0, t200, x4, x31);
		}
	}
}

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn iee55da66956f179f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
				let t27 = i0a9f6ba1479cd19e(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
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

/// `delta_instance`.
#[inline(never)]
pub(super) unsafe fn iee8b7f1c84c1c788(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i00ea10e7fafad117(l, lid0, splat(u32::MAX), arg5, x1);
	x4 = t0.wrapping_add((3u64).wrapping_mul(4u64) as usize);
	if ((x2) >= ((x4.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !((((x4.wrapping_add(((((x5).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) <= (x2))) { break; }
		let t1 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	let t2 = splat((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = t2;
	res = x5;
	return res;
}

/// `kctx`.
#[inline(never)]
pub(super) unsafe fn ieea71350138890cb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 16]; 32] {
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
	x1_8 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32((x0b).wrapping_add((44u64) as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 32];
	let t6 = words16(x1_0);
	let t7 = words8(x1_8);
	let t8 = words8(x1_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8)); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_f16_start`.
#[inline(never)]
pub(super) unsafe fn ieeaa495cb2751c60(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ie7d4cedbfdaccd81(l, lid0, live, x0, x1, x2);
	let t1 = add64(x1, splat64(((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t2 = lda_u32(t1, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t0, t2);
	return res;
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn ieec962272e514981(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(((0i64) as u64));
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t9, 64);
		let t11 = i54e62b1a024ac89f(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `rel_get`.
#[inline(always)]
pub(super) unsafe fn ieed4f1a1a8566915(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i602db26529e8b038(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `delta_sort_items`.
#[inline(never)]
pub(super) unsafe fn ief2a7f47b6ddd250(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = lda_u32(t1, live);
	let t3 = clt_r(t2, x2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_r(t5, x2, t4);
	}
	{
		let t7 = [Z; 8];
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `sk_vlen`.
#[inline(never)]
pub(super) unsafe fn ief83681099059989(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
				let mut x0_j: u64 = ((t3[32 + j] as u64) << 32 | t3[j] as u64);
				let t4 = words8(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(((x0_j) >= (128u64))) { break; }
					let t5 = x1_j;
					x1_j = (x1_j).wrapping_add(1u32);
					x0_j = (x0_j).wrapping_shr((7u64) as u32);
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
		// Lanes part: each its own rounds.
		let t8 = ge64(x0, splat64(128u64));
		t0 = and_r(t0, t8);
		if !(any(&t0)) { break; }
		let t9 = x1;
		x1 = sub_r(x1, t0);
		let t10 = and_r(t0, live);
		x0 = shr64(x0, ((7u64) as u32));
	}
	res = x1;
	return res;
}

/// `docs_of_docs_of_inner`.
#[inline(never)]
pub(super) unsafe fn ief8efee97fe49e88(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26 = [[0u8; 24]; 32];
	let mut x27 = [[0u8; 24]; 32];
	let mut x28 = [[0u8; 24]; 32];
	let mut x34 = [[0u8; 64]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x35: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x29, mut x30, mut x33, mut x31_0, mut x31_4] = [[Z; 8]; 9];
	let [mut x16, mut x17, mut x18, mut x22, mut x23, mut x32] = [[Z; 16]; 6];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	let t22 = splat64(((arg0) as usize as u64));
	let t23 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x18, splat(u32::MAX));
	x19 = ((x15_0) as u32);
	x20 = t0;
	x21 = i2a3b7ca4d8c93477(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t25 = splat64(0u64);
	x23 = t25;
	x24 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t26 = splat(x24);
		let t27 = clt_r(t26, x21);
		if !(any(&t27)) { break; }
		x25 = x9.wrapping_add(x24);
		let t28 = iota(x25);
		let t29 = clt_r(t28, x21);
		let mut t30: [uint32x4_t; 8] = t29;
		if any(&t29) {
			let t31 = i1bcaf7f851e93a68(l, lid0, t29, x16, t28);
			let t32 = splat(((0i32) as u32));
			let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t32[r])));
			t30 = bsl_r(t29, t33, t30);
		}
		x29 = t30;
		x30 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		if any(&x29) {
			let t34 = i9633f4d594a76070(l, lid0, x29, arg0, x19, x16, t28, x15_12, (x26.as_mut_ptr() as *const u8), 0u32);
			x30 = bsl_r(x29, t34, x30);
			let t35 = i9633f4d594a76070(l, lid0, x29, arg0, x19, x16, t28, x15_16, (x27.as_mut_ptr() as *const u8), 0u32);
			let t36 = and_r(t35, x30);
			x30 = bsl_r(x29, t36, x30);
			let t37 = i9633f4d594a76070(l, lid0, x29, arg0, x19, x16, t28, x15_20, (x28.as_mut_ptr() as *const u8), 0u32);
			let t38 = and_r(t37, x30);
			x30 = bsl_r(x29, t38, x30);
		}
		let mut t39 = [Z; 8];
		let t40 = mvn_r(x30);
		{
			let t41 = splat(1u32);
			t39 = bsl_r(x30, t41, t39);
		}
		{
			t39 = bsl_r(t40, t0, t39);
		}
		let t42 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t39, x9, x10, arg8);
		let t43 = iota(0u32);
		x31_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t43, 8);
		x31_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t43, 8);
		let t44 = mvn_r(x30);
		let t45 = and_r(x29, t44);
		let mut t46 = [Z; 16];
		let t47 = mvn_r(t45);
		{
			let t48 = cat_w(lo(t28), [Z; 8]);
			t46 = bsl_w(t45, t48, t46);
		}
		{
			let t49 = splat64(9223372036854775807u64);
			t46 = bsl_w(t47, t49, t46);
		}
		x32 = i8778ca5add1051d3(l, lid0, 1u32, t46, x9, x10, arg8);
		let t50 = lt64(x32, x22);
		let mut t51 = [Z; 16];
		let t52 = mvn_r(t50);
		{
			t51 = bsl_w(t50, x32, t51);
		}
		{
			t51 = bsl_w(t52, x22, t51);
		}
		x22 = t51;
		let mut t53 = [Z; 16];
		let t54 = mvn_r(x30);
		if any(&x30) {
			let t55 = ix_on(x30, t43);
			let t56 = ld_u64(((x28.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t55, 24);
			let t57 = splat(8u32);
			let (mut t58xl, mut t58xh, mut t58yl, mut t58yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
			vst1q_u32(t58xl.as_mut_ptr().add(0), t56[0]); vst1q_u32(t58xh.as_mut_ptr().add(0), t56[8]); vst1q_u32(t58yl.as_mut_ptr().add(0), t57[0]); vst1q_u32(t58yh.as_mut_ptr().add(0), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(4), t56[1]); vst1q_u32(t58xh.as_mut_ptr().add(4), t56[9]); vst1q_u32(t58yl.as_mut_ptr().add(4), t57[1]); vst1q_u32(t58yh.as_mut_ptr().add(4), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(8), t56[2]); vst1q_u32(t58xh.as_mut_ptr().add(8), t56[10]); vst1q_u32(t58yl.as_mut_ptr().add(8), t57[2]); vst1q_u32(t58yh.as_mut_ptr().add(8), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(12), t56[3]); vst1q_u32(t58xh.as_mut_ptr().add(12), t56[11]); vst1q_u32(t58yl.as_mut_ptr().add(12), t57[3]); vst1q_u32(t58yh.as_mut_ptr().add(12), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(16), t56[4]); vst1q_u32(t58xh.as_mut_ptr().add(16), t56[12]); vst1q_u32(t58yl.as_mut_ptr().add(16), t57[4]); vst1q_u32(t58yh.as_mut_ptr().add(16), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(20), t56[5]); vst1q_u32(t58xh.as_mut_ptr().add(20), t56[13]); vst1q_u32(t58yl.as_mut_ptr().add(20), t57[5]); vst1q_u32(t58yh.as_mut_ptr().add(20), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(24), t56[6]); vst1q_u32(t58xh.as_mut_ptr().add(24), t56[14]); vst1q_u32(t58yl.as_mut_ptr().add(24), t57[6]); vst1q_u32(t58yh.as_mut_ptr().add(24), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(28), t56[7]); vst1q_u32(t58xh.as_mut_ptr().add(28), t56[15]); vst1q_u32(t58yl.as_mut_ptr().add(28), t57[7]); vst1q_u32(t58yh.as_mut_ptr().add(28), Z);
			for j in 0..32 { let q = (((t58xh[j] as u64) << 32 | t58xl[j] as u64) as u64).checked_div(((t58yh[j] as u64) << 32 | t58yl[j] as u64) as u64).unwrap_or(0) as u64; t58xl[j] = q as u32; t58xh[j] = (q >> 32) as u32; }
			let t59: [uint32x4_t; 8] = [vld1q_u32(t58xl.as_ptr().add(0)), vld1q_u32(t58xl.as_ptr().add(4)), vld1q_u32(t58xl.as_ptr().add(8)), vld1q_u32(t58xl.as_ptr().add(12)), vld1q_u32(t58xl.as_ptr().add(16)), vld1q_u32(t58xl.as_ptr().add(20)), vld1q_u32(t58xl.as_ptr().add(24)), vld1q_u32(t58xl.as_ptr().add(28))];
			let t60: [uint32x4_t; 8] = [vld1q_u32(t58xh.as_ptr().add(0)), vld1q_u32(t58xh.as_ptr().add(4)), vld1q_u32(t58xh.as_ptr().add(8)), vld1q_u32(t58xh.as_ptr().add(12)), vld1q_u32(t58xh.as_ptr().add(16)), vld1q_u32(t58xh.as_ptr().add(20)), vld1q_u32(t58xh.as_ptr().add(24)), vld1q_u32(t58xh.as_ptr().add(28))];
			let t61 = cat_w(t59, t60);
			t53 = bsl_w(x30, t61, t53);
		}
		{
			t53 = bsl_w(t54, t25, t53);
		}
		let t62 = i8778ca5add1051d3(l, lid0, 0u32, t53, x9, x10, arg8);
		x23 = add64(x23, t62);
		if any(&x30) {
			x33 = add_r(x20, x31_0);
			let t63 = words8(x30);
			for j in 0..32 { if t63[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t64 = splat(x15_8);
			let t65 = i660936b70cfa89db(l, lid0, x30, x16, t28, t64);
			let t66 = words8(t43);
			stj_u64(x30, t65, |j| ((x34.as_mut_ptr() as *const u8) as *mut u8).add(t66[j] as usize * 64));
			let t67 = ix_on(x30, t43);
			let t68 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t67, 24);
			let t69 = cat_w(lo(t68), [Z; 8]);
			let t70 = words8(t43);
			stj_u64(x30, t69, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t70[j] as usize * 64));
			let t71 = ix_on(x30, t43);
			let t72 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t71, 24);
			let t73 = cat_w(lo(t72), [Z; 8]);
			let t74 = words8(t43);
			stj_u64(x30, t73, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t74[j] as usize * 64));
			let t75 = ix_on(x30, t43);
			let t76 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t75, 24);
			let t77 = cat_w(lo(t76), [Z; 8]);
			let t78 = words8(t43);
			stj_u64(x30, t77, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t78[j] as usize * 64));
			let t79 = ix_on(x30, t43);
			let t80 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t79, 24);
			let t81 = words8(t43);
			stj_u64(x30, t80, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t81[j] as usize * 64));
			let t82 = ix_on(x30, t43);
			let t83 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t82, 24);
			let t84 = words8(t43);
			stj_u64(x30, t83, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t84[j] as usize * 64));
			let t85 = ix_on(x30, t43);
			let t86 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t85, 24);
			let t87 = words8(t43);
			stj_u64(x30, t86, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t87[j] as usize * 64));
			let t88 = ix_on(x30, t43);
			let t89 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t88, 24);
			let t90 = words8(t43);
			stj_u64(x30, t89, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t90[j] as usize * 64));
			x35 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x35) < (8u32))) { break; }
				let t91 = ix_on(x30, t43);
				let t92 = ld_u64(((x34.as_mut_ptr() as *const u8)).wrapping_add(((((x35) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t91, 64);
				let t93 = splat(8u32);
				let t94 = mul_r(t93, x33);
				let t95 = splat(x35);
				let t96 = add_r(t94, t95);
				let t97 = mul_r(t93, t96);
				let t98 = splat(352u32);
				let t99 = add_r(t98, t97);
				let t100: [uint32x4_t; 8] = lo(t99);
				let t101 = add64(x17, cat_w(t100, [Z; 8]));
				sta_u64(t101, x30, t92);
				let t102 = x35;
				x35 = (x35).wrapping_add(1u32);
			}
			let t103 = splat(3u32);
			let t104 = mul_r(t103, x33);
			let t105 = ix_on(x30, t43);
			let t106 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t105, 24);
			let t107: [uint32x4_t; 8] = lo(t106);
			let t108 = shl64(cat_w(t107, [Z; 8]), ((32u64) as u32));
			let t109 = ix_on(x30, t43);
			let t110 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t109, 24);
			let t111 = orr_r(t108, t110);
			i570362f56da570fd(l, lid0, x30, x18, t104, t111);
			let t112 = mul_r(t103, x33);
			let t113 = splat(1u32);
			let t114 = add_r(t112, t113);
			let t115 = ix_on(x30, t43);
			let t116 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t115, 24);
			let t117: [uint32x4_t; 8] = lo(t116);
			let t118 = shl64(cat_w(t117, [Z; 8]), ((32u64) as u32));
			let t119 = ix_on(x30, t43);
			let t120 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t119, 24);
			let t121 = orr_r(t118, t120);
			i570362f56da570fd(l, lid0, x30, x18, t114, t121);
			let t122 = mul_r(t103, x33);
			let t123 = splat(2u32);
			let t124 = add_r(t122, t123);
			let t125 = ix_on(x30, t43);
			let t126 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t125, 24);
			let t127: [uint32x4_t; 8] = lo(t126);
			let t128 = shl64(cat_w(t127, [Z; 8]), ((32u64) as u32));
			let t129 = orr_r(t128, splat64(320u64));
			i570362f56da570fd(l, lid0, x30, x18, t124, t129);
		}
		x20 = add_r(x20, x31_4);
		x24 = (x24).wrapping_add(x10);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t130 = iota(x9);
		let t131 = cne_r(t130, t0);
		let t132 = and_r(live, t131);
		{
			live = bic_r(live, t132);
		}
		if any(&live) {
			let t133 = ne64(x22, splat64(9223372036854775807u64));
			let t134 = add64(x17, splat64(336u64));
			let t135: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((336u64) as u64 as usize));
			let t136 = ldj_u64(|j| (t135[j] as *const u8) as *const u8);
			let t137 = eq64(t136, splat64(((((9223372036854775808u64) as i64)) as u64)));
			let t138 = and_r(t133, t137);
			let t139 = and_r(live, t138);
			{
				let t140: [uint32x4_t; 8] = lo(x22);
				let t141 = splat(x15_8);
				let t142 = i660936b70cfa89db(l, lid0, t139, x16, t140, t141);
				let t143 = add64(x17, splat64(336u64));
				let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((336u64) as u64 as usize));
				sta_u64(t143, t139, t142);
			}
			ic1b8cb801d310eeb(l, lid0, live, x17, x20);
			let t145 = add64(x17, splat64(344u64));
			let t146: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((344u64) as u64 as usize));
			sta_u64(t145, live, x23);
			let t147 = splat(3u32);
			let t148 = mul_r(t147, x20);
			let t149 = icfad14f70f956f27(l, lid0, live, x18, t148);
		}
	}
}

/// `consolidate_ranges_items_n`.
#[inline(never)]
pub(super) unsafe fn iefd9c105874205b7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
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
		let t17 = splat(8u32);
		let t18 = add_r(t16, t17);
		let t19 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t23 = mul_r(t21, t22);
		let t24: [uint32x4_t; 8];
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words8(t18);
			let t27 = words8(t23);
			let mut t28 = [0u32; 32];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = i2c2ad28c3ac66fa3(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
}

/// `rr_of`.
#[inline(never)]
pub(super) unsafe fn iefe777c103654daa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 16]) -> [[u8; 168]; 32] {
	let mut x6 = [[0u8; 168]; 32];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = add64(x0, x1);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = add64(x2, x3);
	let t4 = words8(t1);
	stj_u64(live, t3, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words8(t1);
	stj_u64(live, x4, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = words8(t1);
	stj_u64(live, x5, |j| (((x6.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize) as *mut u8).add(t6[j] as usize * 168));
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (34u32))) { break; }
		let t7 = add64(x4, splat64((((352u32).wrapping_add((4u32).wrapping_mul(x7))) as u64)));
		let t8 = lda_u32(t7, live);
		let t9 = words8(t1);
		stj_u32(live, t8, |j| ((((x6.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t9[j] as usize * 168));
		let t10 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `delta_touch`.
#[inline(always)]
pub(super) unsafe fn if06e3cdc13152cc3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(live, t0);
	{
		let t2 = splat(x1);
		let t3 = i4495698c5e742f9c(l, lid0, t1, x0, t2);
	}
}

/// `ord_place`.
#[inline(never)]
pub(super) unsafe fn if07311b09b8b922d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [[Z; 8]; 10];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = mul_r(x4, t0);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	x7 = mul_r(t2, x6);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x8 = mul_r(t4, x4);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x5);
	let t7 = add_r(x2, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x1, cat_w(t8, [Z; 8]));
	x9 = lda_u32(t9, live);
	let t10 = sub_r(x5, x8);
	x10 = add_r(x7, t10);
	let t11 = sub_r(x3, x7);
	let t12 = clt_r(t11, x6);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = add_r(x7, x6);
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		// Lanes part: each its own rounds.
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
		let mut t19 = [Z; 8];
		let t20 = ceq_r(x12, x8);
		let t21 = and_r(t17, t20);
		if any(&t21) {
			t19 = orr_r(t19, t21);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r]));
		if any(&t22) {
			x13 = x12;
			let t23 = sub_r(x11, x12);
			let t24 = clt_r(t23, x4);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = add_r(x12, x4);
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !(any(&t29)) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = i08dae652d588835c(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = and_r(t29, t37);
				{
					let t39 = splat(1u32);
					let t40 = add_r(x15, t39);
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = bic_r(t29, t37);
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = sub_r(x13, x12);
			let t43 = add_r(x10, t42);
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = and_r(t17, live);
		let t45 = add_r(x12, x4);
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `ord_place_pass`.
#[inline(never)]
pub(super) unsafe fn if10bfc0771a9670b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, x2, x4, x5);
	x9 = i7576c41317915b29(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x7);
	let t2 = add_r(x8, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x3, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(x1, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = if07311b09b8b922d(l, lid0, live, x0b, x0i, x3, x8, x6, t8, x7);
	let t10 = mul_r(t0, t9);
	let t11 = add_r(x9, t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13 = add64(x3, cat_w(t12, [Z; 8]));
	sta_u32(t13, live, t5);
}

/// `merge_place_items_n`.
#[inline(never)]
pub(super) unsafe fn if18ab10bcd7c904f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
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

