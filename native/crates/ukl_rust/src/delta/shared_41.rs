//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `atom_hash`.
pub(super) unsafe fn id5848830e09731fe(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i06ea902436709e22(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo(t15);
			let t20: R<2> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words4(x1);
					let t30 = words4(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = regs4(t31);
				} else {
					t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t35 = t10 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = x6 - t35;
		}
	}
	let t38: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t39 = cne_r(t38, t3);
	let t40 = live & t39;
	{
		let t41: R<4>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = words4(x1);
			let t44 = words4(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = regs4(t45);
		} else {
			t41 = i0a4e63736ece0b4f(l, lid0, t40, x1, x2);
		}
		x1 = bsl_w(t40, t41, x1);
	}
	let t49 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t49);
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn id5a932b1465afc85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn id5db5c6602de181a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 != 0u64;
	if t0 {
		t0 = (x2 as *const u32).read_unaligned() == 4294967295u32;
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(320usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `consolidate_header_inner`.
pub(super) unsafe fn id5f34aa184b4acaa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(0usize), 1u32);
	}
}

/// `cache_hash`.
pub(super) unsafe fn id5f3bfe3600ac355(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: *const u8) -> R<2> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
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
	let t4 = x0 ^ t2;
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = lo(t7);
	return res;
}

/// `po_kind`.
pub(super) unsafe fn id6083e0096e6dcb3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i9e51a5d49d9a1b7e(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	res = if5b8ea083169c527(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, t5);
	return res;
}

/// `wv_ends_here`.
#[inline]
pub(super) unsafe fn id6832111927e4854(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x1, x2, 0u32);
	let t1 = i8b4ab68150035ed2(l, lid0, live, x0, (x1.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned(), x3);
	let t2 = if0a5a4c89b79c623(l, lid0, live, x0, t1);
	res = i3abc32d4dd4c7f9e(l, lid0, live, t2);
	return res;
}

/// `fx_inputs`.
pub(super) unsafe fn id69bfeaa6e3fcff4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 120);
	let t3 = splat(1u32);
	let t4 = cle_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 120);
	let t7 = splat(2u32);
	let t8 = ceq_r(t6, t7);
	res = t4 | t8;
	return res;
}

/// `bloom_words`.
pub(super) unsafe fn id6a5a87afdb46d2f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(10u32);
	let t1 = x0 * t0;
	let t2 = splat(63u32);
	let t3 = t1 + t2;
	x1 = R(core::array::from_fn(|r| vshlq_u32(t3[r], vdupq_n_s32(-6))));
	x2 = splat(1u32);
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = words2(x2);
				let mut x2_j: u32 = t8[j];
				loop {
					if !(x2_j < x1_j) { break; }
					x2_j = x2_j.wrapping_mul(2u32);
				}
				let mut t9 = words2(x2);
				t9[j] = x2_j as u32;
				x2 = regs2(t9);
			}
			break;
		}
		let t10 = clt_r(x2, x1);
		t4 = t4 & t10;
		if !any(&t4) { break; }
		let t11 = splat(2u32);
		let t12 = x2 * t11;
		x2 = bsl_r(t4, t12, x2);
	}
	res = x2;
	return res;
}

