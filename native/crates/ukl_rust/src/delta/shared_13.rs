//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_ixplace`.
pub(super) unsafe fn ic6a0bacabc55c21e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x2.wrapping_add(192usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let [mut x5, mut x6, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(a0);
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	x7 = i2b170609c6dafd00(l, lid0, live, x0, x2, x5);
	let t3 = ied74c4a31b290486(l, lid0, live, x0, x2, x5);
	let t4 = live & t3;
	{
		live = live & !t4;
	}
	if any(&live) {
		let t5 = splat(4u32);
		let t6 = t5 * x4;
		let t7 = x3 + t6;
		let t8 = ix_on(live, t7);
		x8 = ld_u32(a1 as *const u8, t8, 1);
		let mut t9x = [0u32; 8];
		let mut t9y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t0[r]); }
		for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_rem(t9y[j] as u32).unwrap_or(0) as u32; }
		let t10: R<2> = R([vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4))]);
		let t11 = splat(a2);
		let t12 = t11 + t10;
		let t13 = splat(40u32);
		let t14 = x7 + t13;
		let t15 = i1c43e472eaa43ec5(l, lid0, live, x0, t14, 4u32);
		let t16 = t5 * x6;
		let t17 = t15 + t16;
		let t18: R<2> = lo(t17);
		let t19 = x0 + cat_w(t18, Z2);
		sta_u32(t19, live, t12);
		let t20 = splat(8u32);
		let t21 = t20 * x8;
		let t22 = splat(a3);
		let t23 = t22 + t21;
		let t24 = ix_on(live, t23);
		let t25 = ld_u64(a1 as *const u8, t24, 1);
		let t26 = shr64(t25, 32u64 as u32);
		let t27: R<2> = lo(t26);
		let t28 = splat(!1u32);
		let t29 = t27 & t28;
		let t30 = splat(48u32);
		let t31 = x7 + t30;
		let t32 = i1c43e472eaa43ec5(l, lid0, live, x0, t31, 4u32);
		let t33 = t5 * x6;
		let t34 = t32 + t33;
		let t35: R<2> = lo(t34);
		let t36 = x0 + cat_w(t35, Z2);
		sta_u32(t36, live, t29);
	}
}

