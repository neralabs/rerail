//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn i929408d079e86633(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let t3 = bits(&t2);
		if t3 != 0 {
		    let j = 31 - t3.leading_zeros() as usize;
		    (x1 as *mut u32).write_unaligned(words8(x0)[j]);
		}
		let t4 = splat(1u32);
		res = bsl_r(t2, t4, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t5 = splat(2048u32);
		let t6 = clt_r(x0, t5);
		let t7 = and_r(live, t6);
		if any(&t7) {
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
			let t9 = splat(192u32);
			let t10 = orr_r(t9, t8);
			let t11 = splat(63u32);
			let t12 = and_r(x0, t11);
			let t13 = orr_r(t0, t12);
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32((8u32 & 31) as i32)));
			let t15 = orr_r(t10, t14);
			let t16 = bits(&t7);
			if t16 != 0 {
			    let j = 31 - t16.leading_zeros() as usize;
			    (x1 as *mut u32).write_unaligned(words8(t15)[j]);
			}
			let t17 = splat(2u32);
			res = bsl_r(t7, t17, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t18 = splat(65536u32);
			let t19 = clt_r(x0, t18);
			let t20 = and_r(live, t19);
			if any(&t20) {
				let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t22 = splat(224u32);
				let t23 = orr_r(t22, t21);
				let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t25 = splat(63u32);
				let t26 = and_r(t24, t25);
				let t27 = orr_r(t0, t26);
				let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t29 = orr_r(t23, t28);
				let t30 = and_r(x0, t25);
				let t31 = orr_r(t0, t30);
				let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t33 = orr_r(t29, t32);
				let t34 = bits(&t20);
				if t34 != 0 {
				    let j = 31 - t34.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t33)[j]);
				}
				let t35 = splat(3u32);
				res = bsl_r(t20, t35, res);
				live = bic_r(live, t20);
			}
			if any(&live) {
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32))));
				let t37 = splat(240u32);
				let t38 = orr_r(t37, t36);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t40 = splat(63u32);
				let t41 = and_r(t39, t40);
				let t42 = orr_r(t0, t41);
				let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t44 = orr_r(t38, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t46 = and_r(t45, t40);
				let t47 = orr_r(t0, t46);
				let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t49 = orr_r(t44, t48);
				let t50 = and_r(x0, t40);
				let t51 = orr_r(t0, t50);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((24u32 & 31) as i32)));
				let t53 = orr_r(t49, t52);
				let t54 = bits(&live);
				if t54 != 0 {
				    let j = 31 - t54.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t53)[j]);
				}
				let t55 = splat(4u32);
				res = bsl_r(live, t55, res);
				live = bic_r(live, live);
			}
		}
	}
	res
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

/// `phase_ixoffs`.
#[inline(never)]
pub(super) unsafe fn i93b4a04e8e57a6a3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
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
	x7 = if3d2942da3dcd8b5(l, lid0, live, x0, x2b, x2i, x5);
	let t10 = i9da03b702350a9f6(l, lid0, live, x0, x2b, x2i, x5);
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
		let t62 = ie820b1b77c50be08(l, lid0, live, x0, t61, 4u32);
		let t63 = splat(4u32);
		let t64 = mul_r(t63, x6);
		let t65 = add_r(t62, t64);
		let t66: [uint32x4_t; 8] = lo(t65);
		let t67 = add64(x0, cat_w(t66, [Z; 8]));
		sta_u32(t67, live, x8);
	}
}

/// `merge_sort_inner`.
#[inline(never)]
pub(super) unsafe fn i93cb2965899715a7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16] = [[Z; 8]; 3];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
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
		let t10 = ic1a159f529d64ab2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i98ee053a308c1eb4(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t21, t22);
		let t23 = addrs_w(x12, live);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ic3ebf002afc5f71a(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t25, x9);
		let t27 = splat(4u32);
		let t28 = mul_r(t27, t26);
		let t29 = add_r(x11_16, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x11_0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x9);
	}
}

