//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_room_items_inner`.
pub(super) unsafe fn i37b5df97909b62a1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id76fe6fe464bdc09(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id76fe6fe464bdc09(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_share`.
pub(super) unsafe fn i37d3393ec7c5d0aa(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = cgt_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = t0 - x0;
		let t7: R<2> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		t2 = bsl_w(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn i37d8bae8a687f37a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = live;
		let mut t8 = Z2;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r])));
			if !any(&t7) { break; }
			let mut t10 = Z2;
			let t11 = splat(8u32);
			let t12 = x10 + t11;
			let t13: R<2> = lo(t12);
			let t14 = x0 + cat_w(t13, Z2);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16 = x10 + t15;
			let t17: R<2> = lo(t16);
			let t18 = x0 + cat_w(t17, Z2);
			x13 = lda_u64(t18, t7);
			let t19 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t19[r])));
			let t20 = ne64(x13, splat64(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
			let t21 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t21[r], vdupq_n_u32(255))));
			let t22 = cne_r(x20, t4);
			let t23 = t7 & t22;
			if any(&t23) {
				let t24 = splat(4u32);
				let t25 = x10 + t24;
				let t26: R<2> = lo(t25);
				let t27 = x0 + cat_w(t26, Z2);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = x21 & t28;
				let t29 = cne_r(x22, t0);
				let mut t30 = Z2;
				let t31 = t23 & t29;
				let t32 = t23 & !t29;
				{
					let t33 = splat(x8);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					t30 = bsl_r(t32, x10, t30);
				}
				x23 = t30;
				let t34: R<2> = lo(x13);
				x24 = x23 + t34;
				let t35 = splat(152u32);
				let t36 = x10 + t35;
				let t37: R<2> = lo(t36);
				let t38 = x0 + cat_w(t37, Z2);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40 = x10 + t39;
				let t41: R<2> = lo(t40);
				let t42 = x0 + cat_w(t41, Z2);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t43[r])));
				let t44 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t44[r])));
				let t45 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(255))));
				let t46: R<2> = lo(x25);
				x30 = x10 + t46;
				let t47 = cne_r(x29, t4);
				let mut t48 = Z2;
				let t49 = t23 & t47;
				let t50 = t23 & !t47;
				{
					t48 = bsl_r(t49, x30, t48);
				}
				{
					t48 = bsl_r(t50, x24, t48);
				}
				x31 = t48;
				x32 = x31;
				x10 = bsl_r(t23, x32, x10);
				t10 = t10 | t23;
			}
			let t51 = t7 & !t22;
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_r(t51, x33, x11);
				x12 = bsl_r(t51, x34, x12);
				t8 = t8 | t51;
			}
		}
		x35 = x6 - x12;
		let t52 = splat(40u32);
		x36 = x11 + t52;
		x37 = id99151583d553e8f(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t53 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t53, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t54 = splat(x41);
		x42 = id99151583d553e8f(l, lid0, live, x0, t54, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `fx_wants`.
pub(super) unsafe fn i37f8312f771a9f55(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `fx_hi`.
pub(super) unsafe fn i37f9ef6056d9171c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i88757a78aa575d89(l, lid0, live, x0, x1);
	let t1 = i7a0335b93e6afd38(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		t2 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		t2 = 0u32;
	}
	res = t0.wrapping_sub(t2);
	return res;
}

/// `ukl_umulhi64`.
pub(super) unsafe fn i384f727807f98c14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let (mut t0l, mut t0h) = ([0u32; 8], [0u32; 8]);
	{ let v = (((((vgetq_lane_u32::<0>(x0[2]) as u64) << 32 | vgetq_lane_u32::<0>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[2]) as u64) << 32 | vgetq_lane_u32::<0>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[0] = v as u32; t0h[0] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[2]) as u64) << 32 | vgetq_lane_u32::<1>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[2]) as u64) << 32 | vgetq_lane_u32::<1>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[1] = v as u32; t0h[1] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[2]) as u64) << 32 | vgetq_lane_u32::<2>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[2]) as u64) << 32 | vgetq_lane_u32::<2>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[2] = v as u32; t0h[2] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[2]) as u64) << 32 | vgetq_lane_u32::<3>(x0[0]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[2]) as u64) << 32 | vgetq_lane_u32::<3>(x1[0]) as u64) as u64) as u128) >> 64) as u64; t0l[3] = v as u32; t0h[3] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<0>(x0[3]) as u64) << 32 | vgetq_lane_u32::<0>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<0>(x1[3]) as u64) << 32 | vgetq_lane_u32::<0>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[4] = v as u32; t0h[4] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<1>(x0[3]) as u64) << 32 | vgetq_lane_u32::<1>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<1>(x1[3]) as u64) << 32 | vgetq_lane_u32::<1>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[5] = v as u32; t0h[5] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<2>(x0[3]) as u64) << 32 | vgetq_lane_u32::<2>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<2>(x1[3]) as u64) << 32 | vgetq_lane_u32::<2>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[6] = v as u32; t0h[6] = (v >> 32) as u32; }
	{ let v = (((((vgetq_lane_u32::<3>(x0[3]) as u64) << 32 | vgetq_lane_u32::<3>(x0[1]) as u64) as u64) as u128 * (((vgetq_lane_u32::<3>(x1[3]) as u64) << 32 | vgetq_lane_u32::<3>(x1[1]) as u64) as u64) as u128) >> 64) as u64; t0l[7] = v as u32; t0h[7] = (v >> 32) as u32; }
	let t1: R<2> = R([vld1q_u32(t0l.as_ptr().add(0)), vld1q_u32(t0l.as_ptr().add(4))]);
	let t2: R<2> = R([vld1q_u32(t0h.as_ptr().add(0)), vld1q_u32(t0h.as_ptr().add(4))]);
	res = cat_w(t1, t2);
	return res;
}

/// `enc_put`.
pub(super) unsafe fn i38547f50d150f692(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>, x5: u32, x6: R<2>, x7: u32, arg5: *const u8) -> R<2> {
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x3i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x3b as *const u8, t1, 64);
	let t3 = Z2;
	let t4 = x2 + t3;
	let t5 = words2(t4);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x3b.wrapping_add(4u64 as usize) as *const u8, t6, 64);
	let t8 = splat(4u32);
	let t9 = x2 + t8;
	let t10 = words2(t9);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x3b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = splat(8u32);
	let t14 = x2 + t13;
	let t15 = words2(t14);
	stj_u32(live, t12, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x3b.wrapping_add(8u64 as usize) as *const u8, t16, 64);
	let t18 = splat(12u32);
	let t19 = x2 + t18;
	let t20 = words2(t19);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = ix_on(live, t0);
	let t22 = ld_u32(x3b.wrapping_add(12u64 as usize) as *const u8, t21, 64);
	let t23 = splat(16u32);
	let t24 = x2 + t23;
	let t25 = words2(t24);
	stj_u32(live, t22, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
	let t26 = x2 + t23;
	let t27 = t26 + t8;
	let t28 = words2(t27);
	stj_u32(live, t3, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = ix_on(live, t0);
	let t30 = ld_u64(x3b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
	let t31 = splat(24u32);
	let t32 = x2 + t31;
	let t33 = words2(t32);
	stj_u64(live, t30, |j| (x0 as *mut u8).add(t33[j] as usize * 1));
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x3b.wrapping_add(32u64 as usize) as *const u8, t34, 64);
	let t36 = splat(32u32);
	let t37 = x2 + t36;
	let t38 = words2(t37);
	stj_u64(live, t35, |j| (x0 as *mut u8).add(t38[j] as usize * 1));
	let t39 = ix_on(live, t0);
	let t40 = ld_u64(x3b.wrapping_add(40u64 as usize) as *const u8, t39, 64);
	let t41 = splat(40u32);
	let t42 = x2 + t41;
	let t43 = words2(t42);
	stj_u64(live, t40, |j| (x0 as *mut u8).add(t43[j] as usize * 1));
	let t44 = splat(48u32);
	let t45 = x2 + t44;
	i56bee6919b727b41(l, lid0, live, x0, t45, t3, t3, 8u32);
	let t46 = splat(56u32);
	let t47 = x2 + t46;
	i56bee6919b727b41(l, lid0, live, x0, t47, t3, t3, 8u32);
	let t48 = ix_on(live, t0);
	let t49 = ld_u32(x3b as *const u8, t48, 64);
	let t50 = ceq_r(t49, t3);
	let t51 = t50 & live;
	if any(&t51) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t52 = ix_on(live, t0);
	let t53 = ld_u64(x3b.wrapping_add(48u64 as usize) as *const u8, t52, 64);
	x9 = lo(t53);
	let t54 = ix_on(live, t0);
	let t55 = ld_u64(x3b.wrapping_add(56u64 as usize) as *const u8, t54, 64);
	x10 = lo(t55);
	let t56 = x9 + x10;
	let t57 = t13 * t56;
	x11 = i9768c76b245be2e4(l, lid0, live, arg5, 1u32, t57, t13);
	let t58 = splat(4294967295u32);
	let t59 = ceq_r(x11, t58);
	let t60 = live & t59;
	{
		let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t60, t61, res);
		live = live & !t60;
	}
	if any(&live) {
		let t62 = x2 + t44;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = words2(t62);
			let t65 = words2(x11);
			let t66 = words2(x9);
			let mut t67 = t63;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t64[j], t65[j], t66[j], 8u32);
			}
		} else {
			i56bee6919b727b41(l, lid0, live, x0, t62, x11, x9, 8u32);
		}
		let t68 = bits(&live);
		if t68.count_ones() <= 2 {
			let t69 = words2(x2);
			let t70 = words2(x9);
			let t71 = words2(x4);
			let t72 = words2(x6);
			let mut t73 = t68;
			while t73 != 0 {
				let j = t73.trailing_zeros() as usize;
				t73 &= t73 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t69[j], t70[j], 0u32, t71[j], x5, t72[j], x7);
			}
		} else {
			i68732970d93581a7(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		let t74 = ceq_r(x10, t3);
		let t75 = t74 & live;
		if any(&t75) {
			let t76 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
		if any(&live) {
			let t77 = x2 + t46;
			let t78 = t13 * x9;
			let t79 = x11 + t78;
			let t80 = bits(&live);
			if t80.count_ones() <= 2 {
				let t81 = words2(t77);
				let t82 = words2(t79);
				let t83 = words2(x10);
				let mut t84 = t80;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t81[j], t82[j], t83[j], 8u32);
				}
			} else {
				i56bee6919b727b41(l, lid0, live, x0, t77, t79, x10, 8u32);
			}
			let t85 = bits(&live);
			if t85.count_ones() <= 2 {
				let t86 = words2(x2);
				let t87 = words2(x10);
				let t88 = words2(x4);
				let t89 = words2(x6);
				let mut t90 = t85;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t86[j], t87[j], 1u32, t88[j], x5, t89[j], x7);
				}
			} else {
				i68732970d93581a7(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t91 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t91, res);
			live = live & !live;
		}
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn i38679ee84258c964(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = ief9a5e5d927dcf60(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8 = cge_r(x2, x4_44);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_48);
			let mut t11 = Z2;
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
			x3 = x4_52;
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

/// `clif_f16_size`.
pub(super) unsafe fn i38c0e33d6ec6cb7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i6ece1af9d7a50d59(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `made_text`.
pub(super) unsafe fn i3903fbf8a47734be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = t0 * x2;
	let t2 = splat(384u32);
	x4 = t2 + t1;
	let t3 = splat(8u32);
	let t4 = x4 + t3;
	let t5 = ix_on(live, t4);
	x5 = ld_u32(x0 as *const u8, t5, 1);
	let t6 = splat(12u32);
	let t7 = x4 + t6;
	let t8 = ix_on(live, t7);
	x6 = ld_u32(x0 as *const u8, t8, 1);
	let t9 = splat(4294967295u32);
	let t10 = ceq_r(x5, t9);
	let t11 = live & t10;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13 = splat(328u32);
		let t14 = t13 + x5;
		let t15 = t13 + x5;
		let t16 = t15 + x6;
		let t17 = if138a9e8bc7a086d(l, lid0, live, x1, t14, t16);
		let t18 = words2(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::copy(((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
		let t19 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}

/// `ukl_ld_window`.
pub(super) unsafe fn i392b7a25dfa273b1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = x0 + x1;
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), Z2);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = x0 + x1;
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), Z2);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = x0 + x1;
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), Z2);
		return res;
	}
	let t7 = x0 + x1;
	let t8 = x0 + x1;
	let t9 = splat(7u32);
	let t10 = lo(t8) & t9;
	let t11: R<2> = lo(t10);
	x3 = t7 - cat_w(t11, Z2);
	let t12 = addrs_w(x3, live);
	let t13 = x0 + x1;
	let t14 = lo(t13) & t9;
	let t15 = splat(8u32);
	x4 = t14 * t15;
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: R<2> = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = Z2;
	let t19 = cne_r(x4, t18);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21 = x4 + t20;
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = t19 & t23;
	let mut t25 = Z4;
	let t26 = live & t24;
	let t27 = live & !t24;
	{
		let t28 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t29: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = t22 - x4;
		let t32: R<2> = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = x5 | t33;
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `sk_sat_add`.
#[inline]
pub(super) unsafe fn i3945503ec1602e5e(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if (((x0).wrapping_add(x1)) < (x0)) {
		t0 = 18446744073709551615u64;
	} else {
		t0 = x0.wrapping_add(x1);
	}
	res = t0;
	return res;
}

/// `rr_sym_text`.
pub(super) unsafe fn i39548da37fca9810(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = icfb064eb423a1332(l, lid0, live, x0, x1);
	let t3 = t1 + t2;
	res = lda_u32(t3, live);
	return res;
}

/// `wave_seed_seed_items_inner`.
pub(super) unsafe fn i39565703f1f5048c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia4a6342860d88ab5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia4a6342860d88ab5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_places_items_n`.
pub(super) unsafe fn i396a66fef422801c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t12 = ib06c396f4e9470e4(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i77d0fa05e70b412e(l, lid0, live, t10, t13);
		let t15 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `stat_items`.
pub(super) unsafe fn i3985493897ff55d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `wv_set_row`.
#[inline]
pub(super) unsafe fn i398b978bd722342d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32.wrapping_mul((x0.wrapping_add(324usize) as *const u32).read_unaligned()));
	let t1 = t0 * x1;
	let t2 = splat(384u32.wrapping_add(16u32.wrapping_mul((x0.wrapping_add(320usize) as *const u32).read_unaligned())));
	res = t2 + t1;
	return res;
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn i39a1122d2c39b2db(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = x2 - t4;
		let t5: R<4>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words2(x3);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i6ece1af9d7a50d59(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t5 = regs4(t10);
		} else {
			t5 = ie00bdf17a9f084ef(l, lid0, live, x0, x1, x3);
		}
		x4 = t5;
		let t13 = lo(x4) & t4;
		let t14 = eq64(cat_w(t13, Z2), splat64(0u64));
		let t15 = live & t14;
		{
			let t16 = cat_w(lo(x3), Z2);
			res = bsl_w(t15, t16, res);
			live = live & !t15;
		}
		if any(&live) {
			let t17 = shr64(x4, 2u64 as u32);
			x5 = lo(t17);
			let t18 = x5 - t4;
			let t19 = cge_r(t18, x2);
			let t20 = live & t19;
			{
				let t21 = splat64(4294967295u64);
				res = bsl_w(t20, t21, res);
				live = live & !t20;
			}
			if any(&live) {
				x6 = x2 - x5;
				let t22 = splat(2u32);
				let t23 = lo(x4) & t22;
				let t24 = ne64(cat_w(t23, Z2), splat64(0u64));
				let t25 = live & t24;
				{
					let t26 = cat_w(lo(x6), Z2);
					res = bsl_w(t25, t26, res);
					live = live & !t25;
				}
				if any(&live) {
					let t27 = ceq_r(x6, t0);
					let t28 = live & t27;
					{
						let t29 = splat64(4294967295u64);
						res = bsl_w(t28, t29, res);
						live = live & !t28;
					}
					if any(&live) {
						let t30: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t31 = splat(t30 as u32);
						let t32 = splat((t30 >> 32) as u32);
						let t33 = t31 | x6;
						let t34 = cat_w(t33, lo(t32));
						res = bsl_w(live, t34, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `xt_with`.
pub(super) unsafe fn i39ab7c312400434d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>) -> [[u8; 144]; 8] {
	let mut live = k;
	let mut res: [[u8; 144]; 8] = [[0u8; 144]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(96u64 as usize) as *mut u8).add(t1[j] as usize * 144));
	let t2 = words2(t0);
	stj_u32(live, x2, |j| (x0b.wrapping_add(100u64 as usize) as *mut u8).add(t2[j] as usize * 144));
	let t3 = words2(t0);
	stj_u32(live, x3, |j| (x0b.wrapping_add(104u64 as usize) as *mut u8).add(t3[j] as usize * 144));
	let t4 = words2(t0);
	stj_u32(live, x4, |j| (x0b.wrapping_add(108u64 as usize) as *mut u8).add(t4[j] as usize * 144));
	let t5 = words2(t0);
	stj_u32(live, x5, |j| (x0b.wrapping_add(112u64 as usize) as *mut u8).add(t5[j] as usize * 144));
	let t6 = words2(t0);
	stj_u32(live, x6, |j| (x0b.wrapping_add(116u64 as usize) as *mut u8).add(t6[j] as usize * 144));
	for j in 0..8 { { res[j] = ((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)) as *const [u8; 144]).read_unaligned(); } }
	return res;
}

/// `probe_open_within`.
pub(super) unsafe fn i39accb3d71732151(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z2; 19];
	let [mut x15, mut x18] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t7, 208);
		let t8 = Z2;
		x3 = t8;
		let mut t9 = live;
		loop {
			let t10 = clt_r(x3, x2);
			let t11 = iota(x1i);
			let t12 = ix_on(t9, t11);
			let t13 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t12, 80);
			let t14 = clt_r(x3, t13);
			let t15 = t10 & t14;
			let t16 = t9 & t15;
			let mut t17: R<2> = t15;
			if any(&t16) {
				let t18 = ix_on(t16, t11);
				let t19 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
				let t20: R<2> = lo(x3);
				let t21 = t19 + cat_w(t20, Z2);
				let t22 = lda_u8(t21, t16);
				let t23: R<2>;
				let t24 = bits(&t16);
				if t24.count_ones() <= 2 {
					let t25 = words2(x3);
					let mut t26 = [0u32; 8];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t25[j]);
						t26[j] = t28;
					}
					t23 = regs2(t26);
				} else {
					let t29: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
					let t30: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
					let t31 = cat_w(lo(t29), lo(t30));
					let t32 = splat64(x0b as usize as u64) + t31;
					let t33 = cat_w(lo(t32), hi(t32));
					t23 = icf0024cbfeca44f8(l, lid0, t16, t33, x3);
				}
				let t34 = ceq_r(t22, t23);
				t17 = bsl_r(t16, t34, t17);
			}
			t9 = t9 & t17;
			if !any(&t9) { break; }
			let t35 = x3;
			x3 = x3 - t9;
		}
		let t36 = ceq_r(x3, x2);
		let t37 = iota(x1i);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t38, 80);
		let t40 = clt_r(x2, t39);
		let t41 = t36 & t40;
		let t42 = ix_on(live, t37);
		let t43 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 80);
		let t44: R<2> = lo(x2);
		let t45 = t43 + cat_w(t44, Z2);
		let t46 = lda_u8(t45, live);
		let t47 = ix_on(live, t0);
		let t48 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t47, 208);
		let t49 = ceq_r(t46, t48);
		let t50 = t41 & t49;
		let t51 = live & t50;
		if any(&t51) {
			let t52 = ix_on(t51, t37);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 80);
			let t53 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t53, 80);
			let mut t54 = t51;
			loop {
				let t55 = clt_r(x4, x5);
				t54 = t54 & t55;
				if !any(&t54) { break; }
				let t56 = x4 + x5;
				x6 = R(core::array::from_fn(|r| vshlq_u32(t56[r], vdupq_n_s32(-1))));
				let t57: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t58: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t59 = cat_w(lo(t57), lo(t58));
				let t60 = splat64(x0b as usize as u64) + t59;
				let t61 = cat_w(lo(t60), hi(t60));
				let t62 = ifc126db09d5a6d0f(l, lid0, t54, t61, x1b, x1i, x6, x2);
				let t63 = splat(0i32 as u32);
				let t64: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t62[r]), vreinterpretq_s32_u32(t63[r]))));
				let t65 = t54 & t64;
				{
					let t66 = splat(1u32);
					let t67 = x6 + t66;
					x4 = bsl_r(t65, t67, x4);
				}
				let t68 = t54 & !t64;
				{
					x5 = bsl_r(t68, x6, x5);
				}
			}
			x7 = x4;
			let t69 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t69, 80);
			let mut t70 = t51;
			loop {
				let t71 = clt_r(x4, x5);
				t70 = t70 & t71;
				if !any(&t70) { break; }
				let t72 = x4 + x5;
				x8 = R(core::array::from_fn(|r| vshlq_u32(t72[r], vdupq_n_s32(-1))));
				let t73: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t74: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t75 = cat_w(lo(t73), lo(t74));
				let t76 = splat64(x0b as usize as u64) + t75;
				let t77 = cat_w(lo(t76), hi(t76));
				let t78 = ifc126db09d5a6d0f(l, lid0, t70, t77, x1b, x1i, x8, x2);
				let t79 = splat(0i32 as u32);
				let t80: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t78[r]), vreinterpretq_s32_u32(t79[r]))));
				let t81 = t70 & t80;
				{
					let t82 = splat(1u32);
					let t83 = x8 + t82;
					x4 = bsl_r(t81, t83, x4);
				}
				let t84 = t70 & !t80;
				{
					x5 = bsl_r(t84, x8, x5);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t85 = t51;
			loop {
				let t86 = clt_r(x4, x5);
				t85 = t85 & t86;
				if !any(&t85) { break; }
				let t87 = x4 + x5;
				x10 = R(core::array::from_fn(|r| vshlq_u32(t87[r], vdupq_n_s32(-1))));
				let t88 = ix_on(t85, t0);
				let t89 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t88, 208);
				let t90 = i28cd41d04e698da9(l, lid0, t85, x1b, x1i, x10, t89);
				let t91 = ix_on(t85, t0);
				let t92 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t91, 208);
				let t93 = lt64s(t90, t92);
				let t94 = t85 & t93;
				{
					let t95 = splat(1u32);
					let t96 = x10 + t95;
					x4 = bsl_r(t94, t96, x4);
				}
				let t97 = t85 & !t93;
				{
					x5 = bsl_r(t97, x10, x5);
				}
			}
			x11 = x4;
			x5 = x9;
			let mut t98 = t51;
			loop {
				let t99 = clt_r(x4, x5);
				t98 = t98 & t99;
				if !any(&t98) { break; }
				let t100 = x4 + x5;
				x12 = R(core::array::from_fn(|r| vshlq_u32(t100[r], vdupq_n_s32(-1))));
				let t101 = ix_on(t98, t0);
				let t102 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t101, 208);
				let t103 = i28cd41d04e698da9(l, lid0, t98, x1b, x1i, x12, t102);
				let t104 = ix_on(t98, t0);
				let t105 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t104, 208);
				let t106 = ge64s(t105, t103);
				let t107 = t98 & t106;
				{
					let t108 = splat(1u32);
					let t109 = x12 + t108;
					x4 = bsl_r(t107, t109, x4);
				}
				let t110 = t98 & !t106;
				{
					x5 = bsl_r(t110, x12, x5);
				}
			}
			let t111 = words2(t0);
			stj_u32(t51, t8, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t111[j] as usize * 208));
			let t112 = words2(t0);
			stj_u32(t51, x2, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t112[j] as usize * 208));
			let t113 = words2(t0);
			stj_u32(t51, x11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t113[j] as usize * 208));
			let t114 = words2(t0);
			stj_u32(t51, x4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t114[j] as usize * 208));
			let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t51, t115, res);
			live = live & !t51;
		}
		if any(&live) {
			x13 = 0u32;
			let t116: R<2>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let mut t118 = [0u32; 8];
				let mut t119 = t117;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t118[j] = t120;
				}
				t116 = regs2(t118);
			} else {
				t116 = if0d8b5b59f0be40f(l, lid0, live, x1b, x1i);
			}
			x14 = t116;
			let mut t121 = live;
			loop {
				let t122 = splat(x13);
				let t123 = clt_r(t122, x14);
				t121 = t121 & t123;
				if !any(&t121) { break; }
				let mut t124 = Z2;
				let t125: R<4>;
				let t126 = bits(&t121);
				if t126.count_ones() <= 2 {
					let mut t127 = [0u32; 16];
					let mut t128 = t126;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x13);
						let t130: u64 = t129 as usize as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t125 = regs4(t127);
				} else {
					t125 = ia40b53429d39a233(l, lid0, t121, x1b, x1i, x13);
				}
				x15 = t125;
				let t131 = addrs_w(x15, t121);
				let t132 = x15 + splat64(4u64);
				let t133: [usize; 8] = core::array::from_fn(|j| t131[j].wrapping_add(4u64 as u64 as usize));
				let t134 = ldj_u32(|j| (t133[j] as *const u8) as *const u8);
				let t135 = splat(2u32);
				let t136 = ceq_r(t134, t135);
				let t137 = x15 + splat64(0u64);
				let t138: [usize; 8] = core::array::from_fn(|j| t131[j].wrapping_add(0u64 as u64 as usize));
				let t139 = ldj_u32(|j| (t138[j] as *const u8) as *const u8);
				let t140 = cgt_r(t139, x2);
				let t141 = t136 & t140;
				let t142 = t121 & t141;
				let mut t143: R<2> = t141;
				if any(&t142) {
					let t144: R<2>;
					let t145 = bits(&t142);
					if t145.count_ones() <= 2 {
						let t146 = words4(x15);
						let t147 = words2(x2);
						let mut t148 = [0u32; 8];
						let mut t149 = t145;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8, t147[j]);
							t148[j] = t150;
						}
						t144 = regs2(t148);
					} else {
						t144 = ifb0d6a70d95b3f3a(l, lid0, t142, x15, x2);
					}
					let t151 = ix_on(t142, t0);
					let t152 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t151, 208);
					let t153 = ceq_r(t144, t152);
					t143 = bsl_r(t142, t153, t143);
				}
				x16 = t143;
				x17 = 0u32;
				let mut t154 = t121;
				loop {
					let t155 = splat(x17);
					let t156 = clt_r(t155, x2);
					let t157 = t156 & x16;
					t154 = t154 & t157;
					if !any(&t154) { break; }
					let t158: R<2>;
					let t159 = bits(&t154);
					if t159.count_ones() <= 2 {
						let t160 = words4(x15);
						let mut t161 = [0u32; 8];
						let mut t162 = t159;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t160[8 + j] as u64) << 32 | t160[j] as u64) as usize as *const u8, x17);
							t161[j] = t163;
						}
						t158 = regs2(t161);
					} else {
						let t164 = splat(x17);
						t158 = ifb0d6a70d95b3f3a(l, lid0, t154, x15, t164);
					}
					let t165: R<2>;
					let t166 = bits(&t154);
					if t166.count_ones() <= 2 {
						let mut t167 = [0u32; 8];
						let mut t168 = t166;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
							t167[j] = t169;
						}
						t165 = regs2(t167);
					} else {
						let t170: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t171: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = splat64(x0b as usize as u64) + t172;
						let t174 = cat_w(lo(t173), hi(t173));
						let t175 = splat(x17);
						t165 = icf0024cbfeca44f8(l, lid0, t154, t174, t175);
					}
					let t176 = ceq_r(t158, t165);
					x16 = bsl_r(t154, t176, x16);
					let t177 = t154 & live;
					let t178 = x17;
					x17 = x17.wrapping_add(1u32);
				}
				let t179 = !x16;
				let t180 = t121 & t179;
				if any(&t180) {
					t124 = t124 | t180;
				}
				let t181: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t121[r], live[r]), t124[r])));
				if any(&t181) {
					let t182 = splat(4u32);
					let t183 = words2(t0);
					stj_u32(t181, t182, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t183[j] as usize * 208));
					let t184 = cne_r(x2, t8);
					let t185 = t181 & t184;
					{
						let t186: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t187: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t188 = cat_w(lo(t186), lo(t187));
						let t189 = splat64(x0b as usize as u64) + t188;
						let t190 = cat_w(lo(t189), hi(t189));
						i861a343857d6449d(l, lid0, t185, t190, x15);
					}
					let t191 = t181 & !t184;
					if any(&t191) {
						let t192 = ix_on(t191, t37);
						x18 = ld_u64(x1b as *const u8, t192, 80);
						let t193 = addrs_w(x18, t191);
						let t194 = x15 - x18;
						let t195: u64 = 1i64 as u64;
						let t196 = splat(t195 as u32);
						let t197 = splat((t195 >> 32) as u32);
						let (mut t198xl, mut t198xh, mut t198yl, mut t198yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t198xl.as_mut_ptr().add(0), t194[0]); vst1q_u32(t198xh.as_mut_ptr().add(0), t194[2]); vst1q_u32(t198yl.as_mut_ptr().add(0), t196[0]); vst1q_u32(t198yh.as_mut_ptr().add(0), t197[0]);
						vst1q_u32(t198xl.as_mut_ptr().add(4), t194[1]); vst1q_u32(t198xh.as_mut_ptr().add(4), t194[3]); vst1q_u32(t198yl.as_mut_ptr().add(4), t196[1]); vst1q_u32(t198yh.as_mut_ptr().add(4), t197[1]);
						for j in 0..8 { let q = (((t198xh[j] as u64) << 32 | t198xl[j] as u64) as i64).checked_div(((t198yh[j] as u64) << 32 | t198yl[j] as u64) as i64).unwrap_or(0) as u64; t198xl[j] = q as u32; t198xh[j] = (q >> 32) as u32; }
						let t199: R<2> = R([vld1q_u32(t198xl.as_ptr().add(0)), vld1q_u32(t198xl.as_ptr().add(4))]);
						let t200: R<2> = R([vld1q_u32(t198xh.as_ptr().add(0)), vld1q_u32(t198xh.as_ptr().add(4))]);
						let t201 = cat_w(t199, t200);
						x19 = lo(t201);
						let t202 = splat(40u32);
						let t203 = x19 + t202;
						let t204: R<2>;
						let t205 = bits(&t191);
						if t205.count_ones() <= 2 {
							let t206 = words4(x18);
							let t207 = words2(t203);
							let mut t208 = [0u32; 8];
							let mut t209 = t205;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t206[8 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8, t207[j], 4u32);
								t208[j] = t210;
							}
							t204 = regs2(t208);
						} else {
							t204 = i1c43e472eaa43ec5(l, lid0, t191, x18, t203, 4u32);
						}
						let t211 = words2(t0);
						stj_u32(t191, t204, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t211[j] as usize * 208));
						let t212 = words2(t0);
						stj_u32(t191, t8, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t212[j] as usize * 208));
						let t213 = x19 + t202;
						let t214: R<2>;
						let t215 = bits(&t191);
						if t215.count_ones() <= 2 {
							let t216 = words4(x18);
							let t217 = words2(t213);
							let mut t218 = [0u32; 8];
							let mut t219 = t215;
							while t219 != 0 {
								let j = t219.trailing_zeros() as usize;
								t219 &= t219 - 1;
								let t220 = i73dce52077d13813(l, lid0, splat(u32::MAX), ((t216[8 + j] as u64) << 32 | t216[j] as u64) as usize as *const u8, t217[j]);
								t218[j] = t220;
							}
							t214 = regs2(t218);
						} else {
							t214 = ie9d32d32f2cbad6b(l, lid0, t191, x18, t213);
						}
						let t221 = words2(t0);
						stj_u32(t191, t214, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t221[j] as usize * 208));
					}
					let t222 = ix_on(t181, t0);
					x20 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t222, 208);
					let t223 = ix_on(t181, t0);
					x21 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t223, 208);
					let t224 = ix_on(t181, t0);
					x22 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t224, 208);
					let mut t225 = t181;
					loop {
						let t226 = clt_r(x20, x21);
						t225 = t225 & t226;
						if !any(&t225) { break; }
						let t227 = x20 + x21;
						x23 = R(core::array::from_fn(|r| vshlq_u32(t227[r], vdupq_n_s32(-1))));
						let t228: R<2>;
						let t229 = bits(&t225);
						if t229.count_ones() <= 2 {
							let t230 = words2(x23);
							let mut t231 = [0u32; 8];
							let mut t232 = t229;
							while t232 != 0 {
								let j = t232.trailing_zeros() as usize;
								t232 &= t232 - 1;
								let t233 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t230[j]);
								t231[j] = t233;
							}
							t228 = regs2(t231);
						} else {
							let t234: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
							let t235: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
							let t236 = cat_w(lo(t234), lo(t235));
							let t237 = splat64(x0b as usize as u64) + t236;
							let t238 = cat_w(lo(t237), hi(t237));
							t228 = if3e458982472362b(l, lid0, t225, t238, x23);
						}
						let t239 = ix_on(t225, t0);
						let t240 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t239, 208);
						let t241 = i28cd41d04e698da9(l, lid0, t225, x1b, x1i, t228, t240);
						let t242 = ix_on(t225, t0);
						let t243 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t242, 208);
						let t244 = lt64s(t241, t243);
						let t245 = t225 & t244;
						{
							let t246 = splat(1u32);
							let t247 = x23 + t246;
							x20 = bsl_r(t245, t247, x20);
						}
						let t248 = t225 & !t244;
						{
							x21 = bsl_r(t248, x23, x21);
						}
					}
					let t249 = words2(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t249[j] as usize * 208));
					x21 = x22;
					let mut t250 = t181;
					loop {
						let t251 = clt_r(x20, x21);
						t250 = t250 & t251;
						if !any(&t250) { break; }
						let t252 = x20 + x21;
						x24 = R(core::array::from_fn(|r| vshlq_u32(t252[r], vdupq_n_s32(-1))));
						let t253: R<2>;
						let t254 = bits(&t250);
						if t254.count_ones() <= 2 {
							let t255 = words2(x24);
							let mut t256 = [0u32; 8];
							let mut t257 = t254;
							while t257 != 0 {
								let j = t257.trailing_zeros() as usize;
								t257 &= t257 - 1;
								let t258 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t255[j]);
								t256[j] = t258;
							}
							t253 = regs2(t256);
						} else {
							let t259: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
							let t260: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
							let t261 = cat_w(lo(t259), lo(t260));
							let t262 = splat64(x0b as usize as u64) + t261;
							let t263 = cat_w(lo(t262), hi(t262));
							t253 = if3e458982472362b(l, lid0, t250, t263, x24);
						}
						let t264 = ix_on(t250, t0);
						let t265 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t264, 208);
						let t266 = i28cd41d04e698da9(l, lid0, t250, x1b, x1i, t253, t265);
						let t267 = ix_on(t250, t0);
						let t268 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t267, 208);
						let t269 = ge64s(t268, t266);
						let t270 = t250 & t269;
						{
							let t271 = splat(1u32);
							let t272 = x24 + t271;
							x20 = bsl_r(t270, t272, x20);
						}
						let t273 = t250 & !t269;
						{
							x21 = bsl_r(t273, x24, x21);
						}
					}
					let t274 = words2(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t274[j] as usize * 208));
					let t275 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t181, t275, res);
					live = live & !t181;
				}
				let t276 = t121 & live;
				let t277 = x13;
				x13 = x13.wrapping_add(1u32);
				t121 = t121 & live;
			}
			if any(&live) {
				let t278 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t278, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `st_arity`.
#[inline]
pub(super) unsafe fn i39bde8eeb991a296(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_char`.
pub(super) unsafe fn i39de85c81bc55f60(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = t3 & t5;
	res = t1 | t6;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn i39eb7ea86864fd13(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u64).write_unaligned(x2);
	} else {
		i4eeba803173490f2(l, lid0, live, x0, x1, x2, 64u32);
	}
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn i3a06763ae267fcc1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `ic_line`.
pub(super) unsafe fn i3a0e1f38775a9b72(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1: R<2> = lo(x0);
	let t2: R<2> = lo(t0);
	x2 = cat_w(t1, Z2) * cat_w(t2, Z2);
	let t3 = sar64(x1, 32i64 as u32);
	let t4: R<2> = lo(x0);
	x3 = cat_w(t4, Z2) * t3;
	let t5 = shl64(x3, 16u64 as u32);
	let t6 = shr64(x2, 16u64 as u32);
	res = t5 + t6;
	return res;
}

/// `delta_r64`.
pub(super) unsafe fn i3a52d9956e9e5791(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[2]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t2xl.as_mut_ptr().add(4), t0[1]); vst1q_u32(t2xh.as_mut_ptr().add(4), t0[3]); vst1q_u32(t2yl.as_mut_ptr().add(4), t1[1]); vst1q_u32(t2yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<2> = R([vld1q_u32(t2xl.as_ptr().add(0)), vld1q_u32(t2xl.as_ptr().add(4))]);
	let t4: R<2> = R([vld1q_u32(t2xh.as_ptr().add(0)), vld1q_u32(t2xh.as_ptr().add(4))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn i3a66735e65fecdee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = cne_r(t1, x2);
	let t3 = splat(4u32);
	let t4 = x1 + t3;
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x0 as *const u8, t5, 1);
	let t7 = splat(x3);
	let t8 = cne_r(t6, t7);
	let t9 = t2 | t8;
	let t10 = live & t9;
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		x5 = 0u32;
		let mut t12 = live;
		loop {
			let t13 = splat(if x5 < x3 { u32::MAX } else { 0 });
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14: R<2>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = words2(x1);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i94d9672ba2518313(l, lid0, splat(u32::MAX), x0, t16[j], x5);
					t17[j] = t19;
				}
				t14 = regs2(t17);
			} else {
				t14 = i28613eb775501e71(l, lid0, t12, x0, x1, x5);
			}
			let t20 = splat((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = cne_r(t14, t20);
			let t22 = t12 & t21;
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t22, t23, res);
				live = live & !t22;
			}
			let t24 = t12 & live;
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = t12 & live;
		}
		if any(&live) {
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t26, res);
			live = live & !live;
		}
	}
	res
}

/// `state_live`.
pub(super) unsafe fn i3a6737fe9119ad83(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ib18d3d1961d02e55(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = idff13c028d62abc8(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `src_get`.
pub(super) unsafe fn i3a8f2c5af5c87a47(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i6f40dc79b0e1cf37(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = ia1f97d2d16374ae5(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z4;
	let t4 = live & x4;
	let t5 = live & !x4;
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = iae61a24e5c3a5235(l, lid0, t4, t6, t7, x3, t8);
		t3 = bsl_w(t4, t9, t3);
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i957de59efc1e4729(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = bsl_w(t5, t11, t3);
	}
	res = t3;
	return res;
}

/// `clif_bloom_may`.
pub(super) unsafe fn i3a94647ffd1fbc72(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x25, mut x28, mut x29] = [Z2; 18];
	let [mut x4, mut x5, mut x22, mut x23, mut x24] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x3 = t0;
	let t1 = splat64(0u64);
	x4 = t1;
	x5 = t1;
	x6 = t0;
	x3 = x1;
	x4 = x2;
	let t2 = splat(4u32);
	let t3 = x3 + t2;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x7 = lda_u32(t5, live);
	x5 = cat_w(lo(x7), Z2);
	let t6 = eq64(x5, splat64(0u64));
	x8 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t7 = splat(0i32 as u32);
	let t8 = cne_r(x8, t7);
	let t9 = live & t8;
	{
		x9 = 1u32;
		x10 = x9;
		let t10 = splat(x10);
		x6 = bsl_r(t9, t10, x6);
	}
	let t11 = live & !t8;
	{
		let t12 = shr64(x4, 32u64 as u32);
		x11 = lo(t12);
		let t13: R<2> = lo(x5);
		let t14 = splat(18446744073709551615u64 as u32);
		x12 = t13 + t14;
		x13 = x11 & x12;
		let t15: R<2> = lo(x3);
		let t16 = x0 + cat_w(t15, Z2);
		x14 = lda_u32(t16, t11);
		x15 = x14;
		x16 = x3 + t0;
		let t17 = splat(18446744073709551608u64 as u32);
		x17 = x16 & t17;
		let t18 = splat(8u32);
		x18 = x15 * t18;
		x19 = x17 + x18;
		let t19: R<2>;
		if ((3u32) < (32u32)) {
			t19 = R(core::array::from_fn(|r| vshlq_u32(x13[r], vdupq_n_s32((3u32 & 31) as i32))));
		} else {
			t19 = t0;
		}
		x20 = t19;
		x21 = x19 + x20;
		let t20: R<2> = lo(x21);
		let t21 = x0 + cat_w(t20, Z2);
		x22 = lda_u64(t21, t11);
		let t22: R<4>;
		let t23 = bits(&t11);
		if t23.count_ones() <= 2 {
			let t24 = words4(x0);
			let t25 = words2(x3);
			let t26 = words4(x4);
			let mut t27 = [0u32; 16];
			let mut t28 = t23;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ibbfc0a44cf8a69a5(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], (t26[8 + j] as u64) << 32 | t26[j] as u64);
				let t30: u64 = t29;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t22 = regs4(t27);
		} else {
			t22 = ic8a967ae038bc584(l, lid0, t11, x0, x3, x4);
		}
		x23 = t22;
		x24 = x22 & x23;
		let t31 = eq64(x24, x23);
		x25 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r])));
		x26 = 1u32;
		x27 = 0u32;
		let t32 = cne_r(x25, t7);
		let mut t33 = Z2;
		let t34 = t11 & t32;
		let t35 = t11 & !t32;
		{
			let t36 = splat(x26);
			t33 = bsl_r(t34, t36, t33);
		}
		{
			let t37 = splat(x27);
			t33 = bsl_r(t35, t37, t33);
		}
		x28 = t33;
		x29 = x28;
		x6 = bsl_r(t11, x29, x6);
	}
	res = x6;
	return res;
}

/// `runs_sign`.
pub(super) unsafe fn i3a9a1e2bf6fa96be(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `wv_is_end`.
#[inline]
pub(super) unsafe fn i3abc32d4dd4c7f9e(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 8u32;
	}
	res = t0;
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
pub(super) unsafe fn i3acc2bfc51a32756(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `po_cols`.
pub(super) unsafe fn i3ad5e87615cef571(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: &mut R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13] = [Z2; 7];
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = i56d35e1a02ec3337(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(1u32);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x9);
		let t4 = clt_r(t3, x8);
		let t5 = splat(if x9 < 16u32 { u32::MAX } else { 0 });
		let t6 = t4 & t5;
		t2 = t2 & t6;
		if !any(&t2) { break; }
		x11 = ia4151bab9418d695(l, lid0, t2, x0, x1b, x1i, x2, x9, &mut x10);
		let t7 = splat(4u32);
		let t8 = ceq_r(x11, t7);
		let t9 = splat(5u32);
		let t10 = ceq_r(x11, t9);
		let t11 = t8 | t10;
		let t12 = t2 & t11;
		{
			let t13 = splat(1u32.wrapping_shl(x9 as u32));
			let t14 = x5 | t13;
			x5 = bsl_r(t12, t14, x5);
		}
		let t15 = t2 & !t11;
		if any(&t15) {
			let t16 = ceq_r(x11, t1);
			let t17 = t15 & t16;
			let mut t18: R<2> = t16;
			if any(&t17) {
				let t19 = ia0daabd5d1522c3f(l, lid0, t17, x0, x1b, x1i, x10, x3);
				t18 = bsl_r(t17, t19, t18);
			}
			let t20 = t15 & t18;
			{
				let t21 = splat(1u32.wrapping_shl(x9 as u32));
				let t22 = x5 | t21;
				x5 = bsl_r(t20, t22, x5);
			}
			let t23 = t15 & !t18;
			{
				let t24 = ceq_r(x11, t1);
				let t25 = t23 & t24;
				{
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t0, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				}
				let t26 = t23 & !t24;
				{
					let t27 = splat(6u32);
					let t28 = ceq_r(x11, t27);
					let t29 = t26 & t28;
					{
						let t30 = splat(1u32.wrapping_shl(x9 as u32));
						let t31 = x6 | t30;
						x6 = bsl_r(t29, t31, x6);
					}
					let t32 = t26 & !t28;
					{
						let t33 = ceq_r(x11, t0);
						let t34 = splat(x9.wrapping_add(1u32));
						let t35 = clt_r(t34, x8);
						let t36 = t33 & t35;
						let t37 = t32 & t36;
						{
							x7 = bsl_r(t37, t1, x7);
						}
					}
				}
			}
		}
		let t38 = t2 & live;
		let t39 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t40 = id6083e0096e6dcb3(l, lid0, live, x0, x1b, x1i, x2);
	let t41 = iota(x1i);
	let t42 = ix_on(live, t41);
	let t43 = ld_u64(x1b as *const u8, t42, 128);
	let t44 = i655228825d41843c(l, lid0, live, t43, 27u32);
	let t45 = eq64(t40, t44);
	let t46 = live & t45;
	if any(&t46) {
		let t47 = ceq_r(x7, t0);
		let t48 = t46 & t47;
		let mut t49: R<2> = t47;
		if any(&t48) {
			let t50 = ix_on(t48, t41);
			let t51 = ld_u64(x1b as *const u8, t50, 128);
			let t52 = iecaf5ad5d1874416(l, lid0, t48, x0, x1b, x1i, x2);
			let t53 = i29daff6d4536f9e5(l, lid0, t48, t51, t52, x8, x5, x6, &mut x12);
			let t54 = splat(4294967295u32);
			let t55 = cne_r(t53, t54);
			t49 = bsl_r(t48, t55, t49);
		}
		let mut t56 = Z2;
		let t57 = t46 & t49;
		let t58 = t46 & !t49;
		{
			t56 = bsl_r(t57, t1, t56);
		}
		{
			t56 = bsl_r(t58, t0, t56);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t46, t56, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	}
	x13 = i7736f6dab0564665(l, lid0, live, x0, x1b, x1i, x2, x3);
	let t59 = splat(2u32);
	let t60 = cne_r(x13, t59);
	let t61 = live & t60;
	{
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t61, x13, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	}
	res = x5;
	return res;
}

/// `house_header_items_inner`.
pub(super) unsafe fn i3b105768696aa451(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8fbfa98e84f40bab(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8fbfa98e84f40bab(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_reading`.
pub(super) unsafe fn i3b6dcec7d1957fdf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut [R<4>; 3]) -> R<2> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = i95b7b1a4dba09098(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 80);
		let t6 = id13ce6e0f4713fcd(l, lid0, t1, t5, x3, x4, &mut (*x2));
		t2 = bsl_r(t1, t6, t2);
	}
	res = t2;
	return res;
}

