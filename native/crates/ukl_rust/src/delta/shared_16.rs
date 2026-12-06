//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_enc_items_inner`.
pub(super) unsafe fn i55d89b8fa9aada0e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i77af2356d3756bb7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i77af2356d3756bb7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `ukl_sg_inclusive_sum_ref`.
pub(super) unsafe fn i55f9ebaafbad9858(l: &Launch, lid0: u32, k: R<2>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 1u32;
	loop {
		if !(x2 < 8u32) { break; }
		x3 = if6a0d53e184e9146(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = live & t1;
		{
			let t3 = x0 + x3;
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}

/// `k0_reindex`.
pub(super) unsafe fn i5628afa93e096e5a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = Z2;
		let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t6 = words2(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		x5 = x5.wrapping_add(x3);
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z2;
	let t10 = ceq_r(t8, t9);
	let t11 = live & t10;
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14 = clt_r(x7, t13);
			let t15 = t14 & t11;
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17 = x7 + t16;
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20 = cle_r(t19, t16);
			let t21 = t11 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, x7);
				let t24 = ld_u32(x0 as *const u8, t23, 1);
				let t25 = splat(4294967295u32);
				let t26 = cne_r(t24, t25);
				t22 = bsl_r(t21, t26, t22);
			}
			let t27 = t22 & t11;
			if any(&t27) {
				let t28 = bits(&t11);
				let t29 = words2(x7);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					ib82c6cb66658fbd0(l, lid0, splat(u32::MAX), x0, t29[j]);
				}
			}
			let t31: R<2>;
			let t32 = bits(&t11);
			let t33 = words2(x7);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i691bc2074e04df60(l, lid0, splat(u32::MAX), x0, t33[j]);
				t34[j] = t36;
			}
			t31 = regs2(t34);
			x7 = t31;
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
}

/// `wv_key_hash`.
pub(super) unsafe fn i564e14d94ddf54b0(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut [R<4>; 16], x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = t0 ^ x0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = x4 as usize;
		x5 = (*x1)[t4];
		let t5: R<2> = lo(x5);
		let t6 = x3 ^ t5;
		let t7 = splat(2246822519u32);
		let t8 = t6 * t7;
		x3 = bsl_r(t1, t8, x3);
		let t9 = shr64(x5, 32u64 as u32);
		let t10: R<2> = lo(t9);
		let t11 = x3 ^ t10;
		let t12 = splat(3266489917u32);
		let t13 = t11 * t12;
		x3 = bsl_r(t1, t13, x3);
		let t14 = t1 & live;
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t16;
	return res;
}

