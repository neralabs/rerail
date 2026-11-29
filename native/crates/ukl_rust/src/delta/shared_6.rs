//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `cache_reindex`.
#[inline(never)]
pub(super) unsafe fn i67b4a3493b17f59b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ic0f0cd35414bbaff(l, lid0, live, x0);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t3 = i957dd3e86c77cd55(l, lid0, live, x0);
		let t4 = splat(2u32);
		x1 = mul_r(t4, t3);
		let t5 = add64(x0, splat64(352u64));
		let t6 = lda_u64(t5, live);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = splat(384u32);
		x2 = add_r(t8, t7);
		let t9 = splat(16u32);
		let t10 = cgt_r(x1, t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		{
			t11 = bsl_r(t12, x1, t11);
		}
		{
			t11 = bsl_r(t13, t9, t11);
		}
		x1 = t11;
		let t14: [uint32x4_t; 8] = lo(x2);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = [Z; 8];
		sta_u32(t15, live, t16);
		let t17 = splat(4u32);
		let t18 = add_r(x2, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		let t21 = splat(5u32);
		sta_u32(t20, live, t21);
		x3 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x3) < (4u32))) { break; }
			let t22: [uint32x4_t; 8] = lo(x2);
			let t23 = add64(x0, cat_w(t22, [Z; 8]));
			let t24 = add64(t23, splat64(8u64));
			let t25 = add64(t24, splat64((((2u32).wrapping_mul(x3)) as u64)));
			let t26 = splat(((0u16) as u32));
			sta_u16(t25, live, t26);
			let t27 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t28 = splat(24u32);
		let t29 = add_r(x2, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x1);
		let t32 = splat(28u32);
		let t33 = add_r(x2, t32);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u32(t35, live, t16);
		x4 = 0u32;
		let mut t36 = live;
		loop {
			// Lanes part: each its own rounds.
			let t37 = splat(x4);
			let t38 = clt_r(t37, x1);
			t36 = and_r(t36, t38);
			if !(any(&t36)) { break; }
			let t39 = splat(32u32);
			let t40 = add_r(x2, t39);
			let t41 = splat((4u32).wrapping_mul(x4));
			let t42 = add_r(t40, t41);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x0, cat_w(t43, [Z; 8]));
			sta_u32(t44, t36, t16);
			let t45 = and_r(t36, live);
			let t46 = x4;
			x4 = (x4).wrapping_add(1u32);
		}
		let t47 = splat(32u32);
		let t48 = add_r(x2, t47);
		let t49 = mul_r(t17, x1);
		let t50 = add_r(t48, t49);
		let t51 = sub_r(t50, t8);
		let t52 = add64(x0, splat64(352u64));
		let t53 = cat_w(lo(t51), [Z; 8]);
		sta_u64(t52, live, t53);
		let t54 = add64(x0, splat64(360u64));
		let t55 = cat_w(lo(x2), [Z; 8]);
		sta_u64(t54, live, t55);
		let t56 = add64(x0, splat64(368u64));
		let t57 = splat64(0u64);
		sta_u64(t56, live, t57);
		x5 = t8;
		let mut t58 = live;
		loop {
			// Lanes part: each its own rounds.
			let t59 = clt_r(x5, x2);
			t58 = and_r(t58, t59);
			if !(any(&t58)) { break; }
			let t60 = add_r(x5, t17);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			let t63 = lda_u32(t62, t58);
			let t64 = cle_r(t63, t17);
			let t65: [uint32x4_t; 8] = lo(x5);
			let t66 = add64(x0, cat_w(t65, [Z; 8]));
			let t67 = lda_u32(t66, t58);
			let t68 = splat(4294967295u32);
			let t69 = cne_r(t67, t68);
			let t70 = and_r(t64, t69);
			let t71 = and_r(t58, t70);
			{
				i3cdb25f3f3ce213e(l, lid0, t71, x0, x5);
			}
			let t72 = and_r(t58, live);
			x5 = ib3908c25c50cfd4b(l, lid0, t72, x0, x5);
		}
	}
}