/// `pcol_whole`.
pub(super) unsafe fn i3bde4c6953c78b3b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i9429ea1a8ac414d9(l, lid0, live, t1, x1);
	let t2 = Z2;
	let t3 = ceq_r(x2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x3, t4);
	}
	if any(&t6) {
		let t7: R<2> = lo(x2);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<4>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = regs4(t14);
		} else {
			t10 = i9429ea1a8ac414d9(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = bsl_w(t6, t18, t4);
	}
	res = t4;
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
pub(super) unsafe fn i3beb80533c0f0d14(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_xdoc`.
#[inline(never)]
pub(super) unsafe fn i3bf2ce99232adaf8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(40usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a7: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ic44ff6654867ae37(l, lid0, live, a0, a1, a2, a3, a4);
	let t1 = i3fb2d955a343f832(l, lid0, live, a1, a2);
	res = i706f02721b4d2a0c(l, lid0, live, a5, t0.as_ptr(), t1, a6, a7, x1);
	return res;
}

/// `wv_compare`.
pub(super) unsafe fn i3c463b17d7d43b4e(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = live & t1;
	{
		let t3 = eq64(x1, x2);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		let t5 = ceq_r(x0, t4);
		let t6 = live & t5;
		{
			let t7 = ne64(x1, x2);
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		if any(&live) {
			let t8 = splat(2u32);
			let t9 = ceq_r(x0, t8);
			let t10 = live & t9;
			{
				let t11 = lt64s(x1, x2);
				res = bsl_r(t10, t11, res);
				live = live & !t10;
			}
			if any(&live) {
				let t12 = splat(3u32);
				let t13 = ceq_r(x0, t12);
				let t14 = live & t13;
				{
					let t15 = ge64s(x2, x1);
					res = bsl_r(t14, t15, res);
					live = live & !t14;
				}
				if any(&live) {
					let t16 = splat(4u32);
					let t17 = ceq_r(x0, t16);
					let t18 = live & t17;
					{
						let t19 = lt64s(x2, x1);
						res = bsl_r(t18, t19, res);
						live = live & !t18;
					}
					if any(&live) {
						let t20 = ge64s(x1, x2);
						res = bsl_r(live, t20, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `ch_pv_binds`.
pub(super) unsafe fn i3c50722fd4bc3c81(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ia0f9e7cde2b8dff1(l, lid0, t2, x0, x1, x2b, x2i, x3);
		let t5 = splat(4294967295u32);
		let t6 = ceq_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	let t7 = live & t3;
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b as *const u8, t9, 56);
		let t11 = ix_on(t7, t8);
		let t12 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t13 = i6f846ffac2ebf84d(l, lid0, t7, x0, x1, t10, t12, x3, x4);
		res = bsl_r(t7, t13, res);
		live = live & !t7;
	}
	if any(&live) {
		x5 = 0u32;
		x6 = i35a848111d7b979d(l, lid0, live, x0, x1, x2b, x2i, x3);
		let mut t14 = live;
		loop {
			let t15 = splat(x5);
			let t16 = clt_r(t15, x6);
			t14 = t14 & t16;
			if !any(&t14) { break; }
			let t17 = splat(x5);
			let t18 = i9b13e915ac44866c(l, lid0, t14, x0, x1, x2b, x2i, x3, t17, &mut x7);
			let t19 = splat(1u32);
			let t20 = ceq_r(t18, t19);
			let t21 = eq64(x7, x4);
			let t22 = t20 & t21;
			let t23 = t14 & t22;
			{
				let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t23, t24, res);
				live = live & !t23;
			}
			let t25 = t14 & live;
			let t26 = x5;
			x5 = x5.wrapping_add(1u32);
			t14 = t14 & live;
		}
		if any(&live) {
			let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t27, res);
			live = live & !live;
		}
	}
	res
}

/// `fx_rounds_own`.
pub(super) unsafe fn i3c51d53918095f19(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i8ccf176cc15ae152(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t3, 144);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = t1 & t6;
	let t8 = live & t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t10, 144);
		let t12 = splat(8u32);
		let t13 = t11 * t12;
		let t14 = t13 + x3;
		let t15: R<2>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = regs2(t19);
		} else {
			t15 = i8012ae76150c141c(l, lid0, t8, x0, t14);
		}
		t9 = bsl_r(t8, t15, t9);
	}
	let mut t22 = Z2;
	let t23 = live & t9;
	let t24 = live & !t9;
	{
		t22 = bsl_r(t23, x3, t22);
	}
	{
		t22 = bsl_r(t24, t0, t22);
	}
	res = t22;
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i3c61aab5cc6e7272(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(56)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = i4abd0f1cd393db9f(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

/// `runs_net`.
#[inline]
pub(super) unsafe fn i3cb15ad2945a3dbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7cb0a6d71b7d99ed(l, lid0, live, x0, x1);
	res = i52b2d9e8950f5c65(l, lid0, live, x0, t0);
	return res;
}

/// `wn_vadd`.
pub(super) unsafe fn i3cb5c22d1b40162e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<4>, x6: R<2>) {
	let mut x7 = [[0u8; 136]; 8];
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64);
	x8 = i341be2a7d728cccc(l, lid0, live, t0, x1, x2, x4, 1i32 != 0, x5, x7.as_mut_ptr() as *const u8, 0u32);
	x9 = ib27756f799afaf3c(l, lid0, live, x0, 1u32, x3, x7.as_mut_ptr() as *const u8, 0u32, x8);
	let t1 = splat(8u32);
	let t2 = x9 + t1;
	let t3 = i100028daf032426a(l, lid0, live, x0, 0u32);
	let t4 = splat(8u32.wrapping_mul(t3.wrapping_add(1u32)));
	let t5 = t2 + t4;
	let t6 = words2(t5);
	stj_u32(live, x6, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
}

/// `state_count`.
pub(super) unsafe fn i3cc65493a606480b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: R<4>, x4: &mut R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x5, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x5);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t7[r])));
		let t9 = t0 & t8;
		if any(&t9) {
			let t10 = t4.as_ptr() as *const u8;
			let t11 = i95b7b1a4dba09098(l, lid0, t9, t10, 0u32, x2, &mut x7, &mut x8);
			let t12 = t9 & t11;
			let mut t13: R<2> = t11;
			if any(&t12) {
				let t14 = ix_on(t12, t5);
				let t15 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t14, 80);
				let t16 = iece433800b9eb6e9(l, lid0, t12, t15, x7, x8, x3, &mut (*x4));
				t13 = bsl_r(t12, t16, t13);
			}
			res = bsl_r(t9, t13, res);
			live = live & !t9;
		}
		let t17 = t0 & live;
		if any(&t17) {
			let t18 = ix_on(t17, t5);
			x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		}
		let t19 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `layer_part_of`.
pub(super) unsafe fn i3ce62223eb65716c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = id32b86ce211559fa(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ch_range_candidate`.
pub(super) unsafe fn i3d1f530a7b38cab8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25dfb0cd1e3e9af8(l, lid0, live, x0, x1);
	if !(t0) {
		res = 0u32;
		return res;
	}
	x3 = ib9586f6cc7133904(l, lid0, live, x0, x1);
	x6 = 1u32;
	't1: loop {
		let mut t2: bool = x6 <= x2;
		if t2 {
			t2 = x6 <= 7u32;
		}
		if !t2 { break; }
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) != (5u32)) {
			res = 0u32;
			return res;
		}
		let t3 = splat64(x0 as usize as u64);
		let t4 = splat(x1);
		let t5 = splat(x3);
		let t6 = i3da48f1230a6f698(l, lid0, live, t3, t4, t5, &mut x4, &mut x5);
		if t6 {
			res = x6;
			return res;
		}
		x3 = ib9586f6cc7133904(l, lid0, live, x0, x3);
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0u32;
	return res;
}

