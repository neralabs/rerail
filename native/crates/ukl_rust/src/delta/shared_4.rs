//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_f16_side`.
#[inline(never)]
pub(super) unsafe fn i3b03f44e20957b99(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = (44u32).wrapping_add((4u32).wrapping_mul(x2));
	x4 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = (60u32).wrapping_add((4u32).wrapping_mul(x2));
	x5 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t1);
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = splat(4u32);
	let t3 = mul_r(x6, t2);
	let t4 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = mul_r(x6, t2);
	let t6 = add_r(t5, t2);
	let t7 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = add_r(t8, t9);
	x9 = core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t11 = mul_r(x6, t2);
	let t12 = sub_r(x9, t11);
	x10 = ic66877c3eb8a5d9c(l, lid0, live, t2, t12);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t14 = splat(3u32);
	x11 = and_r(t13, t14);
	let t15 = [Z; 8];
	let t16 = ceq_r(x11, t15);
	let mut t17 = [Z; 8];
	let t18 = and_r(live, t16);
	let t19 = bic_r(live, t16);
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = sub_r(x11, t20);
		let t22 = splat(2u32);
		let t23 = mul_r(t22, t21);
		let t24 = add_r(x7, t23);
		let t25 = ic66877c3eb8a5d9c(l, lid0, t19, t24, x8);
		let t26 = id8bec8fd8f07f0b1(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t27: [uint32x4_t; 8] = lo(t26);
		t17 = bsl_r(t19, t27, t17);
	}
	x12 = t17;
	let t28 = splat(2u32);
	let t29 = mul_r(t28, x11);
	let t30 = add_r(x7, t29);
	let t31 = ic66877c3eb8a5d9c(l, lid0, live, t30, x8);
	let t32 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, t31, 2u32);
	x13 = lo(t32);
	let t33 = mul_r(t28, x10);
	x14 = add_r(x7, t33);
	x15 = and_r(x3, t9);
	x16 = 9259542123273814144u64;
	let t34: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t34, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t35 = live;
	loop {
		// Lanes part: each its own rounds.
		let t36 = clt_r(x19, x13);
		t35 = and_r(t35, t36);
		if !(any(&t35)) { break; }
		let t37 = add_r(x14, x19);
		let t38 = ic66877c3eb8a5d9c(l, lid0, t35, t37, x8);
		x20 = id8bec8fd8f07f0b1(l, lid0, t35, x0, &mut (*x1), x4, t38, 8u32);
		let t39 = orr_r(x20, splat64(x16));
		let t40 = and_r(x17, splat64(!(x16)));
		x21 = sub64(t39, t40);
		let t41: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t42 = and_r(t41, x17);
		let t43 = eor_r(x20, x17);
		let t44 = mvn_r(t43);
		let t45 = mvn_r(x21);
		let t46 = and_r(t44, t45);
		let t47 = orr_r(t42, t46);
		x22 = and_r(splat64(x16), t47);
		x23 = sub_r(x13, x19);
		let t48 = splat(8u32);
		let t49 = cge_r(x23, t48);
		let mut t50 = [Z; 16];
		let t51 = and_r(t35, t49);
		let t52 = bic_r(t35, t49);
		{
			t50 = bsl_w(t51, x22, t50);
		}
		{
			let t53 = mul_r(t48, x23);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55 = shlv64(splat64(1u64), t54);
			let t56 = sub64(t55, splat64(1u64));
			let t57 = and_r(x22, t56);
			t50 = bsl_w(t52, t57, t50);
		}
		let t58 = i83e4c1146d101f9d(l, lid0, t35, t50);
		let t59 = add_r(x18, t58);
		x18 = bsl_r(t35, t59, x18);
		let t60 = and_r(t35, live);
		x19 = add_r(x19, t48);
	}
	x12 = x18;
	let t61 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 16u32);
	let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t61[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t63 = splat(15u32);
	x24 = and_r(t62, t63);
	let t64 = splat(1u32);
	let t65 = sub_r(x10, t64);
	let t66 = mul_r(t28, t65);
	let t67 = add_r(x7, t66);
	let t68 = ic66877c3eb8a5d9c(l, lid0, live, t67, x8);
	let t69 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, t68, 2u32);
	x25 = lo(t69);
	let t70 = add_r(x14, x25);
	let t71 = mul_r(x12, x24);
	let t72 = add_r(t70, t71);
	x26 = ic66877c3eb8a5d9c(l, lid0, live, t72, x8);
	let t73 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t74 = i782cd39214e5e9d5(l, lid0, live, x24);
	res = and_r(t73, t74);
	return res;
}