/// `consolidate_digests_inner`.
#[inline(never)]
pub(super) unsafe fn i93d365bdf5f72537(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = ic1a159f529d64ab2(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i7607da738565e078(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i78ad720d6cd5c0eb(l, lid0, splat(u32::MAX), t28, t29, t33);
	ic5abe23d6538f342(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_pscan_inner`.
#[inline(never)]
pub(super) unsafe fn i941411cc0133bd34(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = idf3d83862567450d(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ia80f21088587b443(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = ia80f21088587b443(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i7dceeecfd324d02c(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i78ad720d6cd5c0eb(l, lid0, splat(u32::MAX), t28, t29, t33);
	i411857ae59b4ec10(l, lid0, t22.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	iac89ba13b78abf0e(l, lid0, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `stat_items`.
#[inline(never)]
pub(super) unsafe fn i944fd9d5a3b9a4b2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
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

/// `delta_set_grid`.
#[inline(never)]
pub(super) unsafe fn i946c266680bdb192(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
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

/// `src_place_pass`.
#[inline(never)]
pub(super) unsafe fn i95e79c5e1697337e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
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
	let t8 = add64(x1, splat64(x2 as u64));
	let t9 = lda_u32(t8, live);
	let t10 = i99cd635a1c662329(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `phase_ixplace`.
#[inline(never)]
pub(super) unsafe fn i963476708b4732e0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 4];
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
	x7 = if3d2942da3dcd8b5(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i9da03b702350a9f6(l, lid0, live, x0, x2b, x2i, x5);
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
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x2b.wrapping_add(192u64 as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 32];
		let mut t21y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
		for j in 0..32 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: [uint32x4_t; 8] = [vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4)), vld1q_u32(t21x.as_ptr().add(8)), vld1q_u32(t21x.as_ptr().add(12)), vld1q_u32(t21x.as_ptr().add(16)), vld1q_u32(t21x.as_ptr().add(20)), vld1q_u32(t21x.as_ptr().add(24)), vld1q_u32(t21x.as_ptr().add(28))];
		let t23 = add_r(t18, t22);
		let t24 = splat(40u32);
		let t25 = add_r(x7, t24);
		let t26 = ie820b1b77c50be08(l, lid0, live, x0, t25, 4u32);
		let t27 = mul_r(t12, x6);
		let t28 = add_r(t26, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		let t30 = add64(x0, cat_w(t29, [Z; 8]));
		sta_u32(t30, live, t23);
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t9);
		let t34 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36 = mul_r(t35, x8);
		let t37 = add_r(t34, t36);
		let t38: [uint32x4_t; 8] = lo(t37);
		let t39 = add64(t32, cat_w(t38, [Z; 8]));
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, 32u64 as u32);
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43 = splat(!1u32);
		let t44 = and_r(t42, t43);
		let t45 = splat(48u32);
		let t46 = add_r(x7, t45);
		let t47 = ie820b1b77c50be08(l, lid0, live, x0, t46, 4u32);
		let t48 = mul_r(t12, x6);
		let t49 = add_r(t47, t48);
		let t50: [uint32x4_t; 8] = lo(t49);
		let t51 = add64(x0, cat_w(t50, [Z; 8]));
		sta_u32(t51, live, t44);
	}
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn i967c0f9fb4c69b5d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i2b707b05b9bc4895(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = id98c1ebc14e880b5(l, lid0, live, x0, x3);
		x4 = i618f78a7f1ddf70f(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !any(&t5) { break; }
			let t7 = i82077382454d6ac7(l, lid0, t5, x0, x5);
			let t8 = i093f0ad9ba056d1f(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = and_r(t5, t8);
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = bic_r(live, t9);
			}
			let t11 = and_r(t5, live);
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = and_r(t5, live);
			t5 = and_r(t5, live);
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `layer_part`.
#[inline(never)]
pub(super) unsafe fn i9706a68a936fcf95(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 4160);
	x2 = i37fe9192d745a96a(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 4160);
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
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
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
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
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

/// `clif_rel_get`.
#[inline(never)]
pub(super) unsafe fn i97737303c8819697(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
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
		x37 = iff8a8f45e39fa8e7(l, lid0, t6, x0, x36, x35, x7);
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
		x42 = iff8a8f45e39fa8e7(l, lid0, t40, x0, t42, x40, x7);
		x43 = x42;
		x9 = bsl_w(t40, x43, x9);
	}
	res = x9;
	return res;
}

/// `k0_term`.
#[inline(never)]
pub(super) unsafe fn i97c5d8d15b5322e1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = iac67238e39bcd2b6(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		loop {
			let t3 = words8(t2);
			for j in 0..32 { if t3[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t4 = iota(0u32);
			let t5 = words8(t4);
			stj_u64(t2, (*x0)[21], |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 24));
			let t6 = cat_w(lo(x2), [Z; 8]);
			let t7 = words8(t4);
			stj_u64(t2, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 24));
			let t8 = i530d8a85a5625b49(l, lid0, t2, &mut (*x0), x2);
			let t9 = words8(t4);
			stj_u64(t2, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t9[j] as usize * 24));
			let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(24)));
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(24)));
			let t12 = cat_w(lo(t10), lo(t11));
			let t13 = add64(splat64((x6.as_mut_ptr() as *const u8) as usize as u64), t12);
			let t14 = cat_w(lo(t13), hi(t13));
			i7699cd3d2b62b791(l, lid0, t2, x1b, x1i, 3u32, t14);
			if !(0i32 != 0) { break; }
		}
	}
	let t15 = bic_r(live, t1);
	if any(&t15) {
		let t16 = splat(46u32);
		let t17 = ceq_r(x4, t16);
		let t18 = and_r(t15, t17);
		if any(&t18) {
			let t19 = ib741084c7e9df412(l, lid0, t18, &mut (*x0), x2);
			let t20 = [Z; 8];
			let t21 = ceq_r(t19, t20);
			let t22 = and_r(t18, t21);
			if any(&t22) {
				let mut t23 = t22;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t23, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t23, t20, res);
					live = bic_r(live, t23);
					t23 = and_r(t23, live);
					if any(&t23) {
						let t24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t23 = and_r(t23, t24);
					}
					if !any(&t23) { break; }
				}
			}
			let t25 = and_r(t18, live);
			if any(&t25) {
				loop {
					let t26 = words8(t25);
					for j in 0..32 { if t26[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t27 = iota(0u32);
					let t28 = words8(t27);
					stj_u64(t25, (*x0)[21], |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t28[j] as usize * 24));
					let t29 = cat_w(lo(x2), [Z; 8]);
					let t30 = words8(t27);
					stj_u64(t25, t29, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t30[j] as usize * 24));
					let t31 = ib741084c7e9df412(l, lid0, t25, &mut (*x0), x2);
					let t32 = cat_w(lo(t31), [Z; 8]);
					let t33 = words8(t27);
					stj_u64(t25, t32, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t33[j] as usize * 24));
					let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t27[r], vdupq_n_u32(24)));
					let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t27[r], vdupq_n_u32(24)));
					let t36 = cat_w(lo(t34), lo(t35));
					let t37 = add64(splat64((x7.as_mut_ptr() as *const u8) as usize as u64), t36);
					let t38 = cat_w(lo(t37), hi(t37));
					i7699cd3d2b62b791(l, lid0, t25, x1b, x1i, 4u32, t38);
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t39 = bic_r(t15, t17);
		if any(&t39) {
			let t40 = splat(44u32);
			let t41 = ceq_r(x4, t40);
			let t42 = and_r(t39, t41);
			if any(&t42) {
				let t43 = icbc6abb2c7d401c6(l, lid0, t42, &mut (*x0), x2, &mut x5);
				let t44 = mvn_r(t43);
				let t45 = and_r(t42, t44);
				if any(&t45) {
					let mut t46 = t45;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t46, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t47 = splat(1u32);
						res = bsl_r(t46, t47, res);
						live = bic_r(live, t46);
						t46 = and_r(t46, live);
						if any(&t46) {
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t46 = and_r(t46, t48);
						}
						if !any(&t46) { break; }
					}
				}
				let t49 = and_r(t42, live);
				if any(&t49) {
					loop {
						let t50 = words8(t49);
						for j in 0..32 { if t50[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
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
						let t59 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t58);
						let t60 = cat_w(lo(t59), hi(t59));
						i7699cd3d2b62b791(l, lid0, t49, x1b, x1i, 5u32, t60);
						if !(0i32 != 0) { break; }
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
						for j in 0..32 { if t65[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t66 = iota(0u32);
						let t67 = words8(t66);
						stj_u64(t64, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t67[j] as usize * 16));
						let t68 = cat_w(lo(x2), [Z; 8]);
						let t69 = words8(t66);
						stj_u64(t64, t68, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t69[j] as usize * 16));
						let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t66[r]));
						let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t66[r]));
						let t72 = cat_w(t70, t71);
						let t73 = add64(splat64((x9.as_mut_ptr() as *const u8) as usize as u64), t72);
						let t74 = cat_w(lo(t73), hi(t73));
						i7699cd3d2b62b791(l, lid0, t64, x1b, x1i, 6u32, t74);
						if !(0i32 != 0) { break; }
					}
				}
				let t75 = bic_r(t61, t63);
				if any(&t75) {
					let mut t76 = t75;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t76, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t77 = splat(2u32);
						res = bsl_r(t76, t77, res);
						live = bic_r(live, t76);
						t76 = and_r(t76, live);
						if any(&t76) {
							let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t76 = and_r(t76, t78);
						}
						if !any(&t76) { break; }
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

/// `consolidate_pscan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i981a0a02e891b678(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ie472d385f784aee2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i981e296eb9ca17db(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = ic7eca053d9ffb2a5(l, lid0, live, x0, x1, x2);
	let t1 = i82077382454d6ac7(l, lid0, live, x0, t0);
	res = i1b3563d1c740f171(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `phase_seal`.
#[inline(never)]
pub(super) unsafe fn i98bfe4f0f1d8f671(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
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
	let t24 = and_r(live, t23);
	{
		live = bic_r(live, t24);
	}
	if any(&live) {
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
			let t44 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 40);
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
					let t55 = splat64((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
					let t56 = splat(t51[j]);
					let t57 = splat64((t52[32 + j] as u64) << 32 | t52[j] as u64);
					let t58 = ic759a8da0e2d9a35(l, lid0, splat(u32::MAX), t55, t56, t57);
					t53[j] = vgetq_lane_u32::<0>(t58[0]);
					t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
				}
				t48 = regs16(t53);
			} else {
				t48 = ic759a8da0e2d9a35(l, lid0, t38, t42, t44, t47);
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
}

/// `sk_zigzag`.
#[inline(always)]
pub(super) unsafe fn i98d36738a8d8554a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = eor_r(t0, t1);
	return res;
}

/// `work_of`.
#[inline(never)]
pub(super) unsafe fn i98ee053a308c1eb4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [[Z; 8]; 14];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = splat(552u32);
	let t1 = i7e082e86125f443e(l, lid0, live, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	x2_0 = add64(x0, cat_w(t2, [Z; 8]));
	let t3 = addrs_w(x2_0, live);
	x2_8 = x1;
	let t4 = splat(64u32);
	let t5 = add_r(x1, t4);
	let t6 = splat(1u32);
	let t7 = sub_r(t5, t6);
	x2_12 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6)));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat(4u32);
	let t9 = mul_r(t8, x1);
	let t10 = add_r(x3, t9);
	x3 = i7e082e86125f443e(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = mul_r(t8, x1);
	let t12 = add_r(x3, t11);
	x3 = i7e082e86125f443e(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = mul_r(t8, x1);
	let t14 = add_r(x3, t13);
	x3 = i7e082e86125f443e(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = add_r(x2_12, t6);
	let t16 = mul_r(t8, t15);
	let t17 = add_r(x3, t16);
	x3 = i7e082e86125f443e(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = add_r(x2_12, t6);
	let t19 = mul_r(t8, t18);
	let t20 = add_r(x3, t19);
	x3 = i7e082e86125f443e(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = mul_r(t8, x1);
	let t22 = add_r(x3, t21);
	x3 = i7e082e86125f443e(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = mul_r(t8, x1);
	let t24 = add_r(x3, t23);
	x3 = i7e082e86125f443e(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = mul_r(t8, x1);
	let t26 = add_r(x3, t25);
	x3 = i7e082e86125f443e(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = add_r(x1, t6);
	let t28 = mul_r(t8, t27);
	let t29 = add_r(x3, t28);
	x3 = i7e082e86125f443e(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = mul_r(t8, x1);
	let t31 = add_r(x3, t30);
	x3 = i7e082e86125f443e(l, lid0, live, t31);
	x2_56 = x3;
	let mut t32 = [[0u8; 64]; 32];
	let t33 = words16(x2_0);
	let t34 = words8(x2_8);
	let t35 = words8(x2_12);
	let t36 = words8(x2_16);
	let t37 = words8(x2_20);
	let t38 = words8(x2_24);
	let t39 = words8(x2_28);
	let t40 = words8(x2_32);
	let t41 = words8(x2_36);
	let t42 = words8(x2_40);
	let t43 = words8(x2_44);
	let t44 = words8(x2_48);
	let t45 = words8(x2_52);
	let t46 = words8(x2_56);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t33[32 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t46[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `sk_page_add`.
#[inline(never)]
pub(super) unsafe fn i98fe92dfe15cb438(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) -> bool {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = iddfb8d58ea0104a1(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = add64(x0, splat64(2384u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), [Z; 8]);
	let t9 = eq64(x4, splat64(0u64));
	let t10 = and_r(t9, live);
	if any(&t10) {
		let t11 = add64(x0, splat64(32u64));
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = add64(t12, splat64(1u64));
		sta_u64(t11, live, t14);
	}
	let t15 = add64(x0, splat64(40u64));
	let t16 = lda_u64(t15, live);
	let t17 = mul64(splat64(2u64), x4);
	let t18 = mul64(t17, splat64(x2));
	let t19 = add64(t18, splat64(x2.wrapping_mul(x2)));
	let t20 = add64(t16, t19);
	sta_u64(t15, live, t20);
	let t21 = add64(x0, splat64(2384u64));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t24 = cat_w(t22, t23);
	let t25 = add64(t21, t24);
	let t26 = lda_u32(t25, live);
	let t27 = splat(x2 as u32);
	let t28 = add_r(t26, t27);
	sta_u32(t25, live, t28);
	res = 1i32 != 0;
	return res;
}

/// `merge_pscan_items_n`.
#[inline(never)]
pub(super) unsafe fn i9946449fec0aecfe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn i9992f637c7d8a425(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	x8 = i5d08ca41c921edbb(l, lid0, live, arg5, x2, x7, t5);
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
		let t44 = i896e9f0a5f99fba1(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(t45[r]));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(t45[r]));
		let t48 = cat_w(t46, t47);
		let t49 = add64(splat64(x3b as usize as u64), t48);
		let t50 = cat_w(lo(t49), hi(t49));
		ie3030d7edea4f94c(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = add_r(x8, t51);
		let t53 = add_r(x8, t4);
		let t54 = mul_r(x4, t2);
		let t55 = add_r(t53, t54);
		icaaff665bc9ed00d(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `src_place`.
#[inline(never)]
pub(super) unsafe fn i99cd635a1c662329(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
				let t37 = i464a66eaec18ea24(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `own_live`.
#[inline(never)]
pub(super) unsafe fn i9b3869e010a8eeb7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = i345ac5b59f02b86a(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let t2 = id98c1ebc14e880b5(l, lid0, t0, x0, x6);
		let t3 = idba2ae007eae9950(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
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

/// `k0_pass_docs_inner`.
#[inline(never)]
pub(super) unsafe fn i9ba8de38906be1e1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x22, mut x24, mut x25] = [[Z; 8]; 6];
	let [mut x15, mut x16, mut x17] = [[Z; 16]; 3];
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
	x15 = ia80f21088587b443(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = ibc33ca054547fb87(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	let t23 = i3ca098e3b64bf091(l, lid0, splat(u32::MAX), x18);
	let t24 = cat_w(lo(t23), [Z; 8]);
	let t25 = iae516e720b855b45(l, lid0, splat(u32::MAX), arg5, 2u32, t24);
	if !(t25) {
		return;
	}
	let t26 = ceq_r(x13, t0);
	let t27 = iota(x9);
	let t28 = ceq_r(t27, t0);
	let t29 = and_r(t26, t28);
	if any(&t29) {
		let t30 = splat64(arg0 as usize as u64);
		let t31 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = ia80f21088587b443(l, lid0, t29, t30, t31);
		let t33 = i215c4c27d5178dbd(l, lid0, t29, t32);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t34 = i5c34085571e1f6ec(l, lid0, t29, x17);
			let t35 = splat(3u32);
			let t36 = sub_r(t34, t35);
			let t37 = splat(x20);
			let t38 = add_r(t36, t37);
			let t39 = i0dc5b2f76eaae707(l, lid0, t29, x17, t38);
			let t40 = i431d8c9b44e87199(l, lid0, t29, t39.as_ptr() as *const u8, 0u32);
			x22 = ib66eae1df8d8b5f9(l, lid0, t29, t33.as_ptr() as *const u8, 0u32, t39.as_ptr() as *const u8, 0u32, t40);
			let t41 = splat(4294967295u32);
			let t42 = ceq_r(x22, t41);
			let mut t43 = [Z; 8];
			let t44 = and_r(t29, t42);
			let t45 = bic_r(t29, t42);
			{
				t43 = bsl_r(t44, t0, t43);
			}
			{
				t43 = bsl_r(t45, x22, t43);
			}
			let t46 = add64(x15, splat64(384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64));
			let t47: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
			sta_u32(t46, t29, t43);
			let t48 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t49 = i85f3b3c772456681(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = ifb29137c93a1c04d(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t50 = live;
	loop {
		let t51 = iota(x26);
		let t52 = clt_r(t51, x25);
		t50 = and_r(t50, t52);
		if !any(&t50) { break; }
		let t53 = iota(0u32);
		let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(168)));
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(168)));
		let t56 = cat_w(lo(t54), lo(t55));
		let t57 = add64(splat64((t49.as_ptr() as *const u8) as usize as u64), t56);
		let t58 = cat_w(lo(t57), hi(t57));
		let t59 = ieb4b311b818146b3(l, lid0, t50, t58, t51);
		let mut t60 = [Z; 8];
		let t61 = and_r(t50, t59);
		let t62 = bic_r(t50, t59);
		{
			let t63 = splat(1u32);
			t60 = bsl_r(t61, t63, t60);
		}
		{
			t60 = bsl_r(t62, t0, t60);
		}
		let t64 = add_r(x24, t60);
		x24 = bsl_r(t50, t64, x24);
		let t65 = and_r(t50, live);
		x26 = x26.wrapping_add(x10);
	}
	let t66 = ia79d546f711e5d39(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t66);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t67 = ceq_r(t27, t0);
		let t68 = and_r(live, t67);
		{
			let t69 = splat(4u32);
			let t70 = mul_r(t69, x13);
			let t71 = splat(400u32);
			let t72 = add_r(t71, t70);
			let t73: [uint32x4_t; 8] = lo(t72);
			let t74 = add64(x15, cat_w(t73, [Z; 8]));
			sta_u32(t74, t68, x24);
		}
	}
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

/// `k0_pass_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i9c58231f07af3efe(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = id525c2bf9a71d58b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_t_hop`.
#[inline(never)]
pub(super) unsafe fn i9c62d254b1a3755d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = iea075fc73dd7856a(l, lid0, live, t0, t2);
	let t4 = add64(x1, splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t5 = lda_u32(t4, live);
	let t6 = ic66877c3eb8a5d9c(l, lid0, live, t3, t5);
	let t7 = add_r(x2, t1);
	res = iea075fc73dd7856a(l, lid0, live, t6, t7);
	return res;
}

/// `refuse`.
#[inline(always)]
pub(super) unsafe fn i9c637eb5dd040d11(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = [Z; 8];
	let t5 = splat(x1);
	let t6 = i7e1de8f0e2e5e9bd(l, lid0, live, t3, t4, t5);
}

/// `clif_f16_ld`.
#[inline(always)]
pub(super) unsafe fn i9c65404face42682(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i34e33efbab325384(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `consolidate_ranks_items_n`.
#[inline(never)]
pub(super) unsafe fn i9cdd6c58a506f563(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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
		let t18 = add64(t17, splat64(20u64));
		let t19 = lda_u32(t18, t14);
		let t20 = i8f5c2dc3a8947b95(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = i2c2ad28c3ac66fa3(l, lid0, t14, t19, t20);
		let t22 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25 = i700a268a2eaa4296(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t26 = mul_r(t24, t25);
		let t27: [uint32x4_t; 8];
		let t28 = bits(&t14);
		if t28.count_ones() <= 2 {
			let t29 = words8(t21);
			let t30 = words8(t26);
			let mut t31 = [0u32; 32];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = splat(t29[j]);
				let t34 = splat(t30[j]);
				let t35 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t33, t34);
				t31[j] = vgetq_lane_u32::<0>(t35[0]);
			}
			t27 = regs8(t31);
		} else {
			t27 = i2c2ad28c3ac66fa3(l, lid0, t14, t21, t26);
		}
		t12 = bsl_r(t14, t27, t12);
	}
	res = t12;
	return res;
}

/// `sk_ranks_made`.
#[inline(never)]
pub(super) unsafe fn i9d305223bc518521(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = splat(x1);
		let t1 = i07e78e6e6ffc0e7c(l, lid0, live, x0, t0);
		let t2 = add64(x0, splat64(80u64));
		let t3 = add64(t2, splat64(x1 as u64));
		let t4 = splat(t1 as u32);
		sta_u8(t3, live, t4);
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t6 = add64(x0, splat64(8u64));
	let t7 = splat64(3u64);
	sta_u64(t6, live, t7);
	let t8 = add64(x0, splat64(16u64));
	let t9 = splat64(18446744073709551615u64);
	sta_u64(t8, live, t9);
}

/// `drop_part`.
#[inline(never)]
pub(super) unsafe fn i9d601b5d3c1b2aaa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: i32) -> [uint32x4_t; 8] {
	let mut x6: [[uint32x4_t; 8]; 65] = [[Z; 8]; 65];
	let mut x7: [[uint32x4_t; 8]; 65] = [[Z; 8]; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [[Z; 8]; 5];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x8 = [Z; 8];
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i0ce4b221cd30a9af(l, lid0, live, x0b.wrapping_add((x9 as u64).wrapping_mul(64u64) as usize), x0i, x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = and_r(t7, t8);
		if !any(&t7) { break; }
		let mut t9 = [Z; 8];
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = and_r(t7, t13);
			let mut t15: [uint32x4_t; 8] = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = bic_r(t14, t16);
				let mut t18: [uint32x4_t; 8] = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20 = iota(x0i);
					let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160)));
					let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160)));
					let t23 = cat_w(lo(t21), lo(t22));
					let t24 = add64(splat64(x0b as usize as u64), t23);
					let t25 = cat_w(lo(t24), hi(t24));
					let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
					let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
					let t28 = cat_w(t26, t27);
					let t29 = add64(t25, t28);
					let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t32 = cat_w(t30, t31);
					let t33: [u32; 32] = words8(t17);
					let t34: [u32; 32] = core::array::from_fn(|j| if t33[j] != 0 { let e = words8(lo(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs8(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t34[j] as usize * 32 + j)));
					let t36 = idcbf43dad4947ae1(l, lid0, t17, x0b.wrapping_add((x12 as u64).wrapping_mul(64u64) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = and_r(t7, t15);
			{
				let t38 = splat(x12);
				x11 = bsl_r(t37, t38, x11);
			}
			let t39 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t40 = ceq_r(x11, t10);
		let t41 = and_r(t7, t40);
		{
			res = bsl_r(t41, x8, res);
			live = bic_r(live, t41);
		}
		let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r]));
		if any(&t42) {
			let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
			let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
			let t45 = cat_w(t43, t44);
			let t46: [u32; 32] = words8(t42);
			let t47: [u32; 32] = core::array::from_fn(|j| if t46[j] != 0 { let e = words8(lo(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs8(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t47[j] as usize * 32 + j)));
			let t49 = t48;
			let t50 = splat(1u32);
			let t51 = add_r(t48, t50);
			let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
			let t54 = cat_w(t52, t53);
			let t55: [u32; 32] = words8(t42);
			let t56: [u32; 32] = core::array::from_fn(|j| if t55[j] != 0 { let e = words8(lo(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 32] = words8(t42);
			let t58 = words8(t51);
			for j in 0..32 { if t57[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t56[j] as usize * 32 + h * 32 + j) = t58[h * 32 + j]; } } }
			x13 = t49;
			let t59 = i6365ee4544a4894f(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = and_r(t42, t59);
			if any(&t60) {
				t9 = orr_r(t9, t60);
			}
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r]));
			if any(&t61) {
				let t62 = ne64(x3, splat64(0u64));
				let t63 = and_r(t62, t61);
				if any(&t63) {
					x14 = 0u32;
					let mut t64 = t61;
					loop {
						let t65 = iota(x0i);
						let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160)));
						let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160)));
						let t68 = cat_w(lo(t66), lo(t67));
						let t69 = add64(splat64(x0b as usize as u64), t68);
						let t70 = cat_w(lo(t69), hi(t69));
						let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
						let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
						let t73 = cat_w(t71, t72);
						let t74 = add64(t70, t73);
						let t75 = add64(t74, splat64(44u64));
						let t76 = lda_u32(t75, t64);
						let t77 = splat(x14);
						let t78 = clt_r(t77, t76);
						t64 = and_r(t64, t78);
						if !any(&t64) { break; }
						let t79 = add_r(x4, x8);
						let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160)));
						let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160)));
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = add64(splat64(x0b as usize as u64), t82);
						let t84 = cat_w(lo(t83), hi(t83));
						let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
						let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
						let t87 = cat_w(t85, t86);
						let t88 = add64(t84, t87);
						let t89 = splat(x14);
						let t90 = id1e83762397676af(l, lid0, t64, t88, x13, t89);
						i2f74fb015bce0545(l, lid0, t64, x3, t79, x14, t90);
						let t91 = and_r(t64, live);
						let t92 = x14;
						x14 = x14.wrapping_add(1u32);
					}
					let t93 = add_r(x4, x8);
					let t94 = splat(x5 as u32);
					i8354c0011105e940(l, lid0, t61, x3, t93, t94);
				}
				let t95 = x8;
				x8 = sub_r(x8, t61);
			}
		}
		let t96 = and_r(t7, live);
		t7 = and_r(t7, live);
	}
	res
}

/// `ukl_atomic_add`.
#[inline(always)]
pub(super) unsafe fn i9d8f037473e56516(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `ix_ordered`.
#[inline(never)]
pub(super) unsafe fn i9da03b702350a9f6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = if3d2942da3dcd8b5(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = add_r(t0, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6 = [Z; 8];
	res = cne_r(t5, t6);
	return res;
}

/// `change_rows_change_items_inner`.
#[inline(never)]
pub(super) unsafe fn i9ed8672318953173(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i2c3a5325d44b9233(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `sk_few_remove`.
#[inline(never)]
pub(super) unsafe fn i9f176798245c8a82(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = add64(x0, splat64(16u64));
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = and_r(t0, t3);
		if !any(&t0) { break; }
		let mut t4 = [Z; 8];
		let t5 = add64(x0, splat64(1360u64));
		let t6 = add64(t5, splat64((x3 as u64).wrapping_mul(16u64)));
		let t7 = add64(t6, splat64(0u64.wrapping_mul(8u64)));
		let t8 = lda_u64(t7, t0);
		let t9 = ne64(t8, x1);
		let t10 = and_r(t9, t0);
		if any(&t10) {
			t4 = orr_r(t4, t0);
		}
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r]));
		if any(&t11) {
			let t12 = add64(x0, splat64(1360u64));
			let t13 = add64(t12, splat64((x3 as u64).wrapping_mul(16u64)));
			let t14 = add64(t13, splat64(1u64.wrapping_mul(8u64)));
			let t15 = lda_u64(t14, t0);
			let t16 = ge64s(splat64(0i64 as u64), t15);
			let t17 = and_r(t16, t0);
			if any(&t17) {
				let t18 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t0, t18, res);
				live = bic_r(live, t0);
			}
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r]));
			if any(&t19) {
				let t20 = add64(x0, splat64(1360u64));
				let t21 = add64(t20, splat64((x3 as u64).wrapping_mul(16u64)));
				let t22 = add64(t21, splat64(1u64.wrapping_mul(8u64)));
				let t23 = lda_u64(t22, t0);
				let t24 = sub64(t23, x2);
				let t25 = lt64s(splat64(0i64 as u64), t24);
				let mut t26 = [Z; 16];
				let t27 = and_r(t0, t25);
				let t28 = bic_r(t0, t25);
				{
					let t29 = add64(x0, splat64(1360u64));
					let t30 = add64(t29, splat64((x3 as u64).wrapping_mul(16u64)));
					let t31 = add64(t30, splat64(1u64.wrapping_mul(8u64)));
					let t32 = lda_u64(t31, t27);
					let t33 = sub64(t32, x2);
					t26 = bsl_w(t27, t33, t26);
				}
				{
					let t34 = splat64(0i64 as u64);
					t26 = bsl_w(t28, t34, t26);
				}
				let t35 = add64(x0, splat64(1360u64));
				let t36 = add64(t35, splat64((x3 as u64).wrapping_mul(16u64)));
				let t37 = add64(t36, splat64(1u64.wrapping_mul(8u64)));
				sta_u64(t37, t0, t26);
				let t38 = add64(x0, splat64(1360u64));
				let t39 = add64(t38, splat64((x3 as u64).wrapping_mul(16u64)));
				let t40 = add64(t39, splat64(1u64.wrapping_mul(8u64)));
				let t41 = lda_u64(t40, t0);
				res = bsl_w(t0, t41, res);
				live = bic_r(live, t0);
			}
		}
		let t42 = and_r(t0, live);
		let t43 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t44 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t44, res);
		return res;
	}
	res
}

/// `merge_pscan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i9fa61cadb84983f8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i9946449fec0aecfe(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
pub(super) unsafe fn i9fbf1f101bbc96f5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 4160);
	ia0b96b35010500eb(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 4160);
	res = i1aae886c4512f3bb(l, lid0, live, t4, x1, x2);
	return res;
}