/// `enc_resid`.
pub(super) unsafe fn i3d2399c3f172273a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<4>) -> [[u8; 16]; 8] {
	let [mut x4_0, mut x5_0, mut x6_0, mut x4_8, mut x5_8, mut x6_8] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = i0caa3a6fe68377b0(l, lid0, live, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x4_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 16);
	let t3 = ix_on(live, t1);
	x4_8 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t3, 16);
	let t4 = i4e9a4694a0dd4863(l, lid0, live, x2, x3);
	let t5 = ix_on(live, t1);
	x5_0 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t5, 16);
	let t6 = ix_on(live, t1);
	x5_8 = ld_u64((t4.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 16);
	x6_0 = x4_0 + x5_0;
	let t7 = x4_8 + x5_8;
	let t8 = lt64(x6_0, x4_0);
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = Z2;
		t9 = bsl_r(t11, t13, t9);
	}
	let t14: R<2> = lo(t9);
	x6_8 = t7 + cat_w(t14, Z2);
	let t15 = i0caa3a6fe68377b0(l, lid0, live, x0);
	let mut t16 = [[0u8; 16]; 8];
	let t17 = words4(x6_0);
	let t18 = words4(x6_8);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t17[8 + j] as u64) << 32 | t17[j] as u64); (t16[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64); }
	let t19 = i7e40a0e4af61aa62(l, lid0, live, t15.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32);
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn i3d775659f50567f1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x22, mut x24, mut x26, mut x28] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	let t15 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
	let t16 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z2;
	let t19 = ceq_r(t17, t18);
	let t20: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[r])));
	if any(&t20) {
		let t21: R<4>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = regs4(t23);
		let t27 = i617288eb7810a06e(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t28: R<2>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = regs2(t30);
			let t33 = splat(4u32);
			let t34 = t28 - t33;
			let t35 = splat(8u32);
			let t36 = t34 - t35;
			let t37 = splat(x20);
			let t38 = t36 + t37;
			let t39 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t38);
			let t40: R<4>;
			let t41 = bits(&t20);
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t45 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t44);
				t42[j] = vgetq_lane_u32::<0>(t45[0]);
				t42[8 + j] = vgetq_lane_u32::<0>(t45[2]);
			}
			t40 = regs4(t42);
			let t46: R<2>;
			let t47 = bits(&t20);
			let t48 = words4(t40);
			let mut t49 = [0u32; 8];
			let mut t50 = t47;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t52: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t53 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t51, t52, (t48[8 + j] as u64) << 32 | t48[j] as u64);
				t49[j] = vgetq_lane_u32::<0>(t53[0]);
			}
			t46 = regs2(t49);
			x22 = t46;
			let t54 = splat(4294967295u32);
			let t55 = ceq_r(x22, t54);
			let mut t56 = Z2;
			let t57 = t20 & t55;
			let t58 = t20 & !t55;
			{
				t56 = bsl_r(t57, t18, t56);
			}
			{
				t56 = bsl_r(t58, x22, t56);
			}
			let t59: u32;
			if ((x20) == (7u32)) {
				t59 = 8u32;
			} else {
				let t60: u32;
				if ((x20) == (6u32)) {
					t60 = 6u32;
				} else {
					t60 = x20.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
				}
				t59 = t60;
			}
			let t61 = bits(&t20);
			if t61 != 0 {
			    let j = 31 - t61.leading_zeros() as usize;
			    (x15.wrapping_add((388u32.wrapping_add(4u32.wrapping_mul(t59)) as u64) as usize) as *mut u32).write_unaligned(words2(t56)[j]);
			}
			let t62 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t63 = ib316ba7b47acd3cf(l, lid0, t20, x17, 104u32);
		let t64: R<4>;
		let t65 = bits(&t20);
		let mut t66 = [0u32; 16];
		let mut t67 = t65;
		while t67 != 0 {
			let j = t67.trailing_zeros() as usize;
			t67 &= t67 - 1;
			let t68 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t63.as_ptr());
			t66[j] = vgetq_lane_u32::<0>(t68[0]);
			t66[8 + j] = vgetq_lane_u32::<0>(t68[2]);
		}
		t64 = regs4(t66);
		let t69: R<2>;
		let t70 = bits(&t20);
		let t71 = words4(t64);
		let mut t72 = [0u32; 8];
		let mut t73 = t70;
		while t73 != 0 {
			let j = t73.trailing_zeros() as usize;
			t73 &= t73 - 1;
			let t74: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t75 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t74, t63.as_ptr(), (t71[8 + j] as u64) << 32 | t71[j] as u64);
			t72[j] = vgetq_lane_u32::<0>(t75[0]);
		}
		t69 = regs2(t72);
		x24 = t69;
		let t76 = splat(4294967295u32);
		let t77 = ceq_r(x24, t76);
		let mut t78 = Z2;
		let t79 = t20 & t77;
		let t80 = t20 & !t77;
		{
			t78 = bsl_r(t79, t18, t78);
		}
		{
			t78 = bsl_r(t80, x24, t78);
		}
		let t81 = bits(&t20);
		if t81 != 0 {
		    let j = 31 - t81.leading_zeros() as usize;
		    (x15.wrapping_add(424usize) as *mut u32).write_unaligned(words2(t78)[j]);
		}
		let t82: R<2>;
		let t83 = bits(&t20);
		let mut t84 = [0u32; 8];
		let mut t85 = t83;
		while t85 != 0 {
			let j = t85.trailing_zeros() as usize;
			t85 &= t85 - 1;
			let t86 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
			t84[j] = t86;
		}
		t82 = regs2(t84);
		let t87 = splat(33u32);
		let t88 = t82 - t87;
		let t89 = splat(7u32);
		let t90 = t88 + t89;
		let t91 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t90);
		let t92: R<4>;
		let t93 = bits(&t20);
		let mut t94 = [0u32; 16];
		let mut t95 = t93;
		while t95 != 0 {
			let j = t95.trailing_zeros() as usize;
			t95 &= t95 - 1;
			let t96: *const u8 = ((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t97 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t96);
			t94[j] = vgetq_lane_u32::<0>(t97[0]);
			t94[8 + j] = vgetq_lane_u32::<0>(t97[2]);
		}
		t92 = regs4(t94);
		let t98: R<2>;
		let t99 = bits(&t20);
		let t100 = words4(t92);
		let mut t101 = [0u32; 8];
		let mut t102 = t99;
		while t102 != 0 {
			let j = t102.trailing_zeros() as usize;
			t102 &= t102 - 1;
			let t103: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t104: *const u8 = ((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t105 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t103, t104, (t100[8 + j] as u64) << 32 | t100[j] as u64);
			t101[j] = vgetq_lane_u32::<0>(t105[0]);
		}
		t98 = regs2(t101);
		x26 = t98;
		let t106 = ceq_r(x26, t76);
		let mut t107 = Z2;
		let t108 = t20 & t106;
		let t109 = t20 & !t106;
		{
			t107 = bsl_r(t108, t18, t107);
		}
		{
			t107 = bsl_r(t109, x26, t107);
		}
		let t110 = bits(&t20);
		if t110 != 0 {
		    let j = 31 - t110.leading_zeros() as usize;
		    (x15.wrapping_add(416usize) as *mut u32).write_unaligned(words2(t107)[j]);
		}
	}
	let t111 = ib28306d6ee9446db(l, lid0, arg0, x16, x17, x13);
	x28 = t18;
	x29 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x30 = x9;
	loop {
		let t112 = iota(x30);
		let t113 = splat(x29);
		let t114 = clt_r(t112, t113);
		if !all(&t114) { break; }
		let t115 = i741d2d3e57ad0b95(l, lid0, splat(u32::MAX), t111.as_ptr(), x30);
		let mut t116 = Z2;
		let t117 = !t115;
		{
			let t118 = splat(1u32);
			t116 = bsl_r(t115, t118, t116);
		}
		{
			t116 = bsl_r(t117, t18, t116);
		}
		x28 = x28 + t116;
		x30 = x30.wrapping_add(x10);
	}
	let mut t119 = live;
	loop {
		let t120 = iota(x30);
		let t121 = splat(x29);
		let t122 = clt_r(t120, t121);
		t119 = t119 & t122;
		if !any(&t119) { break; }
		let t123: R<2>;
		let t124 = bits(&t119);
		if t124.count_ones() <= 2 {
			let mut t125 = [0u32; 8];
			let mut t126 = t124;
			while t126 != 0 {
				let j = t126.trailing_zeros() as usize;
				t126 &= t126 - 1;
				let t127 = iec229073dafd6695(l, lid0, t111.as_ptr(), x30.wrapping_add(j as u32));
				t125[j] = vgetq_lane_u32::<0>(t127[0]);
			}
			t123 = regs2(t125);
		} else {
			t123 = i741d2d3e57ad0b95(l, lid0, t119, t111.as_ptr(), x30);
		}
		let mut t128 = Z2;
		let t129 = t119 & t123;
		let t130 = t119 & !t123;
		{
			let t131 = splat(1u32);
			t128 = bsl_r(t129, t131, t128);
		}
		{
			t128 = bsl_r(t130, t18, t128);
		}
		let t132 = x28 + t128;
		x28 = bsl_r(t119, t132, x28);
		let t133 = t119 & live;
		x30 = x30.wrapping_add(x10);
	}
	let t134 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x28, x9, x10, arg8);
	x28 = splat(t134);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t135 = ceq_r(t17, t18);
		let t136 = live & t135;
		{
			let t137 = bits(&t136);
			if t137 != 0 {
			    let j = 31 - t137.leading_zeros() as usize;
			    (x15.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(words2(x28)[j]);
			}
		}
	}
}