/// `ord_of`.
pub(super) unsafe fn ic7c3c4386fa88b48(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 8] {
	let mut x5 = [[0u8; 128]; 8];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res: [[u8; 128]; 8] = [[0u8; 128]; 8];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = ia3e80698c8502d14(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i4f33b62979af996e(l, lid0, live, t3, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words2(t8);
	stj_u32(live, t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words2(t8);
		stj_u32(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words2(t8);
	stj_u32(live, t14, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = i6b503ed5df999317(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t20 = words2(t8);
	stj_u8(live, t19, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t23, 128);
	let t25 = t22 - t24;
	let t26 = words2(t8);
	stj_u32(live, t25, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = t28 + t29;
	let t31 = splat(1u32);
	let t32 = t30 - t31;
	let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6))));
	let t34 = words2(t8);
	stj_u32(live, t33, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = x4 + splat64(352u64);
	let t36: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(352u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: R<2> = lo(t37);
	let t39 = splat(384u32);
	let t40 = t39 + t38;
	let t41 = words2(t8);
	stj_u32(live, t40, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = t43 + t44;
	let t46 = words2(t8);
	stj_u32(live, t45, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = t51 * t50;
	let t53 = splat(7u32);
	let t54 = t52 + t53;
	let t55 = splat(!7u32);
	let t56 = t54 & t55;
	let t57 = t48 + t56;
	let t58 = words2(t8);
	stj_u32(live, t57, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = t63 * t62;
	let t65 = t60 + t64;
	let t66 = words2(t8);
	stj_u32(live, t65, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = t68 + t69;
	let t71 = words2(t8);
	stj_u32(live, t70, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..8 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `consolidate_pscan_items_inner`.
pub(super) unsafe fn ic7e94be4c222ad19(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = i2df4afed10f533e9(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `src_cmp`.
pub(super) unsafe fn ic838f09841f96fa1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = id42bb18d0d495699(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = id42bb18d0d495699(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = t0 & t7;
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				let t13 = splat((-1i32) as u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = live & !t8;
		}
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = bsl_r(live, t17, res);
		live = live & !live;
	}
	res
}

/// `clif_t_ld`.
pub(super) unsafe fn ic854225e04112459(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1: R<2> = lo(x2);
	let t2 = cat_w(t0, Z2) + cat_w(t1, Z2);
	x4 = i392b7a25dfa273b1(l, lid0, live, x0, t2, x3);
	let t3: R<4>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = i344bf3fe82f86c8c(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `src_diff`.
pub(super) unsafe fn ic86a3149c5e76e52(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = splat64(a0 as usize as u64);
		res = i3a9a1e2bf6fa96be(l, lid0, live, t0, x1);
		return res;
	}
	let t1 = i5d421be9d06bc6e1(l, lid0, live, x0, x1, &mut x2, &mut x3);
	let mut t2 = Z2;
	let t3 = live & x3;
	let t4 = live & !x3;
	{
		let t5 = splat((-1i32) as u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(1i32 as u32);
		t2 = bsl_r(t4, t6, t2);
	}
	res = t2;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn ic8ea188255ca53f7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i664deaf38b72b8fe(l, lid0, live, x0);
	let t0 = Z2;
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = splat64((((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8) as usize as u64);
				let t10 = idaceecb81b4f4f0d(l, lid0, splat(u32::MAX), t9);
				t7[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = regs2(t7);
		} else {
			t4 = idaceecb81b4f4f0d(l, lid0, live, x0);
		}
		x5 = t4;
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = words2(x1);
			let t14 = words2(x2);
			let t15 = words4(x3);
			let mut t16 = [0u32; 8];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = splat(t13[j]);
				let t19 = splat(t14[j]);
				let t20 = splat64((((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = i37a6938286dd50dd(l, lid0, splat(u32::MAX), t18, t19, t20);
				t16[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t11 = regs2(t16);
		} else {
			t11 = i37a6938286dd50dd(l, lid0, live, x1, x2, x3);
		}
		let t22 = splat(1u32);
		let t23 = x4 - t22;
		x6 = t11 & t23;
		let mut t24 = live;
		loop {
			let t25 = splat(if true { u32::MAX } else { 0 });
			t24 = t24 & t25;
			if !any(&t24) { break; }
			let t26 = splat(4u32);
			let t27 = t26 * x6;
			let t28 = x5 + t27;
			let t29: R<2> = lo(t28);
			let t30 = x0 + cat_w(t29, Z2);
			x7 = lda_u32(t30, t24);
			let t31 = ceq_r(x7, t0);
			let t32 = t24 & t31;
			{
				let t33 = splat(4294967295u32);
				res = bsl_r(t32, t33, res);
				live = live & !t32;
			}
			let t34 = t24 & live;
			if any(&t34) {
				let t35: R<2>;
				let t36 = bits(&t34);
				if t36.count_ones() <= 2 {
					let t37 = words4(x0);
					let t38 = words2(x7);
					let t39 = words2(x1);
					let t40 = words2(x2);
					let t41 = words4(x3);
					let mut t42 = [0u32; 8];
					let mut t43 = t36;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = splat64((((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8) as usize as u64);
						let t45 = splat(t38[j]);
						let t46 = splat(t39[j]);
						let t47 = splat(t40[j]);
						let t48 = splat64((((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8) as usize as u64);
						let t49 = ic1f7197c677b08d5(l, lid0, splat(u32::MAX), t44, t45, t46, t47, t48);
						t42[j] = vgetq_lane_u32::<0>(t49[0]);
					}
					t35 = regs2(t42);
				} else {
					t35 = ic1f7197c677b08d5(l, lid0, t34, x0, x7, x1, x2, x3);
				}
				let t50 = t34 & t35;
				{
					res = bsl_r(t50, x7, res);
					live = live & !t50;
				}
			}
			let t51 = t24 & live;
			let t52 = x6 + t22;
			let t53 = x4 - t22;
			x6 = t52 & t53;
			t24 = t24 & live;
		}
	}
	res
}

/// `sk_label_put`.
pub(super) unsafe fn ic94eab34b068b6cd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = eq64(x2, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		return;
	}
	i99020293e0aa35fd(l, lid0, live, x0);
	x3 = i1faac4a8ce5bb07b(l, lid0, live, x0, x1);
	let t2 = x0 + splat64(18768u64);
	let t3: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t4: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t5 = cat_w(t3, t4);
	let t6 = t2 + t5;
	let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
	let t8 = lda_u64(t7, live);
	let t9 = eq64(t8, splat64((-1i64) as u64));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = x0 + splat64(56u64);
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = t12 + splat64(1u64);
		sta_u64(t11, live, t14);
	}
	let t15 = x0 + splat64(18768u64);
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t18 = cat_w(t16, t17);
	let t19 = t15 + t18;
	let t20 = t19 + splat64(0u64.wrapping_mul(8u64));
	sta_u64(t20, live, x1);
	let t21 = x0 + splat64(18768u64);
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t23: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t24 = cat_w(t22, t23);
	let t25 = t21 + t24;
	let t26 = t25 + splat64(1u64.wrapping_mul(8u64));
	sta_u64(t26, live, x2);
	let t27 = x0 + splat64(64u64);
	let t28 = lda_u64(t27, live);
	let t29 = x2 * x2;
	let t30 = t28 + t29;
	sta_u64(t27, live, t30);
}

/// `stats_of`.
pub(super) unsafe fn ic98630a5463dc2aa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 36]; 8] {
	let mut x2 = [[0u8; 36]; 8];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 8] = [[0u8; 36]; 8];
	if !any(&live) { return res; }
	let t0 = i7e9ddf756fd72bc6(l, lid0, live, x0);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u32(live, t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t2[j] as usize * 36));
	let t3 = ib5943c7806a6750c(l, lid0, live, x0);
	let t4 = words2(t1);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t4[j] as usize * 36));
	let t5 = i0cfbf23dbc87b2ca(l, lid0, live, x0);
	let t6 = words2(t1);
	stj_u32(live, t5, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = words2(t1);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t7[j] as usize * 36));
	let t8 = splat(6u32);
	let t9 = words2(t1);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat(2u32);
	let t11 = words2(t1);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 36));
	x3 = 0u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t12 = ix_on(live, t1);
		let t13 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t12, 36);
		let t14 = if7097fcf22841b78(l, lid0, live, x0, t13);
		let t15 = splat(1024u32);
		let t16 = t14 + t15;
		let t17 = splat(1u32);
		let t18 = t16 - t17;
		let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-10))));
		let t20 = words2(t1);
		stj_u32(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t20[j] as usize * 36));
		let t21 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `k0_pass_count_items_n`.
pub(super) unsafe fn ic9a69939844dcde7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x9 = Z2;
	let [mut x6, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i70be7940f727e75f(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i42e747b7a081e899(l, lid0, live, x7);
	res = i3f99d7c884144aec(l, lid0, live, x6, x9);
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn ic9d0a485eccd261a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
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
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47: R<2>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = words4(t44);
			let t50 = words2(x2);
			let t51 = words2(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = splat64((((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8) as usize as u64);
				let t55 = splat(t50[j]);
				let t56 = splat(t51[j]);
				let t57 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t54, t55, t56, 4u32);
				t52[j] = vgetq_lane_u32::<0>(t57[0]);
			}
			t47 = regs2(t52);
		} else {
			t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t58 = splat(4294967295u32);
		let t59 = ceq_r(x4, t58);
		let t60 = t42 & t59;
		{
			res = bsl_r(t60, t58, res);
			live = live & !t60;
		}
	}
	if any(&live) {
		let t61 = ix_on(live, t0);
		let t62 = ld_u64(x0b as *const u8, t61, 32);
		let t63: R<2>;
		let t64 = bits(&live);
		if t64.count_ones() <= 2 {
			let t65 = words4(t62);
			let t66 = words2(x3);
			let t67 = words2(x4);
			let mut t68 = [0u32; 8];
			let mut t69 = t64;
			while t69 != 0 {
				let j = t69.trailing_zeros() as usize;
				t69 &= t69 - 1;
				let t70 = splat64((((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8) as usize as u64);
				let t71 = splat(t66[j]);
				let t72 = splat(t67[j]);
				let t73 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t70, t71, t72);
				t68[j] = vgetq_lane_u32::<0>(t73[0]);
			}
			t63 = regs2(t68);
		} else {
			t63 = i3e28a35b8784092f(l, lid0, live, t62, x3, x4);
		}
		x6 = t63;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t74 = splat(4294967295u32);
		let t75 = ceq_r(x6, t74);
		let t76 = live & t75;
		{
			res = bsl_r(t76, t74, res);
			live = live & !t76;
		}
		if any(&live) {
			let t77 = splat(55296u32);
			let t78 = cge_r(x6, t77);
			let t79 = splat(56320u32);
			let t80 = clt_r(x6, t79);
			let t81 = t78 & t80;
			let t82 = splat(1u32);
			let t83 = x5 + t82;
			let t84 = ix_on(live, t0);
			let t85 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t84, 32);
			let t86 = clt_r(t83, t85);
			let t87 = t81 & t86;
			let t88 = ix_on(live, t0);
			let t89 = ld_u64(x0b as *const u8, t88, 32);
			let t90: R<2> = lo(x5);
			let t91 = t89 + cat_w(t90, Z2);
			let t92 = lda_u8(t91, live);
			let t93 = splat(92i32 as u32);
			let t94 = ceq_r(t92, t93);
			let t95 = t87 & t94;
			let t96 = ix_on(live, t0);
			let t97 = ld_u64(x0b as *const u8, t96, 32);
			let t98 = x5 + t82;
			let t99: R<2> = lo(t98);
			let t100 = t97 + cat_w(t99, Z2);
			let t101 = lda_u8(t100, live);
			let t102 = splat(117i32 as u32);
			let t103 = ceq_r(t101, t102);
			let t104 = t95 & t103;
			let t105 = live & t104;
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 32);
				let t108 = splat(2u32);
				let t109 = x5 + t108;
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 32);
				let t112: R<2>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = words4(t107);
					let t115 = words2(t109);
					let t116 = words2(t111);
					let mut t117 = [0u32; 8];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = splat64((((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8) as usize as u64);
						let t120 = splat(t115[j]);
						let t121 = splat(t116[j]);
						let t122 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t119, t120, t121, 4u32);
						t117[j] = vgetq_lane_u32::<0>(t122[0]);
					}
					t112 = regs2(t117);
				} else {
					t112 = ia06205cb649db67e(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t123 = ceq_r(x7, t74);
				let mut t124 = Z2;
				let t125 = t105 & t123;
				let t126 = t105 & !t123;
				{
					t124 = bsl_r(t125, t74, t124);
				}
				if any(&t126) {
					let t127 = ix_on(t126, t0);
					let t128 = ld_u64(x0b as *const u8, t127, 32);
					let t129 = x5 + t108;
					let t130: R<2>;
					let t131 = bits(&t126);
					if t131.count_ones() <= 2 {
						let t132 = words4(t128);
						let t133 = words2(t129);
						let t134 = words2(x7);
						let mut t135 = [0u32; 8];
						let mut t136 = t131;
						while t136 != 0 {
							let j = t136.trailing_zeros() as usize;
							t136 &= t136 - 1;
							let t137 = splat64((((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8) as usize as u64);
							let t138 = splat(t133[j]);
							let t139 = splat(t134[j]);
							let t140 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t137, t138, t139);
							t135[j] = vgetq_lane_u32::<0>(t140[0]);
						}
						t130 = regs2(t135);
					} else {
						t130 = i3e28a35b8784092f(l, lid0, t126, t128, t129, x7);
					}
					t124 = bsl_r(t126, t130, t124);
				}
				x8 = t124;
				let t141 = cge_r(x8, t79);
				let t142 = splat(57344u32);
				let t143 = clt_r(x8, t142);
				let t144 = t141 & t143;
				let t145 = t105 & t144;
				if any(&t145) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t145, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t146 = x6 - t77;
					let t147: R<2> = R(core::array::from_fn(|r| vshlq_u32(t146[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t148 = splat(65536u32);
					let t149 = t148 + t147;
					let t150 = x8 - t79;
					let t151 = t149 + t150;
					res = bsl_r(t145, t151, res);
					live = live & !t145;
				}
			}
			if any(&live) {
				let t152: R<2>;
				let t153 = bits(&live);
				if t153.count_ones() <= 2 {
					let t154 = words2(x6);
					let mut t155 = [0u32; 8];
					let mut t156 = t153;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = splat(t154[j]);
						let t158 = i39de85c81bc55f60(l, lid0, splat(u32::MAX), t157);
						t155[j] = vgetq_lane_u32::<0>(t158[0]);
					}
					t152 = regs2(t155);
				} else {
					t152 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t159 = Z2;
				let t160 = live & t152;
				let t161 = live & !t152;
				{
					t159 = bsl_r(t160, x6, t159);
				}
				{
					t159 = bsl_r(t161, t74, t159);
				}
				res = bsl_r(live, t159, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `layer_part`.
pub(super) unsafe fn ic9f4db246971c517(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 64);
	x2 = ied1a1717c6a5b3c8(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 64);
	x3 = i4a899bcd0288cc4e(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10: R<4>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x5);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64((((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8) as usize as u64);
				let t17 = splat(t13[j]);
				let t18 = Z2;
				let t19 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t16, t17, t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[8 + j] = vgetq_lane_u32::<0>(t19[2]);
			}
			t10 = regs4(t14);
		} else {
			let t20 = Z2;
			t10 = ifae7371b4c1011fc(l, lid0, t5, t9, x5, t20);
		}
		let t21 = lt64s(t10, x1);
		let t22 = t5 & t21;
		{
			let t23 = splat(1u32);
			let t24 = x5 + t23;
			x2 = bsl_r(t22, t24, x2);
		}
		let t25 = t5 & !t21;
		{
			x3 = bsl_r(t25, x5, x3);
		}
	}
	let t26 = clt_r(x2, x4);
	let t27 = live & t26;
	let mut t28: R<2> = t26;
	if any(&t27) {
		let t29 = ix_on(t27, t0);
		let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 64);
		let t31: R<4>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let t33 = words4(t30);
			let t34 = words2(x2);
			let mut t35 = [0u32; 16];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = splat64((((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8) as usize as u64);
				let t38 = splat(t34[j]);
				let t39 = Z2;
				let t40 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t37, t38, t39);
				t35[j] = vgetq_lane_u32::<0>(t40[0]);
				t35[8 + j] = vgetq_lane_u32::<0>(t40[2]);
			}
			t31 = regs4(t35);
		} else {
			let t41 = Z2;
			t31 = ifae7371b4c1011fc(l, lid0, t27, t30, x2, t41);
		}
		let t42 = eq64(t31, x1);
		t28 = bsl_r(t27, t42, t28);
	}
	let mut t43 = Z2;
	let t44 = live & t28;
	let t45 = live & !t28;
	{
		t43 = bsl_r(t44, x2, t43);
	}
	{
		let t46 = splat(4294967295u32);
		t43 = bsl_r(t45, t46, t43);
	}
	res = t43;
	return res;
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn ica40f2af5d38ade3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = t0 & t1;
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn ica7e7b75ab05df4b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = x1 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = t3 | t9;
	let t11 = t10 & live;
	if any(&t11) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x5 = 0u32;
	let mut t12 = live;
	loop {
		let t13 = splat(x5);
		let t14 = clt_r(t13, x3);
		t12 = t12 & t14;
		if !any(&t12) { break; }
		let t15: R<2>;
		let t16 = bits(&t12);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let t18 = words2(x1);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as usize as u64);
				let t22 = splat(t18[j]);
				let t23 = i3f58c4cdc71b408e(l, lid0, splat(u32::MAX), t21, t22, x5);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t15 = regs2(t19);
		} else {
			t15 = i3f58c4cdc71b408e(l, lid0, t12, x0, x1, x5);
		}
		let t24 = x4 + splat64((x5 as u64).wrapping_mul(4u64));
		let t25 = lda_u32(t24, t12);
		let t26 = cne_r(t15, t25);
		let t27 = t26 & t12;
		if any(&t27) {
			let t28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t12, t28, res);
			live = live & !t12;
		}
		let t29 = t12 & live;
		let t30 = x5;
		x5 = x5.wrapping_add(1u32);
		t12 = t12 & live;
	}
	if any(&live) {
		let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t31, res);
		return res;
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn icaf2e28603a1602e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(56u64);
	let t1 = lda_u64(t0, live);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = ifae7371b4c1011fc(l, lid0, live, t2, x1, x2);
	return res;
}

/// `clif_t_mask`.
pub(super) unsafe fn icaf6156530ff21ea(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(!0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 * t0;
		let t7: R<2> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn icb2bf7c09e68a2c0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = i3693d2357ac36d4b(l, lid0, live, x0, x2b, x2i, x4);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x2b.wrapping_add(184u64 as usize) as *const u8, t9, 200);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t11, 200);
		let mut t13x = [0u32; 8];
		let mut t13y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
		for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
		let t14: R<2> = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4))]);
		let t15: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t16: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t22 = cat_w(t20, t21);
		let t23 = t19 + t22;
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(4u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33 = lda_u32(t32, t7);
		let t34: R<4>;
		let t35 = bits(&t7);
		if t35.count_ones() <= 2 {
			let t36 = words4(x0);
			let t37 = words2(t10);
			let t38 = words2(t14);
			let t39 = words4(t23);
			let t40 = words2(t33);
			let mut t41 = [0u32; 16];
			let mut t42 = t35;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = splat64((((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8) as usize as u64);
				let t44 = splat(t37[j]);
				let t45 = splat(t38[j]);
				let t46 = splat64((t39[8 + j] as u64) << 32 | t39[j] as u64);
				let t47 = splat(t40[j]);
				let t48 = i926f3a69882c873f(l, lid0, splat(u32::MAX), t43, t44, t45, t46, t47);
				t41[j] = vgetq_lane_u32::<0>(t48[0]);
				t41[8 + j] = vgetq_lane_u32::<0>(t48[2]);
			}
			t34 = regs4(t41);
		} else {
			t34 = i926f3a69882c873f(l, lid0, t7, x0, t10, t14, t23, t33);
		}
		t5 = bsl_w(t7, t34, t5);
	}
	let t49 = iota(x1i);
	let t50 = ix_on(live, t49);
	let t51 = ld_u64(x1b as *const u8, t50, 40);
	let t52 = ix_on(live, t49);
	let t53 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t52, 40);
	let t54 = splat(8u32);
	let t55 = t54 * x3;
	let t56 = t53 + t55;
	let t57: R<2> = lo(t56);
	let t58 = t51 + cat_w(t57, Z2);
	sta_u64(t58, live, t5);
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn icb5db07f631dced2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = t0 & live;
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = i53c6808f93654530(l, lid0, live, x0, t2);
	}
}

/// `text_utf8`.
pub(super) unsafe fn iccbc0c3bac0a0114(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any(&t18) {
				let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<2> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<2> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `sk_vlen`.
pub(super) unsafe fn iccde66a80b979156(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words4(x0);
				let mut x0_j: u64 = (t3[8 + j] as u64) << 32 | t3[j] as u64;
				let t4 = words2(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words4(x0);
				t6[j] = x0_j as u32;
				t6[8 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs4(t6);
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				x1 = regs2(t7);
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

/// `cache_order`.
pub(super) unsafe fn iccdeed128d3f4074(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2b: *const u8, x2i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r])));
	let t6 = cat_w(t4, t5);
	let t7 = splat64(x2b.wrapping_add(64u64 as usize) as usize as u64) + t6;
	let t8 = cat_w(lo(t7), hi(t7));
	res = i2175cc5a4b105577(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `merge_places_inner`.
pub(super) unsafe fn icd4fe479cb4fd307(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t27 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t18);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t34 = t32 * t33;
		let t35 = iabc79fb61febd41e(l, lid0, live, t27, t29, t34);
		let t36 = ix_on(live, t18);
		let t37 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t36, 64);
		let t38 = ix_on(live, t18);
		let t39 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t38, 40);
		let t40 = ix_on(live, t18);
		let t41 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t40, 40);
		let t42 = splat(32u32);
		x14 = i7b686d80dd133358(l, lid0, live, t37, t42, t39, t41);
		let t43 = i64061235876550ca(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t44 = clt_r(x9, t43);
		let t45 = live & t44;
		if any(&t45) {
			i20f00ba61ebf72b0(l, lid0, t45, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t46 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t47 = ix_on(live, t18);
		let t48 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t47, 184);
		let t49 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t50 = t48 * t49;
		let t51 = clt_r(x9, t50);
		let t52 = live & t51;
		if any(&t52) {
			let t53 = i0281f153c182b400(l, lid0, t52, t14.as_ptr() as *const u8, 0u32, x12);
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = words4(x12);
				let t56 = words2(x14);
				let t57 = words2(x9);
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t60: *const u8 = ((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					let t61 = splat64((((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8) as usize as u64);
					let t62 = splat(t56[j]);
					let t63 = splat(t57[j]);
					ic6a0bacabc55c21e(l, lid0, splat(u32::MAX), t61, t59, t60, t62, t63);
				}
			} else {
				i74c9ca4d95b8b2f3(l, lid0, t52, x12, t35.as_ptr() as *const u8, 0u32, t53.as_ptr() as *const u8, 0u32, x14, x9);
			}
		}
		let t64 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t65 = ix_on(live, t18);
		let t66 = ld_u32((t64.as_ptr() as *const u8) as *const u8, t65, 184);
		let t67 = i0281f153c182b400(l, lid0, live, t14.as_ptr() as *const u8, 0u32, x12);
		let t68 = ix_on(live, t18);
		let t69 = ld_u32((t67.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t68, 200);
		let t70 = splat(1u32);
		let t71 = t69 + t70;
		let t72 = t66 * t71;
		let t73 = clt_r(x9, t72);
		let t74 = live & t73;
		if any(&t74) {
			let t75 = i0281f153c182b400(l, lid0, t74, t14.as_ptr() as *const u8, 0u32, x12);
			let t76 = bits(&t74);
			if t76.count_ones() <= 2 {
				let t77 = words4(x12);
				let t78 = words2(x14);
				let t79 = words2(x9);
				let mut t80 = t76;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t82: *const u8 = ((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					let t83 = splat64((((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8) as usize as u64);
					let t84 = splat(t78[j]);
					let t85 = splat(t79[j]);
					i5aeed5284be068e2(l, lid0, splat(u32::MAX), t83, t81, t82, t84, t85);
				}
			} else {
				ib14df1659986a7f1(l, lid0, t74, x12, t35.as_ptr() as *const u8, 0u32, t75.as_ptr() as *const u8, 0u32, x14, x9);
			}
		}
	}
}

/// `consolidate_places_items_n`.
pub(super) unsafe fn icd58846a38ad1174(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t21 = i09079509f58307b1(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs2(t18);
		} else {
			t16 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t22 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25: R<2>;
		let t26 = bits(&t14);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 8];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t30 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t29);
				t27[j] = t30;
			}
			t25 = regs2(t27);
		} else {
			t25 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t31 = t24 * t25;
		let t32: R<2>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words2(t16);
			let t35 = words2(t31);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs2(t36);
		} else {
			t32 = i82ac3939e193989a(l, lid0, t14, t16, t31);
		}
		let t41 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(t14, t4);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = i64bbb9076a6f9d24(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t45 = ix_on(t14, t4);
		let t46 = ld_u32((t44.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t45, 200);
		let t47 = splat(1u32);
		let t48 = t46 + t47;
		let t49 = t43 * t48;
		let t50: R<2>;
		let t51 = bits(&t14);
		if t51.count_ones() <= 2 {
			let t52 = words2(t32);
			let t53 = words2(t49);
			let mut t54 = [0u32; 8];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = splat(t52[j]);
				let t57 = splat(t53[j]);
				let t58 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t56, t57);
				t54[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t50 = regs2(t54);
		} else {
			t50 = i82ac3939e193989a(l, lid0, t14, t32, t49);
		}
		t12 = bsl_r(t14, t50, t12);
	}
	res = t12;
	return res;
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn icd685fd906a1fa87(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = shr64(x0, 1u64 as u32);
	let t1 = splat(1u32);
	let t2 = lo(x0) & t1;
	let t3 = splat64(0u64) - cat_w(t2, Z2);
	res = t0 ^ t3;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn icd93a33c675e0c2e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i4c5515736cf5a08c(l, lid0, live, x0, x1, x2);
	let t1 = i4f33b62979af996e(l, lid0, live, x0, t0);
	res = i71591a01e8273231(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `order_seal_inner`.
pub(super) unsafe fn icdf75a5e906662be(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9, mut x10_100, mut x10_112] = [Z2; 4];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = ic7c3c4386fa88b48(l, lid0, live, arg0, arg1, arg2);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		x10_100 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(100) as *const u8, t16, 128);
		let t17 = ix_on(live, t15);
		x10_112 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(112) as *const u8, t17, 128);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x11, live);
		let t21 = splat(384u32);
		let t22 = x10_112 - t21;
		let t23 = x11 + splat64(352u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t20[j].wrapping_add(352u64 as u64 as usize));
		let t25 = cat_w(lo(t22), Z2);
		sta_u64(t23, live, t25);
		if9361c2061f3f1df(l, lid0, live, x11, x10_100);
	}
}

/// `layer_get`.
pub(super) unsafe fn ice2d56291c481414(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = ifae7371b4c1011fc(l, lid0, live, t4, x1, x2);
	return res;
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn ice2ec0769c6f4f4a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = lo(t0) & t1;
	return res;
}

/// `k0_start`.
pub(super) unsafe fn ice68dbbcb0e0df53(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = x0 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64);
		let t5 = lda_u32(t4, t2);
		t1 = bsl_r(t2, t5, t1);
	}
	if any(&t3) {
		let t6: R<2>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words2(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat(t8[j]);
				let t12 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
			}
			t6 = regs2(t9);
		} else {
			t6 = ia4bb37e588b9217d(l, lid0, t3, x1);
		}
		let t13 = splat(8u32);
		let t14 = t13 * x3;
		let t15 = splat(x4);
		let t16 = t14 + t15;
		let t17 = splat(4u32);
		let t18 = t17 * t16;
		let t19 = t6 + t18;
		let t20: R<2> = lo(t19);
		let t21 = x0 + cat_w(t20, Z2);
		let t22 = lda_u32(t21, t3);
		t1 = bsl_r(t3, t22, t1);
	}
	res = t1;
	return res;
}

/// `layer_kills_n`.
pub(super) unsafe fn icead6929ba76b776(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 64);
	let t3 = i4a899bcd0288cc4e(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 64);
	let t6 = ied1a1717c6a5b3c8(l, lid0, live, t5);
	res = t3 - t6;
	return res;
}