/// `sk_group_steps`.
#[inline(never)]
pub(super) unsafe fn i680200230c354f2a(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: u32, mut x4: [uint32x4_t; 8], x5: u32, x6: u32, arg8: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = i6d08b2eb681abbbb(l, lid0, t13, x5, x6, arg8);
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
		let t32 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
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

/// `consolidate_segments_items_inner`.
#[inline(never)]
pub(super) unsafe fn i683d6412c783e6a8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i3ea8f8bd35ca686b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i686f236bf213656d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i54d201653c56da02(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i4eb437be4f5090a7(l, lid0, live, t4, x1, x2);
	return res;
}

/// `names_of`.
#[inline(never)]
pub(super) unsafe fn i68a2c71d2c5b3d90(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	x2 = i93348e91ec15e7a7(l, lid0, live, x0, x1);
	let t0 = i10aa12d03c3afb1b(l, lid0, live, x0, x1);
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
	let t22 = i9cf99b077f32a36c(l, lid0, live, x0, x1, ((x3.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r]));
	let t24 = words8(t8);
	stj_u8(live, t23, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `rel_continue_far`.
#[inline(never)]
pub(super) unsafe fn i68d3929c0d4545d6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	sta_u32(t3, live, x4);
	let t4 = splat(208u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	sta_u32(t7, live, x2);
	let t8 = splat(144u32);
	let t9 = add_r(x1, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(x0, cat_w(t10, [Z; 8]));
	let t12 = cat_w(lo(x3), [Z; 8]);
	sta_u64(t11, live, t12);
	let t13 = splat(4u32);
	let t14 = add_r(x1, t13);
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = add64(x0, cat_w(t15, [Z; 8]));
	let t17 = lda_u32(t16, live);
	let t18 = splat(82u32);
	let t19 = orr_r(t17, t18);
	sta_u32(t16, live, t19);
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i68e4a083831a1a80(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x3, mut x4, mut x5] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 88u32, 1u32);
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
				let t12 = i20bffeb4f84fc5fd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i8d115fcb7cad6494(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i8d115fcb7cad6494(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = i2c1faffbd69db481(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = [Z; 8];
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = and_r(t18, t20);
		t15 = and_r(t15, t21);
		if !(any(&t15)) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			// Lanes part: each its own rounds.
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = and_r(t22, t24);
			if !(any(&t22)) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = add64(x3, x4);
			let t30 = add64(t28, t29);
			let t31 = lda_u8(t30, t22);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t33 = splat(255u32);
			let t34 = and_r(t32, t33);
			let t35 = cne_r(t31, t34);
			let t36 = orr_r(t25, t35);
			let t37 = and_r(t22, t36);
			{
				let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t22, live);
			let t40 = x9;
			x9 = (x9).wrapping_add(1u32);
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

/// `state_layers`.
#[inline(never)]
pub(super) unsafe fn i69470ab68bd773ee(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = splat(x1);
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x4, t0);
		let t2 = splat(if ((x3) < (65u32)) { u32::MAX } else { 0 });
		let t3 = and_r(t1, t2);
		if !(any(&t3)) { break; }
		let t4 = x3;
		x3 = (x3).wrapping_add(1u32);
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = if8422deec4cd9356(l, lid0, splat(u32::MAX), t5, x4);
		for j in 0..32 { { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), ((x2b).wrapping_add(((((t4) as u64)).wrapping_mul(64u64)) as usize) as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(4160)) as *mut u8, 64); } }
		let t7 = iota(x2i);
		x4 = ld_u32(((x2b).wrapping_add((((((x3).wrapping_sub(1u32)) as u64)).wrapping_mul(64u64)) as usize)).wrapping_add((40u64) as usize) as *const u8, t7, 4160);
	}
	res = x3;
	return res;
}

/// `src_of`.
#[inline(never)]
pub(super) unsafe fn i6a028b45a56b99f1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [[Z; 8]; 2];
	let [mut x4_8, mut x4_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(((arg0) as usize as u64));
		let t1 = splat((x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = add64(x4_8, splat64(344u64));
		let t4: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((344u64) as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i2a3b7ca4d8c93477(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 32];
		let t7 = words16(x4_8);
		let t8 = words16(x4_16);
		let t9 = words8(x4_36);
		for j in 0..32 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8)); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8)); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..32 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = splat(x5_0);
	let t13 = i335cdf2d5e145d93(l, lid0, live, t11, t12);
	x4_16 = add64(t13, splat64(424u64));
	let t14 = addrs_w(x4_16, live);
	x4_36 = [Z; 8];
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (x5_4))) { break; }
		let t15 = splat64(((arg0) as usize as u64));
		let t16 = if8422deec4cd9356(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t20, 64);
		let t22 = sub_r(t19, t21);
		let t23 = ieade5784f75a55bf(l, lid0, live, (t16.as_ptr() as *const u8), 0u32);
		let t24 = add_r(t22, t23);
		x4_36 = add_r(x4_36, t24);
		let t25 = ix_on(live, t17);
		x6 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 32];
	let t28 = words16(x4_8);
	let t29 = words16(x4_16);
	let t30 = words8(x4_36);
	for j in 0..32 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8)); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t29[32 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8)); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..32 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `merge_ranks_items_inner`.