/// `blk`.
#[inline]
pub(super) unsafe fn i3d841357b9cedabc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = i851c09288cf0ff52(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `rg_read`.
pub(super) unsafe fn i3da48f1230a6f698(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: &mut R<2>) -> bool {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z2; 10];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x5 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x5, t4);
	let t6: R<2> = lo(x2);
	let t7 = x0 + cat_w(t6, Z2);
	let t8 = lda_u32(t7, live);
	let t9 = splat(5u32);
	let t10 = cne_r(t8, t9);
	let t11 = t5 | t10;
	let t12 = live & !t11;
	let mut t13: R<2> = t11;
	if any(&t12) {
		let t14 = splat(12u32);
		let t15 = x2 + t14;
		let t16: R<2> = lo(t15);
		let t17 = x0 + cat_w(t16, Z2);
		let t18 = lda_u32(t17, t12);
		let t19 = splat(255u32);
		let t20 = t18 & t19;
		let t21: R<2>;
		let t22 = bits(&t12);
		if t22.count_ones() <= 2 {
			let t23 = words2(t20);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i0ef2788898beeb2c(l, lid0, splat(u32::MAX), t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = regs2(t24);
		} else {
			t21 = i5b6a124eac26a4bf(l, lid0, t12, t20);
		}
		let t27 = !t21;
		t13 = bsl_r(t12, t27, t13);
	}
	let t28 = t13 & live;
	if any(&t28) {
		res = 0i32 != 0;
		return res;
	}
	let t29 = splat(32u32);
	x6 = x2 + t29;
	let t30 = splat(16u32);
	x7 = x6 + t30;
	let t31: R<2> = lo(x6);
	let t32 = x0 + cat_w(t31, Z2);
	let t33 = lda_u32(t32, live);
	let t34 = splat(2u32);
	let t35 = ceq_r(t33, t34);
	let t36 = splat(4u32);
	let t37 = x6 + t36;
	let t38: R<2> = lo(t37);
	let t39 = x0 + cat_w(t38, Z2);
	let t40 = lda_u32(t39, live);
	let t41 = splat(255u32);
	let t42 = t40 & t41;
	let t43 = ceq_r(t42, x5);
	x8 = t35 & t43;
	let t44: R<2> = lo(x7);
	let t45 = x0 + cat_w(t44, Z2);
	let t46 = lda_u32(t45, live);
	let t47 = ceq_r(t46, t34);
	let t48 = x7 + t36;
	let t49: R<2> = lo(t48);
	let t50 = x0 + cat_w(t49, Z2);
	let t51 = lda_u32(t50, live);
	let t52 = t51 & t41;
	let t53 = ceq_r(t52, x5);
	x9 = t47 & t53;
	let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x8[r])));
	let t55: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x9[r])));
	let t56 = ceq_r(t54, t55);
	let t57 = t56 & live;
	if any(&t57) {
		res = 0i32 != 0;
		return res;
	}
	let mut t58 = Z2;
	let t59 = live & x8;
	let t60 = live & !x8;
	{
		t58 = bsl_r(t59, x6, t58);
	}
	{
		t58 = bsl_r(t60, x7, t58);
	}
	x10 = t58;
	let mut t61 = Z2;
	let t62 = live & x8;
	let t63 = live & !x8;
	{
		t61 = bsl_r(t62, x7, t61);
	}
	{
		t61 = bsl_r(t63, x6, t61);
	}
	x11 = t61;
	let t64: R<2> = lo(x11);
	let t65 = x0 + cat_w(t64, Z2);
	x12 = lda_u32(t65, live);
	let t66 = ceq_r(x12, t36);
	let t67 = ceq_r(x12, t9);
	let t68 = t66 | t67;
	let t69 = ceq_r(x12, t34);
	let t70 = x11 + t36;
	let t71: R<2> = lo(t70);
	let t72 = x0 + cat_w(t71, Z2);
	let t73 = lda_u32(t72, live);
	let t74 = t73 & t41;
	let t75 = cne_r(t74, x5);
	let t76 = t69 & t75;
	x13 = t68 | t76;
	let t77 = x10 + t36;
	let t78: R<2> = lo(t77);
	let t79 = x0 + cat_w(t78, Z2);
	let t80 = lda_u32(t79, live);
	let t81: R<2> = R(core::array::from_fn(|r| vshlq_u32(t80[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x14 = t81 & t41;
	let t82 = !x13;
	let t83 = splat(8u32);
	let t84 = x1 + t83;
	let t85: R<2> = lo(t84);
	let t86 = x0 + cat_w(t85, Z2);
	let t87 = lda_u32(t86, live);
	let t88 = cge_r(x14, t87);
	let t89 = t82 | t88;
	let t90 = t89 & live;
	if any(&t90) {
		res = 0i32 != 0;
		return res;
	}
	let t91 = t36 * x14;
	let t92 = t83 + t91;
	let t93 = t36 * t92;
	let t94 = x1 + t93;
	let t95: R<2> = lo(t94);
	let t96 = x0 + cat_w(t95, Z2);
	let t97 = lda_u32(t96, live);
	let t98 = splat(1u32);
	let t99 = cne_r(t97, t98);
	let t100 = splat(28u32);
	let t101 = x1 + t100;
	let t102: R<2> = lo(t101);
	let t103 = x0 + cat_w(t102, Z2);
	let t104 = lda_u32(t103, live);
	let t105: R<2> = R(core::array::from_fn(|r| vshlq_u32(t104[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x14[r], vdupq_n_u32(31)))))));
	let t106 = t105 & t98;
	let t107 = Z2;
	let t108 = cne_r(t106, t107);
	let t109 = t99 | t108;
	let t110 = t109 & live;
	if any(&t110) {
		res = 0i32 != 0;
		return res;
	}
	let mut t111 = Z2;
	let t112 = live & x8;
	let t113 = live & !x8;
	{
		t111 = bsl_r(t112, t107, t111);
	}
	{
		t111 = bsl_r(t113, t98, t111);
	}
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t111, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, x14, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	res = 1i32 != 0;
	return res;
}

/// `probe_outside`.
pub(super) unsafe fn i3e0103b4f7f30eb7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = i28cd41d04e698da9(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14 = t10 | t13;
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `text_hex`.
pub(super) unsafe fn i3e28a35b8784092f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo(x1);
	let t2 = x0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = live & t6;
	{
		let t8 = x1;
		x1 = x1 - t7;
	}
	let t9 = ceq_r(x1, x2);
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13 = clt_r(x1, x2);
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14: R<2> = lo(x1);
			let t15 = x0 + cat_w(t14, Z2);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = x4 - t16;
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = Z2;
			let t21 = t12 & t19;
			let t22 = t12 & !t19;
			{
				let t23 = x4 - t16;
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = x4 | t24;
				let t26 = splat(97u32);
				let t27 = t25 - t26;
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = Z2;
				let t31 = t22 & t29;
				let t32 = t22 & !t29;
				{
					let t33 = x4 | t24;
					let t34 = t33 - t26;
					let t35 = t34 + t18;
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = t12 & t38;
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = live & !t39;
			}
			let t41 = t12 & live;
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<2> = lo(x5);
				let t44 = t42 + cat_w(t43, Z2);
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = t41 & t45;
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = live & !t46;
				}
			}
			let t48 = t12 & live;
			let t49 = splat(1u32);
			let t50 = x1 + t49;
			let t51 = x1;
			x1 = t50;
			t12 = t12 & live;
		}
		if any(&live) {
			let t52: R<2> = lo(x3);
			res = bsl_r(live, t52, res);
			live = live & !live;
		}
	}
	res
}

/// `probe_outside`.
pub(super) unsafe fn i3e2a361ea2d744e9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = ie0560e2764323d37(l, lid0, live, x1, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14 = t10 | t13;
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `text_ok`.
pub(super) unsafe fn i3e3c10c3adce7187(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = idfd99ab8a85b85a5(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x3, t4);
		let t6 = t0 & t5;
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn i3e435310a91e2ea2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = i7f6576c8cc8f6078(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic988f166beb94338(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	ie6dc338a1aad12d7(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

