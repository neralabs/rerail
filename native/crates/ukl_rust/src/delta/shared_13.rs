//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `order_open_inner`.
#[inline(never)]
pub(super) unsafe fn id09aad6079582121(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 128]; 32];
	let mut x8: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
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
		let t10 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
		let t11 = words8(live);
		for j in 0..32 { if t11[j] != 0 { core::ptr::copy(((t10.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 128); } }
		let t12 = splat64(((arg0) as usize as u64));
		let t13 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t12, t13);
		let t14 = addrs_w(x11, live);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *const u8, t16, 128);
		let t18 = ix_on(live, t15);
		let t19 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t18, 128);
		let t20 = splat(4u32);
		let t21 = mul_r(t20, t19);
		let t22 = add_r(t17, t21);
		let t23 = i161a2983fb23b35a(l, lid0, live, x11);
		let t24 = add_r(t22, t23);
		let t25 = cat_w(lo(t24), [Z; 8]);
		let t26 = i877373b799177294(l, lid0, live, arg5, 1u32, t25);
		let t27 = mvn_r(t26);
		let t28 = and_r(live, t27);
		{
			live = bic_r(live, t28);
		}
		if any(&live) {
			i67b4a3493b17f59b(l, lid0, live, x11);
			let t29 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
			let t30 = words8(live);
			for j in 0..32 { if t30[j] != 0 { core::ptr::copy(((t29.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 128); } }
			let t31 = ix_on(live, t15);
			let t32 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *const u8, t31, 128);
			let t33 = ix_on(live, t15);
			let t34 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t33, 128);
			let t35: [uint32x4_t; 8] = lo(t34);
			let t36 = add64(x11, cat_w(t35, [Z; 8]));
			sta_u32(t36, live, t32);
			let t37 = ix_on(live, t15);
			let t38 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *const u8, t37, 128);
			let t39 = ix_on(live, t15);
			let t40 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t39, 128);
			let t41 = add_r(t40, t20);
			let t42: [uint32x4_t; 8] = lo(t41);
			let t43 = add64(x11, cat_w(t42, [Z; 8]));
			sta_u32(t43, live, t38);
			x12 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x12) < (4u32))) { break; }
				let t44 = ix_on(live, t15);
				let t45 = ld_u32((((x10.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x12) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t44, 128);
				let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(65535)));
				let t47 = ix_on(live, t15);
				let t48 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t47, 128);
				let t49: [uint32x4_t; 8] = lo(t48);
				let t50 = add64(x11, cat_w(t49, [Z; 8]));
				let t51 = add64(t50, splat64(8u64));
				let t52 = add64(t51, splat64((((2u32).wrapping_mul(x12)) as u64)));
				sta_u16(t52, live, t46);
				let t53 = x12;
				x12 = (x12).wrapping_add(1u32);
			}
			let t54 = ix_on(live, t15);
			let t55 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t54, 128);
			let t56 = ix_on(live, t15);
			let t57 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t56, 128);
			let t58 = splat(24u32);
			let t59 = add_r(t57, t58);
			let t60: [uint32x4_t; 8] = lo(t59);
			let t61 = add64(x11, cat_w(t60, [Z; 8]));
			sta_u32(t61, live, t55);
			let t62 = ix_on(live, t15);
			let t63 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t62, 128);
			let t64 = ix_on(live, t15);
			let t65 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t64, 128);
			let t66 = splat(28u32);
			let t67 = add_r(t65, t66);
			let t68: [uint32x4_t; 8] = lo(t67);
			let t69 = add64(x11, cat_w(t68, [Z; 8]));
			sta_u32(t69, live, t63);
			let t70 = ix_on(live, t15);
			let t71 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t70, 128);
			ifb4a740fdafe1cce(l, lid0, live, x11, t71);
		}
	}
}

