//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `cache_hash`.
pub(super) unsafe fn i5ad490fa7709bac1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words16(x2);
				let mut x2_j: *const u8 = ((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8;
				let t5 = words16(x3);
				let mut x3_j: u64 = (t5[32 + j] as u64) << 32 | t5[j] as u64;
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x1_j) { break; }
					x3_j = x3_j | ((x2_j.wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4_j) as u64) as u32);
					let t6 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t7 = words16(x3);
				t7[j] = x3_j as u32;
				t7[32 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs16(t7);
			}
			break;
		}
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t0 = and_r(t0, t9);
		if !any(&t0) { break; }
		let t10 = add64(x2, splat64((x4 as u64).wrapping_mul(4u64)));
		let t11 = lda_u32(t10, t0);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13 = shl64(cat_w(t12, [Z; 8]), (16u32.wrapping_mul(x4) as u64) as u32);
		let t14 = orr_r(x3, t13);
		x3 = bsl_w(t0, t14, x3);
		let t15 = and_r(t0, live);
		let t16 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t17: [uint32x4_t; 8] = lo(x1);
	let t18 = shl64(cat_w(t17, [Z; 8]), 40u64 as u32);
	let t19: [uint32x4_t; 8] = lo(x0);
	let t20 = eor_r(cat_w(t19, [Z; 8]), t18);
	x5 = mul64(t20, splat64(11400714819323198485u64));
	let t21 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t21);
	let t22 = shr64(x5, 29u64 as u32);
	x5 = eor_r(x5, t22);
	let t23 = shr64(x5, 32u64 as u32);
	res = lo(t23);
	return res;
}

