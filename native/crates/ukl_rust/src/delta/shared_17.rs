//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_count_inner`.
#[inline(never)]
pub(super) unsafe fn iebdc576fc74cd5c4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x14 = [[0u8; 136]; 32];
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x20: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x15, mut x19] = [[Z; 8]; 8];
	let [mut x16, mut x17, mut x18] = [[Z; 16]; 3];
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
			x12 = t7;
			let t41 = (x10.as_mut_ptr() as *const u8);
			x13 = if7ed696b1c1b98ae(l, lid0, live, arg0, arg1_w, arg2_w, x9, t41, 0u32, &mut x11);
			let t42 = words8(live);
			for j in 0..32 { if t42[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t43 = words8(live);
			for j in 0..32 { if t43[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t44 = iota(0u32);
			let t45 = words8(t44);
			stj_u32(live, t4, |j| ((x14.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 136));
			let t46 = words8(live);
			for j in 0..32 { if t46[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t47 = words8(t44);
			stj_u32(live, t4, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t47[j] as usize * 136));
			let t48 = words8(live);
			for j in 0..32 { if t48[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t49 = splat64(0u64);
			let t50 = words8(t44);
			stj_u64(live, t49, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t50[j] as usize * 136));
			let t51 = splat(if ((0i32) != 0) { 1 } else { 0 });
			let t52 = words8(t44);
			stj_u8(live, t51, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t52[j] as usize * 136));
			let t53 = splat(((0i32) as u32));
			let t54 = words8(t44);
			stj_u32(live, t53, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t54[j] as usize * 136));
			let t55 = (x10.as_mut_ptr() as *const u8);
			let t56 = (x14.as_mut_ptr() as *const u8);
			x15 = i7f23467379c44067(l, lid0, live, t55, 0u32, t56, 0u32, x13, &mut x12);
			let t57 = add64(arg1_w, splat64((2u64).wrapping_mul(4u64)));
			let t58: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let t59 = ldj_u32(|j| (t58[j] as *const u8) as *const u8);
			let t60 = splat64(((arg0) as usize as u64));
			x16 = if7427150a26a82ee(l, lid0, live, t60, t59);
			let t61 = addrs_w(x16, live);
			x17 = i1430872f3bdc90eb(l, lid0, live, arg0, arg2_w);
			let t62 = addrs_w(x17, live);
			let t63 = add64(arg1_w, splat64((13u64).wrapping_mul(4u64)));
			let t64: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(((13u64).wrapping_mul(4u64)) as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = splat64(((arg0) as usize as u64));
			x18 = if7427150a26a82ee(l, lid0, live, t66, t65);
			let t67 = addrs_w(x18, live);
			x19 = ifa3c062e7d5a68c9(l, lid0, live, x17);
			x20 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x20) < (8u32))) { break; }
				let t68 = ix_on(live, t44);
				let t69 = ld_u32(((x14.as_mut_ptr() as *const u8)).wrapping_add(((((x20) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t68, 136);
				let t70 = i3ca098e3b64bf091(l, lid0, live, x19);
				let t71 = splat(8u32);
				let t72 = mul_r(t71, x9);
				let t73 = splat(x20);
				let t74 = add_r(t72, t73);
				let t75 = splat(4u32);
				let t76 = mul_r(t75, t74);
				let t77 = add_r(t70, t76);
				let t78: [uint32x4_t; 8] = lo(t77);
				let t79 = add64(x16, cat_w(t78, [Z; 8]));
				sta_u32(t79, live, t69);
				let t80 = x20;
				x20 = (x20).wrapping_add(1u32);
			}
			let t81 = cne_r(x15, t7);
			let t82 = and_r(live, t81);
			{
				let t83 = i3ca098e3b64bf091(l, lid0, t82, x19);
				let t84 = splat(8u32);
				let t85 = mul_r(t84, x9);
				let t86 = add_r(t85, t4);
				let t87 = splat(4u32);
				let t88 = mul_r(t87, t86);
				let t89 = add_r(t83, t88);
				let t90: [uint32x4_t; 8] = lo(t89);
				let t91 = add64(x16, cat_w(t90, [Z; 8]));
				sta_u32(t91, t82, t7);
			}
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

/// `blob_find`.
#[inline(never)]
pub(super) unsafe fn iec8053fc89ab3383(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ((0u64).wrapping_mul(8u64)) as usize / 8;
	let t1 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i92188b4c0cf2cf9b(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		// Lanes part: each its own rounds.
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = and_r(t8, t10);
		if !(any(&t8)) { break; }
		let mut t11 = [Z; 8];
		x6 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			// Lanes part: each its own rounds.
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x7) < (4u32)) { u32::MAX } else { 0 }), x6[r]));
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14 = splat64(((arg0) as usize as u64));
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i196bcfb8995b5b01(l, lid0, t12, t14, t15, x5, t16);
			let t18 = ((((x7) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = and_r(t12, live);
			let t21 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t22 = mvn_r(x6);
		let t23 = and_r(t8, t22);
		if any(&t23) {
			t11 = orr_r(t11, t23);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r]));
		if any(&t24) {
			let t25 = splat64(((arg0) as usize as u64));
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i196bcfb8995b5b01(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = iota(x3i);
			let t31 = words8(t30);
			stj_u32(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64(((arg0) as usize as u64));
			let t33 = splat(x1);
			let t34 = splat(5u32);
			let t35 = i196bcfb8995b5b01(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words8(t30);
			stj_u64(t24, t35, |j| ((x3b).wrapping_add((8u64) as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64(((arg0) as usize as u64));
			let t38 = splat(x1);
			let t39 = splat(6u32);
			let t40 = i196bcfb8995b5b01(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words8(t30);
			stj_u64(t24, t40, |j| ((x3b).wrapping_add((16u64) as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = bic_r(live, t24);
		}
		let t43 = and_r(t8, live);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t46);
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = i92188b4c0cf2cf9b(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t50 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = bic_r(live, live);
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

/// `merge_sort_items_inner`.
#[inline(never)]
pub(super) unsafe fn ief93519a53690e5a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i915cf0d44d607223(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i915cf0d44d607223(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i915cf0d44d607223(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i915cf0d44d607223(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `ord_place`.
#[inline(never)]
pub(super) unsafe fn iefc8c8667cb0cdd2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
				let t37 = i2bfaf31ddb08cde8(l, lid0, t29, x0b, x0i, t36, x9);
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
	if any(&live) {
		res = bsl_r(live, x10, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_ranks_items_n`.
#[inline(never)]
pub(super) unsafe fn iefd2d3f32f1b8c34(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t20 = add64(t19, splat64(20u64));
		let t21 = lda_u32(t20, t16);
		let t22 = i8f5c2dc3a8947b95(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t23 = i2c2ad28c3ac66fa3(l, lid0, t16, t21, t22);
		let t24 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t25 = ix_on(t16, t6);
		let t26 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t25, 184);
		let t27 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t28 = mul_r(t26, t27);
		let t29: [uint32x4_t; 8];
		let t30 = bits(&t16);
		if t30.count_ones() <= 2 {
			let t31 = words8(t23);
			let t32 = words8(t28);
			let mut t33 = [0u32; 32];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = splat(t31[j]);
				let t36 = splat(t32[j]);
				let t37 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t35, t36);
				t33[j] = vgetq_lane_u32::<0>(t37[0]);
			}
			t29 = regs8(t33);
		} else {
			t29 = i2c2ad28c3ac66fa3(l, lid0, t16, t23, t28);
		}
		t14 = bsl_r(t16, t29, t14);
	}
	res = t14;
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

/// `sk_decode_in`.
#[inline(never)]
pub(super) unsafe fn if00e7c0889ee5f01(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: bool) -> [uint32x4_t; 8] {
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
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, x1, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words8(t1);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t3[j] as usize * 24));
	let t4 = words8(t1);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t4[j] as usize * 24));
	let t5 = splat(if ((1i32) != 0) { 1 } else { 0 });
	let t6 = words8(t1);
	stj_u8(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t6[j] as usize * 24));
	let t7 = iec0402a1514b7152(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	let t8 = splat(1u32);
	let t9 = cne_r(t7, t8);
	let t10 = and_r(t9, live);
	if any(&t10) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	x6 = iec0402a1514b7152(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	i0ae8706c63335b20(l, lid0, live, x0);
	let t11 = i648db8eb62e8b880(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	sta_u64(x0, live, t11);
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (256u32))) { break; }
		let t12 = iec0402a1514b7152(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
		let t13 = add64(x0, splat64(80u64));
		let t14 = add64(t13, splat64(((x7) as u64)));
		sta_u8(t14, live, t12);
		let t15 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (256u32))) { break; }
		let t16 = i648db8eb62e8b880(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
		let t17 = i0b52df5d6d80b4e2(l, lid0, live, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(x0, splat64(336u64));
		let t20 = add64(t19, splat64((((x8) as u64)).wrapping_mul(4u64)));
		sta_u32(t20, live, t18);
		let t21 = x8;
		x8 = (x8).wrapping_add(1u32);
	}
	x9 = i648db8eb62e8b880(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	let t22 = ix_on(live, t1);
	let t23 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t22, 24);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t23[r]));
	let t25 = and_r(t24, live);
	if any(&t25) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	let t26 = [Z; 8];
	let t27 = ceq_r(x6, t26);
	let t28 = and_r(t27, live);
	if any(&t28) {
		let t29 = lt64(splat64(64u64), x9);
		let t30 = and_r(t29, live);
		if any(&t30) {
			res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			return res;
		}
		x10 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t31 = lt64(splat64(((x10) as u64)), x9);
			let t32 = and_r(t31, live);
			if !(any(&t32)) { break; }
			let t33 = i648db8eb62e8b880(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t34 = i0b52df5d6d80b4e2(l, lid0, live, t33);
			let t35 = add64(x0, splat64(1360u64));
			let t36 = add64(t35, splat64((((x10) as u64)).wrapping_mul(16u64)));
			let t37 = add64(t36, splat64((0u64).wrapping_mul(8u64)));
			sta_u64(t37, live, t34);
			let t38 = i648db8eb62e8b880(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t39 = add64(x0, splat64(1360u64));
			let t40 = add64(t39, splat64((((x10) as u64)).wrapping_mul(16u64)));
			let t41 = add64(t40, splat64((1u64).wrapping_mul(8u64)));
			sta_u64(t41, live, t38);
			let t42 = add64(x0, splat64(16u64));
			let t43 = splat64((((x10).wrapping_add(1u32)) as u64));
			sta_u64(t42, live, t43);
			let t44 = x10;
			x10 = (x10).wrapping_add(1u32);
		}
	} else {
		let t45 = ceq_r(x6, t8);
		let t46 = and_r(t45, live);
		if any(&t46) {
			let t47 = i648db8eb62e8b880(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t48 = i0b52df5d6d80b4e2(l, lid0, live, t47);
			let t49 = add64(x0, splat64(24u64));
			sta_u64(t49, live, t48);
			if !(x4) {
				x11 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x11) < (4096u32))) { break; }
					let t50 = add64(x0, splat64(2384u64));
					let t51 = add64(t50, splat64((((x11) as u64)).wrapping_mul(4u64)));
					sta_u32(t51, live, t26);
					let t52 = x11;
					x11 = (x11).wrapping_add(1u32);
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
				// Lanes part: each its own rounds.
				let t57 = lt64(splat64(x13), x9);
				t56 = and_r(t56, t57);
				if !(any(&t56)) { break; }
				x14 = i648db8eb62e8b880(l, lid0, t56, (x5.as_mut_ptr() as *const u8), 0u32);
				x12 = add64(x12, x14);
				let t58 = eq64(x14, splat64(0u64));
				let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x13) > (0u64)) { u32::MAX } else { 0 }), t58[r]));
				let t60 = ge64(x12, splat64(4096u64));
				let t61 = orr_r(t59, t60);
				let t62 = and_r(t61, t56);
				if any(&t62) {
					let t63 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t56, t63, res);
					live = bic_r(live, t56);
				}
				let t64 = and_r(t56, live);
				if any(&t64) {
					x15 = i648db8eb62e8b880(l, lid0, t56, (x5.as_mut_ptr() as *const u8), 0u32);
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
				x13 = (x13).wrapping_add(1u64);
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
				for j in 0..32 { if t86[j] != 0 { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t87 = live;
				loop {
					// Lanes part: each its own rounds.
					let t88 = lt64(splat64(x17), x9);
					t87 = and_r(t87, t88);
					if !(any(&t87)) { break; }
					x18 = i648db8eb62e8b880(l, lid0, t87, (x5.as_mut_ptr() as *const u8), 0u32);
					let t89 = i648db8eb62e8b880(l, lid0, t87, (x5.as_mut_ptr() as *const u8), 0u32);
					let t90 = i7f54ce1435ba8d27(l, lid0, t87, x18);
					let t91 = mvn_r(t90);
					let t92 = and_r(t91, t87);
					if any(&t92) {
						let t93 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						res = bsl_r(t87, t93, res);
						live = bic_r(live, t87);
					}
					let t94 = and_r(t87, live);
					let t95 = x17;
					x17 = (x17).wrapping_add(1u64);
					t87 = and_r(t87, live);
				}
				if any(&live) {
					let t96 = lt64(splat64(1024u64), x9);
					let t97 = ix_on(live, t1);
					let t98 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t97, 24);
					let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t98[r]));
					let t100 = orr_r(t96, t99);
					let t101 = and_r(t100, live);
					if any(&t101) {
						let t102 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						res = bsl_r(live, t102, res);
						return res;
					}
					ibf92febd3aae6df2(l, lid0, live, x0);
					x19 = 0u64;
					loop {
						// Rounds of one condition: every lane goes on.
						let t103 = lt64(splat64(x19), x9);
						let t104 = and_r(t103, live);
						if !(any(&t104)) { break; }
						x20 = i648db8eb62e8b880(l, lid0, live, (x16.as_mut_ptr() as *const u8), 0u32);
						let t105 = i648db8eb62e8b880(l, lid0, live, (x16.as_mut_ptr() as *const u8), 0u32);
						i7eaaba2fde60dbe7(l, lid0, live, x0, x20, t105);
						let t106 = x19;
						x19 = (x19).wrapping_add(1u64);
					}
				}
			} else {
				let t107 = splat(3u32);
				let t108 = ceq_r(x6, t107);
				let t109 = and_r(t108, live);
				if any(&t109) {
					if !(x4) {
						i98021750544c2fd9(l, lid0, live, x0);
					}
					x21 = splat64(0u64);
					x22 = 0u64;
					let mut t110 = live;
					loop {
						// Lanes part: each its own rounds.
						let t111 = lt64(splat64(x22), x9);
						t110 = and_r(t110, t111);
						if !(any(&t110)) { break; }
						x23 = i648db8eb62e8b880(l, lid0, t110, (x5.as_mut_ptr() as *const u8), 0u32);
						x21 = add64(x21, x23);
						let t112 = eq64(x23, splat64(0u64));
						let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x22) > (0u64)) { u32::MAX } else { 0 }), t112[r]));
						let t114 = ge64(x21, splat64(8192u64));
						let t115 = orr_r(t113, t114);
						let t116 = and_r(t115, t110);
						if any(&t116) {
							let t117 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							res = bsl_r(t110, t117, res);
							live = bic_r(live, t110);
						}
						let t118 = and_r(t110, live);
						if any(&t118) {
							let t119 = i648db8eb62e8b880(l, lid0, t110, (x5.as_mut_ptr() as *const u8), 0u32);
							let t120: [uint32x4_t; 8] = lo(t119);
							let t121 = add64(x0, splat64(51536u64));
							let t122 = mul64(x21, splat64(4u64));
							let t123 = add64(t121, t122);
							sta_u32(t123, t110, t120);
						}
						let t124 = and_r(t110, live);
						let t125 = x22;
						x22 = (x22).wrapping_add(1u64);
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
					let t130 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(live, t130, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t131 = ix_on(live, t1);
		let t132 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t131, 24);
		let t133 = ix_on(live, t1);
		let t134 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t133, 24);
		let t135 = ceq_r(t134, x3);
		let t136 = tst_r(t132, t132);
		let t137 = and_r(t136, t135);
		res = bsl_r(live, t137, res);
		return res;
	}
	res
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

/// `rel_claim_rows`.
#[inline(never)]
pub(super) unsafe fn if1c5b7da6caea84c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [[Z; 8]; 9];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = add_r(x3, t0);
	let t1 = splat(8u32);
	let t2 = add_r(x5, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	x6 = lda_u32(t4, live);
	let t5 = splat(20u32);
	let t6 = add_r(x5, t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	x7 = lda_u32(t8, live);
	let t9 = splat(24u32);
	let t10 = add_r(x5, t9);
	x8 = i1983d2922802057f(l, lid0, live, x0, t10, 8u32);
	let t11 = splat(12u32);
	let t12 = add_r(x5, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x0, cat_w(t13, [Z; 8]));
	x9 = lda_u32(t14, live);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = i530af99b2357cceb(l, lid0, t15, x9, x6);
		let t17: [uint32x4_t; 8] = lo(x4);
		let t18 = lt64(t16, cat_w(t17, [Z; 8]));
		t15 = and_r(t15, t18);
		if !(any(&t15)) { break; }
		let t19 = ie60d4b65558cb02c(l, lid0, t15, x9, x6);
		x10 = lo(t19);
		x11 = 0u32;
		let mut t20 = t15;
		loop {
			// Lanes part: each its own rounds.
			let t21 = splat(x11);
			let t22 = clt_r(t21, x7);
			t20 = and_r(t20, t22);
			if !(any(&t20)) { break; }
			let t23 = splat((x11).wrapping_mul(776u32));
			x12 = add_r(x8, t23);
			let t24 = [Z; 8];
			let t25 = add_r(x12, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = add64(x0, cat_w(t26, [Z; 8]));
			let t28 = lda_u32(t27, t20);
			x13 = mul_r(x10, t28);
			let t29 = splat(16384u32);
			let t30 = cge_r(x13, t29);
			let mut t31 = [Z; 8];
			let t32 = and_r(t20, t30);
			let t33 = bic_r(t20, t30);
			{
				t31 = bsl_r(t32, t29, t31);
			}
			{
				let t34 = splat(64u32);
				t31 = bsl_r(t33, t34, t31);
			}
			x14 = i0c719edf2f668735(l, lid0, t20, arg5, x2, x13, t31);
			let t35 = splat(4294967295u32);
			let t36 = ceq_r(x14, t35);
			let t37 = and_r(t20, t36);
			{
				let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t20, live);
			if any(&t39) {
				let t40: [uint32x4_t; 8] = lo(x14);
				let t41: [uint32x4_t; 8] = lo(x12);
				let t42 = sub64(cat_w(t40, [Z; 8]), cat_w(t41, [Z; 8]));
				let t43 = add_r(x12, t1);
				let t44 = mul_r(t1, x9);
				let t45 = add_r(t43, t44);
				let t46: [uint32x4_t; 8] = lo(t45);
				let t47 = add64(x0, cat_w(t46, [Z; 8]));
				sta_u64(t47, t39, t42);
			}
			let t48 = and_r(t20, live);
			let t49 = x11;
			x11 = (x11).wrapping_add(1u32);
			t20 = and_r(t20, live);
		}
		let t50 = and_r(t15, live);
		if any(&t50) {
			let t51 = splat(1u32);
			let t52 = add_r(x9, t51);
			let t53 = add_r(x5, t11);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55 = add64(x0, cat_w(t54, [Z; 8]));
			sta_u32(t55, t50, t52);
			let t56 = add_r(x9, t51);
			let t57 = i530af99b2357cceb(l, lid0, t50, t56, x6);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = splat(4u32);
			let t60 = add_r(x5, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			sta_u32(t62, t50, t58);
		}
		let t63 = and_r(t15, live);
		let t64 = splat(1u32);
		let t65 = add_r(x9, t64);
		let t66 = x9;
		x9 = t65;
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t67 = [Z; 8];
		let t68 = add_r(x5, t67);
		let t69: [uint32x4_t; 8] = lo(t68);
		let t70 = add64(x0, cat_w(t69, [Z; 8]));
		let t71 = lda_u32(t70, live);
		let t72 = add_r(t71, x4);
		sta_u32(t70, live, t72);
		let t73 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn if2a28c9b4447e710(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	x8 = i0c719edf2f668735(l, lid0, live, arg5, x2, x7, t5);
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
			// Rounds of one condition: every lane goes on.
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = and_r(t10, live);
			if !(any(&t11)) { break; }
			let t12 = splat(x9);
			let t13 = add_r(x8, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = (x9).wrapping_add(8u32);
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
		let t44 = i826d5347f511e7c5(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(24)));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(24)));
		let t48 = cat_w(lo(t46), lo(t47));
		let t49 = add64(splat64(((x3b) as usize as u64)), t48);
		let t50 = cat_w(lo(t49), hi(t49));
		i9a96693cefb47d7c(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = add_r(x8, t51);
		let t53 = add_r(x8, t4);
		let t54 = mul_r(x4, t2);
		let t55 = add_r(t53, t54);
		ie67d6ae9156e5323(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_order`.
#[inline(never)]
pub(super) unsafe fn if4018ce7fc00f8a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((80u64) as usize) as *const u8, t1, 128);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r]));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r]));
	let t5 = cat_w(t3, t4);
	let t6 = add64(splat64((((x2b).wrapping_add((64u64) as usize)) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	res = i04d8728aa9d62f35(l, lid0, live, x0, x1, t2, t7);
	return res;
}

/// `merge_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn if467e55b4f914773(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i7d823085e02df92a(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i7d823085e02df92a(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i7d823085e02df92a(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i7d823085e02df92a(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `state_end`.
#[inline(never)]
pub(super) unsafe fn if4695f1dfdeae7e0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(((arg0) as usize as u64));
		let t2 = splat(x1);
		let t3 = i6521578ba54439a8(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(((t3.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(31);
		let t8 = words8(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn if50177ae6240741d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	x8 = i0c719edf2f668735(l, lid0, live, arg5, x2, x7, t5);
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
			// Rounds of one condition: every lane goes on.
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = and_r(t10, live);
			if !(any(&t11)) { break; }
			let t12 = splat(x9);
			let t13 = add_r(x8, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = (x9).wrapping_add(8u32);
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
		let t44 = i826d5347f511e7c5(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(t45[r]));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(t45[r]));
		let t48 = cat_w(t46, t47);
		let t49 = add64(splat64(((x3b) as usize as u64)), t48);
		let t50 = cat_w(lo(t49), hi(t49));
		i9a96693cefb47d7c(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = add_r(x8, t51);
		let t53 = add_r(x8, t4);
		let t54 = mul_r(x4, t2);
		let t55 = add_r(t53, t54);
		ie67d6ae9156e5323(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_tg_sum`.
#[inline(never)]
pub(super) unsafe fn if51a790d983f2876(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x4, mut x5, mut x8, mut x9] = [[Z; 8]; 4];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	x4 = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x5 = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i7f3e4ad474d4cc81(l, lid0, live, x0);
		return res;
	}
	x7 = i7f3e4ad474d4cc81(l, lid0, live, x0);
	let t1 = [Z; 8];
	let t2 = ceq_r(x4, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(x7);
		let t5 = words8(x5);
		stj_u32(t3, t4, |j| (arg8 as *mut u32).add(t5[j] as usize) as *mut u8);
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t6 = live;
	loop {
		let t7 = bits(&t6);
		if t7.count_ones() <= 2 {
			let mut t8 = t7;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = words8(x8);
				let mut x8_j: u32 = t9[j];
				let t10 = words8(x9);
				let mut x9_j: u32 = t10[j];
				loop {
					if !(((x9_j) < (x6))) { break; }
					x8_j = (x8_j).wrapping_add((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = (x9_j).wrapping_add(32u32);
				}
				let mut t11 = words8(x8);
				t11[j] = x8_j as u32;
				x8 = regs8(t11);
				let mut t12 = words8(x9);
				t12[j] = x9_j as u32;
				x9 = regs8(t12);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t13 = splat(x6);
		let t14 = clt_r(x9, t13);
		t6 = and_r(t6, t14);
		if !(any(&t6)) { break; }
		let t15 = ix_on(t6, x9);
		let t16 = arg8 as *const u32;
		let mut t17 = [Z; 8];
		let t18 = words8(t15);
		t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
		let t19 = add_r(x8, t17);
		x8 = bsl_r(t6, t19, x8);
		let t20 = and_r(t6, live);
		let t21 = splat(32u32);
		x9 = add_r(x9, t21);
	}
	x10 = i7f3e4ad474d4cc81(l, lid0, live, x8);
	i5fd0095a33e0e8fd(l, lid0, live);
	res = x10;
	return res;
}

/// `merge_digests_inner`.
#[inline(never)]
pub(super) unsafe fn if52559feaba55e3d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib41b5a78b74d4aef(l, lid0, splat(u32::MAX), arg0, t27, t28, ((0i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	let t39 = splat64(((arg0) as usize as u64));
	let t40 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t41 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t39, t40);
	let t42 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t43 = i59cad0beffe4ce0c(l, lid0, splat(u32::MAX), (t29.as_ptr() as *const u8), 0u32);
	let t44 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t33, 184);
	let t45 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t35.as_ptr() as *const u8), 0u32);
	let t46 = mul_r(t44, t45);
	let t47 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t41, t42, t46);
	i0448f7efe28a1d08(l, lid0, (t29.as_ptr() as *const u8), 0u32, (t35.as_ptr() as *const u8), 0u32, (t47.as_ptr() as *const u8), 0u32, x13, x9, x10, arg8_x7);
}

/// `named_blocks_named_blocks_items_inner`.
#[inline(never)]
pub(super) unsafe fn if53d9a594bfa9c5c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i4d0492439a21830b(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i4d0492439a21830b(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = i4d0492439a21830b(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i4d0492439a21830b(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_atomic_cas`.
#[inline(never)]
pub(super) unsafe fn if57ad32f328e3f88(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let t2 = words8(x2);
	let mut t3 = [0u32; 32];
	let t4 = words8(live);
	for j in 0..32 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).compare_exchange((t1[j] as u32), (t2[j] as u32), Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = [vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4)), vld1q_u32(t3.as_ptr().add(8)), vld1q_u32(t3.as_ptr().add(12)), vld1q_u32(t3.as_ptr().add(16)), vld1q_u32(t3.as_ptr().add(20)), vld1q_u32(t3.as_ptr().add(24)), vld1q_u32(t3.as_ptr().add(28))];
	return res;
}

/// `sk_zigzag`.
#[inline(always)]
pub(super) unsafe fn if57ece7d7605de02(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = shl64(x0, ((1i64) as u32));
	let t1 = sar64(x0, ((63i64) as u32));
	res = eor_r(t0, t1);
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn if5babe05cda9774a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
	x3 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t2, 32);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = i2c1faffbd69db481(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !(any(&t4)) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !(any(&t10)) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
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
				let t27 = ia858903c87028707(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = ia858903c87028707(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = ia858903c87028707(l, lid0, live, x1, t35);
	return res;
}

/// `parts_get`.
#[inline(never)]
pub(super) unsafe fn if618bfd2adfeebd2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(336u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	res = lda_u64(t5, live);
	return res;
}

/// `clif_f16_end`.
#[inline(never)]
pub(super) unsafe fn if6b523615fde3407(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ia4bc271e0c6c3979(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = i315d5ceef27a5508(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = iea075fc73dd7856a(l, lid0, live, t0, x3);
	let t2 = (((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	res = ic66877c3eb8a5d9c(l, lid0, live, t1, (*((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	return res;
}

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn if6f4339d55d3330b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		sta_u32(x1, t2, x0);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = and_r(live, t5);
		if any(&t6) {
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
			let t8 = splat(192u32);
			let t9 = orr_r(t8, t7);
			let t10 = splat(63u32);
			let t11 = and_r(x0, t10);
			let t12 = orr_r(t0, t11);
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32(((8u32) & 31) as i32)));
			let t14 = orr_r(t9, t13);
			sta_u32(x1, t6, t14);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = and_r(live, t17);
			if any(&t18) {
				let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t20 = splat(224u32);
				let t21 = orr_r(t20, t19);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t23 = splat(63u32);
				let t24 = and_r(t22, t23);
				let t25 = orr_r(t0, t24);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t27 = orr_r(t21, t26);
				let t28 = and_r(x0, t23);
				let t29 = orr_r(t0, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t31 = orr_r(t27, t30);
				sta_u32(x1, t18, t31);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = bic_r(live, t18);
			}
			if any(&live) {
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
				let t34 = splat(240u32);
				let t35 = orr_r(t34, t33);
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t37 = splat(63u32);
				let t38 = and_r(t36, t37);
				let t39 = orr_r(t0, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t41 = orr_r(t35, t40);
				let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t43 = and_r(t42, t37);
				let t44 = orr_r(t0, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t46 = orr_r(t41, t45);
				let t47 = and_r(x0, t37);
				let t48 = orr_r(t0, t47);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32(((24u32) & 31) as i32)));
				let t50 = orr_r(t46, t49);
				sta_u32(x1, live, t50);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `blk`.
#[inline(always)]
pub(super) unsafe fn if7427150a26a82ee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i90e9652dd92ad881(l, lid0, live, x0, x1);
	let t1 = add64(t0, splat64(16u64));
	res = lda_u64(t1, live);
	return res;
}

/// `k0_doc`.
#[inline(never)]
pub(super) unsafe fn if776546995c2e081(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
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
	let t12 = if7427150a26a82ee(l, lid0, live, t11, t10);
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
	let t31 = if7427150a26a82ee(l, lid0, live, t30, t29);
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
	let t50 = if7427150a26a82ee(l, lid0, live, t49, t48);
	let t51 = iefe777c103654daa(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `k0_item`.
#[inline(never)]
pub(super) unsafe fn if7ed696b1c1b98ae(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32, x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x1, splat64((2u64).wrapping_mul(4u64)));
	let t1 = lda_u32(t0, live);
	let t2 = splat64(((arg0) as usize as u64));
	x6 = if7427150a26a82ee(l, lid0, live, t2, t1);
	let t3 = addrs_w(x6, live);
	x7 = i1430872f3bdc90eb(l, lid0, live, arg0, x2);
	let t4 = addrs_w(x7, live);
	let t5 = add64(x1, splat64((13u64).wrapping_mul(4u64)));
	let t6 = lda_u32(t5, live);
	let t7 = splat64(((arg0) as usize as u64));
	x8 = if7427150a26a82ee(l, lid0, live, t7, t6);
	let t8 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	let t9 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t10 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t11 = splat(32u32);
	let t12 = mul_r(t11, t10);
	let t13 = add_r(t9, t12);
	let t14 = splat(2u32);
	let t15 = mul_r(t14, x3);
	let t16 = [Z; 8];
	let t17 = add_r(t15, t16);
	let t18 = splat(4u32);
	let t19 = mul_r(t18, t17);
	let t20 = add_r(t13, t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = add64(x6, cat_w(t21, [Z; 8]));
	let t23 = lda_u32(t22, live);
	(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t23, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t24 = if776546995c2e081(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t25 = words8(live);
	for j in 0..32 { if t25[j] != 0 { core::ptr::copy(((t24.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((((x4i).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t26 = ie796b11575408d11(l, lid0, live, x7, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t27 = iota(x4i);
	let t28 = words8(t27);
	stj_u64(live, t26, |j| ((x4b).wrapping_add((168u64) as usize) as *mut u8).add(t28[j] as usize * 200));
	let t29 = add64(x6, splat64(384u64));
	let t30: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((384u64) as u64 as usize));
	let t31 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t32 = cat_w(lo(t31), [Z; 8]);
	let t33 = words8(t27);
	stj_u64(live, t32, |j| ((x4b).wrapping_add((176u64) as usize) as *mut u8).add(t33[j] as usize * 200));
	let t34 = add64(x6, splat64(388u64));
	let t35: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((388u64) as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37 = cat_w(lo(t36), [Z; 8]);
	let t38 = words8(t27);
	stj_u64(live, t37, |j| ((x4b).wrapping_add((184u64) as usize) as *mut u8).add(t38[j] as usize * 200));
	let t39 = add64(x6, splat64(392u64));
	let t40: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((392u64) as u64 as usize));
	let t41 = ldj_u32(|j| (t40[j] as *const u8) as *const u8);
	let t42 = cat_w(lo(t41), [Z; 8]);
	let t43 = words8(t27);
	stj_u64(live, t42, |j| ((x4b).wrapping_add((192u64) as usize) as *mut u8).add(t43[j] as usize * 200));
	let t44 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t45 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t46 = mul_r(t11, t45);
	let t47 = add_r(t44, t46);
	let t48 = mul_r(t14, x3);
	let t49 = splat(1u32);
	let t50 = add_r(t48, t49);
	let t51 = mul_r(t18, t50);
	let t52 = add_r(t47, t51);
	let t53: [uint32x4_t; 8] = lo(t52);
	let t54 = add64(x6, cat_w(t53, [Z; 8]));
	res = lda_u32(t54, live);
	return res;
}

/// `layer_of`.
#[inline(never)]
pub(super) unsafe fn if8422deec4cd9356(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [[Z; 8]; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [[Z; 16]; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	x2 = i335cdf2d5e145d93(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = add64(x2, splat64(336u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((336u64) as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = add64(x2, t3);
	let t4 = addrs_w(x3_0, live);
	let t5 = add64(x2, splat64(344u64));
	let t6: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((344u64) as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = add64(x2, t7);
	let t8 = addrs_w(x3_8, live);
	let t9 = add64(x2, splat64(352u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((352u64) as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = add64(x2, t11);
	let t12 = addrs_w(x3_16, live);
	x3_32 = i37fe9192d745a96a(l, lid0, live, x3_0);
	x3_36 = ic9090804ad4f297b(l, lid0, live, x3_0);
	let t13 = add64(x3_0, splat64(4u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((4u64) as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = and_r(t15, t16);
	let t18 = [Z; 8];
	let t19 = cne_r(t17, t18);
	let mut t20 = [Z; 8];
	let t21 = and_r(live, t19);
	let t22 = bic_r(live, t19);
	{
		let t23 = add64(x3_0, splat64(208u64));
		let t24: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((208u64) as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = add64(x2, splat64(424u64));
	let t28: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((424u64) as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = add64(x2, splat64(428u64));
	let t30: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((428u64) as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = add64(x2, splat64(424u64));
	let t32: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((424u64) as u64 as usize));
	let t33 = add64(t31, splat64(48u64));
	let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((48u64) as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i8d90988cbf443f8a(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 32];
	let t38 = words16(x3_0);
	let t39 = words16(x3_8);
	let t40 = words16(x3_16);
	let t41 = words16(x3_24);
	let t42 = words8(x3_32);
	let t43 = words8(x3_36);
	let t44 = words8(x3_40);
	let t45 = words8(x3_44);
	let t46 = words8(x3_48);
	let t47 = words16(x3_56);
	for j in 0..32 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t38[32 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t40[32 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned((((t41[32 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned((((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8)); }
	for j in 0..32 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `sk_rho`.
#[inline(never)]
pub(super) unsafe fn if87e9d37db1b46a0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> u32 {
	let mut x2: u32 = 0;
	let mut x1 = [Z; 16];
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = shl64(x0, ((8u64) as u32));
	x1 = orr_r(t0, splat64(128u64));
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = and_r(x1, splat64(9223372036854775808u64));
		let t2 = eq64(t1, splat64(0u64));
		let t3 = and_r(t2, live);
		if !(any(&t3)) { break; }
		x1 = shl64(x1, ((1u64) as u32));
		let t4 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	res = (x2).wrapping_add(1u32);
	return res;
}