/// `own_same`.
#[inline(never)]
pub(super) unsafe fn id2eeee0fca0c589a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x6);
		let t2 = clt_r(t1, x5);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x4, splat64((((x6) as u64)).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, t0);
		let t5 = i2071c6c855083c3a(l, lid0, t0, x0, x1, x2, t4);
		let t6 = add64(x4, splat64((((x6) as u64)).wrapping_mul(4u64)));
		let t7 = lda_u32(t6, t0);
		let t8 = i2071c6c855083c3a(l, lid0, t0, x0, x1, x3, t7);
		let t9 = ne64(t5, t8);
		let t10 = and_r(t0, t9);
		{
			let t11 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t0, live);
		let t13 = x6;
		x6 = (x6).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t14 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_slot`.
#[inline(always)]
pub(super) unsafe fn id39cca0e7166dc82(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i7333baa1428770ba(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
pub(super) unsafe fn id495752ca59917b2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = iec1effbfcc6bf521(l, lid0, live, x0, &mut (*x1), x2);
	res = i76a9ceec66b9474e(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `sk_register`.
#[inline(never)]
pub(super) unsafe fn id5cafa0bdca3ec4a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x2) > (0u32)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = add64(x0, splat64(51536u64));
		let t3 = splat(32u32);
		let t4 = mul_r(x1, t3);
		let t5 = splat(x2);
		let t6 = add_r(t4, t5);
		let t7 = splat(1u32);
		let t8 = sub_r(t6, t7);
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t8[r]));
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t8[r]));
		let t11 = cat_w(t9, t10);
		let t12 = add64(t2, t11);
		let t13 = lda_u32(t12, t0);
		let t14 = [Z; 8];
		let t15 = cgt_r(t13, t14);
		let t16 = and_r(t15, t0);
		if any(&t16) {
			let t17 = splat(((((x2) as u8)) as u32));
			res = bsl_r(t0, t17, res);
			live = bic_r(live, t0);
		}
		let t18 = and_r(t0, live);
		let t19 = x2;
		x2 = (x2).wrapping_sub(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t20 = splat(((0u8) as u32));
		res = bsl_r(live, t20, res);
		return res;
	}
	res
}

/// `shape_ix_key`.
#[inline(never)]
pub(super) unsafe fn id6c2bbc0cacd21a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = (64u32).wrapping_add((x1).wrapping_mul(16u32));
	let t0 = add64(x0, splat64((((x3).wrapping_add(4u32)) as u64)));
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		let t3 = and_r(t2, live);
		if !(any(&t3)) { break; }
		let t4 = add64(x0, splat64(((((x3).wrapping_add(8u32)).wrapping_add(x5)) as u64)));
		let t5 = lda_u8(t4, live);
		let t6 = add64(x2, splat64((((x5) as u64)).wrapping_mul(4u64)));
		sta_u32(t6, live, t5);
		let t7 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `phase_scan`.
#[inline(never)]
pub(super) unsafe fn id6e395da864ccb39(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let t0 = iota(x0i);
	let t1 = ld_u64(x0b as *const u8, t0, 64);
	let t2 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t0, 64);
	let t3 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t0, 64);
	x4 = i766ea6f109a590d2(l, lid0, t1, t2, t3, x1, x2, arg8);
	let t4 = ld_u64(x0b as *const u8, t0, 64);
	let t5 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t0, 64);
	let t6 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t0, 64);
	x5 = i766ea6f109a590d2(l, lid0, t4, t5, t6, x1, x2, arg8);
	if (((x1) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t7 = iota(x1);
		let t8 = [Z; 8];
		let t9 = cne_r(t7, t8);
		let t10 = and_r(live, t9);
		{
			live = bic_r(live, t10);
		}
		if any(&live) {
			let t11 = ix_on(live, t0);
			let t12 = ld_u64(x0b as *const u8, t11, 64);
			let t13 = ix_on(live, t0);
			let t14 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t13, 64);
			let t15 = ix_on(live, t0);
			let t16 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t15, 64);
			let t17 = splat(4u32);
			let t18 = mul_r(t17, t16);
			let t19 = add_r(t14, t18);
			let t20: [uint32x4_t; 8] = lo(t19);
			let t21 = add64(t12, cat_w(t20, [Z; 8]));
			sta_u32(t21, live, x4);
			let t22 = ix_on(live, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 64);
			let t24 = ix_on(live, t0);
			let t25 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t24, 64);
			let t26 = ix_on(live, t0);
			let t27 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t26, 64);
			let t28 = mul_r(t17, t27);
			let t29 = add_r(t25, t28);
			let t30: [uint32x4_t; 8] = lo(t29);
			let t31 = add64(t23, cat_w(t30, [Z; 8]));
			sta_u32(t31, live, x5);
			let t32 = ix_on(live, t0);
			let t33 = ld_u64(x0b as *const u8, t32, 64);
			let t34 = add64(t33, splat64(0u64));
			sta_u32(t34, live, x4);
			let t35 = ix_on(live, t0);
			let t36 = ld_u64(x0b as *const u8, t35, 64);
			let t37 = add64(t36, splat64(4u64));
			sta_u32(t37, live, x5);
			let t38 = ix_on(live, t0);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(live, t0);
			let t41 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t40, 64);
			let t42 = mul_r(t17, x4);
			let t43 = add_r(t41, t42);
			let t44: [uint32x4_t; 8] = lo(t43);
			let t45 = add64(t39, cat_w(t44, [Z; 8]));
			sta_u32(t45, live, x5);
		}
	}
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn id7172a02866461d0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		let t10 = i6e62020662508cc3(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn id73a9f013be4168e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x10 = [Z; 8];
	let [mut x7, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i725dada1710a1346(l, lid0, live, x0, 0u32);
	let t0 = i725dada1710a1346(l, lid0, live, x0, 32u32);
	x4 = (x3).wrapping_add(t0);
	x5 = i725dada1710a1346(l, lid0, live, x0, 48u32);
	x6 = i0f08257cb9130a5f(l, lid0, live, x0, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, splat64(x5));
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		let t3 = mul64(splat64(8u64), x8);
		let t4 = add64(splat64(x6), t3);
		let t5 = cat_w(t1, t1);
		let t6 = and_r(t4, t5);
		let t7 = add64(splat64(((a0) as usize as u64)), t6);
		x9 = lda_u64(t7, t1);
		let t8 = eq64(x9, splat64(0u64));
		let t9 = and_r(t1, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t1, live);
		if any(&t11) {
			let t12: [uint32x4_t; 8] = lo(x9);
			let t13 = splat(1u32);
			x10 = sub_r(t12, t13);
			let t14 = and_r(x9, splat64(18446744069414584320u64));
			let t15 = eq64(t14, x7);
			let t16: [uint32x4_t; 8] = lo(x10);
			let t17 = ge64(cat_w(t16, [Z; 8]), splat64(x3));
			let t18 = and_r(t15, t17);
			let t19: [uint32x4_t; 8] = lo(x10);
			let t20 = lt64(cat_w(t19, [Z; 8]), splat64(x4));
			let t21 = and_r(t18, t20);
			let t22 = and_r(t11, t21);
			let mut t23: [uint32x4_t; 8] = t21;
			if any(&t22) {
				let t24: [uint32x4_t; 8] = lo(x10);
				let t25 = sub64(cat_w(t24, [Z; 8]), splat64(x3));
				let t26 = i24022a8e87342935(l, lid0, t22, x0, t25, x1);
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = and_r(t11, t23);
			{
				res = bsl_r(t27, x10, res);
				live = bic_r(live, t27);
			}
		}
		let t28 = and_r(t1, live);
		let t29 = add64(x8, splat64(1u64));
		x8 = and_r(t29, splat64(x5));
		t1 = and_r(t1, live);
	}
	res
}

/// `merge_open_items_n`.
#[inline(always)]
pub(super) unsafe fn id73eaf83dc76e5ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
pub(super) unsafe fn id8bec8fd8f07f0b1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i107bf8d4a6a77064(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `runs_set`.
#[inline(never)]
pub(super) unsafe fn id90aa6635912d5e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64((((472u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
	x4 = lda_u64(t0, live);
	let t1 = add64(x0, splat64((((376u32).wrapping_add(x2)) as u64)));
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
pub(super) unsafe fn id981690da1e34cff(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	x9 = i592d7ecea208dedb(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `rr_field`.
#[inline(always)]
pub(super) unsafe fn id9880f17ee619070(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6d7e42dec22524fa(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!(2147483648u32));
	let t2 = and_r(t0, t1);
	res = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	return res;
}

/// `layer_part_rows`.
#[inline(never)]
pub(super) unsafe fn id9b66d3adb80867a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 8]; 32] {
	let [mut x3, mut x2_0, mut x2_4] = [[Z; 8]; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	x2_0 = t0;
	x2_4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t2, 4160);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t3, 4160);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t4, 4160);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = and_r(t7, live);
	if any(&t8) {
		let mut t9 = [[0u8; 8]; 32];
		let t10 = words8(x2_0);
		let t11 = words8(x2_4);
		for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		for j in 0..32 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = ic77ca99ea6de7a9e(l, lid0, live, x0b, x0i, x1);
	let t12 = ceq_r(x3, t6);
	let t13 = and_r(live, t12);
	if any(&t13) {
		x2_4 = bsl_r(t13, x2_0, x2_4);
		let mut t14 = [[0u8; 8]; 32];
		let t15 = words8(x2_0);
		let t16 = words8(x2_4);
		for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t15[j]); (t14[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words8(t13);
		for j in 0..32 { if t17[j] != 0 { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = bic_r(live, t13);
	}
	if any(&live) {
		let t18 = ix_on(live, t1);
		let t19 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t18, 4160);
		let t20 = ix_on(live, t1);
		let t21 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t20, 4160);
		let t22 = splat(4u32);
		let t23 = i29bf871469ed5a6c(l, lid0, live, t21, x3, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		x2_0 = add_r(t19, t24);
		let t25 = ix_on(live, t1);
		let t26 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t25, 4160);
		let t27 = splat(2u32);
		let t28 = i29bf871469ed5a6c(l, lid0, live, t26, x3, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		x2_4 = add_r(x2_0, t29);
		let mut t30 = [[0u8; 8]; 32];
		let t31 = words8(x2_0);
		let t32 = words8(x2_4);
		for j in 0..32 { (t30[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t31[j]); (t30[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t32[j]); }
		let t33 = words8(live);
		for j in 0..32 { if t33[j] != 0 { res[j] = (((t30.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = bic_r(live, live);
	}
	res
}

/// `gone_rel`.
#[inline(always)]
pub(super) unsafe fn id9cd7abb8bfde04c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(352u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `consolidate_ranks_items_n`.
#[inline(never)]
pub(super) unsafe fn ida7d2b080f7e5a9f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn idb392bc0180d2df3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	if06e3cdc13152cc3(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i29bf871469ed5a6c(l, lid0, live, t4, x1, x2);
	return res;
}

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn idb9d60b620bcb90c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	x9 = i42b30cd954848b5f(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `scan_item`.
#[inline(never)]
pub(super) unsafe fn idbc4e48a69336eac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], mut x3: [uint32x4_t; 8]) -> [[u8; 32]; 32] {
	let mut x11 = [[0u8; 56]; 32];
	let mut x4_26: u16 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [[Z; 8]; 15];
	let mut live = k;
	let mut res: [[u8; 32]; 32] = [[0u8; 32]; 32];
	if !any(&live) { return res; }
	x4_24 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	x4_25 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1 = clt_r(x3, x2);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let t3 = add64(x0, splat64(24u64));
		let t4 = lda_u64(t3, t2);
		let t5 = i42c2ba695c96a8c0(l, lid0, t2, t4, x3);
		let t6 = iota(0u32);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		x4_0 = bsl_r(t2, t8, x4_0);
		let t9 = ix_on(t2, t6);
		let t10 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t9, 24);
		x4_4 = bsl_r(t2, t10, x4_4);
		let t11 = ix_on(t2, t6);
		let t12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t11, 24);
		x4_8 = bsl_r(t2, t12, x4_8);
		let t13 = ix_on(t2, t6);
		let t14 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t13, 24);
		x4_12 = bsl_r(t2, t14, x4_12);
		let t15 = ix_on(t2, t6);
		let t16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 24);
		x4_16 = bsl_r(t2, t16, x4_16);
		let t17 = ix_on(t2, t6);
		let t18 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t17, 24);
		x4_20 = bsl_r(t2, t18, x4_20);
		let mut t19 = [[0u8; 32]; 32];
		let t20 = words8(x4_0);
		let t21 = words8(x4_4);
		let t22 = words8(x4_8);
		let t23 = words8(x4_12);
		let t24 = words8(x4_16);
		let t25 = words8(x4_20);
		let t26 = words8(x4_24);
		let t27 = words8(x4_25);
		let t28 = words8(x4_28);
		for j in 0..32 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t26[j] != 0)); (t19[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t27[j] != 0)); (t19[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words8(t2);
		for j in 0..32 { if t29[j] != 0 { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = bic_r(live, t2);
	}
	if any(&live) {
		x3 = sub_r(x3, x2);
		let t30 = add64(x1, splat64(344u64));
		x5 = lda_u32(t30, live);
		let t31 = add64(x1, splat64(348u64));
		x6 = lda_u32(t31, live);
		let t32 = [Z; 8];
		let t33 = ceq_r(x3, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			let t35 = splat(488u32);
			let t36 = add_r(t35, x5);
			let t37 = i1556cbaea1f1b6d9(l, lid0, t34, x1, t35, t36);
			let t38 = iota(0u32);
			let t39 = ix_on(t34, t38);
			let t40 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t39, 24);
			x4_0 = bsl_r(t34, t40, x4_0);
			let t41 = ix_on(t34, t38);
			let t42 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 24);
			x4_4 = bsl_r(t34, t42, x4_4);
			let t43 = ix_on(t34, t38);
			let t44 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(8) as *const u8, t43, 24);
			x4_8 = bsl_r(t34, t44, x4_8);
			let t45 = ix_on(t34, t38);
			let t46 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(12) as *const u8, t45, 24);
			x4_12 = bsl_r(t34, t46, x4_12);
			let t47 = ix_on(t34, t38);
			let t48 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(16) as *const u8, t47, 24);
			x4_16 = bsl_r(t34, t48, x4_16);
			let t49 = ix_on(t34, t38);
			let t50 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(20) as *const u8, t49, 24);
			x4_20 = bsl_r(t34, t50, x4_20);
			let t51 = splat(336u32);
			x4_28 = bsl_r(t34, t51, x4_28);
			let mut t52 = [[0u8; 32]; 32];
			let t53 = words8(x4_0);
			let t54 = words8(x4_4);
			let t55 = words8(x4_8);
			let t56 = words8(x4_12);
			let t57 = words8(x4_16);
			let t58 = words8(x4_20);
			let t59 = words8(x4_24);
			let t60 = words8(x4_25);
			let t61 = words8(x4_28);
			for j in 0..32 { (t52[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t53[j]); (t52[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t54[j]); (t52[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t55[j]); (t52[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t56[j]); (t52[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t57[j]); (t52[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t58[j]); (t52[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t59[j] != 0)); (t52[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t60[j] != 0)); (t52[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t52[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t61[j]); }
			let t62 = words8(t34);
			for j in 0..32 { if t62[j] != 0 { res[j] = (((t52.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = bic_r(live, t34);
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64 = ceq_r(x3, t63);
			let t65 = and_r(live, t64);
			if any(&t65) {
				let t66 = splat(488u32);
				let t67 = add_r(t66, x5);
				let t68 = add_r(t66, x5);
				let t69 = add_r(t68, x6);
				let t70 = i1556cbaea1f1b6d9(l, lid0, t65, x1, t67, t69);
				let t71 = iota(0u32);
				let t72 = ix_on(t65, t71);
				let t73 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t72, 24);
				x4_0 = bsl_r(t65, t73, x4_0);
				let t74 = ix_on(t65, t71);
				let t75 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(4) as *const u8, t74, 24);
				x4_4 = bsl_r(t65, t75, x4_4);
				let t76 = ix_on(t65, t71);
				let t77 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(8) as *const u8, t76, 24);
				x4_8 = bsl_r(t65, t77, x4_8);
				let t78 = ix_on(t65, t71);
				let t79 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(12) as *const u8, t78, 24);
				x4_12 = bsl_r(t65, t79, x4_12);
				let t80 = ix_on(t65, t71);
				let t81 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(16) as *const u8, t80, 24);
				x4_16 = bsl_r(t65, t81, x4_16);
				let t82 = ix_on(t65, t71);
				let t83 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(20) as *const u8, t82, 24);
				x4_20 = bsl_r(t65, t83, x4_20);
				let t84 = splat(340u32);
				x4_28 = bsl_r(t65, t84, x4_28);
				let mut t85 = [[0u8; 32]; 32];
				let t86 = words8(x4_0);
				let t87 = words8(x4_4);
				let t88 = words8(x4_8);
				let t89 = words8(x4_12);
				let t90 = words8(x4_16);
				let t91 = words8(x4_20);
				let t92 = words8(x4_24);
				let t93 = words8(x4_25);
				let t94 = words8(x4_28);
				for j in 0..32 { (t85[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t86[j]); (t85[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t87[j]); (t85[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t88[j]); (t85[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t89[j]); (t85[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t90[j]); (t85[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t91[j]); (t85[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t92[j] != 0)); (t85[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t93[j] != 0)); (t85[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t85[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
				let t95 = words8(t65);
				for j in 0..32 { if t95[j] != 0 { res[j] = (((t85.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = bic_r(live, t65);
			}
			if any(&live) {
				let t96 = splat(2u32);
				let t97 = sub_r(x3, t96);
				x7 = core::array::from_fn(|r| vshlq_u32(t97[r], vdupq_n_s32(-1)));
				let t98 = ibf22aa903e7bac76(l, lid0, live, x0, x7);
				x8 = lo(t98);
				let t99 = sub_r(x3, t96);
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t99[r], vdupq_n_u32(1u32)));
				let t101 = splat(4u32);
				let t102 = mul_r(t101, t100);
				let t103 = add_r(x8, t102);
				let t104: [uint32x4_t; 8] = lo(t103);
				let t105 = add64(x1, cat_w(t104, [Z; 8]));
				x9 = lda_u32(t105, live);
				let t106 = sub_r(x3, t96);
				let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t106[r], vdupq_n_u32(1u32)));
				x10 = ceq_r(t107, t63);
				let mut t108 = [Z; 8];
				let t109 = and_r(live, x10);
				let t110 = bic_r(live, x10);
				{
					t108 = bsl_r(t109, t101, t108);
				}
				{
					t108 = bsl_r(t110, t32, t108);
				}
				x4_28 = add_r(x8, t108);
				let mut t111 = [Z; 8];
				let t112 = and_r(live, x10);
				let t113 = bic_r(live, x10);
				{
					let t114 = ceq_r(x9, t0);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r]));
					t111 = bsl_r(t112, t115, t111);
				}
				{
					let t116 = ceq_r(x9, t0);
					let t117 = splat(4294967294u32);
					let t118 = ceq_r(x9, t117);
					let t119 = orr_r(t116, t118);
					let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t119[r]));
					t111 = bsl_r(t113, t120, t111);
				}
				x4_24 = tst_r(t111, t111);
				let t121 = mvn_r(x4_24);
				let t122 = and_r(live, t121);
				if any(&t122) {
					let t123 = i1556cbaea1f1b6d9(l, lid0, t122, x1, t32, t32);
					let t124 = iota(0u32);
					let t125 = ix_on(t122, t124);
					let t126 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t125, 24);
					x4_0 = bsl_r(t122, t126, x4_0);
					let t127 = ix_on(t122, t124);
					let t128 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t127, 24);
					x4_4 = bsl_r(t122, t128, x4_4);
					let t129 = ix_on(t122, t124);
					let t130 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(8) as *const u8, t129, 24);
					x4_8 = bsl_r(t122, t130, x4_8);
					let t131 = ix_on(t122, t124);
					let t132 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(12) as *const u8, t131, 24);
					x4_12 = bsl_r(t122, t132, x4_12);
					let t133 = ix_on(t122, t124);
					let t134 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(16) as *const u8, t133, 24);
					x4_16 = bsl_r(t122, t134, x4_16);
					let t135 = ix_on(t122, t124);
					let t136 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(20) as *const u8, t135, 24);
					x4_20 = bsl_r(t122, t136, x4_20);
					let mut t137 = [[0u8; 32]; 32];
					let t138 = words8(x4_0);
					let t139 = words8(x4_4);
					let t140 = words8(x4_8);
					let t141 = words8(x4_12);
					let t142 = words8(x4_16);
					let t143 = words8(x4_20);
					let t144 = words8(x4_24);
					let t145 = words8(x4_25);
					let t146 = words8(x4_28);
					for j in 0..32 { (t137[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t138[j]); (t137[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t139[j]); (t137[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t140[j]); (t137[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t141[j]); (t137[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t142[j]); (t137[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t143[j]); (t137[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t144[j] != 0)); (t137[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t145[j] != 0)); (t137[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t137[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t146[j]); }
					let t147 = words8(t122);
					for j in 0..32 { if t147[j] != 0 { res[j] = (((t137.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, t122);
				}
				if any(&live) {
					let t148 = i68a2c71d2c5b3d90(l, lid0, live, x0, x7);
					let t149 = words8(live);
					for j in 0..32 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t150 = [Z; 8];
					let t151 = and_r(live, x10);
					let t152 = bic_r(live, x10);
					if any(&t151) {
						let t153 = iota(0u32);
						let t154 = ix_on(t151, t153);
						let t155 = ld_u8(((x11.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *const u8, t154, 56);
						t150 = bsl_r(t151, t155, t150);
					}
					if any(&t152) {
						let t156 = iota(0u32);
						let t157 = ix_on(t152, t156);
						let t158 = ld_u8(((x11.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *const u8, t157, 56);
						t150 = bsl_r(t152, t158, t150);
					}
					x4_24 = tst_r(t150, t150);
					let t159 = ceq_r(x9, t0);
					x4_25 = orr_r(x10, t159);
					let mut t160 = [Z; 16];
					let t161 = and_r(live, x10);
					let t162 = bic_r(live, x10);
					{
						let t163 = iota(0u32);
						let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t163[r], vdupq_n_u32(56)));
						let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t163[r], vdupq_n_u32(56)));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = add64(splat64(((((x11.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t166);
						let t168 = cat_w(lo(t167), hi(t167));
						t160 = bsl_w(t161, t168, t160);
					}
					{
						let t169 = iota(0u32);
						let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t169[r], vdupq_n_u32(56)));
						let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t169[r], vdupq_n_u32(56)));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = add64(splat64((((x11.as_mut_ptr() as *const u8)) as usize as u64)), t172);
						let t174 = cat_w(lo(t173), hi(t173));
						t160 = bsl_w(t162, t174, t160);
					}
					x4_0 = lda_u32(t160, live);
					let t175 = add64(t160, splat64(4u64));
					x4_4 = lda_u32(t175, live);
					let t176 = add64(t160, splat64(8u64));
					x4_8 = lda_u32(t176, live);
					let t177 = add64(t160, splat64(12u64));
					x4_12 = lda_u32(t177, live);
					let t178 = add64(t160, splat64(16u64));
					x4_16 = lda_u32(t178, live);
					let t179 = add64(t160, splat64(20u64));
					x4_20 = lda_u32(t179, live);
					let mut t180 = [[0u8; 32]; 32];
					let t181 = words8(x4_0);
					let t182 = words8(x4_4);
					let t183 = words8(x4_8);
					let t184 = words8(x4_12);
					let t185 = words8(x4_16);
					let t186 = words8(x4_20);
					let t187 = words8(x4_24);
					let t188 = words8(x4_25);
					let t189 = words8(x4_28);
					for j in 0..32 { (t180[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t181[j]); (t180[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t182[j]); (t180[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t183[j]); (t180[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t184[j]); (t180[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t185[j]); (t180[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t186[j]); (t180[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t187[j] != 0)); (t180[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t188[j] != 0)); (t180[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t180[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
					let t190 = words8(live);
					for j in 0..32 { if t190[j] != 0 { res[j] = (((t180.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `merge_ranges_items_inner`.
#[inline(never)]
pub(super) unsafe fn idc2209744b9c2b87(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = if40335f89e1fd717(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `own_row`.
#[inline(never)]
pub(super) unsafe fn idc27b2be0845a139(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [[Z; 8]; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t3, 64);
	let t5 = ceq_r(t2, t4);
	let t6 = and_r(live, t5);
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 64);
		let t10 = add64(t9, splat64(36u64));
		let t11 = lda_u32(t10, live);
		let t12 = [Z; 8];
		let t13 = ceq_r(t11, t12);
		let t14 = and_r(live, t13);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t15, 64);
			let mut t16 = t14;
			loop {
				// Lanes part: each its own rounds.
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t17, 64);
				let t19 = clt_r(x3, t18);
				t16 = and_r(t16, t19);
				if !(any(&t16)) { break; }
				let t20 = i4cd8496c8611499b(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21 = and_r(t16, t20);
				{
					res = bsl_r(t21, x3, res);
					live = bic_r(live, t21);
				}
				let t22 = and_r(t16, live);
				let t23 = splat(1u32);
				let t24 = add_r(x3, t23);
				let t25 = x3;
				x3 = t24;
				t16 = and_r(t16, live);
			}
			let t26 = and_r(t14, live);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = bsl_r(t26, t27, res);
				live = bic_r(live, t26);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 64);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 64);
			let t32 = splat(112u32);
			let t33 = i1983d2922802057f(l, lid0, live, t31, t32, 8u32);
			let t34: [uint32x4_t; 8] = lo(t33);
			x4 = add64(t29, cat_w(t34, [Z; 8]));
			let t35 = addrs_w(x4, live);
			let t36 = add64(x4, splat64(0u64));
			let t37: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((0u64) as u64 as usize));
			x5 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
			let t38 = add64(x4, splat64(4u64));
			let t39: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((4u64) as u64 as usize));
			let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
			let t41 = cne_r(t40, t12);
			let t42 = and_r(live, t41);
			if any(&t42) {
				let t43 = add64(x4, splat64(8u64));
				let t44: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((8u64) as u64 as usize));
				x6 = ldj_u16(|j| (t44[j] as *const u8) as *const u8);
				x7 = i487454d9e1f883d4(l, lid0, t42, x0b, x0i, x2, x6);
				let t45 = ix_on(t42, t0);
				x8 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t45, 64);
				let t46 = ix_on(t42, t0);
				x9 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t46, 64);
				let mut t47 = t42;
				loop {
					// Lanes part: each its own rounds.
					let t48 = clt_r(x8, x9);
					t47 = and_r(t47, t48);
					if !(any(&t47)) { break; }
					let t49 = add_r(x8, x9);
					x10 = core::array::from_fn(|r| vshlq_u32(t49[r], vdupq_n_s32(-1)));
					let t50 = idb392bc0180d2df3(l, lid0, t47, x1b, x1i, x10, x6);
					let t51 = lt64s(t50, x7);
					let t52 = and_r(t47, t51);
					{
						let t53 = splat(1u32);
						let t54 = add_r(x10, t53);
						x8 = bsl_r(t52, t54, x8);
					}
					let t55 = bic_r(t47, t51);
					{
						x9 = bsl_r(t55, x10, x9);
					}
				}
				let mut t56 = t42;
				loop {
					// Lanes part: each its own rounds.
					let t57 = ix_on(t56, t0);
					let t58 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t57, 64);
					let t59 = clt_r(x8, t58);
					let t60 = and_r(t56, t59);
					let mut t61: [uint32x4_t; 8] = t59;
					if any(&t60) {
						let t62 = idb392bc0180d2df3(l, lid0, t60, x1b, x1i, x8, x6);
						let t63 = eq64(t62, x7);
						t61 = bsl_r(t60, t63, t61);
					}
					t56 = and_r(t56, t61);
					if !(any(&t56)) { break; }
					let t64 = i4cd8496c8611499b(l, lid0, t56, x0b, x0i, x1b, x1i, x8, x2);
					let t65 = and_r(t56, t64);
					{
						res = bsl_r(t65, x8, res);
						live = bic_r(live, t65);
					}
					let t66 = and_r(t56, live);
					let t67 = splat(1u32);
					let t68 = add_r(x8, t67);
					let t69 = x8;
					x8 = t68;
					t56 = and_r(t56, live);
				}
				let t70 = and_r(t42, live);
				if any(&t70) {
					let t71 = splat(4294967295u32);
					res = bsl_r(t70, t71, res);
					live = bic_r(live, t70);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t72 = live;
				loop {
					// Lanes part: each its own rounds.
					let t73 = splat(x12);
					let t74 = clt_r(t73, x5);
					t72 = and_r(t72, t74);
					if !(any(&t72)) { break; }
					let t75 = ix_on(t72, t0);
					let t76 = ld_u64(x1b as *const u8, t75, 64);
					let t77 = add64(x4, splat64(8u64));
					let t78: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((8u64) as u64 as usize));
					let t79 = add64(t77, splat64((((2u32).wrapping_mul(x12)) as u64)));
					let t80: [usize; 32] = core::array::from_fn(|j| t78[j].wrapping_add(((((2u32).wrapping_mul(x12)) as u64)) as u64 as usize));
					let t81 = ldj_u16(|j| (t80[j] as *const u8) as *const u8);
					let t82 = i487454d9e1f883d4(l, lid0, t72, x0b, x0i, x2, t81);
					let t83 = i3a185f5d84a3618b(l, lid0, t72, t76, 0u64, x11, t82);
					x11 = bsl_w(t72, t83, x11);
					let t84 = and_r(t72, live);
					let t85 = x12;
					x12 = (x12).wrapping_add(1u32);
				}
				let t86 = ix_on(live, t0);
				let t87 = ld_u64(x1b as *const u8, t86, 64);
				x13 = ic15f29c3462690ea(l, lid0, live, t87, 0u64, t12, x11);
				x14 = 0u32;
				let mut t88 = live;
				loop {
					// Lanes part: each its own rounds.
					let t89: [uint32x4_t; 8] = lo(x13);
					let t90 = splat(x14);
					let t91 = clt_r(t90, t89);
					t88 = and_r(t88, t91);
					if !(any(&t88)) { break; }
					let t92 = ix_on(t88, t0);
					let t93 = ld_u64(x1b as *const u8, t92, 64);
					let t94 = shr64(x13, ((32u64) as u32));
					let t95: [uint32x4_t; 8] = lo(t94);
					let t96 = splat(x14);
					let t97 = add_r(t95, t96);
					x15 = ide8276048e29f591(l, lid0, t88, t93, 0u64, t12, t97);
					let t98 = i4cd8496c8611499b(l, lid0, t88, x0b, x0i, x1b, x1i, x15, x2);
					let t99 = and_r(t88, t98);
					{
						res = bsl_r(t99, x15, res);
						live = bic_r(live, t99);
					}
					let t100 = and_r(t88, live);
					let t101 = x14;
					x14 = (x14).wrapping_add(1u32);
					t88 = and_r(t88, live);
				}
				if any(&live) {
					let t102 = splat(4294967295u32);
					res = bsl_r(live, t102, res);
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `k0_walk`.
#[inline(never)]
pub(super) unsafe fn idc2e38a3c2c69854(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x4: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [[Z; 8]; 15];
	let [mut x8, mut x14] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i0517f1dee7f62eee(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
			t4 = and_r(t4, live);
			if any(&t4) {
				let t6 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t4 = and_r(t4, t6);
			}
			if !(any(&t4)) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = [Z; 8];
		x6 = t8;
		x7 = idf6e021c1225d93c(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			// Lanes part: each its own rounds.
			let t10 = cne_r(x7, t7);
			t9 = and_r(t9, t10);
			if !(any(&t9)) { break; }
			let t11 = id9880f17ee619070(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = and_r(t9, t13);
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = [Z; 8];
				let t17 = and_r(t14, t15);
				let t18 = bic_r(t14, t15);
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = sub_r(x6, t14);
			}
			let t20 = and_r(t9, live);
			x7 = i887486117567ae7f(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = bic_r(live, t24);
				t24 = and_r(t24, live);
				if any(&t24) {
					let t26 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t24 = and_r(t24, t26);
				}
				if !(any(&t24)) { break; }
			}
		}
		if any(&live) {
			let t27 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = and_r(live, t28);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = bic_r(live, t30);
					t30 = and_r(t30, live);
					if any(&t30) {
						let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t30 = and_r(t30, t32);
					}
					if !(any(&t30)) { break; }
				}
			}
			if any(&live) {
				let t33 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = and_r(live, t34);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = bic_r(live, t36);
						t36 = and_r(t36, live);
						if any(&t36) {
							let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t36 = and_r(t36, t38);
						}
						if !(any(&t36)) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i9605653f572ce159(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = and_r(t39, t40);
						{
							res = bsl_r(t41, x9, res);
							live = bic_r(live, t41);
						}
						t39 = and_r(t39, live);
						if any(&t39) {
							let t42 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t39 = and_r(t39, t42);
						}
						if !(any(&t39)) { break; }
					}
					if any(&live) {
						loop {
							let t43 = words8(live);
							for j in 0..32 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t44 = iota(0u32);
							let t45 = words8(t44);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 24));
							let t46 = cat_w(lo(x2), [Z; 8]);
							let t47 = words8(t44);
							stj_u64(live, t46, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t47[j] as usize * 24));
							let t48 = words8(t44);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t48[j] as usize * 24));
							let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t44[r], vdupq_n_u32(24)));
							let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t44[r], vdupq_n_u32(24)));
							let t51 = cat_w(lo(t49), lo(t50));
							let t52 = add64(splat64((((x10.as_mut_ptr() as *const u8)) as usize as u64)), t51);
							let t53 = cat_w(lo(t52), hi(t52));
							ib4accc27c4548351(l, lid0, live, x1b, x1i, 0u32, t53);
							if !(((0i32) != 0)) { break; }
						}
						x11 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x5, 30u32);
						let t54 = cne_r(x11, t7);
						let t55 = and_r(live, t54);
						if any(&t55) {
							let mut t56 = t55;
							loop {
								let t57 = splat64(((((-1i32) as i64)) as u64));
								x12 = i9bea13e838ca8449(l, lid0, t56, &mut (*x0), x1b, x1i, x2, t57, x11, &mut (*x3));
								let t58 = cne_r(x12, t7);
								let t59 = and_r(t56, t58);
								{
									res = bsl_r(t59, x12, res);
									live = bic_r(live, t59);
								}
								t56 = and_r(t56, live);
								if any(&t56) {
									let t60 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
									t56 = and_r(t56, t60);
								}
								if !(any(&t56)) { break; }
							}
						}
						if any(&live) {
							x13 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x2, 27u32);
							let t61 = ceq_r(x13, t7);
							let t62 = and_r(live, t61);
							{
								res = bsl_r(t62, t7, res);
								live = bic_r(live, t62);
							}
							if any(&live) {
								let t63 = i0517f1dee7f62eee(l, lid0, live, &mut (*x0), x13);
								let t64 = splat(23u32);
								let t65 = cne_r(t63, t64);
								let t66 = and_r(live, t65);
								if any(&t66) {
									let mut t67 = t66;
									loop {
										(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t67, x13, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t68 = splat(8u32);
										res = bsl_r(t67, t68, res);
										live = bic_r(live, t67);
										t67 = and_r(t67, live);
										if any(&t67) {
											let t69 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
											t67 = and_r(t67, t69);
										}
										if !(any(&t67)) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(((0i64) as u64));
									x15 = idf6e021c1225d93c(l, lid0, live, &mut (*x0), x13);
									let mut t70 = live;
									loop {
										// Lanes part: each its own rounds.
										let t71 = cne_r(x15, t7);
										t70 = and_r(t70, t71);
										if !(any(&t70)) { break; }
										let mut t72 = [Z; 8];
										let t73 = i6089c86cbfa644a9(l, lid0, t70, &mut (*x0), x15);
										let t74 = mvn_r(t73);
										let t75 = and_r(t70, t74);
										if any(&t75) {
											t72 = orr_r(t72, t75);
										}
										let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t72[r]));
										if any(&t76) {
											x16 = i0517f1dee7f62eee(l, lid0, t76, &mut (*x0), x15);
											let t77 = splat(25u32);
											let t78 = ceq_r(x16, t77);
											let t79 = and_r(t76, t78);
											if any(&t79) {
												let mut t80 = t79;
												loop {
													let t81 = (*x0)[22];
													x17 = i8cbacf1fa71bbdec(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x14, t81, x15, &mut (*x3));
													let t82 = cne_r(x17, t7);
													let t83 = and_r(t80, t82);
													{
														res = bsl_r(t83, x17, res);
														live = bic_r(live, t83);
													}
													t80 = and_r(t80, live);
													if any(&t80) {
														let t84 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
														t80 = and_r(t80, t84);
													}
													if !(any(&t80)) { break; }
												}
											}
											let t85 = bic_r(t76, t78);
											if any(&t85) {
												let t86 = splat(26u32);
												let t87 = ceq_r(x16, t86);
												let t88 = and_r(t85, t87);
												if any(&t88) {
													x18 = i1e7126c0c8de1a5e(l, lid0, t88, &mut (*x0), x15, 33u32);
													let t89 = ceq_r(x18, t7);
													let t90 = and_r(t88, t89);
													if any(&t90) {
														let mut t91 = t90;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t91, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t92 = splat(9u32);
															res = bsl_r(t91, t92, res);
															live = bic_r(live, t91);
															t91 = and_r(t91, live);
															if any(&t91) {
																let t93 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t91 = and_r(t91, t93);
															}
															if !(any(&t91)) { break; }
														}
													}
													let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t88[r], live[r]), t72[r]));
													if any(&t94) {
														let t95 = i0517f1dee7f62eee(l, lid0, t94, &mut (*x0), x18);
														let t96 = cne_r(t95, t77);
														let t97 = and_r(t94, t96);
														if any(&t97) {
															let mut t98 = t97;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, x18, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t99 = splat(10u32);
																res = bsl_r(t98, t99, res);
																live = bic_r(live, t98);
																t98 = and_r(t98, live);
																if any(&t98) {
																	let t100 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t98 = and_r(t98, t100);
																}
																if !(any(&t98)) { break; }
															}
														}
														let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t72[r]));
														if any(&t101) {
															let mut t102 = t101;
															loop {
																let t103 = (*x0)[23];
																x19 = i8cbacf1fa71bbdec(l, lid0, t102, &mut (*x0), x1b, x1i, x2, x14, t103, x18, &mut (*x3));
																let t104 = cne_r(x19, t7);
																let t105 = and_r(t102, t104);
																{
																	res = bsl_r(t105, x19, res);
																	live = bic_r(live, t105);
																}
																t102 = and_r(t102, live);
																if any(&t102) {
																	let t106 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t102 = and_r(t102, t106);
																}
																if !(any(&t102)) { break; }
															}
														}
													}
												}
												let t107 = bic_r(t85, t87);
												if any(&t107) {
													let t108 = splat(27u32);
													let t109 = ceq_r(x16, t108);
													let t110 = and_r(t107, t109);
													if any(&t110) {
														x20 = i1e7126c0c8de1a5e(l, lid0, t110, &mut (*x0), x15, 35u32);
														let t111 = ceq_r(x20, t7);
														let t112 = and_r(t110, t111);
														if any(&t112) {
															let mut t113 = t112;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t114 = splat(11u32);
																res = bsl_r(t113, t114, res);
																live = bic_r(live, t113);
																t113 = and_r(t113, live);
																if any(&t113) {
																	let t115 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t113 = and_r(t113, t115);
																}
																if !(any(&t113)) { break; }
															}
														}
														let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t110[r], live[r]), t72[r]));
														if any(&t116) {
															loop {
																let t117 = words8(t116);
																for j in 0..32 { if t117[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t118 = iota(0u32);
																let t119 = words8(t118);
																stj_u64(t116, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t119[j] as usize * 48));
																let t120 = cat_w(lo(x2), [Z; 8]);
																let t121 = words8(t118);
																stj_u64(t116, t120, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t121[j] as usize * 48));
																let t122 = words8(t118);
																stj_u64(t116, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t122[j] as usize * 48));
																let t123 = splat64(((((-1i32) as i64)) as u64));
																let t124 = words8(t118);
																stj_u64(t116, t123, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t124[j] as usize * 48));
																let t125 = words8(t118);
																stj_u64(t116, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t125[j] as usize * 48));
																let t126 = ifdf99fc770e05264(l, lid0, t116, &mut (*x0), x20);
																let t127 = words8(t118);
																stj_u64(t116, t126, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t127[j] as usize * 48));
																let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t118[r], vdupq_n_u32(48)));
																let t129: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t118[r], vdupq_n_u32(48)));
																let t130 = cat_w(lo(t128), lo(t129));
																let t131 = add64(splat64((((x21.as_mut_ptr() as *const u8)) as usize as u64)), t130);
																let t132 = cat_w(lo(t131), hi(t131));
																ib4accc27c4548351(l, lid0, t116, x1b, x1i, 1u32, t132);
																if !(((0i32) != 0)) { break; }
															}
															x22 = 0u32;
															let mut t133 = t116;
															loop {
																// Lanes part: each its own rounds.
																let t134 = splat(if ((x22) < (2u32)) { u32::MAX } else { 0 });
																t133 = and_r(t133, t134);
																if !(any(&t133)) { break; }
																let t135: u32;
																if ((x22) == (0u32)) {
																	t135 = 34u32;
																} else {
																	t135 = 36u32;
																}
																x23 = i1e7126c0c8de1a5e(l, lid0, t133, &mut (*x0), x15, t135);
																let t136 = ceq_r(x23, t7);
																let t137 = and_r(t133, t136);
																if any(&t137) {
																	let mut t138 = t137;
																	loop {
																		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t138, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t139 = splat(12u32);
																		res = bsl_r(t138, t139, res);
																		live = bic_r(live, t138);
																		t138 = and_r(t138, live);
																		if any(&t138) {
																			let t140 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t138 = and_r(t138, t140);
																		}
																		if !(any(&t138)) { break; }
																	}
																}
																let t141 = and_r(t133, live);
																if any(&t141) {
																	loop {
																		let t142 = words8(t141);
																		for j in 0..32 { if t142[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t143 = iota(0u32);
																		let t144 = words8(t143);
																		stj_u64(t141, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t144[j] as usize * 48));
																		let t145 = cat_w(lo(x2), [Z; 8]);
																		let t146 = words8(t143);
																		stj_u64(t141, t145, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t146[j] as usize * 48));
																		let t147 = words8(t143);
																		stj_u64(t141, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t147[j] as usize * 48));
																		let t148 = splat64(((((-1i32) as i64)) as u64));
																		let t149 = words8(t143);
																		stj_u64(t141, t148, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t149[j] as usize * 48));
																		let t150 = splat64(((((x22) as i64)) as u64));
																		let t151 = words8(t143);
																		stj_u64(t141, t150, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t151[j] as usize * 48));
																		let t152 = cat_w(lo(x23), [Z; 8]);
																		let t153 = words8(t143);
																		stj_u64(t141, t152, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t153[j] as usize * 48));
																		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t143[r], vdupq_n_u32(48)));
																		let t155: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t143[r], vdupq_n_u32(48)));
																		let t156 = cat_w(lo(t154), lo(t155));
																		let t157 = add64(splat64((((x24.as_mut_ptr() as *const u8)) as usize as u64)), t156);
																		let t158 = cat_w(lo(t157), hi(t157));
																		ib4accc27c4548351(l, lid0, t141, x1b, x1i, 2u32, t158);
																		if !(((0i32) != 0)) { break; }
																	}
																	let mut t159 = t141;
																	loop {
																		x25 = i92f9918e1d5b3e41(l, lid0, t159, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t160 = cne_r(x25, t7);
																		let t161 = and_r(t159, t160);
																		{
																			res = bsl_r(t161, x25, res);
																			live = bic_r(live, t161);
																		}
																		t159 = and_r(t159, live);
																		if any(&t159) {
																			let t162 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t159 = and_r(t159, t162);
																		}
																		if !(any(&t159)) { break; }
																	}
																}
																let t163 = and_r(t133, live);
																let t164 = x22;
																x22 = (x22).wrapping_add(1u32);
																t133 = and_r(t133, live);
															}
														}
													}
													let t165 = bic_r(t107, t109);
													if any(&t165) {
														let mut t166 = t165;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t166, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t167 = splat(13u32);
															res = bsl_r(t166, t167, res);
															live = bic_r(live, t166);
															t166 = and_r(t166, live);
															if any(&t166) {
																let t168 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t166 = and_r(t166, t168);
															}
															if !(any(&t166)) { break; }
														}
													}
												}
											}
											let t169: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t76[r], live[r]), t72[r]));
											if any(&t169) {
												let t170 = add64(x14, splat64(((1i64) as u64)));
												let t171 = x14;
												x14 = bsl_w(t169, t170, x14);
											}
										}
										let t172 = and_r(t70, live);
										let t173 = i887486117567ae7f(l, lid0, t172, &mut (*x0), x13, x15);
										x15 = bsl_r(t172, t173, x15);
										t70 = and_r(t70, live);
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
										live = bic_r(live, live);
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

/// `sk_few_remove`.
#[inline(never)]
pub(super) unsafe fn idd81169435607958(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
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
		let mut t4 = [Z; 8];
		let t5 = add64(x0, splat64(1360u64));
		let t6 = add64(t5, splat64((((x3) as u64)).wrapping_mul(16u64)));
		let t7 = add64(t6, splat64((0u64).wrapping_mul(8u64)));
		let t8 = lda_u64(t7, t0);
		let t9 = ne64(t8, x1);
		let t10 = and_r(t9, t0);
		if any(&t10) {
			t4 = orr_r(t4, t0);
		}
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r]));
		if any(&t11) {
			let t12 = add64(x0, splat64(1360u64));
			let t13 = add64(t12, splat64((((x3) as u64)).wrapping_mul(16u64)));
			let t14 = add64(t13, splat64((1u64).wrapping_mul(8u64)));
			let t15 = lda_u64(t14, t0);
			let t16 = ge64s(splat64(((0i64) as u64)), t15);
			let t17 = and_r(t16, t0);
			if any(&t17) {
				let t18 = splat64(((((-1i32) as i64)) as u64));
				res = bsl_w(t0, t18, res);
				live = bic_r(live, t0);
			}
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r]));
			if any(&t19) {
				let t20 = add64(x0, splat64(1360u64));
				let t21 = add64(t20, splat64((((x3) as u64)).wrapping_mul(16u64)));
				let t22 = add64(t21, splat64((1u64).wrapping_mul(8u64)));
				let t23 = lda_u64(t22, t0);
				let t24 = sub64(t23, x2);
				let t25 = lt64s(splat64(((0i64) as u64)), t24);
				let mut t26 = [Z; 16];
				let t27 = and_r(t0, t25);
				let t28 = bic_r(t0, t25);
				{
					let t29 = add64(x0, splat64(1360u64));
					let t30 = add64(t29, splat64((((x3) as u64)).wrapping_mul(16u64)));
					let t31 = add64(t30, splat64((1u64).wrapping_mul(8u64)));
					let t32 = lda_u64(t31, t27);
					let t33 = sub64(t32, x2);
					t26 = bsl_w(t27, t33, t26);
				}
				{
					let t34 = splat64(((0i64) as u64));
					t26 = bsl_w(t28, t34, t26);
				}
				let t35 = add64(x0, splat64(1360u64));
				let t36 = add64(t35, splat64((((x3) as u64)).wrapping_mul(16u64)));
				let t37 = add64(t36, splat64((1u64).wrapping_mul(8u64)));
				sta_u64(t37, t0, t26);
				let t38 = add64(x0, splat64(1360u64));
				let t39 = add64(t38, splat64((((x3) as u64)).wrapping_mul(16u64)));
				let t40 = add64(t39, splat64((1u64).wrapping_mul(8u64)));
				let t41 = lda_u64(t40, t0);
				res = bsl_w(t0, t41, res);
				live = bic_r(live, t0);
			}
		}
		let t42 = and_r(t0, live);
		let t43 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t44 = splat64(((((-1i32) as i64)) as u64));
		res = bsl_w(live, t44, res);
		return res;
	}
	res
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn idd8dc3748e12ce7d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(((123i32) as u32));
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(t1, t5);
	let t7 = and_r(live, t6);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = add_r(x2, t8);
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words8(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = ((x4_j) < (a0));
						if t14 {
							t14 = (((((a1.wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t14) { break; }
						let t15 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t16 = words8(x4);
					t16[j] = x4_j as u32;
					x4 = regs8(t16);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(((125i32) as u32));
			let t21 = cne_r(t19, t20);
			let t22 = and_r(t17, t21);
			t10 = and_r(t10, t22);
			if !(any(&t10)) { break; }
			let t23 = and_r(t10, live);
			let t24 = x4;
			x4 = sub_r(x4, t23);
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = [Z; 8];
		let t27 = and_r(t7, t25);
		let t28 = bic_r(t7, t25);
		{
			let t29 = add_r(x4, t8);
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = bic_r(live, t6);
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31 = splat64(((a1) as usize as u64));
		let t32 = i41956e23d237f1ef(l, lid0, t30, t31, x2, t0, 4u32);
		x5 = bsl_r(t30, t32, x5);
		x4 = bsl_r(t30, t32, x4);
		let t33 = splat(4294967295u32);
		let t34 = ceq_r(x4, t33);
		let t35 = and_r(t30, t34);
		{
			res = bsl_r(t35, t33, res);
			live = bic_r(live, t35);
		}
	}
	if any(&live) {
		let t36 = splat64(((a1) as usize as u64));
		x6 = i1f7d6104ba746771(l, lid0, live, t36, x3, x4);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t37 = splat(4294967295u32);
		let t38 = ceq_r(x6, t37);
		let t39 = and_r(live, t38);
		{
			res = bsl_r(t39, t37, res);
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = splat(55296u32);
			let t41 = cge_r(x6, t40);
			let t42 = splat(56320u32);
			let t43 = clt_r(x6, t42);
			let t44 = and_r(t41, t43);
			let t45 = splat(1u32);
			let t46 = add_r(x5, t45);
			let t47 = clt_r(t46, t0);
			let t48 = and_r(t44, t47);
			let t49 = ix_on(live, x5);
			let t50 = ld_u8(a1 as *const u8, t49, 1);
			let t51 = splat(((92i32) as u32));
			let t52 = ceq_r(t50, t51);
			let t53 = and_r(t48, t52);
			let t54 = add_r(x5, t45);
			let t55 = ix_on(live, t54);
			let t56 = ld_u8(a1 as *const u8, t55, 1);
			let t57 = splat(((117i32) as u32));
			let t58 = ceq_r(t56, t57);
			let t59 = and_r(t53, t58);
			let t60 = and_r(live, t59);
			if any(&t60) {
				let t61 = splat(2u32);
				let t62 = add_r(x5, t61);
				x7 = i41956e23d237f1ef(l, lid0, t60, t36, t62, t0, 4u32);
				let t63 = ceq_r(x7, t37);
				let mut t64 = [Z; 8];
				let t65 = and_r(t60, t63);
				let t66 = bic_r(t60, t63);
				{
					t64 = bsl_r(t65, t37, t64);
				}
				if any(&t66) {
					let t67 = add_r(x5, t61);
					let t68: [uint32x4_t; 8];
					let t69 = bits(&t66);
					if t69.count_ones() <= 2 {
						let t70 = words8(t67);
						let t71 = words8(x7);
						let mut t72 = [0u32; 32];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = splat(t70[j]);
							let t75 = splat(t71[j]);
							let t76 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t36, t74, t75);
							t72[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t68 = regs8(t72);
					} else {
						t68 = i1f7d6104ba746771(l, lid0, t66, t36, t67, x7);
					}
					t64 = bsl_r(t66, t68, t64);
				}
				x8 = t64;
				let t77 = cge_r(x8, t42);
				let t78 = splat(57344u32);
				let t79 = clt_r(x8, t78);
				let t80 = and_r(t77, t79);
				let t81 = and_r(t60, t80);
				if any(&t81) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t81, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t82 = sub_r(x6, t40);
					let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t82[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t84 = splat(65536u32);
					let t85 = add_r(t84, t83);
					let t86 = sub_r(x8, t42);
					let t87 = add_r(t85, t86);
					res = bsl_r(t81, t87, res);
					live = bic_r(live, t81);
				}
			}
			if any(&live) {
				let t88 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t89 = [Z; 8];
				let t90 = and_r(live, t88);
				let t91 = bic_r(live, t88);
				{
					t89 = bsl_r(t90, x6, t89);
				}
				{
					t89 = bsl_r(t91, t37, t89);
				}
				res = bsl_r(live, t89, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `ord_rank`.
#[inline(never)]
pub(super) unsafe fn idd939cb48c6f4739(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
			let t13 = i81d1a43050762a96(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn idda34571213891e4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 24);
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
				let t42 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !(any(&t38)) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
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
			let t57 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i6f2a6b6b49b16ad8(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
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
						let t91 = ic8dae6b2e1e4866f(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `sk_ranks_made`.
#[inline(never)]
pub(super) unsafe fn iddb294e798da60a6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (256u32))) { break; }
		let t0 = splat(x1);
		let t1 = id5cafa0bdca3ec4a(l, lid0, live, x0, t0);
		let t2 = add64(x0, splat64(80u64));
		let t3 = add64(t2, splat64(((x1) as u64)));
		sta_u8(t3, live, t1);
		let t4 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t5 = add64(x0, splat64(8u64));
	let t6 = splat64(3u64);
	sta_u64(t5, live, t6);
	let t7 = add64(x0, splat64(16u64));
	let t8 = splat64(18446744073709551615u64);
	sta_u64(t7, live, t8);
}

/// `merge_xpasses_items_n`.
#[inline(never)]
pub(super) unsafe fn ide21871ddd86c050(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t18 = i8f5c2dc3a8947b95(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t19 = splat(24u32);
		let t20 = ief2a7f47b6ddd250(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t27 = mul_r(t25, t26);
		let t28 = splat(32u32);
		let t29 = ief2a7f47b6ddd250(l, lid0, t14, t22, t28, t27);
		let t30 = add_r(t20, t29);
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `own_live`.
#[inline(never)]
pub(super) unsafe fn ide3e27d6531772d8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = id7172a02866461d0(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = i6521578ba54439a8(l, lid0, t0, x0, x6);
		let t3 = ie07629fd9ce1dbe3(l, lid0, t0, (t2.as_ptr() as *const u8), 0u32, x5, x4);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t8, 64);
		}
		let t9 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t10 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `own_live`.
#[inline(never)]
pub(super) unsafe fn ide531defd519e8e1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = i54b804e7d504ae6e(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = i6521578ba54439a8(l, lid0, t0, x0, x6);
		let t3 = i5619dcdfb43554b1(l, lid0, t0, (t2.as_ptr() as *const u8), 0u32, x5, x4);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t8, 64);
		}
		let t9 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t10 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_byte`.
