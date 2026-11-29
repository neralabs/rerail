//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn ib8b3c6d213d2d5ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: *const u8) -> [uint32x4_t; 8] {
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
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
			let t9 = splat(192u32);
			let t10 = orr_r(t9, t8);
			let t11 = splat(63u32);
			let t12 = and_r(x0, t11);
			let t13 = orr_r(t0, t12);
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32(((8u32) & 31) as i32)));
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
				let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t22 = splat(224u32);
				let t23 = orr_r(t22, t21);
				let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t25 = splat(63u32);
				let t26 = and_r(t24, t25);
				let t27 = orr_r(t0, t26);
				let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t29 = orr_r(t23, t28);
				let t30 = and_r(x0, t25);
				let t31 = orr_r(t0, t30);
				let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(((16u32) & 31) as i32)));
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
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
				let t37 = splat(240u32);
				let t38 = orr_r(t37, t36);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t40 = splat(63u32);
				let t41 = and_r(t39, t40);
				let t42 = orr_r(t0, t41);
				let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t44 = orr_r(t38, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t46 = and_r(t45, t40);
				let t47 = orr_r(t0, t46);
				let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t49 = orr_r(t44, t48);
				let t50 = and_r(x0, t40);
				let t51 = orr_r(t0, t50);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32(((24u32) & 31) as i32)));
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