/// `merge_stats_items_inner`.
#[inline(never)]
pub(super) unsafe fn ia02938c5ba0a4ff5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i18efcdc8fdce919e(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `delta_touch`.
#[inline(always)]
pub(super) unsafe fn ia0b96b35010500eb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(live, t0);
	{
		let t2 = splat(x1);
		let t3 = i009263f3636abd44(l, lid0, t1, x0, t2);
	}
}

/// `runs_set`.
#[inline(never)]
pub(super) unsafe fn ia11e265216874895(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64));
	x4 = lda_u64(t0, live);
	let t1 = add64(x0, splat64(376u32.wrapping_add(x2) as u64));
	let t2 = lda_u8(t1, live);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	let t5 = and_r(live, t4);
	{
		let t6 = splat(8u32);
		let t7 = mul_r(t6, x1);
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x4, cat_w(t8, [Z; 8]));
		let t10 = add64(x0, t9);
		sta_u64(t10, t5, x3);
	}
	let t11 = bic_r(live, t4);
	{
		let t12: [uint32x4_t; 8] = lo(x3);
		let t13 = splat(4u32);
		let t14 = mul_r(t13, x1);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(x4, cat_w(t15, [Z; 8]));
		let t17 = add64(x0, t16);
		sta_u32(t17, t11, t12);
	}
}

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn ia19e20c323b2d5a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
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
	let t1 = add64(x4, splat64(8u64));
	let t2 = add64(x0, t1);
	x7 = lda_u32(t2, live);
	x8 = ie3ebcf7546d715cd(l, lid0, live, x0, x4, x6);
	x9 = i1c90f52535a6cb13(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `ukl_popcount64`.
#[inline(always)]
pub(super) unsafe fn ia1bd8feb13b3d0d8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 8]))))));
	return res;
}

