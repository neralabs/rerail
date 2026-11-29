//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_label_add`.
#[inline(never)]
pub(super) unsafe fn ie0a46ac87e9a4b7b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) -> bool {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i7f54ce1435ba8d27(l, lid0, live, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = ((0i32) != 0);
		return res;
	}
	let t3 = add64(x0, splat64(56u64));
	let t4 = lda_u64(t3, live);
	let t5 = ge64(t4, splat64(1024u64));
	let t6 = and_r(live, t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = add64(x0, splat64(18768u64));
		let t9 = i968bbc1ecc30423a(l, lid0, t6, x0, x1);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t9[r]));
		let t12 = cat_w(t10, t11);
		let t13 = add64(t8, t12);
		let t14 = add64(t13, splat64((0u64).wrapping_mul(8u64)));
		let t15 = lda_u64(t14, t6);
		let t16 = eq64(t15, splat64(((-1i64) as u64)));
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = and_r(t7, live);
	if any(&t17) {
		res = ((0i32) != 0);
		return res;
	}
	i9483e46a87f9a6ed(l, lid0, live, x0);
	x3 = i968bbc1ecc30423a(l, lid0, live, x0, x1);
	let t18 = add64(x0, splat64(18768u64));
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t21 = cat_w(t19, t20);
	let t22 = add64(t18, t21);
	let t23 = add64(t22, splat64((0u64).wrapping_mul(8u64)));
	let t24 = lda_u64(t23, live);
	let t25 = eq64(t24, splat64(((-1i64) as u64)));
	let t26 = and_r(t25, live);
	if any(&t26) {
		let t27 = add64(x0, splat64(18768u64));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t30 = cat_w(t28, t29);
		let t31 = add64(t27, t30);
		let t32 = add64(t31, splat64((0u64).wrapping_mul(8u64)));
		sta_u64(t32, live, x1);
		let t33 = add64(x0, splat64(18768u64));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t36 = cat_w(t34, t35);
		let t37 = add64(t33, t36);
		let t38 = add64(t37, splat64((1u64).wrapping_mul(8u64)));
		let t39 = splat64(((0i64) as u64));
		sta_u64(t38, live, t39);
		let t40 = add64(x0, splat64(56u64));
		let t41 = lda_u64(t40, live);
		let t42 = t41;
		let t43 = add64(t41, splat64(1u64));
		sta_u64(t40, live, t43);
	} else {
		let t44 = add64(x0, splat64(18768u64));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t47 = cat_w(t45, t46);
		let t48 = add64(t44, t47);
		let t49 = add64(t48, splat64((1u64).wrapping_mul(8u64)));
		let t50 = lda_u64(t49, live);
		let t51 = eq64(t50, splat64(((0i64) as u64)));
		let t52 = and_r(t51, live);
		if any(&t52) {
			let t53 = add64(x0, splat64(72u64));
			let t54 = lda_u64(t53, live);
			let t55 = t54;
			let t56 = sub64(t54, splat64(1u64));
			sta_u64(t53, live, t56);
		}
	}
	let t57 = add64(x0, splat64(18768u64));
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t60 = cat_w(t58, t59);
	let t61 = add64(t57, t60);
	let t62 = add64(t61, splat64((1u64).wrapping_mul(8u64)));
	x4 = lda_u64(t62, live);
	let t63 = add64(x0, splat64(64u64));
	let t64 = lda_u64(t63, live);
	let t65 = mul64(splat64(2u64), x4);
	let t66 = mul64(t65, splat64(x2));
	let t67 = add64(t66, splat64((x2).wrapping_mul(x2)));
	let t68 = add64(t64, t67);
	sta_u64(t63, live, t68);
	let t69 = add64(x0, splat64(18768u64));
	let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t72 = cat_w(t70, t71);
	let t73 = add64(t69, t72);
	let t74 = add64(t73, splat64((1u64).wrapping_mul(8u64)));
	let t75 = lda_u64(t74, live);
	let t76 = add64(t75, splat64(((((x2) as i64)) as u64)));
	sta_u64(t74, live, t76);
	res = ((1i32) != 0);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ie0b151389bea2a32(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((3u32) & 31) as i32))));
	x4 = ibd3532c6f30ee236(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i32125ed8fef2fe2f(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t10 = i5e6d587efb31dd87(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = id8bec8fd8f07f0b1(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!(0u64)), t16);
			x8 = and_r(t17, splat64(!(255u64)));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(t8, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, ((8u64) as u32));
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, ((16u64) as u32));
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, ((32u64) as u32));
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				// Lanes part: each its own rounds.
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !(any(&t39)) { break; }
				let t41 = i7333baa1428770ba(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `ukl_atomic_cas`.
#[inline(always)]
pub(super) unsafe fn ie0d74a39cec436d4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let t2 = words8(x2);
	let mut t3 = [0u32; 32];
	let t4 = words8(live);
	for j in 0..32 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).compare_exchange((t1[j] as u32), (t2[j] as u32), Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `consolidate_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie11d0df3815da83d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ib4fb92e1473e244a(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `ukl_sg_shuffle_up`.
#[inline(never)]
pub(super) unsafe fn ie1c7fb03cd3b9ffd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let t2 = splat(x1);
	let t3 = words8(t2);
	let mut t4 = [0u32; 32];
	for j in 0..32 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs8(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

/// `killed_above`.
#[inline(never)]
pub(super) unsafe fn ie22636926cbb934d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	x4 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = i9a61e454f3864757(l, lid0, t0, (x0b).wrapping_add(((((x4) as u64)).wrapping_mul(64u64)) as usize), x0i, x2, x3);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		let t7 = x4;
		x4 = (x4).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_open_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie3a8f83637f3fa4e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i8b274ded068d9778(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_rows_col`.
#[inline(never)]
pub(super) unsafe fn ie3ebcf7546d715cd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 9];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = [Z; 8];
	x3 = x1;
	x4 = x2;
	let t0 = add64(x3, splat64(24u64));
	let t1 = add64(x0, t0);
	x5 = lda_u32(t1, live);
	x6 = sx64(x5);
	x7 = add64(x3, splat64(24u64));
	x8 = and_r(x7, splat64(18446744073709551608u64));
	x9 = mul64(x6, splat64(8u64));
	x10 = add64(x8, x9);
	x11 = cat_w(lo(x4), [Z; 8]);
	x12 = mul64(x11, splat64(776u64));
	x13 = add64(x10, x12);
	res = x13;
	return res;
}

