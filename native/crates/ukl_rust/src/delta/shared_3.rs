//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `square_map_items_inner`.
#[inline(never)]
pub(super) unsafe fn i21b2cbee3336cc70(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i49cede52022dae08(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `parts_seal`.
#[inline(never)]
pub(super) unsafe fn i23aa696f2bdfa23e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
		x3 = lda_u64(t3, t0);
		x4 = splat(x2);
		let mut t4 = t0;
		loop {
			// Lanes part: each its own rounds.
			let t5 = [Z; 8];
			let t6 = cgt_r(x4, t5);
			let t7 = splat(1u32);
			let t8 = sub_r(x4, t7);
			let t9 = splat(8u32);
			let t10 = mul_r(t9, t8);
			let t11 = splat(336u32);
			let t12 = add_r(t11, t10);
			let t13: [uint32x4_t; 8] = lo(t12);
			let t14 = add64(x0, cat_w(t13, [Z; 8]));
			let t15 = lda_u64(t14, t4);
			let t16 = lt64s(x3, t15);
			let t17 = and_r(t6, t16);
			t4 = and_r(t4, t17);
			if !(any(&t4)) { break; }
			let t18 = sub_r(x4, t7);
			let t19 = mul_r(t9, t18);
			let t20 = add_r(t11, t19);
			let t21: [uint32x4_t; 8] = lo(t20);
			let t22 = add64(x0, cat_w(t21, [Z; 8]));
			let t23 = lda_u64(t22, t4);
			let t24 = mul_r(t9, x4);
			let t25 = add_r(t11, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = add64(x0, cat_w(t26, [Z; 8]));
			sta_u64(t27, t4, t23);
			let t28 = and_r(t4, live);
			let t29 = x4;
			x4 = add_r(x4, t28);
		}
		let t30 = splat(8u32);
		let t31 = mul_r(t30, x4);
		let t32 = splat(336u32);
		let t33 = add_r(t32, t31);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u64(t35, t0, x3);
		let t36 = and_r(t0, live);
		let t37 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	let t38 = [Z; 8];
	x5 = t38;
	x6 = 0u32;
	let mut t39 = live;
	loop {
		// Lanes part: each its own rounds.
		let t40 = splat(x6);
		let t41 = clt_r(t40, x1);
		t39 = and_r(t39, t41);
		if !(any(&t39)) { break; }
		let t42 = ceq_r(x5, t38);
		let t43 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
		let t44 = lda_u64(t43, t39);
		let t45 = splat(1u32);
		let t46 = sub_r(x5, t45);
		let t47 = splat(8u32);
		let t48 = mul_r(t47, t46);
		let t49 = splat(336u32);
		let t50 = add_r(t49, t48);
		let t51: [uint32x4_t; 8] = lo(t50);
		let t52 = add64(x0, cat_w(t51, [Z; 8]));
		let t53 = lda_u64(t52, t39);
		let t54 = ne64(t44, t53);
		let t55 = orr_r(t42, t54);
		let t56 = and_r(t39, t55);
		{
			let t57 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
			let t58 = lda_u64(t57, t56);
			let t59 = x5;
			x5 = sub_r(x5, t56);
			let t60 = mul_r(t47, t59);
			let t61 = add_r(t49, t60);
			let t62: [uint32x4_t; 8] = lo(t61);
			let t63 = add64(x0, cat_w(t62, [Z; 8]));
			sta_u64(t63, t56, t58);
		}
		let t64 = and_r(t39, live);
		let t65 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t66 = splat(8u32);
	let t67 = mul_r(t66, x5);
	let t68 = splat(16u32);
	let t69 = add_r(t68, t67);
	let t70 = add64(x0, splat64(320u64));
	let t71 = cat_w(lo(t69), [Z; 8]);
	sta_u64(t70, live, t71);
	let t72 = add64(x0, splat64(328u64));
	let t73 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t72, live, t73);
	res = x5;
	return res;
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i24022a8e87342935(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x2.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x4, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i0f08257cb9130a5f(l, lid0, live, x0, 88u32, 1u32);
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
				let t11 = splat64(((t8[32 + j] as u64) << 32 | t8[j] as u64));
				let t12 = i20bffeb4f84fc5fd(l, lid0, splat(u32::MAX), x0, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i20bffeb4f84fc5fd(l, lid0, t3, x0, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i20bffeb4f84fc5fd(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		// Lanes part: each its own rounds.
		let t14 = icf1f1509d6a8377f(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = [Z; 8];
		let t16 = cne_r(t14, t15);
		let t17 = splat(4294967295u32);
		let t18 = cne_r(x8, t17);
		let t19 = and_r(t16, t18);
		t13 = and_r(t13, t19);
		if !(any(&t13)) { break; }
		x9 = 0u32;
		let mut t20 = t13;
		loop {
			// Lanes part: each its own rounds.
			let t21 = splat(x9);
			let t22 = clt_r(t21, x8);
			t20 = and_r(t20, t22);
			if !(any(&t20)) { break; }
			let t23 = ge64(x4, x5);
			let t24 = add64(splat64(x3), x4);
			let t25 = cat_w(t20, t20);
			let t26 = and_r(t24, t25);
			let t27 = add64(splat64(((a1) as usize as u64)), t26);
			let t28 = lda_u8(t27, t20);
			let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t30 = splat(255u32);
			let t31 = and_r(t29, t30);
			let t32 = cne_r(t28, t31);
			let t33 = orr_r(t23, t32);
			let t34 = and_r(t20, t33);
			{
				let t35 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = bic_r(live, t34);
			}
			let t36 = and_r(t20, live);
			let t37 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t38 = add64(x4, splat64(1u64));
			let t39 = x4;
			x4 = bsl_w(t36, t38, x4);
			t20 = and_r(t20, live);
		}
		t13 = and_r(t13, live);
	}
	if any(&live) {
		let t40 = [Z; 8];
		let t41 = ceq_r(x8, t40);
		let t42 = eq64(x4, x5);
		let t43 = and_r(t41, t42);
		res = bsl_r(live, t43, res);
		live = bic_r(live, live);
	}
	res
}

/// `phase_parts`.
#[inline(never)]
pub(super) unsafe fn i241f4af007e3967c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) {
	let mut x6 = [[0u8; 48]; 32];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [[Z; 8]; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ia34314b151ecaf64(l, lid0, live, x1b, x1i, x4);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x5_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = ix_on(live, t1);
	x5_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 24);
	let t4 = ix_on(live, t1);
	x5_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x5_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ix_on(live, t1);
	x5_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 24);
	let t7 = ix_on(live, t1);
	x5_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 24);
	let t8 = words8(live);
	for j in 0..32 { if t8[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t9 = i8135533492e8e1c8(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t10 = words8(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
	let t11 = i386a19db01338b27(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t12 = i386a19db01338b27(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t13 = sub64(t11, t12);
	let t14 = words8(t1);
	stj_u64(live, t13, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
	let t15 = cat_w(lo(x5_12), [Z; 8]);
	let t16 = words8(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 48));
	let t17 = cat_w(lo(x5_16), [Z; 8]);
	let t18 = words8(t1);
	stj_u64(live, t17, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t18[j] as usize * 48));
	let t19 = cat_w(lo(x5_8), [Z; 8]);
	let t20 = words8(t1);
	stj_u64(live, t19, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 48));
	let t21 = cat_w(lo(x5_20), [Z; 8]);
	let t22 = words8(t1);
	stj_u64(live, t21, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t22[j] as usize * 48));
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (6u32))) { break; }
		let t23 = i336ea059f4954a88(l, lid0, live, x3);
		let t24 = ix_on(live, t1);
		let t25 = ld_u64(((x6.as_mut_ptr() as *const u8)).wrapping_add(((((x7) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t24, 48);
		iaec0528b6f648116(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
}

/// `sk_add`.
#[inline(never)]
pub(super) unsafe fn i243947473c052255(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x7] = [[Z; 8]; 2];
	let [mut x3, mut x9] = [[Z; 16]; 2];
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i819cc91ca6ba0719(l, lid0, live, x1);
	x4 = icf173f8932790d5f(l, lid0, live, x3);
	x5 = if87e9d37db1b46a0(l, lid0, live, x3);
	let t0 = add64(x0, splat64(80u64));
	let t1: [uint32x4_t; 8] = lo(x4);
	let t2 = add64(t0, cat_w(t1, [Z; 8]));
	let t3 = lda_u8(t2, live);
	let t4 = splat(x5);
	let t5 = cgt_r(t4, t3);
	let t6 = and_r(t5, live);
	if any(&t6) {
		let t7 = add64(x0, splat64(80u64));
		let t8: [uint32x4_t; 8] = lo(x4);
		let t9 = add64(t7, cat_w(t8, [Z; 8]));
		let t10 = splat(((((x5) as u8)) as u32));
		sta_u8(t9, live, t10);
	}
	let t11 = add64(x0, splat64(8u64));
	let t12 = lda_u64(t11, live);
	let t13 = eq64(t12, splat64(3u64));
	let t14 = and_r(t13, live);
	if any(&t14) {
		let t15 = add64(x0, splat64(51536u64));
		let t16 = i2de9ff3b0177a601(l, lid0, live, x4, x5);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t16[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t16[r]));
		let t19 = cat_w(t17, t18);
		let t20 = add64(t15, t19);
		let t21 = lda_u32(t20, live);
		let t22 = splat(((x2) as u32));
		let t23 = add_r(t21, t22);
		sta_u32(t20, live, t23);
	}
	let t24 = splat64(((((x2) as i64)) as u64));
	i48fbc30fa6886ba1(l, lid0, live, x0, x3, t24);
	let t25 = addrs_w(x0, live);
	let t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27 = add64(t26, splat64(x2));
	sta_u64(x0, live, t27);
	let t28 = add64(x0, splat64(8u64));
	let t29: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((8u64) as u64 as usize));
	let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
	let t31 = eq64(t30, splat64(2u64));
	let t32 = and_r(t31, live);
	if any(&t32) {
		let t33 = ie0a46ac87e9a4b7b(l, lid0, live, x0, x1, x2);
		if t33 {
			return;
		}
		i98021750544c2fd9(l, lid0, live, x0);
		x6 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t34 = add64(x0, splat64(48u64));
			let t35: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((48u64) as u64 as usize));
			let t36 = ldj_u64(|j| (t35[j] as *const u8) as *const u8);
			let t37 = lt64(splat64(((x6) as u64)), t36);
			let t38 = and_r(t37, live);
			if !(any(&t38)) { break; }
			let t39 = add64(x0, splat64(18768u64));
			let t40: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((18768u64) as u64 as usize));
			let t41 = add64(t39, splat64((((x6) as u64)).wrapping_mul(16u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t40[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t43 = add64(t41, splat64((0u64).wrapping_mul(8u64)));
			let t44: [usize; 32] = core::array::from_fn(|j| t42[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
			let t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
			let t46 = ne64(t45, splat64(((-1i64) as u64)));
			let t47 = add64(x0, splat64(18768u64));
			let t48: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((18768u64) as u64 as usize));
			let t49 = add64(t47, splat64((((x6) as u64)).wrapping_mul(16u64)));
			let t50: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t51 = add64(t49, splat64((1u64).wrapping_mul(8u64)));
			let t52: [usize; 32] = core::array::from_fn(|j| t50[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
			let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
			let t54 = lt64s(splat64(((0i64) as u64)), t53);
			let t55 = and_r(t46, t54);
			let t56 = and_r(t55, live);
			if any(&t56) {
				let t57 = add64(x0, splat64(18768u64));
				let t58: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((18768u64) as u64 as usize));
				let t59 = add64(t57, splat64((((x6) as u64)).wrapping_mul(16u64)));
				let t60: [usize; 32] = core::array::from_fn(|j| t58[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t61 = add64(t59, splat64((0u64).wrapping_mul(8u64)));
				let t62: [usize; 32] = core::array::from_fn(|j| t60[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
				let t63 = ldj_u64(|j| (t62[j] as *const u8) as *const u8);
				let t64 = add64(x0, splat64(18768u64));
				let t65: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((18768u64) as u64 as usize));
				let t66 = add64(t64, splat64((((x6) as u64)).wrapping_mul(16u64)));
				let t67: [usize; 32] = core::array::from_fn(|j| t65[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t68 = add64(t66, splat64((1u64).wrapping_mul(8u64)));
				let t69: [usize; 32] = core::array::from_fn(|j| t67[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
				let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
				i8c54232eb05d9dc9(l, lid0, live, x0, t63, t70);
			}
			let t71 = x6;
			x6 = (x6).wrapping_add(1u32);
		}
		let t72 = splat64(x2);
		i8c54232eb05d9dc9(l, lid0, live, x0, x1, t72);
		iddb294e798da60a6(l, lid0, live, x0);
	} else {
		let t73 = add64(x0, splat64(8u64));
		let t74: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((8u64) as u64 as usize));
		let t75 = ldj_u64(|j| (t74[j] as *const u8) as *const u8);
		let t76 = eq64(t75, splat64(1u64));
		let t77 = and_r(t76, live);
		if any(&t77) {
			let t78 = i5f12cfc23a61b623(l, lid0, live, x0, x1, x2);
			if t78 {
				return;
			}
			let t79 = i7f54ce1435ba8d27(l, lid0, live, x1);
			let t80 = add64(x0, splat64(32u64));
			let t81: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((32u64) as u64 as usize));
			let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
			let t83 = lt64(t82, splat64(1024u64));
			x7 = and_r(t79, t83);
			let t84 = and_r(x7, live);
			if any(&t84) {
				ibf92febd3aae6df2(l, lid0, live, x0);
			} else {
				i98021750544c2fd9(l, lid0, live, x0);
			}
			x8 = 0u32;
			let mut t85 = live;
			loop {
				// Lanes part: each its own rounds.
				let t86 = splat(if ((x8) < (4096u32)) { u32::MAX } else { 0 });
				t85 = and_r(t85, t86);
				if !(any(&t85)) { break; }
				let mut t87 = [Z; 8];
				let t88 = add64(x0, splat64(2384u64));
				let t89: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((2384u64) as u64 as usize));
				let t90 = add64(t88, splat64((((x8) as u64)).wrapping_mul(4u64)));
				let t91: [usize; 32] = core::array::from_fn(|j| t89[j].wrapping_add(((((x8) as u64)).wrapping_mul(4u64)) as u64 as usize));
				let t92 = ldj_u32(|j| (t91[j] as *const u8) as *const u8);
				x9 = cat_w(lo(t92), [Z; 8]);
				let t93 = eq64(x9, splat64(0u64));
				let t94 = and_r(t93, t85);
				if any(&t94) {
					t87 = orr_r(t87, t85);
				}
				let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t85[r], live[r]), t87[r]));
				if any(&t95) {
					let t96 = and_r(x7, t85);
					if any(&t96) {
						let t97 = add64(x0, splat64(24u64));
						let t98: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((24u64) as u64 as usize));
						let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
						let t100 = add64(t99, splat64(((((x8) as i64)) as u64)));
						i7eaaba2fde60dbe7(l, lid0, t85, x0, t100, x9);
					} else {
						let t101 = add64(x0, splat64(24u64));
						let t102: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((24u64) as u64 as usize));
						let t103 = ldj_u64(|j| (t102[j] as *const u8) as *const u8);
						let t104 = add64(t103, splat64(((((x8) as i64)) as u64)));
						i8c54232eb05d9dc9(l, lid0, t85, x0, t104, x9);
					}
				}
				let t105 = and_r(t85, live);
				let t106 = x8;
				x8 = (x8).wrapping_add(1u32);
			}
			let t107 = and_r(x7, live);
			if any(&t107) {
				let t108 = ie0a46ac87e9a4b7b(l, lid0, live, x0, x1, x2);
			} else {
				let t109 = splat64(x2);
				i8c54232eb05d9dc9(l, lid0, live, x0, x1, t109);
				iddb294e798da60a6(l, lid0, live, x0);
			}
		} else {
			let t110 = add64(x0, splat64(8u64));
			let t111: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((8u64) as u64 as usize));
			let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
			let t113 = eq64(t112, splat64(0u64));
			let t114 = and_r(t113, live);
			if any(&t114) {
				let t115 = iec7a7d7252a587f1(l, lid0, live, x0, x1, ((x2) as i64));
				let t116 = mvn_r(t115);
				let t117 = and_r(t116, live);
				if any(&t117) {
					ife30d074291cb953(l, lid0, live, x0, x1, x2);
				}
			}
		}
	}
}

/// `phase_dscan`.
#[inline(never)]
pub(super) unsafe fn i24d8d2a330e005be(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x0b, x0i);
	let t1 = splat(64u32);
	let t2 = add_r(t0, t1);
	let t3 = splat(1u32);
	let t4 = sub_r(t2, t3);
	x5 = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6)));
	let t5 = splat64(0u64);
	x6 = t5;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t6 = splat(x7);
		let t7 = clt_r(t6, x5);
		if !(any(&t7)) { break; }
		x8 = x2.wrapping_add(x7);
		let t8 = iota(x8);
		let t9 = clt_r(t8, x5);
		let mut t10 = [Z; 16];
		let t11 = mvn_r(t9);
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t15, 40);
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t18 = add_r(t16, t17);
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20 = add64(t14, cat_w(t19, [Z; 8]));
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = ic2068e7040612fbd(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		x10_0 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_8 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		let t24 = clt_r(t8, x5);
		if any(&t24) {
			let t25 = add64(x6, x10_0);
			let t26 = iota(x1i);
			let t27 = ix_on(t24, t26);
			let t28 = ld_u64(x1b as *const u8, t27, 40);
			let t29 = ix_on(t24, t26);
			let t30 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t29, 40);
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t32 = add_r(t30, t31);
			let t33: [uint32x4_t; 8] = lo(t32);
			let t34 = add64(t28, cat_w(t33, [Z; 8]));
			sta_u64(t34, t24, t25);
		}
		x6 = add64(x6, x10_8);
		x7 = (x7).wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t35 = iota(x2);
		let t36 = [Z; 8];
		let t37 = cne_r(t35, t36);
		let t38 = and_r(live, t37);
		{
			live = bic_r(live, t38);
		}
		if any(&live) {
			let t39 = iota(x1i);
			let t40 = ix_on(live, t39);
			let t41 = ld_u64(x1b as *const u8, t40, 40);
			let t42 = ix_on(live, t39);
			let t43 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = mul_r(t44, x5);
			let t46 = add_r(t43, t45);
			let t47: [uint32x4_t; 8] = lo(t46);
			let t48 = add64(t41, cat_w(t47, [Z; 8]));
			sta_u64(t48, live, x6);
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = add64(t51, splat64(40u64));
			sta_u64(t52, live, x6);
		}
	}
}

/// `atoms_span`.
#[inline(never)]
pub(super) unsafe fn i259c5b2d5cdd4e9a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 16);
	x3 = add64(t2, splat64(((x1) as u64)));
	let t3 = and_r(x3, splat64(!((((x2).wrapping_sub(1u32)) as u64))));
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 16);
	let t6 = add64(t5, x3);
	let t7 = lda_u32(t6, live);
	let t8 = sx64(t7);
	let t9 = mul64(t8, splat64(((((x2) as i64)) as u64)));
	res = add64(t3, t9);
	return res;
}