/// `wv_xwalk`.
pub(super) unsafe fn id767eae3d8b852db(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14 = [[0u8; 208]; 8];
	let mut x28 = [[0u8; 208]; 8];
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z2; 27];
	let [mut x19, mut x30] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x5, t7);
	let t9 = live & t8;
	{
		res = bsl_r(t9, t6, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = cne_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 120);
			let t24: R<2>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = i781c451ddbdf025e(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 120);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 120);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 120);
			let t37: R<2>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = words4(t34);
				let t40 = words2(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				t37 = i3440cf059c1b5924(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<2> = lo(t37);
			let t45 = t32 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t21);
			let t47: R<2>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = words2(x5);
				let t50 = words2(t24);
				let t51 = words2(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i8f09894f348f5fe2(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 120);
			let t57: R<2>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let t60 = words2(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t64 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = i24bb00784a5d78bb(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65 = ceq_r(x7, t7);
			let t66 = t21 & t65;
			if any(&t66) {
				let t67 = cne_r(x8, t7);
				let mut t68 = Z2;
				let t69 = t66 & t67;
				let t70 = t66 & !t67;
				if any(&t69) {
					let t71 = ibe75ddd7ea426ff3(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = bsl_r(t69, t71, t68);
				}
				{
					t68 = bsl_r(t70, t6, t68);
				}
				res = bsl_r(t66, t68, res);
				live = live & !t66;
			}
			let t72 = t21 & live;
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 120);
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words4(t74);
					let t78 = words2(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = regs2(t79);
				} else {
					t75 = i781c451ddbdf025e(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = ceq_r(t75, t82);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
				let t85: R<2>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = words4(t84);
					let t88 = words2(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = regs2(t89);
				} else {
					t85 = iac98e9ce7091c25a(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92 = ceq_r(x10, t7);
				let t93 = x9 & t92;
				let t94 = t72 & t93;
				{
					res = bsl_r(t94, t6, res);
					live = live & !t94;
				}
				let t95 = t72 & live;
				if any(&t95) {
					let mut t96 = Z2;
					let t97 = t95 & x9;
					let t98 = t95 & !x9;
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 120);
						let t101: R<2>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = words4(t100);
							let t104 = words2(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = regs2(t105);
						} else {
							t101 = icc4964c5f18c2c5d(l, lid0, t97, t100, x10);
						}
						t96 = bsl_r(t97, t101, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 120);
					let t110: R<2>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = words4(t109);
						let t113 = words2(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t117 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = regs2(t114);
					} else {
						t110 = i24bb00784a5d78bb(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 120);
					let t120: R<2>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = words4(t119);
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = regs2(t124);
					} else {
						t120 = i781c451ddbdf025e(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128 = ceq_r(t120, t127);
					let t129 = t95 & t128;
					let mut t130: R<2> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 120);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 120);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 120);
						let t137: R<2>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = words4(t134);
							let t140 = words2(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = regs2(t141);
						} else {
							t137 = i3440cf059c1b5924(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<2> = lo(t137);
						let t145 = t132 + cat_w(t144, Z2);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t146[r]), vreinterpretq_s32_u32(t147[r]))));
						t130 = bsl_r(t129, t148, t130);
					}
					x13 = t130;
					let t149 = if98810e6065349c6(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = words2(t95);
					for j in 0..8 { if t150[j] != 0 { core::ptr::copy(((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i1bd40961e2ef5ccc(l, lid0, t95, x0b, x0i, x14.as_mut_ptr() as *const u8, 0u32, x1, x5, x12);
					x15 = i4e5e18e2fe9aab18(l, lid0, t95, x14.as_mut_ptr() as *const u8, 0u32);
					let mut t151 = t95;
					loop {
						let t152 = cne_r(x15, t7);
						t151 = t151 & t152;
						if !any(&t151) { break; }
						let mut t153 = Z2;
						let t154 = t151 & x9;
						let mut t155: R<2> = x9;
						if any(&t154) {
							let t156 = cge_r(x15, x11);
							let t157 = t154 & !t156;
							let mut t158: R<2> = t156;
							if any(&t157) {
								let t159 = ix_on(t157, t0);
								let t160 = ld_u64(x0b as *const u8, t159, 120);
								let t161 = ifd16ebe0544f57d1(l, lid0, t157, t160, x10, x15);
								let t162 = !t161;
								t158 = bsl_r(t157, t162, t158);
							}
							t155 = bsl_r(t154, t158, t155);
						}
						let t163 = t151 & t155;
						if any(&t163) {
							t153 = t153 | t163;
						}
						let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t151[r], live[r]), t153[r])));
						if any(&t164) {
							let t165 = i903a3c66284ba1ea(l, lid0, t164, x0b, x0i, x1, x5, x7, x15);
							let t166 = !t165;
							let t167 = t164 & t166;
							if any(&t167) {
								t153 = t153 | t167;
							}
							let t168: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t164[r], live[r]), t153[r])));
							if any(&t168) {
								let t169 = cne_r(x12, t7);
								let t170 = t168 & t169;
								let mut t171: R<2> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t0);
									let t173 = ld_u64(x0b as *const u8, t172, 120);
									let t174 = ix_on(t170, t0);
									let t175 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t174, 120);
									let t176 = i4b9d51d18c0f8100(l, lid0, t170, t173, t175, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t177 = !t176;
									t171 = bsl_r(t170, t177, t171);
								}
								let t178 = t168 & t171;
								if any(&t178) {
									t153 = t153 | t178;
								}
								let t179: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t168[r], live[r]), t153[r])));
								if any(&t179) {
									let t180: R<2>;
									let t181 = bits(&t179);
									if t181.count_ones() <= 2 {
										let t182 = words2(x1);
										let t183 = words2(x15);
										let t184 = words4(x3);
										let t185 = words2(x4);
										let t186 = words2(x6);
										let mut t187 = [0u32; 8];
										let mut t188 = t181;
										while t188 != 0 {
											let j = t188.trailing_zeros() as usize;
											t188 &= t188 - 1;
											let t189 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t182[j], t183[j], 1i32, ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], t186[j]);
											t187[j] = t189;
										}
										t180 = regs2(t187);
									} else {
										let t190 = splat(1i32 as u32);
										t180 = i855e1c2692ab0c5d(l, lid0, t179, x0b, x0i, x1, x15, t190, x3, x4, x6);
									}
									x6 = bsl_r(t179, t180, x6);
									if x2 {
										res = bsl_r(t179, x6, res);
										live = live & !t179;
									}
								}
							}
						}
						let t191 = t151 & live;
						let t192 = i4e5e18e2fe9aab18(l, lid0, t191, x14.as_mut_ptr() as *const u8, 0u32);
						x15 = bsl_r(t191, t192, x15);
						t151 = t151 & live;
					}
					let t193 = t95 & live;
					if any(&t193) {
						let t194 = cne_r(x12, t7);
						let mut t195 = Z2;
						let t196 = t193 & t194;
						let t197 = t193 & !t194;
						if any(&t196) {
							let t198 = ibe75ddd7ea426ff3(l, lid0, t196, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t195 = bsl_r(t196, t198, t195);
						}
						{
							t195 = bsl_r(t197, x6, t195);
						}
						res = bsl_r(t193, t195, res);
						live = live & !t193;
					}
				}
			}
		}
		if any(&live) {
			let t199 = ix_on(live, t0);
			let t200 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t199, 120);
			let t201: R<2>;
			let t202 = bits(&live);
			if t202.count_ones() <= 2 {
				let t203 = words4(t200);
				let t204 = words2(x5);
				let mut t205 = [0u32; 8];
				let mut t206 = t202;
				while t206 != 0 {
					let j = t206.trailing_zeros() as usize;
					t206 &= t206 - 1;
					let t207: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t208 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t203[8 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8, t207, t204[j]);
					t205[j] = t208;
				}
				t201 = regs2(t205);
			} else {
				t201 = i9dc78484e9b0ed48(l, lid0, live, t200, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t201;
			let t209 = cne_r(x16, t7);
			let t210 = live & t209;
			if any(&t210) {
				let t211: R<2>;
				let t212 = bits(&t210);
				if t212.count_ones() <= 2 {
					let t213 = words2(x16);
					let mut t214 = [0u32; 8];
					let mut t215 = t212;
					while t215 != 0 {
						let j = t215.trailing_zeros() as usize;
						t215 &= t215 - 1;
						let t216: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t217 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t216, t213[j]);
						t214[j] = t217;
					}
					t211 = regs2(t214);
				} else {
					t211 = ib02e2bdb232ec22f(l, lid0, t210, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t211;
				let t218: R<2>;
				let t219 = bits(&t210);
				if t219.count_ones() <= 2 {
					let t220 = words2(x16);
					let mut t221 = [0u32; 8];
					let mut t222 = t219;
					while t222 != 0 {
						let j = t222.trailing_zeros() as usize;
						t222 &= t222 - 1;
						let t223: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t224 = i37f9ef6056d9171c(l, lid0, splat(u32::MAX), t223, t220[j]);
						t221[j] = t224;
					}
					t218 = regs2(t221);
				} else {
					t218 = i4a9041f1e6132c11(l, lid0, t210, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t218;
				let t225 = cge_r(x17, x18);
				let t226 = t210 & t225;
				{
					res = bsl_r(t226, t6, res);
					live = live & !t226;
				}
				let t227 = t210 & live;
				if any(&t227) {
					let t228 = ix_on(t227, t0);
					let t229 = ld_u64(x0b as *const u8, t228, 120);
					let t230: R<4>;
					let t231 = bits(&t227);
					if t231.count_ones() <= 2 {
						let t232 = words4(t229);
						let t233 = words2(x16);
						let mut t234 = [0u32; 16];
						let mut t235 = t231;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							let t236: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t237 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t232[8 + j] as u64) << 32 | t232[j] as u64) as usize as *const u8, t236, t233[j]);
							let t238: u64 = t237 as usize as u64;
							t234[j] = t238 as u32;
							t234[8 + j] = (t238 >> 32) as u32;
						}
						t230 = regs4(t234);
					} else {
						t230 = i267111b96051d50f(l, lid0, t227, t229, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t230;
					let t239 = addrs_w(x19, t227);
					x20 = x17;
					let mut t240 = t227;
					loop {
						let t241 = clt_r(x20, x18);
						t240 = t240 & t241;
						if !any(&t240) { break; }
						let mut t242 = Z2;
						let t243 = ix_on(t240, t0);
						let t244 = ld_u64(x0b as *const u8, t243, 120);
						let t245: R<4>;
						let t246 = bits(&t240);
						if t246.count_ones() <= 2 {
							let t247 = words4(t244);
							let mut t248 = [0u32; 16];
							let mut t249 = t246;
							while t249 != 0 {
								let j = t249.trailing_zeros() as usize;
								t249 &= t249 - 1;
								let t250 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t247[8 + j] as u64) << 32 | t247[j] as u64) as usize as *const u8);
								let t251: u64 = t250 as usize as u64;
								t248[j] = t251 as u32;
								t248[8 + j] = (t251 >> 32) as u32;
							}
							t245 = regs4(t248);
						} else {
							t245 = i2f5f39f1efc582e8(l, lid0, t240, t244);
						}
						i2d4adda9c378ce6a(l, lid0, t240, t245, 1u32);
						let t252 = idc4b15063ca4ff9a(l, lid0, t240, x0b, x0i, x1, x19, x20);
						let t253 = !t252;
						let t254 = t240 & t253;
						if any(&t254) {
							t242 = t242 | t254;
						}
						let t255: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t240[r], live[r]), t242[r])));
						if any(&t255) {
							let t256: R<2>;
							let t257 = bits(&t255);
							if t257.count_ones() <= 2 {
								let t258 = words4(x19);
								let t259 = words2(x20);
								let mut t260 = [0u32; 8];
								let mut t261 = t257;
								while t261 != 0 {
									let j = t261.trailing_zeros() as usize;
									t261 &= t261 - 1;
									let t262 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t258[8 + j] as u64) << 32 | t258[j] as u64) as usize as *const u8, t259[j]);
									t260[j] = t262 as u32;
								}
								t256 = regs2(t260);
							} else {
								t256 = i3a9a1e2bf6fa96be(l, lid0, t255, x19, x20);
							}
							let t263: R<2>;
							let t264 = bits(&t255);
							if t264.count_ones() <= 2 {
								let t265 = words2(x1);
								let t266 = words2(x20);
								let t267 = words2(t256);
								let t268 = words4(x3);
								let t269 = words2(x4);
								let t270 = words2(x6);
								let mut t271 = [0u32; 8];
								let mut t272 = t264;
								while t272 != 0 {
									let j = t272.trailing_zeros() as usize;
									t272 &= t272 - 1;
									let t273 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t265[j], t266[j], t267[j] as i32, ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j], t270[j]);
									t271[j] = t273;
								}
								t263 = regs2(t271);
							} else {
								t263 = i855e1c2692ab0c5d(l, lid0, t255, x0b, x0i, x1, x20, t256, x3, x4, x6);
							}
							x6 = bsl_r(t255, t263, x6);
							if x2 {
								res = bsl_r(t255, x6, res);
								live = live & !t255;
							}
						}
						let t274 = t240 & live;
						let t275 = x20;
						x20 = x20 - t274;
						t240 = t240 & live;
					}
					let t276 = t227 & live;
					if any(&t276) {
						res = bsl_r(t276, x6, res);
						live = live & !t276;
					}
				}
			}
			if any(&live) {
				let t277: R<2>;
				let t278 = bits(&live);
				if t278.count_ones() <= 2 {
					let mut t279 = [0u32; 8];
					let mut t280 = t278;
					while t280 != 0 {
						let j = t280.trailing_zeros() as usize;
						t280 &= t280 - 1;
						let t281: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t282 = ie1b68fc475318d13(l, lid0, splat(u32::MAX), t281);
						t279[j] = if t282 { u32::MAX } else { 0 };
					}
					t277 = regs2(t279);
				} else {
					t277 = id69bfeaa6e3fcff4(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t283 = !t277;
				let t284 = live & t283;
				{
					res = bsl_r(t284, t6, res);
					live = live & !t284;
				}
				if any(&live) {
					let t285 = ix_on(live, t0);
					let t286 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t285, 120);
					let t287: R<2>;
					let t288 = bits(&live);
					if t288.count_ones() <= 2 {
						let t289 = words4(t286);
						let t290 = words2(x5);
						let mut t291 = [0u32; 8];
						let mut t292 = t288;
						while t292 != 0 {
							let j = t292.trailing_zeros() as usize;
							t292 &= t292 - 1;
							let t293 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t289[8 + j] as u64) << 32 | t289[j] as u64) as usize as *const u8, t290[j], 2u32);
							t291[j] = t293;
						}
						t287 = regs2(t291);
					} else {
						t287 = iac98e9ce7091c25a(l, lid0, live, t286, x5, 2u32);
					}
					x21 = bsl_r(live, t287, x21);
					let t294 = ix_on(live, t0);
					let t295 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t294, 120);
					let t296: R<2>;
					let t297 = bits(&live);
					if t297.count_ones() <= 2 {
						let t298 = words4(t295);
						let t299 = words2(x5);
						let mut t300 = [0u32; 8];
						let mut t301 = t297;
						while t301 != 0 {
							let j = t301.trailing_zeros() as usize;
							t301 &= t301 - 1;
							let t302 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t298[8 + j] as u64) << 32 | t298[j] as u64) as usize as *const u8, t299[j], 3u32);
							t300[j] = t302;
						}
						t296 = regs2(t300);
					} else {
						t296 = iac98e9ce7091c25a(l, lid0, live, t295, x5, 3u32);
					}
					x22 = t296;
					let t303 = ix_on(live, t0);
					let t304 = ld_u64(x0b as *const u8, t303, 120);
					let t305: R<2>;
					let t306 = bits(&live);
					if t306.count_ones() <= 2 {
						let t307 = words4(t304);
						let t308 = words2(x21);
						let mut t309 = [0u32; 8];
						let mut t310 = t306;
						while t310 != 0 {
							let j = t310.trailing_zeros() as usize;
							t310 &= t310 - 1;
							let t311 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t307[8 + j] as u64) << 32 | t307[j] as u64) as usize as *const u8, t308[j]);
							t309[j] = vgetq_lane_u32::<0>(t311[0]);
						}
						t305 = regs2(t309);
					} else {
						t305 = icc4964c5f18c2c5d(l, lid0, live, t304, x21);
					}
					x23 = t305;
					let t312 = ix_on(live, t0);
					let t313 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t312, 120);
					let t314: R<2>;
					let t315 = bits(&live);
					if t315.count_ones() <= 2 {
						let t316 = words4(t313);
						let t317 = words2(x1);
						let mut t318 = [0u32; 8];
						let mut t319 = t315;
						while t319 != 0 {
							let j = t319.trailing_zeros() as usize;
							t319 &= t319 - 1;
							let t320 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t316[8 + j] as u64) << 32 | t316[j] as u64) as usize as *const u8, t317[j]);
							t318[j] = if t320 { u32::MAX } else { 0 };
						}
						t314 = regs2(t318);
					} else {
						t314 = i263e13c2604cb973(l, lid0, live, t313, x1);
					}
					let mut t321 = Z2;
					let t322 = live & t314;
					let t323 = live & !t314;
					{
						let t324 = splat((-1i32) as u32);
						t321 = bsl_r(t322, t324, t321);
					}
					{
						let t325 = splat(1i32 as u32);
						t321 = bsl_r(t323, t325, t321);
					}
					x24 = t321;
					let t326: R<2>;
					let t327 = bits(&live);
					if t327.count_ones() <= 2 {
						let mut t328 = [0u32; 8];
						let mut t329 = t327;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = i706233bc64b08379(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t328[j] = vgetq_lane_u32::<0>(t330[0]);
						}
						t326 = regs2(t328);
					} else {
						t326 = ic527d3cc2ad0c658(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t326, x25);
					let t331: R<2>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let t333 = words2(x24);
						let t334 = words2(x25);
						let mut t335 = [0u32; 8];
						let mut t336 = t332;
						while t336 != 0 {
							let j = t336.trailing_zeros() as usize;
							t336 &= t336 - 1;
							let t337: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t338 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t337, t333[j] as i32, t334[j] != 0);
							t335[j] = if t338 { u32::MAX } else { 0 };
						}
						t331 = regs2(t335);
					} else {
						t331 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t331;
					let t339: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t340: R<2>;
					let t341 = bits(&live);
					if t341.count_ones() <= 2 {
						let t342 = words2(t339);
						let t343 = words2(x25);
						let mut t344 = [0u32; 8];
						let mut t345 = t341;
						while t345 != 0 {
							let j = t345.trailing_zeros() as usize;
							t345 &= t345 - 1;
							let t346: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t347 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t346, t342[j] as i32, t343[j] != 0);
							t344[j] = if t347 { u32::MAX } else { 0 };
						}
						t340 = regs2(t344);
					} else {
						t340 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t339, x25);
					}
					x27 = t340;
					let t348 = ceq_r(x22, t7);
					let t349 = live & t348;
					if any(&t349) {
						let t350 = ceq_r(x21, t7);
						let t351 = !x27;
						let t352 = t350 | t351;
						let t353 = t349 & t352;
						{
							res = bsl_r(t353, t6, res);
							live = live & !t353;
						}
						let t354 = t349 & live;
						if any(&t354) {
							let t355 = ix_on(t354, t0);
							let t356 = ld_u64(x0b as *const u8, t355, 120);
							let t357 = i4adc73ec7020fc0b(l, lid0, t354, t356, x21);
							let t358 = words2(t354);
							for j in 0..8 { if t358[j] != 0 { core::ptr::copy(((t357.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x29 = i4e5e18e2fe9aab18(l, lid0, t354, x28.as_mut_ptr() as *const u8, 0u32);
							let mut t359 = t354;
							loop {
								let t360 = cne_r(x29, t7);
								t359 = t359 & t360;
								if !any(&t359) { break; }
								let mut t361 = Z2;
								let t362 = i903a3c66284ba1ea(l, lid0, t359, x0b, x0i, x1, x5, x21, x29);
								let t363 = !t362;
								let t364 = t359 & !t363;
								let mut t365: R<2> = t363;
								if any(&t364) {
									let t366 = i8e05d5cb68fcc2c9(l, lid0, t364, x0b, x0i, x1, x5, x29, -1i32);
									let t367 = !t366;
									t365 = bsl_r(t364, t367, t365);
								}
								let t368 = t359 & t365;
								if any(&t368) {
									t361 = t361 | t368;
								}
								let t369: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t359[r], live[r]), t361[r])));
								if any(&t369) {
									let t370: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t371: R<2>;
									let t372 = bits(&t369);
									if t372.count_ones() <= 2 {
										let t373 = words2(x1);
										let t374 = words2(x29);
										let t375 = words2(t370);
										let t376 = words4(x3);
										let t377 = words2(x4);
										let t378 = words2(x6);
										let mut t379 = [0u32; 8];
										let mut t380 = t372;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t373[j], t374[j], t375[j] as i32, ((t376[8 + j] as u64) << 32 | t376[j] as u64) as usize as *const u8, t377[j], t378[j]);
											t379[j] = t381;
										}
										t371 = regs2(t379);
									} else {
										t371 = i855e1c2692ab0c5d(l, lid0, t369, x0b, x0i, x1, x29, t370, x3, x4, x6);
									}
									x6 = bsl_r(t369, t371, x6);
									if x2 {
										res = bsl_r(t369, x6, res);
										live = live & !t369;
									}
								}
								let t382 = t359 & live;
								let t383 = i4e5e18e2fe9aab18(l, lid0, t382, x28.as_mut_ptr() as *const u8, 0u32);
								x29 = bsl_r(t382, t383, x29);
								t359 = t359 & live;
							}
							let t384 = t354 & live;
							if any(&t384) {
								res = bsl_r(t384, x6, res);
								live = live & !t384;
							}
						}
					}
					if any(&live) {
						let t385 = ix_on(live, t0);
						let t386 = ld_u64(x0b as *const u8, t385, 120);
						let t387: R<4>;
						let t388 = bits(&live);
						if t388.count_ones() <= 2 {
							let t389 = words4(t386);
							let mut t390 = [0u32; 16];
							let mut t391 = t388;
							while t391 != 0 {
								let j = t391.trailing_zeros() as usize;
								t391 &= t391 - 1;
								let t392 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t389[8 + j] as u64) << 32 | t389[j] as u64) as usize as *const u8);
								let t393: u64 = t392 as usize as u64;
								t390[j] = t393 as u32;
								t390[8 + j] = (t393 >> 32) as u32;
							}
							t387 = regs4(t390);
						} else {
							t387 = i2f5f39f1efc582e8(l, lid0, live, t386);
						}
						x30 = t387;
						let t394 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t395 = Z2;
						let t396 = live & x26;
						let t397 = live & !x26;
						if any(&t396) {
							let t398 = ix_on(t396, t0);
							let t399 = ld_u64(x0b as *const u8, t398, 120);
							let t400: R<2>;
							let t401 = bits(&t396);
							if t401.count_ones() <= 2 {
								let t402 = words4(t399);
								let t403 = words2(x22);
								let mut t404 = [0u32; 8];
								let mut t405 = t401;
								while t405 != 0 {
									let j = t405.trailing_zeros() as usize;
									t405 &= t405 - 1;
									let t406 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t402[8 + j] as u64) << 32 | t402[j] as u64) as usize as *const u8, t403[j]);
									t404[j] = vgetq_lane_u32::<0>(t406[0]);
								}
								t400 = regs2(t404);
							} else {
								t400 = icc4964c5f18c2c5d(l, lid0, t396, t399, x22);
							}
							t395 = bsl_r(t396, t400, t395);
						}
						{
							t395 = bsl_r(t397, x23, t395);
						}
						x32 = bsl_r(live, t395, x32);
						let mut t407 = live;
						loop {
							let t408 = clt_r(x31, x32);
							t407 = t407 & t408;
							if !any(&t407) { break; }
							let mut t409 = Z2;
							i2d4adda9c378ce6a(l, lid0, t407, x30, 1u32);
							let t410 = ix_on(t407, t0);
							let t411 = ld_u64(x0b as *const u8, t410, 120);
							let t412 = ifd16ebe0544f57d1(l, lid0, t407, t411, x22, x31);
							let t413 = !t412;
							let t414 = t407 & !t413;
							let mut t415: R<2> = t413;
							if any(&t414) {
								let t416 = i903a3c66284ba1ea(l, lid0, t414, x0b, x0i, x1, x5, x22, x31);
								let t417 = !t416;
								t415 = bsl_r(t414, t417, t415);
							}
							let t418 = t407 & !t415;
							let mut t419: R<2> = t415;
							if any(&t418) {
								let t420 = i8e05d5cb68fcc2c9(l, lid0, t418, x0b, x0i, x1, x5, x31, 1i32);
								let t421 = !t420;
								t419 = bsl_r(t418, t421, t419);
							}
							let t422 = t407 & t419;
							if any(&t422) {
								t409 = t409 | t422;
							}
							let t423: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t407[r], live[r]), t409[r])));
							if any(&t423) {
								let t424: R<2>;
								let t425 = bits(&t423);
								if t425.count_ones() <= 2 {
									let t426 = words2(x1);
									let t427 = words2(x31);
									let t428 = words2(x24);
									let t429 = words4(x3);
									let t430 = words2(x4);
									let t431 = words2(x6);
									let mut t432 = [0u32; 8];
									let mut t433 = t425;
									while t433 != 0 {
										let j = t433.trailing_zeros() as usize;
										t433 &= t433 - 1;
										let t434 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t426[j], t427[j], t428[j] as i32, ((t429[8 + j] as u64) << 32 | t429[j] as u64) as usize as *const u8, t430[j], t431[j]);
										t432[j] = t434;
									}
									t424 = regs2(t432);
								} else {
									t424 = i855e1c2692ab0c5d(l, lid0, t423, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t423, t424, x6);
								if x2 {
									res = bsl_r(t423, x6, res);
									live = live & !t423;
								}
							}
							let t435 = t407 & live;
							let t436 = x31;
							x31 = x31 - t435;
							t407 = t407 & live;
						}
						if any(&live) {
							let t437 = ceq_r(x21, t7);
							let t438 = !x27;
							let t439 = t437 | t438;
							let t440 = live & t439;
							{
								res = bsl_r(t440, x6, res);
								live = live & !t440;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t441 = live;
								loop {
									let t442 = cne_r(x33, t7);
									let t443 = cne_r(x33, x21);
									let t444 = t442 & t443;
									t441 = t441 & t444;
									if !any(&t441) { break; }
									let t445 = ix_on(t441, t0);
									let t446 = ld_u64(x0b as *const u8, t445, 120);
									let t447 = ief9a5e5d927dcf60(l, lid0, t441, t446, x33);
									let t448 = iota(0u32);
									let t449 = ix_on(t441, t448);
									let t450 = ld_u32((t447.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t449, 80);
									x33 = bsl_r(t441, t450, x33);
								}
								let t451 = ceq_r(x33, x21);
								let t452 = live & t451;
								if any(&t452) {
									x33 = x22;
									let mut t453 = t452;
									loop {
										let t454 = cne_r(x33, x21);
										t453 = t453 & t454;
										if !any(&t453) { break; }
										let mut t455 = Z2;
										let t456 = ix_on(t453, t0);
										let t457 = ld_u64(x0b as *const u8, t456, 120);
										let t458 = ief9a5e5d927dcf60(l, lid0, t453, t457, x33);
										x35 = 0u32;
										let t459: R<2>;
										let t460 = bits(&t453);
										if t460.count_ones() <= 2 {
											let mut t461 = [0u32; 8];
											let mut t462 = t460;
											while t462 != 0 {
												let j = t462.trailing_zeros() as usize;
												t462 &= t462 - 1;
												let t463: *const u8 = ((t458.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t464 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t463);
												t461[j] = t464;
											}
											t459 = regs2(t461);
										} else {
											t459 = i3236d08c000a06c2(l, lid0, t453, t458.as_ptr() as *const u8, 0u32);
										}
										x36 = t459;
										let mut t465 = t453;
										loop {
											let t466 = splat(x35);
											let t467 = clt_r(t466, x36);
											t465 = t465 & t467;
											if !any(&t465) { break; }
											let mut t468 = Z2;
											i2d4adda9c378ce6a(l, lid0, t465, x30, 1u32);
											let t469 = ix_on(t465, t0);
											let t470 = ld_u64(x0b as *const u8, t469, 120);
											let t471 = splat(x35);
											x37 = idab68e9c429e9cd7(l, lid0, t465, t470, t458.as_ptr() as *const u8, 0u32, t471);
											let t472 = ceq_r(x37, t7);
											let t473 = cge_r(x37, x23);
											let t474 = t472 | t473;
											let t475 = t465 & !t474;
											let mut t476: R<2> = t474;
											if any(&t475) {
												let t477 = ix_on(t475, t0);
												let t478 = ld_u64(x0b as *const u8, t477, 120);
												let t479 = iota(0u32);
												let t480 = ix_on(t475, t479);
												let t481 = ld_u32((t458.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t480, 80);
												let t482 = ifd16ebe0544f57d1(l, lid0, t475, t478, t481, x37);
												let t483 = !t482;
												t476 = bsl_r(t475, t483, t476);
											}
											let t484 = t465 & !t476;
											let mut t485: R<2> = t476;
											if any(&t484) {
												let t486 = i903a3c66284ba1ea(l, lid0, t484, x0b, x0i, x1, x5, x21, x37);
												let t487 = !t486;
												t485 = bsl_r(t484, t487, t485);
											}
											let t488 = t465 & !t485;
											let mut t489: R<2> = t485;
											if any(&t488) {
												let t490 = i8e05d5cb68fcc2c9(l, lid0, t488, x0b, x0i, x1, x5, x37, -1i32);
												let t491 = !t490;
												t489 = bsl_r(t488, t491, t489);
											}
											let t492 = t465 & t489;
											if any(&t492) {
												t468 = t468 | t492;
											}
											let t493: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t465[r], live[r]), t468[r])));
											if any(&t493) {
												let t494: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t495: R<2>;
												let t496 = bits(&t493);
												if t496.count_ones() <= 2 {
													let t497 = words2(x1);
													let t498 = words2(x37);
													let t499 = words2(t494);
													let t500 = words4(x3);
													let t501 = words2(x4);
													let t502 = words2(x6);
													let mut t503 = [0u32; 8];
													let mut t504 = t496;
													while t504 != 0 {
														let j = t504.trailing_zeros() as usize;
														t504 &= t504 - 1;
														let t505 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t497[j], t498[j], t499[j] as i32, ((t500[8 + j] as u64) << 32 | t500[j] as u64) as usize as *const u8, t501[j], t502[j]);
														t503[j] = t505;
													}
													t495 = regs2(t503);
												} else {
													t495 = i855e1c2692ab0c5d(l, lid0, t493, x0b, x0i, x1, x37, t494, x3, x4, x6);
												}
												x6 = bsl_r(t493, t495, x6);
												if x2 {
													res = bsl_r(t493, x6, res);
													live = live & !t493;
												}
											}
											let t506 = t465 & live;
											let t507 = x35;
											x35 = x35.wrapping_add(1u32);
											t465 = t465 & live;
										}
										let t508: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t453[r], live[r]), t455[r])));
										if any(&t508) {
											let t509 = iota(0u32);
											let t510 = ix_on(t508, t509);
											let t511 = ld_u32((t458.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t510, 80);
											x33 = bsl_r(t508, t511, x33);
										}
										let t512 = t453 & live;
										t453 = t453 & live;
									}
									let t513 = t452 & live;
									if any(&t513) {
										res = bsl_r(t513, x6, res);
										live = live & !t513;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t514 = live;
									loop {
										let t515 = splat(x38);
										let t516 = clt_r(t515, x23);
										t514 = t514 & t516;
										if !any(&t514) { break; }
										let mut t517 = Z2;
										i2d4adda9c378ce6a(l, lid0, t514, x30, 1u32);
										let t518 = ix_on(t514, t0);
										let t519 = ld_u64(x0b as *const u8, t518, 120);
										let t520 = splat(x38);
										let t521 = ifd16ebe0544f57d1(l, lid0, t514, t519, x21, t520);
										let t522 = !t521;
										let t523 = t514 & !t522;
										let mut t524: R<2> = t522;
										if any(&t523) {
											let t525 = ix_on(t523, t0);
											let t526 = ld_u64(x0b as *const u8, t525, 120);
											let t527 = splat(x38);
											let t528 = ifd16ebe0544f57d1(l, lid0, t523, t526, x22, t527);
											t524 = bsl_r(t523, t528, t524);
										}
										let t529 = t514 & !t524;
										let mut t530: R<2> = t524;
										if any(&t529) {
											let t531 = splat(x38);
											let t532 = i903a3c66284ba1ea(l, lid0, t529, x0b, x0i, x1, x5, x21, t531);
											let t533 = !t532;
											t530 = bsl_r(t529, t533, t530);
										}
										let t534 = t514 & !t530;
										let mut t535: R<2> = t530;
										if any(&t534) {
											let t536 = splat(x38);
											let t537 = i8e05d5cb68fcc2c9(l, lid0, t534, x0b, x0i, x1, x5, t536, -1i32);
											let t538 = !t537;
											t535 = bsl_r(t534, t538, t535);
										}
										let t539 = t514 & t535;
										if any(&t539) {
											t517 = t517 | t539;
										}
										let t540: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t514[r], live[r]), t517[r])));
										if any(&t540) {
											let t541: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t542: R<2>;
											let t543 = bits(&t540);
											if t543.count_ones() <= 2 {
												let t544 = words2(x1);
												let t545 = words2(t541);
												let t546 = words4(x3);
												let t547 = words2(x4);
												let t548 = words2(x6);
												let mut t549 = [0u32; 8];
												let mut t550 = t543;
												while t550 != 0 {
													let j = t550.trailing_zeros() as usize;
													t550 &= t550 - 1;
													let t551 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t544[j], x38, t545[j] as i32, ((t546[8 + j] as u64) << 32 | t546[j] as u64) as usize as *const u8, t547[j], t548[j]);
													t549[j] = t551;
												}
												t542 = regs2(t549);
											} else {
												let t552 = splat(x38);
												t542 = i855e1c2692ab0c5d(l, lid0, t540, x0b, x0i, x1, t552, t541, x3, x4, x6);
											}
											x6 = bsl_r(t540, t542, x6);
											if x2 {
												res = bsl_r(t540, x6, res);
												live = live & !t540;
											}
										}
										let t553 = t514 & live;
										let t554 = x38;
										x38 = x38.wrapping_add(1u32);
										t514 = t514 & live;
									}
									if any(&live) {
										res = bsl_r(live, x6, res);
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

/// `merge_encwords_inner`.
pub(super) unsafe fn id79749d2c4ff773e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		if85fc865d743700d(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `wave_map_scan_inner`.
pub(super) unsafe fn id7b6161963eefc5b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x29: *const u8 = core::ptr::null();
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x33] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib088d4c63183690b(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = ic989400e34b835cf(l, lid0, live, x11);
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = 0u32;
		let t11 = Z2;
		x19 = t11;
		x20 = t11;
		x21 = t11;
		x22 = 0u32;
		't12: loop {
			if !(x22 < x13) { break; }
			't13: {
				let t14 = i42df9b8a8d868343(l, lid0, live, x12, x22, 3u32);
				x23 = (x12.wrapping_add((t14 as u64) as usize) as *const u32).read_unaligned();
				if (((x23).wrapping_shr((28u32) as u32)) != (9u32)) {
					break 't13;
				}
				let t15 = id6832111927e4854(l, lid0, live, x11, x12, x22, x17);
				if t15 {
					x15 = x15.wrapping_add(x23 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x23 & 268435455u32);
				}
				let t16 = iee2d8add38516bee(l, lid0, live, x11, x12, x22, x17, &mut x20, &mut x21);
				if t16 {
					let t17 = x18;
					x18 = x18.wrapping_add(1u32);
					let t18 = splat(4294967295u32);
					let t19 = ceq_r(x21, t18);
					let mut t20 = Z2;
					let t21 = live & t19;
					let t22 = live & !t19;
					{
						t20 = bsl_r(t21, t11, t20);
					}
					{
						t20 = bsl_r(t22, x21, t20);
					}
					x19 = x19 + t20;
				}
			}
			let t23 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t24: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t24 = 0u32;
		} else {
			let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t24 = ib088d4c63183690b(l, lid0, live, t25);
		}
		x24 = t24;
		let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = ib088d4c63183690b(l, lid0, live, t26);
		let t27: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x16).wrapping_mul(x24.wrapping_add(x14))) as u64;
		let t28 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, t27);
		if !(t28) {
			return;
		}
		let t29: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x16).wrapping_mul(x25.wrapping_add(x15))) as u64;
		let t30 = i8e0c80718530827d(l, lid0, live, arg5, 7u32, t29);
		if !(t30) {
			return;
		}
		let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = (t31.wrapping_add(320usize) as *const u32).read_unaligned();
		let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x27 = (t32.wrapping_add(320usize) as *const u32).read_unaligned();
		let t33 = i8e0c80718530827d(l, lid0, live, arg5, 18u32, 384u32.wrapping_add(16u32.wrapping_mul(x26.wrapping_add(x18))) as u64);
		if !(t33) {
			return;
		}
		let t34 = splat(328u32.wrapping_add(x27));
		let t35 = t34 + x19;
		let t36 = cat_w(lo(t35), Z2);
		let t37 = ic39b5577d2f0ba3d(l, lid0, live, arg5, 19u32, t36);
		if !(t37) {
			return;
		}
		let t38 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d2aac030367f64f(l, lid0, live, x11, x12, t38, x13, x17, 9u32);
		x28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x32 = x26;
		x33 = splat(x27);
		x34 = 0u32;
		't39: loop {
			if !(x34 < x13) { break; }
			't40: {
				let t41 = iee2d8add38516bee(l, lid0, live, x11, x12, x34, x17, &mut x20, &mut x21);
				if !(t41) {
					break 't40;
				}
				x35 = 384u32.wrapping_add(16u32.wrapping_mul(x32));
				let t42 = splat(4294967295u32);
				let t43 = ceq_r(x21, t42);
				let mut t44 = Z2;
				let t45 = live & t43;
				let t46 = live & !t43;
				{
					t44 = bsl_r(t45, t42, t44);
				}
				{
					t44 = bsl_r(t46, x33, t44);
				}
				let t47 = bits(&live);
				if t47 != 0 {
				    let j = 31 - t47.leading_zeros() as usize;
				    (x28.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(words2(t44)[j]);
				}
				let t48 = ceq_r(x21, t42);
				let mut t49 = Z2;
				let t50 = live & t48;
				let t51 = live & !t48;
				{
					t49 = bsl_r(t50, t11, t49);
				}
				{
					t49 = bsl_r(t51, x21, t49);
				}
				let t52 = bits(&live);
				if t52 != 0 {
				    let j = 31 - t52.leading_zeros() as usize;
				    (x28.wrapping_add((x35.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(words2(t49)[j]);
				}
				let t53 = splat(4u32);
				let t54 = t53 + x20;
				let t55 = splat64(x12 as usize as u64);
				let t56 = splat(x34);
				let t57 = i3440cf059c1b5924(l, lid0, live, t55, t56, t54);
				let t58 = splat(x32);
				let t59 = words2(t57);
				stj_u32(live, t58, |j| (x12 as *mut u8).add(t59[j] as usize * 1));
				let t60 = x32;
				x32 = x32.wrapping_add(1u32);
				let t61 = ceq_r(x21, t42);
				let mut t62 = Z2;
				let t63 = live & t61;
				let t64 = live & !t61;
				{
					t62 = bsl_r(t63, t11, t62);
				}
				{
					t62 = bsl_r(t64, x21, t62);
				}
				x33 = x33 + t62;
			}
			let t65 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		(x28.wrapping_add(320usize) as *mut u32).write_unaligned(x32);
		let t66 = bits(&live);
		if t66 != 0 {
		    let j = 31 - t66.leading_zeros() as usize;
		    (x29.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x33)[j]);
		}
		x36 = x24;
		x37 = x25;
		x38 = 0u32;
		't67: loop {
			if !(x38 < x13) { break; }
			't68: {
				let t69 = i42df9b8a8d868343(l, lid0, live, x12, x38, 3u32);
				x39 = (x12.wrapping_add((t69 as u64) as usize) as *const u32).read_unaligned();
				if (((x39).wrapping_shr((28u32) as u32)) != (9u32)) {
					break 't68;
				}
				let t70 = id6832111927e4854(l, lid0, live, x11, x12, x38, x17);
				if t70 {
					let t71 = i42df9b8a8d868343(l, lid0, live, x12, x38, 3u32);
					(x12.wrapping_add((t71 as u64) as usize) as *mut u32).write_unaligned(2415919104u32 | x37);
					x37 = x37.wrapping_add(x39 & 268435455u32);
				} else {
					let t72 = i42df9b8a8d868343(l, lid0, live, x12, x38, 3u32);
					(x12.wrapping_add((t72 as u64) as usize) as *mut u32).write_unaligned(2415919104u32 | x36);
					x36 = x36.wrapping_add(x39 & 268435455u32);
				}
			}
			let t73 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		(x30.wrapping_add(320usize) as *mut u32).write_unaligned(x36);
		(x30.wrapping_add(324usize) as *mut u32).write_unaligned(x16);
		(x31.wrapping_add(320usize) as *mut u32).write_unaligned(x37);
		(x31.wrapping_add(324usize) as *mut u32).write_unaligned(x16);
	}
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn id7b78e7d020d5b1a(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = i5ef3274d26c18235(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<4>; 31])), x1);
	return res;
}

