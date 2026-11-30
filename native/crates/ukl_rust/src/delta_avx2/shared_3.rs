//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a7e8f346d4ce945(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4: &mut [R<2>; 25], x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = ib82d9243a71ad161(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 168);
	(*x4)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*x4)[0][r])));
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 168);
	(*x4)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*x4)[1][r])));
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 168);
	(*x4)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], (*x4)[2][r])));
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 168);
	(*x4)[3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t21[r], (*x4)[3][r])));
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 168);
	(*x4)[4] = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], (*x4)[4][r])));
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 168);
	(*x4)[5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], (*x4)[5][r])));
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 168);
	(*x4)[6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t27[r], (*x4)[6][r])));
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 168);
	(*x4)[7] = R(core::array::from_fn(|r| vbslq_u32(live[0], t29[r], (*x4)[7][r])));
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 168);
	(*x4)[8] = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], (*x4)[8][r])));
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 168);
	(*x4)[9] = R(core::array::from_fn(|r| vbslq_u32(live[0], t33[r], (*x4)[9][r])));
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 168);
	(*x4)[10] = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], (*x4)[10][r])));
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 168);
	(*x4)[11] = R(core::array::from_fn(|r| vbslq_u32(live[0], t37[r], (*x4)[11][r])));
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 168);
	(*x4)[12] = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], (*x4)[12][r])));
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 168);
	(*x4)[13] = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], (*x4)[13][r])));
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 168);
	(*x4)[14] = R(core::array::from_fn(|r| vbslq_u32(live[0], t43[r], (*x4)[14][r])));
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 168);
	(*x4)[15] = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], (*x4)[15][r])));
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 168);
	(*x4)[16] = R(core::array::from_fn(|r| vbslq_u32(live[0], t47[r], (*x4)[16][r])));
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 168);
	(*x4)[17] = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], (*x4)[17][r])));
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 168);
	(*x4)[18] = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], (*x4)[18][r])));
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 168);
	(*x4)[19] = R(core::array::from_fn(|r| vbslq_u32(live[0], t53[r], (*x4)[19][r])));
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 168);
	(*x4)[20] = R(core::array::from_fn(|r| vbslq_u32(live[0], t55[r], (*x4)[20][r])));
	let t56 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	(*x4)[21] = R(core::array::from_fn(|r| vbslq_u32(live[0], t56[r], (*x4)[21][r])));
	let t57 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[22] = R(core::array::from_fn(|r| vbslq_u32(live[0], t57[r], (*x4)[22][r])));
	let t58 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = R(core::array::from_fn(|r| vbslq_u32(live[0], t58[r], (*x4)[23][r])));
	let t59 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = R(core::array::from_fn(|r| vbslq_u32(live[0], t59[r], (*x4)[24][r])));
	let t60 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t61 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t62: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t63 = splat(1u32);
	let t64: R<1> = R([vaddq_u32(t62[0], t63[0])]);
	let t65: R<1> = R([vmulq_u32(t6[0], t64[0])]);
	let t66 = splat(t60.wrapping_add(32u32.wrapping_mul(t61)));
	let t67: R<1> = R([vaddq_u32(t66[0], t65[0])]);
	let t68 = ix_on(live, t67);
	res = ld_u32(x6 as *const u8, t68, 1);
	return res;
}

/// `phase_freeze`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1acbae37792d6ecf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7c59c0dbdd9200f0(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t2, 0u32, 0u32);
	let t3 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t3, 0u32, 0u32);
}