/// `parts_len`.
#[inline(always)]
pub(super) unsafe fn i3c6dc8bcdedbe1e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `doc_of`.
#[inline(never)]
pub(super) unsafe fn i3c8649032e68d658(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = if7427150a26a82ee(l, lid0, live, t0, t1);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = if7427150a26a82ee(l, lid0, live, t3, t4);
	let t6 = splat64(((arg0) as usize as u64));
	let t7 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = if7427150a26a82ee(l, lid0, live, t6, t7);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((arg1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = if7427150a26a82ee(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = iefe777c103654daa(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `k0_places`.
#[inline(always)]
pub(super) unsafe fn i3ca098e3b64bf091(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(400u32);
	res = add_r(t4, t3);
	return res;
}

/// `merge_stats_inner`.
#[inline(never)]
pub(super) unsafe fn i3cc33d9f6774cda6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i6a028b45a56b99f1(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((0i32) != 0));
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t22 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(((arg0) as usize as u64));
	let t27 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t30 = ia870210322eed996(l, lid0, splat(u32::MAX), (t16.as_ptr() as *const u8), 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t22.as_ptr() as *const u8), 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = i9225d9aea2f3d601(l, lid0, splat(u32::MAX), (t16.as_ptr() as *const u8), 0u32);
	let t36 = i5b6da504ba9f24fe(l, lid0, splat(u32::MAX), x17, t35);
	i85fb3a1b42d8d193(l, lid0, x17, (t34.as_ptr() as *const u8), 0u32, (t36.as_ptr() as *const u8), 0u32, x13, x9, x10, arg8_x7);
}

/// `cache_index_one`.
#[inline(never)]
pub(super) unsafe fn i3cdb25f3f3ce213e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x5: [[uint32x4_t; 8]; 4] = [[Z; 8]; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i957dd3e86c77cd55(l, lid0, live, x0);
	x3 = i8d3a53570ff4dfc9(l, lid0, live, x0);
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x4 = lda_u32(t3, live);
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t4 = i8150f7a37d234bd7(l, lid0, live, x0, x1, x6);
		let t5 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		x5[t5] = bsl_r(live, t4, x5[t5]);
		let t6 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t7: [uint32x4_t; 8] = lo(x1);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	let t9 = lda_u32(t8, live);
	let t10 = i5bae7529bb81267d(l, lid0, live, t9, x4, &mut x5);
	let t11 = splat(1u32);
	let t12 = sub_r(x2, t11);
	x7 = and_r(t10, t12);
	let mut t13 = live;
	loop {
		let t14 = bits(&t13);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = words16(x0);
				let mut x0_j: *const u8 = (((t16[32 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				let t17 = words8(x2);
				let mut x2_j: u32 = t17[j];
				let t18 = words8(x3);
				let mut x3_j: u32 = t18[j];
				let t19 = words8(x7);
				let mut x7_j: u32 = t19[j];
				loop {
					if !((((x0_j.wrapping_add((((x3_j).wrapping_add((4u32).wrapping_mul(x7_j))) as u64) as usize) as *const u32).read_unaligned()) != (0u32))) { break; }
					x7_j = (((x7_j).wrapping_add(1u32)) & ((x2_j).wrapping_sub(1u32)));
				}
				let mut t20 = words8(x7);
				t20[j] = x7_j as u32;
				x7 = regs8(t20);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t21 = mul_r(t0, x7);
		let t22 = add_r(x3, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		let t25 = lda_u32(t24, t13);
		let t26 = [Z; 8];
		let t27 = cne_r(t25, t26);
		t13 = and_r(t13, t27);
		if !(any(&t13)) { break; }
		let t28 = add_r(x7, t11);
		let t29 = sub_r(x2, t11);
		let t30 = and_r(t28, t29);
		x7 = bsl_r(t13, t30, x7);
	}
	let t31 = mul_r(t0, x7);
	let t32 = add_r(x3, t31);
	let t33: [uint32x4_t; 8] = lo(t32);
	let t34 = add64(x0, cat_w(t33, [Z; 8]));
	sta_u32(t34, live, x1);
	let t35 = add64(x0, splat64(368u64));
	let t36 = lda_u64(t35, live);
	let t37 = add64(t36, splat64(1u64));
	let t38 = add64(x0, splat64(368u64));
	sta_u64(t38, live, t37);
}

/// `rr_next`.
#[inline(never)]
pub(super) unsafe fn i3d52022d1a64dcbf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(32u64));
	x3 = i332228072c1af934(l, lid0, live, t1, t2, x2);
	let t3 = add64(x0, splat64(8u64));
	let t4 = lda_u64(t3, live);
	let t5 = add64(x0, splat64(32u64));
	let t6 = i332228072c1af934(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `consolidate_sort_inner`.
#[inline(never)]
pub(super) unsafe fn i3d60c9aa3c2242bb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16] = [[Z; 8]; 3];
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
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t23 = addrs_w(x12, live);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i945f0336e06a8f9e(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, t25, x9);
		let t27 = splat(4u32);
		let t28 = mul_r(t27, t26);
		let t29 = add_r(x11_16, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x11_0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x9);
	}
}

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn i3e558069f4f5f7f3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
		let t4 = i76cba35325795282(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = sub_r(x4, t5);
		x6 = and_r(t4, t6);
		let mut t7 = live;
		loop {
			// Lanes part: each its own rounds.
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = and_r(t7, t8);
			if !(any(&t7)) { break; }
			let t9 = splat(4u32);
			let t10 = mul_r(t9, x6);
			let t11 = add_r(x5, t10);
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = add64(x0, cat_w(t12, [Z; 8]));
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = and_r(t7, t14);
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = bic_r(live, t15);
			}
			let t17 = and_r(t7, live);
			if any(&t17) {
				let t18 = i47985443d136476e(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = and_r(t17, t18);
				{
					res = bsl_r(t19, x7, res);
					live = bic_r(live, t19);
				}
			}
			let t20 = and_r(t7, live);
			let t21 = add_r(x6, t5);
			let t22 = sub_r(x4, t5);
			x6 = and_r(t21, t22);
			t7 = and_r(t7, live);
		}
	}
	res
}

/// `consolidate_segments_items_n`.
#[inline(never)]
pub(super) unsafe fn i3ea8f8bd35ca686b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	res = x6_36;
	return res;
}

/// `probe_next`.
#[inline(never)]
pub(super) unsafe fn i3eb043231fb7216a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let mut t2 = [Z; 8];
		let mut t3 = t0;
		loop {
			// Lanes part: each its own rounds.
			let t4 = add64(x0, splat64(104u64));
			let t5 = lda_u32(t4, t3);
			let t6 = add64(x0, splat64(108u64));
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = and_r(t3, t8);
			if !(any(&t3)) { break; }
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
						let t30 = splat64((((((t25[32 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8)) as usize as u64));
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = ide8276048e29f591(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = ide8276048e29f591(l, lid0, t15, t18, 0u64, t20, t22);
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
				let t54 = i261b1478fc95092d(l, lid0, t50, t51, x1, t53);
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
					let t71: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((80u64) as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = add64(x0, splat64(84u64));
					let t74: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((84u64) as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = add64(x0, splat64(8u64));
					let t77: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((8u64) as u64 as usize));
					let t78 = ide531defd519e8e1(l, lid0, t67, t69, t72, t75, t76, x1);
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
				i598fa046ef297097(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `ix_place_pass`.
#[inline(never)]
pub(super) unsafe fn i3ecb84f9659182c1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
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
	let t10 = i3ef353d3a5136028(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `ukl_stc_u64`.
#[inline(never)]
pub(super) unsafe fn i3ee85fc081a2b821(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = [Z; 8];
	let t4 = ceq_r(t2, t3);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((1i32) != 0) { u32::MAX } else { 0 }), t4[r]));
	let t6 = and_r(live, t5);
	{
		let t7 = add64(x0, x1);
		sta_u64(t7, t6, x2);
	}
	let t8 = bic_r(live, t5);
	{
		i7ef8f07abe801c6f(l, lid0, t8, x0, x1, x2, 64u32);
	}
}

/// `ix_place`.
#[inline(never)]
pub(super) unsafe fn i3ef353d3a5136028(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
				let t37 = i49e51b4e0e2fa993(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i3ffb919815ef4215(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [[Z; 8]; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [[Z; 16]; 217];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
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
	x5 = cat_w(lo(x4), [Z; 8]);
	let t2 = add64(x0, x3);
	x6 = lda_u32(t2, live);
	let t3 = add64(x3, splat64(4u64));
	let t4 = add64(x0, t3);
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), [Z; 8]);
	let t5 = add64(x3, splat64(24u64));
	let t6 = add64(x0, t5);
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x7);
	let t8 = splat(63u32);
	let t9 = and_r(t7, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = add64(x29, splat64(18446744073709551615u64));
	let t11 = ge64(x7, splat64(64u64));
	x31 = core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r]));
	x32 = 18446744073709551615u64;
	let t12 = splat(((0i32) as u32));
	let t13 = cne_r(x31, t12);
	let mut t14 = [Z; 16];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t19 = cne_r(x33, t12);
	let t20 = and_r(live, t19);
	if any(&t20) {
		x34 = x8;
		x10 = bsl_w(t20, x34, x10);
	}
	let t21 = bic_r(live, t19);
	if any(&t21) {
		let t22 = add64(x3, splat64(48u64));
		let t23 = add64(x0, t22);
		x35 = lda_u32(t23, t21);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		let t24 = add64(x38, x39);
		x11 = bsl_w(t21, t24, x11);
		let t25 = splat(1u32);
		let t26 = ceq_r(x6, t25);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t26[r]));
		let t27 = cne_r(x40, t12);
		let t28 = and_r(t21, t27);
		if any(&t28) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, ((6u64) as u32));
			let t29 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t29), [Z; 8]);
			x44 = shl64(x42, ((3u64) as u32));
			x45 = add64(x11, x44);
			let t30 = add64(x0, x45);
			x46 = lda_u64(t30, t28);
			let t31 = add64(x45, splat64(8u64));
			let t32 = add64(x0, t31);
			x47 = lda_u64(t32, t28);
			let t33: [uint32x4_t; 8] = lo(x43);
			let t34 = and_r(t33, t8);
			let t35: [uint32x4_t; 8] = lo(t34);
			x48 = shrv64(x46, t35);
			x49 = shl64(x47, ((1u64) as u32));
			x50 = sub64(splat64(63u64), x43);
			let t36: [uint32x4_t; 8] = lo(x50);
			let t37 = and_r(t36, t8);
			let t38: [uint32x4_t; 8] = lo(t37);
			x51 = shlv64(x49, t38);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = bsl_w(t28, x55, x12);
		}
		let t39 = bic_r(t21, t27);
		if any(&t39) {
			let t40 = splat(3u32);
			let t41 = ceq_r(x6, t40);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r]));
			let t42 = cne_r(x56, t12);
			let t43 = and_r(t39, t42);
			if any(&t43) {
				let t44 = add64(x3, splat64(32u64));
				let t45 = add64(x0, t44);
				x57 = lda_u64(t45, t43);
				let t46 = add64(x3, splat64(40u64));
				let t47 = add64(x0, t46);
				let t48 = lda_u64(t47, t43);
				x14 = bsl_w(t43, t48, x14);
				x58 = sar64(x57, ((16i64) as u32));
				let t49 = splat(65535u32);
				let t50 = and_r(lo(x57), t49);
				x59 = cat_w(lo(t50), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, ((16u64) as u32));
				let t51 = add64(x60, x62);
				x15 = bsl_w(t43, t51, x15);
				let t52 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t52[r]));
				let t53 = mul64(x5, x7);
				x16 = bsl_w(t43, t53, x16);
				let t54 = cne_r(x63, t12);
				let t55 = and_r(t43, t54);
				{
					x64 = 0u64;
					x65 = x64;
					let t56 = splat64(x65);
					x17 = bsl_w(t55, t56, x17);
				}
				let t57 = bic_r(t43, t54);
				{
					x66 = shr64(x16, ((6u64) as u32));
					let t58 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t58), [Z; 8]);
					x68 = shl64(x66, ((3u64) as u32));
					x69 = add64(x11, x68);
					let t59 = add64(x0, x69);
					x70 = lda_u64(t59, t57);
					let t60 = add64(x69, splat64(8u64));
					let t61 = add64(x0, t60);
					x71 = lda_u64(t61, t57);
					let t62: [uint32x4_t; 8] = lo(x67);
					let t63 = and_r(t62, t8);
					let t64: [uint32x4_t; 8] = lo(t63);
					x72 = shrv64(x70, t64);
					x73 = shl64(x71, ((1u64) as u32));
					x74 = sub64(splat64(63u64), x67);
					let t65: [uint32x4_t; 8] = lo(x74);
					let t66 = and_r(t65, t8);
					let t67: [uint32x4_t; 8] = lo(t66);
					x75 = shlv64(x73, t67);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = bsl_w(t57, x78, x17);
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = bsl_w(t43, x82, x13);
			}
			let t68 = bic_r(t39, t42);
			if any(&t68) {
				let t69 = splat(2u32);
				let t70 = ceq_r(x6, t69);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t70[r]));
				let t71 = cne_r(x83, t12);
				let t72 = and_r(t68, t71);
				if any(&t72) {
					let t73 = add64(x3, splat64(12u64));
					let t74 = add64(x0, t73);
					x84 = lda_u32(t74, t72);
					let t75 = cat_w(lo(x84), [Z; 8]);
					x19 = bsl_w(t72, t75, x19);
					x85 = 1u64;
					let t76: [uint32x4_t; 8] = lo(x19);
					let t77 = and_r(t76, t8);
					let t78: [uint32x4_t; 8] = lo(t77);
					x86 = shlv64(splat64(x85), t78);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t79 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t79[r]));
					x89 = 18446744073709551615u64;
					let t80 = cne_r(x88, t12);
					let mut t81 = [Z; 16];
					let t82 = and_r(t72, t80);
					let t83 = bic_r(t72, t80);
					{
						let t84 = splat64(x89);
						t81 = bsl_w(t82, t84, t81);
					}
					{
						t81 = bsl_w(t83, x87, t81);
					}
					x20 = bsl_w(t72, t81, x20);
					let t85 = add64(x3, splat64(16u64));
					let t86 = add64(x0, t85);
					x90 = lda_u32(t86, t72);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t87 = add64(x3, splat64(56u64));
					let t88 = add64(x0, t87);
					x92 = lda_u32(t88, t72);
					x93 = sx64(x92);
					x94 = add64(x3, splat64(56u64));
					x95 = and_r(x94, splat64(18446744073709551608u64));
					x96 = mul64(x93, splat64(8u64));
					let t89 = add64(x95, x96);
					x21 = bsl_w(t72, t89, x21);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					let t90 = splat64(x98);
					x22 = bsl_w(t72, t90, x22);
					x23 = bsl_w(t72, x99, x23);
					let mut t91 = t72;
					let mut t92 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t93 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t91 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t91[r], t92[r]), t93[r]));
						if !(any(&t91)) { break; }
						let mut t94 = [Z; 8];
						let t95 = sub64(x23, x22);
						x25 = bsl_w(t91, t95, x25);
						let t96 = lt64(splat64(1u64), x25);
						x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t96[r]));
						let t97 = cne_r(x100, t12);
						let t98 = and_r(t91, t97);
						if any(&t98) {
							x101 = shr64(x25, ((1u64) as u32));
							x102 = add64(x22, x101);
							x103 = mul64(x102, x19);
							x104 = shr64(x103, ((6u64) as u32));
							let t99 = and_r(lo(x103), t8);
							x105 = cat_w(lo(t99), [Z; 8]);
							x106 = shl64(x104, ((3u64) as u32));
							x107 = add64(x21, x106);
							let t100 = add64(x0, x107);
							x108 = lda_u64(t100, t98);
							let t101 = add64(x107, splat64(8u64));
							let t102 = add64(x0, t101);
							x109 = lda_u64(t102, t98);
							let t103: [uint32x4_t; 8] = lo(x105);
							let t104 = and_r(t103, t8);
							let t105: [uint32x4_t; 8] = lo(t104);
							x110 = shrv64(x108, t105);
							x111 = shl64(x109, ((1u64) as u32));
							x112 = sub64(splat64(63u64), x105);
							let t106: [uint32x4_t; 8] = lo(x112);
							let t107 = and_r(t106, t8);
							let t108: [uint32x4_t; 8] = lo(t107);
							x113 = shlv64(x111, t108);
							x114 = orr_r(x110, x113);
							x115 = and_r(x114, x20);
							let t109 = ge64(x5, x115);
							x116 = core::array::from_fn(|r| vshrq_n_u32::<31>(t109[r]));
							let t110 = cne_r(x116, t12);
							let mut t111 = [Z; 16];
							let t112 = and_r(t98, t110);
							let t113 = bic_r(t98, t110);
							{
								t111 = bsl_w(t112, x102, t111);
							}
							{
								t111 = bsl_w(t113, x22, t111);
							}
							x117 = t111;
							let t114 = cne_r(x116, t12);
							let mut t115 = [Z; 16];
							let t116 = and_r(t98, t114);
							let t117 = bic_r(t98, t114);
							{
								t115 = bsl_w(t116, x23, t115);
							}
							{
								t115 = bsl_w(t117, x102, t115);
							}
							x118 = t115;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t98, x119, x22);
							x23 = bsl_w(t98, x120, x23);
							t94 = orr_r(t94, t98);
						}
						let t118 = bic_r(t91, t97);
						if any(&t118) {
							x121 = x22;
							x24 = bsl_w(t118, x121, x24);
							t92 = orr_r(t92, t118);
						}
					}
					x122 = mul64(x24, x7);
					x123 = shr64(x122, ((6u64) as u32));
					let t119 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t119), [Z; 8]);
					x125 = shl64(x123, ((3u64) as u32));
					x126 = add64(x11, x125);
					let t120 = add64(x0, x126);
					x127 = lda_u64(t120, t72);
					let t121 = add64(x126, splat64(8u64));
					let t122 = add64(x0, t121);
					x128 = lda_u64(t122, t72);
					let t123: [uint32x4_t; 8] = lo(x124);
					let t124 = and_r(t123, t8);
					let t125: [uint32x4_t; 8] = lo(t124);
					x129 = shrv64(x127, t125);
					x130 = shl64(x128, ((1u64) as u32));
					x131 = sub64(splat64(63u64), x124);
					let t126: [uint32x4_t; 8] = lo(x131);
					let t127 = and_r(t126, t8);
					let t128: [uint32x4_t; 8] = lo(t127);
					x132 = shlv64(x130, t128);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = bsl_w(t72, x136, x18);
				}
				let t129 = bic_r(t68, t71);
				if any(&t129) {
					let t130 = splat(5u32);
					let t131 = ceq_r(x6, t130);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t131[r]));
					let t132 = cne_r(x137, t12);
					let t133 = and_r(t129, t132);
					{
						let t134 = add64(x3, splat64(12u64));
						let t135 = add64(x0, t134);
						x138 = lda_u32(t135, t133);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t136: [uint32x4_t; 8] = lo(x139);
						let t137 = and_r(t136, t8);
						let t138: [uint32x4_t; 8] = lo(t137);
						x141 = shlv64(splat64(x140), t138);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t139 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t139[r]));
						x144 = 18446744073709551615u64;
						let t140 = cne_r(x143, t12);
						let mut t141 = [Z; 16];
						let t142 = and_r(t133, t140);
						let t143 = bic_r(t133, t140);
						{
							let t144 = splat64(x144);
							t141 = bsl_w(t142, t144, t141);
						}
						{
							t141 = bsl_w(t143, x142, t141);
						}
						x145 = t141;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, ((6u64) as u32));
						let t145 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t145), [Z; 8]);
						x149 = shl64(x147, ((3u64) as u32));
						x150 = add64(x11, x149);
						let t146 = add64(x0, x150);
						x151 = lda_u64(t146, t133);
						let t147 = add64(x150, splat64(8u64));
						let t148 = add64(x0, t147);
						x152 = lda_u64(t148, t133);
						let t149: [uint32x4_t; 8] = lo(x148);
						let t150 = and_r(t149, t8);
						let t151: [uint32x4_t; 8] = lo(t150);
						x153 = shrv64(x151, t151);
						x154 = shl64(x152, ((1u64) as u32));
						x155 = sub64(splat64(63u64), x148);
						let t152: [uint32x4_t; 8] = lo(x155);
						let t153 = and_r(t152, t8);
						let t154: [uint32x4_t; 8] = lo(t153);
						x156 = shlv64(x154, t154);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t155 = add64(x3, splat64(56u64));
						let t156 = add64(x0, t155);
						x159 = lda_u32(t156, t133);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, ((6u64) as u32));
						let t157 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t157), [Z; 8]);
						x168 = shl64(x166, ((3u64) as u32));
						x169 = add64(x164, x168);
						let t158 = add64(x0, x169);
						x170 = lda_u64(t158, t133);
						let t159 = add64(x169, splat64(8u64));
						let t160 = add64(x0, t159);
						x171 = lda_u64(t160, t133);
						let t161: [uint32x4_t; 8] = lo(x167);
						let t162 = and_r(t161, t8);
						let t163: [uint32x4_t; 8] = lo(t162);
						x172 = shrv64(x170, t163);
						x173 = shl64(x171, ((1u64) as u32));
						x174 = sub64(splat64(63u64), x167);
						let t164: [uint32x4_t; 8] = lo(x174);
						let t165 = and_r(t164, t8);
						let t166: [uint32x4_t; 8] = lo(t165);
						x175 = shlv64(x173, t166);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = bsl_w(t133, x179, x26);
					}
					let t167 = bic_r(t129, t132);
					{
						let t168 = add64(x3, splat64(12u64));
						let t169 = add64(x0, t168);
						x180 = lda_u32(t169, t167);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t170: [uint32x4_t; 8] = lo(x181);
						let t171 = and_r(t170, t8);
						let t172: [uint32x4_t; 8] = lo(t171);
						x183 = shlv64(splat64(x182), t172);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t173 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t173[r]));
						x186 = 18446744073709551615u64;
						let t174 = cne_r(x185, t12);
						let mut t175 = [Z; 16];
						let t176 = and_r(t167, t174);
						let t177 = bic_r(t167, t174);
						{
							let t178 = splat64(x186);
							t175 = bsl_w(t176, t178, t175);
						}
						{
							t175 = bsl_w(t177, x184, t175);
						}
						x187 = t175;
						let t179 = add64(x3, splat64(16u64));
						let t180 = add64(x0, t179);
						x188 = lda_u32(t180, t167);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t181 = add64(x3, splat64(56u64));
						let t182 = add64(x0, t181);
						x190 = lda_u32(t182, t167);
						x191 = sx64(x190);
						x192 = add64(x3, splat64(56u64));
						x193 = and_r(x192, splat64(18446744073709551608u64));
						x194 = mul64(x191, splat64(8u64));
						x195 = add64(x193, x194);
						x196 = mul64(x189, x7);
						x197 = add64(x196, splat64(63u64));
						x198 = shr64(x197, ((6u64) as u32));
						x199 = add64(x198, splat64(1u64));
						x200 = shl64(x199, ((6u64) as u32));
						x201 = shr64(x5, ((7u64) as u32));
						x202 = mul64(x201, x7);
						x203 = shr64(x202, ((6u64) as u32));
						let t183 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t183), [Z; 8]);
						x205 = shl64(x203, ((3u64) as u32));
						x206 = add64(x195, x205);
						let t184 = add64(x0, x206);
						x207 = lda_u64(t184, t167);
						let t185 = add64(x206, splat64(8u64));
						let t186 = add64(x0, t185);
						x208 = lda_u64(t186, t167);
						let t187: [uint32x4_t; 8] = lo(x204);
						let t188 = and_r(t187, t8);
						let t189: [uint32x4_t; 8] = lo(t188);
						x209 = shrv64(x207, t189);
						x210 = shl64(x208, ((1u64) as u32));
						x211 = sub64(splat64(63u64), x204);
						let t190: [uint32x4_t; 8] = lo(x211);
						let t191 = and_r(t190, t8);
						let t192: [uint32x4_t; 8] = lo(t191);
						x212 = shlv64(x210, t192);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, ((6u64) as u32));
						let t193 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t193), [Z; 8]);
						x219 = shl64(x217, ((3u64) as u32));
						x220 = add64(x195, x219);
						let t194 = add64(x0, x220);
						x221 = lda_u64(t194, t167);
						let t195 = add64(x220, splat64(8u64));
						let t196 = add64(x0, t195);
						x222 = lda_u64(t196, t167);
						let t197: [uint32x4_t; 8] = lo(x218);
						let t198 = and_r(t197, t8);
						let t199: [uint32x4_t; 8] = lo(t198);
						x223 = shrv64(x221, t199);
						x224 = shl64(x222, ((1u64) as u32));
						x225 = sub64(splat64(63u64), x218);
						let t200: [uint32x4_t; 8] = lo(x225);
						let t201 = and_r(t200, t8);
						let t202: [uint32x4_t; 8] = lo(t201);
						x226 = shlv64(x224, t202);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t203 = splat(127u32);
						let t204 = and_r(lo(x228), t203);
						x229 = cat_w(lo(t204), [Z; 8]);
						x230 = shr64(x228, ((7u64) as u32));
						let t205 = and_r(lo(x5), t203);
						x231 = cat_w(lo(t205), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t206: [uint32x4_t; 8] = lo(x229);
						let t207 = and_r(t206, t8);
						let t208: [uint32x4_t; 8] = lo(t207);
						x235 = shlv64(splat64(x234), t208);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t209 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t209[r]));
						x238 = 18446744073709551615u64;
						let t210 = cne_r(x237, t12);
						let mut t211 = [Z; 16];
						let t212 = and_r(t167, t210);
						let t213 = bic_r(t167, t210);
						{
							let t214 = splat64(x238);
							t211 = bsl_w(t212, t214, t211);
						}
						{
							t211 = bsl_w(t213, x236, t211);
						}
						x239 = t211;
						x240 = shr64(x233, ((6u64) as u32));
						let t215 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t215), [Z; 8]);
						x242 = shl64(x240, ((3u64) as u32));
						x243 = add64(x11, x242);
						let t216 = add64(x0, x243);
						x244 = lda_u64(t216, t167);
						let t217 = add64(x243, splat64(8u64));
						let t218 = add64(x0, t217);
						x245 = lda_u64(t218, t167);
						let t219: [uint32x4_t; 8] = lo(x241);
						let t220 = and_r(t219, t8);
						let t221: [uint32x4_t; 8] = lo(t220);
						x246 = shrv64(x244, t221);
						x247 = shl64(x245, ((1u64) as u32));
						x248 = sub64(splat64(63u64), x241);
						let t222: [uint32x4_t; 8] = lo(x248);
						let t223 = and_r(t222, t8);
						let t224: [uint32x4_t; 8] = lo(t223);
						x249 = shlv64(x247, t224);
						x250 = orr_r(x246, x249);
						x251 = and_r(x250, x239);
						x252 = add64(x8, x214);
						x253 = add64(x252, x251);
						x254 = x253;
						x26 = bsl_w(t167, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t129, x255, x18);
				}
				x256 = x18;
				x13 = bsl_w(t68, x256, x13);
			}
			x257 = x13;
			x12 = bsl_w(t39, x257, x12);
		}
		x258 = x12;
		x10 = bsl_w(t21, x258, x10);
	}
	res = x10;
	return res;
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn i4171c57bf2190fec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		x4 = i66a69016fa22d1f9(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = i6521578ba54439a8(l, lid0, t5, x0, x5);
			let t8 = ie07629fd9ce1dbe3(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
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

/// `sk_sign`.
#[inline(never)]
pub(super) unsafe fn i418b6eb0f5b75b66(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = and_r(lo(x0), t0);
	let t2 = eq64(cat_w(t1, [Z; 8]), splat64(0u64));
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(((1i32) as u32));
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(((-1i32) as u32));
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `text_ascii`.
#[inline(never)]
pub(super) unsafe fn i41956e23d237f1ef(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	x4 = ic66877c3eb8a5d9c(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = clt_r(x5, x4);
		t2 = and_r(t2, t3);
		if !(any(&t2)) { break; }
		let t4: [uint32x4_t; 8] = lo(x5);
		let t5 = add64(x0, cat_w(t4, [Z; 8]));
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = and_r(t2, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t2, live);
		let t12 = splat(1u32);
		let t13 = add_r(x5, t12);
		let t14 = x5;
		x5 = t13;
		t2 = and_r(t2, live);
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i420e63f6aa4114ac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = addrs_w(x1, live);
	let t1 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t2 = add64(x0, splat64(12u64));
	let t3 = lda_u32(t2, live);
	let t4 = cge_r(t1, t3);
	let t5 = and_r(live, t4);
	{
		let t6 = [Z; 8];
		res = bsl_r(t5, t6, res);
		live = bic_r(live, t5);
	}
	if any(&live) {
		let t7 = addrs_w(x0, live);
		let t8 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
		let t9 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
		let t10 = t9;
		let t11 = splat(1u32);
		let t12 = add_r(t9, t11);
		sta_u32(x1, live, t12);
		let t13: [uint32x4_t; 8] = lo(t10);
		let t14 = add64(t8, cat_w(t13, [Z; 8]));
		x3 = lda_u8(t14, live);
		let t15 = add64(x0, splat64(16u64));
		let t16: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((16u64) as u64 as usize));
		let t17 = ldj_u8(|j| (t16[j] as *const u8) as *const u8);
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t17[r]));
		let t19 = splat(92u32);
		let t20 = cne_r(x3, t19);
		let t21 = orr_r(t18, t20);
		let t22 = and_r(live, t21);
		if any(&t22) {
			let t23 = splat(128u32);
			let t24 = clt_r(x3, t23);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, t11, t25);
			}
			{
				let t28 = splat(224u32);
				let t29 = clt_r(x3, t28);
				let mut t30 = [Z; 8];
				let t31 = and_r(t27, t29);
				let t32 = bic_r(t27, t29);
				{
					let t33 = splat(2u32);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					let t34 = splat(240u32);
					let t35 = clt_r(x3, t34);
					let mut t36 = [Z; 8];
					let t37 = and_r(t32, t35);
					let t38 = bic_r(t32, t35);
					{
						let t39 = splat(3u32);
						t36 = bsl_r(t37, t39, t36);
					}
					{
						let t40 = splat(4u32);
						t36 = bsl_r(t38, t40, t36);
					}
					t30 = bsl_r(t32, t36, t30);
				}
				t25 = bsl_r(t27, t30, t25);
			}
			x4 = t25;
			sta_u32(x2, t22, x3);
			x5 = 1u32;
			let mut t41 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t42 = splat(x5);
				let t43 = clt_r(t42, x4);
				let t44 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t45 = add64(x0, splat64(12u64));
				let t46: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((12u64) as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = clt_r(t44, t47);
				let t49 = and_r(t43, t48);
				t41 = and_r(t41, t49);
				if !(any(&t41)) { break; }
				let t50 = lda_u32(x2, t41);
				let t51 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t52 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t53 = t52;
				let t54 = add_r(t52, t11);
				sta_u32(x1, t41, t54);
				let t55: [uint32x4_t; 8] = lo(t53);
				let t56 = add64(t51, cat_w(t55, [Z; 8]));
				let t57 = lda_u8(t56, t41);
				let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t57[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t59 = orr_r(t50, t58);
				sta_u32(x2, t41, t59);
				let t60 = and_r(t41, live);
				let t61 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t22, x4, res);
			live = bic_r(live, t22);
		}
		if any(&live) {
			let t62 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
			let t63 = add64(x0, splat64(12u64));
			let t64: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((12u64) as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = cge_r(t62, t65);
			let t67 = and_r(live, t66);
			if any(&t67) {
				let t68 = if6f4339d55d3330b(l, lid0, t67, t19, x2);
				res = bsl_r(t67, t68, res);
				live = bic_r(live, t67);
			}
			if any(&live) {
				let t69 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t70 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t71 = t70;
				let t72 = add_r(t70, t11);
				sta_u32(x1, live, t72);
				let t73: [uint32x4_t; 8] = lo(t71);
				let t74 = add64(t69, cat_w(t73, [Z; 8]));
				x6 = lda_u8(t74, live);
				let t75 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t75[r]));
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t76[r]));
				let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t77[r]));
				let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t78[r]));
				let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t79[r]));
				let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t80[r]));
				let t82 = t81;
				't83: {
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], Z)));
					if any(&t84) {
						let t85 = splat(34u32);
						let t86 = if6f4339d55d3330b(l, lid0, t84, t85, x2);
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(1))));
					if any(&t87) {
						let t88 = if6f4339d55d3330b(l, lid0, t87, t19, x2);
						res = bsl_r(t87, t88, res);
						live = bic_r(live, t87);
					}
					let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(2))));
					if any(&t89) {
						let t90 = splat(10u32);
						let t91 = if6f4339d55d3330b(l, lid0, t89, t90, x2);
						res = bsl_r(t89, t91, res);
						live = bic_r(live, t89);
					}
					let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(3))));
					if any(&t92) {
						let t93 = splat(9u32);
						let t94 = if6f4339d55d3330b(l, lid0, t92, t93, x2);
						res = bsl_r(t92, t94, res);
						live = bic_r(live, t92);
					}
					let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(4))));
					if any(&t95) {
						let t96 = splat(13u32);
						let t97 = if6f4339d55d3330b(l, lid0, t95, t96, x2);
						res = bsl_r(t95, t97, res);
						live = bic_r(live, t95);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(5))));
					if any(&t98) {
						let t99 = i930dc5d5fcad72db(l, lid0, t98, x0, x1);
						x7 = bsl_r(t98, t99, x7);
						let t100 = splat(4294967295u32);
						let t101 = ceq_r(x7, t100);
						let mut t102 = [Z; 8];
						let t103 = and_r(t98, t101);
						let t104 = bic_r(t98, t101);
						{
							t102 = bsl_r(t103, t100, t102);
						}
						if any(&t104) {
							let t105: [uint32x4_t; 8];
							let t106 = bits(&t104);
							if t106.count_ones() <= 2 {
								let t107 = words8(x7);
								let t108 = words16(x2);
								let mut t109 = [0u32; 32];
								let mut t110 = t106;
								while t110 != 0 {
									let j = t110.trailing_zeros() as usize;
									t110 &= t110 - 1;
									let t111 = splat(t107[j]);
									let t112 = ib8b3c6d213d2d5ab(l, lid0, splat(u32::MAX), t111, (((t108[32 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8));
									t109[j] = vgetq_lane_u32::<0>(t112[0]);
								}
								t105 = regs8(t109);
							} else {
								t105 = if6f4339d55d3330b(l, lid0, t104, x7, x2);
							}
							t102 = bsl_r(t104, t105, t102);
						}
						res = bsl_r(t98, t102, res);
						live = bic_r(live, t98);
					}
					let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(6))));
					if any(&t113) {
						let t114 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
						let t115 = t114;
						let t116 = sub_r(t114, t11);
						sta_u32(x1, t113, t116);
						let t117 = if6f4339d55d3330b(l, lid0, t113, t19, x2);
						res = bsl_r(t113, t117, res);
						live = bic_r(live, t113);
					}
				}
			}
		}
	}
	res
}