/// `delta_instance`.
#[inline(never)]
pub(super) unsafe fn ia254258f365826cd(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = icfe8f1ef5810ece1(l, lid0, splat(u32::MAX), arg5, x1);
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

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn ia31a4da70d521400(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = iff8a8f45e39fa8e7(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `rr_extra`.
#[inline(always)]
pub(super) unsafe fn ia3c748ede8db7fba(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4241e26883c84136(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	res = cne_r(t2, t3);
	return res;
}

/// `intern_hash_items_n`.
#[inline(always)]
pub(super) unsafe fn ia4e4ee29cdd255a7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia80f21088587b443(l, lid0, live, t0, t1);
	res = ic4ba0ba44d1f314f(l, lid0, live, t2);
	return res;
}

/// `state_layers`.
#[inline(never)]
pub(super) unsafe fn ia4f7e102ffc63169(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = splat(x1);
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x4, t0);
		let t2 = splat(if x3 < 65u32 { u32::MAX } else { 0 });
		let t3 = and_r(t1, t2);
		if !any(&t3) { break; }
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
		let t5 = splat64(arg0 as usize as u64);
		let t6 = i82077382454d6ac7(l, lid0, splat(u32::MAX), t5, x4);
		for j in 0..32 { { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (x2b.wrapping_add((t4 as u64).wrapping_mul(64u64) as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(4160)) as *mut u8, 64); } }
		let t7 = iota(x2i);
		x4 = ld_u32(x2b.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(64u64) as usize).wrapping_add(40u64 as usize) as *const u8, t7, 4160);
	}
	res = x3;
	return res;
}