/// `k0_docs`.
#[inline(always)]
pub(super) unsafe fn i260a9cb7e7e91b08(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((((x1 as *const u64).read_unaligned()) as u32));
	res = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i261b1478fc95092d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(56u64));
	let t1 = lda_u64(t0, live);
	i54d201653c56da02(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i29bf871469ed5a6c(l, lid0, live, t2, x1, x2);
	return res;
}

/// `k0_pass_docs_inner`.
#[inline(never)]
pub(super) unsafe fn i26e94f6fea1e5956(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i260a9cb7e7e91b08(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(((arg0) as usize as u64));
	let t21 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	let t23 = i3ca098e3b64bf091(l, lid0, splat(u32::MAX), x18);
	let t24 = cat_w(lo(t23), [Z; 8]);
	let t25 = i47f73af11e5c728b(l, lid0, splat(u32::MAX), arg5, 2u32, t24);
	if !(t25) {
		return;
	}
	let t26 = ceq_r(x13, t0);
	let t27 = iota(x9);
	let t28 = ceq_r(t27, t0);
	let t29 = and_r(t26, t28);
	if any(&t29) {
		let t30 = splat64(((arg0) as usize as u64));
		let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i335cdf2d5e145d93(l, lid0, t29, t30, t31);
		let t33 = ia2e021fc18694ff3(l, lid0, t29, t32);
		x20 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x20) < (3u32))) { break; }
			let t34 = i5c34085571e1f6ec(l, lid0, t29, x17);
			let t35 = splat(3u32);
			let t36 = sub_r(t34, t35);
			let t37 = splat(x20);
			let t38 = add_r(t36, t37);
			let t39 = i42c2ba695c96a8c0(l, lid0, t29, x17, t38);
			let t40 = i1981fef19e15b130(l, lid0, t29, (t39.as_ptr() as *const u8), 0u32);
			let t41 = iee55da66956f179f(l, lid0, t29, (t33.as_ptr() as *const u8), 0u32, (t39.as_ptr() as *const u8), 0u32, t40);
			x22 = bsl_r(t29, t41, x22);
			let t42 = splat(4294967295u32);
			let t43 = ceq_r(x22, t42);
			let mut t44 = [Z; 8];
			let t45 = and_r(t29, t43);
			let t46 = bic_r(t29, t43);
			{
				t44 = bsl_r(t45, t0, t44);
			}
			{
				t44 = bsl_r(t46, x22, t44);
			}
			let t47 = add64(x15, splat64((((384u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)));
			let t48: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(((((384u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)) as u64 as usize));
			sta_u32(t47, t29, t44);
			let t49 = x20;
			x20 = (x20).wrapping_add(1u32);
		}
	}
	let t50 = icdd31180e52d8fa3(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = i98000ec6418ffc60(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t51 = live;
	loop {
		// Lanes part: each its own rounds.
		let t52 = iota(x26);
		let t53 = clt_r(t52, x25);
		t51 = and_r(t51, t53);
		if !(any(&t51)) { break; }
		let t54 = iota(0u32);
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t54[r], vdupq_n_u32(168)));
		let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t54[r], vdupq_n_u32(168)));
		let t57 = cat_w(lo(t55), lo(t56));
		let t58 = add64(splat64((((t50.as_ptr() as *const u8)) as usize as u64)), t57);
		let t59 = cat_w(lo(t58), hi(t58));
		let t60 = ifdf6f5c18983262b(l, lid0, t51, t59, t52);
		let mut t61 = [Z; 8];
		let t62 = and_r(t51, t60);
		let t63 = bic_r(t51, t60);
		{
			let t64 = splat(1u32);
			t61 = bsl_r(t62, t64, t61);
		}
		{
			t61 = bsl_r(t63, t0, t61);
		}
		let t65 = add_r(x24, t61);
		x24 = bsl_r(t51, t65, x24);
		let t66 = and_r(t51, live);
		x26 = x26.wrapping_add(x10);
	}
	let t67 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t67);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t68 = ceq_r(t27, t0);
		let t69 = and_r(live, t68);
		{
			let t70 = splat(4u32);
			let t71 = mul_r(t70, x13);
			let t72 = splat(400u32);
			let t73 = add_r(t72, t71);
			let t74: [uint32x4_t; 8] = lo(t73);
			let t75 = add64(x15, cat_w(t74, [Z; 8]));
			sta_u32(t75, t69, x24);
		}
	}
}