/// `merge_rowsout_items_inner`.
pub(super) unsafe fn iceb97f6dcf22c46a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					let t11 = i2ef00de7d42a44c9(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_side`.
pub(super) unsafe fn icf2d0c9a2e609b67(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	x4 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x6 * t0;
	let t2 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8 = t6 + t7;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t9 = x6 * t0;
	let t10 = x9 - t9;
	x10 = if09668606600aa7b(l, lid0, live, t0, t10);
	let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t12 = splat(3u32);
	x11 = t11 & t12;
	let t13 = Z2;
	let t14 = ceq_r(x11, t13);
	let mut t15 = Z2;
	let t16 = live & t14;
	let t17 = live & !t14;
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = x11 - t18;
		let t20 = splat(2u32);
		let t21 = t20 * t19;
		let t22 = x7 + t21;
		let t23: R<2>;
		let t24 = bits(&t17);
		if t24.count_ones() <= 2 {
			let t25 = words2(t22);
			let t26 = words2(x8);
			let mut t27 = [0u32; 8];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = splat(t25[j]);
				let t30 = splat(t26[j]);
				let t31 = if09668606600aa7b(l, lid0, splat(u32::MAX), t29, t30);
				t27[j] = vgetq_lane_u32::<0>(t31[0]);
			}
			t23 = regs2(t27);
		} else {
			t23 = if09668606600aa7b(l, lid0, t17, t22, x8);
		}
		let t32: R<4>;
		let t33 = bits(&t17);
		if t33.count_ones() <= 2 {
			let t34 = words4(x0);
			let t35 = words4(x1);
			let t36 = words2(x4);
			let t37 = words2(t23);
			let mut t38 = [0u32; 16];
			let mut t39 = t33;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = splat64((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as usize as u64);
				let t41 = splat64((((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8) as usize as u64);
				let t42 = splat(t36[j]);
				let t43 = splat(t37[j]);
				let t44 = ic65a01c882b55ec6(l, lid0, splat(u32::MAX), t40, t41, t42, t43, 2u32);
				t38[j] = vgetq_lane_u32::<0>(t44[0]);
				t38[8 + j] = vgetq_lane_u32::<0>(t44[2]);
			}
			t32 = regs4(t38);
		} else {
			t32 = ic65a01c882b55ec6(l, lid0, t17, x0, x1, x4, t23, 2u32);
		}
		let t45: R<2> = lo(t32);
		t15 = bsl_r(t17, t45, t15);
	}
	x12 = t15;
	let t46 = splat(2u32);
	let t47 = t46 * x11;
	let t48 = x7 + t47;
	let t49 = if09668606600aa7b(l, lid0, live, t48, x8);
	let t50 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t49, 2u32);
	x13 = lo(t50);
	let t51 = t46 * x10;
	x14 = x7 + t51;
	x15 = x3 & t7;
	x16 = 9259542123273814144u64;
	let t52: R<2> = lo(x15);
	x17 = cat_w(t52, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t53 = live;
	loop {
		let t54 = clt_r(x19, x13);
		t53 = t53 & t54;
		if !any(&t53) { break; }
		let t55 = x14 + x19;
		let t56: R<2>;
		let t57 = bits(&t53);
		if t57.count_ones() <= 2 {
			let t58 = words2(t55);
			let t59 = words2(x8);
			let mut t60 = [0u32; 8];
			let mut t61 = t57;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62 = splat(t58[j]);
				let t63 = splat(t59[j]);
				let t64 = if09668606600aa7b(l, lid0, splat(u32::MAX), t62, t63);
				t60[j] = vgetq_lane_u32::<0>(t64[0]);
			}
			t56 = regs2(t60);
		} else {
			t56 = if09668606600aa7b(l, lid0, t53, t55, x8);
		}
		let t65: R<4>;
		let t66 = bits(&t53);
		if t66.count_ones() <= 2 {
			let t67 = words4(x0);
			let t68 = words4(x1);
			let t69 = words2(x4);
			let t70 = words2(t56);
			let mut t71 = [0u32; 16];
			let mut t72 = t66;
			while t72 != 0 {
				let j = t72.trailing_zeros() as usize;
				t72 &= t72 - 1;
				let t73 = splat64((((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8) as usize as u64);
				let t74 = splat64((((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8) as usize as u64);
				let t75 = splat(t69[j]);
				let t76 = splat(t70[j]);
				let t77 = ic65a01c882b55ec6(l, lid0, splat(u32::MAX), t73, t74, t75, t76, 8u32);
				t71[j] = vgetq_lane_u32::<0>(t77[0]);
				t71[8 + j] = vgetq_lane_u32::<0>(t77[2]);
			}
			t65 = regs4(t71);
		} else {
			t65 = ic65a01c882b55ec6(l, lid0, t53, x0, x1, x4, t56, 8u32);
		}
		x20 = t65;
		let t78 = x20 | splat64(x16);
		let t79 = x17 & splat64(!x16);
		x21 = t78 - t79;
		let t80: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t81 = t80 & x17;
		let t82 = x20 ^ x17;
		let t83 = !t82;
		let t84 = !x21;
		let t85 = t83 & t84;
		let t86 = t81 | t85;
		x22 = splat64(x16) & t86;
		x23 = x13 - x19;
		let t87 = splat(8u32);
		let t88 = cge_r(x23, t87);
		let mut t89 = Z4;
		let t90 = t53 & t88;
		let t91 = t53 & !t88;
		{
			t89 = bsl_w(t90, x22, t89);
		}
		{
			let t92 = t87 * x23;
			let t93: R<2> = lo(t92);
			let t94 = shlv64(splat64(1u64), t93);
			let t95 = t94 - splat64(1u64);
			let t96 = x22 & t95;
			t89 = bsl_w(t91, t96, t89);
		}
		let t97: R<2>;
		let t98 = bits(&t53);
		if t98.count_ones() <= 2 {
			let t99 = words4(t89);
			let mut t100 = [0u32; 8];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = splat64((t99[8 + j] as u64) << 32 | t99[j] as u64);
				let t103 = i4b09f1674e15d1ae(l, lid0, splat(u32::MAX), t102);
				t100[j] = vgetq_lane_u32::<0>(t103[0]);
			}
			t97 = regs2(t100);
		} else {
			t97 = i4b09f1674e15d1ae(l, lid0, t53, t89);
		}
		let t104 = x18 + t97;
		x18 = bsl_r(t53, t104, x18);
		let t105 = t53 & live;
		x19 = x19 + t87;
	}
	x12 = x18;
	let t106 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t107: R<2> = R(core::array::from_fn(|r| vshlq_u32(t106[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t108 = splat(15u32);
	x24 = t107 & t108;
	let t109 = splat(1u32);
	let t110 = x10 - t109;
	let t111 = t46 * t110;
	let t112 = x7 + t111;
	let t113 = if09668606600aa7b(l, lid0, live, t112, x8);
	let t114 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t113, 2u32);
	x25 = lo(t114);
	let t115 = x14 + x25;
	let t116 = x12 * x24;
	let t117 = t115 + t116;
	x26 = if09668606600aa7b(l, lid0, live, t117, x8);
	let t118 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t119 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t118 & t119;
	return res;
}

/// `text_next`.
pub(super) unsafe fn icf351f81c0f3d05d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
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
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = i056be3fb65013fa6(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn icf665916d72768d4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i391f10ed26b99b27(l, lid0, live, x0, x1, x2);
	let t1 = iac870a8bd94bceb2(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `text_len`.
pub(super) unsafe fn icf674ca988a35b2f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z2;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i322123045216bc8b(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `by_pos`.
pub(super) unsafe fn icf9a07ef09744fcb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 128);
	let t3 = t2 + x1;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
	let t6 = t5 + x2;
	res = i14b6ba6f5f7e44b6(l, lid0, live, x0b, x0i, t3, t6);
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn icfabf8a01a917656(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x10 = [[0u8; 24]; 8];
	let mut x21 = [[0u8; 48]; 8];
	let mut x24 = [[0u8; 48]; 8];
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z2; 15];
	let [mut x4, mut x8, mut x14] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = ib6564e4a9565916e(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t11 = splat(4u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
			t10 = t10 & live;
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = t10 & t12;
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = Z2;
		x6 = t14;
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(x4);
			let t18 = words2(x2);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as usize as u64);
				let t22 = splat(t18[j]);
				let t23 = i2df5d215e65dad85(l, lid0, splat(u32::MAX), t21, t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t15 = regs2(t19);
		} else {
			t15 = i2df5d215e65dad85(l, lid0, live, x4, x2);
		}
		x7 = t15;
		let mut t24 = live;
		loop {
			let t25 = cne_r(x7, t13);
			t24 = t24 & t25;
			if !any(&t24) { break; }
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = words4(x4);
				let t29 = words2(x7);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = splat64((((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8) as usize as u64);
					let t33 = splat(t29[j]);
					let t34 = i10c8d95edc756103(l, lid0, splat(u32::MAX), t32, t33);
					t30[j] = vgetq_lane_u32::<0>(t34[0]);
				}
				t26 = regs2(t30);
			} else {
				t26 = i10c8d95edc756103(l, lid0, t24, x4, x7);
			}
			let t35 = splat(26u32);
			let t36 = ceq_r(t26, t35);
			let t37 = t24 & t36;
			{
				let t38 = ceq_r(x6, t14);
				let mut t39 = Z2;
				let t40 = t37 & t38;
				let t41 = t37 & !t38;
				{
					t39 = bsl_r(t40, x7, t39);
				}
				{
					t39 = bsl_r(t41, x5, t39);
				}
				x5 = bsl_r(t37, t39, x5);
				let t42 = x6;
				x6 = x6 - t37;
			}
			let t43 = t24 & live;
			let t44: R<2>;
			let t45 = bits(&t43);
			if t45.count_ones() <= 2 {
				let t46 = words4(x4);
				let t47 = words2(x2);
				let t48 = words2(x7);
				let mut t49 = [0u32; 8];
				let mut t50 = t45;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = splat64((((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8) as usize as u64);
					let t52 = splat(t47[j]);
					let t53 = splat(t48[j]);
					let t54 = i75e8617cf8be7b7f(l, lid0, splat(u32::MAX), t51, t52, t53);
					t49[j] = vgetq_lane_u32::<0>(t54[0]);
				}
				t44 = regs2(t49);
			} else {
				t44 = i75e8617cf8be7b7f(l, lid0, t43, x4, x2, x7);
			}
			x7 = t44;
		}
		let t55 = splat(1u32);
		let t56 = cne_r(x6, t55);
		let t57 = live & t56;
		if any(&t57) {
			let mut t58 = t57;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t58, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t59 = splat(5u32);
				res = bsl_r(t58, t59, res);
				live = live & !t58;
				t58 = t58 & live;
				if any(&t58) {
					let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t58 = t58 & t60;
				}
				if !any(&t58) { break; }
			}
		}
		if any(&live) {
			let t61: R<2>;
			let t62 = bits(&live);
			if t62.count_ones() <= 2 {
				let t63 = words4(x4);
				let t64 = words2(x5);
				let mut t65 = [0u32; 8];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = splat64((((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8) as usize as u64);
					let t68 = splat(t64[j]);
					let t69 = i56b04a9eaa99a841(l, lid0, splat(u32::MAX), t67, t68, 29u32);
					t65[j] = vgetq_lane_u32::<0>(t69[0]);
				}
				t61 = regs2(t65);
			} else {
				t61 = i56b04a9eaa99a841(l, lid0, live, x4, x5, 29u32);
			}
			let t70 = cne_r(t61, t13);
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
						let t81 = splat64((((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8) as usize as u64);
						let t82 = splat(t78[j]);
						let t83 = i56b04a9eaa99a841(l, lid0, splat(u32::MAX), t81, t82, 28u32);
						t79[j] = vgetq_lane_u32::<0>(t83[0]);
					}
					t75 = regs2(t79);
				} else {
					t75 = i56b04a9eaa99a841(l, lid0, live, x4, x2, 28u32);
				}
				let t84 = cne_r(t75, t13);
				let t85 = live & t84;
				if any(&t85) {
					let mut t86 = t85;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t86, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t87 = splat(7u32);
						res = bsl_r(t86, t87, res);
						live = live & !t86;
						t86 = t86 & live;
						if any(&t86) {
							let t88 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t86 = t86 & t88;
						}
						if !any(&t86) { break; }
					}
				}
				if any(&live) {
					let mut t89 = live;
					loop {
						x9 = i49da1b3b4a57f8cd(l, lid0, t89, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t90 = cne_r(x9, t13);
						let t91 = t89 & t90;
						{
							res = bsl_r(t91, x9, res);
							live = live & !t91;
						}
						t89 = t89 & live;
						if any(&t89) {
							let t92 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t89 = t89 & t92;
						}
						if !any(&t89) { break; }
					}
					if any(&live) {
						loop {
							let t93 = words2(live);
							for j in 0..8 { if t93[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t94 = ix_on(live, t0);
							let t95 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t94, 200);
							let t96 = iota(0u32);
							let t97 = words2(t96);
							stj_u64(live, t95, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t97[j] as usize * 24));
							let t98 = cat_w(lo(x2), Z2);
							let t99 = words2(t96);
							stj_u64(live, t98, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t99[j] as usize * 24));
							let t100 = words2(t96);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t100[j] as usize * 24));
							let t101 = bits(&live);
							if t101.count_ones() <= 2 {
								let mut t102 = t101;
								while t102 != 0 {
									let j = t102.trailing_zeros() as usize;
									t102 &= t102 - 1;
									let t103: *const u8 = ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t104 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
									let t105 = splat64(t103 as usize as u64);
									i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t104, 0u32, t105);
								}
							} else {
								let t106 = iota(x1i);
								let t107: R<2> = R(core::array::from_fn(|r| vmulq_u32(t106[r], vdupq_n_u32(136))));
								let t108: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t106[r], vdupq_n_u32(136))));
								let t109 = cat_w(lo(t107), lo(t108));
								let t110 = splat64(x1b as usize as u64) + t109;
								let t111 = cat_w(lo(t110), hi(t110));
								let t112: R<2> = R(core::array::from_fn(|r| vmulq_u32(t96[r], vdupq_n_u32(24))));
								let t113: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t96[r], vdupq_n_u32(24))));
								let t114 = cat_w(lo(t112), lo(t113));
								let t115 = splat64((x10.as_mut_ptr() as *const u8) as usize as u64) + t114;
								let t116 = cat_w(lo(t115), hi(t115));
								i6876e7e4e970b30c(l, lid0, live, t111, 0u32, t116);
							}
							if !(0i32 != 0) { break; }
						}
						let t117: R<2>;
						let t118 = bits(&live);
						if t118.count_ones() <= 2 {
							let t119 = words4(x4);
							let t120 = words2(x5);
							let mut t121 = [0u32; 8];
							let mut t122 = t118;
							while t122 != 0 {
								let j = t122.trailing_zeros() as usize;
								t122 &= t122 - 1;
								let t123 = splat64((((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8) as usize as u64);
								let t124 = splat(t120[j]);
								let t125 = i56b04a9eaa99a841(l, lid0, splat(u32::MAX), t123, t124, 30u32);
								t121[j] = vgetq_lane_u32::<0>(t125[0]);
							}
							t117 = regs2(t121);
						} else {
							t117 = i56b04a9eaa99a841(l, lid0, live, x4, x5, 30u32);
						}
						x11 = t117;
						let t126 = cne_r(x11, t13);
						let t127 = live & t126;
						if any(&t127) {
							let mut t128 = t127;
							loop {
								let t129 = splat64(((-1i32) as i64) as u64);
								x12 = ie25df74a6f076b6d(l, lid0, t128, x0b, x0i, x1b, x1i, x2, t129, x11, &mut (*x3));
								let t130 = cne_r(x12, t13);
								let t131 = t128 & t130;
								{
									res = bsl_r(t131, x12, res);
									live = live & !t131;
								}
								t128 = t128 & live;
								if any(&t128) {
									let t132 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t128 = t128 & t132;
								}
								if !any(&t128) { break; }
							}
						}
						if any(&live) {
							let t133: R<2>;
							let t134 = bits(&live);
							if t134.count_ones() <= 2 {
								let t135 = words4(x4);
								let t136 = words2(x2);
								let mut t137 = [0u32; 8];
								let mut t138 = t134;
								while t138 != 0 {
									let j = t138.trailing_zeros() as usize;
									t138 &= t138 - 1;
									let t139 = splat64((((t135[8 + j] as u64) << 32 | t135[j] as u64) as usize as *const u8) as usize as u64);
									let t140 = splat(t136[j]);
									let t141 = i56b04a9eaa99a841(l, lid0, splat(u32::MAX), t139, t140, 27u32);
									t137[j] = vgetq_lane_u32::<0>(t141[0]);
								}
								t133 = regs2(t137);
							} else {
								t133 = i56b04a9eaa99a841(l, lid0, live, x4, x2, 27u32);
							}
							x13 = t133;
							let t142 = ceq_r(x13, t13);
							let t143 = live & t142;
							{
								res = bsl_r(t143, t13, res);
								live = live & !t143;
							}
							if any(&live) {
								let t144: R<2>;
								let t145 = bits(&live);
								if t145.count_ones() <= 2 {
									let t146 = words4(x4);
									let t147 = words2(x13);
									let mut t148 = [0u32; 8];
									let mut t149 = t145;
									while t149 != 0 {
										let j = t149.trailing_zeros() as usize;
										t149 &= t149 - 1;
										let t150 = splat64((((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8) as usize as u64);
										let t151 = splat(t147[j]);
										let t152 = ib6564e4a9565916e(l, lid0, splat(u32::MAX), t150, t151);
										t148[j] = vgetq_lane_u32::<0>(t152[0]);
									}
									t144 = regs2(t148);
								} else {
									t144 = ib6564e4a9565916e(l, lid0, live, x4, x13);
								}
								let t153 = splat(23u32);
								let t154 = cne_r(t144, t153);
								let t155 = live & t154;
								if any(&t155) {
									let mut t156 = t155;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t156, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t157 = splat(8u32);
										res = bsl_r(t156, t157, res);
										live = live & !t156;
										t156 = t156 & live;
										if any(&t156) {
											let t158 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t156 = t156 & t158;
										}
										if !any(&t156) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									let t159: R<2>;
									let t160 = bits(&live);
									if t160.count_ones() <= 2 {
										let t161 = words4(x4);
										let t162 = words2(x13);
										let mut t163 = [0u32; 8];
										let mut t164 = t160;
										while t164 != 0 {
											let j = t164.trailing_zeros() as usize;
											t164 &= t164 - 1;
											let t165 = splat64((((t161[8 + j] as u64) << 32 | t161[j] as u64) as usize as *const u8) as usize as u64);
											let t166 = splat(t162[j]);
											let t167 = i2df5d215e65dad85(l, lid0, splat(u32::MAX), t165, t166);
											t163[j] = vgetq_lane_u32::<0>(t167[0]);
										}
										t159 = regs2(t163);
									} else {
										t159 = i2df5d215e65dad85(l, lid0, live, x4, x13);
									}
									x15 = t159;
									let mut t168 = live;
									loop {
										let t169 = cne_r(x15, t13);
										t168 = t168 & t169;
										if !any(&t168) { break; }
										let mut t170 = Z2;
										let t171: R<2>;
										let t172 = bits(&t168);
										if t172.count_ones() <= 2 {
											let t173 = words4(x4);
											let t174 = words2(x15);
											let mut t175 = [0u32; 8];
											let mut t176 = t172;
											while t176 != 0 {
												let j = t176.trailing_zeros() as usize;
												t176 &= t176 - 1;
												let t177 = splat64((((t173[8 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8) as usize as u64);
												let t178 = splat(t174[j]);
												let t179 = id3b4731f758f7b3f(l, lid0, splat(u32::MAX), t177, t178);
												t175[j] = vgetq_lane_u32::<0>(t179[0]);
											}
											t171 = regs2(t175);
										} else {
											t171 = id3b4731f758f7b3f(l, lid0, t168, x4, x15);
										}
										let t180 = !t171;
										let t181 = t168 & t180;
										if any(&t181) {
											t170 = t170 | t181;
										}
										let t182: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t168[r], live[r]), t170[r])));
										if any(&t182) {
											let t183: R<2>;
											let t184 = bits(&t182);
											if t184.count_ones() <= 2 {
												let t185 = words4(x4);
												let t186 = words2(x15);
												let mut t187 = [0u32; 8];
												let mut t188 = t184;
												while t188 != 0 {
													let j = t188.trailing_zeros() as usize;
													t188 &= t188 - 1;
													let t189 = splat64((((t185[8 + j] as u64) << 32 | t185[j] as u64) as usize as *const u8) as usize as u64);
													let t190 = splat(t186[j]);
													let t191 = ib6564e4a9565916e(l, lid0, splat(u32::MAX), t189, t190);
													t187[j] = vgetq_lane_u32::<0>(t191[0]);
												}
												t183 = regs2(t187);
											} else {
												t183 = ib6564e4a9565916e(l, lid0, t182, x4, x15);
											}
											x16 = t183;
											let t192 = splat(25u32);
											let t193 = ceq_r(x16, t192);
											let t194 = t182 & t193;
											if any(&t194) {
												let mut t195 = t194;
												loop {
													let t196 = ix_on(t195, t0);
													let t197 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t196, 200);
													x17 = ibfddc4ff35475197(l, lid0, t195, x0b, x0i, x1b, x1i, x2, x14, t197, x15, &mut (*x3));
													let t198 = cne_r(x17, t13);
													let t199 = t195 & t198;
													{
														res = bsl_r(t199, x17, res);
														live = live & !t199;
													}
													t195 = t195 & live;
													if any(&t195) {
														let t200 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t195 = t195 & t200;
													}
													if !any(&t195) { break; }
												}
											}
											let t201 = t182 & !t193;
											if any(&t201) {
												let t202 = splat(26u32);
												let t203 = ceq_r(x16, t202);
												let t204 = t201 & t203;
												if any(&t204) {
													let t205: R<2>;
													let t206 = bits(&t204);
													if t206.count_ones() <= 2 {
														let t207 = words4(x4);
														let t208 = words2(x15);
														let mut t209 = [0u32; 8];
														let mut t210 = t206;
														while t210 != 0 {
															let j = t210.trailing_zeros() as usize;
															t210 &= t210 - 1;
															let t211 = splat64((((t207[8 + j] as u64) << 32 | t207[j] as u64) as usize as *const u8) as usize as u64);
															let t212 = splat(t208[j]);
															let t213 = i56b04a9eaa99a841(l, lid0, splat(u32::MAX), t211, t212, 33u32);
															t209[j] = vgetq_lane_u32::<0>(t213[0]);
														}
														t205 = regs2(t209);
													} else {
														t205 = i56b04a9eaa99a841(l, lid0, t204, x4, x15, 33u32);
													}
													x18 = t205;
													let t214 = ceq_r(x18, t13);
													let t215 = t204 & t214;
													if any(&t215) {
														let mut t216 = t215;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t216, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t217 = splat(9u32);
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
													let t219: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t204[r], live[r]), t170[r])));
													if any(&t219) {
														let t220: R<2>;
														let t221 = bits(&t219);
														if t221.count_ones() <= 2 {
															let t222 = words4(x4);
															let t223 = words2(x18);
															let mut t224 = [0u32; 8];
															let mut t225 = t221;
															while t225 != 0 {
																let j = t225.trailing_zeros() as usize;
																t225 &= t225 - 1;
																let t226 = splat64((((t222[8 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8) as usize as u64);
																let t227 = splat(t223[j]);
																let t228 = ib6564e4a9565916e(l, lid0, splat(u32::MAX), t226, t227);
																t224[j] = vgetq_lane_u32::<0>(t228[0]);
															}
															t220 = regs2(t224);
														} else {
															t220 = ib6564e4a9565916e(l, lid0, t219, x4, x18);
														}
														let t229 = cne_r(t220, t192);
														let t230 = t219 & t229;
														if any(&t230) {
															let mut t231 = t230;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t231, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t232 = splat(10u32);
																res = bsl_r(t231, t232, res);
																live = live & !t231;
																t231 = t231 & live;
																if any(&t231) {
																	let t233 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t231 = t231 & t233;
																}
																if !any(&t231) { break; }
															}
														}
														let t234: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t219[r], live[r]), t170[r])));
														if any(&t234) {
															let mut t235 = t234;
															loop {
																let t236 = ix_on(t235, t0);
																let t237 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t236, 200);
																x19 = ibfddc4ff35475197(l, lid0, t235, x0b, x0i, x1b, x1i, x2, x14, t237, x18, &mut (*x3));
																let t238 = cne_r(x19, t13);
																let t239 = t235 & t238;
																{
																	res = bsl_r(t239, x19, res);
																	live = live & !t239;
																}
																t235 = t235 & live;
																if any(&t235) {
																	let t240 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t235 = t235 & t240;
																}
																if !any(&t235) { break; }
															}
														}
													}
												}
												let t241 = t201 & !t203;
												if any(&t241) {
													let t242 = splat(27u32);
													let t243 = ceq_r(x16, t242);
													let t244 = t241 & t243;
													if any(&t244) {
														let t245: R<2>;
														let t246 = bits(&t244);
														if t246.count_ones() <= 2 {
															let t247 = words4(x4);
															let t248 = words2(x15);
															let mut t249 = [0u32; 8];
															let mut t250 = t246;
															while t250 != 0 {
																let j = t250.trailing_zeros() as usize;
																t250 &= t250 - 1;
																let t251 = splat64((((t247[8 + j] as u64) << 32 | t247[j] as u64) as usize as *const u8) as usize as u64);
																let t252 = splat(t248[j]);
																let t253 = i56b04a9eaa99a841(l, lid0, splat(u32::MAX), t251, t252, 35u32);
																t249[j] = vgetq_lane_u32::<0>(t253[0]);
															}
															t245 = regs2(t249);
														} else {
															t245 = i56b04a9eaa99a841(l, lid0, t244, x4, x15, 35u32);
														}
														x20 = t245;
														let t254 = ceq_r(x20, t13);
														let t255 = t244 & t254;
														if any(&t255) {
															let mut t256 = t255;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t256, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t257 = splat(11u32);
																res = bsl_r(t256, t257, res);
																live = live & !t256;
																t256 = t256 & live;
																if any(&t256) {
																	let t258 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t256 = t256 & t258;
																}
																if !any(&t256) { break; }
															}
														}
														let t259: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t244[r], live[r]), t170[r])));
														if any(&t259) {
															loop {
																let t260 = words2(t259);
																for j in 0..8 { if t260[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t261 = ix_on(t259, t0);
																let t262 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t261, 200);
																let t263 = iota(0u32);
																let t264 = words2(t263);
																stj_u64(t259, t262, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t264[j] as usize * 48));
																let t265 = cat_w(lo(x2), Z2);
																let t266 = words2(t263);
																stj_u64(t259, t265, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t266[j] as usize * 48));
																let t267 = words2(t263);
																stj_u64(t259, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t267[j] as usize * 48));
																let t268 = splat64(((-1i32) as i64) as u64);
																let t269 = words2(t263);
																stj_u64(t259, t268, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t269[j] as usize * 48));
																let t270 = ix_on(t259, t0);
																let t271 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t270, 200);
																let t272 = words2(t263);
																stj_u64(t259, t271, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t272[j] as usize * 48));
																let t273: R<4>;
																let t274 = bits(&t259);
																if t274.count_ones() <= 2 {
																	let t275 = words2(x20);
																	let mut t276 = [0u32; 16];
																	let mut t277 = t274;
																	while t277 != 0 {
																		let j = t277.trailing_zeros() as usize;
																		t277 &= t277 - 1;
																		let t278 = splat64((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as usize as u64);
																		let t279 = splat(t275[j]);
																		let t280 = i2a9cac71882e0356(l, lid0, splat(u32::MAX), t278, t279);
																		t276[j] = vgetq_lane_u32::<0>(t280[0]);
																		t276[8 + j] = vgetq_lane_u32::<0>(t280[2]);
																	}
																	t273 = regs4(t276);
																} else {
																	let t281: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
																	let t282: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
																	let t283 = cat_w(lo(t281), lo(t282));
																	let t284 = splat64(x0b as usize as u64) + t283;
																	let t285 = cat_w(lo(t284), hi(t284));
																	t273 = i2a9cac71882e0356(l, lid0, t259, t285, x20);
																}
																let t286 = words2(t263);
																stj_u64(t259, t273, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t286[j] as usize * 48));
																let t287 = bits(&t259);
																if t287.count_ones() <= 2 {
																	let mut t288 = t287;
																	while t288 != 0 {
																		let j = t288.trailing_zeros() as usize;
																		t288 &= t288 - 1;
																		let t289: *const u8 = ((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
																		let t290 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
																		let t291 = splat64(t289 as usize as u64);
																		i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t290, 1u32, t291);
																	}
																} else {
																	let t292 = iota(x1i);
																	let t293: R<2> = R(core::array::from_fn(|r| vmulq_u32(t292[r], vdupq_n_u32(136))));
																	let t294: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t292[r], vdupq_n_u32(136))));
																	let t295 = cat_w(lo(t293), lo(t294));
																	let t296 = splat64(x1b as usize as u64) + t295;
																	let t297 = cat_w(lo(t296), hi(t296));
																	let t298: R<2> = R(core::array::from_fn(|r| vmulq_u32(t263[r], vdupq_n_u32(48))));
																	let t299: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t263[r], vdupq_n_u32(48))));
																	let t300 = cat_w(lo(t298), lo(t299));
																	let t301 = splat64((x21.as_mut_ptr() as *const u8) as usize as u64) + t300;
																	let t302 = cat_w(lo(t301), hi(t301));
																	i6876e7e4e970b30c(l, lid0, t259, t297, 1u32, t302);
																}
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t303 = t259;
															loop {
																let t304 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t303 = t303 & t304;
																if !any(&t303) { break; }
																let t305: u32;
																if ((x22) == (0u32)) {
																	t305 = 34u32;
																} else {
																	t305 = 36u32;
																}
																let t306: R<2>;
																let t307 = bits(&t303);
																if t307.count_ones() <= 2 {
																	let t308 = words4(x4);
																	let t309 = words2(x15);
																	let mut t310 = [0u32; 8];
																	let mut t311 = t307;
																	while t311 != 0 {
																		let j = t311.trailing_zeros() as usize;
																		t311 &= t311 - 1;
																		let t312 = splat64((((t308[8 + j] as u64) << 32 | t308[j] as u64) as usize as *const u8) as usize as u64);
																		let t313 = splat(t309[j]);
																		let t314 = i56b04a9eaa99a841(l, lid0, splat(u32::MAX), t312, t313, t305);
																		t310[j] = vgetq_lane_u32::<0>(t314[0]);
																	}
																	t306 = regs2(t310);
																} else {
																	t306 = i56b04a9eaa99a841(l, lid0, t303, x4, x15, t305);
																}
																x23 = t306;
																let t315 = ceq_r(x23, t13);
																let t316 = t303 & t315;
																if any(&t316) {
																	let mut t317 = t316;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t317, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t318 = splat(12u32);
																		res = bsl_r(t317, t318, res);
																		live = live & !t317;
																		t317 = t317 & live;
																		if any(&t317) {
																			let t319 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t317 = t317 & t319;
																		}
																		if !any(&t317) { break; }
																	}
																}
																let t320 = t303 & live;
																if any(&t320) {
																	loop {
																		let t321 = words2(t320);
																		for j in 0..8 { if t321[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t322 = ix_on(t320, t0);
																		let t323 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t322, 200);
																		let t324 = iota(0u32);
																		let t325 = words2(t324);
																		stj_u64(t320, t323, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t325[j] as usize * 48));
																		let t326 = cat_w(lo(x2), Z2);
																		let t327 = words2(t324);
																		stj_u64(t320, t326, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t327[j] as usize * 48));
																		let t328 = words2(t324);
																		stj_u64(t320, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t328[j] as usize * 48));
																		let t329 = splat64(((-1i32) as i64) as u64);
																		let t330 = words2(t324);
																		stj_u64(t320, t329, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t330[j] as usize * 48));
																		let t331 = splat64((x22 as i64) as u64);
																		let t332 = words2(t324);
																		stj_u64(t320, t331, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t332[j] as usize * 48));
																		let t333 = cat_w(lo(x23), Z2);
																		let t334 = words2(t324);
																		stj_u64(t320, t333, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t334[j] as usize * 48));
																		let t335 = bits(&t320);
																		if t335.count_ones() <= 2 {
																			let mut t336 = t335;
																			while t336 != 0 {
																				let j = t336.trailing_zeros() as usize;
																				t336 &= t336 - 1;
																				let t337: *const u8 = ((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
																				let t338 = splat64((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)) as usize as u64);
																				let t339 = splat64(t337 as usize as u64);
																				i6876e7e4e970b30c(l, lid0, splat(u32::MAX), t338, 2u32, t339);
																			}
																		} else {
																			let t340 = iota(x1i);
																			let t341: R<2> = R(core::array::from_fn(|r| vmulq_u32(t340[r], vdupq_n_u32(136))));
																			let t342: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t340[r], vdupq_n_u32(136))));
																			let t343 = cat_w(lo(t341), lo(t342));
																			let t344 = splat64(x1b as usize as u64) + t343;
																			let t345 = cat_w(lo(t344), hi(t344));
																			let t346: R<2> = R(core::array::from_fn(|r| vmulq_u32(t324[r], vdupq_n_u32(48))));
																			let t347: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t324[r], vdupq_n_u32(48))));
																			let t348 = cat_w(lo(t346), lo(t347));
																			let t349 = splat64((x24.as_mut_ptr() as *const u8) as usize as u64) + t348;
																			let t350 = cat_w(lo(t349), hi(t349));
																			i6876e7e4e970b30c(l, lid0, t320, t345, 2u32, t350);
																		}
																		if !(0i32 != 0) { break; }
																	}
																	let mut t351 = t320;
																	loop {
																		x25 = if80d0b6d3efa052f(l, lid0, t351, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		let t352 = cne_r(x25, t13);
																		let t353 = t351 & t352;
																		{
																			res = bsl_r(t353, x25, res);
																			live = live & !t353;
																		}
																		t351 = t351 & live;
																		if any(&t351) {
																			let t354 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t351 = t351 & t354;
																		}
																		if !any(&t351) { break; }
																	}
																}
																let t355 = t303 & live;
																let t356 = x22;
																x22 = x22.wrapping_add(1u32);
																t303 = t303 & live;
															}
														}
													}
													let t357 = t241 & !t243;
													if any(&t357) {
														let mut t358 = t357;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t358, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t359 = splat(13u32);
															res = bsl_r(t358, t359, res);
															live = live & !t358;
															t358 = t358 & live;
															if any(&t358) {
																let t360 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t358 = t358 & t360;
															}
															if !any(&t358) { break; }
														}
													}
												}
											}
											let t361: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t182[r], live[r]), t170[r])));
											if any(&t361) {
												let t362 = x14 + splat64(1i64 as u64);
												let t363 = x14;
												x14 = bsl_w(t361, t362, x14);
											}
										}
										let t364 = t168 & live;
										let t365: R<2>;
										let t366 = bits(&t364);
										if t366.count_ones() <= 2 {
											let t367 = words4(x4);
											let t368 = words2(x13);
											let t369 = words2(x15);
											let mut t370 = [0u32; 8];
											let mut t371 = t366;
											while t371 != 0 {
												let j = t371.trailing_zeros() as usize;
												t371 &= t371 - 1;
												let t372 = splat64((((t367[8 + j] as u64) << 32 | t367[j] as u64) as usize as *const u8) as usize as u64);
												let t373 = splat(t368[j]);
												let t374 = splat(t369[j]);
												let t375 = i75e8617cf8be7b7f(l, lid0, splat(u32::MAX), t372, t373, t374);
												t370[j] = vgetq_lane_u32::<0>(t375[0]);
											}
											t365 = regs2(t370);
										} else {
											t365 = i75e8617cf8be7b7f(l, lid0, t364, x4, x13, x15);
										}
										x15 = bsl_r(t364, t365, x15);
										t168 = t168 & live;
									}
									if any(&live) {
										res = bsl_r(live, t13, res);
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
	res
}