/// `own_live`.
pub(super) unsafe fn i5c5a1e2eddd15514(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = i837c839740c3ed02(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let t2 = if51009644a07d42b(l, lid0, t0, x0, x6);
		let t3 = i00577bfb8f925d2e(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_pass_stmts_items_n`.
pub(super) unsafe fn i5cbe1b3c71e4552f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = id3009ad437822de7(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i194ab0d987a8a6a5(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i17587a25461bf575(l, lid0, live, x7);
	x10 = [Z; 8];
	x11 = 0u32;
	loop {
		let t7 = splat(x11);
		let t8 = clt_r(t7, x9);
		let t9 = and_r(t8, live);
		if !any(&t9) { break; }
		let t10 = add64(x6, splat64(400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64));
		let t11: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		x10 = add_r(x10, t12);
		let t13 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t14 = splat(4u32);
	let t15 = mul_r(t14, x9);
	let t16 = splat(400u32);
	let t17 = add_r(t16, t15);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x6, cat_w(t18, [Z; 8]));
	sta_u32(t19, live, x10);
	res = x9;
	return res;
}

/// `delta_sort_again`.
pub(super) unsafe fn i5ce88742d7990184(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	x3 = lda_u32(t1, live);
	let t2 = cge_r(x3, x2);
	let t3 = and_r(t2, live);
	if any(&t3) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t4 = splat(16u32);
	let t5 = mul_r(t4, x3);
	let t6: [uint32x4_t; 8] = lo(x1);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	sta_u32(t7, live, t5);
	let t8 = splat(4u32);
	let t9 = add_r(x1, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(x0, cat_w(t10, [Z; 8]));
	let t12 = lda_u32(t11, live);
	let t13 = splat(1u32);
	let t14 = eor_r(t12, t13);
	sta_u32(t11, live, t14);
	let t15 = mul_r(t4, x3);
	res = clt_r(t15, x2);
	return res;
}

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn i5d028f4f25f2a72e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ic1bfcf12486fd363(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `state_end`.
pub(super) unsafe fn i5e026348d6f7ab1b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(arg0 as usize as u64);
		let t2 = splat(x1);
		let t3 = if51009644a07d42b(l, lid0, live, t1, t2);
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

/// `intern_hash_items_inner`.
pub(super) unsafe fn i5e4c813b26d7683c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i8f8e3181703f287f(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `kill_place`.
pub(super) unsafe fn i5ee3bc83b8c5f56a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !any(&t17) { break; }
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
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !any(&t29) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = i76359b6e8c467625(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `probe_next`.
pub(super) unsafe fn i5f21ac5516a41319(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let mut t2 = [Z; 8];
		let mut t3 = t0;
		loop {
			let t4 = add64(x0, splat64(104u64));
			let t5 = lda_u32(t4, t3);
			let t6 = add64(x0, splat64(108u64));
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = and_r(t3, t8);
			if !any(&t3) { break; }
			let mut t9 = [Z; 8];
			let t10 = add64(x0, splat64(96u64));
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t3, t13);
			let t16 = bic_r(t3, t13);
			if any(&t15) {
				let t17 = add64(x0, splat64(8u64));
				let t18 = lda_u64(t17, t15);
				let t19 = add64(x0, splat64(100u64));
				let t20 = lda_u32(t19, t15);
				let t21 = add64(x0, splat64(104u64));
				let t22 = lda_u32(t21, t15);
				let t23: [uint32x4_t; 8];
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words16(t18);
					let t26 = words8(t20);
					let t27 = words8(t22);
					let mut t28 = [0u32; 32];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((t25[32 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = i68314f1d514d00fb(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = i68314f1d514d00fb(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = add64(x0, splat64(104u64));
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = add64(x0, splat64(104u64));
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = add_r(t37, t12);
			sta_u32(t36, t3, t39);
			let t40 = add64(x0, splat64(8u64));
			let t41 = add64(t40, splat64(32u64));
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = add64(x0, splat64(8u64));
			let t45 = add64(t44, splat64(36u64));
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = orr_r(t43, t47);
			let t49 = and_r(t3, t48);
			if any(&t49) {
				t9 = orr_r(t9, t49);
			}
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r]));
			if any(&t50) {
				let t51 = add64(x0, splat64(8u64));
				let t52 = add64(x0, splat64(92u64));
				let t53 = lda_u32(t52, t50);
				let t54 = id5c57e3934a0d1aa(l, lid0, t50, t51, x1, t53);
				let t55 = add64(x0, splat64(72u64));
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = and_r(t50, t57);
				if any(&t58) {
					let t59 = add64(x0, splat64(96u64));
					let t60 = lda_u32(t59, t58);
					let t61 = [Z; 8];
					let t62 = ceq_r(t60, t61);
					let t63 = and_r(t58, t62);
					{
						let t64 = add64(x0, splat64(108u64));
						let t65 = lda_u32(t64, t63);
						let t66 = add64(x0, splat64(104u64));
						sta_u32(t66, t63, t65);
					}
					t9 = orr_r(t9, t58);
				}
				let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r]));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = add64(x0, splat64(80u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(80u64 as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = add64(x0, splat64(84u64));
					let t74: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(84u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = add64(x0, splat64(8u64));
					let t77: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(8u64 as u64 as usize));
					let t78 = i9f14b0825b6f15aa(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = and_r(t67, t78);
					{
						res = bsl_r(t79, x1, res);
						live = bic_r(live, t79);
					}
				}
			}
			t3 = and_r(t3, live);
		}
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
		if any(&t80) {
			let t81 = add64(x0, splat64(88u64));
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = and_r(t80, t84);
			{
				res = bsl_r(t85, t83, res);
				live = bic_r(live, t85);
			}
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r]));
			if any(&t86) {
				let t87 = add64(x0, splat64(88u64));
				let t88 = lda_u32(t87, t86);
				i1716d0e2f300efa2(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `merge_count_inner`.
pub(super) unsafe fn i6053d83f58d982e9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [[Z; 8]; 8];
	let [mut x17, mut x16_0] = [[Z; 16]; 2];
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
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(arg0 as usize as u64);
	let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = id3009ad437822de7(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		let t26 = splat(64u32);
		let t27 = mul_r(x13, t26);
		let t28 = splat(x20);
		let t29 = add_r(t27, t28);
		let t30 = iota(x9);
		x21 = add_r(t29, t30);
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = and_r(t33, t31);
		let mut t35 = [Z; 8];
		let t36 = mvn_r(t34);
		{
			let t37 = splat(4u32);
			let t38 = mul_r(t37, x21);
			let t39 = add_r(x16_24, t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41 = add64(x16_0, cat_w(t40, [Z; 8]));
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(0i32 as u32);
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(0i32 as u32);
		let t45 = cne_r(x22, t44);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(t45);
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = ie19aa9177d8b4751(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = x18.wrapping_add(t49);
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r])));
		let mut t51 = [Z; 8];
		let t52 = mvn_r(t50);
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = ie19aa9177d8b4751(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = x19.wrapping_add(t54);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = and_r(live, t56);
		{
			let t58 = splat(4u32);
			let t59 = mul_r(t58, x13);
			let t60 = add_r(x16_28, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x16_0, cat_w(t61, [Z; 8]));
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = mul_r(t58, x13);
			let t65 = add_r(x16_32, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(x16_0, cat_w(t66, [Z; 8]));
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `kept_of`.
pub(super) unsafe fn i606a0cc7a4854371(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: *const u8, x7: [uint32x4_t; 8], x8: [uint32x4_t; 16], x9: [uint32x4_t; 8], x10: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i2aa68c041d34e609(l, lid0, live, arg0, a0, x2, x4);
	x12 = [Z; 8];
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i5f21ac5516a41319(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = and_r(t7, t9);
		if !any(&t7) { break; }
		let mut t10 = [Z; 8];
		let t11 = ia97fc08ff9cf3070(l, lid0, t7, arg0, x1, x13);
		let t12 = mvn_r(t11);
		let t13 = and_r(t7, t12);
		if any(&t13) {
			t10 = orr_r(t10, t13);
		}
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r]));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = add_r(x7, x12);
					let t16 = splat64(arg0 as usize as u64);
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i1e74a478dc854853(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(x6 as usize as u64);
					i43f870b59a4c793c(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = add_r(x7, x12);
				let t23 = splat64(x6 as usize as u64);
				i9cf9a95a46b6e22b(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = and_r(t24, t26);
			let t28 = and_r(t27, t14);
			if any(&t28) {
				let t29 = add_r(x9, x12);
				i05a361ffd1de3e45(l, lid0, t14, x8, t29, x4);
			}
			let t30 = x12;
			x12 = sub_r(x12, t14);
		}
		let t31 = and_r(t7, live);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t34);
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = i5f21ac5516a41319(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `phase_segments`.
pub(super) unsafe fn i618582b6c3eef3bd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	let t7 = splat(12u32);
	x3 = i6a38ceace40a3b1f(l, lid0, live, t2, t7, t4, t6);
	let t8 = [Z; 8];
	let t9 = cgt_r(x2, t8);
	let t10 = and_r(live, t9);
	let mut t11: [uint32x4_t; 8] = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14 = splat(1u32);
		let t15 = sub_r(x2, t14);
		let t16 = splat(4u32);
		let t17 = mul_r(t16, t15);
		let t18 = add_r(x3, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(t13, cat_w(t19, [Z; 8]));
		let t21 = lda_u32(t20, t10);
		let t22 = ix_on(t10, t0);
		let t23 = ld_u64(x1b as *const u8, t22, 64);
		let t24 = mul_r(t16, x2);
		let t25 = add_r(x3, t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27 = add64(t23, cat_w(t26, [Z; 8]));
		let t28 = lda_u32(t27, t10);
		let t29 = ib49d012c004632f4(l, lid0, t10, x0b, x0i, t21, t28);
		let t30 = splat(0i32 as u32);
		let t31 = ceq_r(t29, t30);
		t11 = bsl_r(t10, t31, t11);
	}
	let t32 = and_r(live, t11);
	if any(&t32) {
		let t33 = ix_on(t32, t0);
		let t34 = ld_u64(x1b as *const u8, t33, 64);
		let t35 = ix_on(t32, t0);
		let t36 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t35, 64);
		let t37 = splat(4u32);
		let t38 = mul_r(t37, x2);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = add64(t34, cat_w(t40, [Z; 8]));
		let t42 = splat(0i32 as u32);
		sta_u32(t41, t32, t42);
		live = bic_r(live, t32);
	}
	if any(&live) {
		let t43 = splat(0i32 as u32);
		x4 = t43;
		x5 = x2;
		let mut t44 = live;
		loop {
			let t45 = iota(x0i);
			let t46 = ix_on(t44, t45);
			let t47 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t46, 40);
			let t48 = clt_r(x5, t47);
			let t49 = and_r(t44, t48);
			let mut t50: [uint32x4_t; 8] = t48;
			if any(&t49) {
				let t51 = ceq_r(x5, x2);
				let t52 = bic_r(t49, t51);
				let mut t53: [uint32x4_t; 8] = t51;
				if any(&t52) {
					let t54 = ix_on(t52, t0);
					let t55 = ld_u64(x1b as *const u8, t54, 64);
					let t56 = splat(4u32);
					let t57 = mul_r(t56, x5);
					let t58 = add_r(x3, t57);
					let t59: [uint32x4_t; 8] = lo(t58);
					let t60 = add64(t55, cat_w(t59, [Z; 8]));
					let t61 = lda_u32(t60, t52);
					let t62 = ix_on(t52, t0);
					let t63 = ld_u64(x1b as *const u8, t62, 64);
					let t64 = mul_r(t56, x2);
					let t65 = add_r(x3, t64);
					let t66: [uint32x4_t; 8] = lo(t65);
					let t67 = add64(t63, cat_w(t66, [Z; 8]));
					let t68 = lda_u32(t67, t52);
					let t69 = ib49d012c004632f4(l, lid0, t52, x0b, x0i, t61, t68);
					let t70 = ceq_r(t69, t43);
					t53 = bsl_r(t52, t70, t53);
				}
				t50 = bsl_r(t49, t53, t50);
			}
			t44 = and_r(t44, t50);
			if !any(&t44) { break; }
			let t71 = ix_on(t44, t0);
			let t72 = ld_u64(x1b as *const u8, t71, 64);
			let t73 = splat(4u32);
			let t74 = mul_r(t73, x5);
			let t75 = add_r(x3, t74);
			let t76: [uint32x4_t; 8] = lo(t75);
			let t77 = add64(t72, cat_w(t76, [Z; 8]));
			let t78 = lda_u32(t77, t44);
			let t79 = ib4efe1c3f9fc9bc8(l, lid0, t44, x0b, x0i, t78);
			let t80 = add_r(x4, t79);
			x4 = bsl_r(t44, t80, x4);
			let t81 = and_r(t44, live);
			let t82 = splat(1u32);
			let t83 = add_r(x5, t82);
			let t84 = x5;
			x5 = t83;
		}
		let t85 = splat((-1i32) as u32);
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t85[r])));
		let t87 = splat(1i32 as u32);
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
		let t89 = orr_r(t86, t88);
		let t90 = and_r(live, t89);
		if any(&t90) {
			i650183377dc024df(l, lid0, t90, x1b, x1i, 1u32);
		}
		let t91 = splat((-1i32) as u32);
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t91[r])));
		let mut t93 = [Z; 8];
		let t94 = and_r(live, t92);
		let t95 = bic_r(live, t92);
		{
			let t96 = splat((-1i32) as u32);
			t93 = bsl_r(t94, t96, t93);
		}
		{
			let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
			let mut t98 = [Z; 8];
			let t99 = and_r(t95, t97);
			let t100 = bic_r(t95, t97);
			{
				t98 = bsl_r(t99, t87, t98);
			}
			{
				t98 = bsl_r(t100, x4, t98);
			}
			t93 = bsl_r(t95, t98, t93);
		}
		let t101 = ix_on(live, t0);
		let t102 = ld_u64(x1b as *const u8, t101, 64);
		let t103 = ix_on(live, t0);
		let t104 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t103, 64);
		let t105 = splat(4u32);
		let t106 = mul_r(t105, x2);
		let t107 = add_r(t104, t106);
		let t108: [uint32x4_t; 8] = lo(t107);
		let t109 = add64(t102, cat_w(t108, [Z; 8]));
		sta_u32(t109, live, t93);
	}
}

/// `sk_remove`.
pub(super) unsafe fn i61922cc6fbf75b8f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: [uint32x4_t; 16] = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x4, mut x9, mut x11] = [[Z; 8]; 3];
	let [mut x3, mut x8] = [[Z; 16]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t1 = addrs_w(x0, live);
	let t2 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t3 = lt64(x2_w, t2);
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_w(t5, x2_w, t4);
	}
	{
		let t7 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
		t4 = bsl_w(t6, t7, t4);
	}
	x2_w = t4;
	let t8 = eq64(x2_w, splat64(0u64));
	let t9 = and_r(t8, live);
	if any(&t9) {
		return;
	}
	x3 = i3bf09c95d49d8a04(l, lid0, live, x1);
	x4 = ia4e483e34d7499b3(l, lid0, live, x3);
	x5 = i1ba9de602804e957(l, lid0, live, x3);
	let t10 = sub64(splat64(0u64), x2_w);
	i2ba92bb23cdfd441(l, lid0, live, x0, x3, t10);
	let t11 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t12 = sub64(t11, x2_w);
	sta_u64(x0, live, t12);
	let t13 = add64(x0, splat64(8u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16 = eq64(t15, splat64(2u64));
	let t17 = and_r(t16, live);
	if any(&t17) {
		i0c9b7a04d3062da0(l, lid0, live, x0, x1, x2_w);
	} else {
		let t18 = add64(x0, splat64(8u64));
		let t19: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(1u64));
		let t22 = and_r(t21, live);
		if any(&t22) {
			idfcf6041fcaa1320(l, lid0, live, x0, x1, x2_w);
		} else {
			let t23 = add64(x0, splat64(8u64));
			let t24: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
			let t25 = ldj_u64(|j| (t24[j] as *const u8) as *const u8);
			let t26 = eq64(t25, splat64(0u64));
			let t27 = and_r(t26, live);
			if any(&t27) {
				let t28 = i423494b28258d347(l, lid0, live, x0, x1, x2_w);
				let t29 = ne64(t28, splat64(0i64 as u64));
				let t30 = and_r(t29, live);
				if any(&t30) {
					return;
				}
				x6 = 0u32;
				loop {
					if !(x6 < 256u32) { break; }
					let t31 = add64(x0, splat64(80u64));
					let t32: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t33 = add64(t31, splat64(x6 as u64));
					let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((x6 as u64) as u64 as usize));
					let t35 = splat(0u8 as u32);
					sta_u8(t33, live, t35);
					let t36 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t37 = live;
				loop {
					let t38 = add64(x0, splat64(16u64));
					let t39: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(16u64 as u64 as usize));
					let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
					let t41 = lt64(splat64(x7 as u64), t40);
					t37 = and_r(t37, t41);
					if !any(&t37) { break; }
					let mut t42 = [Z; 8];
					let t43 = add64(x0, splat64(1360u64));
					let t44: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
					let t45 = add64(t43, splat64((x7 as u64).wrapping_mul(16u64)));
					let t46: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
					let t47 = add64(t45, splat64(1u64.wrapping_mul(8u64)));
					let t48: [usize; 32] = core::array::from_fn(|j| t46[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
					let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
					let t50 = ge64s(splat64(0i64 as u64), t49);
					let t51 = and_r(t50, t37);
					if any(&t51) {
						t42 = orr_r(t42, t37);
					}
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t42[r]));
					if any(&t52) {
						let t53 = add64(x0, splat64(1360u64));
						let t54: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
						let t55 = add64(t53, splat64((x7 as u64).wrapping_mul(16u64)));
						let t56: [usize; 32] = core::array::from_fn(|j| t54[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
						let t57 = add64(t55, splat64(0u64.wrapping_mul(8u64)));
						let t58: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
						let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
						x8 = i3bf09c95d49d8a04(l, lid0, t37, t59);
						x9 = ia4e483e34d7499b3(l, lid0, t37, x8);
						x10 = i1ba9de602804e957(l, lid0, t37, x8);
						let t60 = add64(x0, splat64(80u64));
						let t61: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
						let t62: [uint32x4_t; 8] = lo(x9);
						let t63 = add64(t60, cat_w(t62, [Z; 8]));
						let t64 = lda_u8(t63, t37);
						let t65 = splat(x10);
						let t66 = cgt_r(t65, t64);
						let t67 = and_r(t66, t37);
						if any(&t67) {
							let t68 = add64(x0, splat64(80u64));
							let t69: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
							let t70: [uint32x4_t; 8] = lo(x9);
							let t71 = add64(t68, cat_w(t70, [Z; 8]));
							let t72 = splat((x10 as u8) as u32);
							sta_u8(t71, t37, t72);
						}
					}
					let t73 = and_r(t37, live);
					let t74 = x7;
					x7 = x7.wrapping_add(1u32);
				}
			} else {
				x11 = ib50306baa963eac6(l, lid0, live, x4, x5);
				let t75 = add64(x0, splat64(51536u64));
				let t76: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t79 = cat_w(t77, t78);
				let t80 = add64(t75, t79);
				let t81 = lda_u32(t80, live);
				let t82: [uint32x4_t; 8] = lo(x2_w);
				let t83 = cgt_r(t81, t82);
				let mut t84 = [Z; 8];
				let t85 = and_r(live, t83);
				let t86 = bic_r(live, t83);
				{
					let t87 = add64(x0, splat64(51536u64));
					let t88: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
					let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t91 = cat_w(t89, t90);
					let t92 = add64(t87, t91);
					let t93 = lda_u32(t92, t85);
					let t94: [uint32x4_t; 8] = lo(x2_w);
					let t95 = sub_r(t93, t94);
					t84 = bsl_r(t85, t95, t84);
				}
				{
					let t96 = [Z; 8];
					t84 = bsl_r(t86, t96, t84);
				}
				let t97 = add64(x0, splat64(51536u64));
				let t98: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t101 = cat_w(t99, t100);
				let t102 = add64(t97, t101);
				sta_u32(t102, live, t84);
				let t103: u32;
				if ((x5) < (32u32)) {
					t103 = x5;
				} else {
					t103 = 32u32;
				}
				x12 = t103;
				let t104 = add64(x0, splat64(51536u64));
				let t105: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t108 = cat_w(t106, t107);
				let t109 = add64(t104, t108);
				let t110 = lda_u32(t109, live);
				let t111 = [Z; 8];
				let t112 = ceq_r(t110, t111);
				let t113 = add64(x0, splat64(80u64));
				let t114: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
				let t115: [uint32x4_t; 8] = lo(x4);
				let t116 = add64(t113, cat_w(t115, [Z; 8]));
				let t117 = lda_u8(t116, live);
				let t118 = splat(x12);
				let t119 = cge_r(t118, t117);
				let t120 = and_r(t112, t119);
				let t121 = and_r(t120, live);
				if any(&t121) {
					let t122 = i6a93d7b479b03dc1(l, lid0, live, x0, x4);
					let t123 = add64(x0, splat64(80u64));
					let t124: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t125: [uint32x4_t; 8] = lo(x4);
					let t126 = add64(t123, cat_w(t125, [Z; 8]));
					let t127 = splat(t122 as u32);
					sta_u8(t126, live, t127);
				}
			}
		}
	}
}

/// `phase_ixmarks`.
pub(super) unsafe fn i61a4ab9dbc0417b7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [[Z; 8]; 8];
	let mut x9 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	x7 = ibec3ddd9b3b20463(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i6e57cc9e5a5058e3(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = and_r(live, t7);
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x4);
		let t14 = add_r(x3, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t11, cat_w(t15, [Z; 8]));
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t9);
		let t18 = ld_u64(x1b as *const u8, t17, 40);
		let t19 = ix_on(live, t9);
		let t20 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t19, 40);
		let t21 = splat(8u32);
		let t22 = mul_r(t21, x8);
		let t23 = add_r(t20, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(t18, cat_w(t24, [Z; 8]));
		x9 = lda_u64(t25, live);
		let t26 = splat(32u32);
		let t27 = add_r(x7, t26);
		let t28 = i6772e0ee8726ad63(l, lid0, live, x0, t27, 4u32);
		let t29: [uint32x4_t; 8] = lo(x9);
		let t30 = ix_on(live, t0);
		let t31 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t30, 200);
		let t32 = splat(1u32);
		let t33 = sub_r(t31, t32);
		let t34 = and_r(t29, t33);
		let t35 = mul_r(t12, t34);
		let t36 = add_r(t28, t35);
		let t37: [uint32x4_t; 8] = lo(t36);
		let t38 = add64(x0, cat_w(t37, [Z; 8]));
		x10 = lda_u32(t38, live);
		let t39 = shr64(x9, 32u64 as u32);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = splat(!1u32);
		x11 = and_r(t40, t41);
		x12 = x6;
		let mut t42 = live;
		let mut t43 = [Z; 8];
		loop {
			let t44 = cgt_r(x12, x10);
			let t45 = add_r(x12, t21);
			let t46 = cgt_r(t45, x6);
			let t47 = and_r(t44, t46);
			t42 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t42[r], t43[r]), t47[r]));
			if !any(&t42) { break; }
			let mut t48 = [Z; 8];
			let t49 = ix_on(t42, t9);
			let t50 = ld_u64(x1b as *const u8, t49, 40);
			let t51 = ix_on(t42, t0);
			let t52 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t51, 200);
			let t53 = mul_r(x5, t52);
			let t54 = add_r(t53, x12);
			let t55 = sub_r(t54, t32);
			let t56 = mul_r(t12, t55);
			let t57 = add_r(x3, t56);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = add64(t50, cat_w(t58, [Z; 8]));
			x13 = lda_u32(t59, t42);
			let t60 = ix_on(t42, t9);
			let t61 = ld_u64(x1b as *const u8, t60, 40);
			let t62 = ix_on(t42, t9);
			let t63 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t62, 40);
			let t64 = mul_r(t21, x13);
			let t65 = add_r(t63, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(t61, cat_w(t66, [Z; 8]));
			let t68 = lda_u64(t67, t42);
			let t69 = shr64(t68, 32u64 as u32);
			let t70: [uint32x4_t; 8] = lo(t69);
			let t71 = splat(!1u32);
			let t72 = and_r(t70, t71);
			let t73 = cne_r(t72, x11);
			let t74 = and_r(t42, t73);
			if any(&t74) {
				t48 = orr_r(t48, t74);
			}
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]), t48[r]));
			if any(&t75) {
				let t76 = ix_on(t75, t0);
				let t77 = ld_u32(x2b.wrapping_add(184u64 as usize) as *const u8, t76, 200);
				let t78 = ix_on(t75, t0);
				let t79 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t78, 200);
				let mut t80x = [0u32; 32];
				let mut t80y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t80x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t80y.as_mut_ptr().add(4 * r), t79[r]); }
				for j in 0..32 { t80x[j] = (t80x[j] as u32).checked_rem(t80y[j] as u32).unwrap_or(0) as u32; }
				let t81: [uint32x4_t; 8] = [vld1q_u32(t80x.as_ptr().add(0)), vld1q_u32(t80x.as_ptr().add(4)), vld1q_u32(t80x.as_ptr().add(8)), vld1q_u32(t80x.as_ptr().add(12)), vld1q_u32(t80x.as_ptr().add(16)), vld1q_u32(t80x.as_ptr().add(20)), vld1q_u32(t80x.as_ptr().add(24)), vld1q_u32(t80x.as_ptr().add(28))];
				let t82 = ix_on(t75, t0);
				let t83 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t82, 200);
				let mut t84x = [0u32; 32];
				let mut t84y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t84x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t84y.as_mut_ptr().add(4 * r), t83[r]); }
				for j in 0..32 { t84x[j] = (t84x[j] as u32).checked_rem(t84y[j] as u32).unwrap_or(0) as u32; }
				let t85: [uint32x4_t; 8] = [vld1q_u32(t84x.as_ptr().add(0)), vld1q_u32(t84x.as_ptr().add(4)), vld1q_u32(t84x.as_ptr().add(8)), vld1q_u32(t84x.as_ptr().add(12)), vld1q_u32(t84x.as_ptr().add(16)), vld1q_u32(t84x.as_ptr().add(20)), vld1q_u32(t84x.as_ptr().add(24)), vld1q_u32(t84x.as_ptr().add(28))];
				let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
				let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
				let t88 = cat_w(lo(t86), lo(t87));
				let t89 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t88);
				let t90 = cat_w(lo(t89), hi(t89));
				let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r]));
				let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r]));
				let t93 = cat_w(t91, t92);
				let t94 = add64(t90, t93);
				let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
				let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
				let t97 = cat_w(lo(t95), lo(t96));
				let t98 = add64(splat64(x2b.wrapping_add(4u64 as usize) as usize as u64), t97);
				let t99 = cat_w(lo(t98), hi(t98));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r]));
				let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r]));
				let t102 = cat_w(t100, t101);
				let t103 = add64(t99, t102);
				let t104 = lda_u32(t103, t75);
				let t105 = i6c304597eca17867(l, lid0, t75, x0, t77, t81, t85, t94, t104);
				let t106 = and_r(t75, t105);
				{
					let t107 = splat(48u32);
					let t108 = add_r(x7, t107);
					let t109 = i6772e0ee8726ad63(l, lid0, t106, x0, t108, 4u32);
					let t110 = mul_r(t12, x6);
					let t111 = add_r(t109, t110);
					let t112: [uint32x4_t; 8] = lo(t111);
					let t113 = add64(x0, cat_w(t112, [Z; 8]));
					let t114 = lda_u32(t113, t106);
					let t115 = orr_r(t114, t32);
					sta_u32(t113, t106, t115);
				}
				t43 = orr_r(t43, t75);
			}
			let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]));
			let t117 = x12;
			x12 = add_r(x12, t116);
		}
	}
}

/// `merge_sketch_inner`.
pub(super) unsafe fn i62c85f0a8f2f855a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id3009ad437822de7(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = id3009ad437822de7(l, lid0, splat(u32::MAX), t26, t27);
	i52ed5215ad5b21a4(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `k0_pass_place_inner`.
pub(super) unsafe fn i62ef12ebd7d31c7d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x18 = [[0u8; 136]; 32];
	let mut x8: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x17] = [[Z; 8]; 6];
	let [mut x14, mut x15, mut x16] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t1, &mut x7);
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
		let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		x12 = splat(4294967295u32);
		let t11 = x10.as_mut_ptr() as *const u8;
		x13 = i53cd1693f05764f3(l, lid0, live, arg0, arg1, arg2, x9, t11, 0u32, &mut x11);
		let t12 = splat64(arg0 as usize as u64);
		let t13 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i3aa3db96d2048988(l, lid0, live, t12, t13);
		let t14 = addrs_w(x14, live);
		x15 = i8341069dd44d25e4(l, lid0, live, arg0, arg2);
		let t15 = addrs_w(x15, live);
		let t16 = splat64(arg0 as usize as u64);
		let t17 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i3aa3db96d2048988(l, lid0, live, t16, t17);
		let t18 = addrs_w(x16, live);
		x17 = i17587a25461bf575(l, lid0, live, x15);
		let t19 = words8(live);
		for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t20 = words8(live);
		for j in 0..32 { if t20[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t21 = iota(0u32);
		let t22 = words8(t21);
		stj_u32(live, t0, |j| ((x18.as_mut_ptr() as *const u8) as *mut u8).add(t22[j] as usize * 136));
		let t23 = words8(live);
		for j in 0..32 { if t23[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t24 = words8(t21);
		stj_u32(live, t0, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t24[j] as usize * 136));
		let t25 = words8(live);
		for j in 0..32 { if t25[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t26 = splat64(0u64);
		let t27 = words8(t21);
		stj_u64(live, t26, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t27[j] as usize * 136));
		let t28 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t29 = words8(t21);
		stj_u8(live, t28, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t29[j] as usize * 136));
		let t30 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t31 = words8(t21);
		stj_u32(live, t30, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t31[j] as usize * 136));
		x19 = 0u32;
		loop {
			if !(x19 < 8u32) { break; }
			let t32 = i59c243a4c5a3bb09(l, lid0, live, x17);
			let t33 = splat(8u32);
			let t34 = mul_r(t33, x9);
			let t35 = splat(x19);
			let t36 = add_r(t34, t35);
			let t37 = splat(4u32);
			let t38 = mul_r(t37, t36);
			let t39 = add_r(t32, t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41 = add64(x14, cat_w(t40, [Z; 8]));
			let t42 = lda_u32(t41, live);
			let t43 = words8(t21);
			stj_u32(live, t42, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t43[j] as usize * 136));
			let t44: u32 = (arg1.wrapping_add((4u32.wrapping_add(x19) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t45 = splat64(arg0 as usize as u64);
			let t46 = splat(t44);
			let t47 = i3aa3db96d2048988(l, lid0, live, t45, t46);
			let t48 = words8(t21);
			stj_u64(live, t47, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x19 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t48[j] as usize * 136));
			let t49 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t50 = x10.as_mut_ptr() as *const u8;
		let t51 = x18.as_mut_ptr() as *const u8;
		let t52 = idba0e9366de6c1c2(l, lid0, live, t50, 0u32, t51, 0u32, x13, &mut x12);
	}
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i63385846c05ae678(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8) -> [uint32x4_t; 16] {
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
		let t0 = ifce6a98ea1ced818(l, lid0, x1, x8);
		x1 = i15a07e0c18c6f519(l, lid0, x0, x1, t0);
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
			    (arg8.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: [uint32x4_t; 8] = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = ie67720e8fa58ae66(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `layer_part_rows`.
pub(super) unsafe fn i63c78e195a0aa5bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 8]; 32] {
	let [mut x3, mut x2_0, mut x2_4] = [[Z; 8]; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	x2_0 = t0;
	x2_4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t2, 4160);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t3, 4160);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t4, 4160);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = and_r(t7, live);
	if any(&t8) {
		let mut t9 = [[0u8; 8]; 32];
		let t10 = words8(x2_0);
		let t11 = words8(x2_4);
		for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		for j in 0..32 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = if40f2a8125b1217b(l, lid0, live, x0b, x0i, x1);
	let t12 = ceq_r(x3, t6);
	let t13 = and_r(live, t12);
	if any(&t13) {
		x2_4 = bsl_r(t13, x2_0, x2_4);
		let mut t14 = [[0u8; 8]; 32];
		let t15 = words8(x2_0);
		let t16 = words8(x2_4);
		for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t15[j]); (t14[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words8(t13);
		for j in 0..32 { if t17[j] != 0 { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = bic_r(live, t13);
	}
	if any(&live) {
		let t18 = ix_on(live, t1);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t18, 4160);
		let t20 = ix_on(live, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22 = splat(4u32);
		let t23 = i24ece5afc9166e0f(l, lid0, live, t21, x3, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		x2_0 = add_r(t19, t24);
		let t25 = ix_on(live, t1);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 4160);
		let t27 = splat(2u32);
		let t28 = i24ece5afc9166e0f(l, lid0, live, t26, x3, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		x2_4 = add_r(x2_0, t29);
		let mut t30 = [[0u8; 8]; 32];
		let t31 = words8(x2_0);
		let t32 = words8(x2_4);
		for j in 0..32 { (t30[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t31[j]); (t30[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t32[j]); }
		let t33 = words8(live);
		for j in 0..32 { if t33[j] != 0 { res[j] = (((t30.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = bic_r(live, live);
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn i63d433cc4eac0e79(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i274c481408e68746(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i24ece5afc9166e0f(l, lid0, live, t4, x1, x2);
	return res;
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn i63eeac31e1feb2a6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [[Z; 8]; 2];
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
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = id3009ad437822de7(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = id3009ad437822de7(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = id3009ad437822de7(l, lid0, splat(u32::MAX), t22, t23);
	ia7914ff2eecbdf7b(l, lid0, arg0, arg2, 1i32 != 0, t18, t21, t24, x9, x10, arg8, arg8_x7);
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i650183377dc024df(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = [Z; 8];
	let t5 = splat(x1);
	let t6 = ic51a751169a437d5(l, lid0, live, t3, t4, t5);
}

/// `syms_n`.
#[inline]
pub(super) unsafe fn i6519470a6d5c511b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `delta_set_grid`.
pub(super) unsafe fn i6527d2cd9d76a5a9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(31);
		let t3 = words8(x2);
		t1 = { let j = t2; t3[j] };
	} else {
		let t4 = splat(32u32);
		let t5 = add_r(x2, t4);
		let t6 = splat(1u32);
		let t7 = sub_r(t5, t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-5)));
		let t9 = (bits(&live).trailing_zeros() as usize).min(31);
		let t10 = words8(t8);
		t1 = { let j = t9; t10[j] };
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `rel_create`.
pub(super) unsafe fn i654d9d53dd8e7042(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = add_r(x4, t0);
	let t2 = splat(776u32);
	let t3 = mul_r(t1, t2);
	let t4 = splat(256u32);
	x7 = add_r(t4, t3);
	let t5 = splat(64u32);
	x8 = i92cca15f55f027e8(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, t6, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = and_r(t10, live);
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = add_r(x8, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = [Z; 8];
		let t18 = add_r(x8, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = add_r(x8, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = [Z; 8];
		let t27 = and_r(live, t25);
		let t28 = bic_r(live, t25);
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535)));
		let t30: [uint32x4_t; 8] = lo(x8);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = add64(t31, splat64(16u64));
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = [Z; 8];
		let t35 = and_r(live, t33);
		let t36 = bic_r(live, t33);
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = add_r(x8, t37);
		let t39: [uint32x4_t; 8] = lo(t38);
		let t40 = add64(x0, cat_w(t39, [Z; 8]));
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = add_r(x8, t41);
		let t43 = add_r(x8, t4);
		let t44 = i05f5b4209411b6f6(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(t45[r]));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(t45[r]));
		let t48 = cat_w(t46, t47);
		let t49 = add64(splat64(x3b as usize as u64), t48);
		let t50 = cat_w(lo(t49), hi(t49));
		if32a6dfe7a8f5db0(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = add_r(x8, t51);
		let t53 = add_r(x8, t4);
		let t54 = mul_r(x4, t2);
		let t55 = add_r(t53, t54);
		i499d22d86f10ce9d(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn i6647f3e844f1f1f6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 128);
	i190b117db48276b6(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 128);
	res = i24ece5afc9166e0f(l, lid0, live, t4, x1, x2);
	return res;
}

/// `delta_work`.
pub(super) unsafe fn i6699aebfe7a95d43(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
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
		let t15: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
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

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i66c1434f306ce26d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `span_at`.
pub(super) unsafe fn i6772e0ee8726ad63(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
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

/// `cache_commit_commit_items_n`.
#[inline]
pub(super) unsafe fn i67fdcf30d2eab948(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i68314f1d514d00fb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x16, mut x25] = [[Z; 8]; 5];
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [[Z; 16]; 14];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = 0u64;
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x0, splat64(x4.wrapping_add(112u64)));
	x7 = lda_u32(t1, live);
	x8 = sx64(x7);
	x9 = x4.wrapping_add(112u64);
	x10 = x9 & 18446744073709551608u64;
	x11 = mul64(x8, splat64(8u64));
	x12 = add64(splat64(x10), x11);
	x13 = cat_w(lo(x5), [Z; 8]);
	x14 = mul64(x13, splat64(120u64));
	x15 = add64(x12, x14);
	let t2 = add64(x15, splat64(40u64));
	let t3 = add64(x0, t2);
	x16 = lda_u32(t3, live);
	x17 = sx64(x16);
	x18 = add64(x15, splat64(40u64));
	x19 = and_r(x18, splat64(18446744073709551612u64));
	x20 = mul64(x17, splat64(4u64));
	x21 = add64(x19, x20);
	x22 = cat_w(lo(x6), [Z; 8]);
	x23 = mul64(x22, splat64(4u64));
	x24 = add64(x21, x23);
	let t4 = add64(x0, x24);
	x25 = lda_u32(t4, live);
	res = x25;
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i68e6939da381c09b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ieb6d3a8d5de32425(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = and_r(t0, t1);
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn i6a38ceace40a3b1f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	let t4 = lda_u32(t3, live);
	let t5 = [Z; 8];
	let t6 = cne_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	{
		t7 = bsl_r(t8, x3, t7);
	}
	{
		t7 = bsl_r(t9, x2, t7);
	}
	res = t7;
	return res;
}

/// `merge_open_inner`.
pub(super) unsafe fn i6a6a598c2c4edff6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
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
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id3009ad437822de7(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	i0aeae9aad65ce3a9(l, lid0, t22.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = mvn_r(t27);
	let mut t29: [uint32x4_t; 8] = t27;
	if any(&t28) {
		let t30 = i560f8a67448c17b2(l, lid0, t28, t22.as_ptr() as *const u8, 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = bic_r(live, t29);
	}
	if any(&live) {
		let t31 = splat64(arg0 as usize as u64);
		let t32 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = id3009ad437822de7(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = iab5d927c3ba020ce(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = ib0396d47fde2d2b9(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = mul_r(t38, t39);
		let t41 = if446697f461d4b94(l, lid0, live, t33, t35, t40);
		i1a4eb139973b3b21(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 2u32, arg5);
		let t42 = ic1bcbe92aa148037(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i854196951a5837b0(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			i18aa142c8b894293(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `sk_register`.
pub(super) unsafe fn i6a93d7b479b03dc1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		let t1 = add64(x0, splat64(51536u64));
		let t2 = splat(32u32);
		let t3 = mul_r(x1, t2);
		let t4 = splat(x2);
		let t5 = add_r(t3, t4);
		let t6 = splat(1u32);
		let t7 = sub_r(t5, t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t7[r]));
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t7[r]));
		let t10 = cat_w(t8, t9);
		let t11 = add64(t1, t10);
		let t12 = lda_u32(t11, live);
		let t13 = [Z; 8];
		let t14 = cgt_r(t12, t13);
		let t15 = and_r(t14, live);
		if any(&t15) {
			res = x2 as u8;
			return res;
		}
		let t16 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `rr_first`.
pub(super) unsafe fn i6aac2da58406e423(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(32u64));
	res = iffdcbc508123358a(l, lid0, live, t1, t2, x1);
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
pub(super) unsafe fn i6ad52cdc02ee5961(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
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

/// `sk_decode_in`.
pub(super) unsafe fn i6af05320d45dfd1c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: bool) -> [uint32x4_t; 8] {
	let mut x5 = [[0u8; 24]; 32];
	let mut x16 = [[0u8; 24]; 32];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u64 = 0;
	let mut x17: u64 = 0;
	let mut x19: u64 = 0;
	let mut x22: u64 = 0;
	let mut x6 = [Z; 8];
	let [mut x9, mut x12, mut x14, mut x15, mut x18, mut x20, mut x21, mut x23] = [[Z; 16]; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, x1, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words8(t1);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t3[j] as usize * 24));
	let t4 = words8(t1);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t4[j] as usize * 24));
	let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t6 = words8(t1);
	stj_u8(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t6[j] as usize * 24));
	let t7 = ib13bbd315701ff0b(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t8 = splat(1u32);
	let t9 = cne_r(t7, t8);
	let t10 = and_r(t9, live);
	if any(&t10) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x6 = ib13bbd315701ff0b(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	i0b832ba3c10f7279(l, lid0, live, x0);
	let t11 = ice679be720a752cd(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	sta_u64(x0, live, t11);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t12 = ib13bbd315701ff0b(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t13 = add64(x0, splat64(80u64));
		let t14 = add64(t13, splat64(x7 as u64));
		sta_u8(t14, live, t12);
		let t15 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t16 = ice679be720a752cd(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t17 = i26fdd32d1b28d816(l, lid0, live, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(x0, splat64(336u64));
		let t20 = add64(t19, splat64((x8 as u64).wrapping_mul(4u64)));
		sta_u32(t20, live, t18);
		let t21 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = ice679be720a752cd(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t22 = ix_on(live, t1);
	let t23 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t22, 24);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t23[r]));
	let t25 = and_r(t24, live);
	if any(&t25) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t26 = [Z; 8];
	let t27 = ceq_r(x6, t26);
	let t28 = and_r(t27, live);
	if any(&t28) {
		let t29 = lt64(splat64(64u64), x9);
		let t30 = and_r(t29, live);
		if any(&t30) {
			res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			return res;
		}
		x10 = 0u32;
		loop {
			let t31 = lt64(splat64(x10 as u64), x9);
			let t32 = and_r(t31, live);
			if !any(&t32) { break; }
			let t33 = ice679be720a752cd(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t34 = i26fdd32d1b28d816(l, lid0, live, t33);
			let t35 = add64(x0, splat64(1360u64));
			let t36 = add64(t35, splat64((x10 as u64).wrapping_mul(16u64)));
			let t37 = add64(t36, splat64(0u64.wrapping_mul(8u64)));
			sta_u64(t37, live, t34);
			let t38 = ice679be720a752cd(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t39 = add64(x0, splat64(1360u64));
			let t40 = add64(t39, splat64((x10 as u64).wrapping_mul(16u64)));
			let t41 = add64(t40, splat64(1u64.wrapping_mul(8u64)));
			sta_u64(t41, live, t38);
			let t42 = add64(x0, splat64(16u64));
			let t43 = splat64(x10.wrapping_add(1u32) as u64);
			sta_u64(t42, live, t43);
			let t44 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		let t45 = ceq_r(x6, t8);
		let t46 = and_r(t45, live);
		if any(&t46) {
			let t47 = ice679be720a752cd(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t48 = i26fdd32d1b28d816(l, lid0, live, t47);
			let t49 = add64(x0, splat64(24u64));
			sta_u64(t49, live, t48);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					let t50 = add64(x0, splat64(2384u64));
					let t51 = add64(t50, splat64((x11 as u64).wrapping_mul(4u64)));
					sta_u32(t51, live, t26);
					let t52 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			let t53 = add64(x0, splat64(40u64));
			let t54 = splat64(0u64);
			sta_u64(t53, live, t54);
			let t55 = add64(x0, splat64(32u64));
			sta_u64(t55, live, t54);
			x12 = t54;
			x13 = 0u64;
			let mut t56 = live;
			loop {
				let t57 = lt64(splat64(x13), x9);
				t56 = and_r(t56, t57);
				if !any(&t56) { break; }
				x14 = ice679be720a752cd(l, lid0, t56, x5.as_mut_ptr() as *const u8, 0u32);
				x12 = add64(x12, x14);
				let t58 = eq64(x14, splat64(0u64));
				let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 > 0u64 { u32::MAX } else { 0 }), t58[r]));
				let t60 = ge64(x12, splat64(4096u64));
				let t61 = orr_r(t59, t60);
				let t62 = and_r(t61, t56);
				if any(&t62) {
					let t63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t63, res);
					live = bic_r(live, t56);
				}
				let t64 = and_r(t56, live);
				if any(&t64) {
					x15 = ice679be720a752cd(l, lid0, t56, x5.as_mut_ptr() as *const u8, 0u32);
					let t65: [uint32x4_t; 8] = lo(x15);
					let t66 = add64(x0, splat64(2384u64));
					let t67 = mul64(x12, splat64(4u64));
					let t68 = add64(t66, t67);
					sta_u32(t68, t56, t65);
					let t69 = add64(x0, splat64(32u64));
					let t70 = lda_u64(t69, t56);
					let t71 = t70;
					let t72 = add64(t70, splat64(1u64));
					sta_u64(t69, t56, t72);
					let t73 = add64(x0, splat64(40u64));
					let t74 = lda_u64(t73, t56);
					let t75 = mul64(x15, x15);
					let t76 = add64(t74, t75);
					sta_u64(t73, t56, t76);
				}
				let t77 = and_r(t56, live);
				let t78 = x13;
				x13 = x13.wrapping_add(1u64);
				t56 = and_r(t56, live);
			}
			if any(&live) {
				let t79 = add64(x0, splat64(8u64));
				let t80 = splat64(1u64);
				sta_u64(t79, live, t80);
				let t81 = add64(x0, splat64(16u64));
				let t82 = splat64(18446744073709551615u64);
				sta_u64(t81, live, t82);
			}
		} else {
			let t83 = splat(2u32);
			let t84 = ceq_r(x6, t83);
			let t85 = and_r(t84, live);
			if any(&t85) {
				let t86 = words8(live);
				for j in 0..32 { if t86[j] != 0 { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t87 = live;
				loop {
					let t88 = lt64(splat64(x17), x9);
					t87 = and_r(t87, t88);
					if !any(&t87) { break; }
					x18 = ice679be720a752cd(l, lid0, t87, x5.as_mut_ptr() as *const u8, 0u32);
					let t89 = ice679be720a752cd(l, lid0, t87, x5.as_mut_ptr() as *const u8, 0u32);
					let t90 = id36c3e61f89a3aa1(l, lid0, t87, x18);
					let t91 = mvn_r(t90);
					let t92 = and_r(t91, t87);
					if any(&t92) {
						let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t87, t93, res);
						live = bic_r(live, t87);
					}
					let t94 = and_r(t87, live);
					let t95 = x17;
					x17 = x17.wrapping_add(1u64);
					t87 = and_r(t87, live);
				}
				if any(&live) {
					let t96 = lt64(splat64(1024u64), x9);
					let t97 = ix_on(live, t1);
					let t98 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t97, 24);
					let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t98[r]));
					let t100 = orr_r(t96, t99);
					let t101 = and_r(t100, live);
					if any(&t101) {
						let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t102, res);
						return res;
					}
					id312883e2c2eff39(l, lid0, live, x0);
					x19 = 0u64;
					loop {
						let t103 = lt64(splat64(x19), x9);
						let t104 = and_r(t103, live);
						if !any(&t104) { break; }
						x20 = ice679be720a752cd(l, lid0, live, x16.as_mut_ptr() as *const u8, 0u32);
						let t105 = ice679be720a752cd(l, lid0, live, x16.as_mut_ptr() as *const u8, 0u32);
						iecbbfb99eacc73b5(l, lid0, live, x0, x20, t105);
						let t106 = x19;
						x19 = x19.wrapping_add(1u64);
					}
				}
			} else {
				let t107 = splat(3u32);
				let t108 = ceq_r(x6, t107);
				let t109 = and_r(t108, live);
				if any(&t109) {
					if !(x4) {
						i1e1c18e6c6bcae73(l, lid0, live, x0);
					}
					x21 = splat64(0u64);
					x22 = 0u64;
					let mut t110 = live;
					loop {
						let t111 = lt64(splat64(x22), x9);
						t110 = and_r(t110, t111);
						if !any(&t110) { break; }
						x23 = ice679be720a752cd(l, lid0, t110, x5.as_mut_ptr() as *const u8, 0u32);
						x21 = add64(x21, x23);
						let t112 = eq64(x23, splat64(0u64));
						let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x22 > 0u64 { u32::MAX } else { 0 }), t112[r]));
						let t114 = ge64(x21, splat64(8192u64));
						let t115 = orr_r(t113, t114);
						let t116 = and_r(t115, t110);
						if any(&t116) {
							let t117 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t110, t117, res);
							live = bic_r(live, t110);
						}
						let t118 = and_r(t110, live);
						if any(&t118) {
							let t119 = ice679be720a752cd(l, lid0, t110, x5.as_mut_ptr() as *const u8, 0u32);
							let t120: [uint32x4_t; 8] = lo(t119);
							let t121 = add64(x0, splat64(51536u64));
							let t122 = mul64(x21, splat64(4u64));
							let t123 = add64(t121, t122);
							sta_u32(t123, t110, t120);
						}
						let t124 = and_r(t110, live);
						let t125 = x22;
						x22 = x22.wrapping_add(1u64);
						t110 = and_r(t110, live);
					}
					if any(&live) {
						let t126 = add64(x0, splat64(8u64));
						let t127 = splat64(3u64);
						sta_u64(t126, live, t127);
						let t128 = add64(x0, splat64(16u64));
						let t129 = splat64(18446744073709551615u64);
						sta_u64(t128, live, t129);
					}
				} else {
					let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t130, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t131 = ix_on(live, t1);
		let t132 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t131, 24);
		let t133 = ix_on(live, t1);
		let t134 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t133, 24);
		let t135 = ceq_r(t134, x3);
		let t136 = tst_r(t132, t132);
		let t137 = and_r(t136, t135);
		res = bsl_r(live, t137, res);
		return res;
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn i6b9511ad03272fe4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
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
		let t3 = i0b071a6115a4409a(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t8, t0);
		if any(&t9) {
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t0, t10);
			let t13 = bic_r(t0, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t0, t11, res);
			live = bic_r(live, t0);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		return res;
	}
	res
}

/// `merge_segments_items_n`.
pub(super) unsafe fn i6bafa2db6fe15c4d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id3009ad437822de7(l, lid0, live, t3, t4);
	let t6 = if603fa5a2cbdef92(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	res = x6_36;
	return res;
}

/// `change_rows_change_inner`.
pub(super) unsafe fn i6bd1c83d8fa49d55(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [[Z; 8]; 2];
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
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = id3009ad437822de7(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = id3009ad437822de7(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(0u64);
	ia7914ff2eecbdf7b(l, lid0, arg0, arg2, 0i32 != 0, t18, t21, t22, x9, x10, arg8, arg8_x7);
}

/// `own_same`.
pub(super) unsafe fn i6c304597eca17867(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x5);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = add64(x4, splat64((x6 as u64).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, t0);
		let t5 = ic97564159a1e90f2(l, lid0, t0, x0, x1, x2, t4);
		let t6 = add64(x4, splat64((x6 as u64).wrapping_mul(4u64)));
		let t7 = lda_u32(t6, t0);
		let t8 = ic97564159a1e90f2(l, lid0, t0, x0, x1, x3, t7);
		let t9 = ne64(t5, t8);
		let t10 = and_r(t0, t9);
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t0, live);
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = bic_r(live, live);
	}
	res
}

/// `atom_hash`.
pub(super) unsafe fn i6c394b70b3f29a51(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
		let t5 = ie96371191be9633e(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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
				let t27 = i7e6161964ad8fb6b(l, lid0, t26, x1, x2);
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
		let t34 = i7e6161964ad8fb6b(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = i7e6161964ad8fb6b(l, lid0, live, x1, t35);
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn i6c4b24d61d9b5840(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [[Z; 8]; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [[Z; 16]; 17];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = [Z; 8];
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = add64(x0, splat64(x5.wrapping_add(144u64)));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r]));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		let mut t7 = t6;
		let mut t8 = [Z; 8];
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r]));
			if !any(&t7) { break; }
			let mut t10 = [Z; 8];
			let t11 = add64(x10, splat64(8u64));
			let t12 = add64(x0, t11);
			x17 = lda_u32(t12, t7);
			let t13 = add64(x10, splat64(144u64));
			let t14 = add64(x0, t13);
			x13 = lda_u64(t14, t7);
			let t15 = clt_r(x6, x17);
			x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r]));
			let t16 = ne64(x13, splat64(0u64));
			x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r]));
			let t17 = and_r(x18, x19);
			x20 = core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(255)));
			let t18 = cne_r(x20, t4);
			let t19 = and_r(t7, t18);
			if any(&t19) {
				let t20 = add64(x10, splat64(4u64));
				let t21 = add64(x0, t20);
				x21 = lda_u32(t21, t19);
				let t22 = splat(64u32);
				x22 = and_r(x21, t22);
				let t23 = cne_r(x22, t0);
				let mut t24 = [Z; 16];
				let t25 = and_r(t19, t23);
				let t26 = bic_r(t19, t23);
				{
					let t27 = splat64(x8);
					t24 = bsl_w(t25, t27, t24);
				}
				{
					t24 = bsl_w(t26, x10, t24);
				}
				x23 = t24;
				x24 = add64(x23, x13);
				let t28 = add64(x10, splat64(152u64));
				let t29 = add64(x0, t28);
				x25 = lda_u64(t29, t19);
				let t30 = add64(x10, splat64(160u64));
				let t31 = add64(x0, t30);
				x26 = lda_u32(t31, t19);
				let t32 = ne64(x25, splat64(0u64));
				x27 = core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r]));
				let t33 = clt_r(x6, x26);
				x28 = core::array::from_fn(|r| vshrq_n_u32::<31>(t33[r]));
				let t34 = and_r(x27, x28);
				x29 = core::array::from_fn(|r| vandq_u32(t34[r], vdupq_n_u32(255)));
				x30 = add64(x10, x25);
				let t35 = cne_r(x29, t4);
				let mut t36 = [Z; 16];
				let t37 = and_r(t19, t35);
				let t38 = bic_r(t19, t35);
				{
					t36 = bsl_w(t37, x30, t36);
				}
				{
					t36 = bsl_w(t38, x24, t36);
				}
				x31 = t36;
				x32 = x31;
				x10 = bsl_w(t19, x32, x10);
				t10 = orr_r(t10, t19);
			}
			let t39 = bic_r(t7, t18);
			if any(&t39) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_w(t39, x33, x11);
				x12 = bsl_r(t39, x34, x12);
				t8 = orr_r(t8, t39);
			}
		}
		x35 = sub_r(x6, x12);
		x36 = add64(x11, splat64(40u64));
		x37 = i0ccf81cc43f3143a(l, lid0, t6, x0, x36, x35, x7);
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t40 = bic_r(live, t5);
	if any(&t40) {
		let t41 = add64(x0, splat64(x5.wrapping_add(8u64)));
		x39 = lda_u32(t41, t40);
		x40 = sub_r(x6, x39);
		x41 = x5.wrapping_add(40u64);
		let t42 = splat64(x41);
		x42 = i0ccf81cc43f3143a(l, lid0, t40, x0, t42, x40, x7);
		x43 = x42;
		x9 = bsl_w(t40, x43, x9);
	}
	res = x9;
	return res;
}

/// `rr_string`.
pub(super) unsafe fn i6cc27bb5b2914981(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [[Z; 8]; 4];
	let [mut x3_0, mut x4_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i06523a4850bdb9dd(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i5a83a96efe612c39(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = sub_r(x3_12, x3_8);
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = orr_r(t8, t11);
	let t13: [uint32x4_t; 8] = lo(x3_8);
	let t14 = add64(x3_0, cat_w(t13, [Z; 8]));
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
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
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = bic_r(live, t26);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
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
		x4_16 = 1i32 != 0;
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
		let t37 = splat(x4_17 as u32);
		let t38 = words8(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words8(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words8(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 32];
		let t44 = words16(x4_0);
		let t45 = words8(x4_8);
		let t46 = words8(x4_12);
		for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[32 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = ib0de14a1d33581d2(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t47, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_relation`.
pub(super) unsafe fn i6d3c206988d70abb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i0c4f6cf5bafe883b(l, lid0, live, &mut (*x0), x1, 7u32);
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
		let t6 = ic0967718bb04cf66(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = bic_r(live, live);
	}
	res
}

/// `ix_of`.
pub(super) unsafe fn i6ddc94641ac60ef4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let mut x2 = [[0u8; 200]; 32];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = ifbe08c4a43bfefb1(l, lid0, live, x0b, x0i);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i4e4e6f6e3f5f1a18(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words8(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = if77a290e38ab83ec(l, lid0, live, x1, t6);
	let t8 = words8(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = add_r(t10, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x1, cat_w(t13, [Z; 8]));
	let t15 = lda_u32(t14, live);
	let t16 = words8(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words8(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t3);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t20, 200);
		let t22 = ix_on(t19, t3);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t22, 200);
		let t24 = clt_r(t21, t23);
		t19 = and_r(t19, t24);
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = mul_r(t26, t27);
		let t29 = words8(t3);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