/// `refuse`.
#[inline(always)]
pub(super) unsafe fn i271033618fbe2cdf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = [Z; 8];
	let t5 = splat(x1);
	let t6 = ie0d74a39cec436d4(l, lid0, live, t3, t4, t5);
}

/// `clif_rel_get`.
#[inline(never)]
pub(super) unsafe fn i28d4ae83c05f4777(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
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
	let t2 = add64(x0, splat64((x5).wrapping_add(144u64)));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r]));
	let t4 = splat(((0i32) as u32));
	let t5 = cne_r(x15, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		let mut t7 = live;
		let mut t8 = [Z; 8];
		loop {
			// Lanes part: each its own rounds.
			let t9 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			t7 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r]));
			if !(any(&t7)) { break; }
			let mut t10 = [Z; 8];
			let t11 = add64(x10, splat64(8u64));
			let t12 = add64(x0, t11);
			x17 = lda_u32(t12, t7);
			let t13 = add64(x10, splat64(144u64));
			let t14 = add64(x0, t13);
			let t15 = lda_u64(t14, t7);
			x13 = bsl_w(t7, t15, x13);
			let t16 = clt_r(x6, x17);
			x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r]));
			let t17 = ne64(x13, splat64(0u64));
			x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t17[r]));
			let t18 = and_r(x18, x19);
			x20 = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
			let t19 = cne_r(x20, t4);
			let t20 = and_r(t19, t7);
			if any(&t20) {
				let t21 = add64(x10, splat64(4u64));
				let t22 = add64(x0, t21);
				let t23 = lda_u32(t22, t7);
				x21 = bsl_r(t7, t23, x21);
				let t24 = splat(64u32);
				let t25 = and_r(x21, t24);
				x22 = bsl_r(t7, t25, x22);
				let t26 = cne_r(x22, t0);
				let mut t27 = [Z; 16];
				let t28 = and_r(t7, t26);
				let t29 = bic_r(t7, t26);
				{
					let t30 = splat64(x8);
					t27 = bsl_w(t28, t30, t27);
				}
				{
					t27 = bsl_w(t29, x10, t27);
				}
				x23 = bsl_w(t7, t27, x23);
				let t31 = add64(x23, x13);
				x24 = bsl_w(t7, t31, x24);
				let t32 = add64(x10, splat64(152u64));
				let t33 = add64(x0, t32);
				let t34 = lda_u64(t33, t7);
				x25 = bsl_w(t7, t34, x25);
				let t35 = add64(x10, splat64(160u64));
				let t36 = add64(x0, t35);
				let t37 = lda_u32(t36, t7);
				x26 = bsl_r(t7, t37, x26);
				let t38 = ne64(x25, splat64(0u64));
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r]));
				x27 = bsl_r(t7, t39, x27);
				let t40 = clt_r(x6, x26);
				let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
				x28 = bsl_r(t7, t41, x28);
				let t42 = and_r(x27, x28);
				let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t42[r], vdupq_n_u32(255)));
				x29 = bsl_r(t7, t43, x29);
				let t44 = add64(x10, x25);
				x30 = bsl_w(t7, t44, x30);
				let t45 = cne_r(x29, t4);
				let mut t46 = [Z; 16];
				let t47 = and_r(t7, t45);
				let t48 = bic_r(t7, t45);
				{
					t46 = bsl_w(t47, x30, t46);
				}
				{
					t46 = bsl_w(t48, x24, t46);
				}
				x31 = bsl_w(t7, t46, x31);
				x32 = bsl_w(t7, x31, x32);
				x10 = bsl_w(t7, x32, x10);
				t10 = orr_r(t10, t7);
			} else {
				x33 = bsl_w(t7, x10, x33);
				x34 = bsl_r(t7, x17, x34);
				x11 = bsl_w(t7, x33, x11);
				x12 = bsl_r(t7, x34, x12);
				t8 = orr_r(t8, t7);
			}
		}
		x35 = sub_r(x6, x12);
		x36 = add64(x11, splat64(40u64));
		x37 = idb9d60b620bcb90c(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t49 = add64(x0, splat64((x5).wrapping_add(8u64)));
		x39 = lda_u32(t49, live);
		x40 = sub_r(x6, x39);
		x41 = (x5).wrapping_add(40u64);
		let t50 = splat64(x41);
		x42 = idb9d60b620bcb90c(l, lid0, live, x0, t50, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `sk_decode_cleared`.
#[inline(never)]
pub(super) unsafe fn i29458a7eb7d2f591(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x4 = if00e7c0889ee5f01(l, lid0, live, x0, x1, x2, x3, ((1i32) != 0));
	let t0 = mvn_r(x4);
	let t1 = and_r(t0, live);
	if any(&t1) {
		i0ae8706c63335b20(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `phase_segments`.
#[inline(never)]
pub(super) unsafe fn i29ad02feeea48eaa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t5, 64);
	let t7 = splat(12u32);
	x3 = i2f55bcabb67d7702(l, lid0, live, t2, t7, t4, t6);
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
		let t29 = i7622a8d91855634f(l, lid0, t10, x0b, x0i, t21, t28);
		let t30 = splat(((0i32) as u32));
		let t31 = ceq_r(t29, t30);
		t11 = bsl_r(t10, t31, t11);
	}
	let t32 = and_r(live, t11);
	if any(&t32) {
		let t33 = ix_on(t32, t0);
		let t34 = ld_u64(x1b as *const u8, t33, 64);
		let t35 = ix_on(t32, t0);
		let t36 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t35, 64);
		let t37 = splat(4u32);
		let t38 = mul_r(t37, x2);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = add64(t34, cat_w(t40, [Z; 8]));
		let t42 = splat(((0i32) as u32));
		sta_u32(t41, t32, t42);
		live = bic_r(live, t32);
	}
	if any(&live) {
		let t43 = splat(((0i32) as u32));
		x4 = t43;
		x5 = x2;
		let mut t44 = live;
		loop {
			// Lanes part: each its own rounds.
			let t45 = iota(x0i);
			let t46 = ix_on(t44, t45);
			let t47 = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t46, 40);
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
					let t69 = i7622a8d91855634f(l, lid0, t52, x0b, x0i, t61, t68);
					let t70 = ceq_r(t69, t43);
					t53 = bsl_r(t52, t70, t53);
				}
				t50 = bsl_r(t49, t53, t50);
			}
			t44 = and_r(t44, t50);
			if !(any(&t44)) { break; }
			let t71 = ix_on(t44, t0);
			let t72 = ld_u64(x1b as *const u8, t71, 64);
			let t73 = splat(4u32);
			let t74 = mul_r(t73, x5);
			let t75 = add_r(x3, t74);
			let t76: [uint32x4_t; 8] = lo(t75);
			let t77 = add64(t72, cat_w(t76, [Z; 8]));
			let t78 = lda_u32(t77, t44);
			let t79 = i55a099ee1b681985(l, lid0, t44, x0b, x0i, t78);
			let t80 = add_r(x4, t79);
			x4 = bsl_r(t44, t80, x4);
			let t81 = and_r(t44, live);
			let t82 = splat(1u32);
			let t83 = add_r(x5, t82);
			let t84 = x5;
			x5 = t83;
		}
		let t85 = splat(((-1i32) as u32));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t85[r])));
		let t87 = splat(((1i32) as u32));
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
		let t89 = orr_r(t86, t88);
		let t90 = and_r(live, t89);
		if any(&t90) {
			i271033618fbe2cdf(l, lid0, t90, x1b, x1i, 1u32);
		}
		let t91 = splat(((-1i32) as u32));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t91[r])));
		let mut t93 = [Z; 8];
		let t94 = and_r(live, t92);
		let t95 = bic_r(live, t92);
		{
			let t96 = splat(((-1i32) as u32));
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
		let t104 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t103, 64);
		let t105 = splat(4u32);
		let t106 = mul_r(t105, x2);
		let t107 = add_r(t104, t106);
		let t108: [uint32x4_t; 8] = lo(t107);
		let t109 = add64(t102, cat_w(t108, [Z; 8]));
		sta_u32(t109, live, t93);
	}
}

