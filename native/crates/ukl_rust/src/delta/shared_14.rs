//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_digests_inner`.
pub(super) unsafe fn id7dbf248fcf96081(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i1412dc82e41ce654(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = splat(u32::MAX);
	let t20 = n32(t19, 0);
	let t21 = if any_n(&t20) { ifa34a76351e5b729(l, lid0, t20, n64(t17, 0), n32(t18, 0)) } else { Z4 };
	let t22 = n32(t19, 1);
	let t23 = if any_n(&t22) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t22, n64(t17, 1), n32(t18, 1)) } else { Z4 };
	let t24 = n32(t19, 2);
	let t25 = if any_n(&t24) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t24, n64(t17, 2), n32(t18, 2)) } else { Z4 };
	let t26 = n32(t19, 3);
	let t27 = if any_n(&t26) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t26, n64(t17, 3), n32(t18, 3)) } else { Z4 };
	let t28 = j64([t21, t23, t25, t27]);
	let t29 = iota(0u32);
	let t30 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t29, 40);
	let t31 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t28, t30);
	let t32 = splat64(arg0 as usize as u64);
	let t33 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t34 = splat(u32::MAX);
	let t35 = n32(t34, 0);
	let t36 = if any_n(&t35) { ifa34a76351e5b729(l, lid0, t35, n64(t32, 0), n32(t33, 0)) } else { Z4 };
	let t37 = n32(t34, 1);
	let t38 = if any_n(&t37) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t37, n64(t32, 1), n32(t33, 1)) } else { Z4 };
	let t39 = n32(t34, 2);
	let t40 = if any_n(&t39) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t39, n64(t32, 2), n32(t33, 2)) } else { Z4 };
	let t41 = n32(t34, 3);
	let t42 = if any_n(&t41) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t41, n64(t32, 3), n32(t33, 3)) } else { Z4 };
	x17 = j64([t36, t38, t40, t42]);
	let t43 = addrs_w(x17, splat(u32::MAX));
	let t44 = splat64(arg0 as usize as u64);
	let t45 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t46 = splat(u32::MAX);
	let t47 = n32(t46, 0);
	let t48 = if any_n(&t47) { ifa34a76351e5b729(l, lid0, t47, n64(t44, 0), n32(t45, 0)) } else { Z4 };
	let t49 = n32(t46, 1);
	let t50 = if any_n(&t49) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t49, n64(t44, 1), n32(t45, 1)) } else { Z4 };
	let t51 = n32(t46, 2);
	let t52 = if any_n(&t51) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t51, n64(t44, 2), n32(t45, 2)) } else { Z4 };
	let t53 = n32(t46, 3);
	let t54 = if any_n(&t53) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t53, n64(t44, 3), n32(t45, 3)) } else { Z4 };
	let t55 = j64([t48, t50, t52, t54]);
	let t56 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t29, 40);
	let t57 = ia8fcfadca1b4d4e4(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t58 = ld_u32((t57.as_ptr() as *const u8) as *const u8, t29, 184);
	let t59 = if641a39680684fdd(l, lid0, splat(u32::MAX), t31.as_ptr() as *const u8, 0u32);
	let t60 = t58 * t59;
	let t61 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t55, t56, t60);
	if2c2ee0f06a04c7c(l, lid0, t16.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, t61.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `rr_of`.
pub(super) unsafe fn id8ae0fef815d7d2c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<16>, x3: R<16>, x4: R<16>, x5: R<16>) -> [[u8; 168]; 32] {
	let mut x6 = [[0u8; 168]; 32];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words8(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words8(t1);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = words8(t1);
	stj_u64(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t6[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t7 = x4 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64);
		let t8 = lda_u32(t7, live);
		let t9 = words8(t1);
		stj_u32(live, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 168));
		let t10 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `ord_place`.
pub(super) unsafe fn id8f0e64ffad984cf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat_n(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo_n(t7);
	let t9 = x1 + cat_w_n(t8, Z2);
	let t10 = addrs_w_n(t9, live);
	x9 = ldj_u32_n(|j| (t10[j] as *const u8) as *const u8);
	let t11 = x5 - x8;
	x10 = x7 + t11;
	let t12 = x3 - x7;
	let t13 = clt_r(t12, x6);
	let mut t14 = Z2;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		t14 = bsl_r(t15, x3, t14);
	}
	{
		let t17 = x7 + x6;
		t14 = bsl_r(t16, t17, t14);
	}
	x11 = t14;
	x12 = x7;
	let mut t18 = live;
	loop {
		let t19 = clt_r(x12, x11);
		t18 = t18 & t19;
		if !any_n(&t18) { break; }
		let mut t20 = Z2;
		let t21 = ceq_r(x12, x8);
		let t22 = t18 & t21;
		if any_n(&t22) {
			t20 = t20 | t22;
		}
		let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t20[r])));
		if any_n(&t23) {
			x13 = x12;
			let t24 = x11 - x12;
			let t25 = clt_r(t24, x4);
			let mut t26 = Z2;
			let t27 = t23 & t25;
			let t28 = t23 & !t25;
			{
				t26 = bsl_r(t27, x11, t26);
			}
			{
				let t29 = x12 + x4;
				t26 = bsl_r(t28, t29, t26);
			}
			x14 = t26;
			let mut t30 = t23;
			loop {
				let t31 = clt_r(x13, x14);
				t30 = t30 & t31;
				if !any_n(&t30) { break; }
				let t32 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-1))));
				let t33 = t5 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo_n(t34);
				let t36 = x1 + cat_w_n(t35, Z2);
				let t37 = addrs_w_n(t36, t30);
				let t38 = ldj_u32_n(|j| (t37[j] as *const u8) as *const u8);
				let t39 = i1be564b96e8c1777(l, lid0, t30, x0b, x0i, t38, x9);
				let t40 = t30 & t39;
				{
					let t41 = splat_n(1u32);
					let t42 = x15 + t41;
					x13 = bsl_r(t40, t42, x13);
				}
				let t43 = t30 & !t39;
				{
					x14 = bsl_r(t43, x15, x14);
				}
			}
			let t44 = x13 - x12;
			let t45 = x10 + t44;
			x10 = bsl_r(t23, t45, x10);
		}
		let t46 = t18 & live;
		let t47 = x12 + x4;
		x12 = bsl_r(t46, t47, x12);
	}
	res = x10;
	return res;
}