#[inline(never)]
pub(super) unsafe fn ide5ef9266187a733(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(36u64));
	let t1 = lda_u32(t0, live);
	let t2 = add64(x0, splat64(32u64));
	let t3 = lda_u32(t2, live);
	let t4 = ceq_r(t1, t3);
	let t5 = and_r(live, t4);
	if any(&t5) {
		let t6 = add64(x0, splat64(24u64));
		let t7 = add64(x0, splat64(28u64));
		let t8 = i420e63f6aa4114ac(l, lid0, t5, x0, t6, t7);
		let t9 = add64(x0, splat64(32u64));
		sta_u32(t9, t5, t8);
		let t10 = add64(x0, splat64(36u64));
		let t11 = [Z; 8];
		sta_u32(t10, t5, t11);
		let t12 = add64(x0, splat64(32u64));
		let t13 = lda_u32(t12, t5);
		let t14 = ceq_r(t13, t11);
		let t15 = and_r(t5, t14);
		{
			let t16 = splat(((-1i32) as u32));
			res = bsl_r(t15, t16, res);
			live = bic_r(live, t15);
		}
		let t17 = and_r(t5, live);
		if any(&t17) {
			let t18 = add64(x0, splat64(32u64));
			let t19 = lda_u32(t18, t17);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(t19, t20);
			let t22 = and_r(t17, t21);
			{
				let t23 = splat(((-2i32) as u32));
				res = bsl_r(t22, t23, res);
				live = bic_r(live, t22);
			}
		}
	}
	if any(&live) {
		let t24 = add64(x0, splat64(28u64));
		let t25 = lda_u32(t24, live);
		let t26 = add64(x0, splat64(36u64));
		let t27 = lda_u32(t26, live);
		let t28 = t27;
		let t29 = splat(1u32);
		let t30 = add_r(t27, t29);
		sta_u32(t26, live, t30);
		let t31 = splat(8u32);
		let t32 = mul_r(t31, t28);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t32[r], vdupq_n_u32(31))))));
		let t34 = splat(255u32);
		let t35 = and_r(t33, t34);
		res = bsl_r(live, t35, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_ranges_inner`.
#[inline(never)]
pub(super) unsafe fn ide636ca718cc7647(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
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
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = i9225d9aea2f3d601(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t33 = splat(8u32);
		let t34 = add_r(t32, t33);
		let t35 = clt_r(x9, t34);
		let t36 = and_r(live, t35);
		if any(&t36) {
			let t37 = i9225d9aea2f3d601(l, lid0, t36, (t10.as_ptr() as *const u8), 0u32);
			let t38 = i5b6da504ba9f24fe(l, lid0, t36, x12, t37);
			i64e426ca231596f2(l, lid0, t36, x12, (t31.as_ptr() as *const u8), 0u32, (t38.as_ptr() as *const u8), 0u32, x9);
		}
		let t39 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t43 = mul_r(t41, t42);
		let t44 = clt_r(x9, t43);
		let t45 = and_r(live, t44);
		if any(&t45) {
			let t46 = i1f937ad230ade49f(l, lid0, t45, (t10.as_ptr() as *const u8), 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t51, 40);
			let t53 = i2f55bcabb67d7702(l, lid0, t45, t48, t1, t50, t52);
			i0571454c590014e1(l, lid0, t45, x12, (t31.as_ptr() as *const u8), 0u32, (t46.as_ptr() as *const u8), 0u32, t53, x9);
		}
	}
}

/// `names_of`.
#[inline(never)]
pub(super) unsafe fn ide70a49d076b9e43(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	x2 = i93348e91ec15e7a7(l, lid0, live, x0, x1);
	let t0 = ibf2760d840ca6527(l, lid0, live, x0, x1);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = orr_r(t3, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r]));
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u8(live, t7, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((49u64) as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8(((x3.as_mut_ptr() as *const u8)).wrapping_add((49u64) as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = bic_r(live, t12);
	let mut t14: [uint32x4_t; 8] = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = and_r(t13, t16);
		let mut t18: [uint32x4_t; 8] = t16;
		if any(&t17) {
			let t19 = i06a04c27b6371172(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
	let t21 = words8(t8);
	stj_u8(live, t20, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = i935eaaf066f0bf12(l, lid0, live, x0, x1, ((x3.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r]));
	let t24 = words8(t8);
	stj_u8(live, t23, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `clif_rel_group_row`.
#[inline(never)]
pub(super) unsafe fn ide8276048e29f591(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t1 = add64(x0, splat64((x4).wrapping_add(112u64)));
	x7 = lda_u32(t1, live);
	x8 = sx64(x7);
	x9 = (x4).wrapping_add(112u64);
	x10 = ((x9) & (18446744073709551608u64));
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

/// `order_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn ide9c9363c1b90fd5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_112, mut x6_120] = [[Z; 8]; 3];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i557b9e2ec4ebb98f(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = ix_on(live, t1);
	let t5 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t4, 128);
	x6_120 = tst_r(t5, t5);
	let t6 = splat64(((arg0) as usize as u64));
	let t7 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, x6_120);
	let t11 = bic_r(live, x6_120);
	{
		let t12 = [Z; 8];
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let t13: [uint32x4_t; 8];
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let t15 = words16(x7);
			let t16 = words8(x6_112);
			let t17 = words8(x6_92);
			let mut t18 = [0u32; 32];
			let mut t19 = t14;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = splat64((((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8)) as usize as u64));
				let t21 = splat(t16[j]);
				let t22 = splat(t17[j]);
				let t23 = ief2a7f47b6ddd250(l, lid0, splat(u32::MAX), t20, t21, t22);
				t18[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t13 = regs8(t18);
		} else {
			t13 = ief2a7f47b6ddd250(l, lid0, t11, x7, x6_112, x6_92);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `rr_first`.
#[inline(always)]
pub(super) unsafe fn idf6e021c1225d93c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = i5f5e8a4df9b9638a(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	return res;
}

/// `k0_pass_count_items_inner`.
#[inline(never)]
pub(super) unsafe fn idf96258273ce4298(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i80a7bdeb733dc4c2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `text_len`.
#[inline(never)]
pub(super) unsafe fn idf99990de21a945e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = [Z; 8];
	x4 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = icf1f1509d6a8377f(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = and_r(t3, t5);
		t1 = and_r(t1, t6);
		if !(any(&t1)) { break; }
		let t7 = add_r(x4, x3);
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn ie07629fd9ce1dbe3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
			if06e3cdc13152cc3(l, lid0, t17, t21, 1u32);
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