/// `rel_get`.
#[inline(always)]
pub(super) unsafe fn i29bf871469ed5a6c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = ifd682258cbb65d04(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `runs_len`.
#[inline(never)]
pub(super) unsafe fn i2a3b7ca4d8c93477(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x1, mut x2] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	x1 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(332u64));
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, x2, t3);
	}
	res = t3;
	return res;
}

/// `merge_digests_items_n`.
#[inline(never)]
pub(super) unsafe fn i2b407cdf8b5c7248(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t15 = i8f5c2dc3a8947b95(l, lid0, t13, (t6.as_ptr() as *const u8), 0u32);
		let t16 = splat(64u32);
		let t17 = add_r(t15, t16);
		let t18 = splat(1u32);
		let t19 = sub_r(t17, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6)));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline(always)]
pub(super) unsafe fn i2b9d5f1deefa73b9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
pub(super) unsafe fn i2bdece6ee0a799c1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i1e66e9afe86b634c(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `clif_rel_len`.
#[inline(never)]
pub(super) unsafe fn i2bfe064b467540b6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	x4 = i1fcb4fc3c4652dbc(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i2c1faffbd69db481(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 32);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t14[r]));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = orr_r(t15, t17);
		let t19 = and_r(live, t18);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = [Z; 8];
			let t23 = and_r(t19, t21);
			let t24 = bic_r(t19, t21);
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = [Z; 8];
				let t28 = and_r(t24, t26);
				let t29 = bic_r(t24, t26);
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = [Z; 8];
					let t34 = and_r(t29, t32);
					let t35 = bic_r(t29, t32);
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
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				// Lanes part: each its own rounds.
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !(any(&t38)) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t48 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t49: [uint32x4_t; 8] = lo(t47);
				let t50 = add64(t46, cat_w(t49, [Z; 8]));
				let t51 = lda_u8(t50, t38);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t53 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t52);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t54 = and_r(t38, live);
				let t55 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = bic_r(live, t19);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i6f2a6b6b49b16ad8(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t64 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t65: [uint32x4_t; 8] = lo(t63);
				let t66 = add64(t62, cat_w(t65, [Z; 8]));
				x6 = lda_u8(t66, live);
				let t67 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r]));
				let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r]));
				let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r]));
				let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r]));
				let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r]));
				let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r]));
				let t74 = t73;
				't75: {
					let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z)));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i6f2a6b6b49b16ad8(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = bic_r(live, t76);
					}
					let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1))));
					if any(&t79) {
						let t80 = i6f2a6b6b49b16ad8(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = bic_r(live, t79);
					}
					let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i6f2a6b6b49b16ad8(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = bic_r(live, t81);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i6f2a6b6b49b16ad8(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i6f2a6b6b49b16ad8(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = bic_r(live, t87);
					}
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5))));
					if any(&t90) {
						let t91 = i8496cafe75f9d9c3(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = [Z; 8];
						let t95 = and_r(t90, t93);
						let t96 = bic_r(t90, t93);
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i6f2a6b6b49b16ad8(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = bic_r(live, t90);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t100 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t101 = i6f2a6b6b49b16ad8(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = bic_r(live, t98);
					}
				}
			}
		}
	}
	res
}