/// `wv_run_key`.
pub(super) unsafe fn id7dae57864e4f9b6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x4 = ife986f66a3317ca9(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 120);
		let t6: R<2>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14 = clt_r(t13, t6);
		let t15 = t14 & x5;
		t3 = t3 & t15;
		if !any(&t3) { break; }
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))));
		let t17 = splat(1u32);
		let t18 = t16 & t17;
		let t19 = Z2;
		let t20 = cne_r(t18, t19);
		let t21 = t3 & t20;
		if any(&t21) {
			let t22: R<4>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x2);
				let t25 = words2(x3);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t22 = regs4(t26);
			} else {
				let t30 = splat(x6);
				t22 = i1c5ec8f209decd30(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<2>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = words2(x1);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i810d499c41928af9(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = regs2(t34);
			} else {
				let t37 = splat(x6);
				t31 = ia1359a0fdae0f49b(l, lid0, t21, x1, t37);
			}
			let t38 = idec66320c88c271f(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = bsl_r(t21, t39, x5);
		}
		let t40 = t3 & live;
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `src_item`.
pub(super) unsafe fn id7e51b8da91501c0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i4560adcb0cc2c4fa(l, lid0, live, a0, a1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = t6 - t8;
		let t9: R<2>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = regs2(t11);
		} else {
			t9 = i20da1b892bfed53a(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15 = x6 + x7;
		let t16 = clt_r(x1, t15);
		let t17 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t18 = t16 | t17;
		let t19 = t2 & t18;
		if any(&t19) {
			let t20 = cge_r(x1, x6);
			(*x3) = bsl_r(t19, t20, *x3);
			let mut t21 = Z2;
			let t22 = t19 & (*x3);
			let t23 = t19 & !(*x3);
			if any(&t22) {
				let t24 = ix_on(t22, t4);
				let t25 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t24, 80);
				let t26 = ix_on(t22, t4);
				let t27 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 80);
				let t28: R<2>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = words4(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
						t31[j] = t33;
					}
					t28 = regs2(t31);
				} else {
					t28 = ied1a1717c6a5b3c8(l, lid0, t22, t27);
				}
				let t34 = t28 + x1;
				let t35 = t34 - x6;
				let t36: R<4>;
				let t37 = bits(&t22);
				if t37.count_ones() <= 2 {
					let t38 = words4(t25);
					let t39 = words2(t35);
					let mut t40 = [0u32; 16];
					let mut t41 = t37;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], 1u32);
						t40[j] = vgetq_lane_u32::<0>(t42[0]);
						t40[8 + j] = vgetq_lane_u32::<0>(t42[2]);
					}
					t36 = regs4(t40);
				} else {
					let t43 = splat(1u32);
					t36 = iafb2cfadabd7f763(l, lid0, t22, t25, t35, t43);
				}
				let t44: R<2> = lo(t36);
				t21 = bsl_r(t22, t44, t21);
			}
			if any(&t23) {
				let t45 = ix_on(t23, t4);
				let t46 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47 = t46 + x1;
				t21 = bsl_r(t23, t47, t21);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, t21, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t48 = words2(t19);
			for j in 0..8 { if t48[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t19;
		}
		let t49 = t2 & live;
		if any(&t49) {
			let t50 = x6 + x7;
			x1 = x1 - t50;
			let t51 = ix_on(t49, t4);
			let t52 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = splat64(a0 as usize as u64);
			let t54 = ief9a5e5d927dcf60(l, lid0, t49, t53, t52);
			let t55 = words2(t49);
			for j in 0..8 { if t55[j] != 0 { core::ptr::copy(((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t56 = t2 & live;
		let t57 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = t2 & live;
	}
	res
}

/// `ch_ctx_var`.
pub(super) unsafe fn id810e24373b23b36(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	x3 = i1d6107b802806e0e(l, lid0, live, x0, x1, 16u32);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x2);
				let mut x2_j: u32 = t3[j];
				let t4 = words2(x3);
				let mut x3_j: u32 = t4[j];
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x2_j) { break; }
					x3_j = x3_j & x3_j.wrapping_sub(1u32);
					let t5 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t6 = words2(x3);
				t6[j] = x3_j as u32;
				x3 = regs2(t6);
			}
			break;
		}
		let t7 = splat(x4);
		let t8 = clt_r(t7, x2);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = splat(1u32);
		let t10 = x3 - t9;
		let t11 = x3 & t10;
		x3 = bsl_r(t0, t11, x3);
		let t12 = t0 & live;
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t14 = i51df17bd0d2b48f5(l, lid0, live, x3);
	res = i500d08dd0fe91648(l, lid0, live, x0, x1, t14);
	return res;
}

/// `rr_lang_fns_at`.
pub(super) unsafe fn id835f5f0473d9410(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = 336u32.wrapping_add(4u32.wrapping_mul(x1));
	res = x3.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x2.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(3u32) & (!3u32);
	return res;
}

/// `sk_labels_begin`.
pub(super) unsafe fn id84be3b65dfadb76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `wv_run_bucket`.
pub(super) unsafe fn id8d6f703d6bd43d6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z2; 5];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 120);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = regs2(t16);
		} else {
			t12 = ife986f66a3317ca9(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i74cc5bcae0ac2465(l, lid0, live, x4);
		}
		let t26: R<2> = lo(t20);
		let t27 = x5 + cat_w(t26, Z2);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30 = clt_r(t29, x9);
			let t31 = ceq_r(x7, t19);
			let t32 = t30 & t31;
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33: R<2>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = words4(x5);
				let t36 = words2(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(x8);
				t33 = i67c4fd54a45ab1bb(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41 = ceq_r(t33, x2);
			let t42 = t28 & t41;
			let mut t43: R<2> = t41;
			if any(&t42) {
				let t44: R<2>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = words4(x5);
					let t47 = words2(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = regs2(t48);
				} else {
					let t51 = splat(x8);
					t44 = i67c4fd54a45ab1bb(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52 = ceq_r(t44, x6);
				t43 = bsl_r(t42, t52, t43);
			}
			let t53 = t28 & t43;
			{
				let t54 = splat(x8);
				x7 = bsl_r(t53, t54, x7);
			}
			let t55 = t28 & live;
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57 = ceq_r(x7, t19);
		let t58 = live & t57;
		{
			res = bsl_r(t58, t19, res);
			live = live & !t58;
		}
		if any(&live) {
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t60 = x2 | t59;
			let t61 = splat(2654435769u32);
			x10 = t61 ^ t60;
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 120);
				let t65: R<2>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = words4(t64);
					let t68 = words2(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = regs2(t69);
				} else {
					t65 = icbe997ebadc373c4(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73 = clt_r(t72, t65);
				t62 = t62 & t73;
				if !any(&t62) { break; }
				let t74: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))));
				let t75 = splat(1u32);
				let t76 = t74 & t75;
				let t77 = cne_r(t76, t4);
				let t78 = t62 & t77;
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = words2(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat(x11);
						t79 = ia1359a0fdae0f49b(l, lid0, t78, x1, t85);
					}
					let t86 = ic9b97e9d7f04a14e(l, lid0, t78, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = words2(x10);
						let t90 = words4(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						t87 = i025fb9e8d7c8f80d(l, lid0, t78, x10, t86);
					}
					x10 = bsl_r(t78, t87, x10);
				}
				let t94 = t62 & live;
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x10 = x10 ^ t96;
			let t97: R<2>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = words4(x5);
				let t100 = words2(x4);
				let t101 = words2(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = regs2(t102);
			} else {
				t97 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t97, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x5);
				let t108 = words2(x4);
				let t109 = words2(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = regs2(t110);
			} else {
				t105 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<2>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = words4(x5);
				let t116 = words2(x4);
				let t117 = words2(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = regs2(t118);
			} else {
				t113 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122 = t113 - t121;
			let t123 = x10 & t122;
			let t124 = splat(4u32);
			let t125 = t124 * t123;
			let t126 = t105 + t125;
			res = bsl_r(live, t126, res);
			live = live & !live;
		}
	}
	res
}

/// `st_rel`.
pub(super) unsafe fn id903ea0259d66032(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `cd_n`.
#[inline]
pub(super) unsafe fn id97af64fc56f8a79(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn id97b3361030aa52c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ief1e61236c7f4f8c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ief1e61236c7f4f8c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `po_cheaper`.
#[inline]
pub(super) unsafe fn id97e938e9bdbf24a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<2>, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x2);
	let t1 = ceq_r(x0, x2);
	let t2 = lt64(x1, x3);
	let t3 = t1 & t2;
	res = t0 | t3;
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn id99151583d553e8f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x7 = lda_u32(t4, live);
	x8 = i20806e5a1a1214f9(l, lid0, live, x0, x4, x6);
	let t5: R<4>;
	let t6 = bits(&live);
	let t7 = words4(x0);
	let t8 = words2(x8);
	let t9 = words2(x7);
	let t10 = words2(x5);
	let mut t11 = [0u32; 16];
	let mut t12 = t6;
	while t12 != 0 {
		let j = t12.trailing_zeros() as usize;
		t12 &= t12 - 1;
		let t13 = ic8eea3aa1b823a87(l, lid0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], t9[j], t10[j]);
		t11[j] = vgetq_lane_u32::<0>(t13[0]);
		t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
	}
	t5 = regs4(t11);
	x9 = t5;
	res = x9;
	return res;
}

/// `merge_xpasses_again_inner`.
pub(super) unsafe fn id9a0a777d6db8c29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i5f5fda3f8d5031c6(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i4099ef71abfaffa2(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i4099ef71abfaffa2(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `ch_pv_of`.
#[inline(never)]
pub(super) unsafe fn id9aed9c14c9db3ca(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, mut x3: R<2>, x4: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x13 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x10, mut x11, mut x12, mut x14] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iec62c99b447070c7(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat(24u32);
		let t6 = t5 * x2;
		let t7 = splat(2560u32);
		x5 = t7 + t6;
		let t8 = splat64(a0 as usize as u64);
		let t9 = splat(a1);
		let t10 = Z2;
		let t11 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t10);
		sta_u64(x4, live, t11);
		let t12 = splat(1u32);
		let t13 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t12);
		let t14 = x4 + splat64(8u64);
		sta_u64(t14, live, t13);
		let t15 = splat(2u32);
		let t16 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t15);
		let t17 = x4 + splat64(16u64);
		sta_u64(t17, live, t16);
		let t18 = x4 + splat64(24u64);
		sta_u32(t18, live, x2);
		let t19 = splat(16u32);
		let t20 = x5 + t19;
		let t21 = ix_on(live, t20);
		let t22 = ld_u32(x1 as *const u8, t21, 1);
		let t23 = x4 + splat64(40u64);
		sta_u32(t23, live, t22);
		let t24 = splat(20u32);
		let t25 = x5 + t24;
		let t26 = ix_on(live, t25);
		let t27 = ld_u32(x1 as *const u8, t26, 1);
		let t28 = splat(168u32);
		let t29 = t28 * t27;
		let t30 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		let t31 = t30 + t29;
		let t32 = x4 + splat64(36u64);
		sta_u32(t32, live, t31);
		let t33 = x4 + splat64(28u64);
		sta_u32(t33, live, t10);
		let t34 = x4 + splat64(32u64);
		sta_u32(t34, live, t10);
		let t35 = splat(4u32);
		let t36 = x5 + t35;
		let t37 = ix_on(live, t36);
		x6 = ld_u32(x1 as *const u8, t37, 1);
		x7 = t10;
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = x4 + splat64(40u64);
			let t40 = lda_u32(t39, t38);
			let t41 = splat(x8);
			let t42 = clt_r(t41, t40);
			t38 = t38 & t42;
			if !any(&t38) { break; }
			let t43 = x4 + splat64(36u64);
			let t44 = lda_u32(t43, t38);
			let t45 = splat(168u32.wrapping_mul(x8));
			let t46 = t44 + t45;
			let t47: R<2>;
			let t48 = bits(&t38);
			if t48.count_ones() <= 2 {
				let t49 = words2(t46);
				let mut t50 = [0u32; 8];
				let mut t51 = t48;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t49[j], 32u32);
					t50[j] = t52;
				}
				t47 = regs2(t50);
			} else {
				let t53 = splat64(x1 as usize as u64);
				t47 = i1d6107b802806e0e(l, lid0, t38, t53, t46, 32u32);
			}
			let t54 = x4 + splat64(36u64);
			let t55 = lda_u32(t54, t38);
			let t56 = splat(168u32.wrapping_mul(x8));
			let t57 = t55 + t56;
			let t58: R<2>;
			let t59 = bits(&t38);
			if t59.count_ones() <= 2 {
				let t60 = words2(t57);
				let mut t61 = [0u32; 8];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t60[j], 36u32);
					t61[j] = t63;
				}
				t58 = regs2(t61);
			} else {
				let t64 = splat64(x1 as usize as u64);
				t58 = i1d6107b802806e0e(l, lid0, t38, t64, t57, 36u32);
			}
			let t65 = t47 + t58;
			let t66 = x7 + t65;
			x7 = bsl_r(t38, t66, x7);
			let t67 = t38 & live;
			let t68 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t69 = x6 - x7;
		let t70 = cge_r(x3, t69);
		let t71 = live & t70;
		if any(&t71) {
			let t72 = x6 - x7;
			let t73 = x3 - t72;
			x3 = bsl_r(t71, t73, x3);
			x9 = 0u32;
			let mut t74 = t71;
			let mut t75 = Z2;
			loop {
				let t76 = x4 + splat64(40u64);
				let t77 = lda_u32(t76, t74);
				let t78 = splat(x9);
				let t79 = clt_r(t78, t77);
				t74 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t74[r], t75[r]), t79[r])));
				if !any(&t74) { break; }
				let t80 = x4 + splat64(36u64);
				let t81 = lda_u32(t80, t74);
				let t82 = splat(168u32.wrapping_mul(x9));
				x10 = t81 + t82;
				let t83: R<2>;
				let t84 = bits(&t74);
				if t84.count_ones() <= 2 {
					let t85 = words2(x10);
					let mut t86 = [0u32; 8];
					let mut t87 = t84;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t85[j], 32u32);
						t86[j] = t88;
					}
					t83 = regs2(t86);
				} else {
					let t89 = splat64(x1 as usize as u64);
					t83 = i1d6107b802806e0e(l, lid0, t74, t89, x10, 32u32);
				}
				x11 = t83;
				let t90: R<2>;
				let t91 = bits(&t74);
				if t91.count_ones() <= 2 {
					let t92 = words2(x10);
					let mut t93 = [0u32; 8];
					let mut t94 = t91;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t92[j], 36u32);
						t93[j] = t95;
					}
					t90 = regs2(t93);
				} else {
					let t96 = splat64(x1 as usize as u64);
					t90 = i1d6107b802806e0e(l, lid0, t74, t96, x10, 36u32);
				}
				x12 = t90;
				let t97 = clt_r(x3, x11);
				let t98 = t74 & t97;
				if any(&t98) {
					let t99 = x4 + splat64(28u64);
					sta_u32(t99, t98, t12);
					let t100 = x4 + splat64(32u64);
					sta_u32(t100, t98, x10);
					t75 = t75 | t98;
				}
				let t101: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t75[r])));
				if any(&t101) {
					let t102 = x11 + x12;
					let t103 = clt_r(x3, t102);
					let t104 = t101 & t103;
					if any(&t104) {
						let t105 = x4 + splat64(28u64);
						sta_u32(t105, t104, t15);
						let t106 = x4 + splat64(32u64);
						sta_u32(t106, t104, x10);
						let t107 = x3 - x11;
						x3 = bsl_r(t104, t107, x3);
						t75 = t75 | t104;
					}
					let t108: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t101[r], live[r]), t75[r])));
					if any(&t108) {
						let t109 = x11 + x12;
						let t110 = x3 - t109;
						x3 = bsl_r(t108, t110, x3);
					}
				}
				let t111: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t75[r])));
				let t112 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
		let t113 = x4 + splat64(44u64);
		sta_u32(t113, live, x3);
		let t114 = x4 + splat64(28u64);
		let t115 = lda_u32(t114, live);
		let t116 = ceq_r(t115, t15);
		let t117 = live & t116;
		let mut t118: R<2> = t116;
		if any(&t117) {
			let t119 = x4 + splat64(32u64);
			let t120 = lda_u32(t119, t117);
			let t121: R<2>;
			let t122 = bits(&t117);
			if t122.count_ones() <= 2 {
				let t123 = words2(t120);
				let mut t124 = [0u32; 8];
				let mut t125 = t122;
				while t125 != 0 {
					let j = t125.trailing_zeros() as usize;
					t125 &= t125 - 1;
					let t126 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t123[j], 20u32);
					t124[j] = t126;
				}
				t121 = regs2(t124);
			} else {
				let t127 = splat64(x1 as usize as u64);
				t121 = i1d6107b802806e0e(l, lid0, t117, t127, t120, 20u32);
			}
			let t128 = cne_r(t121, t10);
			t118 = bsl_r(t117, t128, t118);
		}
		let mut t129 = Z2;
		let t130 = live & t118;
		let t131 = live & !t118;
		{
			t129 = bsl_r(t130, t12, t129);
		}
		{
			t129 = bsl_r(t131, t10, t129);
		}
		let t132 = x4 + splat64(48u64);
		sta_u32(t132, live, t129);
		let t133 = addrs_w(x4, live);
		let t134 = ldj_u64(|j| (t133[j] as *const u8) as *const u8);
		let t135 = x4 + splat64(8u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(8u64 as u64 as usize));
		let t137 = ldj_u64(|j| (t136[j] as *const u8) as *const u8);
		let t138 = ic2501c0538e846b5(l, lid0, live, x0, t134, t137);
		let t139 = words2(live);
		for j in 0..8 { if t139[j] != 0 { core::ptr::copy(((t138.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x14 = i57f635dfcafdb72d(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
		let mut t140 = live;
		loop {
			let t141 = cne_r(x14, t1);
			t140 = t140 & t141;
			if !any(&t140) { break; }
			let t142 = x4 + splat64(28u64);
			let t143: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(28u64 as u64 as usize));
			let t144 = ldj_u32(|j| (t143[j] as *const u8) as *const u8);
			let t145 = x4 + splat64(32u64);
			let t146: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(32u64 as u64 as usize));
			let t147 = ldj_u32(|j| (t146[j] as *const u8) as *const u8);
			let t148 = splat64(x1 as usize as u64);
			let t149 = icf626096bdf400eb(l, lid0, t140, x0, t148, t144, t147, x14);
			let t150 = x4 + splat64(48u64);
			let t151: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(48u64 as u64 as usize));
			let t152 = ldj_u32(|j| (t151[j] as *const u8) as *const u8);
			let t153 = splat(64u32);
			let t154 = clt_r(t152, t153);
			let t155 = t149 & t154;
			let t156 = t140 & t155;
			{
				let t157 = x4 + splat64(48u64);
				let t158: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(48u64 as u64 as usize));
				let t159 = ldj_u32(|j| (t158[j] as *const u8) as *const u8);
				let t160 = t159;
				let t161 = t159 + t12;
				sta_u32(t157, t156, t161);
			}
			let t162 = t140 & live;
			x14 = i57f635dfcafdb72d(l, lid0, t162, x13.as_mut_ptr() as *const u8, 0u32);
		}
		let t163 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t163, res);
		live = live & !live;
	}
	res
}