/// `phase_ixhash`.
#[inline(never)]
pub(super) unsafe fn ia5ec151fb7c8fb3c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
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
	let t4 = i9da03b702350a9f6(l, lid0, live, x0, x2b, x2i, x4);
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
				let t48 = i7e61061b95cd9d0a(l, lid0, splat(u32::MAX), t43, t44, t45, t46, t47);
				t41[j] = vgetq_lane_u32::<0>(t48[0]);
				t41[32 + j] = vgetq_lane_u32::<0>(t48[8]);
			}
			t34 = regs16(t41);
		} else {
			t34 = i7e61061b95cd9d0a(l, lid0, t7, x0, t10, t14, t23, t33);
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

/// `clif_f16_size`.
#[inline(never)]
pub(super) unsafe fn ia6ef12a3ec4efb21(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i23f49c2ce71ec9be(l, lid0, live, x0, &mut (*x1), x2);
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

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn ia742284bc37545c9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x3, mut x4, mut x5] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i394f468b676d9b28(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = [Z; 16];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = sub64(x1, splat64(1u64));
		let t6: [uint32x4_t; 16];
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[32 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i000d92a8786cb7a3(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i6c23d56ae90451b9(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i6c23d56ae90451b9(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		let t16 = ied4bd14356d91481(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = [Z; 8];
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = and_r(t18, t20);
		t15 = and_r(t15, t21);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = and_r(t22, t24);
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = add64(x3, x4);
			let t30 = add64(t28, t29);
			let t31 = lda_u8(t30, t22);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32))));
			let t33 = splat(255u32);
			let t34 = and_r(t32, t33);
			let t35 = cne_r(t31, t34);
			let t36 = orr_r(t25, t35);
			let t37 = and_r(t22, t36);
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t22, live);
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = add64(x4, splat64(1u64));
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = and_r(t22, live);
		}
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t43 = [Z; 8];
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = and_r(t44, t45);
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

