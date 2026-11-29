//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_sketch_inner`.
pub(super) unsafe fn icfb9c3209931c764(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(arg0 as usize as u64);
	let t31 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t30, t31);
	i207dba518fa931b4(l, lid0, t20.as_ptr() as *const u8, 0u32, x17, t32, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `consolidate_ranks_items_inner`.
pub(super) unsafe fn icfbe04d1579219a5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i3cf328388c194702(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `sk_vput`.
pub(super) unsafe fn icfbf8716a3017b01(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6: R<2> = lo(t5);
		let t7 = x0 + cat_w(t6, Z2);
		sta_u8(t7, t0, t4);
		let t8 = t0 & live;
		let t9 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t8, t9, x2);
	}
	let t10: R<2> = lo(x2);
	let t11: R<2> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t12 = splat(1u32);
	let t13 = x1 + t12;
	let t14 = x1;
	x1 = t13;
	let t15: R<2> = lo(t14);
	let t16 = x0 + cat_w(t15, Z2);
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `cache_open_open_items_inner`.
pub(super) unsafe fn icfdd6c1608c9b36d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i36c058eb18e83913(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `atom_hash`.
pub(super) unsafe fn id00ef5a179b75f22(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = icf351f81c0f3d05d(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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
						let t33 = splat64((t29[8 + j] as u64) << 32 | t29[j] as u64);
						let t34 = splat64((t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t35 = i0a4e63736ece0b4f(l, lid0, splat(u32::MAX), t33, t34);
						t31[j] = vgetq_lane_u32::<0>(t35[0]);
						t31[8 + j] = vgetq_lane_u32::<0>(t35[2]);
					}
					t27 = regs4(t31);
				} else {
					t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t36 = t10 & live;
			let t37 = x7;
			x7 = x7.wrapping_add(1u32);
			let t38 = x6;
			x6 = x6 - t36;
		}
	}
	let t39: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t40 = cne_r(t39, t3);
	let t41 = live & t40;
	{
		let t42: R<4>;
		let t43 = bits(&t41);
		if t43.count_ones() <= 2 {
			let t44 = words4(x1);
			let t45 = words4(x2);
			let mut t46 = [0u32; 16];
			let mut t47 = t43;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = splat64((t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t49 = splat64((t45[8 + j] as u64) << 32 | t45[j] as u64);
				let t50 = i0a4e63736ece0b4f(l, lid0, splat(u32::MAX), t48, t49);
				t46[j] = vgetq_lane_u32::<0>(t50[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t50[2]);
			}
			t42 = regs4(t46);
		} else {
			t42 = i0a4e63736ece0b4f(l, lid0, t41, x1, x2);
		}
		x1 = bsl_w(t41, t42, x1);
	}
	let t51 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t51);
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn id0e2b1efd9872de9(l: &Launch, lid0: u32, x0: *const u8, x1: u64, x2: u32, x3: u32) -> R<4> {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x14: u32 = 0;
	let mut x17: u64 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x27: u64 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x52: u8 = 0;
	let mut x55: u64 = 0;
	let mut x56: u64 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u8 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u64 = 0;
	let mut x66: u64 = 0;
	let mut x67: u64 = 0;
	let mut x68: u32 = 0;
	let mut x69: u8 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u64 = 0;
	let mut x77: u64 = 0;
	let mut x78: u64 = 0;
	let mut x79: u32 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let [mut x12, mut x42, mut x45] = [Z2; 3];
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z4; 38];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x4 = 0u64;
	x5 = 0u32;
	x6 = 0u32;
	let t0 = splat64(0u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = Z2;
	x13 = t0;
	x14 = 0u32;
	x15 = t0;
	x16 = t0;
	x17 = 0u64;
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5 as u64;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr((((x21 as u32) & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	let t1 = splat64(x24);
	let t2 = i0cfeab65699c236e(l, lid0, splat(u32::MAX), t1);
	x25 = cat_w(lo(t2), Z2);
	x26 = splat64(63u64) - x25;
	x27 = 1u64;
	let t3: R<2> = lo(x26);
	let t4 = splat(63u32);
	let t5 = t3 & t4;
	let t6: R<2> = lo(t5);
	x28 = shlv64(splat64(x27), t6);
	x29 = x28 + splat64(18446744073709551615u64);
	x30 = shl64(x29, (((x21 as u32) & 63u32) as u64) as u32);
	x31 = splat64(x22) - x30;
	x32 = splat64(x21) + x26;
	x33 = x32 + splat64(18446744073709551614u64);
	let t7: R<2> = lo(x33);
	let t8 = t7 & t4;
	let t9: R<2> = lo(t8);
	x34 = shrv64(x31, t9);
	x35 = shl64(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t10: R<2> = lo(x33);
	let t11 = t10 & t4;
	let t12: R<2> = lo(t11);
	x37 = shlv64(splat64(x27), t12);
	x38 = x37 + splat64(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64(x36, 3u64 as u32);
	x40 = splat64(x4) + x39;
	let t13 = x40 + splat64(8u64);
	let t14 = splat64(x0 as usize as u64) + t13;
	x8 = lda_u64(t14, splat(u32::MAX));
	let t15 = splat(1u32);
	let t16 = lo(x8) & t15;
	x41 = cat_w(lo(t16), Z2);
	let t17 = ne64(x41, splat64(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t17[r])));
	let t18 = splat(0i32 as u32);
	let t19 = cne_r(x42, t18);
	if any(&t19) {
		x43 = x8 & splat64(18446744073709551614u64);
		x44 = splat64(x4) + x43;
		x45 = lo(x7);
		let t20: R<4>;
		let t21 = bits(&live);
		let t22 = words4(x44);
		let t23 = words2(x45);
		let mut t24 = [0u32; 16];
		let mut t25 = t21;
		while t25 != 0 {
			let j = t25.trailing_zeros() as usize;
			t25 &= t25 - 1;
			let t26 = i0f651c2820ca0591(l, lid0, x0, (t22[8 + j] as u64) << 32 | t22[j] as u64, t23[j]);
			let t27: u64 = t26;
			t24[j] = t27 as u32;
			t24[8 + j] = (t27 >> 32) as u32;
		}
		t20 = regs4(t24);
		x46 = t20;
		x47 = x46;
		x9 = x47;
	} else {
		x48 = (x0.wrapping_add(x4 as usize) as *const u32).read_unaligned();
		let t28 = splat64(x0 as usize as u64);
		let t29 = splat64(x4);
		let t30 = splat(x5);
		let t31 = splat(x6);
		x10 = idfe89e68de9b5423(l, lid0, splat(u32::MAX), t28, t29, t30, t31);
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			let t32 = splat64(x0 as usize as u64) + x10;
			x12 = lda_u32(t32, splat(u32::MAX));
			x13 = cat_w(lo(x12), Z2);
			x14 = (x0.wrapping_add(x4.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = ((x14 as i32) as i64) as u64;
					x56 = x55.wrapping_shl(3u64 as u32);
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add(x17 as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = x59;
					x19 = x60;
					't33: loop {
						if !(1i32 != 0) { break; }
						't34: {
							x61 = (x18 < x19) as u8;
							if ((((x61) as i32)) != (0i32)) {
								x62 = x19.wrapping_sub(x18);
								x63 = x62.wrapping_shr(1u32 as u32);
								x64 = x18.wrapping_add(x63);
								x65 = x64 as u64;
								x66 = x65.wrapping_shl(3u64 as u32);
								x67 = x17.wrapping_add(x66);
								x68 = (x0.wrapping_add(x67.wrapping_add(8u64) as usize) as *const u32).read_unaligned();
								x69 = (x68 <= x6) as u8;
								x70 = x64.wrapping_add(1u32);
								let t35: u32;
								if ((((x69) as i32)) != (0i32)) {
									t35 = x70;
								} else {
									t35 = x18;
								}
								x71 = t35;
								let t36: u32;
								if ((((x69) as i32)) != (0i32)) {
									t36 = x19;
								} else {
									t36 = x64;
								}
								x72 = t36;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't34;
							} else {
								x75 = x18;
								x20 = x75;
								break 't33;
							}
						}
					}
					x76 = x20 as u64;
					x77 = x76.wrapping_shl(3u64 as u32);
					x78 = x17.wrapping_add(x77);
					x79 = (x0.wrapping_add(x78.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
					x80 = x79 as u64;
					x81 = x80.wrapping_shl(32u64 as u32);
					x82 = splat64(x81) | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t37 = splat64(x0 as usize as u64) + x10;
			x86 = lda_u64(t37, splat(u32::MAX));
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `consolidate_places_inner`.
pub(super) unsafe fn id0f5ca5df5569fe0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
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
		let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `semi_change_semi_inner`.
pub(super) unsafe fn id19398d186b10622(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t22 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t20, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t25 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t26, t27);
	i5570900bd051db77(l, lid0, arg0, arg2, 1i32 != 0, t22, t25, t28, x9, x10, arg8, arg8_x7);
}

/// `intern_scan_items_inner`.
pub(super) unsafe fn id1e28cdec1b1ad78(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i57ef14194d3e33ab(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_open_items_n`.
#[inline]
pub(super) unsafe fn id299990b2b7877f5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atoms_word`.
#[inline]
pub(super) unsafe fn id2dae77b81836d5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(a1.wrapping_add(x1 as u64) as usize) as *const u64).read_unaligned();
	return res;
}

/// `phase_pstarts`.
pub(super) unsafe fn id32b15f20f478e00(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & !t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = i50752f940510488f(l, lid0, t2, x0b, x0i, x1b, x1i, x2);
		let t5 = splat(1u32);
		let t6 = x2 - t5;
		let t7 = i50752f940510488f(l, lid0, t2, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t4, t7);
		t3 = bsl_r(t2, t8, t3);
	}
	let mut t9 = Z2;
	let t10 = live & t3;
	let t11 = live & !t3;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19 = t18 * x2;
	let t20 = t17 + t19;
	let t21: R<2> = lo(t20);
	let t22 = t15 + cat_w(t21, Z2);
	sta_u32(t22, live, t9);
}

/// `ukl_sg_shuffle`.
pub(super) unsafe fn id32fa7f0a36c2bff(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(7u32);
	let t1 = x1 & t0;
	let t2 = bits(&live);
	let t3 = words2(x0);
	let t4 = words2(t1);
	let mut t5 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some(t4[j] as usize & 7) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs2(t5);
	return res;
}

/// `sk_reg`.
#[inline]
pub(super) unsafe fn id3920262b53e903a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shr64(x0, 56u64 as u32);
	res = lo(t0);
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn id3b4731f758f7b3f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i729d339bfce10a41(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = splat64((((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8) as usize as u64);
				let t11 = splat(t7[j]);
				let t12 = ib6564e4a9565916e(l, lid0, splat(u32::MAX), t10, t11);
				t8[j] = vgetq_lane_u32::<0>(t12[0]);
			}
			t4 = regs2(t8);
		} else {
			t4 = ib6564e4a9565916e(l, lid0, t2, x0, x1);
		}
		let t13 = splat(51u32);
		let t14 = clt_r(t4, t13);
		t3 = bsl_r(t2, t14, t3);
	}
	res = t3;
	return res;
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn id42b4e1cd4197fd3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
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
		let t36 = i64061235876550ca(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t37 = clt_r(x9, t36);
		let t38 = live & t37;
		if any(&t38) {
			i7eaf2737e05abc46(l, lid0, t38, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, x9);
			id32b15f20f478e00(l, lid0, t38, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t40 = ix_on(live, t18);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t43 = t41 * t42;
		let t44 = clt_r(x9, t43);
		let t45 = live & t44;
		if any(&t45) {
			let t46 = i0281f153c182b400(l, lid0, t45, t14.as_ptr() as *const u8, 0u32, x12);
			let t47 = bits(&t45);
			if t47.count_ones() <= 2 {
				let t48 = words4(x12);
				let t49 = words2(x9);
				let mut t50 = t47;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t52: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					let t53 = splat64((((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8) as usize as u64);
					let t54 = splat(t49[j]);
					iaadd44f65a95b3eb(l, lid0, splat(u32::MAX), t53, t51, t52, t54);
				}
			} else {
				icb2bf7c09e68a2c0(l, lid0, t45, x12, t35.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, x9);
			}
		}
	}
}

/// `src_get`.
pub(super) unsafe fn id42bb18d0d495699(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t15 = splat(t10[j]);
				let t16 = splat(t11[j]);
				let t17 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t14, t15, t16);
				t12[j] = vgetq_lane_u32::<0>(t17[0]);
				t12[8 + j] = vgetq_lane_u32::<0>(t17[2]);
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t18 = i449de0273c10b30c(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t19 = Z4;
		let t20 = live & x4;
		let t21 = live & !x4;
		if any(&t20) {
			let t22 = ix_on(t20, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 40);
			let t24 = ix_on(t20, t0);
			let t25 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 40);
			let t26 = i28a850379607b0aa(l, lid0, t20, t23, t25, x3, x2);
			t19 = bsl_w(t20, t26, t19);
		}
		if any(&t21) {
			let t27 = ice2d56291c481414(l, lid0, t21, t18.as_ptr() as *const u8, 0u32, x3, x2);
			t19 = bsl_w(t21, t27, t19);
		}
		res = bsl_w(live, t19, res);
		live = live & !live;
	}
	res
}

/// `merge_segments_items_n`.
pub(super) unsafe fn id46954d82b9ba446(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	res = x6_36;
	return res;
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn id4dc394187a5c3ac(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<2> = R(core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z)));
	let t1 = vmaxvq_u32(vmaxq_u32(t0[0], t0[1]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `ukl_reduce64`.
pub(super) unsafe fn id57c30c4e10b62dc(l: &Launch, lid0: u32, x0: u32, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: u64;
	if ((x0) == (1u32)) {
		let mut t1 = Z4;
		let t2 = !x3;
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		let t3 = words4(t1);
		t0 = { let j = 0usize; ((t3[8 + j] as u64) << 32 | t3[j] as u64) };
	} else {
		let mut t4 = Z4;
		let t5 = !x3;
		{
			t4 = bsl_w(x3, x2, t4);
		}
		{
			t4 = bsl_w(t5, x1, t4);
		}
		let t6 = words4(t4);
		t0 = { let j = 0usize; ((t6[8 + j] as u64) << 32 | t6[j] as u64) };
	}
	res = splat64(t0);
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

/// `ix_place_pass`.
pub(super) unsafe fn id5e5f6fffe613e3f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i7b686d80dd133358(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7da03fe01ac64df7(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x3 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = ia11ea811ebba2389(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x3 + cat_w(t13, Z2);
	sta_u32(t14, live, t7);
}

/// `merge_stats_inner`.
pub(super) unsafe fn id6b2e541a80eb7f9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(arg0 as usize as u64);
	let t31 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t34 = i57cae44a7d4446b8(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t35 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t24, 184);
	let t36 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t26.as_ptr() as *const u8, 0u32);
	let t37 = t35 * t36;
	let t38 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t32, t33, t37);
	let t39 = i44320737b8ba6a8a(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t40 = ic98630a5463dc2aa(l, lid0, splat(u32::MAX), x17, t39);
	i8a7979c47c31304d(l, lid0, x17, t38.as_ptr() as *const u8, 0u32, t40.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `ord_a0`.
pub(super) unsafe fn id76e30b9d388995e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i8704a1b264fb0c73(l, lid0, live, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32))));
	let t5 = Z2;
	let t6 = ceq_r(t4, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `sk_register`.
pub(super) unsafe fn id864c6828bf275a4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		let t1 = x0 + splat64(51536u64);
		let t2 = splat(32u32);
		let t3 = x1 * t2;
		let t4 = splat(x2);
		let t5 = t3 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t7[r])));
		let t9: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t7[r])));
		let t10 = cat_w(t8, t9);
		let t11 = t1 + t10;
		let t12 = lda_u32(t11, live);
		let t13 = Z2;
		let t14 = cgt_r(t12, t13);
		let t15 = t14 & live;
		if any(&t15) {
			res = x2 as u8;
			return res;
		}
		let t16 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `square_map_items_n`.
pub(super) unsafe fn id873d26e4f4e2f84(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t3 = t2 + splat64(328u64);
	let t4 = lda_u64(t3, live);
	res = lo(t4);
	return res;
}

/// `cache_next`.
pub(super) unsafe fn id8d1df32c26f2ed5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x2 = lda_u32(t3, live);
	let t4 = splat(28u32);
	let t5 = x1 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	x3 = lda_u32(t7, live);
	let t8 = splat(32u32);
	let t9 = x1 + t8;
	let t10 = splat(4u32);
	let t11 = t10 * x2;
	let t12 = splat(7u32);
	let t13 = t11 + t12;
	let t14 = splat(!7u32);
	let t15 = t13 & t14;
	let t16 = t9 + t15;
	let t17 = splat(8u32);
	let t18 = t17 * x3;
	res = t16 + t18;
	return res;
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn id8fbd56a4898a528(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(arg0 as usize as u64);
	let t31 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t34 = i57cae44a7d4446b8(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t35 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t24, 184);
	let t36 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t26.as_ptr() as *const u8, 0u32);
	let t37 = t35 * t36;
	let t38 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t32, t33, t37);
	let t39 = i44320737b8ba6a8a(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t40 = ic98630a5463dc2aa(l, lid0, splat(u32::MAX), x17, t39);
	i8a7979c47c31304d(l, lid0, x17, t38.as_ptr() as *const u8, 0u32, t40.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn id900d869d939fd04(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = iab76650fa0d73a8e(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `replaced_one`.
pub(super) unsafe fn id92025a526702f93(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<4>, x3: R<2>, x4: u32, x5: u32, x6: R<4>, x7: R<2>) -> R<2> {
	let mut x8 = [[0u8; 112]; 8];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x14] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3a9a1e2bf6fa96be(l, lid0, live, x2, x3);
	let t1 = splat(0i32 as u32);
	let t2: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r]))));
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<4>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x2);
			let t8 = words2(x3);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as usize as u64);
				let t12 = splat(t8[j]);
				let t13 = Z2;
				let t14 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t11, t12, t13);
				t9[j] = vgetq_lane_u32::<0>(t14[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t14[2]);
			}
			t5 = regs4(t9);
		} else {
			let t15 = Z2;
			t5 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t15);
		}
		let t16 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, t5);
		let t17 = words2(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t18 = iota(0u32);
		let t19: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(112))));
		let t20: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(112))));
		let t21 = cat_w(lo(t19), lo(t20));
		let t22 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t21;
		let t23 = cat_w(lo(t22), hi(t22));
		x9 = i375e0d51641a6f66(l, lid0, live, t23);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x9, t25);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			let t27 = i0f6a8e700794dfa4(l, lid0, t24, arg0, x1, x9, x2, x3, x4);
			let t28 = t24 & t27;
			{
				let t29 = Z2;
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t24 & live;
			let t31: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(112))));
			let t32: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(112))));
			let t33 = cat_w(lo(t31), lo(t32));
			let t34 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t33;
			let t35 = cat_w(lo(t34), hi(t34));
			x9 = i375e0d51641a6f66(l, lid0, t30, t35);
			t24 = t24 & live;
		}
		if any(&live) {
			let t36 = Z2;
			x10 = t36;
			if ((x5) > (0u32)) {
				let t37: R<4>;
				let t38 = bits(&live);
				if t38.count_ones() <= 2 {
					let t39 = words4(x2);
					let t40 = words2(x3);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = splat64((((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8) as usize as u64);
						let t44 = splat(t40[j]);
						let t45 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t43, t44, t36);
						t41[j] = vgetq_lane_u32::<0>(t45[0]);
						t41[8 + j] = vgetq_lane_u32::<0>(t45[2]);
					}
					t37 = regs4(t41);
				} else {
					t37 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t36);
				}
				let t46 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, t37);
				let t47 = words2(live);
				for j in 0..8 { if t47[j] != 0 { core::ptr::copy(((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t48: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(112))));
				let t49: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(112))));
				let t50 = cat_w(lo(t48), lo(t49));
				let t51 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t50;
				let t52 = cat_w(lo(t51), hi(t51));
				x11 = i375e0d51641a6f66(l, lid0, live, t52);
				let mut t53 = live;
				loop {
					let t54 = splat(4294967295u32);
					let t55 = cne_r(x11, t54);
					t53 = t53 & t55;
					if !any(&t53) { break; }
					let t56 = i0f6a8e700794dfa4(l, lid0, t53, arg0, x1, x11, x2, x3, x5);
					let t57 = t53 & t56;
					if any(&t57) {
						let t58 = ne64(x6, splat64(0u64));
						let t59 = t57 & t58;
						if any(&t59) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t60 = x7 + x10;
								let t61 = splat64(arg0 as usize as u64);
								let t62 = splat(x1);
								let t63 = splat(x12);
								let t64 = icd93a33c675e0c2e(l, lid0, t59, t61, t62, x11, t63);
								let t65 = bits(&t59);
								if t65.count_ones() <= 2 {
									let t66 = words4(x6);
									let t67 = words2(t60);
									let t68 = words4(t64);
									let mut t69 = t65;
									while t69 != 0 {
										let j = t69.trailing_zeros() as usize;
										t69 &= t69 - 1;
										let t70 = splat64((((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8) as usize as u64);
										let t71 = splat(t67[j]);
										let t72 = splat64((((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64) as u64);
										iedffcc8985d70d1a(l, lid0, splat(u32::MAX), t70, t71, x12, t72);
									}
								} else {
									iedffcc8985d70d1a(l, lid0, t59, x6, t60, x12, t64);
								}
								let t73 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t74 = x7 + x10;
							let t75 = bits(&t59);
							if t75.count_ones() <= 2 {
								let t76 = words4(x6);
								let t77 = words2(t74);
								let mut t78 = t75;
								while t78 != 0 {
									let j = t78.trailing_zeros() as usize;
									t78 &= t78 - 1;
									let t79 = splat64((((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8) as usize as u64);
									let t80 = splat(t77[j]);
									let t81 = splat((-1i32) as u32);
									ieb155301f9059575(l, lid0, splat(u32::MAX), t79, t80, t81);
								}
							} else {
								let t82 = splat((-1i32) as u32);
								ieb155301f9059575(l, lid0, t59, x6, t74, t82);
							}
						}
						let t83 = x10;
						x10 = x10 - t57;
					}
					let t84 = t53 & live;
					let t85: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(112))));
					let t86: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(112))));
					let t87 = cat_w(lo(t85), lo(t86));
					let t88 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t87;
					let t89 = cat_w(lo(t88), hi(t88));
					x11 = i375e0d51641a6f66(l, lid0, t84, t89);
				}
			} else {
				x13 = 0u32;
				let t90: R<2>;
				let t91 = bits(&live);
				if t91.count_ones() <= 2 {
					let mut t92 = [0u32; 8];
					let mut t93 = t91;
					while t93 != 0 {
						let j = t93.trailing_zeros() as usize;
						t93 &= t93 - 1;
						let t94 = i161e9e68252a271d(l, lid0, splat(u32::MAX), arg0, x1);
						t92[j] = t94;
					}
					t90 = regs2(t92);
				} else {
					let t95 = i161e9e68252a271d(l, lid0, live, arg0, x1);
					t90 = splat(t95);
				}
				x14 = t90;
				loop {
					let t96 = splat(x13);
					let t97 = clt_r(t96, x14);
					let t98 = t97 & live;
					if !any(&t98) { break; }
					let t99 = splat64(arg0 as usize as u64);
					let t100 = splat(x1);
					let t101 = splat(x13);
					let t102 = i5d33d2aa01d32f85(l, lid0, live, t99, t100, t101);
					let t103 = live & t102;
					if any(&t103) {
						let t104 = ne64(x6, splat64(0u64));
						let t105 = t103 & t104;
						if any(&t105) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t106 = x7 + x10;
								let t107 = splat64(arg0 as usize as u64);
								let t108 = splat(x1);
								let t109 = splat(x13);
								let t110 = splat(x15);
								let t111 = icd93a33c675e0c2e(l, lid0, t105, t107, t108, t109, t110);
								let t112 = bits(&t105);
								if t112.count_ones() <= 2 {
									let t113 = words4(x6);
									let t114 = words2(t106);
									let t115 = words4(t111);
									let mut t116 = t112;
									while t116 != 0 {
										let j = t116.trailing_zeros() as usize;
										t116 &= t116 - 1;
										let t117 = splat64((((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8) as usize as u64);
										let t118 = splat(t114[j]);
										let t119 = splat64((((t115[8 + j] as u64) << 32 | t115[j] as u64) as i64) as u64);
										iedffcc8985d70d1a(l, lid0, splat(u32::MAX), t117, t118, x15, t119);
									}
								} else {
									iedffcc8985d70d1a(l, lid0, t105, x6, t106, x15, t111);
								}
								let t120 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t121 = x7 + x10;
							let t122 = bits(&t105);
							if t122.count_ones() <= 2 {
								let t123 = words4(x6);
								let t124 = words2(t121);
								let mut t125 = t122;
								while t125 != 0 {
									let j = t125.trailing_zeros() as usize;
									t125 &= t125 - 1;
									let t126 = splat64((((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8) as usize as u64);
									let t127 = splat(t124[j]);
									let t128 = splat((-1i32) as u32);
									ieb155301f9059575(l, lid0, splat(u32::MAX), t126, t127, t128);
								}
							} else {
								let t129 = splat((-1i32) as u32);
								ieb155301f9059575(l, lid0, t105, x6, t121, t129);
							}
						}
						let t130 = x10;
						x10 = x10 - t103;
					}
					let t131 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t132 = ne64(x6, splat64(0u64));
			let t133 = live & t132;
			{
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t134 = x7 + x10;
					let t135: R<4>;
					let t136 = bits(&t133);
					if t136.count_ones() <= 2 {
						let t137 = words4(x2);
						let t138 = words2(x3);
						let mut t139 = [0u32; 16];
						let mut t140 = t136;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = splat64((((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8) as usize as u64);
							let t142 = splat(t138[j]);
							let t143 = splat(x16);
							let t144 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t141, t142, t143);
							t139[j] = vgetq_lane_u32::<0>(t144[0]);
							t139[8 + j] = vgetq_lane_u32::<0>(t144[2]);
						}
						t135 = regs4(t139);
					} else {
						let t145 = splat(x16);
						t135 = i1c5ec8f209decd30(l, lid0, t133, x2, x3, t145);
					}
					let t146 = bits(&t133);
					if t146.count_ones() <= 2 {
						let t147 = words4(x6);
						let t148 = words2(t134);
						let t149 = words4(t135);
						let mut t150 = t146;
						while t150 != 0 {
							let j = t150.trailing_zeros() as usize;
							t150 &= t150 - 1;
							let t151 = splat64((((t147[8 + j] as u64) << 32 | t147[j] as u64) as usize as *const u8) as usize as u64);
							let t152 = splat(t148[j]);
							let t153 = splat64((((t149[8 + j] as u64) << 32 | t149[j] as u64) as i64) as u64);
							iedffcc8985d70d1a(l, lid0, splat(u32::MAX), t151, t152, x16, t153);
						}
					} else {
						iedffcc8985d70d1a(l, lid0, t133, x6, t134, x16, t135);
					}
					let t154 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t155 = x7 + x10;
				let t156 = bits(&t133);
				if t156.count_ones() <= 2 {
					let t157 = words4(x6);
					let t158 = words2(t155);
					let mut t159 = t156;
					while t159 != 0 {
						let j = t159.trailing_zeros() as usize;
						t159 &= t159 - 1;
						let t160 = splat64((((t157[8 + j] as u64) << 32 | t157[j] as u64) as usize as *const u8) as usize as u64);
						let t161 = splat(t158[j]);
						let t162 = splat(1i32 as u32);
						ieb155301f9059575(l, lid0, splat(u32::MAX), t160, t161, t162);
					}
				} else {
					let t163 = splat(1i32 as u32);
					ieb155301f9059575(l, lid0, t133, x6, t155, t163);
				}
			}
			let t164 = splat(1u32);
			let t165 = x10 + t164;
			res = bsl_r(live, t165, res);
			live = live & !live;
		}
	}
	res
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn id92f2cc85df33439(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z2);
	res = idb754bd10880e1f3(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `rr_leaf`.
pub(super) unsafe fn id9441a028714fcbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i729d339bfce10a41(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = x0 + splat64(8u64);
		let t5 = lda_u64(t4, t2);
		let t6 = x0 + splat64(32u64);
		let t7: R<2>;
		let t8 = bits(&t2);
		if t8.count_ones() <= 2 {
			let t9 = words4(t5);
			let t10 = words4(t6);
			let t11 = words2(x1);
			let mut t12 = [0u32; 8];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = splat64((((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
				let t15 = splat64((t10[8 + j] as u64) << 32 | t10[j] as u64);
				let t16 = splat(t11[j]);
				let t17 = i730610c82ac927a9(l, lid0, splat(u32::MAX), t14, t15, t16);
				t12[j] = vgetq_lane_u32::<0>(t17[0]);
			}
			t7 = regs2(t12);
		} else {
			t7 = i730610c82ac927a9(l, lid0, t2, t5, t6, x1);
		}
		let t18 = splat(4294967295u32);
		let t19 = ceq_r(t7, t18);
		t3 = bsl_r(t2, t19, t3);
	}
	res = t3;
	return res;
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn id9bfec23755621fc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = ia3e80698c8502d14(l, lid0, live, t0, t1);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn ida13d297446fe999(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<4>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words4(x1);
			let t13 = words2(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64((((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8) as usize as u64);
				let t17 = splat64((((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8) as usize as u64);
				let t18 = splat(t13[j]);
				let t19 = icf2d0c9a2e609b67(l, lid0, splat(u32::MAX), t16, t17, x2.wrapping_add(1u32), t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[8 + j] = vgetq_lane_u32::<0>(t19[2]);
			}
			t9 = regs4(t14);
		} else {
			t9 = icf2d0c9a2e609b67(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn ida1ed1fd870236e8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = if71d5b67cf53d272(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `phase_ranges`.
pub(super) unsafe fn ida58307ab92ba0eb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: *const u8, x3: R<2>) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z2;
	x4 = t0;
	x5 = x3;
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = words2(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = words2(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= (x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words2(x4);
				t8[j] = x4_j as u32;
				x4 = regs2(t8);
				let mut t9 = words2(x5);
				t9[j] = x5_j as u32;
				x5 = regs2(t9);
				let mut t10 = words2(x6);
				t10[j] = x6_j as u32;
				x6 = regs2(t10);
			}
			break;
		}
		let t11 = ix_on(t1, x4);
		let t12 = x2.wrapping_add(12usize) as *const u32;
		let mut t13 = Z2;
		let t14 = words2(t11);
		t13 = ldj_u32(|j| t12.add(t14[j] as usize) as *const u8);
		let t15 = cge_r(x5, t13);
		t1 = t1 & t15;
		if !any(&t1) { break; }
		let t16 = ix_on(t1, x4);
		let t17 = x2.wrapping_add(12usize) as *const u32;
		let mut t18 = Z2;
		let t19 = words2(t16);
		t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
		let t20 = ix_on(t1, x4);
		let t21 = x2.wrapping_add(24usize) as *const u32;
		let mut t22 = Z2;
		let t23 = words2(t20);
		t22 = ldj_u32(|j| t21.add(t23[j] as usize) as *const u8);
		let t24 = t18 * t22;
		let t25 = x6 + t24;
		x6 = bsl_r(t1, t25, x6);
		let t26 = ix_on(t1, x4);
		let t27 = x2.wrapping_add(12usize) as *const u32;
		let mut t28 = Z2;
		let t29 = words2(t26);
		t28 = ldj_u32(|j| t27.add(t29[j] as usize) as *const u8);
		let t30 = x5 - t28;
		x5 = bsl_r(t1, t30, x5);
		let t31 = x4;
		x4 = x4 - t1;
	}
	let t32 = ix_on(live, x4);
	let t33 = x2.wrapping_add(24usize) as *const u32;
	let mut t34 = Z2;
	let t35 = words2(t32);
	t34 = ldj_u32(|j| t33.add(t35[j] as usize) as *const u8);
	let t36 = x5 * t34;
	x6 = x6 + t36;
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t37 = live;
	loop {
		let t38 = bits(&t37);
		if t38.count_ones() <= 2 {
			let mut t39 = t38;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = words2(x4);
				let mut x4_j: u32 = t40[j];
				let t41 = words2(x6);
				let mut x6_j: u32 = t41[j];
				let t42 = words4(x7);
				let mut x7_j: i64 = ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64;
				let t43 = words4(x8);
				let mut x8_j: i64 = ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t44 = words4(x10);
				let mut x10_j: i64 = ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64;
				let t45 = words4(x11);
				let mut x11_j: i64 = ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64;
				loop {
					if !(x9_j < (x2.wrapping_add(24usize).wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
					x10_j = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t46: i64;
					if ((x10_j) < (x7_j)) {
						t46 = x10_j;
					} else {
						t46 = x7_j;
					}
					x7_j = t46;
					let t47: i64;
					if ((x11_j) > (x8_j)) {
						t47 = x11_j;
					} else {
						t47 = x8_j;
					}
					x8_j = t47;
					let t48 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t49 = words4(x7);
				t49[j] = x7_j as u32;
				t49[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs4(t49);
				let mut t50 = words4(x8);
				t50[j] = x8_j as u32;
				t50[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs4(t50);
				let mut t51 = words4(x10);
				t51[j] = x10_j as u32;
				t51[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs4(t51);
				let mut t52 = words4(x11);
				t52[j] = x11_j as u32;
				t52[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs4(t52);
			}
			break;
		}
		let t53 = ix_on(t37, x4);
		let t54 = x2.wrapping_add(24usize) as *const u32;
		let mut t55 = Z2;
		let t56 = words2(t53);
		t55 = ldj_u32(|j| t54.add(t56[j] as usize) as *const u8);
		let t57 = splat(x9);
		let t58 = clt_r(t57, t55);
		t37 = t37 & t58;
		if !any(&t37) { break; }
		let t59 = splat(x9);
		let t60 = x6 + t59;
		let t61 = splat(16u32);
		let t62 = t61 * t60;
		let t63 = splat(a1);
		let t64 = t63 + t62;
		let t65 = ix_on(t37, t64);
		x10 = ld_u64(a0 as *const u8, t65, 1);
		let t66 = splat(x9);
		let t67 = x6 + t66;
		let t68 = t61 * t67;
		let t69 = t63 + t68;
		let t70 = splat(8u32);
		let t71 = t69 + t70;
		let t72 = ix_on(t37, t71);
		x11 = ld_u64(a0 as *const u8, t72, 1);
		let t73 = lt64s(x10, x7);
		let mut t74 = Z4;
		let t75 = t37 & t73;
		let t76 = t37 & !t73;
		{
			t74 = bsl_w(t75, x10, t74);
		}
		{
			t74 = bsl_w(t76, x7, t74);
		}
		x7 = bsl_w(t37, t74, x7);
		let t77 = lt64s(x8, x11);
		let mut t78 = Z4;
		let t79 = t37 & t77;
		let t80 = t37 & !t77;
		{
			t78 = bsl_w(t79, x11, t78);
		}
		{
			t78 = bsl_w(t80, x8, t78);
		}
		x8 = bsl_w(t37, t78, x8);
		let t81 = t37 & live;
		let t82 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t83 = ix_on(live, x4);
	let t84 = x2 as *const u32;
	let mut t85 = Z2;
	let t86 = words2(t83);
	t85 = ldj_u32(|j| t84.add(t86[j] as usize) as *const u8);
	let t87 = splat(120u32);
	let t88 = t85 + t87;
	x12 = i1c43e472eaa43ec5(l, lid0, live, x0, t88, 8u32);
	let t89 = splat(16u32);
	let t90 = t89 * x5;
	let t91 = x12 + t90;
	let t92: R<2> = lo(t91);
	let t93 = x0 + cat_w(t92, Z2);
	sta_u64(t93, live, x7);
	let t94 = t89 * x5;
	let t95 = x12 + t94;
	let t96 = splat(8u32);
	let t97 = t95 + t96;
	let t98: R<2> = lo(t97);
	let t99 = x0 + cat_w(t98, Z2);
	sta_u64(t99, live, x8);
}

/// `src_place_pass`.
pub(super) unsafe fn ida6a0cf25c1313bc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i7b686d80dd133358(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7da03fe01ac64df7(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x3 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = ia5f340fda4d3e629(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x3 + cat_w(t13, Z2);
	sta_u32(t14, live, t7);
}

/// `cache_slots_at`.
pub(super) unsafe fn idaceecb81b4f4f0d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(360u64);
	let t1 = lda_u64(t0, live);
	let t2: R<2> = lo(t1);
	let t3 = splat(32u32);
	res = t2 + t3;
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn idb1e545a137c34cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: R<4>) -> R<4> {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [Z4; 6];
	let mut live = k;
	let mut res = Z4;
	x3 = 0u64;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	x6 = shr64(x4, 32u64 as u32);
	x7 = lo(x6);
	let t0 = splat(18446744072069020081u64 as u32);
	x8 = x7 * t0;
	x9 = x5 ^ x8;
	x10 = R(core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x11 = x9 ^ x10;
	let t1 = splat(18446744071661406827u64 as u32);
	x12 = x11 * t1;
	x13 = R(core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))));
	x14 = x12 ^ x13;
	let t2 = splat(18446744072681074229u64 as u32);
	x15 = x14 * t2;
	x16 = R(core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x17 = x15 ^ x16;
	let t3 = splat(668265263u32);
	x18 = x17 * t3;
	x19 = R(core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	x20 = x18 ^ x19;
	x21 = cat_w(lo(x17), Z2);
	x22 = cat_w(lo(x20), Z2);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `k0_item`.
pub(super) unsafe fn idb5890cf94efa19e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: &mut R<2>) -> R<2> {
	let mut x9 = Z2;
	let [mut x6, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = ia3e80698c8502d14(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = id9bfec23755621fc(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia3e80698c8502d14(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i42e747b7a081e899(l, lid0, live, x7);
	let t7 = ia4bb37e588b9217d(l, lid0, live, x9);
	let t8 = i3f99d7c884144aec(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = t9 * t8;
	let t11 = t7 + t10;
	let t12 = splat(2u32);
	let t13 = t12 * x3;
	let t14 = Z2;
	let t15 = t13 + t14;
	let t16 = splat(4u32);
	let t17 = t16 * t15;
	let t18 = t11 + t17;
	let t19: R<2> = lo(t18);
	let t20 = x6 + cat_w(t19, Z2);
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t22 = i276c53702ee3d741(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t23 = words2(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t24 = ic5c2c3e00dec9560(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t25 = iota(x4i);
	let t26 = words2(t25);
	stj_u64(live, t24, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t26[j] as usize * 200));
	let t27 = x6 + splat64(384u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t30 = cat_w(lo(t29), Z2);
	let t31 = words2(t25);
	stj_u64(live, t30, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t31[j] as usize * 200));
	let t32 = x6 + splat64(388u64);
	let t33: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
	let t35 = cat_w(lo(t34), Z2);
	let t36 = words2(t25);
	stj_u64(live, t35, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t36[j] as usize * 200));
	let t37 = x6 + splat64(392u64);
	let t38: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
	let t40 = cat_w(lo(t39), Z2);
	let t41 = words2(t25);
	stj_u64(live, t40, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t41[j] as usize * 200));
	let t42 = ia4bb37e588b9217d(l, lid0, live, x9);
	let t43 = i3f99d7c884144aec(l, lid0, live, x6, x9);
	let t44 = t9 * t43;
	let t45 = t42 + t44;
	let t46 = t12 * x3;
	let t47 = splat(1u32);
	let t48 = t46 + t47;
	let t49 = t16 * t48;
	let t50 = t45 + t49;
	let t51: R<2> = lo(t50);
	let t52 = x6 + cat_w(t51, Z2);
	res = lda_u32(t52, live);
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn idb754bd10880e1f3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let [mut x4, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64(8u64);
	let t2 = x0 + t1;
	x7 = lda_u32(t2, live);
	x8 = if0453ac4a31baddb(l, lid0, live, x0, x4, x6);
	let t3: R<4>;
	let t4 = bits(&live);
	let t5 = words4(x0);
	let t6 = words4(x8);
	let t7 = words2(x7);
	let t8 = words2(x5);
	let mut t9 = [0u32; 16];
	let mut t10 = t4;
	while t10 != 0 {
		let j = t10.trailing_zeros() as usize;
		t10 &= t10 - 1;
		let t11 = ia918bcbb1a44b03c(l, lid0, ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, (t6[8 + j] as u64) << 32 | t6[j] as u64, t7[j], t8[j]);
		t9[j] = vgetq_lane_u32::<0>(t11[0]);
		t9[8 + j] = vgetq_lane_u32::<0>(t11[2]);
	}
	t3 = regs4(t9);
	x9 = t3;
	res = x9;
	return res;
}

/// `src_rank`.
pub(super) unsafe fn idbdf0739d3db405b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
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
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13 = ifc5bb650e8ecd0bf(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn idc7bcce12cae5dce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i75d4f05d4d87f9ab(l, lid0, live, x0, x1, x2);
	let t0 = i78fcc225d21767ea(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `sk_label_remove`.
pub(super) unsafe fn idea3bad5f7343790(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, mut x2: R<4>) {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		return;
	}
	x3 = i1faac4a8ce5bb07b(l, lid0, live, x0, x1);
	let t3 = x0 + splat64(18768u64);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = t7 + splat64(1u64.wrapping_mul(8u64));
	x4 = lda_u64(t8, live);
	let t9 = lt64(x2, x4);
	let mut t10 = Z4;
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
	let t14: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t15: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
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
	let t32: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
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

/// `doc_of`.
pub(super) unsafe fn idec3918503443a98(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 8] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = i85bc70d2d1fc67db(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = i85bc70d2d1fc67db(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = i4c8fadfa41542ed9(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `own_live`.
pub(super) unsafe fn idee90a11470583dd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = if989de476be4953d(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = i4f33b62979af996e(l, lid0, t0, x0, x6);
		let t3 = ie6bdfd49698c683c(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `clif_col_at`.
pub(super) unsafe fn idfe89e68de9b5423(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x14: u64 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let [mut x4, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z4; 26];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + x4;
	x7 = lda_u32(t1, live);
	x8 = cat_w(lo(x5), Z2);
	x9 = cat_w(lo(x6), Z2);
	let t2: R<2> = lo(x8);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<2> = lo(t4);
	x10 = shrv64(x9, t5);
	x11 = x10 + splat64(1u64);
	let t6 = i0cfeab65699c236e(l, lid0, live, x11);
	x12 = cat_w(lo(t6), Z2);
	x13 = splat64(63u64) - x12;
	x14 = 1u64;
	let t7: R<2> = lo(x13);
	let t8 = t7 & t3;
	let t9: R<2> = lo(t8);
	x15 = shlv64(splat64(x14), t9);
	x16 = x15 + splat64(18446744073709551615u64);
	let t10: R<2> = lo(x8);
	let t11 = t10 & t3;
	let t12: R<2> = lo(t11);
	x17 = shlv64(x16, t12);
	x18 = x9 - x17;
	x19 = x8 + x13;
	x20 = x19 + splat64(18446744073709551614u64);
	let t13: R<2> = lo(x20);
	let t14 = t13 & t3;
	let t15: R<2> = lo(t14);
	x21 = shrv64(x18, t15);
	x22 = shl64(x13, 2u64 as u32);
	x23 = x22 + x21;
	let t16: R<2> = lo(x20);
	let t17 = t16 & t3;
	let t18: R<2> = lo(t17);
	x24 = shlv64(splat64(x14), t18);
	x25 = x24 + splat64(18446744073709551615u64);
	x26 = x18 & x25;
	x27 = shl64(x23, 3u64 as u32);
	x28 = x4 + x27;
	let t19 = x28 + splat64(8u64);
	let t20 = x0 + t19;
	x29 = lda_u64(t20, live);
	x30 = x4 + x29;
	x31 = cat_w(lo(x7), Z2);
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `merge_ranks_items_n`.
pub(super) unsafe fn idfebbdc45f830aac(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = t17 + splat64(20u64);
		let t19 = lda_u32(t18, t14);
		let t20: R<2>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t25 = i09079509f58307b1(l, lid0, splat(u32::MAX), t24);
				t22[j] = t25;
			}
			t20 = regs2(t22);
		} else {
			t20 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t26: R<2>;
		let t27 = bits(&t14);
		if t27.count_ones() <= 2 {
			let t28 = words2(t19);
			let t29 = words2(t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = splat(t28[j]);
				let t33 = splat(t29[j]);
				let t34 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t32, t33);
				t30[j] = vgetq_lane_u32::<0>(t34[0]);
			}
			t26 = regs2(t30);
		} else {
			t26 = i82ac3939e193989a(l, lid0, t14, t19, t20);
		}
		let t35 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t36 = ix_on(t14, t4);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38: R<2>;
		let t39 = bits(&t14);
		if t39.count_ones() <= 2 {
			let mut t40 = [0u32; 8];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t43 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t42);
				t40[j] = t43;
			}
			t38 = regs2(t40);
		} else {
			t38 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t44 = t37 * t38;
		let t45: R<2>;
		let t46 = bits(&t14);
		if t46.count_ones() <= 2 {
			let t47 = words2(t26);
			let t48 = words2(t44);
			let mut t49 = [0u32; 8];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = splat(t47[j]);
				let t52 = splat(t48[j]);
				let t53 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t51, t52);
				t49[j] = vgetq_lane_u32::<0>(t53[0]);
			}
			t45 = regs2(t49);
		} else {
			t45 = i82ac3939e193989a(l, lid0, t14, t26, t44);
		}
		t12 = bsl_r(t14, t45, t12);
	}
	res = t12;
	return res;
}

/// `rel_create`.
pub(super) unsafe fn idff11559766b8b6c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x4 + t0;
	let t2 = splat(776u32);
	let t3 = t1 * t2;
	let t4 = splat(256u32);
	x7 = t4 + t3;
	let t5 = splat(64u32);
	x8 = i9768c76b245be2e4(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = t10 & live;
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = x8 + t12;
			let t14: R<2> = lo(t13);
			let t15 = x0 + cat_w(t14, Z2);
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z2;
		let t18 = x8 + t17;
		let t19: R<2> = lo(t18);
		let t20 = x0 + cat_w(t19, Z2);
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = x8 + t21;
		let t23: R<2> = lo(t22);
		let t24 = x0 + cat_w(t23, Z2);
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<2> = lo(x8);
		let t31 = x0 + cat_w(t30, Z2);
		let t32 = t31 + splat64(16u64);
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z2;
		let t35 = live & t33;
		let t36 = live & !t33;
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = x8 + t37;
		let t39: R<2> = lo(t38);
		let t40 = x0 + cat_w(t39, Z2);
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44: R<2>;
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = words2(x6);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = splat(t46[j]);
				let t50 = i66a0ee5af13893a2(l, lid0, splat(u32::MAX), t49);
				t47[j] = t50;
			}
			t44 = regs2(t47);
		} else {
			let t51 = i66a0ee5af13893a2(l, lid0, live, x6);
			t44 = splat(t51);
		}
		let t52 = bits(&live);
		if t52.count_ones() <= 2 {
			let t53 = words4(x0);
			let t54 = words2(t42);
			let t55 = words2(t43);
			let t56 = words2(x4);
			let t57 = words2(t44);
			let mut t58 = t52;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = splat64((((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8) as usize as u64);
				let t60 = splat(t54[j]);
				let t61 = splat(t55[j]);
				let t62 = splat64((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(8)) as usize as u64);
				let t63 = splat(t56[j]);
				let t64 = splat(t57[j]);
				i135b2c48698d8efd(l, lid0, splat(u32::MAX), t59, t60, t61, t62, t63, t64);
			}
		} else {
			let t65 = iota(x3i);
			let t66: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(t65[r])));
			let t67: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(t65[r])));
			let t68 = cat_w(t66, t67);
			let t69 = splat64(x3b as usize as u64) + t68;
			let t70 = cat_w(lo(t69), hi(t69));
			i135b2c48698d8efd(l, lid0, live, x0, t42, t43, t70, x4, t44);
		}
		x10 = t17;
		x10 = splat(4u32);
		let t71 = splat(72u32);
		let t72 = x8 + t71;
		let t73 = x8 + t4;
		let t74 = x4 * t2;
		let t75 = t73 + t74;
		let t76 = splat(6u32);
		i7c02f2a6bc981143(l, lid0, live, x0, t72, t75, &mut x10, t0, t76);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `work_of`.
pub(super) unsafe fn ie013b1464237841f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [Z2; 14];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = splat(552u32);
	let t1 = ibcacd1d7ecc3da61(l, lid0, live, t0);
	let t2: R<2> = lo(t1);
	x2_0 = x0 + cat_w(t2, Z2);
	let t3 = addrs_w(x2_0, live);
	x2_8 = x1;
	let t4 = splat(64u32);
	let t5 = x1 + t4;
	let t6 = splat(1u32);
	let t7 = t5 - t6;
	x2_12 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat(4u32);
	let t9 = t8 * x1;
	let t10 = x3 + t9;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = t8 * x1;
	let t12 = x3 + t11;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = t8 * x1;
	let t14 = x3 + t13;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = x2_12 + t6;
	let t16 = t8 * t15;
	let t17 = x3 + t16;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = x2_12 + t6;
	let t19 = t8 * t18;
	let t20 = x3 + t19;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = t8 * x1;
	let t22 = x3 + t21;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = t8 * x1;
	let t24 = x3 + t23;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = t8 * x1;
	let t26 = x3 + t25;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = x1 + t6;
	let t28 = t8 * t27;
	let t29 = x3 + t28;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = t8 * x1;
	let t31 = x3 + t30;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t31);
	x2_56 = x3;
	let mut t32 = [[0u8; 64]; 8];
	let t33 = words4(x2_0);
	let t34 = words2(x2_8);
	let t35 = words2(x2_12);
	let t36 = words2(x2_16);
	let t37 = words2(x2_20);
	let t38 = words2(x2_24);
	let t39 = words2(x2_28);
	let t40 = words2(x2_32);
	let t41 = words2(x2_36);
	let t42 = words2(x2_40);
	let t43 = words2(x2_44);
	let t44 = words2(x2_48);
	let t45 = words2(x2_52);
	let t46 = words2(x2_56);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t46[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn ie01baf56db988b3b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = iedefa7f9f3d1457f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(arg0 as usize as u64);
	let t31 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t34 = i803995b7480c73df(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t35 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t24, 184);
	let t36 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t26.as_ptr() as *const u8, 0u32);
	let t37 = t35 * t36;
	let t38 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t32, t33, t37);
	i4900482e7aa47a82(l, lid0, t20.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `side_b`.
pub(super) unsafe fn ie0aca342e0e9e438(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `intern_hash_items_n`.
#[inline]
pub(super) unsafe fn ie12f471b23ce339e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	res = ib4d4ea5f521330a7(l, lid0, live, t2);
	return res;
}