/// `sk_vput`.
#[inline(never)]
pub(super) unsafe fn i429dce74af194ebf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = ge64(x2, splat64(128u64));
		let t1 = and_r(t0, live);
		if !(any(&t1)) { break; }
		let t2 = orr_r(x2, splat64(128u64));
		let t3: [uint32x4_t; 8] = lo(t2);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255)));
		let t5 = splat(1u32);
		let t6 = add_r(x1, t5);
		let t7 = x1;
		x1 = t6;
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x0, cat_w(t8, [Z; 8]));
		sta_u8(t9, live, t4);
		x2 = shr64(x2, ((7u64) as u32));
	}
	let t10: [uint32x4_t; 8] = lo(x2);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
	let t12 = splat(1u32);
	let t13 = add_r(x1, t12);
	let t14 = x1;
	x1 = t13;
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = add64(x0, cat_w(t15, [Z; 8]));
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i42b30cd954848b5f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = i9dbcb51de1196870(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, ((2u64) as u32));
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, ((3u64) as u32));
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(((0i32) as u32));
	let t25 = cne_r(x42, t24);
	let t26 = and_r(t25, live);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i0f2685abc2e04998(l, lid0, live, x0, x44, x45);
		x47 = x46;
		x9 = x47;
	} else {
		let t27 = add64(x0, x4);
		x48 = lda_u32(t27, live);
		x10 = i8f7e2b042a67635c(l, lid0, live, x0, x4, x5, x6);
		let t28 = splat(4u32);
		let t29 = ceq_r(x48, t28);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r]));
		let t30 = cne_r(x49, t24);
		let t31 = and_r(t30, live);
		if any(&t31) {
			let t32 = add64(x0, x10);
			x12 = lda_u32(t32, live);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t33 = add64(x4, splat64(4u64));
			let t34 = add64(x0, t33);
			x14 = lda_u32(t34, live);
			let t35 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r]));
			let t36 = cne_r(x50, t24);
			let t37 = and_r(t36, live);
			if any(&t37) {
				x51 = x13;
				x15 = x51;
			} else {
				let t38 = splat(((18446744071562067968u64) as u32));
				let t39 = ceq_r(x14, t38);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r]));
				let t40 = cne_r(x52, t24);
				let t41 = and_r(t40, live);
				if any(&t41) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, ((3u64) as u32));
					x17 = add64(x4, x56);
					let t42 = add64(x0, x17);
					x57 = lda_u32(t42, live);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					let mut t43 = live;
					let mut t44 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t45 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t43 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t43[r], t44[r]), t45[r]));
						if !(any(&t43)) { break; }
						let mut t46 = [Z; 8];
						let t47 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r]));
						let t48 = cne_r(x61, t24);
						let t49 = and_r(t48, t43);
						if any(&t49) {
							let t50 = sub_r(x19, x18);
							x62 = bsl_r(t43, t50, x62);
							let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x63 = bsl_r(t43, t51, x63);
							let t52 = add_r(x18, x63);
							x64 = bsl_r(t43, t52, x64);
							let t53 = cat_w(lo(x64), [Z; 8]);
							x65 = bsl_w(t43, t53, x65);
							let t54 = shl64(x65, ((3u64) as u32));
							x66 = bsl_w(t43, t54, x66);
							let t55 = add64(x17, x66);
							x67 = bsl_w(t43, t55, x67);
							let t56 = add64(x67, splat64(8u64));
							let t57 = add64(x0, t56);
							let t58 = lda_u32(t57, t43);
							x68 = bsl_r(t43, t58, x68);
							let t59 = cle_r(x68, x6);
							let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t59[r]));
							x69 = bsl_r(t43, t60, x69);
							let t61 = add_r(x64, t21);
							x70 = bsl_r(t43, t61, x70);
							let t62 = cne_r(x69, t24);
							let mut t63 = [Z; 8];
							let t64 = and_r(t43, t62);
							let t65 = bic_r(t43, t62);
							{
								t63 = bsl_r(t64, x70, t63);
							}
							{
								t63 = bsl_r(t65, x18, t63);
							}
							x71 = bsl_r(t43, t63, x71);
							let t66 = cne_r(x69, t24);
							let mut t67 = [Z; 8];
							let t68 = and_r(t43, t66);
							let t69 = bic_r(t43, t66);
							{
								t67 = bsl_r(t68, x19, t67);
							}
							{
								t67 = bsl_r(t69, x64, t67);
							}
							x72 = bsl_r(t43, t67, x72);
							x73 = bsl_r(t43, x71, x73);
							x74 = bsl_r(t43, x72, x74);
							x18 = bsl_r(t43, x73, x18);
							x19 = bsl_r(t43, x74, x19);
							t46 = orr_r(t46, t43);
						} else {
							x75 = bsl_r(t43, x18, x75);
							x20 = bsl_r(t43, x75, x20);
							t44 = orr_r(t44, t43);
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, ((3u64) as u32));
					x78 = add64(x17, x77);
					let t70 = add64(x78, splat64(4u64));
					let t71 = add64(x0, t70);
					x79 = lda_u32(t71, live);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, ((32u64) as u32));
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t72 = add64(x0, x10);
			x86 = lda_u64(t72, live);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `rr_lang_name`.