/// `i128_lt`.
pub(super) unsafe fn id9ca17cde85251c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 88);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}

/// `wv_room_value`.
#[inline]
pub(super) unsafe fn ida16f58f53057246(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(16u32.wrapping_mul(x1)) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `wave_gate_lowest_inner`.
pub(super) unsafe fn ida37899c6d9b5358(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11: R<2>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(4 * r))));
		} else {
			let mut t13 = Z2;
			if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x11 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		let t18 = splat(1u32);
		let t19 = ceq_r(t11, t18);
		let t20 = live & t19;
		if any(&t20) {
			let t21: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
				let t22 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t21 = R(core::array::from_fn(|r| vld1q_u32((t22 as *const u32).add(4 * r))));
			} else {
				let mut t23 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
					let t24 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t25 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t23 = ldj_u32(|j| t24.add(j * t25) as *const u8);
				} else {
					let t26: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t27 = ix_on(t20, t26);
					t23 = ld_u32(x11 as *const u8, t27, 1);
				}
				t21 = t23;
			}
			let t28 = splat(4294967295u32);
			let t29 = t28 - t21;
			let t30 = splat64(x11.wrapping_add(372usize) as usize as u64);
			let t31 = i574d8ee121029aee(l, lid0, t20, t30, t29);
		}
	}
}

/// `row_blob`.
pub(super) unsafe fn ida429672426cc1f8(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<2>, x4: u32, x5: &mut [R<2>; 3]) -> R<2> {
	let mut x6: [R<4>; 4] = [Z4; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = i1c5ec8f209decd30(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = bsl_w(live, t2, x6[t3]);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat(x1);
	res = i9cc2b9321e4b3c17(l, lid0, live, t5, t6, &mut x6, &mut (*x5));
	return res;
}