/// `phase_ixhash`.
#[inline(never)]
pub(super) unsafe fn ie5af28445c5833c4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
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
				let t48 = ie822e5339ed52ae1(l, lid0, splat(u32::MAX), t43, t44, t45, t46, t47);
				t41[j] = vgetq_lane_u32::<0>(t48[0]);
				t41[32 + j] = vgetq_lane_u32::<0>(t48[8]);
			}
			t34 = regs16(t41);
		} else {
			t34 = ie822e5339ed52ae1(l, lid0, t7, x0, t10, t14, t23, t33);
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

/// `consolidate_rowsout_items_n`.
#[inline(never)]
pub(super) unsafe fn ie5bb49ca752ca7b8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = i8f5c2dc3a8947b95(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t17 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t21 = mul_r(t19, t20);
		let t22: [uint32x4_t; 8];
		let t23 = bits(&t14);
		if t23.count_ones() <= 2 {
			let t24 = words8(t16);
			let t25 = words8(t21);
			let mut t26 = [0u32; 32];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat(t24[j]);
				let t29 = splat(t25[j]);
				let t30 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs8(t26);
		} else {
			t22 = i2c2ad28c3ac66fa3(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `k0_pass_keep_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie5e433305a7ee1c4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = ic69c9fefbe79b9ed(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `chunk_rows`.
#[inline(always)]
pub(super) unsafe fn ie60d4b65558cb02c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2)));
	let t1 = add_r(x1, t0);
	let t2 = splat(2u32);
	let t3 = sub_r(t1, t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `k0_item`.
#[inline(never)]
pub(super) unsafe fn ie66399ef54c1d1d0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: [uint32x4_t; 8], x4: &mut [[uint32x4_t; 16]; 25], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i260a9cb7e7e91b08(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	let t7 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t8 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = mul_r(t9, t8);
	let t11 = add_r(t7, t10);
	let t12 = splat(2u32);
	let t13 = mul_r(t12, x3);
	let t14 = [Z; 8];
	let t15 = add_r(t13, t14);
	let t16 = splat(4u32);
	let t17 = mul_r(t16, t15);
	let t18 = add_r(t11, t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(x6, cat_w(t19, [Z; 8]));
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t22 = if776546995c2e081(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t23 = iota(0u32);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t24, 168);
	(*x4)[0] = bsl_w(live, t25, (*x4)[0]);
	let t26 = ix_on(live, t23);
	let t27 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t26, 168);
	(*x4)[1] = bsl_w(live, t27, (*x4)[1]);
	let t28 = ix_on(live, t23);
	let t29 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 168);
	(*x4)[2] = bsl_w(live, t29, (*x4)[2]);
	let t30 = ix_on(live, t23);
	let t31 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(24) as *const u8, t30, 168);
	(*x4)[3] = bsl_w(live, t31, (*x4)[3]);
	let t32 = ix_on(live, t23);
	let t33 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(32) as *const u8, t32, 168);
	(*x4)[4] = bsl_w(live, t33, (*x4)[4]);
	let t34 = ix_on(live, t23);
	let t35 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(40) as *const u8, t34, 168);
	(*x4)[5] = bsl_w(live, t35, (*x4)[5]);
	let t36 = ix_on(live, t23);
	let t37 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(48) as *const u8, t36, 168);
	(*x4)[6] = bsl_w(live, t37, (*x4)[6]);
	let t38 = ix_on(live, t23);
	let t39 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(56) as *const u8, t38, 168);
	(*x4)[7] = bsl_w(live, t39, (*x4)[7]);
	let t40 = ix_on(live, t23);
	let t41 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(64) as *const u8, t40, 168);
	(*x4)[8] = bsl_w(live, t41, (*x4)[8]);
	let t42 = ix_on(live, t23);
	let t43 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(72) as *const u8, t42, 168);
	(*x4)[9] = bsl_w(live, t43, (*x4)[9]);
	let t44 = ix_on(live, t23);
	let t45 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(80) as *const u8, t44, 168);
	(*x4)[10] = bsl_w(live, t45, (*x4)[10]);
	let t46 = ix_on(live, t23);
	let t47 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(88) as *const u8, t46, 168);
	(*x4)[11] = bsl_w(live, t47, (*x4)[11]);
	let t48 = ix_on(live, t23);
	let t49 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(96) as *const u8, t48, 168);
	(*x4)[12] = bsl_w(live, t49, (*x4)[12]);
	let t50 = ix_on(live, t23);
	let t51 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(104) as *const u8, t50, 168);
	(*x4)[13] = bsl_w(live, t51, (*x4)[13]);
	let t52 = ix_on(live, t23);
	let t53 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(112) as *const u8, t52, 168);
	(*x4)[14] = bsl_w(live, t53, (*x4)[14]);
	let t54 = ix_on(live, t23);
	let t55 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(120) as *const u8, t54, 168);
	(*x4)[15] = bsl_w(live, t55, (*x4)[15]);
	let t56 = ix_on(live, t23);
	let t57 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(128) as *const u8, t56, 168);
	(*x4)[16] = bsl_w(live, t57, (*x4)[16]);
	let t58 = ix_on(live, t23);
	let t59 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(136) as *const u8, t58, 168);
	(*x4)[17] = bsl_w(live, t59, (*x4)[17]);
	let t60 = ix_on(live, t23);
	let t61 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(144) as *const u8, t60, 168);
	(*x4)[18] = bsl_w(live, t61, (*x4)[18]);
	let t62 = ix_on(live, t23);
	let t63 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(152) as *const u8, t62, 168);
	(*x4)[19] = bsl_w(live, t63, (*x4)[19]);
	let t64 = ix_on(live, t23);
	let t65 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(160) as *const u8, t64, 168);
	(*x4)[20] = bsl_w(live, t65, (*x4)[20]);
	let t66 = ie796b11575408d11(l, lid0, live, x7, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	(*x4)[21] = bsl_w(live, t66, (*x4)[21]);
	let t67 = add64(x6, splat64(384u64));
	let t68: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((384u64) as u64 as usize));
	let t69 = ldj_u32(|j| (t68[j] as *const u8) as *const u8);
	let t70 = cat_w(lo(t69), [Z; 8]);
	(*x4)[22] = bsl_w(live, t70, (*x4)[22]);
	let t71 = add64(x6, splat64(388u64));
	let t72: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((388u64) as u64 as usize));
	let t73 = ldj_u32(|j| (t72[j] as *const u8) as *const u8);
	let t74 = cat_w(lo(t73), [Z; 8]);
	(*x4)[23] = bsl_w(live, t74, (*x4)[23]);
	let t75 = add64(x6, splat64(392u64));
	let t76: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((392u64) as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = cat_w(lo(t77), [Z; 8]);
	(*x4)[24] = bsl_w(live, t78, (*x4)[24]);
	let t79 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t80 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t81 = mul_r(t9, t80);
	let t82 = add_r(t79, t81);
	let t83 = mul_r(t12, x3);
	let t84 = splat(1u32);
	let t85 = add_r(t83, t84);
	let t86 = mul_r(t16, t85);
	let t87 = add_r(t82, t86);
	let t88: [uint32x4_t; 8] = lo(t87);
	let t89 = add64(x6, cat_w(t88, [Z; 8]));
	res = lda_u32(t89, live);
	return res;
}

/// `rows_init`.
#[inline(never)]
pub(super) unsafe fn ie67d6ae9156e5323(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t4 = splat(255u32);
		let t5 = and_r((*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[t3], t4);
		let t6 = splat((x6).wrapping_mul(776u32));
		let t7 = add_r(x2, t6);
		let t8 = [Z; 8];
		let t9 = add_r(t7, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		sta_u32(t11, live, t5);
		let t12 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[t12], t13);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
		{
			let t18 = splat(((-2147483648i32) as u32));
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(((0i32) as u32));
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat((x6).wrapping_mul(776u32));
		let t21 = add_r(x2, t20);
		let t22 = splat(4u32);
		let t23 = add_r(t21, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(x0, cat_w(t24, [Z; 8]));
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = add_r(x1, t27);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = add64(x0, cat_w(t29, [Z; 8]));
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = add_r(x1, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(x0, cat_w(t34, [Z; 8]));
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = add_r(x1, t36);
	i4dd4f7cf869276c5(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `ukl_reduce64`.
#[inline(never)]
pub(super) unsafe fn ie71897ca453534d2(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		res = add64(x1, x2);
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: [uint32x4_t; 16];
	if ((x0) == (1u32)) {
		let mut t1 = [Z; 16];
		let t2 = mvn_r(x3);
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = [Z; 16];
		let t4 = mvn_r(x3);
		{
			t3 = bsl_w(x3, x2, t3);
		}
		{
			t3 = bsl_w(t4, x1, t3);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline(always)]
pub(super) unsafe fn ie7650871d2ec2a10(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = words8(x0);
	let t1 = splat(((x1) & (31u32)));
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some((j ^ t2[j] as usize) & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs8(t3);
	return res;
}

/// `docs_module`.
#[inline(never)]
pub(super) unsafe fn ie796b11575408d11(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x1);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	res = lda_u64(t8, live);
	return res;
}

/// `clif_f16_number`.
#[inline(never)]
pub(super) unsafe fn ie7d053419dd29c7e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = i885df60e8180445f(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = i93ea146c657b2597(l, lid0, live, x0, x1, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = and_r(live, t5);
	{
		res = bsl_r(t6, x3, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t7 = i513f896305560747(l, lid0, live, x0, x1, 0u32, x2);
		x5 = lo(t7);
		let t8 = sub_r(x3, x4);
		let t9 = i93ea146c657b2597(l, lid0, live, x0, x1, 80u32);
		let t10 = mul_r(t8, t9);
		let t11 = add_r(x4, t10);
		let t12 = add_r(t11, x5);
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ie7d4cedbfdaccd81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((3u32) & 31) as i32))));
	x4 = i4631c6e7df163db5(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(t7, live);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t10 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = i885df60e8180445f(l, lid0, live, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!(0u64)), t16);
			x8 = and_r(t17, splat64(!(255u64)));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(live, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, ((8u64) as u32));
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, ((16u64) as u32));
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, ((32u64) as u32));
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				// Lanes part: each its own rounds.
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !(any(&t39)) { break; }
				let t41 = i1e66e9afe86b634c(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `own_hash`.
#[inline(never)]
pub(super) unsafe fn ie822e5339ed52ae1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x6: u32 = 0;
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x3, splat64((((x6) as u64)).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, t0);
		let t5 = i2071c6c855083c3a(l, lid0, t0, x0, x1, x2, t4);
		let t6 = i3a185f5d84a3618b(l, lid0, t0, x0, 0u64, x5, t5);
		x5 = bsl_w(t0, t6, x5);
		let t7 = and_r(t0, live);
		let t8 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `merge_sketch_items_n`.
#[inline(never)]
pub(super) unsafe fn ie883693ec580b33d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16: [uint32x4_t; 8];
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 32];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40));
				let t21 = i1b542b302d69b857(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = i9225d9aea2f3d601(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `consolidate_xpasses_items_n`.
#[inline(never)]
pub(super) unsafe fn ie8e2209fe7d4f21e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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

/// `clif_f16_end`.
#[inline(never)]
pub(super) unsafe fn ie953d231643409a4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ieeaa495cb2751c60(l, lid0, live, x0, x1, x2);
	let t0 = i7e279af59b2055ab(l, lid0, live, x0, x1, x2);
	let t1 = iea075fc73dd7856a(l, lid0, live, t0, x3);
	let t2 = add64(x1, splat64(((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t1, t3);
	return res;
}

/// `merge_sketch_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie9f853c5fbedf8ed(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ie883693ec580b33d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `ukl_max`.
#[inline(never)]
pub(super) unsafe fn iea075fc73dd7856a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `k0_atom`.
#[inline(never)]
pub(super) unsafe fn iea4f9ea94bcd560a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i5c84745ac56dd044(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = and_r(t0, t2);
		{
			res = bsl_r(t3, x8, res);
			live = bic_r(live, t3);
		}
		t0 = and_r(t0, live);
		if any(&t0) {
			let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			t0 = and_r(t0, t4);
		}
		if !(any(&t0)) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			let t8 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t7, 200);
			let t9 = iota(0u32);
			let t10 = words8(t9);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w(lo(x2), [Z; 8]);
			let t12 = words8(t9);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t9);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64(((((-1i32) as i64)) as u64));
			let t15 = words8(t9);
			stj_u64(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words8(t9);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words8(t9);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			ib4accc27c4548351(l, lid0, live, x1b, x1i, 1u32, t22);
			if !(((0i32) != 0)) { break; }
		}
		let t23 = iota(x0i);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(200)));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(200)));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = add64(splat64(((x0b) as usize as u64)), t26);
		let t28 = cat_w(lo(t27), hi(t27));
		x10 = i76c547392e2e63f0(l, lid0, live, t28, x5, 30u32);
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let mut t31 = [Z; 8];
		let t32 = and_r(live, t30);
		let t33 = bic_r(live, t30);
		{
			t31 = bsl_r(t32, t29, t31);
		}
		if any(&t33) {
			let t34 = ia723c6160b82215d(l, lid0, t33, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t31 = bsl_r(t33, t34, t31);
		}
		res = bsl_r(live, t31, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_len`.
#[inline(never)]
pub(super) unsafe fn iea80ac9899539f25(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 32);
	let t2 = [Z; 8];
	x4 = t2;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = i2c1faffbd69db481(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = and_r(t5, t7);
		t3 = and_r(t3, t8);
		if !(any(&t3)) { break; }
		let t9 = add_r(x4, x3);
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `layer_kills_n`.
#[inline(never)]
pub(super) unsafe fn ieade5784f75a55bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 64);
	let t3 = ic9090804ad4f297b(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 64);
	let t6 = i37fe9192d745a96a(l, lid0, live, t5);
	res = sub_r(t3, t6);
	return res;
}

/// `ix_of`.
#[inline(never)]
pub(super) unsafe fn ieaf7b6b0948fa158(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let mut x2_196: u32 = 0;
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60, mut x2_64, mut x2_68, mut x2_72, mut x2_76, mut x2_80, mut x2_84, mut x2_88, mut x2_92, mut x2_96, mut x2_100, mut x2_104, mut x2_108, mut x2_112, mut x2_116, mut x2_120, mut x2_124, mut x2_128, mut x2_132, mut x2_136, mut x2_140, mut x2_144, mut x2_148, mut x2_152, mut x2_156, mut x2_160, mut x2_164, mut x2_168, mut x2_172, mut x2_176, mut x2_180, mut x2_184, mut x2_188, mut x2_192] = [[Z; 8]; 49];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = ia870210322eed996(l, lid0, live, x0b, x0i);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 184);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 184);
	let t4 = ix_on(live, t1);
	x2_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 184);
	let t5 = ix_on(live, t1);
	x2_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 184);
	let t6 = ix_on(live, t1);
	x2_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 184);
	let t7 = ix_on(live, t1);
	x2_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 184);
	let t8 = ix_on(live, t1);
	x2_24 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(24) as *const u8, t8, 184);
	let t9 = ix_on(live, t1);
	x2_28 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(28) as *const u8, t9, 184);
	let t10 = ix_on(live, t1);
	x2_32 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(32) as *const u8, t10, 184);
	let t11 = ix_on(live, t1);
	x2_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t11, 184);
	let t12 = ix_on(live, t1);
	x2_40 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40) as *const u8, t12, 184);
	let t13 = ix_on(live, t1);
	x2_44 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44) as *const u8, t13, 184);
	let t14 = ix_on(live, t1);
	x2_48 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48) as *const u8, t14, 184);
	let t15 = ix_on(live, t1);
	x2_52 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52) as *const u8, t15, 184);
	let t16 = ix_on(live, t1);
	x2_56 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56) as *const u8, t16, 184);
	let t17 = ix_on(live, t1);
	x2_60 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(60) as *const u8, t17, 184);
	let t18 = ix_on(live, t1);
	x2_64 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(64) as *const u8, t18, 184);
	let t19 = ix_on(live, t1);
	x2_68 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(68) as *const u8, t19, 184);
	let t20 = ix_on(live, t1);
	x2_72 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(72) as *const u8, t20, 184);
	let t21 = ix_on(live, t1);
	x2_76 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(76) as *const u8, t21, 184);
	let t22 = ix_on(live, t1);
	x2_80 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(80) as *const u8, t22, 184);
	let t23 = ix_on(live, t1);
	x2_84 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(84) as *const u8, t23, 184);
	let t24 = ix_on(live, t1);
	x2_88 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(88) as *const u8, t24, 184);
	let t25 = ix_on(live, t1);
	x2_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t25, 184);
	let t26 = ix_on(live, t1);
	x2_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t26, 184);
	let t27 = ix_on(live, t1);
	x2_100 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(100) as *const u8, t27, 184);
	let t28 = ix_on(live, t1);
	x2_104 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(104) as *const u8, t28, 184);
	let t29 = ix_on(live, t1);
	x2_108 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(108) as *const u8, t29, 184);
	let t30 = ix_on(live, t1);
	x2_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t30, 184);
	let t31 = ix_on(live, t1);
	x2_116 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(116) as *const u8, t31, 184);
	let t32 = ix_on(live, t1);
	x2_120 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t32, 184);
	let t33 = ix_on(live, t1);
	x2_124 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(124) as *const u8, t33, 184);
	let t34 = ix_on(live, t1);
	x2_128 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(128) as *const u8, t34, 184);
	let t35 = ix_on(live, t1);
	x2_132 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(132) as *const u8, t35, 184);
	let t36 = ix_on(live, t1);
	x2_136 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(136) as *const u8, t36, 184);
	let t37 = ix_on(live, t1);
	x2_140 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(140) as *const u8, t37, 184);
	let t38 = ix_on(live, t1);
	x2_144 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(144) as *const u8, t38, 184);
	let t39 = ix_on(live, t1);
	x2_148 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(148) as *const u8, t39, 184);
	let t40 = ix_on(live, t1);
	x2_152 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(152) as *const u8, t40, 184);
	let t41 = ix_on(live, t1);
	x2_156 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(156) as *const u8, t41, 184);
	let t42 = ix_on(live, t1);
	x2_160 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(160) as *const u8, t42, 184);
	let t43 = ix_on(live, t1);
	x2_164 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(164) as *const u8, t43, 184);
	let t44 = ix_on(live, t1);
	x2_168 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(168) as *const u8, t44, 184);
	let t45 = ix_on(live, t1);
	x2_172 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(172) as *const u8, t45, 184);
	let t46 = ix_on(live, t1);
	x2_176 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(176) as *const u8, t46, 184);
	let t47 = ix_on(live, t1);
	x2_180 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(180) as *const u8, t47, 184);
	x2_184 = i21aa605487e56a14(l, lid0, live, x1);
	x2_188 = iee18d63e4ba89977(l, lid0, live, x1, x2_184);
	let t48 = splat(8u32);
	let t49 = add_r(x2_184, t48);
	let t50: [uint32x4_t; 8] = lo(t49);
	let t51 = add64(x1, cat_w(t50, [Z; 8]));
	x2_192 = lda_u32(t51, live);
	x2_196 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t52 = splat(x2_196);
		let t53 = clt_r(t52, x2_188);
		let t54 = and_r(t53, live);
		if !(any(&t54)) { break; }
		x2_196 = (x2_196).wrapping_mul(2u32);
	}
	let mut t55 = [[0u8; 200]; 32];
	let t56 = words8(x2_0);
	let t57 = words8(x2_4);
	let t58 = words8(x2_8);
	let t59 = words8(x2_12);
	let t60 = words8(x2_16);
	let t61 = words8(x2_20);
	let t62 = words8(x2_24);
	let t63 = words8(x2_28);
	let t64 = words8(x2_32);
	let t65 = words8(x2_36);
	let t66 = words8(x2_40);
	let t67 = words8(x2_44);
	let t68 = words8(x2_48);
	let t69 = words8(x2_52);
	let t70 = words8(x2_56);
	let t71 = words8(x2_60);
	let t72 = words8(x2_64);
	let t73 = words8(x2_68);
	let t74 = words8(x2_72);
	let t75 = words8(x2_76);
	let t76 = words8(x2_80);
	let t77 = words8(x2_84);
	let t78 = words8(x2_88);
	let t79 = words8(x2_92);
	let t80 = words8(x2_96);
	let t81 = words8(x2_100);
	let t82 = words8(x2_104);
	let t83 = words8(x2_108);
	let t84 = words8(x2_112);
	let t85 = words8(x2_116);
	let t86 = words8(x2_120);
	let t87 = words8(x2_124);
	let t88 = words8(x2_128);
	let t89 = words8(x2_132);
	let t90 = words8(x2_136);
	let t91 = words8(x2_140);
	let t92 = words8(x2_144);
	let t93 = words8(x2_148);
	let t94 = words8(x2_152);
	let t95 = words8(x2_156);
	let t96 = words8(x2_160);
	let t97 = words8(x2_164);
	let t98 = words8(x2_168);
	let t99 = words8(x2_172);
	let t100 = words8(x2_176);
	let t101 = words8(x2_180);
	let t102 = words8(x2_184);
	let t103 = words8(x2_188);
	let t104 = words8(x2_192);
	for j in 0..32 { (t55[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t56[j]); (t55[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t57[j]); (t55[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t58[j]); (t55[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t59[j]); (t55[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t60[j]); (t55[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t61[j]); (t55[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t62[j]); (t55[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t63[j]); (t55[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t64[j]); (t55[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t65[j]); (t55[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t66[j]); (t55[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t67[j]); (t55[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t68[j]); (t55[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t69[j]); (t55[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t70[j]); (t55[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t71[j]); (t55[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(t72[j]); (t55[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(t73[j]); (t55[j].as_mut_ptr().add(72) as *mut u32).write_unaligned(t74[j]); (t55[j].as_mut_ptr().add(76) as *mut u32).write_unaligned(t75[j]); (t55[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(t76[j]); (t55[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(t77[j]); (t55[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(t78[j]); (t55[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(t79[j]); (t55[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(t80[j]); (t55[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(t81[j]); (t55[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(t82[j]); (t55[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(t83[j]); (t55[j].as_mut_ptr().add(112) as *mut u32).write_unaligned(t84[j]); (t55[j].as_mut_ptr().add(116) as *mut u32).write_unaligned(t85[j]); (t55[j].as_mut_ptr().add(120) as *mut u32).write_unaligned(t86[j]); (t55[j].as_mut_ptr().add(124) as *mut u32).write_unaligned(t87[j]); (t55[j].as_mut_ptr().add(128) as *mut u32).write_unaligned(t88[j]); (t55[j].as_mut_ptr().add(132) as *mut u32).write_unaligned(t89[j]); (t55[j].as_mut_ptr().add(136) as *mut u32).write_unaligned(t90[j]); (t55[j].as_mut_ptr().add(140) as *mut u32).write_unaligned(t91[j]); (t55[j].as_mut_ptr().add(144) as *mut u32).write_unaligned(t92[j]); (t55[j].as_mut_ptr().add(148) as *mut u32).write_unaligned(t93[j]); (t55[j].as_mut_ptr().add(152) as *mut u32).write_unaligned(t94[j]); (t55[j].as_mut_ptr().add(156) as *mut u32).write_unaligned(t95[j]); (t55[j].as_mut_ptr().add(160) as *mut u32).write_unaligned(t96[j]); (t55[j].as_mut_ptr().add(164) as *mut u32).write_unaligned(t97[j]); (t55[j].as_mut_ptr().add(168) as *mut u32).write_unaligned(t98[j]); (t55[j].as_mut_ptr().add(172) as *mut u32).write_unaligned(t99[j]); (t55[j].as_mut_ptr().add(176) as *mut u32).write_unaligned(t100[j]); (t55[j].as_mut_ptr().add(180) as *mut u32).write_unaligned(t101[j]); (t55[j].as_mut_ptr().add(184) as *mut u32).write_unaligned(t102[j]); (t55[j].as_mut_ptr().add(188) as *mut u32).write_unaligned(t103[j]); (t55[j].as_mut_ptr().add(192) as *mut u32).write_unaligned(t104[j]); (t55[j].as_mut_ptr().add(196) as *mut u32).write_unaligned(x2_196); }
	for j in 0..32 { { res[j] = (((t55.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `row_before`.
#[inline(never)]
pub(super) unsafe fn ieb12ebb08297ed08(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32((x0b).wrapping_add((44u64) as usize) as *const u8, t2, 4160);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !(any(&t0)) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u64((x0b).wrapping_add((24u64) as usize) as *const u8, t6, 4160);
		let t8 = add64(t7, splat64(((x4) as u64)));
		x5 = lda_u8(t8, t0);
		x6 = i148ff26f8f4f67a1(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i261b1478fc95092d(l, lid0, t0, x2, x3, x5);
		let t9 = ne64(x6, x7);
		let t10 = and_r(t0, t9);
		{
			let t11 = lt64s(x6, x7);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t0, live);
		let t13 = x4;
		x4 = (x4).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t14 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = bic_r(live, live);
	}
	res
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn ieb718425dbaaf159(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		x4 = ib5642aabd443d400(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = i6521578ba54439a8(l, lid0, t5, x0, x5);
			let t8 = i5619dcdfb43554b1(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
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

/// `merge_xpasses_inner`.
#[inline(never)]
pub(super) unsafe fn iec24f1ea20f2f7da(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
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
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t35 = splat(24u32);
		x14 = ief2a7f47b6ddd250(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = and_r(live, t36);
		if any(&t37) {
			let t38 = ieea71350138890cb(l, lid0, t37, (t17.as_ptr() as *const u8), 0u32);
			let t39 = ix_on(t37, t14);
			let t40 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on(t37, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t37, t14);
			let t44 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t43, 64);
			let t45 = ix_on(t37, t14);
			let t46 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t45, 64);
			let t47 = i8f5c2dc3a8947b95(l, lid0, t37, (t17.as_ptr() as *const u8), 0u32);
			i5409ea1fad2bcd55(l, lid0, t37, (t38.as_ptr() as *const u8), 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = bic_r(live, t36);
		if any(&t48) {
			let t49 = i1f937ad230ade49f(l, lid0, t48, (t10.as_ptr() as *const u8), 0u32, x12);
			let t50 = i0e149bdfb55197f2(l, lid0, t48, (t31.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32);
			let t51 = ix_on(t48, t14);
			let t52 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t14);
			let t54 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on(t48, t14);
			let t56 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t55, 40);
			let t57 = ix_on(t48, t14);
			let t58 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t57, 40);
			let t59 = i59cad0beffe4ce0c(l, lid0, t48, (t10.as_ptr() as *const u8), 0u32);
			let t60 = ix_on(t48, t14);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = i700a268a2eaa4296(l, lid0, t48, (t17.as_ptr() as *const u8), 0u32);
			let t63 = mul_r(t61, t62);
			let t64 = sub_r(x9, x14);
			i3ecb84f9659182c1(l, lid0, t48, (t50.as_ptr() as *const u8), 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `phase_seal`.
#[inline(never)]
pub(super) unsafe fn iec32ba20d202fa3e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	x4 = lda_u32(t3, live);
	let t4 = [Z; 8];
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		let t7 = i21aa605487e56a14(l, lid0, t6, x2);
		let t8 = iee18d63e4ba89977(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = id9cd7abb8bfde04c(l, lid0, t6, x2);
		let t10 = iee18d63e4ba89977(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = add64(x2, splat64(360u64));
		sta_u32(t11, t6, x5);
		let t12 = add64(x2, splat64(364u64));
		sta_u32(t12, t6, x6);
		let t13 = i336ea059f4954a88(l, lid0, t6, x2);
		let t14 = iee18d63e4ba89977(l, lid0, t6, x2, t13);
		let t15 = add64(x2, splat64(368u64));
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = add64(t17, splat64(40u64));
		let t19 = lda_u64(t18, t6);
		let t20 = add64(x2, splat64(376u64));
		sta_u64(t20, t6, t19);
		let t21 = add64(x2, splat64(332u64));
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = and_r(t23, live);
	if any(&t24) {
		return;
	}
	let t25 = add64(x3, splat64(320u64));
	let t26 = splat64(48u64);
	sta_u64(t25, live, t26);
	let t27 = add64(x3, splat64(328u64));
	let t28 = cat_w(lo(x4), [Z; 8]);
	sta_u64(t27, live, t28);
	let t29 = i8f5c2dc3a8947b95(l, lid0, live, x1b, x1i);
	let t30 = add64(x3, splat64(336u64));
	let t31 = cat_w(lo(t29), [Z; 8]);
	sta_u64(t30, live, t31);
	let t32 = add64(x3, splat64(344u64));
	let t33 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t32, live, t33);
	let t34 = add64(x3, splat64(352u64));
	let t35 = cat_w(lo(x6), [Z; 8]);
	sta_u64(t34, live, t35);
	let t36 = ceq_r(x4, t4);
	let mut t37 = [Z; 16];
	let t38 = and_r(live, t36);
	let t39 = bic_r(live, t36);
	if any(&t38) {
		let t40 = iota(x0i);
		let t41 = ix_on(t38, t40);
		let t42 = ld_u64(x0b as *const u8, t41, 40);
		let t43 = ix_on(t38, t40);
		let t44 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t43, 40);
		let t45: [uint32x4_t; 8] = lo(x5);
		let t46: [uint32x4_t; 8] = lo(x6);
		let t47 = add64(cat_w(t45, [Z; 8]), cat_w(t46, [Z; 8]));
		let t48: [uint32x4_t; 16];
		let t49 = bits(&t38);
		if t49.count_ones() <= 2 {
			let t50 = words16(t42);
			let t51 = words8(t44);
			let t52 = words16(t47);
			let mut t53 = [0u32; 64];
			let mut t54 = t49;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = splat64((((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8)) as usize as u64));
				let t56 = splat(t51[j]);
				let t57 = splat64(((t52[32 + j] as u64) << 32 | t52[j] as u64));
				let t58 = i3ad43e02cbfd80dc(l, lid0, splat(u32::MAX), t55, t56, t57);
				t53[j] = vgetq_lane_u32::<0>(t58[0]);
				t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
			}
			t48 = regs16(t53);
		} else {
			t48 = i3ad43e02cbfd80dc(l, lid0, t38, t42, t44, t47);
		}
		t37 = bsl_w(t38, t48, t37);
	}
	{
		let t59 = splat64(0u64);
		t37 = bsl_w(t39, t59, t37);
	}
	let t60 = add64(x3, splat64(360u64));
	sta_u64(t60, live, t37);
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

/// `delta_instance`.
#[inline(never)]
pub(super) unsafe fn iee8b7f1c84c1c788(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i00ea10e7fafad117(l, lid0, splat(u32::MAX), arg5, x1);
	x4 = t0.wrapping_add((3u64).wrapping_mul(4u64) as usize);
	if ((x2) >= ((x4.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !((((x4.wrapping_add(((((x5).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) <= (x2))) { break; }
		let t1 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	let t2 = splat((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = t2;
	res = x5;
	return res;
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

/// `state_has`.
#[inline(always)]
pub(super) unsafe fn ief1708ffdee1d93c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i83afc862278b377f(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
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

/// `consolidate_ranges_items_n`.
#[inline(never)]
pub(super) unsafe fn iefd9c105874205b7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t17 = splat(8u32);
		let t18 = add_r(t16, t17);
		let t19 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t23 = mul_r(t21, t22);
		let t24: [uint32x4_t; 8];
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words8(t18);
			let t27 = words8(t23);
			let mut t28 = [0u32; 32];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = i2c2ad28c3ac66fa3(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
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

/// `merge_place_items_n`.
#[inline(never)]
pub(super) unsafe fn if18ab10bcd7c904f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((12u64) as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `room_of_room_of_items_inner`.
#[inline(never)]
pub(super) unsafe fn if3d545f5a06d6be4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i4e0560843ed06c21(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_ranges_items_n`.
#[inline(never)]
pub(super) unsafe fn if40335f89e1fd717(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = i9225d9aea2f3d601(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t17 = splat(8u32);
		let t18 = add_r(t16, t17);
		let t19 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t23 = mul_r(t21, t22);
		let t24: [uint32x4_t; 8];
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words8(t18);
			let t27 = words8(t23);
			let mut t28 = [0u32; 32];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = i2c2ad28c3ac66fa3(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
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