/// `sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b035fb820fbecc2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i10e448e6c606327b(l, lid0, live, x0);
	if !(t0) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = 0u32;
		return res;
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(8usize) as *mut u32).write_unaligned(0u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 24u32);
	i15b47feaab53df79(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 32u32);
	res = a0;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b223b44e4d94a72(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i3b0e25e7c80f11f8(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i8662c43f4e55a1aa(l, lid0, live, t4, x1, x2);
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b2a03d73231b1bc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ib57779e0cfac104c(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 16], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `merge_sketch_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b5429f03329cf3b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i6bb64fac4becbbd5(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i6bb64fac4becbbd5(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `sk_rho`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b82f67f19904546(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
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

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bb8f25b24b4b020(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = ib57779e0cfac104c(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_sort_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c9e6f19cad8c383(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i8271d1907b651ee2(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i8271d1907b651ee2(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `ukl_sg_shuffle_up_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ce004b41c940797(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `sk_label_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d3b6fefd414058f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<2> = t0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t1 = ib7c24f594b631e17(l, lid0, live, x1);
	let t2: R<1> = R([vmvnq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x3 = i6530994c99f3902c(l, lid0, live, x0, x1);
		let t4 = ix_on(live, x3);
		x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t4, 16);
		let t5 = lt64(x2_w, x4);
		let mut t6 = Z2;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x2_w[r], t6[r])));
		}
		{
			t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x4[r], t6[r])));
		}
		x2_w = t6;
		let t9 = ix_on(live, x3);
		let t10 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t9, 16);
		let t11 = ne64(t10, x1);
		let t12 = eq64(x2_w, splat64(0u64));
		let t13: R<1> = R([vorrq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(2u64) * x4;
			let t16 = t15 * x2_w;
			let t17 = x2_w * x2_w;
			let t18 = t16 - t17;
			let t19 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) - t18;
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t21 = bits(&live);
			if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t20[8 + j] as u64) << 32 | t20[j] as u64); }
			let t22 = ix_on(live, x3);
			let t23 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t22, 16);
			let t24 = t23 - x2_w;
			let t25 = words1(x3);
			stj_u64(live, t24, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t25[j] as usize * 16));
			let t26 = eq64(x4, x2_w);
			let t27: R<1> = R([vandq_u32(live[0], t26[0])]);
			{
				let t28 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
				if any(&t27) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
		}
	}
}

/// `intern_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d7cfaf229663669(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x29: u64 = 0;
	let mut x36: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x20, mut x21, mut x30, mut x33, mut x34, mut x35, mut x37, mut x38, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x53, mut x54, mut x31_0, mut x39_0, mut x40_0, mut x31_4, mut x31_8, mut x31_12, mut x31_16, mut x31_20, mut x31_24, mut x31_25, mut x31_26, mut x31_28] = [Z1; 31];
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = ib2d986b837a96856(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t16);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i45693f05a5128d5e(l, lid0, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	let t18 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x18.wrapping_sub(1u32));
	let t19 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = i8b9f583bcaa74dcc(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vmvnq_u32(t22[0])]);
	{
		let t25 = splat(x18);
		t23 = R([vbslq_u32(t22[0], t25[0], t23[0])]);
	}
	{
		let t26 = Z1;
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	x20 = t23;
	let t27 = splat(2u32);
	let t28: R<1> = R([vaddq_u32(x20[0], t27[0])]);
	let t29 = ibcbfef696fbc0c02(l, lid0, splat(u32::MAX), x17);
	let t30 = splat(2u32.wrapping_mul(t29));
	x21 = R([vaddq_u32(t28[0], t30[0])]);
	x22 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x23 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x24 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t31 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x25 = t31.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = arg8_x7.wrapping_add((3u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x28 = 0u32;
	let mut t32 = live;
	loop {
		let t33 = splat(x28);
		let t34: R<1> = R([vcltq_u32(t33[0], x21[0])]);
		t32 = R([vandq_u32(t32[0], t34[0])]);
		if !any(&t32) { break; }
		x29 = ibd4c62040336f3d6(l, lid0, t32, t15.as_ptr(), x17, x20, x21, x28, x27, x9, x10, arg8);
		x28 = x29.wrapping_shr(32u64 as u32) as u32;
		let t35 = iota(x9);
		let t36 = splat(x29 as u32);
		let t37: R<1> = R([vcltq_u32(t35[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t32[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t32[0], t37[0])]);
		if any(&t39) {
			let mut t41: R<1>;
			if all(&t39) {
				let t42 = (x27 as *const u32).add(x9 as usize);
				t41 = R([vld1q_u32(t42.add(0))]);
			} else {
				let t43 = ix_on(t39, t35);
				let t44 = x27 as *const u32;
				let mut t45 = Z1;
				let t46 = words1(t43);
				t45 = ldj_u32(|j| t44.add(t46[j] as usize) as *const u8);
				t41 = t45;
			}
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], t21[0], t38[0])]);
		}
		x30 = t38;
		x31_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x31_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x31_28 = t21;
		let t47: R<1> = R([vcneq_u32(x30[0], t21[0])]);
		let t48: R<1> = R([vandq_u32(t32[0], t47[0])]);
		if any(&t48) {
			let t49 = iefe5a11bc4207d92(l, lid0, t48, t15.as_ptr(), x17, x20, x30);
			let t50 = iota(0u32);
			let t51 = ix_on(t48, t50);
			let t52 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t51, 32);
			x31_0 = R([vbslq_u32(t48[0], t52[0], x31_0[0])]);
			let t53 = ix_on(t48, t50);
			let t54 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t53, 32);
			x31_4 = R([vbslq_u32(t48[0], t54[0], x31_4[0])]);
			let t55 = ix_on(t48, t50);
			let t56 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(8) as *const u8, t55, 32);
			x31_8 = R([vbslq_u32(t48[0], t56[0], x31_8[0])]);
			let t57 = ix_on(t48, t50);
			let t58 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(12) as *const u8, t57, 32);
			x31_12 = R([vbslq_u32(t48[0], t58[0], x31_12[0])]);
			let t59 = ix_on(t48, t50);
			let t60 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(16) as *const u8, t59, 32);
			x31_16 = R([vbslq_u32(t48[0], t60[0], x31_16[0])]);
			let t61 = ix_on(t48, t50);
			let t62 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(20) as *const u8, t61, 32);
			x31_20 = R([vbslq_u32(t48[0], t62[0], x31_20[0])]);
			let t63 = ix_on(t48, t50);
			let t64 = ld_u8((t49.as_ptr() as *const u8).wrapping_add(24) as *const u8, t63, 32);
			let t65: R<1> = R([vtstq_u32(t64[0], t64[0])]);
			x31_24 = R([vbslq_u32(t48[0], t65[0], x31_24[0])]);
			let t66 = ix_on(t48, t50);
			let t67 = ld_u8((t49.as_ptr() as *const u8).wrapping_add(25) as *const u8, t66, 32);
			let t68: R<1> = R([vtstq_u32(t67[0], t67[0])]);
			x31_25 = R([vbslq_u32(t48[0], t68[0], x31_25[0])]);
			let t69 = ix_on(t48, t50);
			let t70 = ld_u16((t49.as_ptr() as *const u8).wrapping_add(26) as *const u8, t69, 32);
			x31_26 = R([vbslq_u32(t48[0], t70[0], x31_26[0])]);
			let t71 = ix_on(t48, t50);
			let t72 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(28) as *const u8, t71, 32);
			x31_28 = R([vbslq_u32(t48[0], t72[0], x31_28[0])]);
		}
		let mut t73 = Z2;
		let t74: R<1> = R([vandq_u32(t32[0], x31_24[0])]);
		let t75: R<1> = R([vbicq_u32(t32[0], x31_24[0])]);
		if any(&t74) {
			let mut t76 = [[0u8; 32]; 8];
			let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x31_0);
			let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x31_4);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x31_8);
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(x31_12);
			let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x31_16);
			let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x31_20);
			let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x31_24);
			let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x31_25);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x31_26);
			let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x31_28);
			for j in 0..8 { (t76[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t77[j]); (t76[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t78[j]); (t76[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t79[j]); (t76[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t80[j]); (t76[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t81[j]); (t76[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t82[j]); (t76[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t83[j] != 0); (t76[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t84[j] != 0); (t76[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t85[j] as u16); (t76[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t86[j]); }
			let t87: R<2>;
			let t88 = bits(&t74);
			if t88.count_ones() <= 2 {
				let mut t89 = [0u32; 16];
				let mut t90 = t88;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					let t91: *const u8 = ((t76.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t92 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t91);
					t89[j] = vgetq_lane_u32::<0>(t92[0]);
					t89[8 + j] = vgetq_lane_u32::<0>(t92[1]);
				}
				t87 = core::mem::transmute::<[u32; 16], R<2>>(t89);
			} else {
				t87 = i1b2a03d73231b1bc(l, lid0, t74, t76.as_ptr() as *const u8, 0u32);
			}
			t73 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t87[r], t73[r])));
		}
		{
			let t93 = splat64(0u64);
			t73 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t93[r], t73[r])));
		}
		x32 = t73;
		let mut t94 = Z1;
		let t95: R<1> = R([vandq_u32(t32[0], x31_24[0])]);
		let t96: R<1> = R([vbicq_u32(t32[0], x31_24[0])]);
		if any(&t95) {
			let mut t97 = [[0u8; 32]; 8];
			let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x31_0);
			let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x31_4);
			let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x31_8);
			let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x31_12);
			let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x31_16);
			let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x31_20);
			let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x31_24);
			let t105 = core::mem::transmute::<R<1>, [u32; 8]>(x31_25);
			let t106 = core::mem::transmute::<R<1>, [u32; 8]>(x31_26);
			let t107 = core::mem::transmute::<R<1>, [u32; 8]>(x31_28);
			for j in 0..8 { (t97[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t98[j]); (t97[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t99[j]); (t97[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t100[j]); (t97[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t101[j]); (t97[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t102[j]); (t97[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t103[j]); (t97[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t104[j] != 0); (t97[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t105[j] != 0); (t97[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t106[j] as u16); (t97[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t107[j]); }
			let t108: R<1>;
			let t109 = bits(&t95);
			if t109.count_ones() <= 2 {
				let t110 = core::mem::transmute::<R<2>, [u32; 16]>(x32);
				let mut t111 = [0u32; 8];
				let mut t112 = t109;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = ((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t114 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t17.as_ptr(), t113, (t110[8 + j] as u64) << 32 | t110[j] as u64);
					t111[j] = vgetq_lane_u32::<0>(t114[0]);
				}
				t108 = core::mem::transmute::<[u32; 8], R<1>>(t111);
			} else {
				t108 = ib1927813117edc68(l, lid0, t95, t17.as_ptr(), t97.as_ptr() as *const u8, 0u32, x32);
			}
			t94 = R([vbslq_u32(t95[0], t108[0], t94[0])]);
		}
		{
			t94 = R([vbslq_u32(t96[0], t21[0], t94[0])]);
		}
		x33 = t94;
		let t115: R<1> = R([vandq_u32(x31_24[0], x31_25[0])]);
		let t116: R<1> = R([vceqq_u32(x33[0], t21[0])]);
		x34 = R([vandq_u32(t115[0], t116[0])]);
		let mut t117 = Z1;
		let t118: R<1> = R([vandq_u32(t32[0], x34[0])]);
		let t119: R<1> = R([vbicq_u32(t32[0], x34[0])]);
		{
			t117 = R([vbslq_u32(t118[0], x30[0], t117[0])]);
		}
		{
			t117 = R([vbslq_u32(t119[0], t21[0], t117[0])]);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t120 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t121 = 2u32 as usize;
			stj_u32(t32, t117, |j| t120.add(j * t121) as *mut u8);
		} else {
			let t122: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t123 = words1(t122);
			stj_u32(t32, t117, |j| (arg8_x7 as *mut u32).add(t123[j] as usize) as *mut u8);
		}
		let t124: R<1> = R([x32[0]]);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t125 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t126 = 2u32 as usize;
			stj_u32(t32, t124, |j| t125.add(j * t126) as *mut u8);
		} else {
			let t127: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t128 = words1(t127);
			stj_u32(t32, t124, |j| (arg8_x7 as *mut u32).add(t128[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t32);
		x35 = t21;
		x36 = 0u32;
		let mut t129 = t32;
		loop {
			let t130 = splat(x36);
			let t131: R<1> = R([vcgtq_u32(t35[0], t130[0])]);
			let t132: R<1> = R([vandq_u32(x34[0], t131[0])]);
			let t133: R<1> = R([vceqq_u32(x35[0], t21[0])]);
			let t134: R<1> = R([vandq_u32(t132[0], t133[0])]);
			t129 = R([vandq_u32(t129[0], t134[0])]);
			if !any(&t129) { break; }
			let mut t135 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x36) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x36)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t136: R<1> = R([x32[0]]);
				let t137 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x36).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t135 = R([vceqq_u32(t137[0], t136[0])]);
			}
			let t138: R<1> = R([vandq_u32(t129[0], t135[0])]);
			let mut t139: R<1> = t135;
			if any(&t138) {
				let t140: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x36) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t141 = splat(t140);
				let t142 = iefe5a11bc4207d92(l, lid0, t138, t15.as_ptr(), x17, x20, t141);
				let mut t143 = [[0u8; 32]; 8];
				let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x31_0);
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x31_4);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x31_8);
				let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x31_12);
				let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x31_16);
				let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x31_20);
				let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x31_24);
				let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x31_25);
				let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x31_26);
				let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x31_28);
				for j in 0..8 { (t143[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t144[j]); (t143[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t145[j]); (t143[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t146[j]); (t143[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t147[j]); (t143[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t148[j]); (t143[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t149[j]); (t143[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t150[j] != 0); (t143[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t151[j] != 0); (t143[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t152[j] as u16); (t143[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t153[j]); }
				let t154: R<1>;
				let t155 = bits(&t138);
				if t155.count_ones() <= 2 {
					let mut t156 = [0u32; 8];
					let mut t157 = t155;
					while t157 != 0 {
						let j = t157.trailing_zeros() as usize;
						t157 &= t157 - 1;
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159: *const u8 = ((t143.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t160 = id83049e4b6fbd206(l, lid0, splat(u32::MAX), t158, t159);
						t156[j] = if t160 { u32::MAX } else { 0 };
					}
					t154 = core::mem::transmute::<[u32; 8], R<1>>(t156);
				} else {
					t154 = if17d4af2348a5d8c(l, lid0, t138, t142.as_ptr() as *const u8, 0u32, t143.as_ptr() as *const u8, 0u32);
				}
				t139 = R([vbslq_u32(t138[0], t154[0], t139[0])]);
			}
			let t161: R<1> = R([vandq_u32(t129[0], t139[0])]);
			{
				let t162 = splat(x36);
				x35 = R([vbslq_u32(t161[0], t162[0], x35[0])]);
			}
			let t163: R<1> = R([vandq_u32(t129[0], live[0])]);
			let t164 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		let t165: R<1> = R([vceqq_u32(x35[0], t21[0])]);
		x37 = R([vandq_u32(x34[0], t165[0])]);
		let mut t166 = Z1;
		let t167: R<1> = R([vandq_u32(t32[0], x37[0])]);
		let t168: R<1> = R([vbicq_u32(t32[0], x37[0])]);
		if any(&t167) {
			let mut t169 = [[0u8; 32]; 8];
			let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x31_0);
			let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x31_4);
			let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x31_8);
			let t173 = core::mem::transmute::<R<1>, [u32; 8]>(x31_12);
			let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x31_16);
			let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x31_20);
			let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x31_24);
			let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x31_25);
			let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x31_26);
			let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x31_28);
			for j in 0..8 { (t169[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t170[j]); (t169[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t171[j]); (t169[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t172[j]); (t169[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t173[j]); (t169[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t174[j]); (t169[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t175[j]); (t169[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t176[j] != 0); (t169[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t177[j] != 0); (t169[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t178[j] as u16); (t169[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t179[j]); }
			let t180: R<1>;
			let t181 = bits(&t167);
			if t181.count_ones() <= 2 {
				let mut t182 = [0u32; 8];
				let mut t183 = t181;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = ((t169.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t185 = i4e49c56be9947465(l, lid0, t184);
					t182[j] = vgetq_lane_u32::<0>(t185[0]);
				}
				t180 = core::mem::transmute::<[u32; 8], R<1>>(t182);
			} else {
				t180 = i9b26401d099d4eb7(l, lid0, t167, t169.as_ptr() as *const u8, 0u32);
			}
			t166 = R([vbslq_u32(t167[0], t180[0], t166[0])]);
		}
		{
			let t186 = Z1;
			t166 = R([vbslq_u32(t168[0], t186[0], t166[0])]);
		}
		x38 = t166;
		let mut t187 = Z1;
		let t188: R<1> = R([vandq_u32(t32[0], x37[0])]);
		let t189: R<1> = R([vbicq_u32(t32[0], x37[0])]);
		{
			let t190 = splat(1u32);
			t187 = R([vbslq_u32(t188[0], t190[0], t187[0])]);
		}
		{
			let t191 = Z1;
			t187 = R([vbslq_u32(t189[0], t191[0], t187[0])]);
		}
		let t192 = ib959f363e7329cc2(l, lid0, t32, t187, x9, x10, arg8);
		let t193 = iota(0u32);
		let t194 = ix_on(t32, t193);
		x39_0 = ld_u32((t192.as_ptr() as *const u8) as *const u8, t194, 8);
		let t195 = ib959f363e7329cc2(l, lid0, t32, x38, x9, x10, arg8);
		let t196 = ix_on(t32, t193);
		x40_0 = ld_u32((t195.as_ptr() as *const u8) as *const u8, t196, 8);
		let t197: R<1>;
		let t198 = bits(&t32);
		if t198.count_ones() <= 2 {
			let mut t199 = [0u32; 8];
			let mut t200 = t198;
			while t200 != 0 {
				let j = t200.trailing_zeros() as usize;
				t200 &= t200 - 1;
				let t201 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t199[j] = t201;
			}
			t197 = core::mem::transmute::<[u32; 8], R<1>>(t199);
		} else {
			let t202 = ib4824771414547f4(l, lid0, t32, t17.as_ptr(), 32u32);
			t197 = splat(t202);
		}
		x41 = t197;
		let t203: R<1>;
		let t204 = bits(&t32);
		if t204.count_ones() <= 2 {
			let mut t205 = [0u32; 8];
			let mut t206 = t204;
			while t206 != 0 {
				let j = t206.trailing_zeros() as usize;
				t206 &= t206 - 1;
				let t207 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t205[j] = t207;
			}
			t203 = core::mem::transmute::<[u32; 8], R<1>>(t205);
		} else {
			let t208 = ib4824771414547f4(l, lid0, t32, t17.as_ptr(), 40u32);
			t203 = splat(t208);
		}
		x42 = t203;
		let t209: R<1>;
		let t210 = bits(&t32);
		if t210.count_ones() <= 2 {
			let mut t211 = [0u32; 8];
			let mut t212 = t210;
			while t212 != 0 {
				let j = t212.trailing_zeros() as usize;
				t212 &= t212 - 1;
				let t213 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t211[j] = t213;
			}
			t209 = core::mem::transmute::<[u32; 8], R<1>>(t211);
		} else {
			let t214 = ib4824771414547f4(l, lid0, t32, t17.as_ptr(), 56u32);
			t209 = splat(t214);
		}
		x43 = t209;
		let t215: R<1> = R([vaddq_u32(x41[0], x39_0[0])]);
		let t216 = splat(x23);
		let t217: R<1> = R([vcltq_u32(t215[0], t216[0])]);
		let t218: R<1> = R([vandq_u32(x37[0], t217[0])]);
		let t219: R<1> = R([vaddq_u32(x42[0], x40_0[0])]);
		let t220: R<1> = R([vaddq_u32(t219[0], x38[0])]);
		let t221 = splat(x24);
		let t222: R<1> = R([vcleq_u32(t220[0], t221[0])]);
		let t223: R<1> = R([vandq_u32(t218[0], t222[0])]);
		let t224: R<1> = R([vaddq_u32(x43[0], x39_0[0])]);
		let t225 = splat(x25);
		let t226: R<1> = R([vcltq_u32(t224[0], t225[0])]);
		x44 = R([vandq_u32(t223[0], t226[0])]);
		x45 = t21;
		let t227: R<1> = R([vandq_u32(t32[0], x44[0])]);
		if any(&t227) {
			let t228: R<1>;
			let t229 = bits(&t227);
			if t229.count_ones() <= 2 {
				let mut t230 = [0u32; 8];
				let mut t231 = t229;
				while t231 != 0 {
					let j = t231.trailing_zeros() as usize;
					t231 &= t231 - 1;
					let t232 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t230[j] = t232;
				}
				t228 = core::mem::transmute::<[u32; 8], R<1>>(t230);
			} else {
				let t233 = if4f8b1f886891105(l, lid0, t227, t17.as_ptr(), 88u32, 1u32);
				t228 = splat(t233);
			}
			let t234: R<1> = R([vaddq_u32(t228[0], x42[0])]);
			x46 = R([vaddq_u32(t234[0], x40_0[0])]);
			x47 = x31_8;
			let mut t235 = t227;
			loop {
				let mut t236 = [[0u8; 32]; 8];
				let t237 = core::mem::transmute::<R<1>, [u32; 8]>(x31_0);
				let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x31_4);
				let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x31_8);
				let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x31_12);
				let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x31_16);
				let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x31_20);
				let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x31_24);
				let t244 = core::mem::transmute::<R<1>, [u32; 8]>(x31_25);
				let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x31_26);
				let t246 = core::mem::transmute::<R<1>, [u32; 8]>(x31_28);
				for j in 0..8 { (t236[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t237[j]); (t236[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t238[j]); (t236[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t239[j]); (t236[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t240[j]); (t236[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t241[j]); (t236[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t242[j]); (t236[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t243[j] != 0); (t236[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t244[j] != 0); (t236[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t245[j] as u16); (t236[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t246[j]); }
				let t247 = t236.as_ptr() as *const u8;
				let t248 = ib57779e0cfac104c(l, lid0, t235, t247, 0u32, &mut x47, &mut x48);
				x49 = R([vbslq_u32(t235[0], t248[0], x49[0])]);
				let t249 = Z1;
				let t250: R<1> = R([vcneq_u32(t248[0], t249[0])]);
				let t251: R<1> = R([vcneq_u32(x49[0], t21[0])]);
				let t252: R<1> = R([vandq_u32(t250[0], t251[0])]);
				t235 = R([vandq_u32(t235[0], t252[0])]);
				if !any(&t235) { break; }
				x50 = 0u32;
				let mut t253 = t235;
				loop {
					let t254 = splat(x50);
					let t255: R<1> = R([vcltq_u32(t254[0], x49[0])]);
					t253 = R([vandq_u32(t253[0], t255[0])]);
					if !any(&t253) { break; }
					let t256: R<1> = R([vshlq_u32(x48[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x50) & 31) as i32)))]);
					let t257: R<1> = R([vandq_u32(t256[0], vdupq_n_u32(255))]);
					let t258 = x46;
					x46 = R([vsubq_u32(x46[0], t253[0])]);
					let t259 = words1(t258);
					stj_u8(t253, t257, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t259[j] as usize * 1));
					let t260: R<1> = R([vandq_u32(t253[0], live[0])]);
					let t261 = x50;
					x50 = x50.wrapping_add(1u32);
				}
			}
			let t262: R<1> = R([vaddq_u32(x42[0], x40_0[0])]);
			let t263: R<1> = R([vaddq_u32(t262[0], x38[0])]);
			let t264: R<1>;
			let t265 = bits(&t227);
			if t265.count_ones() <= 2 {
				let mut t266 = [0u32; 8];
				let mut t267 = t265;
				while t267 != 0 {
					let j = t267.trailing_zeros() as usize;
					t267 &= t267 - 1;
					let t268 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t266[j] = t268;
				}
				t264 = core::mem::transmute::<[u32; 8], R<1>>(t266);
			} else {
				let t269 = if4f8b1f886891105(l, lid0, t227, t17.as_ptr(), 64u32, 8u32);
				t264 = splat(t269);
			}
			let t270: R<1> = R([vaddq_u32(x41[0], x39_0[0])]);
			let t271 = splat(8u32);
			let t272: R<1> = R([vmulq_u32(t271[0], t270[0])]);
			let t273: R<1> = R([vaddq_u32(t264[0], t272[0])]);
			let t274 = cat_w(lo(t263), Z1);
			let t275 = words1(t273);
			stj_u64(t227, t274, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t275[j] as usize * 1));
			let t276: R<1>;
			let t277 = bits(&t227);
			if t277.count_ones() <= 2 {
				let mut t278 = [0u32; 8];
				let mut t279 = t277;
				while t279 != 0 {
					let j = t279.trailing_zeros() as usize;
					t279 &= t279 - 1;
					let t280 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t278[j] = t280;
				}
				t276 = core::mem::transmute::<[u32; 8], R<1>>(t278);
			} else {
				let t281 = if4f8b1f886891105(l, lid0, t227, t17.as_ptr(), 72u32, 8u32);
				t276 = splat(t281);
			}
			let t282: R<1> = R([vaddq_u32(x41[0], x39_0[0])]);
			let t283: R<1> = R([vmulq_u32(t271[0], t282[0])]);
			let t284: R<1> = R([vaddq_u32(t276[0], t283[0])]);
			let t285 = words1(t284);
			stj_u64(t227, x32, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t285[j] as usize * 1));
			let t286 = splat(x22);
			let t287: R<1> = R([vaddq_u32(t286[0], x41[0])]);
			let t288: R<1> = R([vaddq_u32(t287[0], x39_0[0])]);
			x45 = R([vbslq_u32(t227[0], t288[0], x45[0])]);
		}
		let t289 = (x26 as *mut u32).add(x9 as usize);
		if all(&t32) {
			vst1q_u32(t289.add(0), x45[0]);
		} else {
			stj_u32(t32, x45, |j| t289.add(j) as *mut u8);
		}
		let mut t290 = Z1;
		let t291: R<1> = R([vandq_u32(t32[0], x44[0])]);
		let t292: R<1> = R([vbicq_u32(t32[0], x44[0])]);
		{
			let t293 = splat(1u32);
			t290 = R([vbslq_u32(t291[0], t293[0], t290[0])]);
		}
		{
			let t294 = Z1;
			t290 = R([vbslq_u32(t292[0], t294[0], t290[0])]);
		}
		x51 = i6223205258cc3a4b(l, lid0, t32, t290, x9, x10, arg8);
		let mut t295 = Z1;
		let t296: R<1> = R([vandq_u32(t32[0], x44[0])]);
		let t297: R<1> = R([vbicq_u32(t32[0], x44[0])]);
		{
			t295 = R([vbslq_u32(t296[0], x38[0], t295[0])]);
		}
		{
			let t298 = Z1;
			t295 = R([vbslq_u32(t297[0], t298[0], t295[0])]);
		}
		x52 = i6223205258cc3a4b(l, lid0, t32, t295, x9, x10, arg8);
		i1524a186ede64168(l, lid0, t32);
		let t299 = Z1;
		let t300: R<1> = R([vceqq_u32(t35[0], t299[0])]);
		let t301: R<1> = R([vandq_u32(t32[0], t300[0])]);
		{
			let t302 = bits(&t301);
			let t303 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
			let t304 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
			let t305 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
			let mut t306 = t302;
			while t306 != 0 {
				let j = t306.trailing_zeros() as usize;
				t306 &= t306 - 1;
				i3246a152ca54efa6(l, lid0, t17.as_ptr(), x22, t303[j], x51, t304[j], t305[j], x52);
			}
		}
		i1524a186ede64168(l, lid0, t32);
		let t307: R<1> = R([vcneq_u32(x31_28[0], t21[0])]);
		let t308: R<1> = R([vandq_u32(x31_24[0], t307[0])]);
		let t309: R<1> = R([vandq_u32(t32[0], t308[0])]);
		if any(&t309) {
			x53 = x33;
			let t310: R<1> = R([vmvnq_u32(x31_25[0])]);
			let t311: R<1> = R([vceqq_u32(x33[0], t21[0])]);
			let t312: R<1> = R([vandq_u32(t310[0], t311[0])]);
			let t313: R<1> = R([vandq_u32(t309[0], t312[0])]);
			if any(&t313) {
				let mut t314 = [[0u8; 32]; 8];
				let t315 = core::mem::transmute::<R<1>, [u32; 8]>(x31_0);
				let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x31_4);
				let t317 = core::mem::transmute::<R<1>, [u32; 8]>(x31_8);
				let t318 = core::mem::transmute::<R<1>, [u32; 8]>(x31_12);
				let t319 = core::mem::transmute::<R<1>, [u32; 8]>(x31_16);
				let t320 = core::mem::transmute::<R<1>, [u32; 8]>(x31_20);
				let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x31_24);
				let t322 = core::mem::transmute::<R<1>, [u32; 8]>(x31_25);
				let t323 = core::mem::transmute::<R<1>, [u32; 8]>(x31_26);
				let t324 = core::mem::transmute::<R<1>, [u32; 8]>(x31_28);
				for j in 0..8 { (t314[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t315[j]); (t314[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t316[j]); (t314[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t317[j]); (t314[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t318[j]); (t314[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t319[j]); (t314[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t320[j]); (t314[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t321[j] != 0); (t314[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t322[j] != 0); (t314[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t323[j] as u16); (t314[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t324[j]); }
				let t325: R<1>;
				let t326 = bits(&t313);
				if t326.count_ones() <= 2 {
					let t327 = core::mem::transmute::<R<2>, [u32; 16]>(x32);
					let mut t328 = [0u32; 8];
					let mut t329 = t326;
					while t329 != 0 {
						let j = t329.trailing_zeros() as usize;
						t329 &= t329 - 1;
						let t330: *const u8 = ((t314.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t331 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t17.as_ptr(), t330, (t327[8 + j] as u64) << 32 | t327[j] as u64);
						t328[j] = vgetq_lane_u32::<0>(t331[0]);
					}
					t325 = core::mem::transmute::<[u32; 8], R<1>>(t328);
				} else {
					t325 = ib1927813117edc68(l, lid0, t313, t17.as_ptr(), t314.as_ptr() as *const u8, 0u32, x32);
				}
				x54 = t325;
				let t332: R<1> = R([vcneq_u32(x54[0], t21[0])]);
				let t333 = splat(x22);
				let t334: R<1> = R([vaddq_u32(t333[0], x41[0])]);
				let t335: R<1> = R([vaddq_u32(t334[0], x39_0[0])]);
				let t336: R<1> = R([vcltq_u32(x54[0], t335[0])]);
				let t337: R<1> = R([vandq_u32(t332[0], t336[0])]);
				let mut t338 = Z1;
				let t339: R<1> = R([vandq_u32(t313[0], t337[0])]);
				let t340: R<1> = R([vbicq_u32(t313[0], t337[0])]);
				{
					t338 = R([vbslq_u32(t339[0], x54[0], t338[0])]);
				}
				{
					t338 = R([vbslq_u32(t340[0], t299[0], t338[0])]);
				}
				x53 = R([vbslq_u32(t313[0], t338[0], x53[0])]);
			}
			let t341: R<1> = R([vbicq_u32(t309[0], t312[0])]);
			if any(&t341) {
				let t342: R<1> = R([vandq_u32(t341[0], x37[0])]);
				{
					x53 = R([vbslq_u32(t342[0], x45[0], x53[0])]);
				}
				let t343: R<1> = R([vbicq_u32(t341[0], x37[0])]);
				if any(&t343) {
					let t344: R<1> = R([vandq_u32(t343[0], x34[0])]);
					if any(&t344) {
						let t345 = ix_on(t344, x35);
						let t346 = x26 as *const u32;
						let mut t347 = Z1;
						let t348 = words1(t345);
						t347 = ldj_u32(|j| t346.add(t348[j] as usize) as *const u8);
						x53 = R([vbslq_u32(t344[0], t347[0], x53[0])]);
					}
				}
			}
			let t349 = words1(x31_28);
			stj_u32(t309, x53, |j| (x17 as *mut u8).add(t349[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t32);
		let t350: R<1> = R([vandq_u32(t32[0], live[0])]);
	}
}

/// `clif_col_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e345e2bc00b7dd2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u32 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u64 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u64 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u64 = 0;
	let mut x42: u8 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x51: u64 = 0;
	let mut x52: u8 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u8 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u8 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u64 = 0;
	let mut x84: u64 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u64 = 0;
	let [mut x9, mut x46, mut x47] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u64;
	x12 = 0u32;
	x13 = 0u64;
	x14 = 0u32;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u32;
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr(((x21 & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	x25 = i5923df5ac12442c6(l, lid0, splat(u32::MAX), x24);
	x26 = 63u32.wrapping_sub(x25);
	x27 = 1u64;
	x28 = x27.wrapping_shl(((x26 & 63u32) as u64) as u32);
	x29 = x28.wrapping_add(18446744073709551615u64);
	x30 = x29.wrapping_shl(((x21 & 63u32) as u64) as u32);
	x31 = x22.wrapping_sub(x30);
	x32 = x21.wrapping_add(x26);
	x33 = x32.wrapping_add(18446744073709551614u64 as u32);
	x34 = x31.wrapping_shr(((x33 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x26.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x35 = t0;
	x36 = x35.wrapping_add(x34);
	let t1: u32;
	if ((((x33) & (63u32))) < (32u32)) {
		t1 = (x27 as u32).wrapping_shl((x33 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x37 = t1;
	x38 = x37.wrapping_add(18446744073709551615u64 as u32);
	x7 = (x31 as u32) & x38;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x36.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x39 = t2;
	x40 = x4.wrapping_add(x39);
	x8 = (x0.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	x41 = x8 & 1u64;
	x42 = (x41 != 0u64) as u8;
	if ((((x42) as i32)) != (0i32)) {
		x43 = (x8 as u32) & (18446744073709551614u64 as u32);
		x44 = x4.wrapping_add(x43);
		x45 = x7;
		let t3: R<2>;
		let t4 = bits(&live);
		let mut t5 = [0u32; 16];
		let mut t6 = t4;
		while t6 != 0 {
			let j = t6.trailing_zeros() as usize;
			t6 &= t6 - 1;
			let t7 = i3743a8111a6dfa94(l, lid0, x0, x44, x45);
			let t8: u64 = t7;
			t5[j] = t8 as u32;
			t5[8 + j] = (t8 >> 32) as u32;
		}
		t3 = core::mem::transmute::<[u32; 16], R<2>>(t5);
		x46 = t3;
		x47 = x46;
		x9 = x47;
	} else {
		x48 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
		x10 = i5c06cd8fdc5c23b4(l, lid0, splat(u32::MAX), x0, x4, x5, x6);
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			x12 = (x0.wrapping_add((x10 as u64) as usize) as *const u32).read_unaligned();
			x13 = x12 as u64;
			x14 = (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = ((x12 as i32) as i64) as u64;
					x54 = x53;
					x16 = x54;
				} else {
					x55 = (x14 as i32) as u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x55.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x56 = t9;
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add((x17 as u64) as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = x59;
					x19 = x60;
					't10: loop {
						if !(1i32 != 0) { break; }
						't11: {
							x61 = (x18 < x19) as u8;
							if ((((x61) as i32)) != (0i32)) {
								x62 = x19.wrapping_sub(x18);
								x63 = x62.wrapping_shr(1u32 as u32);
								x64 = x18.wrapping_add(x63);
								x65 = x64;
								let t12: u32;
								if ((3u32) < (32u32)) {
									t12 = x65.wrapping_shl(3u32 as u32);
								} else {
									t12 = 0u32;
								}
								x66 = t12;
								x67 = x17.wrapping_add(x66);
								x68 = (x0.wrapping_add((x67.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
								x69 = (x68 <= x6) as u8;
								x70 = x64.wrapping_add(1u32);
								let t13: u32;
								if ((((x69) as i32)) != (0i32)) {
									t13 = x70;
								} else {
									t13 = x18;
								}
								x71 = t13;
								let t14: u32;
								if ((((x69) as i32)) != (0i32)) {
									t14 = x19;
								} else {
									t14 = x64;
								}
								x72 = t14;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't11;
							} else {
								x75 = x18;
								x20 = x75;
								break 't10;
							}
						}
					}
					x76 = x20;
					let t15: u32;
					if ((3u32) < (32u32)) {
						t15 = x76.wrapping_shl(3u32 as u32);
					} else {
						t15 = 0u32;
					}
					x77 = t15;
					x78 = x17.wrapping_add(x77);
					x79 = (x0.wrapping_add((x78.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x80 = x79 as u64;
					x81 = x80.wrapping_shl(32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			x86 = (x0.wrapping_add((x10 as u64) as usize) as *const u64).read_unaligned();
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = splat64(x88);
	}
	res = x9;
	return res;
}

/// `rel_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e669210fcfff2be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<2>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = i122bc9dbc10b6882(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f036dd376d92b34(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i0dbf0ffad259971c(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f46a5b821848f1c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i9358ee3d391b3bc3(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i7c59c0dbdd9200f0(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t20 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t21 = if0f919d1e21f7900(l, lid0, splat(u32::MAX), t18, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t19.as_ptr() as *const u32).read_unaligned().wrapping_mul(t20));
	i8bb16fd6ebc1fbf7(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	idec5723a36beba07(l, lid0, t17.as_ptr(), t21.as_ptr(), x9, x10, arg8_x7);
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f5086f597907bbb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia285a6ebcf65d0a0(l, lid0, live, x0, x1);
	}
}

/// `cand_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f7adbda96dc9de4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: R<1>, x5: &mut R<2>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x4[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia69fb77e639a383c(l, lid0, arg0, x1, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = i39ce3daad7e3eb56(l, lid0, t3, arg0, x1, x4);
		}
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t11 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t11[0], t2[0])]);
	}
	x6 = t2;
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x6[0], t12[0])]);
	let mut t14 = Z1;
	let t15: R<1> = R([vandq_u32(live[0], t13[0])]);
	let t16: R<1> = R([vbicq_u32(live[0], t13[0])]);
	{
		let t17 = splat(0i32 as u32);
		t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
	}
	if any(&t16) {
		let t18 = ie5a9bc0a1dfb18cc(l, lid0, t16, arg0, x2, x3, x6, &mut (*x5));
		t14 = R([vbslq_u32(t16[0], t18[0], t14[0])]);
	}
	res = t14;
	return res;
}

/// `ukl_max`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ffe33dbef75b232(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x1[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x0[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `rr_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2089b3824962714d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	res = ib2f6efcb1cdc0801(l, lid0, live, t1, t2, x1);
	return res;
}

/// `sk_add_shared`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20aac5d7a28eb9b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = i29557fe04999b2a7(l, lid0, live, x2);
	ia246852991200223(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i53125de833df590d(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		ib34ee0e574e03d83(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5: R<1> = R([vshlq_n_u32::<2>(t4[0])]);
	let t6: R<1> = R([vshrq_n_u32::<30>(t4[0])]);
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i71bb1b75f391f696(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z1);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20c3911fd564d54f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = R([vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))))]);
	return res;
}

/// `ukl_tg_barrier`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20df2760bcb5ce2d(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20fdf11b68c7cc01(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: *const u8) -> R<1> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t1: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t2 = splat(t1 as u32);
	let t3 = splat((t1 >> 32) as u32);
	let t4: R<1> = R([veorq_u32(x0[0], t2[0])]);
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = R([t7[0]]);
	return res;
}

/// `intern_hash_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i211cd54bd7d4bb32(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ibcbfef696fbc0c02(l, lid0, live, t0);
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232915115eac4db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 40u32);
	let t1 = icf82ceb38bc2948b(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 4u32);
	x5 = i5a8e63d4f8652547(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = icf82ceb38bc2948b(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2359ab7ea0ed9f54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `consolidate_sort_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i237ce9ce6e2f3b55(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_0: *const u8 = core::ptr::null();
	let mut x12_16: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = i9358ee3d391b3bc3(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i0aa8d24318f1973d(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12_0 = (t13.as_ptr() as *const *const u8).read_unaligned();
		x12_16 = (t13.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i85ba01970242c7aa(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), x10);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], t14[0])]);
		let t17 = splat(x12_16);
		let t18: R<1> = R([vaddq_u32(t17[0], t16[0])]);
		let t19 = words1(t18);
		stj_u32(live, t0, |j| (x12_0 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23973dd9b43cb883(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x1);
	x3 = iff585663df097ba6(l, lid0, live, x0, t0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(x0 as usize as u64);
		let t6 = ibd5da170dd778a83(l, lid0, live, t5, x3);
		x4 = icde82adcecd6e1b9(l, lid0, live, t6.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t7 = live;
		loop {
			let t8 = splat(x5);
			let t9: R<1> = R([vcneq_u32(t8[0], x3[0])]);
			t7 = R([vandq_u32(t7[0], t9[0])]);
			if !any(&t7) { break; }
			let t10 = id4ac1e30dc559dc0(l, lid0, t7, x0, x5);
			let t11 = i0b26481f7b37edce(l, lid0, t7, t10.as_ptr(), x4, x2);
			let t12: R<1> = R([vandq_u32(t7[0], t11[0])]);
			{
				let t13 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t12[0], t13[0], res[0])]);
				live = R([vbicq_u32(live[0], t12[0])]);
			}
			let t14: R<1> = R([vandq_u32(t7[0], live[0])]);
			if any(&t14) {
				x5 = (t10.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
			}
			let t15: R<1> = R([vandq_u32(t7[0], live[0])]);
			t7 = R([vandq_u32(t7[0], live[0])]);
		}
		if any(&live) {
			let t16 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t16[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_t_mask`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d466352d98c3fc(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23fa898e87babca6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i063dfadfd87d1465(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `order_rank_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i276b537fa912bb29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<1>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
					t4 = R([vmvnq_u32(t5[0])]);
				}
				x10 = t4;
				let t10: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z1;
				let t12: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t13: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i4be646d01b11fba2(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i4be646d01b11fba2(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
				}
				{
					t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
				}
				let t28 = bits(&live);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i278d7c4ee0d6a800(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id22197b571ecb72b(l, lid0, live, x0, x1, x2);
	let t1 = i89cb8ce54b744ad9(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i279add497438af22(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i832571e07e236597(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_sort_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28103d431f630f54(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i1b035fb820fbecc2(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	return res;
}

/// `consolidate_passes_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2834e5a2c8a0a279(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9358ee3d391b3bc3(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ia4a1ab86f8177c7b(l, lid0, live, x7_0, 12u32, x6_36);
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28ef393274f5b594(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 24];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	let t4 = splat(120u32);
	x16 = R([vmulq_u32(x15[0], t4[0])]);
	x7 = R([vaddq_u32(x14[0], x16[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `sk_rho`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29557fe04999b2a7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z1;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				t7[8 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs2(t7);
				let mut t8 = words1(x2);
				t8[j] = x2_j as u32;
				x2 = regs1(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = R([vsubq_u32(x2[0], t1[0])]);
	}
	let t12 = splat(1u32);
	res = R([vaddq_u32(x2[0], t12[0])]);
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29748e4104ce3d49(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ibe217721c28e2e56(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ibe217721c28e2e56(l, lid0, t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `ord_a0`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i297b8b8b38ec277c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(104usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `order_rank_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29915c65ad268927(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = ibdf36ec08983625e(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i297b8b8b38ec277c(l, lid0, live, t11.as_ptr());
		let t13 = iff8660e15ebf8219(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(92usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(t12);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()));
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `phase_ixmarks`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2996d51483348e3a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z1; 8];
	let mut x9 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x4);
	let t1 = splat(a0);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t3y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_rem(t3y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t3x.as_ptr().add(0))]);
	x7 = i5a6c8cbb42c99e4f(l, lid0, live, x0, x2, x5);
	let t4 = iaa2b090c906c4a9f(l, lid0, live, x0, x2, x5);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t7: R<1> = R([vaddq_u32(x3[0], t6[0])]);
		let t8 = ix_on(live, t7);
		x8 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = splat(8u32);
		let t10: R<1> = R([vmulq_u32(t9[0], x8[0])]);
		let t11 = splat(a2);
		let t12: R<1> = R([vaddq_u32(t11[0], t10[0])]);
		let t13 = ix_on(live, t12);
		x9 = ld_u64(a1 as *const u8, t13, 1);
		let t14 = splat(32u32);
		let t15: R<1> = R([vaddq_u32(x7[0], t14[0])]);
		let t16 = ife8caae31023a113(l, lid0, live, x0, t15, 4u32);
		let t17: R<1> = R([x9[0]]);
		let t18 = splat(a3.wrapping_sub(1u32));
		let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
		let t20 = splat(4u32);
		let t21: R<1> = R([vmulq_u32(t20[0], t19[0])]);
		let t22: R<1> = R([vaddq_u32(t16[0], t21[0])]);
		let t23 = ix_on(live, t22);
		x10 = ld_u32(x0 as *const u8, t23, 1);
		let t24 = shr64(x9, 32u64 as u32);
		let t25: R<1> = R([t24[0]]);
		let t26 = splat(!1u32);
		x11 = R([vandq_u32(t25[0], t26[0])]);
		x12 = x6;
		let mut t27 = live;
		let mut t28 = Z1;
		loop {
			let t29: R<1> = R([vcgtq_u32(x12[0], x10[0])]);
			let t30: R<1> = R([vaddq_u32(x12[0], t9[0])]);
			let t31: R<1> = R([vcgtq_u32(t30[0], x6[0])]);
			let t32: R<1> = R([vandq_u32(t29[0], t31[0])]);
			t27 = R([vandq_u32(vbicq_u32(t27[0], t28[0]), t32[0])]);
			if !any(&t27) { break; }
			let mut t33 = Z1;
			let t34: R<1> = R([vmulq_u32(x5[0], t1[0])]);
			let t35: R<1> = R([vaddq_u32(t34[0], x12[0])]);
			let t36 = splat(1u32);
			let t37: R<1> = R([vsubq_u32(t35[0], t36[0])]);
			let t38: R<1> = R([vmulq_u32(t20[0], t37[0])]);
			let t39: R<1> = R([vaddq_u32(x3[0], t38[0])]);
			let t40 = ix_on(t27, t39);
			x13 = ld_u32(a1 as *const u8, t40, 1);
			let t41: R<1> = R([vmulq_u32(t9[0], x13[0])]);
			let t42: R<1> = R([vaddq_u32(t11[0], t41[0])]);
			let t43 = ix_on(t27, t42);
			let t44 = ld_u64(a1 as *const u8, t43, 1);
			let t45 = shr64(t44, 32u64 as u32);
			let t46: R<1> = R([t45[0]]);
			let t47 = splat(!1u32);
			let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
			let t49: R<1> = R([vcneq_u32(t48[0], x11[0])]);
			let t50: R<1> = R([vandq_u32(t27[0], t49[0])]);
			if any(&t50) {
				t33 = R([vorrq_u32(t33[0], t50[0])]);
			}
			let t51: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t27[0], live[0]), t28[0]), t33[0])]);
			if any(&t51) {
				let mut t52x = [0u32; 8];
				let mut t52y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t52x.as_mut_ptr().add(8 * r), x13[r]); vst1q_u32(t52y.as_mut_ptr().add(8 * r), t1[r]); }
				for j in 0..8 { t52x[j] = (t52x[j] as u32).checked_rem(t52y[j] as u32).unwrap_or(0) as u32; }
				let t53: R<1> = R([vld1q_u32(t52x.as_ptr().add(0))]);
				let mut t54x = [0u32; 8];
				let mut t54y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t54x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t54y.as_mut_ptr().add(8 * r), t1[r]); }
				for j in 0..8 { t54x[j] = (t54x[j] as u32).checked_rem(t54y[j] as u32).unwrap_or(0) as u32; }
				let t55: R<1> = R([vld1q_u32(t54x.as_ptr().add(0))]);
				let t56 = ix_on(t51, x5);
				let t57 = x2.wrapping_add(4usize) as *const u32;
				let mut t58 = Z1;
				let t59 = words1(t56);
				t58 = ldj_u32(|j| t57.add(t59[j] as usize) as *const u8);
				let t60: R<1>;
				let t61 = bits(&t51);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<1>, [u32; 8]>(t53);
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t55);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(t58);
					let mut t66 = [0u32; 8];
					let mut t67 = t61;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68: *const u8 = (x2.wrapping_add(24usize) as *const u8).wrapping_add((t64[j] as usize).wrapping_mul(32));
						let t69 = ibd3faaeea963d9a4(l, lid0, splat(u32::MAX), x0, a4, t62[j], t63[j], t68, t65[j]);
						t66[j] = vgetq_lane_u32::<0>(t69[0]);
					}
					t60 = core::mem::transmute::<[u32; 8], R<1>>(t66);
				} else {
					t60 = i02270f29ab0d2abd(l, lid0, t51, x0, a4, t53, t55, x2.wrapping_add(24usize), x5, t58);
				}
				let t70: R<1> = R([vandq_u32(t51[0], t60[0])]);
				if any(&t70) {
					let t71 = splat(48u32);
					let t72: R<1> = R([vaddq_u32(x7[0], t71[0])]);
					let t73: R<1>;
					let t74 = bits(&t70);
					if t74.count_ones() <= 2 {
						let t75 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
						let mut t76 = [0u32; 8];
						let mut t77 = t74;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t75[j], 4u32);
							t76[j] = t78;
						}
						t73 = core::mem::transmute::<[u32; 8], R<1>>(t76);
					} else {
						t73 = ife8caae31023a113(l, lid0, t70, x0, t72, 4u32);
					}
					let t79: R<1> = R([vmulq_u32(t20[0], x6[0])]);
					let t80: R<1> = R([vaddq_u32(t73[0], t79[0])]);
					let t81 = ix_on(t70, t80);
					let t82 = ld_u32(x0 as *const u8, t81, 1);
					let t83: R<1> = R([vorrq_u32(t82[0], t36[0])]);
					let t84 = words1(t80);
					stj_u32(t70, t83, |j| (x0 as *mut u8).add(t84[j] as usize * 1));
				}
				t28 = R([vorrq_u32(t28[0], t51[0])]);
			}
			let t85: R<1> = R([vbicq_u32(vandq_u32(t27[0], live[0]), t28[0])]);
			let t86 = x12;
			x12 = R([vaddq_u32(x12[0], t85[0])]);
		}
	}
}

/// `k0_atom`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i299fe94cf2dd26f4(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x8, mut x9] = [Z1; 2];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i8676e70158cf84a8(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x8[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		{
			res = R([vbslq_u32(t3[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t4[0])]);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = sx64(x3);
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t5);
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as i64, ((t8[j] as usize).wrapping_mul(1) as u64) as i64, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as i64, (-1i32) as i64, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as i64, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as i64);
			}
		} else {
			let t13 = cat_w(lo(x2), Z1);
			i0e6e5d808e3990d6(l, lid0, live, x1b, x1i, 1u32, (*x0)[21], t13, t5, (-1i32) as i64, x4, x7);
		}
		x9 = i3ee1ea622b494770(l, lid0, live, &mut (*x0), x5, 30u32);
		let t14 = splat(4294967295u32);
		let t15: R<1> = R([vceqq_u32(x9[0], t14[0])]);
		let mut t16 = Z1;
		let t17: R<1> = R([vandq_u32(live[0], t15[0])]);
		let t18: R<1> = R([vbicq_u32(live[0], t15[0])]);
		{
			t16 = R([vbslq_u32(t17[0], t14[0], t16[0])]);
		}
		if any(&t18) {
			let t19 = i13943c64d24921f1(l, lid0, t18, &mut (*x0), x1b, x1i, x2, x3, x9, &mut (*x6));
			t16 = R([vbslq_u32(t18[0], t19[0], t16[0])]);
		}
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atoms_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29dfa8ef7b602867(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z1;
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z1;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