#[inline(never)]
pub(super) unsafe fn i6ab0e67db90b0172(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i304b9f6f8ca5b381(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn i6b7d9c15158b90d2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	x9 = ib35c6e788a6671c0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `square_map_inner`.
#[inline(never)]
pub(super) unsafe fn i6b968af1278d204b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 4];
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
		let t10 = splat64(((arg0) as usize as u64));
		let t11 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = if7427150a26a82ee(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = splat64(((arg0) as usize as u64));
		let t14 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t13, t14);
		let t15 = addrs_w(x11, live);
		let t16 = add64(x10, splat64(328u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((328u64) as u64 as usize));
		x12 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
		let t18 = mul64(splat64(8u64), x12);
		let t19 = add64(splat64(16u64), t18);
		let t20 = add64(x11, splat64(320u64));
		let t21: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((320u64) as u64 as usize));
		sta_u64(t20, live, t19);
		let t22 = add64(x11, splat64(328u64));
		let t23: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((328u64) as u64 as usize));
		sta_u64(t22, live, x12);
		let t24 = add64(x10, splat64(336u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((336u64) as u64 as usize));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t28 = cat_w(t26, t27);
		let t29 = add64(t24, t28);
		x13 = lda_u64(t29, live);
		let t30 = mul64(x13, x13);
		let t31 = add64(x11, splat64(336u64));
		let t32: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((336u64) as u64 as usize));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t35 = cat_w(t33, t34);
		let t36 = add64(t31, t35);
		sta_u64(t36, live, t30);
	}
}