/// `own_get`.
pub(super) unsafe fn i568a0c6776401c6e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 120);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = i599791473095fe86(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 120);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 120);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `span_set`.
pub(super) unsafe fn i56bee6919b727b41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) {
	let mut x5 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w(lo(t1), Z2);
	let t2 = Z2;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t8, Z2) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[2]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[3]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<2> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4))]);
		let t15: R<2> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4))]);
		let t16 = cat_w(t14, t15);
		let t17: R<2> = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18 = words2(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20 = x1 + t19;
	let t21 = words2(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `wave_retract_write_items_n`.
#[inline]
pub(super) unsafe fn i572007173314cc42(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = id97af64fc56f8a79(l, lid0, live, t0);
	return res;
}

/// `ch_loc_col`.
#[inline]
pub(super) unsafe fn i573ef13bf854d876(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	let t1 = splat(255u32);
	res = t0 & t1;
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn i574402ca4f9f3774(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 32], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>);
	return res;
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn i574d8ee121029aee(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_max(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `st_op`.
#[inline]
pub(super) unsafe fn i57573a10148c7564(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	res = lda_u32(t1, live);
	return res;
}

/// `src_of`.
pub(super) unsafe fn i57a1c2a52ee79454(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 48]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: *const u8 = core::ptr::null();
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let [mut x6, mut x4_44] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		let t1 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_44 = splat(t1);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t2 = [[0u8; 48]; 8];
		let t3 = words2(x4_44);
		for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t5 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t6 = idd17666eae9f8eed(l, lid0, live, t5);
	let t7: u32;
	if t6 {
		t7 = 344u32;
	} else {
		t7 = 432u32;
	}
	x4_24 = t4.wrapping_add((t7 as u64) as usize);
	x4_44 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t8 = splat64(arg0 as usize as u64);
		let t9 = ic82fd22c545d7b01(l, lid0, live, t8, x6);
		let t10 = iota(0u32);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		let t15 = t12 - t14;
		let t16 = i20da1b892bfed53a(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		let t17 = t15 + t16;
		x4_44 = x4_44 + t17;
		let t18 = ix_on(live, t10);
		x6 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t19 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t20 = [[0u8; 48]; 8];
	let t21 = words2(x4_44);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t20[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t20[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t20[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t20[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t20[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t20[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t20[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t21[j]); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn i57a6eceac9460216(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = iae06198180520a54(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae06198180520a54(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `wv_room_value`.
pub(super) unsafe fn i57c85fee6628e56a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = t0 * x1;
	let t2 = splat(384u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u64(t5, live);
	return res;
}

/// `sk_rho`.
pub(super) unsafe fn i57e3d928ef3cb995(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_shl(8u64 as u32) | 128u64;
	x2 = 0u32;
	loop {
		if !((x1 & 9223372036854775808u64) == 0u64) { break; }
		x1 = x1.wrapping_shl(1u64 as u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `intern_scan_items_n`.
#[inline]
pub(super) unsafe fn i57ef14194d3e33ab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ch_first2`.
pub(super) unsafe fn i58101d936f54d633(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>, x3: R<4>) -> R<2> {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x1) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = idb88899c82cb6d22(l, lid0, live, x0, x1, 0u32, x2, 1u32, x3);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	res = ia1e5bde1aff41bb7(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	return res;
}

/// `perm_span`.
pub(super) unsafe fn i581794477f5ef7a3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> [[u8; 8]; 8] {
	let [mut x4, mut x5_0, mut x5_4] = [Z2; 3];
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x2 = x0 + splat64(8u64);
	let t0 = addrs_w(x2, live);
	x3 = x0 + splat64(72u64);
	let t1 = addrs_w(x3, live);
	x4 = i47ada9de22539ade(l, lid0, live, x2, x1);
	let t2 = Z2;
	x5_0 = t2;
	x5_4 = t2;
	x5_0 = t2;
	x5_4 = t2;
	let t3 = ia91eaf7b013fae08(l, lid0, live, x2);
	let t4 = clt_r(x4, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7: R<4>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words4(x2);
			let t10 = words2(x4);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = regs4(t11);
		} else {
			t7 = i9429ea1a8ac414d9(l, lid0, t5, x2, x4);
		}
		let t15 = eq64(t7, x1);
		t6 = bsl_r(t5, t15, t6);
	}
	let t16 = live & t6;
	{
		let t17: R<4>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = words4(x3);
			let t20 = words2(x4);
			let mut t21 = [0u32; 16];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				let t24: u64 = t23 as u64;
				t21[j] = t24 as u32;
				t21[8 + j] = (t24 >> 32) as u32;
			}
			t17 = regs4(t21);
		} else {
			t17 = i9429ea1a8ac414d9(l, lid0, t16, x3, x4);
		}
		let t25: R<2> = lo(t17);
		x5_0 = bsl_r(t16, t25, x5_0);
		let t26 = splat(1u32);
		let t27 = x4 + t26;
		let t28: R<4>;
		let t29 = bits(&t16);
		if t29.count_ones() <= 2 {
			let t30 = words4(x3);
			let t31 = words2(t27);
			let mut t32 = [0u32; 16];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				let t35: u64 = t34 as u64;
				t32[j] = t35 as u32;
				t32[8 + j] = (t35 >> 32) as u32;
			}
			t28 = regs4(t32);
		} else {
			t28 = i9429ea1a8ac414d9(l, lid0, t16, x3, t27);
		}
		let t36: R<2> = lo(t28);
		x5_4 = bsl_r(t16, t36, x5_4);
	}
	let mut t37 = [[0u8; 8]; 8];
	let t38 = words2(x5_0);
	let t39 = words2(x5_4);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t38[j]); (t37[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t39[j]); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `enc_stats`.
pub(super) unsafe fn i5818e9d9f297462b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned((x0.wrapping_add((x1 as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(48u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(60u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(64u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(72u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(80u32) as u64) as usize) as *const i64).read_unaligned());
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `bloom_x`.
pub(super) unsafe fn i5845be1e213cca04(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			t5 = ie9863a6d6cb49d5e(l, lid0, t0, x0, x2);
		}
		let t11 = splat(16u32);
		let t12 = ceq_r(t5, t11);
		let t13 = t0 & t12;
		let mut t14: R<2> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = x1 + t13;
			let t16 = Z2;
			let t17 = ceq_r(t15, t16);
			t14 = bsl_r(t13, t17, t14);
		}
		let t18 = t0 & t14;
		{
			let t19 = splat(x2);
			res = bsl_r(t18, t19, res);
			live = live & !t18;
		}
		let t20 = t0 & live;
		let t21 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `wave_map_write_items_inner`.
pub(super) unsafe fn i586d16cb758a3c5f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i11d50d86c899ec10(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i11d50d86c899ec10(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `xt_full`.
pub(super) unsafe fn i58996f2dfd8eb505(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>) -> [[u8; 120]; 8] {
	let mut x12 = [[0u8; 120]; 8];
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words2(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words2(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words2(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words2(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words2(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words2(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words2(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words2(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words2(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words2(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `runs_row_digest`.
pub(super) unsafe fn i58ce394256808edd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i61236e0dd72aa90f(l, lid0, live, x0);
	loop {
		let t0 = splat(x3);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = splat(x3);
		let t4 = i1c5ec8f209decd30(l, lid0, live, x0, x1, t3);
		let t5 = splat64(0u64);
		x2 = icc0936314fd6ce59(l, lid0, live, t5, 0u32, x2, t4);
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t7 = splat64(0u64);
	let t8 = splat64(24301u64);
	res = icc0936314fd6ce59(l, lid0, live, t7, 0u32, x2, t8);
	return res;
}

/// `enc_of`.
pub(super) unsafe fn i58ebfb7a7ad898be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) -> [u8; 192] {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 192];
	let mut live = k;
	let mut res: [u8; 192] = [0u8; 192];
	if !any(&live) { return res; }
	let t0 = i120d37b0b793a85f(l, lid0, live, x0, x2);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	if any(&live) { core::ptr::copy(x3, (x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u8, 104); }
	let t1 = ice860f928a9372d0(l, lid0, live, a0, 32u32, a1, a2);
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(t1);
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 192]).read_unaligned();
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i5908cac83b4beef2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = iff4ebd37a1d09a7a(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t1[r]), vreinterpretq_s32_u32(t2[r]))));
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	} else {
		let t4 = ie6024811b42918d3(l, lid0, live, x0, x2, x3);
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	}
	res = tst_r(t0, t0);
	return res;
}

/// `sk_atomic_add`.
#[inline]
pub(super) unsafe fn i5913919535e29cd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>) {
	let mut live = k;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x0i[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x0i[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i53c6808f93654530(l, lid0, live, t4, x1);
}

/// `layer_get`.
pub(super) unsafe fn i594446d77c34e6b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	i2dbb1acd05ccc691(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1 = x1 - t0;
		let t2 = splat64(a2 as usize as u64);
		res = i1c5ec8f209decd30(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = i67a59793b4c671ae(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<4>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6 = x1 - t5;
		let t7 = splat64(a4 as usize as u64);
		t4 = i80d994ca27dbd6c7(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9 = x1 - t8;
		let t10 = splat64(a4 as usize as u64);
		t4 = i65892bd76409583f(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `rl_n`.
#[inline]
pub(super) unsafe fn i5970ec8cf571d498(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xfits`.
pub(super) unsafe fn i598527a20d7b3ad6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(t3);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = regs2(t8);
		} else {
			t4 = icbe997ebadc373c4(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x5);
		let t12 = clt_r(t11, t4);
		t0 = t0 & t12;
		if !any(&t0) { break; }
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i810d499c41928af9(l, lid0, splat(u32::MAX), t15[j], x5);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat(x5);
			t13 = ia1359a0fdae0f49b(l, lid0, t0, x1, t19);
		}
		x6 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<2> = lo(x6);
		let t23 = t21 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t0 & t26;
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 120);
			let t32 = splat(x5);
			let t33 = ia67d20369d5c0b98(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 120);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 120);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 120);
			let t40 = splat(4u32);
			let t41 = x6 + t40;
			let t42: R<2> = lo(t41);
			let t43 = t39 + cat_w(t42, Z2);
			let t44 = lda_u32(t43, t27);
			let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t46 = splat(255u32);
			let t47 = t45 & t46;
			let t48 = ia67d20369d5c0b98(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50 = t27 & t49;
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t50, t51, res);
				live = live & !t50;
			}
		}
		let t52 = t0 & !t26;
		if any(&t52) {
			let t53: R<2>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = words2(x1);
				let mut t56 = [0u32; 8];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = ia7f6d04cbf454a50(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t55[j], x5);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
				}
				t53 = regs2(t56);
			} else {
				t53 = if969683c1ea54330(l, lid0, t52, x0b, x0i, x1, x5);
			}
			let t59 = t52 & t53;
			let mut t60: R<2> = t53;
			if any(&t59) {
				let t61 = ix_on(t59, t1);
				let t62 = ld_u64(x0b as *const u8, t61, 120);
				let t63 = ix_on(t59, t1);
				let t64 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t63, 120);
				let t65 = splat(x5);
				let t66 = ia67d20369d5c0b98(l, lid0, t59, t62, t64, x2, x3, x4, t65);
				let t67 = if085262264d289b7(l, lid0, t59, x0b, x0i, x1, x5);
				let t68 = ne64(t66, t67);
				t60 = bsl_r(t59, t68, t60);
			}
			let t69 = t52 & t60;
			{
				let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t69, t70, res);
				live = live & !t69;
			}
		}
		let t71 = t0 & live;
		let t72 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = live & !live;
	}
	res
}

/// `atom_is`.
pub(super) unsafe fn i5994053939486e99(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = i11cc80dd59980fbb(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = cne_r(t14, t0);
		let t16 = splat(4294967295u32);
		let t17 = cne_r(x8, t16);
		let t18 = t15 & t17;
		t13 = t13 & t18;
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21 = clt_r(t20, x8);
			t19 = t19 & t21;
			if !any(&t19) { break; }
			let t22 = cge_r(x4, x5);
			let t23 = t19 & !t22;
			let mut t24: R<2> = t22;
			if any(&t23) {
				let t25 = splat(x3);
				let t26 = t25 + x4;
				let t27 = ix_on(t23, t26);
				let t28 = ld_u8(a1 as *const u8, t27, 1);
				let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
				let t30 = splat(255u32);
				let t31 = t29 & t30;
				let t32 = cne_r(t28, t31);
				t24 = bsl_r(t23, t32, t24);
			}
			let t33 = t19 & t24;
			{
				let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t33, t34, res);
				live = live & !t33;
			}
			let t35 = t19 & live;
			let t36 = x9;
			x9 = x9.wrapping_add(1u32);
			let t37 = x4;
			x4 = x4 - t35;
			t19 = t19 & live;
		}
		t13 = t13 & live;
	}
	if any(&live) {
		let t38 = ceq_r(x8, t0);
		let t39 = ceq_r(x4, x5);
		let t40 = t38 & t39;
		res = bsl_r(live, t40, res);
		live = live & !live;
	}
	res
}

/// `src_get`.
pub(super) unsafe fn i599791473095fe86(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 120);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = i79cde7c70630e58c(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 120);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 120);
			let t24 = i6fd4fd02b9903dc0(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = id32b86ce211559fa(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `drop_parts_header_inner`.
pub(super) unsafe fn i59b4d47ee293cda3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn i59d2daca6a742d06(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	for j in 0..8 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	return res;
}

/// `probe_past`.
pub(super) unsafe fn i59f38709b2d91b80(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, t4);
		let t8 = id82f446fd66e91d4(l, lid0, t4, x1b, x1i, x2, t7);
		let t9 = x0 + splat64(192u64);
		let t10 = lda_u64(t9, t4);
		let t11 = ge64s(t8, t10);
		t5 = bsl_r(t4, t11, t5);
	}
	res = t5;
	return res;
}

/// `sk_varint`.
pub(super) unsafe fn i5ad7abb50c6bcaf2(l: &Launch, lid0: u32, x0: *const u8) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u8 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x1 = 0u64;
	x2 = 0u32;
	't0: loop {
		if !(x2 < 64u32) { break; }
		x3 = i0f21845251b93e01(l, lid0, x0);
		x1 = x1 | (((x3 as u32) & 127u32) as u64).wrapping_shl((x2 as u64) as u32);
		if ((((((x3) as u32)) & (128u32))) == (0u32)) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
	res = 0u64;
	return res;
}

/// `phase_enckeys`.
pub(super) unsafe fn i5b2ca7b4eb107ddd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z2; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z4; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<2> = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	x3 = R(core::array::from_fn(|r| vandq_u32(t8[r], vdupq_n_u32(1u32))));
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 192);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<2> = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	x4 = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32(-1))));
	let t13 = i6fba4a318daf0acb(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = x2 * t14;
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18 = x6 + t14;
	x7 = i3fbb7c903d16894b(l, lid0, live, t17, t18);
	let t19 = cge_r(x6, x7);
	let t20 = live & t19;
	{
		live = live & !t20;
	}
	if any(&live) {
		let t21 = Z2;
		x8 = i07efd32e0ead7505(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25 = t23 - t24;
		let t26 = i07efd32e0ead7505(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = ib8bc61976d86f639(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29 = cgt_r(x6, t21);
		let mut t30 = Z4;
		let t31 = live & t29;
		let t32 = live & !t29;
		if any(&t31) {
			let t33 = x6 - t24;
			let t34 = i07efd32e0ead7505(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = bsl_w(t31, t34, t30);
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = bsl_w(t32, t35, t30);
		}
		x12 = t30;
		let t36 = i2cd832293d347ab1(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i49603c8a2b0ca8f2(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39 = clt_r(x16, x7);
			t38 = t38 & t39;
			if !any(&t38) { break; }
			x17 = i07efd32e0ead7505(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z4;
			let t42 = t38 & t40;
			let t43 = t38 & !t40;
			{
				t41 = bsl_w(t42, x17, t41);
			}
			{
				t41 = bsl_w(t43, x10, t41);
			}
			x10 = bsl_w(t38, t41, x10);
			let t44 = lt64s(x11, x17);
			let mut t45 = Z4;
			let t46 = t38 & t44;
			let t47 = t38 & !t44;
			{
				t45 = bsl_w(t46, x17, t45);
			}
			{
				t45 = bsl_w(t47, x11, t45);
			}
			x11 = bsl_w(t38, t45, x11);
			let t48 = ceq_r(x16, t21);
			let t49 = ne64(x17, x12);
			let t50 = t48 | t49;
			let mut t51 = Z2;
			let t52 = t38 & t50;
			let t53 = t38 & !t50;
			{
				t51 = bsl_r(t52, t24, t51);
			}
			{
				t51 = bsl_r(t53, t21, t51);
			}
			let t54 = x15 + t51;
			x15 = bsl_r(t38, t54, x15);
			x12 = x17;
			let t55 = i3d2399c3f172273a(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 8];
			let t57 = words4(x13_0);
			let t58 = words4(x13_8);
			for j in 0..8 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = ied962f397d2749ce(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = bsl_w(t38, t61, x13_0);
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = bsl_w(t38, t63, x13_8);
			let mut t64 = [[0u8; 16]; 8];
			let t65 = words4(x14_0);
			let t66 = words4(x14_8);
			for j in 0..8 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[8 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i70098e6a60d7e9a0(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = bsl_w(t38, t69, x14_0);
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = bsl_w(t38, t71, x14_8);
			let t72 = t38 & live;
			let t73 = x16 + t24;
			let t74 = x16;
			x16 = t73;
		}
		x19 = ibea17162546cb275(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t75, 192);
		let t77: R<2> = lo(x19);
		let t78 = t76 + cat_w(t77, Z2);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
		let t81 = splat(8u32);
		let t82 = x19 + t81;
		let t83: R<2> = lo(t82);
		let t84 = t80 + cat_w(t83, Z2);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t85, 192);
		let t87 = splat(16u32);
		let t88 = x19 + t87;
		let t89: R<2> = lo(t88);
		let t90 = t86 + cat_w(t89, Z2);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t91, 192);
		let t93 = splat(24u32);
		let t94 = x19 + t93;
		let t95: R<2> = lo(t94);
		let t96 = t92 + cat_w(t95, Z2);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t97, 192);
		let t99 = splat(32u32);
		let t100 = x19 + t99;
		let t101: R<2> = lo(t100);
		let t102 = t98 + cat_w(t101, Z2);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t103, 192);
		let t105 = splat(40u32);
		let t106 = x19 + t105;
		let t107: R<2> = lo(t106);
		let t108 = t104 + cat_w(t107, Z2);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t109, 192);
		let t111 = splat(56u32);
		let t112 = x19 + t111;
		let t113: R<2> = lo(t112);
		let t114 = t110 + cat_w(t113, Z2);
		sta_u32(t114, live, x15);
	}
}

/// `parts_get`.
pub(super) unsafe fn i5b44927bd5e820af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		t0 = R([t2.0, t3.0, t2.1, t3.1]);
	} else {
		let mut t4 = Z4;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t5 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t6 = (8u32 as usize) * 1;
			t4 = ldj_u64(|j| t5.add(j * t6) as *const u8);
		} else {
			let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t8 = ix_on(live, t7);
			t4 = ld_u64(x0 as *const u8, t8, 1);
		}
		t0 = t4;
	}
	res = t0;
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn i5ba8dd2ae3df323a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x27: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x32, mut x33] = [Z2; 26];
	let [mut x4, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i25e9e3f81f4fd389(l, lid0, live, x0b, x0i, x2);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = i225fad5b05195b47(l, lid0, t7, x0b, x0i, x1b, x1i, x2, &mut (*x3));
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = words4(x4);
			let t12 = words2(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t9 = regs2(t13);
		} else {
			t9 = icd83627117990083(l, lid0, live, x4, x2);
		}
		let t16 = splat(21u32);
		let t17 = cne_r(t9, t16);
		let t18 = live & t17;
		if any(&t18) {
			let mut t19 = t18;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t19, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t20 = splat(4u32);
				res = bsl_r(t19, t20, res);
				live = live & !t19;
				t19 = t19 & live;
				if any(&t19) {
					let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t19 = t19 & t21;
				}
				if !any(&t19) { break; }
			}
		}
		if any(&live) {
			let t22 = splat(4294967295u32);
			x5 = t22;
			let t23 = Z2;
			x6 = t23;
			let t24: R<2>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = words4(x4);
				let t27 = words2(x2);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = regs2(t28);
			} else {
				t24 = iea4eee967b6b08c6(l, lid0, live, x4, x2);
			}
			x7 = t24;
			let mut t31 = live;
			loop {
				let t32 = cne_r(x7, t22);
				t31 = t31 & t32;
				if !any(&t31) { break; }
				let t33: R<2>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = words4(x4);
					let t36 = words2(x7);
					let mut t37 = [0u32; 8];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j]);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = regs2(t37);
				} else {
					t33 = ifba2ebb051417312(l, lid0, t31, x4, x7);
				}
				let t40 = splat(26u32);
				let t41 = ceq_r(t33, t40);
				let t42 = t31 & t41;
				{
					let t43 = ceq_r(x6, t23);
					let mut t44 = Z2;
					let t45 = t42 & t43;
					let t46 = t42 & !t43;
					{
						t44 = bsl_r(t45, x7, t44);
					}
					{
						t44 = bsl_r(t46, x5, t44);
					}
					x5 = bsl_r(t42, t44, x5);
					let t47 = x6;
					x6 = x6 - t42;
				}
				let t48 = t31 & live;
				let t49: R<2>;
				let t50 = bits(&t48);
				if t50.count_ones() <= 2 {
					let t51 = words4(x4);
					let t52 = words2(x2);
					let t53 = words2(x7);
					let mut t54 = [0u32; 8];
					let mut t55 = t50;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t49 = regs2(t54);
				} else {
					t49 = i2ee9ccd76df894b7(l, lid0, t48, x4, x2, x7);
				}
				x7 = t49;
			}
			let t57 = splat(1u32);
			let t58 = cne_r(x6, t57);
			let t59 = live & t58;
			if any(&t59) {
				let mut t60 = t59;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t60, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t61 = splat(5u32);
					res = bsl_r(t60, t61, res);
					live = live & !t60;
					t60 = t60 & live;
					if any(&t60) {
						let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t60 = t60 & t62;
					}
					if !any(&t60) { break; }
				}
			}
			if any(&live) {
				let t63: R<2>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = words4(x4);
					let t66 = words2(x5);
					let mut t67 = [0u32; 8];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 29u32);
						t67[j] = vgetq_lane_u32::<0>(t69[0]);
					}
					t63 = regs2(t67);
				} else {
					t63 = i52a52a764aff6ca5(l, lid0, live, x4, x5, 29u32);
				}
				let t70 = cne_r(t63, t22);
				let t71 = live & t70;
				if any(&t71) {
					let mut t72 = t71;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t72, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t73 = splat(6u32);
						res = bsl_r(t72, t73, res);
						live = live & !t72;
						t72 = t72 & live;
						if any(&t72) {
							let t74 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t72 = t72 & t74;
						}
						if !any(&t72) { break; }
					}
				}
				if any(&live) {
					let t75: R<2>;
					let t76 = bits(&live);
					if t76.count_ones() <= 2 {
						let t77 = words4(x4);
						let t78 = words2(x2);
						let mut t79 = [0u32; 8];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], 28u32);
							t79[j] = vgetq_lane_u32::<0>(t81[0]);
						}
						t75 = regs2(t79);
					} else {
						t75 = i52a52a764aff6ca5(l, lid0, live, x4, x2, 28u32);
					}
					let t82 = cne_r(t75, t22);
					let t83 = live & t82;
					if any(&t83) {
						let mut t84 = t83;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t84, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t85 = splat(7u32);
							res = bsl_r(t84, t85, res);
							live = live & !t84;
							t84 = t84 & live;
							if any(&t84) {
								let t86 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t84 = t84 & t86;
							}
							if !any(&t84) { break; }
						}
					}
					if any(&live) {
						let mut t87 = live;
						loop {
							x9 = ie1bc6075f82523d3(l, lid0, t87, x0b, x0i, x5, &mut x8, &mut (*x3));
							let t88 = cne_r(x9, t22);
							let t89 = t87 & t88;
							{
								res = bsl_r(t89, x9, res);
								live = live & !t89;
							}
							t87 = t87 & live;
							if any(&t87) {
								let t90 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t87 = t87 & t90;
							}
							if !any(&t87) { break; }
						}
						if any(&live) {
							let t91 = ix_on(live, t0);
							let t92 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t91, 296);
							let t93 = cat_w(lo(x2), Z2);
							let t94 = splat64(0i64 as u64);
							i72022d2461ad8206(l, lid0, live, x1b, x1i, 0u32, t92, t93, x8, t94, t94, t94);
							let t95: R<2>;
							let t96 = bits(&live);
							if t96.count_ones() <= 2 {
								let t97 = words4(x4);
								let t98 = words2(x5);
								let mut t99 = [0u32; 8];
								let mut t100 = t96;
								while t100 != 0 {
									let j = t100.trailing_zeros() as usize;
									t100 &= t100 - 1;
									let t101 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], 30u32);
									t99[j] = vgetq_lane_u32::<0>(t101[0]);
								}
								t95 = regs2(t99);
							} else {
								t95 = i52a52a764aff6ca5(l, lid0, live, x4, x5, 30u32);
							}
							x10 = t95;
							let t102 = cne_r(x10, t22);
							let t103 = live & t102;
							if any(&t103) {
								let mut t104 = t103;
								loop {
									let t105 = splat((-1i32) as u32);
									x11 = iad0c1212c4c18ed2(l, lid0, t104, x0b, x0i, x1b, x1i, x2, t105, x10, &mut (*x3));
									let t106 = cne_r(x11, t22);
									let t107 = t104 & t106;
									{
										res = bsl_r(t107, x11, res);
										live = live & !t107;
									}
									t104 = t104 & live;
									if any(&t104) {
										let t108 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t104 = t104 & t108;
									}
									if !any(&t104) { break; }
								}
							}
							if any(&live) {
								let t109: R<2>;
								let t110 = bits(&live);
								if t110.count_ones() <= 2 {
									let t111 = words4(x4);
									let t112 = words2(x2);
									let mut t113 = [0u32; 8];
									let mut t114 = t110;
									while t114 != 0 {
										let j = t114.trailing_zeros() as usize;
										t114 &= t114 - 1;
										let t115 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t111[8 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], 27u32);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = regs2(t113);
								} else {
									t109 = i52a52a764aff6ca5(l, lid0, live, x4, x2, 27u32);
								}
								x12 = t109;
								let t116 = ceq_r(x12, t22);
								let t117 = live & t116;
								{
									res = bsl_r(t117, t22, res);
									live = live & !t117;
								}
								if any(&live) {
									let t118: R<2>;
									let t119 = bits(&live);
									if t119.count_ones() <= 2 {
										let t120 = words4(x4);
										let t121 = words2(x12);
										let mut t122 = [0u32; 8];
										let mut t123 = t119;
										while t123 != 0 {
											let j = t123.trailing_zeros() as usize;
											t123 &= t123 - 1;
											let t124 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t120[8 + j] as u64) << 32 | t120[j] as u64) as usize as *const u8, t121[j]);
											t122[j] = vgetq_lane_u32::<0>(t124[0]);
										}
										t118 = regs2(t122);
									} else {
										t118 = icd83627117990083(l, lid0, live, x4, x12);
									}
									let t125 = splat(23u32);
									let t126 = cne_r(t118, t125);
									let t127 = live & t126;
									if any(&t127) {
										let mut t128 = t127;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t128, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
											let t129 = splat(8u32);
											res = bsl_r(t128, t129, res);
											live = live & !t128;
											t128 = t128 & live;
											if any(&t128) {
												let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t128 = t128 & t130;
											}
											if !any(&t128) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										let t131: R<2>;
										let t132 = bits(&live);
										if t132.count_ones() <= 2 {
											let t133 = words4(x4);
											let t134 = words2(x12);
											let mut t135 = [0u32; 8];
											let mut t136 = t132;
											while t136 != 0 {
												let j = t136.trailing_zeros() as usize;
												t136 &= t136 - 1;
												let t137 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j]);
												t135[j] = vgetq_lane_u32::<0>(t137[0]);
											}
											t131 = regs2(t135);
										} else {
											t131 = iea4eee967b6b08c6(l, lid0, live, x4, x12);
										}
										x14 = t131;
										let mut t138 = live;
										loop {
											let t139 = cne_r(x14, t22);
											t138 = t138 & t139;
											if !any(&t138) { break; }
											let mut t140 = Z2;
											let t141: R<2>;
											let t142 = bits(&t138);
											if t142.count_ones() <= 2 {
												let t143 = words4(x4);
												let t144 = words2(x14);
												let mut t145 = [0u32; 8];
												let mut t146 = t142;
												while t146 != 0 {
													let j = t146.trailing_zeros() as usize;
													t146 &= t146 - 1;
													let t147 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
													t145[j] = vgetq_lane_u32::<0>(t147[0]);
												}
												t141 = regs2(t145);
											} else {
												t141 = i2ec516cdbf5d05e8(l, lid0, t138, x4, x14);
											}
											let t148 = !t141;
											let t149 = t138 & t148;
											if any(&t149) {
												t140 = t140 | t149;
											}
											let t150: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t138[r], live[r]), t140[r])));
											if any(&t150) {
												let t151: R<2>;
												let t152 = bits(&t150);
												if t152.count_ones() <= 2 {
													let t153 = words4(x4);
													let t154 = words2(x14);
													let mut t155 = [0u32; 8];
													let mut t156 = t152;
													while t156 != 0 {
														let j = t156.trailing_zeros() as usize;
														t156 &= t156 - 1;
														let t157 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
														t155[j] = vgetq_lane_u32::<0>(t157[0]);
													}
													t151 = regs2(t155);
												} else {
													t151 = icd83627117990083(l, lid0, t150, x4, x14);
												}
												x15 = t151;
												let t158 = splat(25u32);
												let t159 = ceq_r(x15, t158);
												let t160 = t150 & t159;
												if any(&t160) {
													let mut t161 = t160;
													loop {
														let t162 = ix_on(t161, t0);
														let t163 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t162, 296);
														x16 = ic6af7eca94422418(l, lid0, t161, x0b, x0i, x1b, x1i, x2, x13, t163, x14, &mut (*x3));
														let t164 = cne_r(x16, t22);
														let t165 = t161 & t164;
														{
															res = bsl_r(t165, x16, res);
															live = live & !t165;
														}
														t161 = t161 & live;
														if any(&t161) {
															let t166 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
															t161 = t161 & t166;
														}
														if !any(&t161) { break; }
													}
												}
												let t167 = t150 & !t159;
												if any(&t167) {
													let t168 = splat(26u32);
													let t169 = ceq_r(x15, t168);
													let t170 = t167 & t169;
													if any(&t170) {
														let t171: R<2>;
														let t172 = bits(&t170);
														if t172.count_ones() <= 2 {
															let t173 = words4(x4);
															let t174 = words2(x14);
															let mut t175 = [0u32; 8];
															let mut t176 = t172;
															while t176 != 0 {
																let j = t176.trailing_zeros() as usize;
																t176 &= t176 - 1;
																let t177 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t173[8 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], 33u32);
																t175[j] = vgetq_lane_u32::<0>(t177[0]);
															}
															t171 = regs2(t175);
														} else {
															t171 = i52a52a764aff6ca5(l, lid0, t170, x4, x14, 33u32);
														}
														x17 = t171;
														let t178 = ceq_r(x17, t22);
														let t179 = t170 & t178;
														if any(&t179) {
															let mut t180 = t179;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t180, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t181 = splat(9u32);
																res = bsl_r(t180, t181, res);
																live = live & !t180;
																t180 = t180 & live;
																if any(&t180) {
																	let t182 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t180 = t180 & t182;
																}
																if !any(&t180) { break; }
															}
														}
														let t183: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t170[r], live[r]), t140[r])));
														if any(&t183) {
															let t184: R<2>;
															let t185 = bits(&t183);
															if t185.count_ones() <= 2 {
																let t186 = words4(x4);
																let t187 = words2(x17);
																let mut t188 = [0u32; 8];
																let mut t189 = t185;
																while t189 != 0 {
																	let j = t189.trailing_zeros() as usize;
																	t189 &= t189 - 1;
																	let t190 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t186[8 + j] as u64) << 32 | t186[j] as u64) as usize as *const u8, t187[j]);
																	t188[j] = vgetq_lane_u32::<0>(t190[0]);
																}
																t184 = regs2(t188);
															} else {
																t184 = icd83627117990083(l, lid0, t183, x4, x17);
															}
															let t191 = cne_r(t184, t158);
															let t192 = t183 & t191;
															if any(&t192) {
																let mut t193 = t192;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t193, x17, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																	let t194 = splat(10u32);
																	res = bsl_r(t193, t194, res);
																	live = live & !t193;
																	t193 = t193 & live;
																	if any(&t193) {
																		let t195 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t193 = t193 & t195;
																	}
																	if !any(&t193) { break; }
																}
															}
															let t196: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t183[r], live[r]), t140[r])));
															if any(&t196) {
																let mut t197 = t196;
																loop {
																	let t198 = ix_on(t197, t0);
																	let t199 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t198, 296);
																	x18 = ic6af7eca94422418(l, lid0, t197, x0b, x0i, x1b, x1i, x2, x13, t199, x17, &mut (*x3));
																	let t200 = cne_r(x18, t22);
																	let t201 = t197 & t200;
																	{
																		res = bsl_r(t201, x18, res);
																		live = live & !t201;
																	}
																	t197 = t197 & live;
																	if any(&t197) {
																		let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t197 = t197 & t202;
																	}
																	if !any(&t197) { break; }
																}
															}
														}
													}
													let t203 = t167 & !t169;
													if any(&t203) {
														let t204 = splat(27u32);
														let t205 = ceq_r(x15, t204);
														let t206 = t203 & t205;
														if any(&t206) {
															let t207: R<2>;
															let t208 = bits(&t206);
															if t208.count_ones() <= 2 {
																let t209 = words4(x4);
																let t210 = words2(x14);
																let mut t211 = [0u32; 8];
																let mut t212 = t208;
																while t212 != 0 {
																	let j = t212.trailing_zeros() as usize;
																	t212 &= t212 - 1;
																	let t213 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t209[8 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
																	t211[j] = vgetq_lane_u32::<0>(t213[0]);
																}
																t207 = regs2(t211);
															} else {
																t207 = i52a52a764aff6ca5(l, lid0, t206, x4, x14, 35u32);
															}
															x19 = t207;
															let t214 = ceq_r(x19, t22);
															let t215 = t206 & t214;
															if any(&t215) {
																let mut t216 = t215;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t216, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																	let t217 = splat(11u32);
																	res = bsl_r(t216, t217, res);
																	live = live & !t216;
																	t216 = t216 & live;
																	if any(&t216) {
																		let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t216 = t216 & t218;
																	}
																	if !any(&t216) { break; }
																}
															}
															let t219: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t206[r], live[r]), t140[r])));
															if any(&t219) {
																let t220: R<2>;
																let t221 = bits(&t219);
																if t221.count_ones() <= 2 {
																	let t222 = words4(x4);
																	let t223 = words2(x14);
																	let mut t224 = [0u32; 8];
																	let mut t225 = t221;
																	while t225 != 0 {
																		let j = t225.trailing_zeros() as usize;
																		t225 &= t225 - 1;
																		let t226 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t222[8 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8, t223[j], 36u32);
																		t224[j] = vgetq_lane_u32::<0>(t226[0]);
																	}
																	t220 = regs2(t224);
																} else {
																	t220 = i52a52a764aff6ca5(l, lid0, t219, x4, x14, 36u32);
																}
																x20 = t220;
																let t227 = ceq_r(x20, t22);
																let mut t228 = Z2;
																let t229 = t219 & t227;
																let t230 = t219 & !t227;
																{
																	t228 = bsl_r(t229, t23, t228);
																}
																if any(&t230) {
																	let t231: R<2>;
																	let t232 = bits(&t230);
																	if t232.count_ones() <= 2 {
																		let t233 = words4(x4);
																		let t234 = words2(x20);
																		let mut t235 = [0u32; 8];
																		let mut t236 = t232;
																		while t236 != 0 {
																			let j = t236.trailing_zeros() as usize;
																			t236 &= t236 - 1;
																			let t237 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t233[8 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j]);
																			t235[j] = vgetq_lane_u32::<0>(t237[0]);
																		}
																		t231 = regs2(t235);
																	} else {
																		t231 = icd83627117990083(l, lid0, t230, x4, x20);
																	}
																	t228 = bsl_r(t230, t231, t228);
																}
																x21 = t228;
																let t238 = splat(31u32);
																let t239 = ceq_r(x21, t238);
																let t240 = splat(32u32);
																let t241 = ceq_r(x21, t240);
																let t242 = t239 | t241;
																let t243 = t219 & t242;
																let mut t244: R<2> = t242;
																if any(&t243) {
																	let t245: R<4>;
																	let t246 = bits(&t243);
																	if t246.count_ones() <= 2 {
																		let t247 = words2(x19);
																		let mut t248 = [0u32; 16];
																		let mut t249 = t246;
																		while t249 != 0 {
																			let j = t249.trailing_zeros() as usize;
																			t249 &= t249 - 1;
																			let t250 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t247[j]);
																			let t251: u64 = t250 as u64;
																			t248[j] = t251 as u32;
																			t248[8 + j] = (t251 >> 32) as u32;
																		}
																		t245 = regs4(t248);
																	} else {
																		let t252: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
																		let t253: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
																		let t254 = cat_w(lo(t252), lo(t253));
																		let t255 = splat64(x0b as usize as u64) + t254;
																		let t256 = cat_w(lo(t255), hi(t255));
																		t245 = i1191676f798a88c6(l, lid0, t243, t256, x19);
																	}
																	let t257 = ix_on(t243, t0);
																	let t258 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t257, 296);
																	let t259 = eq64(t245, t258);
																	t244 = bsl_r(t243, t259, t244);
																}
																let t260 = t219 & t244;
																if any(&t260) {
																	let t261: R<2>;
																	let t262 = bits(&t260);
																	if t262.count_ones() <= 2 {
																		let t263 = words4(x4);
																		let t264 = words2(x14);
																		let mut t265 = [0u32; 8];
																		let mut t266 = t262;
																		while t266 != 0 {
																			let j = t266.trailing_zeros() as usize;
																			t266 &= t266 - 1;
																			let t267 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t263[8 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j], 34u32);
																			t265[j] = vgetq_lane_u32::<0>(t267[0]);
																		}
																		t261 = regs2(t265);
																	} else {
																		t261 = i52a52a764aff6ca5(l, lid0, t260, x4, x14, 34u32);
																	}
																	x22 = t261;
																	let t268 = ceq_r(x22, t22);
																	let t269 = t260 & t268;
																	if any(&t269) {
																		let mut t270 = t269;
																		loop {
																			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t270, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																			let t271 = splat(12u32);
																			res = bsl_r(t270, t271, res);
																			live = live & !t270;
																			t270 = t270 & live;
																			if any(&t270) {
																				let t272 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																				t270 = t270 & t272;
																			}
																			if !any(&t270) { break; }
																		}
																	}
																	let t273: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t260[r], live[r]), t140[r])));
																	if any(&t273) {
																		let t274 = ceq_r(x21, t238);
																		let t275 = t273 & t274;
																		if any(&t275) {
																			let t276: R<2>;
																			let t277 = bits(&t275);
																			if t277.count_ones() <= 2 {
																				let t278 = words4(x4);
																				let t279 = words2(x20);
																				let mut t280 = [0u32; 8];
																				let mut t281 = t277;
																				while t281 != 0 {
																					let j = t281.trailing_zeros() as usize;
																					t281 &= t281 - 1;
																					let t282 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 39u32);
																					t280[j] = vgetq_lane_u32::<0>(t282[0]);
																				}
																				t276 = regs2(t280);
																			} else {
																				t276 = i52a52a764aff6ca5(l, lid0, t275, x4, x20, 39u32);
																			}
																			x23 = t276;
																			let t283 = ceq_r(x23, t22);
																			let t284 = t275 & t283;
																			if any(&t284) {
																				let mut t285 = t284;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t285, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																					let t286 = splat(16u32);
																					res = bsl_r(t285, t286, res);
																					live = live & !t285;
																					t285 = t285 & live;
																					if any(&t285) {
																						let t287 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t285 = t285 & t287;
																					}
																					if !any(&t285) { break; }
																				}
																			}
																			let t288: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t275[r], live[r]), t140[r])));
																			if any(&t288) {
																				let t289 = ix_on(t288, t0);
																				let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 296);
																				let t291 = sx64(x13);
																				let t292 = ix_on(t288, t0);
																				let t293 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t292, 296);
																				let t294: R<4>;
																				let t295 = bits(&t288);
																				if t295.count_ones() <= 2 {
																					let t296 = words2(x23);
																					let mut t297 = [0u32; 16];
																					let mut t298 = t295;
																					while t298 != 0 {
																						let j = t298.trailing_zeros() as usize;
																						t298 &= t298 - 1;
																						let t299 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t296[j]);
																						let t300: u64 = t299 as u64;
																						t297[j] = t300 as u32;
																						t297[8 + j] = (t300 >> 32) as u32;
																					}
																					t294 = regs4(t297);
																				} else {
																					let t301: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
																					let t302: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
																					let t303 = cat_w(lo(t301), lo(t302));
																					let t304 = splat64(x0b as usize as u64) + t303;
																					let t305 = cat_w(lo(t304), hi(t304));
																					t294 = i1191676f798a88c6(l, lid0, t288, t305, x23);
																				}
																				let t306 = cat_w(lo(x2), Z2);
																				let t307 = splat64(((-1i32) as i64) as u64);
																				i72022d2461ad8206(l, lid0, t288, x1b, x1i, 1u32, t290, t306, t291, t307, t293, t294);
																				let t308: R<2>;
																				let t309 = bits(&t288);
																				if t309.count_ones() <= 2 {
																					let t310 = words4(x4);
																					let t311 = words2(x20);
																					let mut t312 = [0u32; 8];
																					let mut t313 = t309;
																					while t313 != 0 {
																						let j = t313.trailing_zeros() as usize;
																						t313 &= t313 - 1;
																						let t314 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t310[8 + j] as u64) << 32 | t310[j] as u64) as usize as *const u8, t311[j], 30u32);
																						t312[j] = vgetq_lane_u32::<0>(t314[0]);
																					}
																					t308 = regs2(t312);
																				} else {
																					t308 = i52a52a764aff6ca5(l, lid0, t288, x4, x20, 30u32);
																				}
																				x24 = t308;
																				let t315 = cne_r(x24, t22);
																				let t316 = t288 & t315;
																				if any(&t316) {
																					let mut t317 = t316;
																					loop {
																						x25 = iad0c1212c4c18ed2(l, lid0, t317, x0b, x0i, x1b, x1i, x2, x13, x24, &mut (*x3));
																						let t318 = cne_r(x25, t22);
																						let t319 = t317 & t318;
																						{
																							res = bsl_r(t319, x25, res);
																							live = live & !t319;
																						}
																						t317 = t317 & live;
																						if any(&t317) {
																							let t320 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																							t317 = t317 & t320;
																						}
																						if !any(&t317) { break; }
																					}
																				}
																			}
																		}
																		let t321 = t273 & !t274;
																		if any(&t321) {
																			let t322: R<2>;
																			let t323 = bits(&t321);
																			if t323.count_ones() <= 2 {
																				let t324 = words4(x4);
																				let t325 = words2(x20);
																				let mut t326 = [0u32; 8];
																				let mut t327 = t323;
																				while t327 != 0 {
																					let j = t327.trailing_zeros() as usize;
																					t327 &= t327 - 1;
																					let t328 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t324[8 + j] as u64) << 32 | t324[j] as u64) as usize as *const u8, t325[j], 35u32);
																					t326[j] = vgetq_lane_u32::<0>(t328[0]);
																				}
																				t322 = regs2(t326);
																			} else {
																				t322 = i52a52a764aff6ca5(l, lid0, t321, x4, x20, 35u32);
																			}
																			x26 = t322;
																			let t329 = ceq_r(x26, t22);
																			let t330 = t321 & t329;
																			if any(&t330) {
																				let mut t331 = t330;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t331, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																					let t332 = splat(17u32);
																					res = bsl_r(t331, t332, res);
																					live = live & !t331;
																					t331 = t331 & live;
																					if any(&t331) {
																						let t333 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t331 = t331 & t333;
																					}
																					if !any(&t331) { break; }
																				}
																			}
																			let t334: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t321[r], live[r]), t140[r])));
																			if any(&t334) {
																				let t335 = ix_on(t334, t0);
																				let t336 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t335, 296);
																				let t337 = sx64(x13);
																				let t338 = ix_on(t334, t0);
																				let t339 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t338, 296);
																				let t340: R<4>;
																				let t341 = bits(&t334);
																				if t341.count_ones() <= 2 {
																					let t342 = words2(x26);
																					let mut t343 = [0u32; 16];
																					let mut t344 = t341;
																					while t344 != 0 {
																						let j = t344.trailing_zeros() as usize;
																						t344 &= t344 - 1;
																						let t345 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t342[j]);
																						let t346: u64 = t345 as u64;
																						t343[j] = t346 as u32;
																						t343[8 + j] = (t346 >> 32) as u32;
																					}
																					t340 = regs4(t343);
																				} else {
																					let t347: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
																					let t348: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
																					let t349 = cat_w(lo(t347), lo(t348));
																					let t350 = splat64(x0b as usize as u64) + t349;
																					let t351 = cat_w(lo(t350), hi(t350));
																					t340 = i1191676f798a88c6(l, lid0, t334, t351, x26);
																				}
																				let t352 = cat_w(lo(x2), Z2);
																				let t353 = splat64(((-1i32) as i64) as u64);
																				i72022d2461ad8206(l, lid0, t334, x1b, x1i, 1u32, t336, t352, t337, t353, t339, t340);
																				x27 = 0u32;
																				let mut t354 = t334;
																				loop {
																					let t355 = splat(if x27 < 2u32 { u32::MAX } else { 0 });
																					t354 = t354 & t355;
																					if !any(&t354) { break; }
																					let t356: u32;
																					if ((x27) == (0u32)) {
																						t356 = 34u32;
																					} else {
																						t356 = 36u32;
																					}
																					let t357: R<2>;
																					let t358 = bits(&t354);
																					if t358.count_ones() <= 2 {
																						let t359 = words4(x4);
																						let t360 = words2(x20);
																						let mut t361 = [0u32; 8];
																						let mut t362 = t358;
																						while t362 != 0 {
																							let j = t362.trailing_zeros() as usize;
																							t362 &= t362 - 1;
																							let t363 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t359[8 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8, t360[j], t356);
																							t361[j] = vgetq_lane_u32::<0>(t363[0]);
																						}
																						t357 = regs2(t361);
																					} else {
																						t357 = i52a52a764aff6ca5(l, lid0, t354, x4, x20, t356);
																					}
																					x28 = t357;
																					let t364 = ceq_r(x28, t22);
																					let t365 = t354 & t364;
																					if any(&t365) {
																						let mut t366 = t365;
																						loop {
																							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t366, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																							let t367 = splat(18u32);
																							res = bsl_r(t366, t367, res);
																							live = live & !t366;
																							t366 = t366 & live;
																							if any(&t366) {
																								let t368 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t366 = t366 & t368;
																							}
																							if !any(&t366) { break; }
																						}
																					}
																					let t369 = t354 & live;
																					if any(&t369) {
																						let t370 = ix_on(t369, t0);
																						let t371 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t370, 296);
																						let t372 = sx64(x13);
																						let t373 = cat_w(lo(x2), Z2);
																						let t374 = splat64(((-1i32) as i64) as u64);
																						let t375 = splat64((x27 as i64) as u64);
																						let t376 = cat_w(lo(x28), Z2);
																						i72022d2461ad8206(l, lid0, t369, x1b, x1i, 2u32, t371, t373, t372, t374, t375, t376);
																						let mut t377 = t369;
																						loop {
																							x29 = i438c6b78c41a7826(l, lid0, t377, x0b, x0i, x1b, x1i, x28, &mut (*x3));
																							let t378 = cne_r(x29, t22);
																							let t379 = t377 & t378;
																							{
																								res = bsl_r(t379, x29, res);
																								live = live & !t379;
																							}
																							t377 = t377 & live;
																							if any(&t377) {
																								let t380 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t377 = t377 & t380;
																							}
																							if !any(&t377) { break; }
																						}
																					}
																					let t381 = t354 & live;
																					let t382 = x27;
																					x27 = x27.wrapping_add(1u32);
																					t354 = t354 & live;
																				}
																			}
																		}
																		let t383: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t273[r], live[r]), t140[r])));
																		if any(&t383) {
																			let t384 = ix_on(t383, t0);
																			let t385 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t384, 296);
																			let t386 = sx64(x13);
																			let t387 = cat_w(lo(x2), Z2);
																			let t388 = splat64(((-1i32) as i64) as u64);
																			let t389 = splat64(((-1i32) as i64) as u64);
																			let t390 = cat_w(lo(x22), Z2);
																			i72022d2461ad8206(l, lid0, t383, x1b, x1i, 2u32, t385, t387, t386, t388, t389, t390);
																			let mut t391 = t383;
																			loop {
																				x30 = i438c6b78c41a7826(l, lid0, t391, x0b, x0i, x1b, x1i, x22, &mut (*x3));
																				let t392 = cne_r(x30, t22);
																				let t393 = t391 & t392;
																				{
																					res = bsl_r(t393, x30, res);
																					live = live & !t393;
																				}
																				t391 = t391 & live;
																				if any(&t391) {
																					let t394 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t391 = t391 & t394;
																				}
																				if !any(&t391) { break; }
																			}
																			let t395: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t383[r], live[r]), t140[r])));
																			if any(&t395) {
																				let t396 = x13;
																				x13 = x13 - t395;
																				t140 = t140 | t395;
																			}
																		}
																	}
																}
																let t397: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t219[r], live[r]), t140[r])));
																if any(&t397) {
																	let t398 = ix_on(t397, t0);
																	let t399 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t398, 296);
																	let t400 = sx64(x13);
																	let t401 = ix_on(t397, t0);
																	let t402 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t401, 296);
																	let t403: R<4>;
																	let t404 = bits(&t397);
																	if t404.count_ones() <= 2 {
																		let t405 = words2(x19);
																		let mut t406 = [0u32; 16];
																		let mut t407 = t404;
																		while t407 != 0 {
																			let j = t407.trailing_zeros() as usize;
																			t407 &= t407 - 1;
																			let t408 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t405[j]);
																			let t409: u64 = t408 as u64;
																			t406[j] = t409 as u32;
																			t406[8 + j] = (t409 >> 32) as u32;
																		}
																		t403 = regs4(t406);
																	} else {
																		let t410: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
																		let t411: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
																		let t412 = cat_w(lo(t410), lo(t411));
																		let t413 = splat64(x0b as usize as u64) + t412;
																		let t414 = cat_w(lo(t413), hi(t413));
																		t403 = i1191676f798a88c6(l, lid0, t397, t414, x19);
																	}
																	let t415 = cat_w(lo(x2), Z2);
																	let t416 = splat64(((-1i32) as i64) as u64);
																	i72022d2461ad8206(l, lid0, t397, x1b, x1i, 1u32, t399, t415, t400, t416, t402, t403);
																	x31 = 0u32;
																	let mut t417 = t397;
																	loop {
																		let t418 = splat(if x31 < 2u32 { u32::MAX } else { 0 });
																		t417 = t417 & t418;
																		if !any(&t417) { break; }
																		let t419: u32;
																		if ((x31) == (0u32)) {
																			t419 = 34u32;
																		} else {
																			t419 = 36u32;
																		}
																		let t420: R<2>;
																		let t421 = bits(&t417);
																		if t421.count_ones() <= 2 {
																			let t422 = words4(x4);
																			let t423 = words2(x14);
																			let mut t424 = [0u32; 8];
																			let mut t425 = t421;
																			while t425 != 0 {
																				let j = t425.trailing_zeros() as usize;
																				t425 &= t425 - 1;
																				let t426 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t422[8 + j] as u64) << 32 | t422[j] as u64) as usize as *const u8, t423[j], t419);
																				t424[j] = vgetq_lane_u32::<0>(t426[0]);
																			}
																			t420 = regs2(t424);
																		} else {
																			t420 = i52a52a764aff6ca5(l, lid0, t417, x4, x14, t419);
																		}
																		x32 = t420;
																		let t427 = ceq_r(x32, t22);
																		let t428 = t417 & t427;
																		if any(&t428) {
																			let mut t429 = t428;
																			loop {
																				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t429, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																				let t430 = splat(12u32);
																				res = bsl_r(t429, t430, res);
																				live = live & !t429;
																				t429 = t429 & live;
																				if any(&t429) {
																					let t431 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t429 = t429 & t431;
																				}
																				if !any(&t429) { break; }
																			}
																		}
																		let t432 = t417 & live;
																		if any(&t432) {
																			let t433 = ix_on(t432, t0);
																			let t434 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t433, 296);
																			let t435 = sx64(x13);
																			let t436 = cat_w(lo(x2), Z2);
																			let t437 = splat64(((-1i32) as i64) as u64);
																			let t438 = splat64((x31 as i64) as u64);
																			let t439 = cat_w(lo(x32), Z2);
																			i72022d2461ad8206(l, lid0, t432, x1b, x1i, 2u32, t434, t436, t435, t437, t438, t439);
																			let mut t440 = t432;
																			loop {
																				x33 = i438c6b78c41a7826(l, lid0, t440, x0b, x0i, x1b, x1i, x32, &mut (*x3));
																				let t441 = cne_r(x33, t22);
																				let t442 = t440 & t441;
																				{
																					res = bsl_r(t442, x33, res);
																					live = live & !t442;
																				}
																				t440 = t440 & live;
																				if any(&t440) {
																					let t443 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t440 = t440 & t443;
																				}
																				if !any(&t440) { break; }
																			}
																		}
																		let t444 = t417 & live;
																		let t445 = x31;
																		x31 = x31.wrapping_add(1u32);
																		t417 = t417 & live;
																	}
																}
															}
														}
														let t446 = t203 & !t205;
														if any(&t446) {
															let mut t447 = t446;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t447, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t448 = splat(13u32);
																res = bsl_r(t447, t448, res);
																live = live & !t447;
																t447 = t447 & live;
																if any(&t447) {
																	let t449 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t447 = t447 & t449;
																}
																if !any(&t447) { break; }
															}
														}
													}
												}
												let t450: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t150[r], live[r]), t140[r])));
												if any(&t450) {
													let t451 = x13;
													x13 = x13 - t450;
												}
											}
											let t452 = t138 & live;
											let t453: R<2>;
											let t454 = bits(&t452);
											if t454.count_ones() <= 2 {
												let t455 = words4(x4);
												let t456 = words2(x12);
												let t457 = words2(x14);
												let mut t458 = [0u32; 8];
												let mut t459 = t454;
												while t459 != 0 {
													let j = t459.trailing_zeros() as usize;
													t459 &= t459 - 1;
													let t460 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), ((t455[8 + j] as u64) << 32 | t455[j] as u64) as usize as *const u8, t456[j], t457[j]);
													t458[j] = vgetq_lane_u32::<0>(t460[0]);
												}
												t453 = regs2(t458);
											} else {
												t453 = i2ee9ccd76df894b7(l, lid0, t452, x4, x12, x14);
											}
											x14 = bsl_r(t452, t453, x14);
											t138 = t138 & live;
										}
										if any(&live) {
											res = bsl_r(live, t22, res);
											live = live & !live;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `sk_page_at`.
pub(super) unsafe fn i5bb967b4933df6de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_sub((x0.wrapping_add(24usize) as *const i64).read_unaligned());
	let mut t0: bool = x1 >= (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if t0 {
		t0 = x2 >= 0i64;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = x2 < 4096i64;
	}
	let t2: u32;
	if t1 {
		t2 = x2 as u32;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