/// `order_passes_again_inner`.
pub(super) unsafe fn id927291ecd0cf0c4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z8;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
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
						t6 = iac1e5aade7120a4a(l, lid0, live, x9);
					}
					if t6 {
						i9d87fe6f1590986e(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i420c9a0e182c07ce(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z8;
					let t12 = live & x10;
					let t13 = live & !x10;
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
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z8;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<8>;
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
								let t28 = i46e6385abd62a547(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i46e6385abd62a547(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i9d87fe6f1590986e(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_work`.
pub(super) unsafe fn id92fc9a4024f45f1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<16> {
	let [mut x1, mut x2] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z16;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn id9384323d3163d38(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i4a4d376b2ddc7300(l, lid0, live, x0, 88u32, 1u32);
	let t0 = eq64_n(x1, splat64_n(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64_n(0u64);
		t1 = bsl_w_n(t2, t4, t1);
	}
	if any_n(&t3) {
		let t5 = x1 - splat64_n(1u64);
		let t6: R<4>;
		let t7 = bits_n(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64_n((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i90e54cbbdef1a689(l, lid0, splat_n(u32::MAX), x0, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = i90e54cbbdef1a689(l, lid0, t3, x0, t5);
		}
		t1 = bsl_w_n(t3, t6, t1);
	}
	x4 = t1;
	x5 = i90e54cbbdef1a689(l, lid0, live, x0, x1);
	x6 = splat_n(a0);
	let mut t13 = live;
	loop {
		let t14 = i004f2ce6f62efcdd(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = Z2;
		let t16 = cne_r(t14, t15);
		let t17 = splat_n(4294967295u32);
		let t18 = cne_r(x8, t17);
		let t19 = t16 & t18;
		t13 = t13 & t19;
		if !any_n(&t13) { break; }
		x9 = 0u32;
		let mut t20 = t13;
		loop {
			let t21 = splat_n(x9);
			let t22 = clt_r(t21, x8);
			t20 = t20 & t22;
			if !any_n(&t20) { break; }
			let t23 = ge64_n(x4, x5);
			let t24 = splat64_n(x3) + x4;
			let t25 = cat_w_n(t20, t20);
			let t26 = t24 & t25;
			let t27 = splat64_n(a1 as usize as u64) + t26;
			let t28 = addrs_w_n(t27, t20);
			let t29 = ldj_u8_n(|j| (t28[j] as *const u8) as *const u8);
			let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t31 = splat_n(255u32);
			let t32 = t30 & t31;
			let t33 = cne_r(t29, t32);
			let t34 = t23 | t33;
			let t35 = t20 & t34;
			{
				let t36 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			let t37 = t20 & live;
			let t38 = x9;
			x9 = x9.wrapping_add(1u32);
			let t39 = x4 + splat64_n(1u64);
			let t40 = x4;
			x4 = bsl_w_n(t37, t39, x4);
			t20 = t20 & live;
		}
		t13 = t13 & live;
	}
	if any_n(&live) {
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = eq64_n(x4, x5);
		let t44 = t42 & t43;
		res = bsl_r(live, t44, res);
		live = live & !live;
	}
	res
}

/// `delta_sort_again`.
pub(super) unsafe fn id97c268fb67d6501(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0: R<8> = lo(x1);
	let t1 = x0 + cat_w(t0, Z8);
	x3 = lda_u32(t1, live);
	let t2 = cge_r(x3, x2);
	let t3 = t2 & live;
	if any(&t3) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t4 = splat(16u32);
	let t5 = t4 * x3;
	let t6: R<8> = lo(x1);
	let t7 = x0 + cat_w(t6, Z8);
	sta_u32(t7, live, t5);
	let t8 = splat(4u32);
	let t9 = x1 + t8;
	let t10: R<8> = lo(t9);
	let t11 = x0 + cat_w(t10, Z8);
	let t12 = lda_u32(t11, live);
	let t13 = splat(1u32);
	let t14 = t12 ^ t13;
	sta_u32(t11, live, t14);
	let t15 = t4 * x3;
	res = clt_r(t15, x2);
	return res;
}

/// `sk_ranks_made`.
pub(super) unsafe fn id9d1d6a7dbdbe4aa(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = splat(x1);
		let t1 = i49542cd2063b140d(l, lid0, live, x0, t0);
		let t2 = x0 + splat64(80u64);
		let t3 = t2 + splat64(x1 as u64);
		let t4 = splat(t1 as u32);
		sta_u8(t3, live, t4);
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t6 = x0 + splat64(8u64);
	let t7 = splat64(3u64);
	sta_u64(t6, live, t7);
	let t8 = x0 + splat64(16u64);
	let t9 = splat64(18446744073709551615u64);
	sta_u64(t8, live, t9);
}

/// `reach`.
pub(super) unsafe fn ida023589e87e34fb(l: &Launch, lid0: u32, k: R<8>, arg5: *const u8, x1: u32, x2: R<16>) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = t0 & live;
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: R<8> = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = ibb399f5c8f3860c7(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ida25a73044482f61(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `names_of`.
pub(super) unsafe fn ida549bef03c7ce20(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = Z8;
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	let t0 = n32(live, 0);
	let t1 = if any_n(&t0) { ib16d8e7ba418c146(l, lid0, t0, n64(x0, 0), n32(x1, 0)) } else { Z2 };
	let t2 = n32(live, 1);
	let t3 = if any_n(&t2) { ib16d8e7ba418c146(l, lid0.wrapping_add(8u32), t2, n64(x0, 1), n32(x1, 1)) } else { Z2 };
	let t4 = n32(live, 2);
	let t5 = if any_n(&t4) { ib16d8e7ba418c146(l, lid0.wrapping_add(16u32), t4, n64(x0, 2), n32(x1, 2)) } else { Z2 };
	let t6 = n32(live, 3);
	let t7 = if any_n(&t6) { ib16d8e7ba418c146(l, lid0.wrapping_add(24u32), t6, n64(x0, 3), n32(x1, 3)) } else { Z2 };
	x2 = j32([t1, t3, t5, t7]);
	let t8 = i444101c2606a7ed9(l, lid0, live, x0, x1);
	let t9 = words8(live);
	for j in 0..32 { if t9[j] != 0 { core::ptr::copy(((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t10 = splat(41u32);
	let t11 = ceq_r(x2, t10);
	let t12 = splat(42u32);
	let t13 = ceq_r(x2, t12);
	let t14 = t11 | t13;
	let t15: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
	let t16 = iota(0u32);
	let t17 = words8(t16);
	stj_u8(live, t15, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t17[j] as usize * 56));
	let t18 = ix_on(live, t16);
	let t19 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t18, 56);
	let t20 = tst_r(t19, t19);
	let t21 = live & !t20;
	let mut t22: R<8> = t20;
	if any(&t21) {
		let t23 = splat(51u32);
		let t24 = cge_r(x2, t23);
		let t25 = t21 & t24;
		let mut t26: R<8> = t24;
		if any(&t25) {
			let t27 = n32(t25, 0);
			let t28 = if any_n(&t27) { ifdad620536fd2893(l, lid0, t27, n64(x0, 0), n32(x1, 0)) } else { Z2 };
			let t29 = n32(t25, 1);
			let t30 = if any_n(&t29) { ifdad620536fd2893(l, lid0.wrapping_add(8u32), t29, n64(x0, 1), n32(x1, 1)) } else { Z2 };
			let t31 = n32(t25, 2);
			let t32 = if any_n(&t31) { ifdad620536fd2893(l, lid0.wrapping_add(16u32), t31, n64(x0, 2), n32(x1, 2)) } else { Z2 };
			let t33 = n32(t25, 3);
			let t34 = if any_n(&t33) { ifdad620536fd2893(l, lid0.wrapping_add(24u32), t33, n64(x0, 3), n32(x1, 3)) } else { Z2 };
			let t35 = j32([t28, t30, t32, t34]);
			t26 = bsl_r(t25, t35, t26);
		}
		t22 = bsl_r(t21, t26, t22);
	}
	let t36: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r])));
	let t37 = words8(t16);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	let t38 = (x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize);
	let t39 = n32(live, 0);
	let t40 = if any_n(&t39) { i8edafe41eca90f80(l, lid0, t39, n64(x0, 0), n32(x1, 0), t38, 0u32) } else { Z2 };
	let t41 = n32(live, 1);
	let t42 = if any_n(&t41) { i8edafe41eca90f80(l, lid0.wrapping_add(8u32), t41, n64(x0, 1), n32(x1, 1), t38, 0u32.wrapping_add(8u32)) } else { Z2 };
	let t43 = n32(live, 2);
	let t44 = if any_n(&t43) { i8edafe41eca90f80(l, lid0.wrapping_add(16u32), t43, n64(x0, 2), n32(x1, 2), t38, 0u32.wrapping_add(16u32)) } else { Z2 };
	let t45 = n32(live, 3);
	let t46 = if any_n(&t45) { i8edafe41eca90f80(l, lid0.wrapping_add(24u32), t45, n64(x0, 3), n32(x1, 3), t38, 0u32.wrapping_add(24u32)) } else { Z2 };
	let t47 = j32([t40, t42, t44, t46]);
	let t48: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r])));
	let t49 = words8(t16);
	stj_u8(live, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t49[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `merge_count_items_n`.
pub(super) unsafe fn ida79c5b0ee1d25d2(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x7_12, mut x6_36] = [Z8; 2];
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `sk_label_remove`.
pub(super) unsafe fn idad60df83581d517(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, mut x2: R<16>) {
	let mut x3 = Z8;
	let mut x4 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i49c910f5b3ad1f9e(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		return;
	}
	x3 = i2949c9afe1bb9537(l, lid0, live, x0, x1);
	let t3 = x0 + splat64(18768u64);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = t7 + splat64(1u64.wrapping_mul(8u64));
	x4 = lda_u64(t8, live);
	let t9 = lt64(x2, x4);
	let mut t10 = Z16;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = x0 + splat64(18768u64);
	let t14: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t15: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t16 = cat_w(t14, t15);
	let t17 = t13 + t16;
	let t18 = t17 + splat64(0u64.wrapping_mul(8u64));
	let t19 = lda_u64(t18, live);
	let t20 = ne64(t19, x1);
	let t21 = eq64(x2, splat64(0u64));
	let t22 = t20 | t21;
	let t23 = t22 & live;
	if any(&t23) {
		return;
	}
	let t24 = x0 + splat64(64u64);
	let t25 = lda_u64(t24, live);
	let t26 = splat64(2u64) * x4;
	let t27 = t26 * x2;
	let t28 = x2 * x2;
	let t29 = t27 - t28;
	let t30 = t25 - t29;
	sta_u64(t24, live, t30);
	let t31 = x0 + splat64(18768u64);
	let t32: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t33: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t34 = cat_w(t32, t33);
	let t35 = t31 + t34;
	let t36 = t35 + splat64(1u64.wrapping_mul(8u64));
	let t37 = lda_u64(t36, live);
	let t38 = t37 - x2;
	sta_u64(t36, live, t38);
	let t39 = eq64(x4, x2);
	let t40 = t39 & live;
	if any(&t40) {
		let t41 = x0 + splat64(72u64);
		let t42 = lda_u64(t41, live);
		let t43 = t42;
		let t44 = t42 + splat64(1u64);
		sta_u64(t41, live, t44);
	}
}

/// `sort_items`.
pub(super) unsafe fn idafc51b2bb995be7(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i5b2de6dd9ee34bbf(l, lid0, live, x0b, x0i);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = Z8;
		return res;
	}
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = t5 + splat64(8u64);
	let t7 = Z8;
	sta_u32(t6, live, t7);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b as *const u8, t8, 64);
	let t10 = splat(12u32);
	i32d7399e96adb9dd(l, lid0, live, t9, t10);
	let t11 = ix_on(live, t3);
	let t12 = ld_u64(x1b as *const u8, t11, 64);
	let t13 = splat(24u32);
	i32d7399e96adb9dd(l, lid0, live, t12, t13);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = splat(32u32);
	i32d7399e96adb9dd(l, lid0, live, t15, t16);
	let t17 = iota(x0i);
	let t18 = ix_on(live, t17);
	res = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t18, 40);
	return res;
}

/// `merge_ranges_items_inner`.
pub(super) unsafe fn idb00e39322095bbd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i8ab3a22291c6548d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_reduce64`.
pub(super) unsafe fn idb70788c6567ea6f(l: &Launch, lid0: u32, x0: u32, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3 = Z2;
	let mut live = splat_n(u32::MAX);
	let mut res = Z4;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s_n(x1, x2);
	let t0: R<4>;
	if ((x0) == (1u32)) {
		let mut t1 = Z4;
		let t2 = !x3;
		{
			t1 = bsl_w_n(x3, x1, t1);
		}
		{
			t1 = bsl_w_n(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = Z4;
		let t4 = !x3;
		{
			t3 = bsl_w_n(x3, x2, t3);
		}
		{
			t3 = bsl_w_n(t4, x1, t3);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn idc5cb370385cb514(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i4d934c5f2fed3dbd(l, lid0, live, x0, x1, x2);
	res = iffa0ec1e6b10a40e(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn idcdfaae6f122a1f2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = if7af9f71947e0ea0(l, lid0, live, x0b, x0i, x1);
	res = cat_w_n(lo_n(t0), Z2);
	return res;
}

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn iddb98302a82812b3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i729803cf1fbf4178(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `sk_cell`.
pub(super) unsafe fn iddba0acdbad5ec7f(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(32u32);
	let t1 = x0 * t0;
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = t1 + t3;
	let t5 = splat(1u32);
	res = t4 - t5;
	return res;
}

/// `k0_put`.
pub(super) unsafe fn iddf877c58dfc0a21(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u8_n(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u32_n(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat_n(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = t7 & t6;
	let t9 = live & t8;
	if any_n(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			let t11 = i659fac6f66a38214(l, lid0, t10, x1);
			let t12 = splat_n(x3);
			let t13 = clt_r(t12, t11);
			t10 = t10 & t13;
			if !any_n(&t10) { break; }
			let t14 = ix_on_n(t10, t0);
			let t15 = ld_u64_n(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t14, 136);
			let t16 = ix_on_n(t10, t0);
			let t17 = ld_u32_n(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 136);
			let t18 = x2 + splat64_n((x3 as u64).wrapping_mul(8u64));
			let t19 = addrs_w_n(t18, t10);
			let t20 = ldj_u64_n(|j| (t19[j] as *const u8) as *const u8);
			ib675ea44b080267e(l, lid0, t10, t15, t17, x3, t20);
			let t21 = t10 & live;
			let t22 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t23 = ix_on_n(t9, t0);
		let t24 = ld_u64_n(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t23, 136);
		let t25 = ix_on_n(t9, t0);
		let t26 = ld_u32_n(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t25, 136);
		let t27 = ix_on_n(t9, t0);
		let t28 = ld_u32_n(x0b.wrapping_add(132u64 as usize) as *const u8, t27, 136);
		i5096e9f8c9a4892e(l, lid0, t9, t24, t26, t28);
		let t29 = ix_on_n(t9, t0);
		let t30 = ld_u32_n(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t29, 136);
		let t31 = t30;
		let t32 = splat_n(1u32);
		let t33 = t30 + t32;
		let t34 = words2(t0);
		stj_u32_n(t9, t33, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t34[j] as usize * 136));
	}
	let t35 = ix_on_n(live, t0);
	let t36 = ld_u32_n(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t35, 136);
	let t37 = t36;
	let t38 = splat_n(1u32);
	let t39 = t36 + t38;
	let t40 = words2(t0);
	stj_u32_n(live, t39, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t40[j] as usize * 136));
}

/// `k0_args`.
pub(super) unsafe fn ide2a07724719abb0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let mut x8 = [[0u8; 48]; 8];
	let [mut x7, mut x9] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x6 = splat64_n(0i64 as u64);
	let t0 = iota_n(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w_n(lo_n(t1), lo_n(t2));
	let t4 = splat64_n(x0b as usize as u64) + t3;
	let t5 = cat_w_n(lo_n(t4), hi_n(t4));
	x7 = ifbe0c8f5fe315330(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat_n(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = t6 & t8;
		if !any_n(&t6) { break; }
		let mut t9 = Z2;
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t12 = cat_w_n(lo_n(t10), lo_n(t11));
		let t13 = splat64_n(x0b as usize as u64) + t12;
		let t14 = cat_w_n(lo_n(t13), hi_n(t13));
		let t15 = i7ddc2bb75016c3ba(l, lid0, t6, t14, x7);
		let t16 = !t15;
		let t17 = t6 & t16;
		if any_n(&t17) {
			t9 = t9 | t17;
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
		if any_n(&t18) {
			loop {
				let t19 = words2(t18);
				for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t20 = ix_on_n(t18, t0);
				let t21 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t20, 200);
				let t22 = iota_n(0u32);
				let t23 = words2(t22);
				stj_u64_n(t18, t21, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 48));
				let t24 = cat_w_n(lo_n(x2), Z2);
				let t25 = words2(t22);
				stj_u64_n(t18, t24, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 48));
				let t26 = words2(t22);
				stj_u64_n(t18, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 48));
				let t27 = splat64_n(((-1i32) as i64) as u64);
				let t28 = words2(t22);
				stj_u64_n(t18, t27, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t28[j] as usize * 48));
				let t29 = x6 + splat64_n(1i64 as u64);
				let t30 = x6;
				x6 = bsl_w_n(t18, t29, x6);
				let t31 = words2(t22);
				stj_u64_n(t18, t30, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t31[j] as usize * 48));
				let t32 = cat_w_n(lo_n(x7), Z2);
				let t33 = words2(t22);
				stj_u64_n(t18, t32, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t33[j] as usize * 48));
				let t34: R<2> = R(core::array::from_fn(|r| vmulq_u32(t22[r], vdupq_n_u32(48))));
				let t35: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t22[r], vdupq_n_u32(48))));
				let t36 = cat_w_n(lo_n(t34), lo_n(t35));
				let t37 = splat64_n((x8.as_mut_ptr() as *const u8) as usize as u64) + t36;
				let t38 = cat_w_n(lo_n(t37), hi_n(t37));
				iddf877c58dfc0a21(l, lid0, t18, x1b, x1i, 2u32, t38);
				if !(0i32 != 0) { break; }
			}
			let mut t39 = t18;
			loop {
				x9 = i7f5aa8269f3273ed(l, lid0, t39, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t40 = cne_r(x9, t7);
				let t41 = t39 & t40;
				{
					res = bsl_r(t41, x9, res);
					live = live & !t41;
				}
				t39 = t39 & live;
				if any_n(&t39) {
					let t42 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
					t39 = t39 & t42;
				}
				if !any_n(&t39) { break; }
			}
		}
		let t43 = t6 & live;
		let t44: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t45: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t46 = cat_w_n(lo_n(t44), lo_n(t45));
		let t47 = splat64_n(x0b as usize as u64) + t46;
		let t48 = cat_w_n(lo_n(t47), hi_n(t47));
		let t49 = i56a3169ecac3ff5b(l, lid0, t43, t48, x4, x7);
		x7 = bsl_r(t43, t49, x7);
		t6 = t6 & live;
	}
	if any_n(&live) {
		let t50 = splat_n(4294967295u32);
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `merge_xpasses_items_inner`.
pub(super) unsafe fn ide6e7dada27e2e4e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i1ddf57e430045a42(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `probe_open`.
pub(super) unsafe fn ideb975a34b19659d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x7 = Z4;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = addrs_w_n(x0, live);
	let t1 = ldj_u64_n(|j| (t0[j] as *const u8) as *const u8);
	let t2 = iaf29fa530fc3ee75(l, lid0, live, t1, x1);
	let t3 = x0 + splat64_n(8u64);
	let t4: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t5 = words4(t3);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = x0 + splat64_n(84u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(84u64 as u64 as usize));
	sta_u32_n(t7, live, x1);
	let t9 = iota_n(0u32);
	let t10 = ix_on_n(live, t9);
	let t11 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t10, 64);
	let t12 = x0 + splat64_n(88u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(88u64 as u64 as usize));
	sta_u32_n(t12, live, t11);
	let t14 = ix_on_n(live, t9);
	let t15 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t14, 64);
	let t16 = x0 + splat64_n(104u64);
	let t17: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
	sta_u32_n(t16, live, t15);
	let t18 = ix_on_n(live, t9);
	let t19 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = x0 + splat64_n(108u64);
	let t21: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
	sta_u32_n(t20, live, t19);
	let t22 = x0 + splat64_n(96u64);
	let t23: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
	let t24 = splat_n(2u32);
	sta_u32_n(t22, live, t24);
	let t25 = ix_on_n(live, t9);
	let t26 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 64);
	let t27 = ix_on_n(live, t9);
	let t28 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = live & t29;
	{
		live = live & !t30;
	}
	if any_n(&live) {
		let t31 = ix_on_n(live, t9);
		let t32 = ld_u64_n((t2.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t31, 64);
		let t33 = t32 + splat64_n(0u64);
		let t34 = addrs_w_n(t33, live);
		let t35 = ldj_u8_n(|j| (t34[j] as *const u8) as *const u8);
		let t36 = x0 + splat64_n(92u64);
		let t37: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
		let t38 = ldj_u32_n(|j| (t37[j] as *const u8) as *const u8);
		let t39 = ceq_r(t35, t38);
		let t40 = live & t39;
		if any_n(&t40) {
			let t41 = ix_on_n(t40, t9);
			x3 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t41, 64);
			let t42 = ix_on_n(t40, t9);
			x4 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t42, 64);
			let mut t43 = t40;
			loop {
				let t44 = clt_r(x3, x4);
				t43 = t43 & t44;
				if !any_n(&t43) { break; }
				let t45 = x3 + x4;
				x5 = R(core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32(-1))));
				let t46 = x0 + splat64_n(92u64);
				let t47: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
				let t48 = ldj_u32_n(|j| (t47[j] as *const u8) as *const u8);
				let t49 = ia88c55366042daa9(l, lid0, t43, t2.as_ptr() as *const u8, 0u32, x5, t48);
				let t50 = x0 + splat64_n(72u64);
				let t51: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t52 = ldj_u64_n(|j| (t51[j] as *const u8) as *const u8);
				let t53 = lt64s_n(t49, t52);
				let t54 = t43 & t53;
				{
					let t55 = splat_n(1u32);
					let t56 = x5 + t55;
					x3 = bsl_r(t54, t56, x3);
				}
				let t57 = t43 & !t53;
				{
					x4 = bsl_r(t57, x5, x4);
				}
			}
			let t58 = x0 + splat64_n(96u64);
			let t59: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
			let t60 = Z2;
			sta_u32_n(t58, t40, t60);
			let t61 = x0 + splat64_n(104u64);
			let t62: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
			sta_u32_n(t61, t40, x3);
			live = live & !t40;
		}
		if any_n(&live) {
			let t63 = x0 + splat64_n(92u64);
			let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
			let t65 = ldj_u32_n(|j| (t64[j] as *const u8) as *const u8);
			x6 = ic61a55b50c7800de(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t65);
			let t66 = splat_n(4294967295u32);
			let t67 = ceq_r(x6, t66);
			let t68 = live & t67;
			{
				live = live & !t68;
			}
			if any_n(&live) {
				let t69 = ix_on_n(live, t9);
				let t70 = ld_u64_n((t2.as_ptr() as *const u8) as *const u8, t69, 64);
				let t71 = ix_on_n(live, t9);
				let t72 = ld_u64_n((t2.as_ptr() as *const u8) as *const u8, t71, 64);
				let t73 = x0 + splat64_n(72u64);
				let t74: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t75 = ldj_u64_n(|j| (t74[j] as *const u8) as *const u8);
				let t76 = splat64_n(2611923443488327891u64);
				let t77 = i5e51a38aae4e5a59(l, lid0, live, t72, 0u64, t76, t75);
				x7 = i879f1d31f6048760(l, lid0, live, t70, 0u64, x6, t77);
				let t78 = x0 + splat64_n(96u64);
				let t79: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
				let t80 = splat_n(1u32);
				sta_u32_n(t78, live, t80);
				let t81 = x0 + splat64_n(100u64);
				let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(100u64 as u64 as usize));
				sta_u32_n(t81, live, x6);
				let t83 = shr64_n(x7, 32u64 as u32);
				let t84: R<2> = lo_n(t83);
				let t85 = x0 + splat64_n(104u64);
				let t86: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				sta_u32_n(t85, live, t84);
				let t87 = x0 + splat64_n(104u64);
				let t88: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				let t89 = ldj_u32_n(|j| (t88[j] as *const u8) as *const u8);
				let t90: R<2> = lo_n(x7);
				let t91 = t89 + t90;
				let t92 = x0 + splat64_n(108u64);
				let t93: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
				sta_u32_n(t92, live, t91);
			}
		}
	}
}

/// `killed_above`.
pub(super) unsafe fn idf2d47f072041551(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat_n(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = idf8b5bae9d4c71f7(l, lid0, t0, x0b.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x0i, x2, x3);
		let t4 = t0 & t3;
		{
			let t5 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t8 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `layer_kills`.
pub(super) unsafe fn idf8b5bae9d4c71f7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i4067a6a477ffb86d(l, lid0, live, x0b, x0i, x1);
	let t0 = splat_n(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = iota_n(x0i);
		let t5 = ix_on_n(live, t4);
		let t6 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 4160);
		let t7 = if7e9a9d8c599d6f9(l, lid0, live, t6);
		let t8 = ix_on_n(live, t4);
		let t9 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
		let t10 = splat_n(5u32);
		let t11 = ic3c3d5bf3f123ba8(l, lid0, live, t9, x3, t10);
		let t12: R<2> = lo_n(t11);
		x4 = t7 + t12;
		let t13 = ix_on_n(live, t4);
		let t14 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 4160);
		let t15 = splat_n(3u32);
		let t16 = ic3c3d5bf3f123ba8(l, lid0, live, t14, x3, t15);
		x5 = lo_n(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any_n(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on_n(t17, t4);
			let t21 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 4160);
			i1128ea1dabd7c2c5(l, lid0, t17, t21, 1u32);
			let t22 = ix_on_n(t17, t4);
			let t23 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 4160);
			let t24 = splat_n(1u32);
			let t25 = ic3c3d5bf3f123ba8(l, lid0, t17, t23, x8, t24);
			let t26: R<2> = lo_n(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<2> = t32;
		if any_n(&t33) {
			let t35 = ix_on_n(t33, t4);
			let t36 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 4160);
			let t37 = splat_n(1u32);
			let t38 = ic3c3d5bf3f123ba8(l, lid0, t33, t36, x6, t37);
			let t39: R<2> = lo_n(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn idfcb48ff7d8e4552(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i91dea9df39a89793(l, lid0, live, x0, x1, x2);
	let t1 = iaf29fa530fc3ee75(l, lid0, live, x0, t0);
	res = i78532fe597dd0a72(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `drop_parts_drop_items_inner`.
pub(super) unsafe fn ie0083e2cd6609963(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = n32(live, 0);
					let t12 = if any_n(&t11) { Some(i47ee47e1a735a2b7(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i47ee47e1a735a2b7(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i47ee47e1a735a2b7(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i47ee47e1a735a2b7(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
					t6 = t12.or(t14).or(t16).or(t18).unwrap();
				} else {
					t6 = 0u32;
				}
				let t19 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t19);
				let t20 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_places_inner`.
pub(super) unsafe fn ie02351f497cc8a29(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on_n(live, t14);
		let t28 = ld_u32_n((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iec4d307925780fa8(l, lid0, live, t23, t25, t30);
		let t32 = ix_on_n(live, t14);
		let t33 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ix_on_n(live, t14);
		let t35 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t34, 40);
		let t36 = ix_on_n(live, t14);
		let t37 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t36, 40);
		x14 = i0902f18352205842(l, lid0, live, t33, t1, t35, t37);
		let t38 = i664ac232a0ea22b6(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = live & t39;
		if any_n(&t40) {
			if4c1d4072197b964(l, lid0, t40, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t41 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t42 = ix_on_n(live, t14);
		let t43 = ld_u32_n((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(x9, t45);
		let t47 = live & t46;
		if any_n(&t47) {
			let t48 = ic54027f278cd81cb(l, lid0, t47, t10.as_ptr() as *const u8, 0u32, x12);
			i6b8982f00ac6e1b4(l, lid0, t47, x12, t31.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x14, x9);
		}
		let t49 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t50 = ix_on_n(live, t14);
		let t51 = ld_u32_n((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = ic54027f278cd81cb(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x12);
		let t53 = ix_on_n(live, t14);
		let t54 = ld_u32_n((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat_n(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(x9, t57);
		let t59 = live & t58;
		if any_n(&t59) {
			let t60 = ic54027f278cd81cb(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			i3ea78fc24a20253d(l, lid0, t59, x12, t31.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x14, x9);
		}
	}
}

/// `consolidate_passes_more`.
pub(super) unsafe fn ie085129e4fb6e3a7(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_36 = Z8;
	let [mut x8, mut x7_0] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = id97c268fb67d6501(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `kept_of`.
pub(super) unsafe fn ie0c5cc7ba64c2df1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: R<4>, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = if12dd258eb9f1f5e(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z2;
	let t1 = iota_n(0u32);
	let t2: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w_n(lo_n(t2), lo_n(t3));
	let t5 = splat64_n((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w_n(lo_n(t5), hi_n(t5));
	x13 = i33183f364c123fd5(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat_n(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = t7 & t9;
		if !any_n(&t7) { break; }
		let mut t10 = Z2;
		let t11 = i26a2ce5f3e60b2a6(l, lid0, t7, arg0, x1, x13);
		let t12 = !t11;
		let t13 = t7 & t12;
		if any_n(&t13) {
			t10 = t10 | t13;
		}
		let t14: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any_n(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = x7 + x12;
					let t16 = splat64_n(arg0 as usize as u64);
					let t17 = splat_n(a0);
					let t18 = splat_n(x14);
					let t19 = if0e0c479d421a846(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64_n(x6 as usize as u64);
					i653662af0ab7c172(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = x7 + x12;
				let t23 = splat64_n(x6 as usize as u64);
				i5096e9f8c9a4892e(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64_n(x8, splat64_n(0u64));
			let t25 = splat_n(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = t24 & t26;
			let t28 = t14 & t27;
			{
				let t29 = x9 + x12;
				i1d47310ff8bf585e(l, lid0, t28, x8, t29, x4);
			}
			let t30 = x12;
			x12 = x12 - t14;
		}
		let t31 = t7 & live;
		let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
		let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
		let t34 = cat_w_n(lo_n(t32), lo_n(t33));
		let t35 = splat64_n((t0.as_ptr() as *const u8) as usize as u64) + t34;
		let t36 = cat_w_n(lo_n(t35), hi_n(t35));
		let t37 = i33183f364c123fd5(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `merge_sort_inner`.
pub(super) unsafe fn ie1a294a58f65221b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16] = [Z2; 3];
	let [mut x12, mut x11_0] = [Z4; 2];
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = ix_on_n(live, t14);
		x11_0 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w_n(x11_0, live);
		let t20 = ix_on_n(live, t14);
		x11_16 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t23 = addrs_w_n(x12, live);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = icf7bfadbfa04391e(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t25, x9);
		let t27 = splat_n(4u32);
		let t28 = t27 * t26;
		let t29 = x11_16 + t28;
		let t30: R<2> = lo_n(t29);
		let t31 = x11_0 + cat_w_n(t30, Z2);
		sta_u32_n(t31, live, x9);
	}
}

/// `atoms_span`.
pub(super) unsafe fn ie2300e61e20da63e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> R<16> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	x3 = t2 + splat64(x1 as u64);
	let t3 = x3 & splat64(!(x2.wrapping_sub(1u32) as u64));
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 16);
	let t6 = t5 + x3;
	let t7 = lda_u32(t6, live);
	let t8 = sx64(t7);
	let t9 = t8 * splat64((x2 as i64) as u64);
	res = t3 + t9;
	return res;
}

/// `sk_label_grow`.
pub(super) unsafe fn ie236cdb1b11211de(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x1, mut x9] = [Z8; 2];
	let [mut x4, mut x7, mut x8] = [Z16; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = x0 + splat64(56u64);
	let t3 = lda_u64(t2, live);
	let t4: R<8> = lo(t3);
	let t5 = splat(1u32);
	let t6 = t4 + t5;
	let t7 = splat(2u32);
	let t8 = t7 * t6;
	let t9 = cle_r(t8, x1);
	let t10 = splat(2048u32);
	let t11 = cge_r(x1, t10);
	let t12 = t9 | t11;
	let t13 = t12 & live;
	if any(&t13) {
		return;
	}
	x2 = 0u32;
	loop {
		let t14 = splat(x2);
		let t15 = clt_r(t14, x1);
		let t16 = t15 & live;
		if !any(&t16) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			let t17 = x0 + splat64(18768u64);
			let t18 = t17 + splat64((x2 as u64).wrapping_mul(16u64));
			let t19 = t18 + splat64((x3 as u64).wrapping_mul(8u64));
			x4 = lda_u64(t19, live);
			let t20: R<8> = lo(x4);
			let t21 = x0 + splat64(51536u64);
			let t22 = t21 + splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64));
			sta_u32(t22, live, t20);
			let t23 = shr64(x4, 32u64 as u32);
			let t24: R<8> = lo(t23);
			let t25 = x0 + splat64(51536u64);
			let t26 = t25 + splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64));
			sta_u32(t26, live, t24);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t29 = t7 * x1;
	let t30 = x0 + splat64(48u64);
	let t31 = cat_w(lo(t29), Z8);
	sta_u64(t30, live, t31);
	x5 = 0u32;
	loop {
		let t32 = t7 * x1;
		let t33 = splat(x5);
		let t34 = clt_r(t33, t32);
		let t35 = t34 & live;
		if !any(&t35) { break; }
		let t36 = x0 + splat64(18768u64);
		let t37 = t36 + splat64((x5 as u64).wrapping_mul(16u64));
		let t38 = t37 + splat64(0u64.wrapping_mul(8u64));
		let t39 = splat64((-1i64) as u64);
		sta_u64(t38, live, t39);
		let t40 = x0 + splat64(18768u64);
		let t41 = t40 + splat64((x5 as u64).wrapping_mul(16u64));
		let t42 = t41 + splat64(1u64.wrapping_mul(8u64));
		let t43 = splat64(0i64 as u64);
		sta_u64(t42, live, t43);
		let t44 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t45 = x0 + splat64(56u64);
	let t46 = splat64(0u64);
	sta_u64(t45, live, t46);
	x6 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x6);
		let t49 = clt_r(t48, x1);
		t47 = t47 & t49;
		if !any(&t47) { break; }
		let mut t50 = Z8;
		let t51 = x0 + splat64(51536u64);
		let t52 = t51 + splat64((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64));
		let t53 = lda_u32(t52, t47);
		let t54 = x0 + splat64(51536u64);
		let t55 = t54 + splat64((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64));
		let t56 = lda_u32(t55, t47);
		let t57: R<8> = lo(t56);
		let t58 = shl64(cat_w(t57, Z8), 32u64 as u32);
		let t59: R<8> = lo(t53);
		x7 = cat_w(t59, Z8) | t58;
		let t60 = x0 + splat64(51536u64);
		let t61 = t60 + splat64((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64));
		let t62 = lda_u32(t61, t47);
		let t63 = x0 + splat64(51536u64);
		let t64 = t63 + splat64((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64));
		let t65 = lda_u32(t64, t47);
		let t66: R<8> = lo(t65);
		let t67 = shl64(cat_w(t66, Z8), 32u64 as u32);
		let t68: R<8> = lo(t62);
		x8 = cat_w(t68, Z8) | t67;
		let t69 = eq64(x7, splat64((-1i64) as u64));
		let t70 = t69 & t47;
		if any(&t70) {
			t50 = t50 | t47;
		}
		let t71: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t50[r])));
		if any(&t71) {
			x9 = i2949c9afe1bb9537(l, lid0, t47, x0, x7);
			let t72 = x0 + splat64(18768u64);
			let t73: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r])));
			let t74: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r])));
			let t75 = cat_w(t73, t74);
			let t76 = t72 + t75;
			let t77 = t76 + splat64(0u64.wrapping_mul(8u64));
			sta_u64(t77, t47, x7);
			let t78 = x0 + splat64(18768u64);
			let t79: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r])));
			let t80: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r])));
			let t81 = cat_w(t79, t80);
			let t82 = t78 + t81;
			let t83 = t82 + splat64(1u64.wrapping_mul(8u64));
			sta_u64(t83, t47, x8);
			let t84 = x0 + splat64(56u64);
			let t85 = lda_u64(t84, t47);
			let t86 = t85;
			let t87 = t85 + splat64(1u64);
			sta_u64(t84, t47, t87);
		}
		let t88 = t47 & live;
		let t89 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `phase_segments`.
pub(super) unsafe fn ie2a4beb991e8a0cf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x1i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x1b as *const u8, t1, 64);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u32_n(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on_n(live, t0);
	let t6 = ld_u32_n(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	let t7 = splat_n(12u32);
	x3 = i0902f18352205842(l, lid0, live, t2, t7, t4, t6);
	let t8 = Z2;
	let t9 = cgt_r(x2, t8);
	let t10 = live & t9;
	let mut t11: R<2> = t9;
	if any_n(&t10) {
		let t12 = ix_on_n(t10, t0);
		let t13 = ld_u64_n(x1b as *const u8, t12, 64);
		let t14 = splat_n(1u32);
		let t15 = x2 - t14;
		let t16 = splat_n(4u32);
		let t17 = t16 * t15;
		let t18 = x3 + t17;
		let t19: R<2> = lo_n(t18);
		let t20 = t13 + cat_w_n(t19, Z2);
		let t21 = addrs_w_n(t20, t10);
		let t22 = ldj_u32_n(|j| (t21[j] as *const u8) as *const u8);
		let t23 = ix_on_n(t10, t0);
		let t24 = ld_u64_n(x1b as *const u8, t23, 64);
		let t25 = t16 * x2;
		let t26 = x3 + t25;
		let t27: R<2> = lo_n(t26);
		let t28 = t24 + cat_w_n(t27, Z2);
		let t29 = addrs_w_n(t28, t10);
		let t30 = ldj_u32_n(|j| (t29[j] as *const u8) as *const u8);
		let t31 = i63da2edc37866ba4(l, lid0, t10, x0b, x0i, t22, t30);
		let t32 = splat_n(0i32 as u32);
		let t33 = ceq_r(t31, t32);
		t11 = bsl_r(t10, t33, t11);
	}
	let t34 = live & t11;
	if any_n(&t34) {
		let t35 = ix_on_n(t34, t0);
		let t36 = ld_u64_n(x1b as *const u8, t35, 64);
		let t37 = ix_on_n(t34, t0);
		let t38 = ld_u32_n(x1b.wrapping_add(24u64 as usize) as *const u8, t37, 64);
		let t39 = splat_n(4u32);
		let t40 = t39 * x2;
		let t41 = t38 + t40;
		let t42: R<2> = lo_n(t41);
		let t43 = t36 + cat_w_n(t42, Z2);
		let t44 = splat_n(0i32 as u32);
		sta_u32_n(t43, t34, t44);
		live = live & !t34;
	}
	if any_n(&live) {
		let t45 = splat_n(0i32 as u32);
		x4 = t45;
		x5 = x2;
		let mut t46 = live;
		loop {
			let t47 = iota_n(x0i);
			let t48 = ix_on_n(t46, t47);
			let t49 = ld_u32_n(x0b.wrapping_add(36u64 as usize) as *const u8, t48, 40);
			let t50 = clt_r(x5, t49);
			let t51 = t46 & t50;
			let mut t52: R<2> = t50;
			if any_n(&t51) {
				let t53 = ceq_r(x5, x2);
				let t54 = t51 & !t53;
				let mut t55: R<2> = t53;
				if any_n(&t54) {
					let t56 = ix_on_n(t54, t0);
					let t57 = ld_u64_n(x1b as *const u8, t56, 64);
					let t58 = splat_n(4u32);
					let t59 = t58 * x5;
					let t60 = x3 + t59;
					let t61: R<2> = lo_n(t60);
					let t62 = t57 + cat_w_n(t61, Z2);
					let t63 = addrs_w_n(t62, t54);
					let t64 = ldj_u32_n(|j| (t63[j] as *const u8) as *const u8);
					let t65 = ix_on_n(t54, t0);
					let t66 = ld_u64_n(x1b as *const u8, t65, 64);
					let t67 = t58 * x2;
					let t68 = x3 + t67;
					let t69: R<2> = lo_n(t68);
					let t70 = t66 + cat_w_n(t69, Z2);
					let t71 = addrs_w_n(t70, t54);
					let t72 = ldj_u32_n(|j| (t71[j] as *const u8) as *const u8);
					let t73 = i63da2edc37866ba4(l, lid0, t54, x0b, x0i, t64, t72);
					let t74 = ceq_r(t73, t45);
					t55 = bsl_r(t54, t74, t55);
				}
				t52 = bsl_r(t51, t55, t52);
			}
			t46 = t46 & t52;
			if !any_n(&t46) { break; }
			let t75 = ix_on_n(t46, t0);
			let t76 = ld_u64_n(x1b as *const u8, t75, 64);
			let t77 = splat_n(4u32);
			let t78 = t77 * x5;
			let t79 = x3 + t78;
			let t80: R<2> = lo_n(t79);
			let t81 = t76 + cat_w_n(t80, Z2);
			let t82 = addrs_w_n(t81, t46);
			let t83 = ldj_u32_n(|j| (t82[j] as *const u8) as *const u8);
			let t84 = i6f70ea0d2e21d859(l, lid0, t46, x0b, x0i, t83);
			let t85 = x4 + t84;
			x4 = bsl_r(t46, t85, x4);
			let t86 = t46 & live;
			let t87 = splat_n(1u32);
			let t88 = x5 + t87;
			let t89 = x5;
			x5 = t88;
		}
		let t90 = splat_n((-1i32) as u32);
		let t91: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t90[r]))));
		let t92 = splat_n(1i32 as u32);
		let t93: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t92[r]))));
		let t94 = t91 | t93;
		let t95 = live & t94;
		if any_n(&t95) {
			i1c1a5e04cf61b78a(l, lid0, t95, x1b, x1i, 1u32);
		}
		let t96 = splat_n((-1i32) as u32);
		let t97: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t96[r]))));
		let mut t98 = Z2;
		let t99 = live & t97;
		let t100 = live & !t97;
		{
			let t101 = splat_n((-1i32) as u32);
			t98 = bsl_r(t99, t101, t98);
		}
		{
			let t102: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t92[r]))));
			let mut t103 = Z2;
			let t104 = t100 & t102;
			let t105 = t100 & !t102;
			{
				t103 = bsl_r(t104, t92, t103);
			}
			{
				t103 = bsl_r(t105, x4, t103);
			}
			t98 = bsl_r(t100, t103, t98);
		}
		let t106 = ix_on_n(live, t0);
		let t107 = ld_u64_n(x1b as *const u8, t106, 64);
		let t108 = ix_on_n(live, t0);
		let t109 = ld_u32_n(x1b.wrapping_add(24u64 as usize) as *const u8, t108, 64);
		let t110 = splat_n(4u32);
		let t111 = t110 * x2;
		let t112 = t109 + t111;
		let t113: R<2> = lo_n(t112);
		let t114 = t107 + cat_w_n(t113, Z2);
		sta_u32_n(t114, live, t98);
	}
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn ie2bf8020e1cdb9cb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i87ea16f4e96fb778(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `docs_len`.
#[inline]
pub(super) unsafe fn ie2bfa20544aba04b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(328u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	res = lo_n(t2);
	return res;
}

/// `probe_open`.
pub(super) unsafe fn ie2f227238df9ad8a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x7 = Z4;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = addrs_w_n(x0, live);
	let t1 = ldj_u64_n(|j| (t0[j] as *const u8) as *const u8);
	let t2 = iaf29fa530fc3ee75(l, lid0, live, t1, x1);
	let t3 = x0 + splat64_n(8u64);
	let t4: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t5 = words4(t3);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = x0 + splat64_n(84u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(84u64 as u64 as usize));
	sta_u32_n(t7, live, x1);
	let t9 = iota_n(0u32);
	let t10 = ix_on_n(live, t9);
	let t11 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t10, 64);
	let t12 = x0 + splat64_n(88u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(88u64 as u64 as usize));
	sta_u32_n(t12, live, t11);
	let t14 = ix_on_n(live, t9);
	let t15 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t14, 64);
	let t16 = x0 + splat64_n(104u64);
	let t17: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
	sta_u32_n(t16, live, t15);
	let t18 = ix_on_n(live, t9);
	let t19 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = x0 + splat64_n(108u64);
	let t21: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
	sta_u32_n(t20, live, t19);
	let t22 = x0 + splat64_n(96u64);
	let t23: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
	let t24 = splat_n(2u32);
	sta_u32_n(t22, live, t24);
	let t25 = ix_on_n(live, t9);
	let t26 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 64);
	let t27 = ix_on_n(live, t9);
	let t28 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = live & t29;
	{
		live = live & !t30;
	}
	if any_n(&live) {
		let t31 = ix_on_n(live, t9);
		let t32 = ld_u64_n((t2.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t31, 64);
		let t33 = t32 + splat64_n(0u64);
		let t34 = addrs_w_n(t33, live);
		let t35 = ldj_u8_n(|j| (t34[j] as *const u8) as *const u8);
		let t36 = x0 + splat64_n(92u64);
		let t37: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
		let t38 = ldj_u32_n(|j| (t37[j] as *const u8) as *const u8);
		let t39 = ceq_r(t35, t38);
		let t40 = live & t39;
		if any_n(&t40) {
			let t41 = ix_on_n(t40, t9);
			x3 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t41, 64);
			let t42 = ix_on_n(t40, t9);
			x4 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t42, 64);
			let mut t43 = t40;
			loop {
				let t44 = clt_r(x3, x4);
				t43 = t43 & t44;
				if !any_n(&t43) { break; }
				let t45 = x3 + x4;
				x5 = R(core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32(-1))));
				let t46 = x0 + splat64_n(92u64);
				let t47: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
				let t48 = ldj_u32_n(|j| (t47[j] as *const u8) as *const u8);
				let t49 = i78532fe597dd0a72(l, lid0, t43, t2.as_ptr() as *const u8, 0u32, x5, t48);
				let t50 = x0 + splat64_n(72u64);
				let t51: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t52 = ldj_u64_n(|j| (t51[j] as *const u8) as *const u8);
				let t53 = lt64s_n(t49, t52);
				let t54 = t43 & t53;
				{
					let t55 = splat_n(1u32);
					let t56 = x5 + t55;
					x3 = bsl_r(t54, t56, x3);
				}
				let t57 = t43 & !t53;
				{
					x4 = bsl_r(t57, x5, x4);
				}
			}
			let t58 = x0 + splat64_n(96u64);
			let t59: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
			let t60 = Z2;
			sta_u32_n(t58, t40, t60);
			let t61 = x0 + splat64_n(104u64);
			let t62: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
			sta_u32_n(t61, t40, x3);
			live = live & !t40;
		}
		if any_n(&live) {
			let t63 = x0 + splat64_n(92u64);
			let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
			let t65 = ldj_u32_n(|j| (t64[j] as *const u8) as *const u8);
			x6 = ic61a55b50c7800de(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t65);
			let t66 = splat_n(4294967295u32);
			let t67 = ceq_r(x6, t66);
			let t68 = live & t67;
			{
				live = live & !t68;
			}
			if any_n(&live) {
				let t69 = ix_on_n(live, t9);
				let t70 = ld_u64_n((t2.as_ptr() as *const u8) as *const u8, t69, 64);
				let t71 = ix_on_n(live, t9);
				let t72 = ld_u64_n((t2.as_ptr() as *const u8) as *const u8, t71, 64);
				let t73 = x0 + splat64_n(72u64);
				let t74: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t75 = ldj_u64_n(|j| (t74[j] as *const u8) as *const u8);
				let t76 = splat64_n(2611923443488327891u64);
				let t77 = i5e51a38aae4e5a59(l, lid0, live, t72, 0u64, t76, t75);
				x7 = i879f1d31f6048760(l, lid0, live, t70, 0u64, x6, t77);
				let t78 = x0 + splat64_n(96u64);
				let t79: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
				let t80 = splat_n(1u32);
				sta_u32_n(t78, live, t80);
				let t81 = x0 + splat64_n(100u64);
				let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(100u64 as u64 as usize));
				sta_u32_n(t81, live, x6);
				let t83 = shr64_n(x7, 32u64 as u32);
				let t84: R<2> = lo_n(t83);
				let t85 = x0 + splat64_n(104u64);
				let t86: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				sta_u32_n(t85, live, t84);
				let t87 = x0 + splat64_n(104u64);
				let t88: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				let t89 = ldj_u32_n(|j| (t88[j] as *const u8) as *const u8);
				let t90: R<2> = lo_n(x7);
				let t91 = t89 + t90;
				let t92 = x0 + splat64_n(108u64);
				let t93: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
				sta_u32_n(t92, live, t91);
			}
		}
	}
}

/// `order_seal_items_n`.
pub(super) unsafe fn ie31de40afd9a0f2b(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_120 = Z8;
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ifc746e9a957ed636(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = Z8;
	let t8 = live & x6_120;
	let t9 = live & !x6_120;
	{
		let t10 = Z8;
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `state_layers`.
pub(super) unsafe fn ie35f9f25b562ff7b(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4 = Z8;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = splat(x1);
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x4, t0);
		let t2 = splat(if x3 < 65u32 { u32::MAX } else { 0 });
		let t3 = t1 & t2;
		if !any(&t3) { break; }
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
		let t5 = splat64(arg0 as usize as u64);
		let t6 = id5833010f269c4c7(l, lid0, splat(u32::MAX), t5, x4);
		for j in 0..32 { { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (x2b.wrapping_add((t4 as u64).wrapping_mul(64u64) as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(4160)) as *mut u8, 64); } }
		let t7 = iota(x2i);
		x4 = ld_u32(x2b.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(64u64) as usize).wrapping_add(40u64 as usize) as *const u8, t7, 4160);
	}
	res = x3;
	return res;
}

/// `live_row`.
pub(super) unsafe fn ie3e54c00dcbb2f0c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat_n(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = iota_n(x0i);
		let t4 = ix_on_n(t0, t3);
		let t5 = ld_u64_n(x0b as *const u8, t4, 40);
		let t6 = iaf29fa530fc3ee75(l, lid0, t0, t5, x3);
		x5 = i426f290bdf98c706(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = t0 & t7;
		let mut t9: R<2> = t7;
		if any_n(&t8) {
			let t10 = ix_on_n(t8, t3);
			let t11 = ld_u64_n(x0b as *const u8, t10, 40);
			let t12 = i7d9b564922eb8dc4(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = t0 & t9;
		{
			res = bsl_r(t13, x5, res);
			live = live & !t13;
		}
		let t14 = t0 & live;
		if any_n(&t14) {
			let t15 = iota_n(0u32);
			let t16 = ix_on_n(t14, t15);
			x3 = ld_u32_n((t6.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t16, 64);
		}
		let t17 = t0 & live;
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t18 = splat_n(4294967295u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn ie470f66fecb60874(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i1ea98e98ed24dfbd(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u64, x0);
	return res;
}

/// `sk_clear`.
pub(super) unsafe fn ie4ca7f581dc0d771(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	sta_u64(x0, live, t0);
	let t1 = x0 + splat64(8u64);
	sta_u64(t1, live, t0);
	let t2 = x0 + splat64(16u64);
	sta_u64(t2, live, t0);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t3 = x0 + splat64(80u64);
		let t4 = t3 + splat64(x1 as u64);
		let t5 = splat(0u8 as u32);
		sta_u8(t4, live, t5);
		let t6 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		let t7 = x0 + splat64(336u64);
		let t8 = t7 + splat64((x2 as u64).wrapping_mul(4u64));
		let t9 = splat(0i32 as u32);
		sta_u32(t8, live, t9);
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `rows_init`.
pub(super) unsafe fn ie4f4213e3f6c0188(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: R<2>, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any_n(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat_n(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any_n(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat_n(255u32);
		let t5 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t3] & t4;
		let t6 = splat_n(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z2;
		let t9 = t7 + t8;
		let t10: R<2> = lo_n(t9);
		let t11 = x0 + cat_w_n(t10, Z2);
		sta_u32_n(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat_n(65540u32);
		let t14 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t12], t13);
		let mut t15 = Z2;
		let t16 = live & t14;
		let t17 = live & !t14;
		{
			let t18 = splat_n((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat_n(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat_n(x6.wrapping_mul(776u32));
		let t21 = x2 + t20;
		let t22 = splat_n(4u32);
		let t23 = t21 + t22;
		let t24: R<2> = lo_n(t23);
		let t25 = x0 + cat_w_n(t24, Z2);
		sta_u32_n(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat_n(8u32);
	let t28 = x1 + t27;
	let t29: R<2> = lo_n(t28);
	let t30 = x0 + cat_w_n(t29, Z2);
	let t31 = splat_n(x5);
	sta_u32_n(t30, live, t31);
	let t32 = splat_n(20u32);
	let t33 = x1 + t32;
	let t34: R<2> = lo_n(t33);
	let t35 = x0 + cat_w_n(t34, Z2);
	sta_u32_n(t35, live, x4);
	let t36 = splat_n(24u32);
	let t37 = x1 + t36;
	i6501d1d3d2655951(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `r64`.
#[inline]
pub(super) unsafe fn ie4f5d4d282b5e53d(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(63u32);
	let t1 = x0 + t0;
	let t2 = splat(!63u32);
	res = t1 & t2;
	return res;
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn ie6286eaa0235c1af(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<16> {
	let mut x28: u64 = 0;
	let mut x32: u64 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x85: u64 = 0;
	let mut x89: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x140: u64 = 0;
	let mut x144: u64 = 0;
	let mut x182: u64 = 0;
	let mut x186: u64 = 0;
	let mut x234: u64 = 0;
	let mut x238: u64 = 0;
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [Z8; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [Z16; 217];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = Z8;
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	x5 = cat_w(lo(x4), Z8);
	let t2 = x0 + x3;
	x6 = lda_u32(t2, live);
	let t3 = x3 + splat64(4u64);
	let t4 = x0 + t3;
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), Z8);
	let t5 = x3 + splat64(24u64);
	let t6 = x0 + t5;
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: R<8> = lo(x7);
	let t8 = splat(63u32);
	let t9 = t7 & t8;
	let t10: R<8> = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = x29 + splat64(18446744073709551615u64);
	let t11 = ge64(x7, splat64(64u64));
	x31 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
	x32 = 18446744073709551615u64;
	let t12 = splat(0i32 as u32);
	let t13 = cne_r(x31, t12);
	let mut t14 = Z16;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t19 = cne_r(x33, t12);
	let t20 = t19 & live;
	if any(&t20) {
		x34 = x8;
		x10 = x34;
	} else {
		let t21 = x3 + splat64(48u64);
		let t22 = x0 + t21;
		x35 = lda_u32(t22, live);
		x36 = sx64(x35);
		x37 = x3 + splat64(48u64);
		x38 = x37 & splat64(18446744073709551608u64);
		x39 = x36 * splat64(8u64);
		x11 = x38 + x39;
		let t23 = splat(1u32);
		let t24 = ceq_r(x6, t23);
		x40 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r])));
		let t25 = cne_r(x40, t12);
		let t26 = t25 & live;
		if any(&t26) {
			x41 = x5 * x7;
			x42 = shr64(x41, 6u64 as u32);
			let t27 = lo(x41) & t8;
			x43 = cat_w(lo(t27), Z8);
			x44 = shl64(x42, 3u64 as u32);
			x45 = x11 + x44;
			let t28 = x0 + x45;
			x46 = lda_u64(t28, live);
			let t29 = x45 + splat64(8u64);
			let t30 = x0 + t29;
			x47 = lda_u64(t30, live);
			let t31: R<8> = lo(x43);
			let t32 = t31 & t8;
			let t33: R<8> = lo(t32);
			x48 = shrv64(x46, t33);
			x49 = shl64(x47, 1u64 as u32);
			x50 = splat64(63u64) - x43;
			let t34: R<8> = lo(x50);
			let t35 = t34 & t8;
			let t36: R<8> = lo(t35);
			x51 = shlv64(x49, t36);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8 + x53;
			x55 = x54;
			x12 = x55;
		} else {
			let t37 = splat(3u32);
			let t38 = ceq_r(x6, t37);
			x56 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r])));
			let t39 = cne_r(x56, t12);
			let t40 = t39 & live;
			if any(&t40) {
				let t41 = x3 + splat64(32u64);
				let t42 = x0 + t41;
				x57 = lda_u64(t42, live);
				let t43 = x3 + splat64(40u64);
				let t44 = x0 + t43;
				x14 = lda_u64(t44, live);
				x58 = sar64(x57, 16i64 as u32);
				let t45 = splat(65535u32);
				let t46 = lo(x57) & t45;
				x59 = cat_w(lo(t46), Z8);
				x60 = x5 * x58;
				x61 = x5 * x59;
				x62 = shr64(x61, 16u64 as u32);
				x15 = x60 + x62;
				let t47 = eq64(x7, splat64(0u64));
				x63 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r])));
				x16 = x5 * x7;
				let t48 = cne_r(x63, t12);
				let t49 = t48 & live;
				if any(&t49) {
					x64 = 0u64;
					x65 = x64;
					x17 = splat64(x65);
				} else {
					x66 = shr64(x16, 6u64 as u32);
					let t50 = lo(x16) & t8;
					x67 = cat_w(lo(t50), Z8);
					x68 = shl64(x66, 3u64 as u32);
					x69 = x11 + x68;
					let t51 = x0 + x69;
					x70 = lda_u64(t51, live);
					let t52 = x69 + splat64(8u64);
					let t53 = x0 + t52;
					x71 = lda_u64(t53, live);
					let t54: R<8> = lo(x67);
					let t55 = t54 & t8;
					let t56: R<8> = lo(t55);
					x72 = shrv64(x70, t56);
					x73 = shl64(x71, 1u64 as u32);
					x74 = splat64(63u64) - x67;
					let t57: R<8> = lo(x74);
					let t58 = t57 & t8;
					let t59: R<8> = lo(t58);
					x75 = shlv64(x73, t59);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = x78;
				}
				x79 = x8 + x15;
				x80 = x79 + x14;
				x81 = x80 + x17;
				x82 = x81;
				x13 = x82;
			} else {
				let t60 = splat(2u32);
				let t61 = ceq_r(x6, t60);
				x83 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r])));
				let t62 = cne_r(x83, t12);
				let t63 = t62 & live;
				if any(&t63) {
					let t64 = x3 + splat64(12u64);
					let t65 = x0 + t64;
					x84 = lda_u32(t65, live);
					x19 = cat_w(lo(x84), Z8);
					x85 = 1u64;
					let t66: R<8> = lo(x19);
					let t67 = t66 & t8;
					let t68: R<8> = lo(t67);
					x86 = shlv64(splat64(x85), t68);
					x87 = x86 + splat64(18446744073709551615u64);
					let t69 = ge64(x19, splat64(64u64));
					x88 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r])));
					x89 = 18446744073709551615u64;
					let t70 = cne_r(x88, t12);
					let mut t71 = Z16;
					let t72 = live & t70;
					let t73 = live & !t70;
					{
						let t74 = splat64(x89);
						t71 = bsl_w(t72, t74, t71);
					}
					{
						t71 = bsl_w(t73, x87, t71);
					}
					x20 = t71;
					let t75 = x3 + splat64(16u64);
					let t76 = x0 + t75;
					x90 = lda_u32(t76, live);
					x91 = cat_w(lo(x90), Z8);
					let t77 = x3 + splat64(56u64);
					let t78 = x0 + t77;
					x92 = lda_u32(t78, live);
					x93 = sx64(x92);
					x94 = x3 + splat64(56u64);
					x95 = x94 & splat64(18446744073709551608u64);
					x96 = x93 * splat64(8u64);
					x21 = x95 + x96;
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					't79: loop {
						if !(1i32 != 0) { break; }
						't80: {
							x25 = x23 - x22;
							let t81 = lt64(splat64(1u64), x25);
							x100 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t81[r])));
							let t82 = cne_r(x100, t12);
							let t83 = t82 & live;
							if any(&t83) {
								x101 = shr64(x25, 1u64 as u32);
								x102 = x22 + x101;
								x103 = x102 * x19;
								x104 = shr64(x103, 6u64 as u32);
								let t84 = lo(x103) & t8;
								x105 = cat_w(lo(t84), Z8);
								x106 = shl64(x104, 3u64 as u32);
								x107 = x21 + x106;
								let t85 = x0 + x107;
								x108 = lda_u64(t85, live);
								let t86 = x107 + splat64(8u64);
								let t87 = x0 + t86;
								x109 = lda_u64(t87, live);
								let t88: R<8> = lo(x105);
								let t89 = t88 & t8;
								let t90: R<8> = lo(t89);
								x110 = shrv64(x108, t90);
								x111 = shl64(x109, 1u64 as u32);
								x112 = splat64(63u64) - x105;
								let t91: R<8> = lo(x112);
								let t92 = t91 & t8;
								let t93: R<8> = lo(t92);
								x113 = shlv64(x111, t93);
								x114 = x110 | x113;
								x115 = x114 & x20;
								let t94 = ge64(x5, x115);
								x116 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t94[r])));
								let t95 = cne_r(x116, t12);
								let mut t96 = Z16;
								let t97 = live & t95;
								let t98 = live & !t95;
								{
									t96 = bsl_w(t97, x102, t96);
								}
								{
									t96 = bsl_w(t98, x22, t96);
								}
								x117 = t96;
								let t99 = cne_r(x116, t12);
								let mut t100 = Z16;
								let t101 = live & t99;
								let t102 = live & !t99;
								{
									t100 = bsl_w(t101, x23, t100);
								}
								{
									t100 = bsl_w(t102, x102, t100);
								}
								x118 = t100;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't80;
							} else {
								x121 = x22;
								x24 = x121;
								break 't79;
							}
						}
					}
					x122 = x24 * x7;
					x123 = shr64(x122, 6u64 as u32);
					let t103 = lo(x122) & t8;
					x124 = cat_w(lo(t103), Z8);
					x125 = shl64(x123, 3u64 as u32);
					x126 = x11 + x125;
					let t104 = x0 + x126;
					x127 = lda_u64(t104, live);
					let t105 = x126 + splat64(8u64);
					let t106 = x0 + t105;
					x128 = lda_u64(t106, live);
					let t107: R<8> = lo(x124);
					let t108 = t107 & t8;
					let t109: R<8> = lo(t108);
					x129 = shrv64(x127, t109);
					x130 = shl64(x128, 1u64 as u32);
					x131 = splat64(63u64) - x124;
					let t110: R<8> = lo(x131);
					let t111 = t110 & t8;
					let t112: R<8> = lo(t111);
					x132 = shlv64(x130, t112);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8 + x134;
					x136 = x135;
					x18 = x136;
				} else {
					let t113 = splat(5u32);
					let t114 = ceq_r(x6, t113);
					x137 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r])));
					let t115 = cne_r(x137, t12);
					let t116 = t115 & live;
					if any(&t116) {
						let t117 = x3 + splat64(12u64);
						let t118 = x0 + t117;
						x138 = lda_u32(t118, live);
						x139 = cat_w(lo(x138), Z8);
						x140 = 1u64;
						let t119: R<8> = lo(x139);
						let t120 = t119 & t8;
						let t121: R<8> = lo(t120);
						x141 = shlv64(splat64(x140), t121);
						x142 = x141 + splat64(18446744073709551615u64);
						let t122 = ge64(x139, splat64(64u64));
						x143 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t122[r])));
						x144 = 18446744073709551615u64;
						let t123 = cne_r(x143, t12);
						let mut t124 = Z16;
						let t125 = live & t123;
						let t126 = live & !t123;
						{
							let t127 = splat64(x144);
							t124 = bsl_w(t125, t127, t124);
						}
						{
							t124 = bsl_w(t126, x142, t124);
						}
						x145 = t124;
						x146 = x5 * x139;
						x147 = shr64(x146, 6u64 as u32);
						let t128 = lo(x146) & t8;
						x148 = cat_w(lo(t128), Z8);
						x149 = shl64(x147, 3u64 as u32);
						x150 = x11 + x149;
						let t129 = x0 + x150;
						x151 = lda_u64(t129, live);
						let t130 = x150 + splat64(8u64);
						let t131 = x0 + t130;
						x152 = lda_u64(t131, live);
						let t132: R<8> = lo(x148);
						let t133 = t132 & t8;
						let t134: R<8> = lo(t133);
						x153 = shrv64(x151, t134);
						x154 = shl64(x152, 1u64 as u32);
						x155 = splat64(63u64) - x148;
						let t135: R<8> = lo(x155);
						let t136 = t135 & t8;
						let t137: R<8> = lo(t136);
						x156 = shlv64(x154, t137);
						x157 = x153 | x156;
						x158 = x157 & x145;
						let t138 = x3 + splat64(56u64);
						let t139 = x0 + t138;
						x159 = lda_u32(t139, live);
						x160 = sx64(x159);
						x161 = x3 + splat64(56u64);
						x162 = x161 & splat64(18446744073709551608u64);
						x163 = x160 * splat64(8u64);
						x164 = x162 + x163;
						x165 = x158 * x7;
						x166 = shr64(x165, 6u64 as u32);
						let t140 = lo(x165) & t8;
						x167 = cat_w(lo(t140), Z8);
						x168 = shl64(x166, 3u64 as u32);
						x169 = x164 + x168;
						let t141 = x0 + x169;
						x170 = lda_u64(t141, live);
						let t142 = x169 + splat64(8u64);
						let t143 = x0 + t142;
						x171 = lda_u64(t143, live);
						let t144: R<8> = lo(x167);
						let t145 = t144 & t8;
						let t146: R<8> = lo(t145);
						x172 = shrv64(x170, t146);
						x173 = shl64(x171, 1u64 as u32);
						x174 = splat64(63u64) - x167;
						let t147: R<8> = lo(x174);
						let t148 = t147 & t8;
						let t149: R<8> = lo(t148);
						x175 = shlv64(x173, t149);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8 + x177;
						x179 = x178;
						x26 = x179;
					} else {
						let t150 = x3 + splat64(12u64);
						let t151 = x0 + t150;
						x180 = lda_u32(t151, live);
						x181 = cat_w(lo(x180), Z8);
						x182 = 1u64;
						let t152: R<8> = lo(x181);
						let t153 = t152 & t8;
						let t154: R<8> = lo(t153);
						x183 = shlv64(splat64(x182), t154);
						x184 = x183 + splat64(18446744073709551615u64);
						let t155 = ge64(x181, splat64(64u64));
						x185 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t155[r])));
						x186 = 18446744073709551615u64;
						let t156 = cne_r(x185, t12);
						let mut t157 = Z16;
						let t158 = live & t156;
						let t159 = live & !t156;
						{
							let t160 = splat64(x186);
							t157 = bsl_w(t158, t160, t157);
						}
						{
							t157 = bsl_w(t159, x184, t157);
						}
						x187 = t157;
						let t161 = x3 + splat64(16u64);
						let t162 = x0 + t161;
						x188 = lda_u32(t162, live);
						x189 = cat_w(lo(x188), Z8);
						let t163 = x3 + splat64(56u64);
						let t164 = x0 + t163;
						x190 = lda_u32(t164, live);
						x191 = sx64(x190);
						x192 = x3 + splat64(56u64);
						x193 = x192 & splat64(18446744073709551608u64);
						x194 = x191 * splat64(8u64);
						x195 = x193 + x194;
						x196 = x189 * x7;
						x197 = x196 + splat64(63u64);
						x198 = shr64(x197, 6u64 as u32);
						x199 = x198 + splat64(1u64);
						x200 = shl64(x199, 6u64 as u32);
						x201 = shr64(x5, 7u64 as u32);
						x202 = x201 * x7;
						x203 = shr64(x202, 6u64 as u32);
						let t165 = lo(x202) & t8;
						x204 = cat_w(lo(t165), Z8);
						x205 = shl64(x203, 3u64 as u32);
						x206 = x195 + x205;
						let t166 = x0 + x206;
						x207 = lda_u64(t166, live);
						let t167 = x206 + splat64(8u64);
						let t168 = x0 + t167;
						x208 = lda_u64(t168, live);
						let t169: R<8> = lo(x204);
						let t170 = t169 & t8;
						let t171: R<8> = lo(t170);
						x209 = shrv64(x207, t171);
						x210 = shl64(x208, 1u64 as u32);
						x211 = splat64(63u64) - x204;
						let t172: R<8> = lo(x211);
						let t173 = t172 & t8;
						let t174: R<8> = lo(t173);
						x212 = shlv64(x210, t174);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201 * x181;
						x216 = x200 + x215;
						x217 = shr64(x216, 6u64 as u32);
						let t175 = lo(x216) & t8;
						x218 = cat_w(lo(t175), Z8);
						x219 = shl64(x217, 3u64 as u32);
						x220 = x195 + x219;
						let t176 = x0 + x220;
						x221 = lda_u64(t176, live);
						let t177 = x220 + splat64(8u64);
						let t178 = x0 + t177;
						x222 = lda_u64(t178, live);
						let t179: R<8> = lo(x218);
						let t180 = t179 & t8;
						let t181: R<8> = lo(t180);
						x223 = shrv64(x221, t181);
						x224 = shl64(x222, 1u64 as u32);
						x225 = splat64(63u64) - x218;
						let t182: R<8> = lo(x225);
						let t183 = t182 & t8;
						let t184: R<8> = lo(t183);
						x226 = shlv64(x224, t184);
						x227 = x223 | x226;
						x228 = x227 & x187;
						let t185 = splat(127u32);
						let t186 = lo(x228) & t185;
						x229 = cat_w(lo(t186), Z8);
						x230 = shr64(x228, 7u64 as u32);
						let t187 = lo(x5) & t185;
						x231 = cat_w(lo(t187), Z8);
						x232 = x231 * x229;
						x233 = x230 + x232;
						x234 = 1u64;
						let t188: R<8> = lo(x229);
						let t189 = t188 & t8;
						let t190: R<8> = lo(t189);
						x235 = shlv64(splat64(x234), t190);
						x236 = x235 + splat64(18446744073709551615u64);
						let t191 = ge64(x229, splat64(64u64));
						x237 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t191[r])));
						x238 = 18446744073709551615u64;
						let t192 = cne_r(x237, t12);
						let mut t193 = Z16;
						let t194 = live & t192;
						let t195 = live & !t192;
						{
							let t196 = splat64(x238);
							t193 = bsl_w(t194, t196, t193);
						}
						{
							t193 = bsl_w(t195, x236, t193);
						}
						x239 = t193;
						x240 = shr64(x233, 6u64 as u32);
						let t197 = lo(x233) & t8;
						x241 = cat_w(lo(t197), Z8);
						x242 = shl64(x240, 3u64 as u32);
						x243 = x11 + x242;
						let t198 = x0 + x243;
						x244 = lda_u64(t198, live);
						let t199 = x243 + splat64(8u64);
						let t200 = x0 + t199;
						x245 = lda_u64(t200, live);
						let t201: R<8> = lo(x241);
						let t202 = t201 & t8;
						let t203: R<8> = lo(t202);
						x246 = shrv64(x244, t203);
						x247 = shl64(x245, 1u64 as u32);
						x248 = splat64(63u64) - x241;
						let t204: R<8> = lo(x248);
						let t205 = t204 & t8;
						let t206: R<8> = lo(t205);
						x249 = shlv64(x247, t206);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8 + x214;
						x253 = x252 + x251;
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ie6d83da4ca3fb487(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i91dea9df39a89793(l, lid0, live, x0, x1, x2);
	let t1 = iaf29fa530fc3ee75(l, lid0, live, x0, t0);
	res = ia88c55366042daa9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `span_at`.
pub(super) unsafe fn ie7218ad1dca5d62b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(!x2.wrapping_sub(1u32));
	let t1 = x1 & t0;
	let t2: R<2> = lo_n(x1);
	let t3 = x0 + cat_w_n(t2, Z2);
	let t4 = addrs_w_n(t3, live);
	let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t6 = sx64_n(t5);
	let t7 = t6 * splat64_n((x2 as i64) as u64);
	let t8: R<2> = lo_n(t1);
	let t9 = cat_w_n(t8, Z2) + t7;
	res = lo_n(t9);
	return res;
}

/// `sk_vlen`.
pub(super) unsafe fn ie7c9ed67ddbd27fe(l: &Launch, lid0: u32, k: R<8>, mut x0: R<16>) -> R<8> {
	let mut x1 = Z8;
	let mut live = k;
	let mut res = Z8;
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
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = x1 - t0;
		let t10 = t0 & live;
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn ie7e76ed5278f4afa(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z8; 2];
	let mut x2_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z8;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i34ab38ff44790e81(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = i6df16bbd08c1b199(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 32];
	let t6 = words16(x2_0);
	let t7 = words8(x2_8);
	let t8 = words8(x2_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