/// `src_get`.
#[inline(never)]
pub(super) unsafe fn i6c25c62a93909c87(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		let t8 = i8f257991d8bab0a4(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = [Z; 16];
		let t10 = and_r(live, x4);
		let t11 = bic_r(live, x4);
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t14, 40);
			let t16 = i2baecd35aab42d39(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = i686f236bf213656d(l, lid0, t11, (t8.as_ptr() as *const u8), 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_view`.
#[inline(always)]
pub(super) unsafe fn i6c6c446851864115(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	res = (*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	return res;
}

/// `order_fences_inner`.
#[inline(never)]
pub(super) unsafe fn i6cdb2422a707cb55(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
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
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t15, 128);
		let t17 = splat(4u32);
		let t18 = mul_r(t17, x9);
		let t19 = splat(64u32);
		let t20 = mul_r(t18, t19);
		let t21 = add_r(t16, t20);
		let t22: [uint32x4_t; 8] = lo(t21);
		let t23 = add64(x11, cat_w(t22, [Z; 8]));
		let t24 = lda_u32(t23, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((((t10.as_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t25, 128);
		let t27 = id38939754e396169(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, t24, t26);
		let t28 = ix_on(live, t14);
		let t29 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t28, 128);
		let t30 = splat(8u32);
		let t31 = mul_r(t30, x9);
		let t32 = add_r(t29, t31);
		let t33: [uint32x4_t; 8] = lo(t32);
		let t34 = add64(x11, cat_w(t33, [Z; 8]));
		sta_u64(t34, live, t27);
	}
}

/// `ukl_tg_exclusive_max`.
#[inline(never)]
pub(super) unsafe fn i6d08b2eb681abbbb(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [[Z; 8]; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	x4 = (x1 & 31u32);
	x5 = (x1 >> 5);
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		x9 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), x7, x8);
		let t0 = cgt_r(x9, x7);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3 = cge_r(t1, t2);
		let t4 = and_r(t3, t0);
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	x10 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t5 = iota(x4);
		let t6 = [Z; 8];
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		{
			x10 = bsl_r(t8, t6, x10);
		}
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t9 = iota(x4);
		let t10 = splat(31u32);
		let t11 = ceq_r(t9, t10);
		let t12 = and_r(live, t11);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x7)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x13) < (x6))) { break; }
		x14 = (arg8.wrapping_add((((x13) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = ((x13) < (x5));
		if t14 {
			t14 = ((x14) > (x11));
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = (x13).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17 = cgt_r(t16, x10);
	let mut t18 = [Z; 8];
	let t19 = mvn_r(t17);
	{
		let t20 = splat(x11);
		t18 = bsl_r(t17, t20, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 32];
	let t22 = words8(x15_0);
	for j in 0..32 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..32 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `consolidate_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i6d142c06d7959de0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i8c4137f3739dcb67(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rr_entry`.
#[inline(never)]
pub(super) unsafe fn i6d7e42dec22524fa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = iad81d0833781dc49(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(336u32);
	let t5 = add_r(t4, t3);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64((*x0)[3], cat_w(t6, [Z; 8]));
	res = lda_u32(t7, live);
	return res;
}

/// `sk_vput`.
#[inline(never)]
pub(super) unsafe fn i6db058e1c7ba1d1b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = ge64(x2, splat64(128u64));
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = orr_r(x2, splat64(128u64));
		let t3: [uint32x4_t; 8] = lo(t2);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255)));
		let t5 = x1;
		x1 = sub_r(x1, t0);
		let t6: [uint32x4_t; 8] = lo(t5);
		let t7 = add64(x0, cat_w(t6, [Z; 8]));
		sta_u8(t7, t0, t4);
		let t8 = and_r(t0, live);
		let t9 = shr64(x2, ((7u64) as u32));
		x2 = bsl_w(t8, t9, x2);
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

/// `phase_ixhash`.
#[inline(never)]
pub(super) unsafe fn i6e2e13906b1565ac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
	let mut x4 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x4 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = i2d7a9816beac3e5e(l, lid0, live, x0, x2b, x2i, x4);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(0u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x2b).wrapping_add((184u64) as usize) as *const u8, t9, 200);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t11, 200);
		let mut t13x = [0u32; 32];
		let mut t13y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
		for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
		let t14: [uint32x4_t; 8] = [vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))];
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = add64(splat64((((x2b).wrapping_add((4u64) as usize)) as usize as u64)), t26);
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
				let t43 = splat64((((((t36[32 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8)) as usize as u64));
				let t44 = splat(t37[j]);
				let t45 = splat(t38[j]);
				let t46 = splat64(((t39[32 + j] as u64) << 32 | t39[j] as u64));
				let t47 = splat(t40[j]);
				let t48 = i84de99b18c6f6850(l, lid0, splat(u32::MAX), t43, t44, t45, t46, t47);
				t41[j] = vgetq_lane_u32::<0>(t48[0]);
				t41[32 + j] = vgetq_lane_u32::<0>(t48[8]);
			}
			t34 = regs16(t41);
		} else {
			t34 = i84de99b18c6f6850(l, lid0, t7, x0, t10, t14, t23, t33);
		}
		t5 = bsl_w(t7, t34, t5);
	}
	let t49 = iota(x1i);
	let t50 = ix_on(live, t49);
	let t51 = ld_u64(x1b as *const u8, t50, 40);
	let t52 = ix_on(live, t49);
	let t53 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t52, 40);
	let t54 = splat(8u32);
	let t55 = mul_r(t54, x3);
	let t56 = add_r(t53, t55);
	let t57: [uint32x4_t; 8] = lo(t56);
	let t58 = add64(t51, cat_w(t57, [Z; 8]));
	sta_u64(t58, live, t5);
}

/// `clif_f16_length`.
#[inline(always)]
pub(super) unsafe fn i6e3fb49af8f703a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i7333baa1428770ba(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `stat_items`.
#[inline(never)]
pub(super) unsafe fn i6e6b453e20e54496(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t1, 36);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t3, 36);
	let t5 = mul_r(t2, t4);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *const u8, t6, 36);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *const u8, t8, 36);
	let t10 = mul_r(t7, t9);
	let t11 = add_r(t5, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *const u8, t12, 36);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *const u8, t14, 36);
	let t16 = mul_r(t13, t15);
	res = add_r(t11, t16);
	return res;
}

/// `kill_less`.
#[inline(never)]
pub(super) unsafe fn i6ea70dedc8a0a76c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x1);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t12, 16);
	let t14 = mul_r(t5, x2);
	let t15 = add_r(t13, t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17 = add64(t11, cat_w(t16, [Z; 8]));
	x4 = lda_u32(t17, live);
	let t18 = cne_r(x3, x4);
	let t19 = and_r(live, t18);
	{
		let t20 = clt_r(x3, x4);
		res = bsl_r(t19, t20, res);
		live = bic_r(live, t19);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t23, 16);
		let t25 = mul_r(t5, x1);
		let t26 = add_r(t24, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t22, cat_w(t27, [Z; 8]));
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t31, 16);
		let t33 = mul_r(t5, x2);
		let t34 = add_r(t32, t33);
		let t35: [uint32x4_t; 8] = lo(t34);
		let t36 = add64(t30, cat_w(t35, [Z; 8]));
		x6 = lda_u32(t36, live);
		let t37 = cne_r(x5, x6);
		let t38 = and_r(live, t37);
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = bic_r(live, t38);
		}
		if any(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `delta_touch`.
#[inline(always)]
pub(super) unsafe fn i6ec9e45baf2c6f17(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = i4495698c5e742f9c(l, lid0, live, x0, t2);
	}
}

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn i6f2a6b6b49b16ad8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `n_add`.
#[inline(never)]
pub(super) unsafe fn i700a268a2eaa4296(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(4u64));
	res = lda_u32(t3, live);
	return res;
}

/// `consolidate_pscan_items_n`.
#[inline(never)]
pub(super) unsafe fn i7050a0de9ce7f28b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	let t10 = i1a6450ccb336631b(l, lid0, live, (t6.as_ptr() as *const u8), 0u32);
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

/// `room_of_room_of_inner`.
#[inline(never)]
pub(super) unsafe fn i70aa2b1dd30a0610(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [[uint32x4_t; 16]; 8] = [[Z; 16]; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x22, mut x23] = [[Z; 8]; 4];
	let [mut x15, mut x16, mut x17, mut x18, mut x20, mut x27] = [[Z; 16]; 6];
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
	let t17 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x16, splat(u32::MAX));
	let t22 = splat64(((arg0) as usize as u64));
	let t23 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x17, splat(u32::MAX));
	let t25 = splat64(((arg0) as usize as u64));
	let t26 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t25, t26);
	let t27 = addrs_w(x18, splat(u32::MAX));
	let t28 = splat64(0u64);
	x20 = t28;
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x21) < (8u32))) { break; }
		let t29 = ((((x21) as u64)).wrapping_mul(8u64)) as usize / 8;
		x19[t29] = t28;
		let t30 = x21;
		x21 = (x21).wrapping_add(1u32);
	}
	x22 = i3c6dc8bcdedbe1e6(l, lid0, splat(u32::MAX), x16);
	x23 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t31 = live;
	loop {
		// Lanes part: each its own rounds.
		let t32 = iota(x24);
		let t33 = clt_r(t32, x22);
		t31 = and_r(t31, t33);
		if !(any(&t31)) { break; }
		let t34 = if618bfd2adfeebd2(l, lid0, t31, x16, t32);
		let t35: [uint32x4_t; 8] = lo(t34);
		ic4802c20716ddabc(l, lid0, t31, x15, t35, &mut x19);
		let t36 = and_r(t31, live);
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t37 = live;
	loop {
		// Lanes part: each its own rounds.
		let t38 = iota(x25);
		let t39 = clt_r(t38, x23);
		t37 = and_r(t37, t39);
		if !(any(&t37)) { break; }
		let t40 = iacf08d2b2463a6c2(l, lid0, t37, arg0, x17, t38);
		let t41: [uint32x4_t; 8] = lo(t40);
		let t42 = add64(x20, cat_w(t41, [Z; 8]));
		x20 = bsl_w(t37, t42, x20);
		let t43 = and_r(t37, live);
		x25 = x25.wrapping_add(x10);
	}
	x20 = i8778ca5add1051d3(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x26) < (8u32))) { break; }
		let t44 = ((((x26) as u64)).wrapping_mul(8u64)) as usize / 8;
		x27 = i8778ca5add1051d3(l, lid0, 0u32, x19[t44], x9, x10, arg8);
		if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t45 = iota(x9);
			let t46 = ceq_r(t45, t0);
			let t47 = and_r(live, t46);
			{
				let t48 = add64(x27, x20);
				let t49 = add64(x18, splat64((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64)));
				let t50: [usize; 32] = core::array::from_fn(|j| t27[j].wrapping_add(((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64)) as u64 as usize));
				sta_u64(t49, t47, t48);
			}
		}
		let t51 = x26;
		x26 = (x26).wrapping_add(1u32);
	}
}

/// `clif_f16_first_child`.
#[inline(never)]
pub(super) unsafe fn i70cef796b79cf454(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i96013961d338e66c(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = add_r(x2, t1);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `merge_count_inner`.
#[inline(never)]
pub(super) unsafe fn i713a7220b1c3d04a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [[Z; 8]; 8];
	let [mut x17, mut x16_0] = [[Z; 16]; 2];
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
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(((arg0) as usize as u64));
	let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x20) < (64u32))) { break; }
		let t26 = splat(64u32);
		let t27 = mul_r(x13, t26);
		let t28 = splat(x20);
		let t29 = add_r(t27, t28);
		let t30 = iota(x9);
		x21 = add_r(t29, t30);
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = and_r(t33, t31);
		let mut t35 = [Z; 8];
		let t36 = mvn_r(t34);
		{
			let t37 = splat(4u32);
			let t38 = mul_r(t37, x21);
			let t39 = add_r(x16_24, t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41 = add64(x16_0, cat_w(t40, [Z; 8]));
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(((0i32) as u32));
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(((0i32) as u32));
		let t45 = cne_r(x22, t44);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(t45);
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = (x18).wrapping_add(t49);
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r])));
		let mut t51 = [Z; 8];
		let t52 = mvn_r(t50);
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = (x19).wrapping_add(t54);
		x20 = (x20).wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = and_r(live, t56);
		{
			let t58 = splat(4u32);
			let t59 = mul_r(t58, x13);
			let t60 = add_r(x16_28, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x16_0, cat_w(t61, [Z; 8]));
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = mul_r(t58, x13);
			let t65 = add_r(x16_32, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(x16_0, cat_w(t66, [Z; 8]));
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `cand_key`.
#[inline(never)]
pub(super) unsafe fn i71589c25bcaf786c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t1, 24);
	let t3 = clt_r(x4, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	if any(&t5) {
		let t7: [uint32x4_t; 8];
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words8(x4);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat(t9[j]);
				let t13 = iaaf7170c2f9642d6(l, lid0, splat(u32::MAX), arg0, (x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(24)), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs8(t10);
		} else {
			t7 = i547a4a67a41f0f15(l, lid0, t5, arg0, x1b, x1i, x4);
		}
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t14 = splat(4294967295u32);
		t4 = bsl_r(t6, t14, t4);
	}
	x6 = t4;
	let t15 = splat(4294967295u32);
	let t16 = ceq_r(x6, t15);
	let mut t17 = [Z; 8];
	let t18 = and_r(live, t16);
	let t19 = bic_r(live, t16);
	{
		let t20 = splat(((0i32) as u32));
		t17 = bsl_r(t18, t20, t17);
	}
	if any(&t19) {
		let t21 = i8868aa276f57f0e9(l, lid0, t19, arg0, x2, x3, x6, &mut (*x5));
		t17 = bsl_r(t19, t21, t17);
	}
	res = t17;
	return res;
}

/// `ix_entry`.
#[inline(never)]
pub(super) unsafe fn i722b67144445c4a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((184u64) as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4 = add_r(t2, t3);
	let t5 = i1983d2922802057f(l, lid0, live, x0, t4, 8u32);
	let t6 = splat(120u32);
	let t7 = mul_r(x2, t6);
	res = add_r(t5, t7);
	return res;
}

/// `atoms_word`.
#[inline(always)]
pub(super) unsafe fn i725dada1710a1346(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1).wrapping_add(((x1) as u64)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `shape_ix_kind`.
#[inline(always)]
pub(super) unsafe fn i72c701777e822c4c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64((((64u32).wrapping_add((x1).wrapping_mul(16u32))) as u64)));
	res = lda_u32(t0, live);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7333baa1428770ba(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = i32125ed8fef2fe2f(l, lid0, live, x0, &mut (*x1), x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = (1u32).wrapping_add(x2);
	x5 = i5e6d587efb31dd87(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = i782cd39214e5e9d5(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = and_r(x3, t2);
	let t4 = mul_r(t3, x4);
	let t5 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = and_r(t5, x6);
	let t6 = eq64(x7, x6);
	let mut t7 = [Z; 16];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = (x2).wrapping_add(1u32);
		let t11 = i3b03f44e20957b99(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn i752cf2ddc3613c06(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(((0i64) as u64));
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t9, 64);
		let t11 = i686f236bf213656d(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `delta_sort_to`.
#[inline(never)]
pub(super) unsafe fn i7576c41317915b29(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		t7 = bsl_r(t8, x2, t7);
	}
	{
		t7 = bsl_r(t9, x3, t7);
	}
	res = t7;
	return res;
}

/// `clif_f16_parent`.
#[inline(never)]
pub(super) unsafe fn i75957736ece9f6bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i36353e2330ddaa7d(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = and_r(x3, splat64((1u64).wrapping_shl((32u64) as u32)));
		let t2 = ne64(t1, splat64(0u64));
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3: [uint32x4_t; 8] = lo(x3);
		let t4 = i36353e2330ddaa7d(l, lid0, t0, x0, x1, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `merge_open_inner`.
#[inline(never)]
pub(super) unsafe fn i75b170a31c30b7c4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	id6e395da864ccb39(l, lid0, (t22.as_ptr() as *const u8), 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = mvn_r(t27);
	let mut t29: [uint32x4_t; 8] = t27;
	if any(&t28) {
		let t30 = i1a6450ccb336631b(l, lid0, t28, (t22.as_ptr() as *const u8), 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = bic_r(live, t29);
	}
	if any(&live) {
		let t31 = splat64(((arg0) as usize as u64));
		let t32 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i335cdf2d5e145d93(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t34, 40);
		let t36 = ia870210322eed996(l, lid0, live, (t16.as_ptr() as *const u8), 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = i700a268a2eaa4296(l, lid0, live, (t22.as_ptr() as *const u8), 0u32);
		let t40 = mul_r(t38, t39);
		let t41 = i543239df0bdaf391(l, lid0, live, t33, t35, t40);
		icb113f1e5a3cbc44(l, lid0, live, (t16.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, x17, (t41.as_ptr() as *const u8), 0u32, 2u32, arg5);
		let t42 = i1cf5822ae9a62d6d(l, lid0, live, arg5);
		if !(t42) {
			let t43 = ieaf7b6b0948fa158(l, lid0, live, (t16.as_ptr() as *const u8), 0u32, x17);
			icab46e1ececd0ed9(l, lid0, live, x17, (t43.as_ptr() as *const u8), 0u32, arg5);
		}
	}
}

/// `delta_group_scan`.
#[inline(never)]
pub(super) unsafe fn i766ea6f109a590d2(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [[Z; 8]; 4];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x6 = t0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x7);
		let t2 = clt_r(t1, x2);
		if !(any(&t2)) { break; }
		x8 = x3.wrapping_add(x7);
		let t3 = iota(x8);
		let t4 = clt_r(t3, x2);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		{
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t8 = add_r(x1, t7);
			let t9: [uint32x4_t; 8] = lo(t8);
			let t10 = add64(x0, cat_w(t9, [Z; 8]));
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x9 = t5;
		let t12 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t13 = iota(0u32);
		x10_0 = ld_u32((t12.as_ptr() as *const u8) as *const u8, t13, 8);
		x10_4 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(4) as *const u8, t13, 8);
		let t14 = clt_r(t3, x2);
		{
			let t15 = add_r(x6, x10_0);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t17 = add_r(x1, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			let t19 = add64(x0, cat_w(t18, [Z; 8]));
			sta_u32(t19, t14, t15);
		}
		x6 = add_r(x6, x10_4);
		x7 = (x7).wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline(always)]
pub(super) unsafe fn i76a1e572c1f74cd6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i260a9cb7e7e91b08(l, lid0, live, arg0, x2);
	res = ifa3c062e7d5a68c9(l, lid0, live, t0);
	return res;
}

/// `runs_claim`.
#[inline(never)]
pub(super) unsafe fn i76a21a2a9df590a9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t12 = i80271ceade114d9a(l, lid0, t4, t5, t11);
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

/// `merge_passes_again_inner`.
#[inline(never)]
pub(super) unsafe fn i76a2d784b088f4c6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			't4: loop {
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				't5: {
					x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let mut t6: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
					if !t6 {
						t6 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					}
					if t6 {
						ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = ibc879ad4f7d891c0(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = [Z; 8];
					let t12 = and_r(live, x10);
					let t13 = bic_r(live, x10);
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
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = and_r(x10, live);
					if any(&t16) {
						(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
					}
					let mut t17 = [Z; 8];
					let t18 = and_r(live, x10);
					let t19 = bic_r(live, x10);
					if any(&t18) {
						let t20: [uint32x4_t; 8];
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t28 = ibe6ccaea00db1686(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t20 = ibe6ccaea00db1686(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_t_hop`.
#[inline(never)]
pub(super) unsafe fn i76a9ceec66b9474e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = iea075fc73dd7856a(l, lid0, live, t0, t2);
	let t4 = (((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	let t5 = ic66877c3eb8a5d9c(l, lid0, live, t3, (*((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	let t6 = add_r(x2, t1);
	res = iea075fc73dd7856a(l, lid0, live, t5, t6);
	return res;
}

/// `rr_child`.
#[inline(never)]
pub(super) unsafe fn i76c547392e2e63f0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i5475825ebef91c59(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = if965f251d04f4e67(l, lid0, t0, x0, x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = and_r(t0, t5);
		{
			res = bsl_r(t6, x3, res);
			live = bic_r(live, t6);
		}
		let t7 = and_r(t0, live);
		x3 = i3d52022d1a64dcbf(l, lid0, t7, x0, x1, x3);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i76cba35325795282(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words16(x2);
				let mut x2_j: *const u8 = (((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8);
				let t5 = words16(x3);
				let mut x3_j: u64 = ((t5[32 + j] as u64) << 32 | t5[j] as u64);
				let mut x4_j: u32 = x4;
				loop {
					if !(((x4_j) < (x1_j))) { break; }
					x3_j = ((x3_j) | (((((x2_j.wrapping_add((((x4_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl(((((16u32).wrapping_mul(x4_j)) as u64)) as u32)));
					let t6 = x4_j;
					x4_j = (x4_j).wrapping_add(1u32);
				}
				let mut t7 = words16(x3);
				t7[j] = x3_j as u32;
				t7[32 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs16(t7);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t0 = and_r(t0, t9);
		if !(any(&t0)) { break; }
		let t10 = add64(x2, splat64((((x4) as u64)).wrapping_mul(4u64)));
		let t11 = lda_u32(t10, t0);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13 = shl64(cat_w(t12, [Z; 8]), (((((16u32).wrapping_mul(x4)) as u64)) as u32));
		let t14 = orr_r(x3, t13);
		x3 = bsl_w(t0, t14, x3);
		let t15 = and_r(t0, live);
		let t16 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t17: [uint32x4_t; 8] = lo(x1);
	let t18 = shl64(cat_w(t17, [Z; 8]), ((40u64) as u32));
	let t19: [uint32x4_t; 8] = lo(x0);
	let t20 = eor_r(cat_w(t19, [Z; 8]), t18);
	x5 = mul64(t20, splat64(11400714819323198485u64));
	let t21 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t21);
	let t22 = shr64(x5, ((29u64) as u32));
	x5 = eor_r(x5, t22);
	let t23 = shr64(x5, ((32u64) as u32));
	res = lo(t23);
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[inline(never)]
pub(super) unsafe fn i774826ea536c5459(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i95a17e88e8279b5e(l, lid0, live, x0, x1);
	let t0 = splat(31u32);
	let t1 = i8f398e0b44c7a106(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	res = x3;
	return res;
}

/// `merge_xpasses_again_inner`.
#[inline(never)]
pub(super) unsafe fn i77b8725a388fd2c6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			't4: loop {
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				't5: {
					x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let mut t6: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
					if !t6 {
						t6 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					}
					if t6 {
						ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = icd1ad1738d40bd19(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = [Z; 8];
					let t12 = and_r(live, x10);
					let t13 = bic_r(live, x10);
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
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = and_r(x10, live);
					if any(&t16) {
						(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
					}
					let mut t17 = [Z; 8];
					let t18 = and_r(live, x10);
					let t19 = bic_r(live, x10);
					if any(&t18) {
						let t20: [uint32x4_t; 8];
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t28 = ide21871ddd86c050(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t20 = ide21871ddd86c050(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_t_mask`.
#[inline(never)]
pub(super) unsafe fn i782cd39214e5e9d5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = [Z; 16];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = splat64(!(0u64));
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = mul_r(x0, t0);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = sub64(t8, splat64(1u64));
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `runs_set`.
#[inline(never)]
pub(super) unsafe fn i7849c5cca2f2af3c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64((((472u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
	x4 = lda_u64(t0, live);
	let t1 = add64(x0, splat64((((376u32).wrapping_add(x2)) as u64)));
	let t2 = lda_u8(t1, live);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	let t5 = and_r(t4, live);
	if any(&t5) {
		let t6 = splat(8u32);
		let t7 = mul_r(t6, x1);
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x4, cat_w(t8, [Z; 8]));
		let t10 = add64(x0, t9);
		sta_u64(t10, live, x3);
	} else {
		let t11: [uint32x4_t; 8] = lo(x3);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x1);
		let t14: [uint32x4_t; 8] = lo(t13);
		let t15 = add64(x4, cat_w(t14, [Z; 8]));
		let t16 = add64(x0, t15);
		sta_u32(t16, live, t11);
	}
}