/// `src_of`.
#[inline(never)]
pub(super) unsafe fn ib8fc55fb9ed5af71(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let [mut x6, mut x5_0, mut x5_4, mut x5_8, mut x4_24, mut x4_28, mut x4_32, mut x4_36] = [[Z; 8]; 8];
	let [mut x4_8, mut x4_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = add64(x1, splat64((0u64).wrapping_mul(4u64)));
		let t1 = lda_u32(t0, live);
		let t2 = splat64(((arg0) as usize as u64));
		x4_8 = i335cdf2d5e145d93(l, lid0, live, t2, t1);
		let t3 = addrs_w(x4_8, live);
		let t4 = add64(x4_8, splat64(344u64));
		let t5: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((344u64) as u64 as usize));
		x4_16 = t4;
		let t6 = addrs_w(x4_16, live);
		x4_32 = lda_u32(x2, live);
		x4_36 = i2a3b7ca4d8c93477(l, lid0, live, x4_8);
		x4_24 = splat(4294967295u32);
		x4_28 = [Z; 8];
		let mut t7 = [[0u8; 40]; 32];
		let t8 = words16(x4_8);
		let t9 = words16(x4_16);
		let t10 = words8(x4_24);
		let t11 = words8(x4_28);
		let t12 = words8(x4_32);
		let t13 = words8(x4_36);
		for j in 0..32 { (t7[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t7[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8)); (t7[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t9[32 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8)); (t7[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t10[j]); (t7[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t11[j]); (t7[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t12[j]); (t7[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t13[j]); }
		for j in 0..32 { { res[j] = (((t7.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = lda_u32(x2, live);
	let t14 = add64(x2, splat64(4u64));
	x5_4 = lda_u32(t14, live);
	let t15 = add64(x2, splat64(8u64));
	x5_8 = lda_u32(t15, live);
	x4_8 = splat64(0u64);
	let t16 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = i335cdf2d5e145d93(l, lid0, live, t17, x5_0);
	x4_16 = add64(t18, splat64(424u64));
	let t19 = addrs_w(x4_16, live);
	x4_36 = [Z; 8];
	x6 = x5_0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t20 = splat(x7);
		let t21 = clt_r(t20, x5_4);
		let t22 = and_r(t21, live);
		if !(any(&t22)) { break; }
		let t23 = splat64(((arg0) as usize as u64));
		let t24 = if8422deec4cd9356(l, lid0, live, t23, x6);
		let t25 = iota(0u32);
		let t26 = ix_on(live, t25);
		let t27 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t26, 64);
		let t28 = ix_on(live, t25);
		let t29 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t28, 64);
		let t30 = sub_r(t27, t29);
		let t31 = ieade5784f75a55bf(l, lid0, live, (t24.as_ptr() as *const u8), 0u32);
		let t32 = add_r(t30, t31);
		x4_36 = add_r(x4_36, t32);
		let t33 = ix_on(live, t25);
		x6 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t33, 64);
		let t34 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let mut t35 = [[0u8; 40]; 32];
	let t36 = words16(x4_8);
	let t37 = words16(x4_16);
	let t38 = words8(x4_24);
	let t39 = words8(x4_28);
	let t40 = words8(x4_32);
	let t41 = words8(x4_36);
	for j in 0..32 { (t35[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t35[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t36[32 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8)); (t35[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t37[32 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8)); (t35[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t35[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t35[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t35[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); }
	for j in 0..32 { { res[j] = (((t35.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `side_a`.
#[inline(never)]
pub(super) unsafe fn ib9306cf2fa62a21e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (((arg2 as *const u64).read_unaligned()) as u32);
	x1_4 = (((arg2.wrapping_add(8u64 as usize) as *const u64).read_unaligned()) as u32);
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `ukl_tg_barrier_device`.
#[inline(always)]
pub(super) unsafe fn ib94e29d335e87dd6(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn iba06be11c7350d67(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i54d201653c56da02(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i541d022b206bafb5(l, lid0, live, t4, x1, x2);
	return res;
}

/// `consolidate_xpasses_items_n`.
#[inline(never)]
pub(super) unsafe fn ibac18389dd6b7c14(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((1i32) != 0));
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t7, 40);
	let t9 = i07cae3d296f5f096(l, lid0, live, t5, t8);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	let t13 = i1a6450ccb336631b(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = [Z; 8];
		t14 = bsl_r(t15, t17, t14);
	}
	if any(&t16) {
		let t18 = ix_on(t16, t6);
		let t19 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t18, 64);
		let t20 = i8f5c2dc3a8947b95(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t21 = splat(24u32);
		let t22 = ief2a7f47b6ddd250(l, lid0, t16, t19, t21, t20);
		let t23 = ix_on(t16, t6);
		let t24 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t23, 64);
		let t25 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t26 = ix_on(t16, t6);
		let t27 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t26, 184);
		let t28 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t29 = mul_r(t27, t28);
		let t30 = splat(32u32);
		let t31 = ief2a7f47b6ddd250(l, lid0, t16, t24, t30, t29);
		let t32 = add_r(t22, t31);
		t14 = bsl_r(t16, t32, t14);
	}
	res = t14;
	return res;
}

/// `k0_pass_count_items_inner`.
#[inline(never)]
pub(super) unsafe fn ibb1af8116bd567a2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = ib4c209148c437e25(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = ib4c209148c437e25(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = ib4c209148c437e25(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = ib4c209148c437e25(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn ibb7c9e66e942aa36(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = splat64(((0i64) as u64));
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = add64(x0, splat64(48u64));
		let t9 = lda_u32(t8, t6);
		let t10 = i55b42737a829edb9(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `phase_ixplace`.
#[inline(never)]
pub(super) unsafe fn ibb8569faf2525908(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	x7 = i722b67144445c4a8(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i2d7a9816beac3e5e(l, lid0, live, x0, x2b, x2i, x5);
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
		let t18 = ld_u32((x2b).wrapping_add((192u64) as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 32];
		let mut t21y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
		for j in 0..32 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: [uint32x4_t; 8] = [vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4)), vld1q_u32(t21x.as_ptr().add(8)), vld1q_u32(t21x.as_ptr().add(12)), vld1q_u32(t21x.as_ptr().add(16)), vld1q_u32(t21x.as_ptr().add(20)), vld1q_u32(t21x.as_ptr().add(24)), vld1q_u32(t21x.as_ptr().add(28))];
		let t23 = add_r(t18, t22);
		let t24 = splat(40u32);
		let t25 = add_r(x7, t24);
		let t26 = i1983d2922802057f(l, lid0, live, x0, t25, 4u32);
		let t27 = mul_r(t12, x6);
		let t28 = add_r(t26, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		let t30 = add64(x0, cat_w(t29, [Z; 8]));
		sta_u32(t30, live, t23);
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t9);
		let t34 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36 = mul_r(t35, x8);
		let t37 = add_r(t34, t36);
		let t38: [uint32x4_t; 8] = lo(t37);
		let t39 = add64(t32, cat_w(t38, [Z; 8]));
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, ((32u64) as u32));
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43 = splat(!(1u32));
		let t44 = and_r(t42, t43);
		let t45 = splat(48u32);
		let t46 = add_r(x7, t45);
		let t47 = i1983d2922802057f(l, lid0, live, x0, t46, 4u32);
		let t48 = mul_r(t12, x6);
		let t49 = add_r(t47, t48);
		let t50: [uint32x4_t; 8] = lo(t49);
		let t51 = add64(x0, cat_w(t50, [Z; 8]));
		sta_u32(t51, live, t44);
	}
}

/// `cache_is_key`.
#[inline(never)]
pub(super) unsafe fn ibcffac509b54cdae(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = orr_r(t3, t9);
	let t11 = and_r(t10, live);
	if any(&t11) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	x5 = 0u32;
	let mut t12 = live;
	loop {
		// Lanes part: each its own rounds.
		let t13 = splat(x5);
		let t14 = clt_r(t13, x3);
		t12 = and_r(t12, t14);
		if !(any(&t12)) { break; }
		let t15 = i8150f7a37d234bd7(l, lid0, t12, x0, x1, x5);
		let t16 = add64(x4, splat64((((x5) as u64)).wrapping_mul(4u64)));
		let t17 = lda_u32(t16, t12);
		let t18 = cne_r(t15, t17);
		let t19 = and_r(t18, t12);
		if any(&t19) {
			let t20 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t12, t20, res);
			live = bic_r(live, t12);
		}
		let t21 = and_r(t12, live);
		let t22 = x5;
		x5 = (x5).wrapping_add(1u32);
		t12 = and_r(t12, live);
	}
	if any(&live) {
		let t23 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t23, res);
		return res;
	}
	res
}

/// `clif_f16_checkpoint`.
#[inline(never)]
pub(super) unsafe fn ibd3532c6f30ee236(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = i32125ed8fef2fe2f(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	x4 = i5e6d587efb31dd87(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t2 = and_r(x2, t1);
	let t3 = mul_r(t2, x3);
	let t4 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i782cd39214e5e9d5(l, lid0, live, x3);
	res = and_r(t4, t5);
	return res;
}

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn ibdbe93ac225ccfaf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	x9 = i3f44816b75063b16(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `clif_f16_start`.
#[inline(never)]
pub(super) unsafe fn ibe6b9862bcfdec7a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ifa9be41c1587e377(l, lid0, live, x0, x1, x2);
	let t1 = add64(x1, splat64(((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t2 = lda_u32(t1, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t0, t2);
	return res;
}

/// `merge_seal_inner`.
#[inline(never)]
pub(super) unsafe fn ibe9db167964050e9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((0i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = i1a6450ccb336631b(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t56 = mvn_r(t55);
			let t57 = and_r(live, t56);
			if any(&t57) {
				i4b28e1ec67e4c135(l, lid0, t57, (t40.as_ptr() as *const u8), 0u32, x12);
			}
			let t58 = splat64(0u64);
			i40cc99efdeb55726(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, x12, t58);
		}
	}
}

/// `rr_sym_at`.
#[inline(never)]
pub(super) unsafe fn ibf22aa903e7bac76(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(16u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(t1, splat64(344u64));
	let t3 = lda_u32(t2, live);
	let t4 = add64(x0, splat64(16u64));
	let t5 = lda_u64(t4, live);
	let t6 = add64(t5, splat64(348u64));
	let t7 = lda_u32(t6, live);
	let t8 = add_r(t3, t7);
	let t9 = splat(7u32);
	let t10 = add_r(t8, t9);
	let t11 = splat(!(7u32));
	let t12 = and_r(t10, t11);
	let t13 = splat(488u32);
	let t14 = add_r(t13, t12);
	let t15 = splat(8u32);
	let t16 = mul_r(t15, x1);
	let t17 = add_r(t14, t16);
	res = cat_w(lo(t17), [Z; 8]);
	return res;
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn ibf2760d840ca6527(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = add64(x0, splat64(8u64));
	let t5: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = add64(x0, splat64(32u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((32u64) as u64 as usize));
	x2_8 = ibe6b9862bcfdec7a(l, lid0, live, t6, t7, x1);
	let t9 = add64(x0, splat64(8u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = add64(x0, splat64(32u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((32u64) as u64 as usize));
	x2_12 = i54aefff6a36a50e7(l, lid0, live, t11, t12, x1);
	x2_16 = ((0i32) != 0);
	let mut t14 = [[0u8; 24]; 32];
	let t15 = words16(x2_0);
	let t16 = words8(x2_8);
	let t17 = words8(x2_12);
	for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8)); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `sk_labels_begin`.
#[inline(never)]
pub(super) unsafe fn ibf92febd3aae6df2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = splat64(128u64);
	sta_u64(t0, live, t1);
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (128u32))) { break; }
		let t2 = add64(x0, splat64(18768u64));
		let t3 = add64(t2, splat64((((x1) as u64)).wrapping_mul(16u64)));
		let t4 = add64(t3, splat64((0u64).wrapping_mul(8u64)));
		let t5 = splat64(((-1i64) as u64));
		sta_u64(t4, live, t5);
		let t6 = add64(x0, splat64(18768u64));
		let t7 = add64(t6, splat64((((x1) as u64)).wrapping_mul(16u64)));
		let t8 = add64(t7, splat64((1u64).wrapping_mul(8u64)));
		let t9 = splat64(((0i64) as u64));
		sta_u64(t8, live, t9);
		let t10 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t11 = add64(x0, splat64(72u64));
	let t12 = splat64(0u64);
	sta_u64(t11, live, t12);
	let t13 = add64(x0, splat64(64u64));
	sta_u64(t13, live, t12);
	let t14 = add64(x0, splat64(56u64));
	sta_u64(t14, live, t12);
	let t15 = add64(x0, splat64(8u64));
	let t16 = splat64(2u64);
	sta_u64(t15, live, t16);
	let t17 = add64(x0, splat64(16u64));
	let t18 = splat64(18446744073709551615u64);
	sta_u64(t17, live, t18);
}

/// `drop_parts_drop_inner`.
#[inline(never)]
pub(super) unsafe fn ic058d13cebf77e1d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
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
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	let t27 = splat64(((arg0) as usize as u64));
	let t28 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x16, splat(u32::MAX));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t32 = addrs_w(x17, splat(u32::MAX));
	x19 = i69470ab68bd773ee(l, lid0, arg0, ((x15_0) as u32), (x18.as_mut_ptr() as *const u8), 0u32);
	x20 = i3c6dc8bcdedbe1e6(l, lid0, splat(u32::MAX), x16);
	x21 = t0;
	x22 = x9;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = iota(x22);
		let t35 = clt_r(t34, x20);
		t33 = and_r(t33, t35);
		if !(any(&t33)) { break; }
		let t36 = if618bfd2adfeebd2(l, lid0, t33, x16, t34);
		let t37 = splat64(0u64);
		let t38 = i9dcd96f521737f1e(l, lid0, t33, (x18.as_mut_ptr() as *const u8), 0u32, x19, t36, t37, t0, 0i32);
		let t39 = add_r(x21, t38);
		x21 = bsl_r(t33, t39, x21);
		let t40 = and_r(t33, live);
		x22 = x22.wrapping_add(x10);
	}
	let t41 = if51a790d983f2876(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t41);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t42 = i76a21a2a9df590a9(l, lid0, splat(u32::MAX), x17, x21);
		(arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t42[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t43 = iota(x9);
		let t44 = ceq_r(t43, t0);
		let t45 = and_r(live, t44);
		{
			let t46 = i76a21a2a9df590a9(l, lid0, t45, x17, x21);
			let t47 = bits(&t45);
			if t47 != 0 {
			    let j = 31 - t47.leading_zeros() as usize;
			    (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t46)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t0;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t48 = splat(x25);
		let t49 = clt_r(t48, x20);
		if !(any(&t49)) { break; }
		x26 = x9.wrapping_add(x25);
		let t50 = iota(x26);
		let t51 = clt_r(t50, x20);
		let mut t52 = [Z; 8];
		let t53 = mvn_r(t51);
		if any(&t51) {
			let t54 = if618bfd2adfeebd2(l, lid0, t51, x16, t50);
			let t55 = splat64(0u64);
			let t56 = i9dcd96f521737f1e(l, lid0, t51, (x18.as_mut_ptr() as *const u8), 0u32, x19, t54, t55, t0, 0i32);
			t52 = bsl_r(t51, t56, t52);
		}
		{
			t52 = bsl_r(t53, t0, t52);
		}
		x27 = t52;
		let t57 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t58 = iota(0u32);
		x28_0 = ld_u32((t57.as_ptr() as *const u8) as *const u8, t58, 8);
		x28_4 = ld_u32((t57.as_ptr() as *const u8).wrapping_add(4) as *const u8, t58, 8);
		let t59 = cne_r(x27, t0);
		if any(&t59) {
			let t60 = if618bfd2adfeebd2(l, lid0, t59, x16, t50);
			let t61 = splat(x23);
			let t62 = add_r(t61, x24);
			let t63 = add_r(t62, x28_0);
			let t64 = i9dcd96f521737f1e(l, lid0, t59, (x18.as_mut_ptr() as *const u8), 0u32, x19, t60, x17, t63, ((x15_8) as i32));
		}
		x24 = add_r(x24, x28_4);
		x25 = (x25).wrapping_add(x10);
	}
}

/// `cache_grows`.
#[inline(never)]
pub(super) unsafe fn ic0f0cd35414bbaff(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(368u64));
	let t1 = lda_u64(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = splat(1u32);
	let t4 = add_r(t2, t3);
	let t5 = splat(2u32);
	let t6 = mul_r(t5, t4);
	let t7 = i957dd3e86c77cd55(l, lid0, live, x0);
	res = cgt_r(t6, t7);
	return res;
}

/// `rel_get`.
#[inline(always)]
pub(super) unsafe fn ic1149f1f04a29b47(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i28d4ae83c05f4777(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `clif_rel_group`.
#[inline(never)]
pub(super) unsafe fn ic15f29c3462690ea(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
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
	let t1 = add64(x0, splat64((x4).wrapping_add(112u64)));
	x9 = lda_u32(t1, live);
	x10 = sx64(x9);
	x11 = (x4).wrapping_add(112u64);
	x12 = ((x11) & (18446744073709551608u64));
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
	let t5 = splat(((0i32) as u32));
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
		x30 = shl64(x23, ((2u64) as u32));
		x31 = add64(x29, x30);
		let t14 = add64(x0, x31);
		x32 = lda_u32(t14, t9);
		let t15 = add64(x31, splat64(4u64));
		let t16 = add64(x0, t15);
		x33 = lda_u32(t16, t9);
		x34 = sub_r(x33, x32);
		x35 = cat_w(lo(x32), [Z; 8]);
		x36 = shl64(x35, ((32u64) as u32));
		x37 = cat_w(lo(x34), [Z; 8]);
		x38 = orr_r(x36, x37);
		x39 = x38;
		x8 = bsl_w(t9, x39, x8);
	}
	res = x8;
	return res;
}

/// `docs_seal`.
#[inline(never)]
pub(super) unsafe fn ic1b8cb801d310eeb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(64u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(32u32);
	let t3 = add_r(t2, t1);
	let t4 = add64(x0, splat64(320u64));
	let t5 = cat_w(lo(t3), [Z; 8]);
	sta_u64(t4, live, t5);
	let t6 = add64(x0, splat64(328u64));
	let t7 = cat_w(lo(x1), [Z; 8]);
	sta_u64(t6, live, t7);
}

/// `ukl_atomic_add_at`.
#[inline(always)]
pub(super) unsafe fn ic336b051b6f0f2e9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i859f495cc828a1fd(l, lid0, live, x0, x1);
	let t1 = splat(x2);
	res = i80271ceade114d9a(l, lid0, live, t0, t1);
	return res;
}

/// `room_add`.
#[inline(never)]
pub(super) unsafe fn ic4802c20716ddabc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 16]; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i09729d12633900ed(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4 = add_r(x3, t3);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = add64(x0, cat_w(t5, [Z; 8]));
		x5 = lda_u32(t6, live);
		let mut t7 = live;
		loop {
			// Lanes part: each its own rounds.
			let t8 = splat(x4);
			let t9 = clt_r(t8, x5);
			let t10 = splat(if ((x4) < (8u32)) { u32::MAX } else { 0 });
			let t11 = and_r(t9, t10);
			t7 = and_r(t7, t11);
			if !(any(&t7)) { break; }
			let t12 = ((((x4) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t13 = splat(32u32);
			let t14 = add_r(x3, t13);
			let t15 = splat((4u32).wrapping_mul(x4));
			let t16 = add_r(t14, t15);
			let t17: [uint32x4_t; 8] = lo(t16);
			let t18 = add64(x0, cat_w(t17, [Z; 8]));
			let t19 = lda_u32(t18, t7);
			let t20: [uint32x4_t; 8] = lo(t19);
			let t21 = add64((*x2)[t12], cat_w(t20, [Z; 8]));
			(*x2)[t12] = bsl_w(t7, t21, (*x2)[t12]);
			let t22 = and_r(t7, live);
			let t23 = x4;
			x4 = (x4).wrapping_add(1u32);
		}
	}
}

/// `src_get`.
#[inline(never)]
pub(super) unsafe fn ic48c5e11a7c1426e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		let t8 = ie9f323edd34dc90e(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = [Z; 16];
		let t10 = and_r(live, x4);
		let t11 = bic_r(live, x4);
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t14, 40);
			let t16 = ib4f1bfca9c455cc6(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = iba06be11c7350d67(l, lid0, t11, (t8.as_ptr() as *const u8), 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `syms_n`.
#[inline(always)]
pub(super) unsafe fn ic4ba0ba44d1f314f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `kill_rank`.
#[inline(never)]
pub(super) unsafe fn ic4bbcff312f5ae85(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
			let t13 = i6ea70dedc8a0a76c(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `k0_pass_place_items_n`.
#[inline(never)]
pub(super) unsafe fn ic53715c28793cc79(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	let t3 = splat64(((x2) as usize as u64));
	x7 = i0bb623d4d79eb659(l, lid0, live, arg0, t3);
	let t4 = addrs_w(x7, live);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t7 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	let t8 = add64(x6, splat64(320u64));
	let t9: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((320u64) as u64 as usize));
	let t10 = ldj_u64(|j| (t9[j] as *const u8) as *const u8);
	let t11 = ne64(t10, splat64(18446744073709551615u64));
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
			let t18 = words16(x6);
			let t19 = words8(x9);
			let mut t20 = [0u32; 32];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = splat64((((((t18[32 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8)) as usize as u64));
				let t23 = splat(t19[j]);
				let t24 = i394eac75ede6698c(l, lid0, splat(u32::MAX), t22, t23);
				t20[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t16 = regs8(t20);
		} else {
			t16 = i394eac75ede6698c(l, lid0, t14, x6, x9);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `ukl_min`.
#[inline(never)]
pub(super) unsafe fn ic66877c3eb8a5d9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline(always)]
pub(super) unsafe fn ic69c9fefbe79b9ed(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_group_steps`.
#[inline(never)]
pub(super) unsafe fn ic7c944554c99e043(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: u32, mut x4: [uint32x4_t; 8], x5: u32, x6: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [[Z; 8]; 7];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x8 = t0;
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x9);
		let t2 = clt_r(t1, x1);
		if !(any(&t2)) { break; }
		x10 = x5.wrapping_add(x9);
		let t3 = iota(x10);
		let t4 = clt_r(t3, x1);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		{
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r]));
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r]));
			let t9 = cat_w(t7, t8);
			let t10 = add64(x0, t9);
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x11 = t5;
		let t12 = cne_r(x11, t0);
		let mut t13 = [Z; 8];
		let t14 = mvn_r(t12);
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = ie14f050720b71293(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = [Z; 8];
		let t20 = mvn_r(t18);
		{
			let t21 = splat(1u32);
			let t22 = sub_r(x12_0, t21);
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = [Z; 8];
		let t25 = mvn_r(t23);
		if any(&t23) {
			let t26 = sub_r(t3, x13);
			let t27 = cat_w(lo(t26), [Z; 8]);
			let t28 = ief83681099059989(l, lid0, t23, t27);
			let t29 = cat_w(lo(x11), [Z; 8]);
			let t30 = ief83681099059989(l, lid0, t23, t29);
			let t31 = add_r(t28, t30);
			t24 = bsl_r(t23, t31, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t32 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t32.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t32.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t33 = ne64(x2, splat64(0u64));
		let t34 = cne_r(x11, t0);
		let t35 = and_r(t33, t34);
		{
			let t36 = splat(x3);
			let t37 = add_r(t36, x4);
			let t38 = add_r(t37, x14_0);
			let t39 = sub_r(t3, x13);
			let t40 = cat_w(lo(t39), [Z; 8]);
			let t41 = i6db058e1c7ba1d1b(l, lid0, t35, x2, t38, t40);
			let t42 = cat_w(lo(x11), [Z; 8]);
			let t43 = i6db058e1c7ba1d1b(l, lid0, t35, x2, t41, t42);
		}
		x4 = add_r(x4, x14_4);
		let t44 = cne_r(x12_4, t0);
		if any(&t44) {
			let t45 = splat(1u32);
			x8 = sub_r(x12_4, t45);
		}
		x9 = (x9).wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `text_ok`.
#[inline(never)]
pub(super) unsafe fn ic807467c954a1f6e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = idda34571213891e4(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = [Z; 8];
		let t5 = cne_r(t3, t4);
		t2 = and_r(t2, t5);
		if !(any(&t2)) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = and_r(t2, t7);
		{
			let t9 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = bic_r(live, t8);
		}
		t2 = and_r(t2, live);
	}
	if any(&live) {
		let t10 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn ic8dae6b2e1e4866f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(((123i32) as u32));
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(24))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t19 {
							t19 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(24))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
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
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(((125i32) as u32));
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !(any(&t15)) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 24);
		let t47 = i41956e23d237f1ef(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 24);
		x6 = i1f7d6104ba746771(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
			let t63 = ix_on(live, t0);
			let t64 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t63, 24);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 24);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(((92i32) as u32));
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 24);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(((117i32) as u32));
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 24);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t89, 24);
				x7 = i41956e23d237f1ef(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 24);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8)) as usize as u64));
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i1f7d6104ba746771(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `rel_end`.
#[inline(always)]
pub(super) unsafe fn ic9090804ad4f297b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i37fe9192d745a96a(l, lid0, live, x0);
	let t1 = i2bfe064b467540b6(l, lid0, live, x0, 0u64);
	res = add_r(t0, t1);
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[inline(never)]
pub(super) unsafe fn ic927169779220621(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = ie7650871d2ec2a10(l, lid0, t0, x1);
	let t1 = shr64(x0, ((32u64) as u32));
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = ie7650871d2ec2a10(l, lid0, t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), ((32u64) as u32));
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `ord_of`.
#[inline(never)]
pub(super) unsafe fn ica7389230d298e3d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x6: u32 = 0;
	let [mut x3_8, mut x3_12] = [[Z; 8]; 2];
	let [mut x4, mut x3_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = lda_u64(x2, live);
	let t0 = add64(x2, splat64(8u64));
	x3_8 = lda_u32(t0, live);
	let t1 = add64(x2, splat64(12u64));
	x3_12 = lda_u32(t1, live);
	let t2 = add64(x1, splat64((1u64).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	let t4 = splat64(((arg0) as usize as u64));
	x4 = i335cdf2d5e145d93(l, lid0, live, t4, t3);
	let t5 = addrs_w(x4, live);
	let t6 = add64(x1, splat64((0u64).wrapping_mul(4u64)));
	let t7 = lda_u32(t6, live);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = if8422deec4cd9356(l, lid0, live, t8, t7);
	let t10 = words8(live);
	for j in 0..32 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t11 = iota(0u32);
	let t12 = words8(t11);
	stj_u32(live, x3_8, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *mut u8).add(t12[j] as usize * 128));
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t13 = splat(x6);
		let t14 = clt_r(t13, x3_8);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
		{
			let t18 = shr64(x3_0, (((((16u32).wrapping_mul(x6)) as u64)) as u32));
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20 = splat(65535u32);
			let t21 = and_r(t19, t20);
			t15 = bsl_r(t16, t21, t15);
		}
		{
			let t22 = [Z; 8];
			t15 = bsl_r(t17, t22, t15);
		}
		let t23 = words8(t11);
		stj_u32(live, t15, |j| ((((x5.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t23[j] as usize * 128));
		let t24 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t25 = words8(t11);
	stj_u32(live, x3_12, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *mut u8).add(t25[j] as usize * 128));
	let t26 = if4018ce7fc00f8a8(l, lid0, live, x4, x3_12, (x5.as_mut_ptr() as *const u8), 0u32);
	let t27 = splat(4294967295u32);
	let t28 = cne_r(t26, t27);
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t28[r]));
	let t30 = words8(t11);
	stj_u8(live, t29, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((120u64) as usize) as *mut u8).add(t30[j] as usize * 128));
	let t31 = ix_on(live, t11);
	let t32 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t31, 128);
	let t33 = ix_on(live, t11);
	let t34 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t33, 128);
	let t35 = sub_r(t32, t34);
	let t36 = words8(t11);
	stj_u32(live, t35, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *mut u8).add(t36[j] as usize * 128));
	let t37 = ix_on(live, t11);
	let t38 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t37, 128);
	let t39 = splat(64u32);
	let t40 = add_r(t38, t39);
	let t41 = splat(1u32);
	let t42 = sub_r(t40, t41);
	let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32(-6)));
	let t44 = words8(t11);
	stj_u32(live, t43, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *mut u8).add(t44[j] as usize * 128));
	let t45 = add64(x4, splat64(352u64));
	let t46: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add((352u64) as u64 as usize));
	let t47 = ldj_u64(|j| (t46[j] as *const u8) as *const u8);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat(384u32);
	let t50 = add_r(t49, t48);
	let t51 = words8(t11);
	stj_u32(live, t50, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *mut u8).add(t51[j] as usize * 128));
	let t52 = ix_on(live, t11);
	let t53 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t52, 128);
	let t54 = splat(32u32);
	let t55 = add_r(t53, t54);
	let t56 = words8(t11);
	stj_u32(live, t55, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *mut u8).add(t56[j] as usize * 128));
	let t57 = ix_on(live, t11);
	let t58 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t57, 128);
	let t59 = ix_on(live, t11);
	let t60 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t59, 128);
	let t61 = splat(4u32);
	let t62 = mul_r(t61, t60);
	let t63 = splat(7u32);
	let t64 = add_r(t62, t63);
	let t65 = splat(!(7u32));
	let t66 = and_r(t64, t65);
	let t67 = add_r(t58, t66);
	let t68 = words8(t11);
	stj_u32(live, t67, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *mut u8).add(t68[j] as usize * 128));
	let t69 = ix_on(live, t11);
	let t70 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t69, 128);
	let t71 = ix_on(live, t11);
	let t72 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t71, 128);
	let t73 = splat(8u32);
	let t74 = mul_r(t73, t72);
	let t75 = add_r(t70, t74);
	let t76 = words8(t11);
	stj_u32(live, t75, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *mut u8).add(t76[j] as usize * 128));
	let t77 = ix_on(live, t11);
	let t78 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t77, 128);
	let t79 = splat(16u32);
	let t80 = add_r(t78, t79);
	let t81 = words8(t11);
	stj_u32(live, t80, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *mut u8).add(t81[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `replace_rows_replace_inner`.
#[inline(never)]
pub(super) unsafe fn ica89a4864f203514(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	let [mut x11, mut x13, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [[Z; 8]; 8];
	let [mut x17, mut x18] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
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
	x16 = ((x15_0) as u32);
	let t27 = splat64(((arg0) as usize as u64));
	let t28 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t30, t31);
	let t32 = addrs_w(x18, splat(u32::MAX));
	x19 = i2a3b7ca4d8c93477(l, lid0, splat(u32::MAX), x17);
	x20 = t0;
	x21 = x9;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = iota(x21);
		let t35 = clt_r(t34, x19);
		t33 = and_r(t33, t35);
		if !(any(&t33)) { break; }
		let t36 = splat64(0u64);
		let t37 = i6bed05573687f7ee(l, lid0, t33, arg0, x16, x17, t34, x15_8, x15_12, t36, t0);
		let t38 = add_r(x20, t37);
		x20 = bsl_r(t33, t38, x20);
		let t39 = and_r(t33, live);
		x21 = x21.wrapping_add(x10);
	}
	let t40 = if51a790d983f2876(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t40);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t41 = i76a21a2a9df590a9(l, lid0, splat(u32::MAX), x18, x20);
		(arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t41[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t42 = iota(x9);
		let t43 = ceq_r(t42, t0);
		let t44 = and_r(live, t43);
		{
			let t45 = i76a21a2a9df590a9(l, lid0, t44, x18, x20);
			let t46 = bits(&t44);
			if t46 != 0 {
			    let j = 31 - t46.leading_zeros() as usize;
			    (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t45)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x23 = t0;
	x24 = 0u32;
	let mut t47 = live;
	loop {
		// Lanes part: each its own rounds.
		let t48 = splat(x24);
		let t49 = clt_r(t48, x19);
		t47 = and_r(t47, t49);
		if !(any(&t47)) { break; }
		x25 = x9.wrapping_add(x24);
		let t50 = iota(x25);
		let t51 = clt_r(t50, x19);
		let mut t52 = [Z; 8];
		let t53 = and_r(t47, t51);
		let t54 = bic_r(t47, t51);
		if any(&t53) {
			let t55 = splat64(0u64);
			let t56 = i6bed05573687f7ee(l, lid0, t53, arg0, x16, x17, t50, x15_8, x15_12, t55, t0);
			t52 = bsl_r(t53, t56, t52);
		}
		{
			t52 = bsl_r(t54, t0, t52);
		}
		x26 = t52;
		let t57 = i151243135d8fd7aa(l, lid0, t47, x26, x9, x10, arg8);
		let t58 = iota(0u32);
		let t59 = ix_on(t47, t58);
		x27_0 = ld_u32((t57.as_ptr() as *const u8) as *const u8, t59, 8);
		let t60 = ix_on(t47, t58);
		x27_4 = ld_u32((t57.as_ptr() as *const u8).wrapping_add(4) as *const u8, t60, 8);
		let t61 = cne_r(x26, t0);
		let t62 = splat(if ((x22) != (4294967295u32)) { u32::MAX } else { 0 });
		let t63 = and_r(t61, t62);
		let t64 = and_r(t47, t63);
		if any(&t64) {
			let t65 = splat(x22);
			let t66 = add_r(t65, x23);
			let t67 = add_r(t66, x27_0);
			let t68 = i6c10bb2506b2ee2d(l, lid0, t64, arg0, x16, x17, t50, x15_8, x15_12, x18, t67);
		}
		x23 = add_r(x23, x27_4);
		let t69 = and_r(t47, live);
		x24 = (x24).wrapping_add(x10);
	}
}

/// `delta_wide_grid`.
#[inline(never)]
pub(super) unsafe fn icbae370a857e0639(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x2 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(((arg5) as usize as u64));
	x2 = i415a98285a3d2ec4(l, lid0, live, t0, x1);
	let t1 = addrs_w(x2, live);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x4) < ((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
		let t2 = add64(x2, splat64(((((3u32).wrapping_add(x4)) as u64)).wrapping_mul(4u64)));
		let t3: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((((((3u32).wrapping_add(x4)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t4 = splat(x3);
		sta_u32(t2, live, t4);
		x3 = (x3).wrapping_add((arg5.wrapping_add((((((((x4).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))).wrapping_add(((107u32) & (!(15u32))))).wrapping_add(64u32)).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t6 = add64(x2, splat64(((((3u32).wrapping_add((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64)));
	let t7: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((((((3u32).wrapping_add((x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64)) as u64 as usize));
	let t8 = splat(x3);
	sta_u32(t6, live, t8);
	let t9 = add64(x2, splat64((0u64).wrapping_mul(4u64)));
	let t10: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(((0u64).wrapping_mul(4u64)) as u64 as usize));
	let t11 = splat(x3);
	sta_u32(t9, live, t11);
	let t12 = add64(x2, splat64((1u64).wrapping_mul(4u64)));
	let t13: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
	let t14 = splat(1u32);
	sta_u32(t12, live, t14);
	let t15 = add64(x2, splat64((2u64).wrapping_mul(4u64)));
	let t16: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
	sta_u32(t15, live, t14);
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn icbc704b6673d45ff(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = i6521578ba54439a8(l, lid0, live, x0, x3);
		x4 = ia87eab4cadf06ce8(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = i6521578ba54439a8(l, lid0, t5, x0, x5);
			let t8 = ib1975a4e28b669af(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
			let t9 = and_r(t5, t8);
			{
				let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = bic_r(live, t9);
			}
			let t11 = and_r(t5, live);
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32(((t7.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t13, 64);
			}
			let t14 = and_r(t5, live);
			t5 = and_r(t5, live);
		}
		if any(&live) {
			let t15 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `clif_rows_put`.
#[inline(never)]
pub(super) unsafe fn iccf51d6c2c99c6bd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: u32, x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
	let t10 = splat(((0i32) as u32));
	let t11 = cne_r(x16, t10);
	let t12 = and_r(live, t11);
	{
		let t13 = i99236b729e9b6154(l, lid0, t12, x0, x5, x6, x7);
		x10 = bsl_w(t12, t13, x10);
		x17 = i9357a3303732992f(l, lid0, t12, x0, x5, x7);
		let t14 = splat(4u32);
		let t15 = ceq_r(x17, t14);
		x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r]));
		let t16 = cne_r(x18, t10);
		let t17 = and_r(t12, t16);
		{
			x19 = lo(x8);
			let t18 = cat_w(lo(x19), [Z; 8]);
			i7aa9f0eb2019a485(l, lid0, t17, x0, x10, t18);
			x20 = 1u32;
			x21 = x20;
			let t19 = splat(x21);
			x11 = bsl_r(t17, t19, x11);
		}
		let t20 = bic_r(t12, t16);
		{
			i3ee85fc081a2b821(l, lid0, t20, x0, x10, x8);
			x22 = 1u32;
			x23 = x22;
			let t21 = splat(x23);
			x11 = bsl_r(t20, t21, x11);
		}
		x24 = x11;
		x9 = bsl_r(t12, x24, x9);
	}
	let t22 = bic_r(live, t11);
	{
		x25 = add64(x5, splat64(16u64));
		x26 = 1u32;
		x27 = ic336b051b6f0f2e9(l, lid0, t22, x0, x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t23 = splat(x29);
		x9 = bsl_r(t22, t23, x9);
	}
	res = x9;
	return res;
}

/// `merge_rowsout_items_inner`.
#[inline(never)]
pub(super) unsafe fn icd171ea5b12eb0f3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = iac1a275ff6952a22(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = iac1a275ff6952a22(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = iac1a275ff6952a22(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = iac1a275ff6952a22(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `square_map_inner`.
#[inline(never)]
pub(super) unsafe fn icd7671399f9ca2ff(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let [mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = add64(arg1_w, splat64((0u64).wrapping_mul(4u64)));
			let t41: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((0u64).wrapping_mul(4u64)) as u64 as usize));
			let t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
			let t43 = splat64(((arg0) as usize as u64));
			x10 = if7427150a26a82ee(l, lid0, live, t43, t42);
			let t44 = addrs_w(x10, live);
			let t45 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t46: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
			let t48 = splat64(((arg0) as usize as u64));
			x11 = if7427150a26a82ee(l, lid0, live, t48, t47);
			let t49 = addrs_w(x11, live);
			let t50 = add64(x10, splat64(328u64));
			let t51: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((328u64) as u64 as usize));
			x12 = ldj_u64(|j| (t51[j] as *const u8) as *const u8);
			let t52 = mul64(splat64(8u64), x12);
			let t53 = add64(splat64(16u64), t52);
			let t54 = add64(x11, splat64(320u64));
			let t55: [usize; 32] = core::array::from_fn(|j| t49[j].wrapping_add((320u64) as u64 as usize));
			sta_u64(t54, live, t53);
			let t56 = add64(x11, splat64(328u64));
			let t57: [usize; 32] = core::array::from_fn(|j| t49[j].wrapping_add((328u64) as u64 as usize));
			sta_u64(t56, live, x12);
			let t58 = add64(x10, splat64(336u64));
			let t59: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((336u64) as u64 as usize));
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
			let t62 = cat_w(t60, t61);
			let t63 = add64(t58, t62);
			x13 = lda_u64(t63, live);
			let t64 = mul64(x13, x13);
			let t65 = add64(x11, splat64(336u64));
			let t66: [usize; 32] = core::array::from_fn(|j| t49[j].wrapping_add((336u64) as u64 as usize));
			let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
			let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
			let t69 = cat_w(t67, t68);
			let t70 = add64(t65, t69);
			sta_u64(t70, live, t64);
		}
	}
}

/// `k0_doc`.
#[inline(never)]
pub(super) unsafe fn icdd31180e52d8fa3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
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
	let t13 = mul_r(t0, x3);
	let t14 = splat(4u32);
	let t15 = add_r(t13, t14);
	let t16 = mul_r(t0, t15);
	let t17 = add_r(t5, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x1, cat_w(t18, [Z; 8]));
	let t20 = lda_u64(t19, live);
	let t21 = mul_r(t0, x3);
	let t22 = splat(2u32);
	let t23 = add_r(t21, t22);
	let t24 = mul_r(t0, t23);
	let t25 = add_r(t5, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(x1, cat_w(t26, [Z; 8]));
	let t28 = lda_u64(t27, live);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = i335cdf2d5e145d93(l, lid0, live, t30, t29);
	let t32 = mul_r(t0, x3);
	let t33 = splat(6u32);
	let t34 = add_r(t32, t33);
	let t35 = mul_r(t0, t34);
	let t36 = add_r(t5, t35);
	let t37: [uint32x4_t; 8] = lo(t36);
	let t38 = add64(x1, cat_w(t37, [Z; 8]));
	let t39 = lda_u64(t38, live);
	let t40 = mul_r(t0, x3);
	let t41 = splat(3u32);
	let t42 = add_r(t40, t41);
	let t43 = mul_r(t0, t42);
	let t44 = add_r(t5, t43);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46 = add64(x1, cat_w(t45, [Z; 8]));
	let t47 = lda_u64(t46, live);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat64(((arg0) as usize as u64));
	let t50 = i335cdf2d5e145d93(l, lid0, live, t49, t48);
	let t51 = iefe777c103654daa(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `k0_pass_keep_inner`.
#[inline(never)]
pub(super) unsafe fn ice3e7a381ffee9bc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [[Z; 8]; 15];
	let [mut x10, mut x11, mut x12, mut x16] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t4 = [Z; 8];
	x7 = t4;
	let t5 = iota(gid0);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t6, &mut x7);
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x8, t7);
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = splat(a0);
		let t10 = mul_r(x8, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t10[r]));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t10[r]));
		let t13 = cat_w(t11, t12);
		arg1_w = add64(arg1_w, t13);
		let t14 = addrs_w(arg1_w, live);
		let t15 = splat(a1);
		let t16 = mul_r(x8, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		arg2_w = add64(arg2_w, cat_w(t17, [Z; 8]));
		let t18 = addrs_w(arg2_w, live);
		let t19 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t20 = mul_r(x8, t19);
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t20[r]));
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t20[r]));
		let t23 = cat_w(t21, t22);
		arg4_w = add64(arg4_w, t23);
		let t24 = addrs_w(arg4_w, live);
		let t25 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t26 = mul_r(x8, t25);
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t26[r]));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t26[r]));
		let t29 = cat_w(t27, t28);
		arg5_w = add64(arg5_w, t29);
		let t30 = addrs_w(arg5_w, live);
		let t31 = splat(32u32);
		let t32 = mul_r(x7, t31);
		x9 = sub_r(t5, t32);
		let t33 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t34: [usize; 32] = core::array::from_fn(|j| t24[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t35 = ldj_u32(|j| (t34[j] as *const u8) as *const u8);
		let t36 = cge_r(x9, t35);
		let t37 = bic_r(live, t36);
		let mut t38: [uint32x4_t; 8] = t36;
		if any(&t37) {
			let t39 = i1a84ecdfbff114bd(l, lid0, t37, arg5_w);
			t38 = bsl_r(t37, t39, t38);
		}
		let t40 = and_r(live, t38);
		{
			live = bic_r(live, t40);
		}
		if any(&live) {
			let t41 = add64(arg1_w, splat64((2u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			x10 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t45 = addrs_w(x10, live);
			let t46 = add64(x10, splat64(320u64));
			let t47: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((320u64) as u64 as usize));
			let t48 = ldj_u64(|j| (t47[j] as *const u8) as *const u8);
			let t49 = ne64(t48, splat64(18446744073709551615u64));
			let t50 = and_r(live, t49);
			{
				live = bic_r(live, t50);
			}
			if any(&live) {
				let t51 = add64(arg1_w, splat64((12u64).wrapping_mul(4u64)));
				let t52: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(((12u64).wrapping_mul(4u64)) as u64 as usize));
				let t53 = ldj_u32(|j| (t52[j] as *const u8) as *const u8);
				let t54 = splat64(((arg0) as usize as u64));
				x11 = if7427150a26a82ee(l, lid0, live, t54, t53);
				let t55 = addrs_w(x11, live);
				let t56 = add64(arg1_w, splat64((3u64).wrapping_mul(4u64)));
				let t57: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(((3u64).wrapping_mul(4u64)) as u64 as usize));
				let t58 = ldj_u32(|j| (t57[j] as *const u8) as *const u8);
				let t59 = splat64(((arg0) as usize as u64));
				x12 = if7427150a26a82ee(l, lid0, live, t59, t58);
				let t60 = addrs_w(x12, live);
				x13 = 0u32;
				let mut t61 = live;
				loop {
					// Lanes part: each its own rounds.
					let t62 = i3c6dc8bcdedbe1e6(l, lid0, t61, x12);
					let t63 = splat(x13);
					let t64 = clt_r(t63, t62);
					t61 = and_r(t61, t64);
					if !(any(&t61)) { break; }
					let mut t65 = [Z; 8];
					let t66 = splat(x13);
					let t67 = if618bfd2adfeebd2(l, lid0, t61, x12, t66);
					let t68: [uint32x4_t; 8] = lo(t67);
					x14 = i2ea74c3d9427f759(l, lid0, t61, x11, t68);
					let t69 = ceq_r(x14, t7);
					let t70 = and_r(t61, t69);
					if any(&t70) {
						t65 = orr_r(t65, t70);
					}
					let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t61[r], live[r]), t65[r]));
					if any(&t71) {
						let t72: [uint32x4_t; 8] = lo(x14);
						let t73 = add64(x11, cat_w(t72, [Z; 8]));
						sta_u32(t73, t71, t7);
						let t74 = add64(x11, splat64(376u64));
						let t75: [usize; 32] = core::array::from_fn(|j| t55[j].wrapping_add((376u64) as u64 as usize));
						let t76 = ldj_u64(|j| (t75[j] as *const u8) as *const u8);
						let t77: [uint32x4_t; 8] = lo(t76);
						let t78 = splat(8u32);
						let t79 = add_r(x14, t78);
						let t80: [uint32x4_t; 8] = lo(t79);
						let t81 = add64(x11, cat_w(t80, [Z; 8]));
						sta_u32(t81, t71, t77);
						let t82 = add64(x11, splat64(376u64));
						let t83: [usize; 32] = core::array::from_fn(|j| t55[j].wrapping_add((376u64) as u64 as usize));
						let t84 = cat_w(lo(x14), [Z; 8]);
						sta_u64(t82, t71, t84);
					}
					let t85 = and_r(t61, live);
					let t86 = x13;
					x13 = (x13).wrapping_add(1u32);
				}
				if any(&live) {
					x15 = 0u32;
					let mut t87 = live;
					loop {
						// Lanes part: each its own rounds.
						let t88 = splat(if ((x15) < (8u32)) { u32::MAX } else { 0 });
						t87 = and_r(t87, t88);
						if !(any(&t87)) { break; }
						let t89 = add64(x10, splat64((((352u32).wrapping_add((4u32).wrapping_mul(x15))) as u64)));
						let t90: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add(((((352u32).wrapping_add((4u32).wrapping_mul(x15))) as u64)) as u64 as usize));
						let t91 = ldj_u32(|j| (t90[j] as *const u8) as *const u8);
						let t92 = ceq_r(t91, t7);
						let t93 = and_r(t87, t92);
						{
							live = bic_r(live, t93);
						}
						let t94 = and_r(t87, live);
						let t95 = x15;
						x15 = (x15).wrapping_add(1u32);
						t87 = and_r(t87, live);
					}
					if any(&live) {
						x16 = i1430872f3bdc90eb(l, lid0, live, arg0, arg2_w);
						let t96 = addrs_w(x16, live);
						x17 = ifa3c062e7d5a68c9(l, lid0, live, x16);
						x18 = i394eac75ede6698c(l, lid0, live, x10, x17);
						x19 = t4;
						x20 = 0u32;
						let mut t97 = live;
						loop {
							// Lanes part: each its own rounds.
							let t98 = splat(x20);
							let t99 = clt_r(t98, x17);
							t97 = and_r(t97, t99);
							if !(any(&t97)) { break; }
							let t100 = add64(x10, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)));
							let t101: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)) as u64 as usize));
							x21 = ldj_u32(|j| (t101[j] as *const u8) as *const u8);
							let t102 = splat(x20);
							let t103 = ie796b11575408d11(l, lid0, t97, x16, t102);
							x22 = lo(t103);
							x23 = 64u32;
							x24 = i2ea74c3d9427f759(l, lid0, t97, x11, x22);
							let t104 = add64(x11, splat64(376u64));
							let t105: [usize; 32] = core::array::from_fn(|j| t55[j].wrapping_add((376u64) as u64 as usize));
							let t106 = ldj_u64(|j| (t105[j] as *const u8) as *const u8);
							x25 = lo(t106);
							let t107 = cne_r(x24, t7);
							let t108 = splat(24u32);
							let t109 = add_r(x24, t108);
							let t110: [uint32x4_t; 8] = lo(t109);
							let t111 = add64(x11, cat_w(t110, [Z; 8]));
							let t112 = lda_u32(t111, t97);
							let t113 = splat(8u32);
							let t114 = cne_r(t112, t113);
							let t115 = and_r(t107, t114);
							let t116 = and_r(t97, t115);
							{
								x24 = bsl_r(t116, t7, x24);
							}
							let t117 = ceq_r(x24, t7);
							let t118 = cne_r(x25, t4);
							let t119 = and_r(t117, t118);
							let t120 = add_r(x25, t108);
							let t121: [uint32x4_t; 8] = lo(t120);
							let t122 = add64(x11, cat_w(t121, [Z; 8]));
							let t123 = lda_u32(t122, t97);
							let t124 = ceq_r(t123, t113);
							let t125 = and_r(t119, t124);
							let mut t126 = [Z; 8];
							let t127 = and_r(t97, t125);
							let t128 = bic_r(t97, t125);
							{
								t126 = bsl_r(t127, x25, t126);
							}
							{
								t126 = bsl_r(t128, t7, t126);
							}
							x26 = t126;
							let t129 = cne_r(x24, t7);
							let mut t130 = [Z; 8];
							let t131 = and_r(t97, t129);
							let t132 = bic_r(t97, t129);
							{
								t130 = bsl_r(t131, t4, t130);
							}
							if any(&t132) {
								let t133 = i161a2983fb23b35a(l, lid0, t132, x11);
								let t134 = cne_r(x26, t7);
								let mut t135 = [Z; 8];
								let t136 = and_r(t132, t134);
								let t137 = bic_r(t132, t134);
								{
									t135 = bsl_r(t136, t4, t135);
								}
								{
									let t138 = splat(x23);
									t135 = bsl_r(t137, t138, t135);
								}
								let t139 = add_r(t133, t135);
								t130 = bsl_r(t132, t139, t130);
							}
							x27 = t130;
							let t140 = cgt_r(x27, t4);
							let t141 = and_r(t97, t140);
							let mut t142: [uint32x4_t; 8] = t140;
							if any(&t141) {
								let t143 = add64(x11, splat64(352u64));
								let t144: [usize; 32] = core::array::from_fn(|j| t55[j].wrapping_add((352u64) as u64 as usize));
								let t145 = ldj_u64(|j| (t144[j] as *const u8) as *const u8);
								let t146: [uint32x4_t; 8] = lo(t145);
								let t147 = splat(384u32);
								let t148 = add_r(t147, t146);
								let t149 = add_r(t148, x27);
								let t150 = cat_w(lo(t149), [Z; 8]);
								let t151 = i00c949f16db3b92a(l, lid0, t141, arg5_w, 12u32, t150);
								let t152 = mvn_r(t151);
								t142 = bsl_r(t141, t152, t142);
							}
							let t153 = and_r(t97, t142);
							{
								live = bic_r(live, t153);
							}
							let t154 = and_r(t97, live);
							if any(&t154) {
								let t155 = ceq_r(x24, t7);
								let t156 = and_r(t154, t155);
								{
									i67b4a3493b17f59b(l, lid0, t156, x11);
								}
								let t157 = cne_r(x26, t7);
								let t158 = and_r(t154, t157);
								{
									let t159 = add_r(x26, t113);
									let t160: [uint32x4_t; 8] = lo(t159);
									let t161 = add64(x11, cat_w(t160, [Z; 8]));
									let t162 = lda_u32(t161, t158);
									let t163 = add64(x11, splat64(376u64));
									let t164: [usize; 32] = core::array::from_fn(|j| t55[j].wrapping_add((376u64) as u64 as usize));
									let t165 = cat_w(lo(t162), [Z; 8]);
									sta_u64(t163, t158, t165);
								}
								let t166 = ceq_r(x24, t7);
								let t167 = ceq_r(x26, t7);
								x28 = and_r(t166, t167);
								let t168 = cne_r(x24, t7);
								let mut t169 = [Z; 8];
								let t170 = and_r(t154, t168);
								let t171 = bic_r(t154, t168);
								{
									t169 = bsl_r(t170, x24, t169);
								}
								{
									let t172 = cne_r(x26, t7);
									let mut t173 = [Z; 8];
									let t174 = and_r(t171, t172);
									let t175 = bic_r(t171, t172);
									{
										t173 = bsl_r(t174, x26, t173);
									}
									{
										let t176 = add64(x11, splat64(352u64));
										let t177: [usize; 32] = core::array::from_fn(|j| t55[j].wrapping_add((352u64) as u64 as usize));
										let t178 = ldj_u64(|j| (t177[j] as *const u8) as *const u8);
										let t179: [uint32x4_t; 8] = lo(t178);
										let t180 = splat(384u32);
										let t181 = add_r(t180, t179);
										t173 = bsl_r(t175, t181, t173);
									}
									t169 = bsl_r(t171, t173, t169);
								}
								x29 = t169;
								let t182 = splat(4u32);
								let t183 = add_r(x29, t182);
								let t184: [uint32x4_t; 8] = lo(t183);
								let t185 = add64(x11, cat_w(t184, [Z; 8]));
								sta_u32(t185, t154, t4);
								x30 = 0u32;
								loop {
									// Rounds of one condition: every lane goes on.
									if !(((x30) < (4u32))) { break; }
									let t186: [uint32x4_t; 8] = lo(x29);
									let t187 = add64(x11, cat_w(t186, [Z; 8]));
									let t188 = add64(t187, splat64(8u64));
									let t189 = add64(t188, splat64((((2u32).wrapping_mul(x30)) as u64)));
									let t190 = splat(((0u16) as u32));
									sta_u16(t189, t154, t190);
									let t191 = x30;
									x30 = (x30).wrapping_add(1u32);
								}
								let t192 = add_r(x29, t108);
								let t193: [uint32x4_t; 8] = lo(t192);
								let t194 = add64(x11, cat_w(t193, [Z; 8]));
								sta_u32(t194, t154, t113);
								let t195 = splat(28u32);
								let t196 = add_r(x29, t195);
								let t197: [uint32x4_t; 8] = lo(t196);
								let t198 = add64(x11, cat_w(t197, [Z; 8]));
								sta_u32(t198, t154, t4);
								x31 = 0u32;
								loop {
									// Rounds of one condition: every lane goes on.
									if !(((x31) < (8u32))) { break; }
									let t199 = add_r(x19, x21);
									let t200 = i06a91349470a5fc5(l, lid0, t154, x10, x17, x18, t199, x31);
									let t201 = i06a91349470a5fc5(l, lid0, t154, x10, x17, x18, x19, x31);
									let t202 = sub_r(t200, t201);
									let t203 = add_r(x29, t31);
									let t204 = splat((4u32).wrapping_mul(x31));
									let t205 = add_r(t203, t204);
									let t206: [uint32x4_t; 8] = lo(t205);
									let t207 = add64(x11, cat_w(t206, [Z; 8]));
									sta_u32(t207, t154, t202);
									let t208 = x31;
									x31 = (x31).wrapping_add(1u32);
								}
								let t209: [uint32x4_t; 8] = lo(x29);
								let t210 = add64(x11, cat_w(t209, [Z; 8]));
								sta_u32(t210, t154, x22);
								let t211 = and_r(t154, x28);
								{
									let t212 = splat(x23);
									let t213 = add_r(x29, t212);
									let t214 = splat(384u32);
									let t215 = sub_r(t213, t214);
									let t216 = add64(x11, splat64(352u64));
									let t217: [usize; 32] = core::array::from_fn(|j| t55[j].wrapping_add((352u64) as u64 as usize));
									let t218 = cat_w(lo(t215), [Z; 8]);
									sta_u64(t216, t211, t218);
								}
								let t219 = ceq_r(x24, t7);
								let t220 = and_r(t154, t219);
								{
									i3cdb25f3f3ce213e(l, lid0, t220, x11, x29);
								}
								x19 = add_r(x19, x21);
							}
							let t221 = and_r(t97, live);
							let t222 = x20;
							x20 = (x20).wrapping_add(1u32);
							t97 = and_r(t97, live);
						}
					}
				}
			}
		}
	}
}

/// `merge_seal_items_n`.
#[inline(always)]
pub(super) unsafe fn icec580bc440f8f86(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