#[inline(never)]
pub(super) unsafe fn i42c2ba695c96a8c0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6_8, mut x6_12] = [[Z; 8]; 6];
	let mut x6_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(332u64));
	x3 = lda_u32(t1, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x2);
	let t4 = splat(336u32);
	x4 = add_r(t4, t3);
	let t5 = mul_r(t2, x3);
	x5 = add_r(x4, t5);
	x6_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t6 = addrs_w(x6_0, live);
	let t7 = [Z; 8];
	x6_8 = t7;
	x6_12 = t7;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t8 = addrs_w(x6_0, live);
	let t9 = cgt_r(x1, t7);
	let mut t10 = [Z; 8];
	let t11 = and_r(live, t9);
	let t12 = bic_r(live, t9);
	{
		let t13 = splat(1u32);
		let t14 = sub_r(x1, t13);
		let t15 = mul_r(t2, t14);
		let t16 = add_r(x4, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(x0, cat_w(t17, [Z; 8]));
		let t19 = lda_u32(t18, t11);
		t10 = bsl_r(t11, t19, t10);
	}
	{
		t10 = bsl_r(t12, t7, t10);
	}
	x6_8 = add_r(x5, t10);
	let t20 = mul_r(t2, x1);
	let t21 = add_r(x4, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(x0, cat_w(t22, [Z; 8]));
	let t24 = lda_u32(t23, live);
	x6_12 = add_r(x5, t24);
	x6_16 = ((0i32) != 0);
	let mut t25 = [[0u8; 24]; 32];
	let t26 = words16(x6_0);
	let t27 = words8(x6_8);
	let t28 = words8(x6_12);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8)); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t25[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t25[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i43a9ad33dbdaf5af(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i008bec3754dedade(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 64);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i29bf871469ed5a6c(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 64);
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
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 64);
			i6ec9e45baf2c6f17(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 64);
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
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 64);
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

/// `ukl_tg_exclusive_sum`.
#[inline(never)]
pub(super) unsafe fn i43b6a1ad53b56a4d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [[Z; 8]; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	x4 = (x1 & 31u32);
	x5 = (x1 >> 5);
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = [Z; 8];
		let t0 = iota(x4);
		x9 = i774826ea536c5459(l, lid0, live, x0, t0, &mut x8);
		x7_0 = sub_r(x9, x0);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 32];
		let t2 = words8(x7_0);
		let t3 = words8(x7_4);
		for j in 0..32 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..32 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i95a17e88e8279b5e(l, lid0, live, x0, t4);
	let t5 = splat(31u32);
	let t6 = ceq_r(t4, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x10)[j]);
		}
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	if ((x6) <= (32u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		if any(&t12) {
			let mut t14: [uint32x4_t; 8];
			if all(&t12) {
				let t15 = (arg8 as *const u32).add((x4) as usize);
				t14 = [vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4)), vld1q_u32(t15.add(8)), vld1q_u32(t15.add(12)), vld1q_u32(t15.add(16)), vld1q_u32(t15.add(20)), vld1q_u32(t15.add(24)), vld1q_u32(t15.add(28))];
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = [Z; 8];
				let t19 = words8(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = [Z; 8];
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i95a17e88e8279b5e(l, lid0, live, x11, t4);
		let t21 = sub_r(x12, x11);
		let t22 = splat(x5);
		let t23 = i8f398e0b44c7a106(l, lid0, live, t21, t22);
		let t24 = add_r(t23, x10);
		x7_0 = sub_r(t24, x0);
		x7_4 = i8f398e0b44c7a106(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = [Z; 8];
		let t27 = ceq_r(t25, t26);
		let t28 = and_r(live, t27);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x14) < (x6))) { break; }
				x15 = (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = (x13).wrapping_add(x15);
				let t29 = x14;
				x14 = (x14).wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i5fd0095a33e0e8fd(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = add_r(t30, x10);
		x7_0 = sub_r(t31, x0);
		x7_4 = splat((arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	let mut t32 = [[0u8; 8]; 32];
	let t33 = words8(x7_0);
	let t34 = words8(x7_4);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `k0_term`.
#[inline(never)]
pub(super) unsafe fn i447ca9777f6865c8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i93348e91ec15e7a7(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		loop {
			let t9 = words8(t8);
			for j in 0..32 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t10, 200);
			let t12 = iota(0u32);
			let t13 = words8(t12);
			stj_u64(t8, t11, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t13[j] as usize * 24));
			let t14 = cat_w(lo(x2), [Z; 8]);
			let t15 = words8(t12);
			stj_u64(t8, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 24));
			let t16 = i039c6aea1a4f3fb1(l, lid0, t8, x0b, x0i, x2);
			let t17 = words8(t12);
			stj_u64(t8, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 24));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(24)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(24)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((((x6.as_mut_ptr() as *const u8)) as usize as u64)), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			ib4accc27c4548351(l, lid0, t8, x1b, x1i, 3u32, t22);
			if !(((0i32) != 0)) { break; }
		}
	}
	let t23 = bic_r(live, t7);
	if any(&t23) {
		let t24 = splat(46u32);
		let t25 = ceq_r(x4, t24);
		let t26 = and_r(t23, t25);
		if any(&t26) {
			let t27 = icf04bbb3d932b561(l, lid0, t26, x0b, x0i, x2);
			let t28 = [Z; 8];
			let t29 = ceq_r(t27, t28);
			let t30 = and_r(t26, t29);
			if any(&t30) {
				let mut t31 = t30;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t31, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t31, t28, res);
					live = bic_r(live, t31);
					t31 = and_r(t31, live);
					if any(&t31) {
						let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t31 = and_r(t31, t32);
					}
					if !(any(&t31)) { break; }
				}
			}
			let t33 = and_r(t26, live);
			if any(&t33) {
				loop {
					let t34 = words8(t33);
					for j in 0..32 { if t34[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t35 = ix_on(t33, t0);
					let t36 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t35, 200);
					let t37 = iota(0u32);
					let t38 = words8(t37);
					stj_u64(t33, t36, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t38[j] as usize * 24));
					let t39 = cat_w(lo(x2), [Z; 8]);
					let t40 = words8(t37);
					stj_u64(t33, t39, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t40[j] as usize * 24));
					let t41 = icf04bbb3d932b561(l, lid0, t33, x0b, x0i, x2);
					let t42 = cat_w(lo(t41), [Z; 8]);
					let t43 = words8(t37);
					stj_u64(t33, t42, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t43[j] as usize * 24));
					let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(24)));
					let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(24)));
					let t46 = cat_w(lo(t44), lo(t45));
					let t47 = add64(splat64((((x7.as_mut_ptr() as *const u8)) as usize as u64)), t46);
					let t48 = cat_w(lo(t47), hi(t47));
					ib4accc27c4548351(l, lid0, t33, x1b, x1i, 4u32, t48);
					if !(((0i32) != 0)) { break; }
				}
			}
		}
		let t49 = bic_r(t23, t25);
		if any(&t49) {
			let t50 = splat(44u32);
			let t51 = ceq_r(x4, t50);
			let t52 = and_r(t49, t51);
			if any(&t52) {
				let t53 = i15dd7f3f1bb8c2aa(l, lid0, t52, x0b, x0i, x2, &mut x5);
				let t54 = mvn_r(t53);
				let t55 = and_r(t52, t54);
				if any(&t55) {
					let mut t56 = t55;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t56, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t57 = splat(1u32);
						res = bsl_r(t56, t57, res);
						live = bic_r(live, t56);
						t56 = and_r(t56, live);
						if any(&t56) {
							let t58 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t56 = and_r(t56, t58);
						}
						if !(any(&t56)) { break; }
					}
				}
				let t59 = and_r(t52, live);
				if any(&t59) {
					loop {
						let t60 = words8(t59);
						for j in 0..32 { if t60[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t61 = ix_on(t59, t0);
						let t62 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t61, 200);
						let t63 = iota(0u32);
						let t64 = words8(t63);
						stj_u64(t59, t62, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t64[j] as usize * 24));
						let t65 = cat_w(lo(x2), [Z; 8]);
						let t66 = words8(t63);
						stj_u64(t59, t65, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t66[j] as usize * 24));
						let t67 = words8(t63);
						stj_u64(t59, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t67[j] as usize * 24));
						let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(24)));
						let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(24)));
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t70);
						let t72 = cat_w(lo(t71), hi(t71));
						ib4accc27c4548351(l, lid0, t59, x1b, x1i, 5u32, t72);
						if !(((0i32) != 0)) { break; }
					}
				}
			}
			let t73 = bic_r(t49, t51);
			if any(&t73) {
				let t74 = splat(43u32);
				let t75 = ceq_r(x4, t74);
				let t76 = and_r(t73, t75);
				if any(&t76) {
					loop {
						let t77 = words8(t76);
						for j in 0..32 { if t77[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t78 = ix_on(t76, t0);
						let t79 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t78, 200);
						let t80 = iota(0u32);
						let t81 = words8(t80);
						stj_u64(t76, t79, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 16));
						let t82 = cat_w(lo(x2), [Z; 8]);
						let t83 = words8(t80);
						stj_u64(t76, t82, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t83[j] as usize * 16));
						let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t80[r]));
						let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t80[r]));
						let t86 = cat_w(t84, t85);
						let t87 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t86);
						let t88 = cat_w(lo(t87), hi(t87));
						ib4accc27c4548351(l, lid0, t76, x1b, x1i, 6u32, t88);
						if !(((0i32) != 0)) { break; }
					}
				}
				let t89 = bic_r(t73, t75);
				if any(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t90, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t91 = splat(2u32);
						res = bsl_r(t90, t91, res);
						live = bic_r(live, t90);
						t90 = and_r(t90, live);
						if any(&t90) {
							let t92 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t90 = and_r(t90, t92);
						}
						if !(any(&t90)) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t93 = splat(4294967295u32);
		res = bsl_r(live, t93, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_atomic_add`.
#[inline(always)]
pub(super) unsafe fn i4495698c5e742f9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((t1[j] as u32), Relaxed) as u32; } }
	return res;
}

/// `runs_claim`.
#[inline(never)]
pub(super) unsafe fn i453bbed9668886f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(336u64));
	x3 = i80271ceade114d9a(l, lid0, live, t1, x1);
	let t2 = add_r(x3, x1);
	let t3 = cgt_r(t2, x2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add64(x0, splat64(340u64));
		let t6 = add_r(x3, x1);
		let t7 = cgt_r(x3, x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = sub_r(t6, t8);
		let t12 = i4495698c5e742f9c(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_checkpoint`.
#[inline(never)]
pub(super) unsafe fn i4631c6e7df163db5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, 3u32);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	x4 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t2 = and_r(x2, t1);
	let t3 = mul_r(t2, x3);
	let t4 = i885df60e8180445f(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i782cd39214e5e9d5(l, lid0, live, x3);
	res = and_r(t4, t5);
	return res;
}

/// `merge_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i4703beba12f95070(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = if18ab10bcd7c904f(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_t_hop`.
#[inline(never)]
pub(super) unsafe fn i4739ec65ac1b3af8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = iea075fc73dd7856a(l, lid0, live, t0, t2);
	let t4 = add64(x1, splat64(((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t5 = lda_u32(t4, live);
	let t6 = ic66877c3eb8a5d9c(l, lid0, live, t3, t5);
	let t7 = add_r(x2, t1);
	res = iea075fc73dd7856a(l, lid0, live, t6, t7);
	return res;
}

/// `cache_is_key`.
#[inline(never)]
pub(super) unsafe fn i47985443d136476e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
	let t11 = and_r(live, t10);
	{
		let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t13 = live;
		loop {
			// Lanes part: each its own rounds.
			let t14 = splat(x5);
			let t15 = clt_r(t14, x3);
			t13 = and_r(t13, t15);
			if !(any(&t13)) { break; }
			let t16 = i8150f7a37d234bd7(l, lid0, t13, x0, x1, x5);
			let t17 = add64(x4, splat64((((x5) as u64)).wrapping_mul(4u64)));
			let t18 = lda_u32(t17, t13);
			let t19 = cne_r(t16, t18);
			let t20 = and_r(t13, t19);
			{
				let t21 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t20, t21, res);
				live = bic_r(live, t20);
			}
			let t22 = and_r(t13, live);
			let t23 = x5;
			x5 = (x5).wrapping_add(1u32);
			t13 = and_r(t13, live);
		}
		if any(&live) {
			let t24 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t24, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `reach`.
#[inline(never)]
pub(super) unsafe fn i47f73af11e5c728b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)), x2);
	let t1 = and_r(t0, live);
	if any(&t1) {
		res = ((1i32) != 0);
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: [uint32x4_t; 8] = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = i39c513c2370af15b(l, lid0, live, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = ((0i32) != 0);
	return res;
}

/// `ix_rank`.
#[inline(never)]
pub(super) unsafe fn i47f96667c9a515f7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
			let t13 = i49e51b4e0e2fa993(l, lid0, t11, x0b, x0i, x6, x2);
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
pub(super) unsafe fn i487454d9e1f883d4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		let t8 = ib3313b0e3ac56ce4(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = [Z; 16];
		let t10 = and_r(live, x4);
		let t11 = bic_r(live, x4);
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t14, 40);
			let t16 = ifdb1bc6e33d37b9e(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = idb392bc0180d2df3(l, lid0, t11, (t8.as_ptr() as *const u8), 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `kill_place`.
#[inline(never)]
pub(super) unsafe fn i489f17ca95a00782(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
				let t37 = i6ea70dedc8a0a76c(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `sk_count`.
#[inline(never)]
pub(super) unsafe fn i48fbc30fa6886ba1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i38d9e425a9a89bac(l, lid0, live, x1);
	let t0 = add64(x0, splat64(336u64));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t3 = cat_w(t1, t2);
	let t4 = add64(t0, t3);
	let t5 = lda_u32(t4, live);
	let t6 = i418b6eb0f5b75b66(l, lid0, live, x1);
	let t7: [uint32x4_t; 8] = lo(x2);
	let t8 = mul_r(t6, t7);
	let t9 = add_r(t5, t8);
	let t10 = add64(x0, splat64(336u64));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t13 = cat_w(t11, t12);
	let t14 = add64(t10, t13);
	sta_u32(t14, live, t9);
}

/// `clif_bloom_hash`.
#[inline(never)]
pub(super) unsafe fn i49512e7e16c42d4f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [[Z; 8]; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = 0u64;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	x6 = shr64(x4, ((32u64) as u32));
	x7 = lo(x6);
	let t0 = splat(((18446744072069020081u64) as u32));
	x8 = mul_r(x7, t0);
	x9 = eor_r(x5, x8);
	x10 = core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x11 = eor_r(x9, x10);
	let t1 = splat(((18446744071661406827u64) as u32));
	x12 = mul_r(x11, t1);
	x13 = core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32(((13u32) & 31) as i32))));
	x14 = eor_r(x12, x13);
	let t2 = splat(((18446744072681074229u64) as u32));
	x15 = mul_r(x14, t2);
	x16 = core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x17 = eor_r(x15, x16);
	let t3 = splat(668265263u32);
	x18 = mul_r(x17, t3);
	x19 = core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32(((15u32) & 31) as i32))));
	x20 = eor_r(x18, x19);
	x21 = cat_w(lo(x17), [Z; 8]);
	x22 = cat_w(lo(x20), [Z; 8]);
	x23 = shl64(x22, ((32u64) as u32));
	x24 = orr_r(x23, x21);
	res = x24;
	return res;
}