/// `umax`.
#[inline(never)]
pub(super) unsafe fn i2c2ad28c3ac66fa3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = cgt_r(x0, x1);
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

/// `change_rows_change_items_n`.
#[inline(always)]
pub(super) unsafe fn i2c3a5325d44b9233(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ix_ordered`.
#[inline(never)]
pub(super) unsafe fn i2d7a9816beac3e5e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i722b67144445c4a8(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = add_r(t0, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6 = [Z; 8];
	res = cne_r(t5, t6);
	return res;
}

/// `sk_cell`.
#[inline(never)]
pub(super) unsafe fn i2de9ff3b0177a601(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(32u32);
	let t1 = mul_r(x0, t0);
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = add_r(t1, t3);
	let t5 = splat(1u32);
	res = sub_r(t4, t5);
	return res;
}

/// `ukl_ld_window`.
#[inline(never)]
pub(super) unsafe fn i2e0e4e6c9f86c73e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = add64(x0, x1);
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = add64(x0, x1);
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = add64(x0, x1);
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = add64(x0, x1);
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), [Z; 8]);
		return res;
	}
	let t7 = add64(x0, x1);
	let t8 = add64(x0, x1);
	let t9 = splat(7u32);
	let t10 = and_r(lo(t8), t9);
	let t11: [uint32x4_t; 8] = lo(t10);
	x3 = sub64(t7, cat_w(t11, [Z; 8]));
	let t12 = addrs_w(x3, live);
	let t13 = add64(x0, x1);
	let t14 = and_r(lo(t13), t9);
	let t15 = splat(8u32);
	x4 = mul_r(t14, t15);
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = [Z; 8];
	let t19 = cne_r(x4, t18);
	let t20 = splat((x2).wrapping_mul(8u32));
	let t21 = add_r(x4, t20);
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = and_r(t19, t23);
	let mut t25 = [Z; 16];
	let t26 = and_r(live, t24);
	let t27 = bic_r(live, t24);
	{
		let t28 = add64(x3, splat64((1u64).wrapping_mul(8u64)));
		let t29: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = sub_r(t22, x4);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = orr_r(x5, t33);
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `ukl_tg_reduce64`.
#[inline(never)]
pub(super) unsafe fn i2e2d793b10bad174(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8_x4: *const u8) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x5 = (x2 & 31u32);
	x6 = (x2 >> 5);
	x7 = (x3).checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		let t0 = ic927169779220621(l, lid0, x1, x8);
		x1 = ie71897ca453534d2(l, lid0, x0, x1, t0);
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t1 = iota(x5);
		let t2 = [Z; 8];
		let t3 = ceq_r(t1, t2);
		let t4 = and_r(live, t3);
		{
			let t5: [uint32x4_t; 8] = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add(((((2u32).wrapping_mul(x6)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, ((32u64) as u32));
			let t8: [uint32x4_t; 8] = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((((((2u32).wrapping_mul(x6)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x9 = splat64(((((((arg8_x4.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x4.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))));
	x10 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x10) < (x7))) { break; }
		let t10: u64 = ((((((arg8_x4.wrapping_add((((((2u32).wrapping_mul(x10)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x4.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
		let t11 = splat64(t10);
		x9 = i7b7c85acc02c2f8d(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = (x10).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `cache_sizes`.
#[inline(never)]
pub(super) unsafe fn i2ea74c3d9427f759(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = [Z; 8];
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r]));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r]));
	let t9 = cat_w(t7, t8);
	let t10 = add64(splat64((((x2.as_mut_ptr() as *const u8)) as usize as u64)), t9);
	let t11 = cat_w(lo(t10), hi(t10));
	res = i3e558069f4f5f7f3(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `state_owner`.
#[inline(never)]
pub(super) unsafe fn i2f10dfb0c9cfc788(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = if8422deec4cd9356(l, lid0, t0, x0, x3);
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

/// `delta_sort_from`.
#[inline(never)]
pub(super) unsafe fn i2f55bcabb67d7702(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `consolidate_stats_items_n`.
#[inline(never)]
pub(super) unsafe fn i2f8458dfa60b24d4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t17 = i5b6da504ba9f24fe(l, lid0, t14, x8, t16);
		let t18: [uint32x4_t; 8];
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(36));
				let t23 = iaa1c5ac16ab33bdf(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i6e6b453e20e54496(l, lid0, t14, (t17.as_ptr() as *const u8), 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `rr_extra`.
#[inline(always)]
pub(super) unsafe fn i2fbcb23ccdec153b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4e95620788e18839(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	res = cne_r(t2, t3);
	return res;
}

/// `merge_ranks_items_n`.
#[inline(never)]
pub(super) unsafe fn i304b9f6f8ca5b381(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = add64(t17, splat64(20u64));
		let t19 = lda_u32(t18, t14);
		let t20 = i8f5c2dc3a8947b95(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t21 = i2c2ad28c3ac66fa3(l, lid0, t14, t19, t20);
		let t22 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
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

/// `merge_sketch_inner`.
#[inline(never)]
pub(super) unsafe fn i30d992d248f64bc1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	icff7d61a757fa532(l, lid0, (t16.as_ptr() as *const u8), 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `order_fences_items_inner`.
#[inline(never)]
pub(super) unsafe fn i31324ed58c5fc4f8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ib6390841013d91ed(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i31500248dace010b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = i7eaa9147392598ad(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `clif_f16_end_stated`.
#[inline(always)]
pub(super) unsafe fn i315d5ceef27a5508(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ie0b151389bea2a32(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i6e3fb49af8f703a8(l, lid0, live, x0, &mut (*x1), x2);
	res = add_r(t0, t1);
	return res;
}

/// `order_passes_again_inner`.
#[inline(never)]
pub(super) unsafe fn i3160974c1dd1c5fe(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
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
			let mut t4 = live;
			loop {
				// Lanes part: each its own rounds.
				let t5 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t4 = and_r(t4, t5);
				if !(any(&t4)) { break; }
				let mut t6 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t7: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
				if !t7 {
					t7 = i1cf5822ae9a62d6d(l, lid0, t4, x9);
				}
				if t7 {
					ib0c3144fc9ed2ef8(l, lid0, t4, x8, x3, t1);
					t6 = orr_r(t6, t4);
				}
				let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t4[r], live[r]), t6[r]));
				if any(&t8) {
					let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = i5735b18103dc07f0(l, lid0, t4, arg0, t9, t10, x3, t11, t12);
					let mut t13 = [Z; 8];
					let t14 = and_r(t4, x10);
					let t15 = bic_r(t4, x10);
					{
						let t16 = splat(1u32);
						t13 = bsl_r(t14, t16, t13);
					}
					{
						t13 = bsl_r(t15, t1, t13);
					}
					let t17 = bits(&t4);
					if t17 != 0 {
					    let j = 31 - t17.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t13)[j]);
					}
					let t18 = and_r(x10, t4);
					if any(&t18) {
						if any(&t4) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t19 = [Z; 8];
					let t20 = and_r(t4, x10);
					let t21 = bic_r(t4, x10);
					if any(&t20) {
						let t22: [uint32x4_t; 8];
						let t23 = bits(&t20);
						if t23.count_ones() <= 2 {
							let mut t24 = [0u32; 32];
							let mut t25 = t23;
							while t25 != 0 {
								let j = t25.trailing_zeros() as usize;
								t25 &= t25 - 1;
								let t26: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t28: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t29: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t30 = ide9c9363c1b90fd5(l, lid0, splat(u32::MAX), arg0, t26, t27, x3, t28, t29);
								t24[j] = vgetq_lane_u32::<0>(t30[0]);
							}
							t22 = regs8(t24);
						} else {
							let t31: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t33: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t34: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t22 = ide9c9363c1b90fd5(l, lid0, t20, arg0, t31, t32, x3, t33, t34);
						}
						t19 = bsl_r(t20, t22, t19);
					}
					{
						t19 = bsl_r(t21, t1, t19);
					}
					ib0c3144fc9ed2ef8(l, lid0, t4, x8, x3, t19);
				}
				let t35 = and_r(t4, live);
				let t36 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `k_arity`.
#[inline(never)]
pub(super) unsafe fn i31b1213b5ff1af03(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> [uint32x4_t; 8] {
	let mut x1 = [[0u8; 32]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
	let t1 = splat(3u32);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 32));
	let t4 = splat(6u32);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 32));
	let t6 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t6[j] as usize * 32));
	let t7 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t7[j] as usize * 32));
	let t8 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 32));
	let t9 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t9[j] as usize * 32));
	let t10 = splat(2u32);
	let t11 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t11[j] as usize * 32));
	let t12 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t12[j] as usize * 32));
	let t13 = ix_on(live, t2);
	res = ld_u32(((x1.as_mut_ptr() as *const u8)).wrapping_add(((((x0) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t13, 32);
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
pub(super) unsafe fn i32125ed8fef2fe2f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
pub(super) unsafe fn i332228072c1af934(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i96013961d338e66c(l, lid0, live, x0, x1, x2);
	res = i4739ec65ac1b3af8(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `blk`.
#[inline(always)]
pub(super) unsafe fn i335cdf2d5e145d93(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i347afbd61010218f(l, lid0, live, x0, x1);
	let t1 = add64(t0, splat64(16u64));
	res = lda_u64(t1, live);
	return res;
}

/// `parts_rel`.
#[inline(always)]
pub(super) unsafe fn i336ea059f4954a88(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(344u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `ord_a0`.
#[inline(never)]
pub(super) unsafe fn i3473e545efdb0029(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((92u64) as usize) as *const u8, t1, 128);
	let t3 = i9955f07181bb42fb(l, lid0, live, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32)));
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32((x0b).wrapping_add((104u64) as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32((x0b).wrapping_add((116u64) as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `desc_row`.
#[inline(never)]
pub(super) unsafe fn i347afbd61010218f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [[Z; 16]; 5];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		// Rounds of one condition: every lane goes on.
		let t5 = lt64(x4, x5);
		let t6 = and_r(t5, live);
		if !(any(&t6)) { break; }
		let t7 = add64(x4, x5);
		let t8 = splat(2u32);
		let (mut t9xl, mut t9xh, mut t9yl, mut t9yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t9xl.as_mut_ptr().add(0), t7[0]); vst1q_u32(t9xh.as_mut_ptr().add(0), t7[8]); vst1q_u32(t9yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t9yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(4), t7[1]); vst1q_u32(t9xh.as_mut_ptr().add(4), t7[9]); vst1q_u32(t9yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t9yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(8), t7[2]); vst1q_u32(t9xh.as_mut_ptr().add(8), t7[10]); vst1q_u32(t9yl.as_mut_ptr().add(8), t8[2]); vst1q_u32(t9yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(12), t7[3]); vst1q_u32(t9xh.as_mut_ptr().add(12), t7[11]); vst1q_u32(t9yl.as_mut_ptr().add(12), t8[3]); vst1q_u32(t9yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(16), t7[4]); vst1q_u32(t9xh.as_mut_ptr().add(16), t7[12]); vst1q_u32(t9yl.as_mut_ptr().add(16), t8[4]); vst1q_u32(t9yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(20), t7[5]); vst1q_u32(t9xh.as_mut_ptr().add(20), t7[13]); vst1q_u32(t9yl.as_mut_ptr().add(20), t8[5]); vst1q_u32(t9yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(24), t7[6]); vst1q_u32(t9xh.as_mut_ptr().add(24), t7[14]); vst1q_u32(t9yl.as_mut_ptr().add(24), t8[6]); vst1q_u32(t9yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(28), t7[7]); vst1q_u32(t9xh.as_mut_ptr().add(28), t7[15]); vst1q_u32(t9yl.as_mut_ptr().add(28), t8[7]); vst1q_u32(t9yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t9xh[j] as u64) << 32 | t9xl[j] as u64) as u64).checked_div(((t9yh[j] as u64) << 32 | t9yl[j] as u64) as u64).unwrap_or(0) as u64; t9xl[j] = q as u32; t9xh[j] = (q >> 32) as u32; }
		let t10: [uint32x4_t; 8] = [vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4)), vld1q_u32(t9xl.as_ptr().add(8)), vld1q_u32(t9xl.as_ptr().add(12)), vld1q_u32(t9xl.as_ptr().add(16)), vld1q_u32(t9xl.as_ptr().add(20)), vld1q_u32(t9xl.as_ptr().add(24)), vld1q_u32(t9xl.as_ptr().add(28))];
		let t11: [uint32x4_t; 8] = [vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4)), vld1q_u32(t9xh.as_ptr().add(8)), vld1q_u32(t9xh.as_ptr().add(12)), vld1q_u32(t9xh.as_ptr().add(16)), vld1q_u32(t9xh.as_ptr().add(20)), vld1q_u32(t9xh.as_ptr().add(24)), vld1q_u32(t9xh.as_ptr().add(28))];
		x6 = cat_w(t10, t11);
		let t12 = mul64(x6, splat64(32u64));
		let t13 = add64(x3, t12);
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = and_r(t15, live);
		if any(&t16) {
			x4 = add64(x6, splat64(1u64));
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = mul64(x4, splat64(32u64));
	let t19 = add64(x3, t18);
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = and_r(t17, t21);
	let mut t23 = [Z; 16];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		let t26 = mul64(x4, splat64(32u64));
		let t27 = add64(x3, t26);
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i35994010f9e71581(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x4);
		let t1 = clt_r(t0, x1);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = add64(x2, splat64((((x4) as u64)).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, live);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = shl64(cat_w(t5, [Z; 8]), (((((16u32).wrapping_mul(x4)) as u64)) as u32));
		x3 = orr_r(x3, t6);
		let t7 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t8: [uint32x4_t; 8] = lo(x1);
	let t9 = shl64(cat_w(t8, [Z; 8]), ((40u64) as u32));
	let t10: [uint32x4_t; 8] = lo(x0);
	let t11 = eor_r(cat_w(t10, [Z; 8]), t9);
	x5 = mul64(t11, splat64(11400714819323198485u64));
	let t12 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t12);
	let t13 = shr64(x5, ((29u64) as u32));
	x5 = eor_r(x5, t13);
	let t14 = shr64(x5, ((32u64) as u32));
	res = lo(t14);
	return res;
}

/// `order_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn i35d8f04f0974ab90(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i5ea1d323eb7e8a4c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_f16_parent_step`.
#[inline(never)]
pub(super) unsafe fn i36353e2330ddaa7d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = sub_r(x2, t4);
		x4 = i2bdece6ee0a799c1(l, lid0, live, x0, x1, x3);
		let t5 = and_r(lo(x4), t4);
		let t6 = eq64(cat_w(t5, [Z; 8]), splat64(0u64));
		let t7 = and_r(live, t6);
		{
			let t8 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t7, t8, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t9 = shr64(x4, ((2u64) as u32));
			x5 = lo(t9);
			let t10 = sub_r(x5, t4);
			let t11 = cge_r(t10, x2);
			let t12 = and_r(live, t11);
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = bic_r(live, t12);
			}
			if any(&live) {
				x6 = sub_r(x2, x5);
				let t14 = splat(2u32);
				let t15 = and_r(lo(x4), t14);
				let t16 = ne64(cat_w(t15, [Z; 8]), splat64(0u64));
				let t17 = and_r(live, t16);
				{
					let t18 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t17, t18, res);
					live = bic_r(live, t17);
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = and_r(live, t19);
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = bic_r(live, t20);
					}
					if any(&live) {
						let t22: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t23 = splat((t22) as u32);
						let t24 = splat(((t22) >> 32) as u32);
						let t25 = orr_r(t23, x6);
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `intern_scan_items_n`.
#[inline(always)]
pub(super) unsafe fn i372386069404e716(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_start`.
#[inline(always)]
pub(super) unsafe fn i37fe9192d745a96a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	res = lda_u32(t0, live);
	return res;
}

/// `digest_before`.
#[inline(never)]
pub(super) unsafe fn i386a19db01338b27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = i8f5c2dc3a8947b95(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = and_r(live, t0);
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8 = add_r(x3, t7);
		let t9 = splat(1u32);
		let t10 = sub_r(t8, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6)));
		let t12 = splat(8u32);
		let t13 = mul_r(t12, t11);
		let t14 = add_r(t6, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t4, cat_w(t15, [Z; 8]));
		let t17 = lda_u64(t16, t1);
		res = bsl_w(t1, t17, res);
		live = bic_r(live, t1);
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t21, 40);
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6)));
		let t24 = splat(8u32);
		let t25 = mul_r(t24, t23);
		let t26 = add_r(t22, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t20, cat_w(t27, [Z; 8]));
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t32, 40);
		let t34 = mul_r(t24, x2);
		let t35 = add_r(t33, t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37 = add64(t31, cat_w(t36, [Z; 8]));
		let t38 = lda_u64(t37, live);
		let t39 = add64(t29, t38);
		res = bsl_w(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_seal_inner`.
#[inline(never)]
pub(super) unsafe fn i38d32f983f1f286a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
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
		let t21 = i1a6450ccb336631b(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t22 = mvn_r(t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			i4b28e1ec67e4c135(l, lid0, t23, (t10.as_ptr() as *const u8), 0u32, x12);
		}
		let t24 = splat64(0u64);
		iec32ba20d202fa3e(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x12, t24);
	}
}

/// `sk_bucket`.
#[inline(always)]
pub(super) unsafe fn i38d9e425a9a89bac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = shr64(x0, ((8u64) as u32));
	let t1 = splat(255u32);
	res = and_r(lo(t0), t1);
	return res;
}

/// `cand_id`.
#[inline(never)]
pub(super) unsafe fn i38eed6c52917b556(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, mut x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: bool = (x1.wrapping_add(20u64 as usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [[Z; 8]; 5];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat((a1).wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(a2);
		let t4 = add_r(t3, x2);
		res = bsl_r(t2, t4, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t5 = splat((a1).wrapping_sub(a2));
		x2 = sub_r(x2, t5);
		x3 = splat(a3);
		let mut t6 = live;
		loop {
			// Lanes part: each its own rounds.
			let t7 = splat(a4);
			let t8 = cne_r(x3, t7);
			let t9 = splat(4294967295u32);
			let t10 = cne_r(x3, t9);
			let t11 = and_r(t8, t10);
			t6 = and_r(t6, t11);
			if !(any(&t6)) { break; }
			let t12 = splat64(((arg0) as usize as u64));
			let t13 = if8422deec4cd9356(l, lid0, t6, t12, x3);
			let t14 = iota(0u32);
			let t15 = ix_on(t6, t14);
			x4_16 = ld_u64((t13.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
			let t16 = addrs_w(x4_16, t6);
			let t17 = ix_on(t6, t14);
			x4_40 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
			x5 = i37fe9192d745a96a(l, lid0, t6, x4_16);
			let t18 = ic9090804ad4f297b(l, lid0, t6, x4_16);
			x6 = sub_r(t18, x5);
			let t19 = clt_r(x2, x6);
			let t20 = and_r(t6, t19);
			if any(&t20) {
				let t21 = add_r(x5, x2);
				let t22 = splat(1u32);
				let t23 = i29bf871469ed5a6c(l, lid0, t20, x4_16, t21, t22);
				x7 = lo(t23);
				let t24 = splat(a2);
				let t25 = clt_r(x7, t24);
				let mut t26 = [Z; 8];
				let t27 = and_r(t20, t25);
				let t28 = bic_r(t20, t25);
				{
					t26 = bsl_r(t27, x7, t26);
				}
				{
					t26 = bsl_r(t28, t9, t26);
				}
				res = bsl_r(t20, t26, res);
				live = bic_r(live, t20);
			}
			let t29 = and_r(t6, live);
			if any(&t29) {
				x2 = sub_r(x2, x6);
				x3 = x4_40;
			}
			let t30 = and_r(t6, live);
			t6 = and_r(t6, live);
		}
		if any(&live) {
			let t31 = splat(4294967295u32);
			res = bsl_r(live, t31, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `k0_total`.
#[inline(never)]
pub(super) unsafe fn i394eac75ede6698c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(400u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	res = lda_u32(t5, live);
	return res;
}

/// `ukl_atomic_max`.
#[inline(always)]
pub(super) unsafe fn i39c513c2370af15b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5_x0: *const u8, x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z));
	let t1 = vmaxvq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `clif_rel_key_mix`.
#[inline(never)]
pub(super) unsafe fn i3a185f5d84a3618b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = eor_r(x5, x6);
	x8 = mul64(x7, splat64(11400714819323198485u64));
	x9 = shr64(x8, ((29u64) as u32));
	x10 = eor_r(x8, x9);
	res = x10;
	return res;
}

/// `cands_of`.
#[inline(never)]
pub(super) unsafe fn i3a27f8f2f7e794a1(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [[u8; 24]; 32] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20, mut x5_40] = [[Z; 8]; 5];
	let mut x5_16 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i5a9509c751126ca6(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i5a9509c751126ca6(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = splat(a1);
	x4 = [Z; 8];
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x3, t0);
		let t2 = splat(a0);
		let t3 = cne_r(x3, t2);
		let t4 = and_r(t1, t3);
		if !(any(&t4)) { break; }
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = if8422deec4cd9356(l, lid0, splat(u32::MAX), t5, x3);
		let t7 = iota(0u32);
		x5_16 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 64);
		let t8 = addrs_w(x5_16, splat(u32::MAX));
		x5_40 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t9 = ic9090804ad4f297b(l, lid0, splat(u32::MAX), x5_16);
		let t10 = i37fe9192d745a96a(l, lid0, splat(u32::MAX), x5_16);
		let t11 = sub_r(t9, t10);
		x4 = add_r(x4, t11);
		x3 = x5_40;
	}
	let t12 = splat(a0);
	let t13 = cne_r(x3, t12);
	x2_20 = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if ((a0) == (4294967295u32)) { u32::MAX } else { 0 }), t13[r]));
	let mut t14 = [Z; 8];
	let t15 = mvn_r(x2_20);
	{
		let t16: u32;
		if ((x2_8) > (x2_12)) {
			t16 = x2_8;
		} else {
			t16 = x2_12;
		}
		let t17 = splat(t16);
		t14 = bsl_r(x2_20, t17, t14);
	}
	{
		let t18 = splat((x2_12).wrapping_sub(x2_8));
		let t19 = add_r(t18, x4);
		t14 = bsl_r(t15, t19, t14);
	}
	x2_16 = t14;
	let mut t20 = [[0u8; 24]; 32];
	let t21 = words8(x2_16);
	let t22 = words8(x2_20);
	for j in 0..32 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t20[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(20) as *mut bool).write_unaligned((t22[j] != 0)); (t20[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t20[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..32 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn i3a7ad2401083f005(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	x8 = i97468fdabc6304b3(l, lid0, live, arg5, x2, x7, t5);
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

/// `due_to_merge`.
#[inline(never)]
pub(super) unsafe fn i3ad43e02cbfd80dc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x5 = [Z; 8];
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = x2;
	x4 = splat64(1u64);
	x5 = x1;
	let mut t0 = live;
	let mut t1 = [Z; 8];
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x5, t2);
		t0 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r]));
		if !(any(&t0)) { break; }
		x6 = if7427150a26a82ee(l, lid0, t0, x0, x5);
		let t4 = addrs_w(x6, t0);
		let t5 = add64(x6, splat64(360u64));
		let t6: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((360u64) as u64 as usize));
		let t7 = ldj_u32(|j| (t6[j] as *const u8) as *const u8);
		let t8 = add64(x6, splat64(364u64));
		let t9: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((364u64) as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: [uint32x4_t; 8] = lo(t7);
		let t12: [uint32x4_t; 8] = lo(t10);
		x7 = add64(cat_w(t11, [Z; 8]), cat_w(t12, [Z; 8]));
		let t13 = mul64(splat64(2u64), x3);
		let t14 = ge64(x7, t13);
		let t15 = and_r(t0, t14);
		if any(&t15) {
			t1 = orr_r(t1, t15);
		}
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
		if any(&t16) {
			x3 = add64(x3, x7);
			let t17 = add64(x4, splat64(1u64));
			let t18 = x4;
			x4 = bsl_w(t16, t17, x4);
			let t19 = i6521578ba54439a8(l, lid0, t16, x0, x5);
			let t20 = iota(0u32);
			let t21 = ix_on(t16, t20);
			x5 = ld_u32(((t19.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t21, 64);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
	}
	res = x4;
	return res;
}