/// `rr_counted`.
#[inline(never)]
pub(super) unsafe fn i49649507f09e4211(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i2fbcb23ccdec153b(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = i93348e91ec15e7a7(l, lid0, t2, x0, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `r64`.
#[inline(always)]
pub(super) unsafe fn i496d2f7bebc13b53(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(63u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(!(63u32));
	res = and_r(t1, t2);
	return res;
}

/// `square_map_items_n`.
#[inline(never)]
pub(super) unsafe fn i49cede52022dae08(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t3 = add64(t2, splat64(328u64));
	let t4 = lda_u64(t3, live);
	res = lo(t4);
	return res;
}

/// `ix_less`.
#[inline(never)]
pub(super) unsafe fn i49e51b4e0e2fa993(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t4, 24);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	let t7 = cne_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t12, 24);
		let t14 = splat(8u32);
		let t15 = mul_r(t14, x1);
		let t16 = add_r(t13, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(t11, cat_w(t17, [Z; 8]));
		let t19 = lda_u64(t18, live);
		let t20: [uint32x4_t; 8] = lo(t19);
		let t21 = ix_on(live, t0);
		let t22 = ld_u32((x0b).wrapping_add((16u64) as usize) as *const u8, t21, 24);
		x5 = and_r(t20, t22);
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 24);
		let t25 = ix_on(live, t0);
		let t26 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t25, 24);
		let t27 = mul_r(t14, x2);
		let t28 = add_r(t26, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		let t30 = add64(t24, cat_w(t29, [Z; 8]));
		let t31 = lda_u64(t30, live);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = ix_on(live, t0);
		let t34 = ld_u32((x0b).wrapping_add((16u64) as usize) as *const u8, t33, 24);
		x6 = and_r(t32, t34);
		let t35 = cne_r(x5, x6);
		let t36 = and_r(live, t35);
		{
			let t37 = clt_r(x5, x6);
			res = bsl_r(t36, t37, res);
			live = bic_r(live, t36);
		}
		if any(&live) {
			let t38 = clt_r(x1, x2);
			res = bsl_r(live, t38, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `rr_extra`.
#[inline(always)]
pub(super) unsafe fn i4a2477cdc88417b6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6d7e42dec22524fa(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	res = cne_r(t2, t3);
	return res;
}

/// `phase_freeze`.
#[inline(never)]
pub(super) unsafe fn i4b28e1ec67e4c135(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i21aa605487e56a14(l, lid0, live, x1);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t2, 40);
	let t4 = add64(t3, splat64(48u64));
	let t5 = lda_u8(t4, live);
	let t6 = i59cad0beffe4ce0c(l, lid0, live, x0b, x0i);
	let t7 = iota(0u32);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
	iaa658ab439775097(l, lid0, live, x1, t0, t5, t9);
	let t10 = i336ea059f4954a88(l, lid0, live, x1);
	let t11 = [Z; 8];
	iaa658ab439775097(l, lid0, live, x1, t10, t11, t11);
	let t12 = id9cd7abb8bfde04c(l, lid0, live, x1);
	iaa658ab439775097(l, lid0, live, x1, t12, t11, t11);
}

/// `rel_open`.
#[inline(never)]
pub(super) unsafe fn i4b44299efdebbdbf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: bool) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x13] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = add_r(x3, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x6 = lda_u32(t3, live);
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = [Z; 8];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9 = splat(16u32);
	let t10 = cgt_r(x4, t9);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		t11 = bsl_r(t12, x4, t11);
	}
	{
		t11 = bsl_r(t13, t9, t11);
	}
	x8 = t11;
	let t14 = mul_r(t9, x7);
	let t15 = splat(8u32);
	x9 = i97468fdabc6304b3(l, lid0, live, arg5, x2, t14, t15);
	let t16 = splat(120u32);
	let t17 = mul_r(t16, x8);
	x10 = i97468fdabc6304b3(l, lid0, live, arg5, x2, t17, t15);
	let t18 = splat(4294967295u32);
	let t19 = ceq_r(x9, t18);
	let t20 = ceq_r(x10, t18);
	let t21 = orr_r(t19, t20);
	let t22 = and_r(live, t21);
	{
		let t23 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = bic_r(live, t22);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t24 = live;
		loop {
			// Lanes part: each its own rounds.
			let t25 = splat(x11);
			let t26 = clt_r(t25, x6);
			t24 = and_r(t24, t26);
			if !(any(&t24)) { break; }
			let t27 = splat((16u32).wrapping_mul(x11));
			let t28 = add_r(x9, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = add64(x0, cat_w(t29, [Z; 8]));
			let t31 = splat64(((9223372036854775807i64) as u64));
			sta_u64(t30, t24, t31);
			let t32 = splat((16u32).wrapping_mul(x11));
			let t33 = add_r(x9, t32);
			let t34 = add_r(t33, t15);
			let t35: [uint32x4_t; 8] = lo(t34);
			let t36 = add64(x0, cat_w(t35, [Z; 8]));
			let t37 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
			sta_u64(t36, t24, t37);
			let t38 = and_r(t24, live);
			let t39 = x11;
			x11 = (x11).wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t40 = mul_r(t16, x8);
			let t41 = splat(x12);
			let t42 = clt_r(t41, t40);
			let t43 = and_r(t42, live);
			if !(any(&t43)) { break; }
			let t44 = splat(x12);
			let t45 = add_r(x10, t44);
			let t46: [uint32x4_t; 8] = lo(t45);
			let t47 = add64(x0, cat_w(t46, [Z; 8]));
			let t48 = splat64(0u64);
			sta_u64(t47, live, t48);
			x12 = (x12).wrapping_add(8u32);
		}
		let t49 = add_r(x3, t16);
		i4dd4f7cf869276c5(l, lid0, live, x0, t49, x9, x6, 8u32);
		let t50 = splat(112u32);
		let t51 = add_r(x3, t50);
		i4dd4f7cf869276c5(l, lid0, live, x0, t51, x10, x8, 8u32);
		if x5 {
			let t52 = mul_r(t15, x7);
			x13 = i97468fdabc6304b3(l, lid0, live, arg5, x2, t52, t15);
			let t53 = ceq_r(x13, t18);
			let t54 = and_r(live, t53);
			{
				let t55 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = bic_r(live, t54);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t56 = live;
				loop {
					// Lanes part: each its own rounds.
					let t57 = splat(x14);
					let t58 = clt_r(t57, x7);
					t56 = and_r(t56, t58);
					if !(any(&t56)) { break; }
					let t59 = splat((8u32).wrapping_mul(x14));
					let t60 = add_r(x13, t59);
					let t61: [uint32x4_t; 8] = lo(t60);
					let t62 = add64(x0, cat_w(t61, [Z; 8]));
					let t63 = splat64(0u64);
					sta_u64(t62, t56, t63);
					let t64 = and_r(t56, live);
					let t65 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t66 = splat(216u32);
				let t67 = add_r(x3, t66);
				let t68 = mul_r(t15, x6);
				i4dd4f7cf869276c5(l, lid0, live, x0, t67, x13, t68, 1u32);
			}
		}
		if any(&live) {
			let t69 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t69, res);
			live = bic_r(live, live);
		}
	}
	res
}

