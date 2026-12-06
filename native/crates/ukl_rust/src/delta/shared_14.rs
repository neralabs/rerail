//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_count_inner`.
pub(super) unsafe fn i481691c286c804af(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x16 = Z2;
	let mut x18 = Z4;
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x16 = i64a8b1a91d7758ef(l, lid0, live, x13, x14, x11, t0, (arg2 as *const u32).read_unaligned(), x15);
		let t11 = ieff45cb2eb5b3c2b(l, lid0, live, x16);
		let mut t12 = Z2;
		let t13 = live & t11;
		let t14 = live & !t11;
		{
			let t15 = splat(1610612737u32);
			t12 = bsl_r(t13, t15, t12);
		}
		{
			let t16 = Z2;
			t12 = bsl_r(t14, t16, t12);
		}
		let t17 = splat64(x11 as usize as u64);
		let t18 = splat(3u32);
		let t19 = i3440cf059c1b5924(l, lid0, live, t17, t0, t18);
		let t20 = words2(t19);
		stj_u32(live, t12, |j| (x11 as *mut u8).add(t20[j] as usize * 1));
		let t21 = splat(4294967294u32);
		let t22 = ceq_r(x16, t21);
		let t23 = live & t22;
		if any(&t23) {
			let t24: R<4>;
			let t25 = bits(&t23);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t24 = regs4(t26);
			} else {
				let t30 = if760e5411abc21d8(l, lid0, t23, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31: R<4>;
			let t32 = bits(&t23);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 16];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t31 = regs4(t33);
			} else {
				let t37 = if760e5411abc21d8(l, lid0, t23, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t31 = splat64(t37 as usize as u64);
			}
			let t38 = i47995c72704be100(l, lid0, t23, arg1, x12, t24, 5u32, x15, 2u32, t31);
			let t39: R<2>;
			let t40 = bits(&t23);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x10.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = regs2(t41);
			} else {
				let t44 = splat64(x11 as usize as u64);
				let t45 = splat(1u32);
				t39 = i3440cf059c1b5924(l, lid0, t23, t44, t0, t45);
			}
			let t46 = ix_on(t23, t39);
			let t47 = ld_u32(x11 as *const u8, t46, 1);
			let t48 = splat(8u32);
			let t49 = t48 * t47;
			let t50 = splat(2u32);
			let t51 = t49 + t50;
			let t52 = splat(4u32);
			let t53 = t52 * t51;
			let t54: R<2> = lo(t53);
			let t55 = splat64(x12.wrapping_add(480usize) as usize as u64) + cat_w(t54, Z2);
			x18 = cat_w(lo(t55), hi(t55));
			let t56 = addrs_w(x18, t23);
			let t57 = id53e734a915d28e8(l, lid0, t23, arg0, x13, x14, t38.as_ptr() as *const u8, 0u32, x11, x10);
			let t58: R<2> = lo(t57);
			let t59 = splat(4294967295u32);
			let t60 = t59 - t58;
			let t61 = i574d8ee121029aee(l, lid0, t23, x18, t60);
		}
		let t62 = live & !t22;
		{
			let t63 = splat(4294967293u32);
			let t64 = ceq_r(x16, t63);
			let t65 = t62 & t64;
			{
				ie156a8186161e7b1(l, lid0, t65, x12, arg5, 1u32);
			}
			let t66 = t62 & !t64;
			{
				let t67 = splat(4294967292u32);
				let t68 = ceq_r(x16, t67);
				let t69 = t66 & t68;
				{
					ie156a8186161e7b1(l, lid0, t69, x12, arg5, 4u32);
				}
			}
		}
	}
}

/// `wave_seed_seed_items_n`.
pub(super) unsafe fn i481dec7e8c2d03a2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i1e2d3349cf137065(l, lid0, live, t0, t1, t2, t3, t4, (x2.wrapping_add(8usize) as *const u32).read_unaligned());
	return res;
}

/// `by_cols`.
pub(super) unsafe fn i4826cab66bce2f14(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i594446d77c34e6b4(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i594446d77c34e6b4(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7 = t0 & t6;
		{
			let t8 = lt64s(x4, x5);
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = clt_r(x1, x2);
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `chains_scan_items_n`.
#[inline]
pub(super) unsafe fn i4842ca45fcc05a3d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ix_ordered`.
#[inline]
pub(super) unsafe fn i484e05a42db164fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i7742afe5b101574c(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `wv_gcand`.
#[inline]
pub(super) unsafe fn i488a5356ac379b52(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iae392f945d2abb10(l, lid0, live, x0, x1, x2, x3, &mut x4, &mut x7, &mut x5, &mut x8, &mut x6);
	res = x6;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn i488ccdf68f33ad5e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r])));
	let t6 = live & t5;
	{
		let t7 = cat_w(t6, t6);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10 = live & !t5;
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = words4(x1);
			let t13 = words4(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i4eeba803173490f2(l, lid0, splat(u32::MAX), x0, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			ia6dfdb76760e17b9(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i48e67b186993ebd1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `layer_part`.
pub(super) unsafe fn i491086509b327e99(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 80);
	x2 = ied1a1717c6a5b3c8(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 80);
	x3 = iab637e69ae2fad5d(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 80);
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
				let t16 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
				t14[8 + j] = vgetq_lane_u32::<0>(t16[2]);
			}
			t10 = regs4(t14);
		} else {
			let t17 = Z2;
			t10 = iafb2cfadabd7f763(l, lid0, t5, t9, x5, t17);
		}
		let t18 = lt64s(t10, x1);
		let t19 = t5 & t18;
		{
			let t20 = splat(1u32);
			let t21 = x5 + t20;
			x2 = bsl_r(t19, t21, x2);
		}
		let t22 = t5 & !t18;
		{
			x3 = bsl_r(t22, x5, x3);
		}
	}
	let t23 = clt_r(x2, x4);
	let t24 = live & t23;
	let mut t25: R<2> = t23;
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t26, 80);
		let t28: R<4>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 16];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
			}
			t28 = regs4(t32);
		} else {
			let t35 = Z2;
			t28 = iafb2cfadabd7f763(l, lid0, t24, t27, x2, t35);
		}
		let t36 = eq64(t28, x1);
		t25 = bsl_r(t24, t36, t25);
	}
	let mut t37 = Z2;
	let t38 = live & t25;
	let t39 = live & !t25;
	{
		t37 = bsl_r(t38, x2, t37);
	}
	{
		let t40 = splat(4294967295u32);
		t37 = bsl_r(t39, t40, t37);
	}
	res = t37;
	return res;
}

/// `consolidate_enckeys_items_n`.
pub(super) unsafe fn i494c2b49e2845308(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `i128_bottom`.
pub(super) unsafe fn i49603c8a2b0ca8f2(l: &Launch, lid0: u32, k: R<2>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = 0u64;
	x0_8 = (-9223372036854775807i64).wrapping_sub(1i64);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `consolidate_encsum_items_inner`.
pub(super) unsafe fn i498c52d40fffafd2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i90b50608b272300f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i90b50608b272300f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_head_room_inner`.
pub(super) unsafe fn i498d86b0f5d400d1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x27: [R<2>; 6] = [Z2; 6];
	let mut x30 = [0u8; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x24: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x20, mut x21, mut x22, mut x23, mut x25, mut x28] = [Z2; 6];
	let mut x29 = Z4;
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
		x11 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = i6a166fea354a0ab7(l, lid0, live, x11);
		if !(t11) {
			return;
		}
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		let t12 = Z2;
		x20 = t12;
		x21 = t12;
		x22 = t12;
		x23 = t12;
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = ibd9704073a446717(l, lid0, live, arg1, t13, t14, 5u32, x19, 2u32, t15);
		x25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x26 = 0u32;
		let mut t17 = live;
		loop {
			let t18: R<2>;
			let t19 = bits(&t17);
			if t19.count_ones() <= 2 {
				let mut t20 = [0u32; 8];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = ib088d4c63183690b(l, lid0, splat(u32::MAX), x16);
					t20[j] = t22;
				}
				t18 = regs2(t20);
			} else {
				let t23 = ib088d4c63183690b(l, lid0, t17, x16);
				t18 = splat(t23);
			}
			let t24 = splat(x26);
			let t25 = clt_r(t24, t18);
			t17 = t17 & t25;
			if !any(&t17) { break; }
			let mut t26 = Z2;
			let t27 = splat(x26);
			let t28 = t16.as_ptr();
			x28 = i71dfc7df81428290(l, lid0, t17, arg0, x12, x13, x14, x15, t28, x16, x17, t27, x18, x19, &mut x27);
			let t29 = splat(4294967295u32);
			let t30 = ceq_r(x28, t29);
			let t31 = t17 & t30;
			if any(&t31) {
				t26 = t26 | t31;
			}
			let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t26[r])));
			if any(&t32) {
				let t33 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x25 = bsl_r(t32, t33, x25);
				let t34 = cgt_r(x27[1], x20);
				let t35 = t32 & t34;
				{
					x20 = bsl_r(t35, x27[1], x20);
				}
				let t36: R<2>;
				let t37 = bits(&t32);
				if t37.count_ones() <= 2 {
					let t38 = words2(x28);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x17, t38[j]);
						t39[j] = t41;
					}
					t36 = regs2(t39);
				} else {
					t36 = i5b5f1786a106057f(l, lid0, t32, x17, x28);
				}
				let t42 = x27[1] + t12;
				let t43 = splat(8u32);
				let t44 = t43 * t42;
				let t45 = t36 + t44;
				let t46 = ix_on(t32, t45);
				x29 = ld_u64(x17 as *const u8, t46, 1);
				let t47: R<2>;
				let t48 = bits(&t32);
				if t48.count_ones() <= 2 {
					let t49 = words2(x28);
					let mut t50 = [0u32; 8];
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x17, t49[j]);
						t50[j] = t52;
					}
					t47 = regs2(t50);
				} else {
					t47 = i5b5f1786a106057f(l, lid0, t32, x17, x28);
				}
				let t53 = splat(5u32);
				let t54 = x27[1] + t53;
				let t55 = t43 * t54;
				let t56 = t47 + t55;
				let t57 = ix_on(t32, t56);
				let t58 = ld_u64(x17 as *const u8, t57, 1);
				let t59: R<2> = lo(t58);
				let t60 = x22 + t59;
				x22 = bsl_r(t32, t60, x22);
				let t61 = x29 & splat64(1i64 as u64);
				let t62 = eq64(t61, splat64(0i64 as u64));
				let t63 = splat(if x11 == 5u32 { u32::MAX } else { 0 });
				let t64 = t62 | t63;
				let t65 = t32 & t64;
				if any(&t65) {
					let t66 = x29 & splat64(1i64 as u64);
					let t67 = eq64(t66, splat64(0i64 as u64));
					let mut t68 = Z2;
					let t69 = t65 & t67;
					let t70 = t65 & !t67;
					{
						let t71 = splat(1u32);
						t68 = bsl_r(t69, t71, t68);
					}
					{
						t68 = bsl_r(t70, t12, t68);
					}
					let t72 = x21 + t68;
					x21 = bsl_r(t65, t72, x21);
					let t73: R<2>;
					let t74 = bits(&t65);
					if t74.count_ones() <= 2 {
						let t75 = words2(x28);
						let mut t76 = [0u32; 8];
						let mut t77 = t74;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x17, t75[j]);
							t76[j] = t78;
						}
						t73 = regs2(t76);
					} else {
						t73 = i5b5f1786a106057f(l, lid0, t65, x17, x28);
					}
					let t79 = splat(2u32);
					let t80 = x27[1] + t79;
					let t81 = t43 * t80;
					let t82 = t73 + t81;
					let t83 = ix_on(t65, t82);
					let t84 = ld_u64(x17 as *const u8, t83, 1);
					let t85: R<2> = lo(t84);
					let t86 = splat(16u32);
					let t87 = t86 * t85;
					let t88 = x23 + t87;
					x23 = bsl_r(t65, t88, x23);
				}
			}
			let t89 = t17 & live;
			let t90 = x26;
			x26 = x26.wrapping_add(1u32);
		}
		let t91 = !x25;
		let t92 = live & !t91;
		let mut t93: R<2> = t91;
		if any(&t92) {
			let t94: R<4>;
			let t95 = bits(&t92);
			if t95.count_ones() <= 2 {
				let mut t96 = [0u32; 16];
				let mut t97 = t95;
				while t97 != 0 {
					let j = t97.trailing_zeros() as usize;
					t97 &= t97 - 1;
					let t98 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t99: u64 = t98 as usize as u64;
					t96[j] = t99 as u32;
					t96[8 + j] = (t99 >> 32) as u32;
				}
				t94 = regs4(t96);
			} else {
				let t100 = if760e5411abc21d8(l, lid0, t92, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t94 = splat64(t100 as usize as u64);
			}
			let t101: R<2>;
			let t102 = bits(&t92);
			if t102.count_ones() <= 2 {
				let t103 = words4(t94);
				let t104 = words2(x20);
				let t105 = words2(x21);
				let t106 = words2(x22);
				let t107 = words2(x23);
				let mut t108 = [0u32; 8];
				let mut t109 = t102;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110 = i8da385484c37a99a(l, lid0, ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j], t105[j], t106[j], t107[j], x30.as_mut_ptr() as *const u8);
					t108[j] = if t110 { u32::MAX } else { 0 };
				}
				t101 = regs2(t108);
			} else {
				t101 = i866100985e805f2d(l, lid0, t92, t94, x20, x21, x22, x23, x30.as_mut_ptr() as *const u8);
			}
			let t111 = !t101;
			t93 = bsl_r(t92, t111, t93);
		}
		let t112 = live & t93;
		{
			live = live & !t112;
		}
		if any(&live) {
			let t113 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t114 = ib2989c8fdf5272b1(l, lid0, live, t113, x30.as_mut_ptr() as *const u8);
			let t115 = i8e0c80718530827d(l, lid0, live, arg5, 17u32, t114 as u64);
			if !(t115) {
				return;
			}
			let t116 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i1832ab6a47ae8b7f(l, lid0, live, t116, x30.as_mut_ptr() as *const u8);
		}
	}
}

/// `sk_add`.
pub(super) unsafe fn i4a2554bc7fe884ec(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ia759442367c80db3(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = i43d0fbee369d1fce(l, lid0, live, x3);
	let t0 = ix_on(live, x4);
	let t1 = ld_u8(x0.wrapping_add(80usize) as *const u8, t0, 1);
	let t2 = cgt_r(x5, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(x5[r], vdupq_n_u32(255))));
		let t5 = words2(x4);
		stj_u8(t3, t4, |j| (x0.wrapping_add(80usize) as *mut u8).add(t5[j] as usize * 1));
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t6 = ib0878767ac240d2f(l, lid0, live, x4, x5);
		let t7 = ix_on(live, t6);
		let t8 = x0.wrapping_add(51536usize) as *const u32;
		let mut t9 = Z2;
		let t10 = words2(t7);
		t9 = ldj_u32(|j| t8.add(t10[j] as usize) as *const u8);
		let t11 = splat(x2 as u32);
		let t12 = t9 + t11;
		let t13 = words2(t6);
		stj_u32(live, t12, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	i1893de426340f050(l, lid0, live, x0, x3, x2 as i64);
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		let t14 = i7d46a77c76a00f34(l, lid0, live, x0, x1, x2);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			i7d8b1704d682291d(l, lid0, live, x0);
			x6 = 0u32;
			loop {
				if !((x6 as u64) < (x0.wrapping_add(48usize) as *const u64).read_unaligned()) { break; }
				let mut t16: bool = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
				if t16 {
					t16 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
				}
				if t16 {
					let t17: i64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t18: u64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					ibbc77d3b7a0c1334(l, lid0, live, x0, t17, t18);
				}
				let t19 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			ia05117e733b86a7c(l, lid0, live, x0, x1, x2);
			i994006b7f41d1245(l, lid0, live, x0);
		}
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			let t20 = i2aa2da3c20e2ba1b(l, lid0, live, x0, x1, x2);
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = ica40f2af5d38ade3(l, lid0, live, x1);
				let t23 = splat(if (x0.wrapping_add(32usize) as *const u64).read_unaligned() < 1024u64 { u32::MAX } else { 0 });
				x7 = t22 & t23;
				let t24 = live & x7;
				{
					let t25 = bits(&t24);
					if t25.count_ones() <= 2 {
						let mut t26 = t25;
						while t26 != 0 {
							let j = t26.trailing_zeros() as usize;
							t26 &= t26 - 1;
							id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						id84be3b65dfadb76(l, lid0, t24, x0);
					}
				}
				let t27 = live & !x7;
				{
					let t28 = bits(&t27);
					if t28.count_ones() <= 2 {
						let mut t29 = t28;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i7d8b1704d682291d(l, lid0, t27, x0);
					}
				}
				x8 = 0u32;
				't30: loop {
					if !(x8 < 4096u32) { break; }
					't31: {
						x9 = (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
						if ((x9) == (0u64)) {
							break 't31;
						}
						let t32 = live & x7;
						{
							let t33 = bits(&t32);
							if t33.count_ones() <= 2 {
								let mut t34 = t33;
								while t34 != 0 {
									let j = t34.trailing_zeros() as usize;
									t34 &= t34 - 1;
									i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								i86f4914f715e4109(l, lid0, t32, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
						let t35 = live & !x7;
						{
							let t36 = bits(&t35);
							if t36.count_ones() <= 2 {
								let mut t37 = t36;
								while t37 != 0 {
									let j = t37.trailing_zeros() as usize;
									t37 &= t37 - 1;
									ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								ibbc77d3b7a0c1334(l, lid0, t35, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
					}
					let t38 = x8;
					x8 = x8.wrapping_add(1u32);
				}
				let t39 = live & x7;
				if any(&t39) {
					let t40: R<2>;
					let t41 = bits(&t39);
					if t41.count_ones() <= 2 {
						let t42 = words4(x1);
						let mut t43 = [0u32; 8];
						let mut t44 = t41;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = ifa49ba47416eaa35(l, lid0, splat(u32::MAX), x0, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64, x2);
							t43[j] = if t45 { u32::MAX } else { 0 };
						}
						t40 = regs2(t43);
					} else {
						t40 = i7d46a77c76a00f34(l, lid0, t39, x0, x1, x2);
					}
				}
				let t46 = live & !x7;
				if any(&t46) {
					let t47 = bits(&t46);
					if t47.count_ones() <= 2 {
						let t48 = words4(x1);
						let mut t49 = t47;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, x2);
						}
					} else {
						ia05117e733b86a7c(l, lid0, t46, x0, x1, x2);
					}
					let t50 = bits(&t46);
					if t50.count_ones() <= 2 {
						let mut t51 = t50;
						while t51 != 0 {
							let j = t51.trailing_zeros() as usize;
							t51 &= t51 - 1;
							i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i994006b7f41d1245(l, lid0, t46, x0);
					}
				}
			}
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t52 = i13bfcce8758bdb49(l, lid0, live, x0, x1, x2 as i64);
				let t53 = !t52;
				let t54 = live & t53;
				if any(&t54) {
					let t55 = bits(&t54);
					if t55.count_ones() <= 2 {
						let t56 = words4(x1);
						let mut t57 = t55;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							i63cfae6f33428ebd(l, lid0, splat(u32::MAX), x0, ((t56[8 + j] as u64) << 32 | t56[j] as u64) as i64, x2);
						}
					} else {
						i4cae126d0d30f3f4(l, lid0, t54, x0, x1, x2);
					}
				}
			}
		}
	}
}

/// `ukl_sg_min`.
#[inline]
pub(super) unsafe fn i4a382eaf33a9c0b3(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i9587f3e8e66a8949(l, lid0, live, x0);
	return res;
}

/// `i128_lt`.
pub(super) unsafe fn i4a8d0c90f1d71eb9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}

/// `fx_hi`.
pub(super) unsafe fn i4a9041f1e6132c11(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1d90177fe1bf76b0(l, lid0, live, x0b, x0i, x1);
	let t1 = idc387e634f61b641(l, lid0, live, x0b, x0i);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = iota(x0i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
		let t8 = splat(4u32);
		let t9 = t8 * x1;
		let t10 = splat(448u32);
		let t11 = t10 + t9;
		let t12: R<2> = lo(t11);
		let t13 = t7 + cat_w(t12, Z2);
		let t14 = lda_u32(t13, t3);
		t2 = bsl_r(t3, t14, t2);
	}
	{
		let t15 = Z2;
		t2 = bsl_r(t4, t15, t2);
	}
	res = t0 - t2;
	return res;
}

/// `drop_part`.
pub(super) unsafe fn i4ab90d71ea33b646(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>, x3: *const u8, x4: R<2>, x5: i32) -> R<2> {
	let mut x6: [R<2>; 65] = [Z2; 65];
	let mut x7: [R<2>; 65] = [Z2; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x8 = Z2;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i8d6c53234519eecb(l, lid0, live, x0.wrapping_add((x9 as u64).wrapping_mul(80u64) as usize), x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = bsl_r(live, x10_0, x6[t4]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = bsl_r(live, x10_4, x7[t5]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let mut t9 = Z2;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = t7 & t13;
			let mut t15: R<2> = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = t14 & !t16;
				let mut t18: R<2> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t22 = cat_w(t20, t21);
					let t23: [u32; 8] = words2(t17);
					let t24: [u32; 8] = core::array::from_fn(|j| if t23[j] != 0 { let e = words2(lo(t22))[j] / 4; assert!(e < 65); e } else { 0 });
					let t25 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t24[j] as usize * 8 + j)));
					let t26 = i6f412e9793d8b4e4(l, lid0, t17, x0.wrapping_add((x12 as u64).wrapping_mul(80u64) as usize), x6[t19], x0, x11, t25);
					t18 = bsl_r(t17, t26, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t27 = t7 & t15;
			{
				let t28 = splat(x12);
				x11 = bsl_r(t27, t28, x11);
			}
			let t29 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t30 = ceq_r(x11, t10);
		let t31 = t7 & t30;
		{
			res = bsl_r(t31, x8, res);
			live = live & !t31;
		}
		let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r])));
		if any(&t32) {
			let t33: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t34: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t35 = cat_w(t33, t34);
			let t36: [u32; 8] = words2(t32);
			let t37: [u32; 8] = core::array::from_fn(|j| if t36[j] != 0 { let e = words2(lo(t35))[j] / 4; assert!(e < 65); e } else { 0 });
			let t38 = regs2(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t37[j] as usize * 8 + j)));
			let t39 = t38;
			let t40 = splat(1u32);
			let t41 = t38 + t40;
			let t42: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
			let t43: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
			let t44 = cat_w(t42, t43);
			let t45: [u32; 8] = words2(t32);
			let t46: [u32; 8] = core::array::from_fn(|j| if t45[j] != 0 { let e = words2(lo(t44))[j] / 4; assert!(e < 65); e } else { 0 });
			let t47: [u32; 8] = words2(t32);
			let t48 = words2(t41);
			for j in 0..8 { if t47[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t46[j] as usize * 8 + h * 8 + j) = t48[h * 8 + j]; } } }
			x13 = t39;
			let t49 = ix_on(t32, x11);
			let t50 = ld_u8(x0.wrapping_add(64u64 as usize) as *const u8, t49, 80);
			let t51 = tst_r(t50, t50);
			let t52 = t32 & t51;
			let mut t53: R<2> = t51;
			if any(&t52) {
				let t54 = ia7d1c2351fb6f194(l, lid0, t52, x0, x11, x13);
				let t55 = ne64(t54, x2);
				t53 = bsl_r(t52, t55, t53);
			}
			let t56 = t32 & t53;
			if any(&t56) {
				t9 = t9 | t56;
			}
			let t57: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t9[r])));
			if any(&t57) {
				let t58 = i66fc32f778e3a2d8(l, lid0, t57, x0, x11, x2, x13);
				let t59 = t57 & t58;
				if any(&t59) {
					t9 = t9 | t59;
				}
				let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t9[r])));
				if any(&t60) {
					if ((x3) != (((0u64) as u64 as usize as *const u8))) {
						x14 = 0u32;
						let mut t61 = t60;
						loop {
							let t62 = ix_on(t61, x11);
							let t63 = ld_u32(x0.wrapping_add(56u64 as usize) as *const u8, t62, 80);
							let t64 = splat(x14);
							let t65 = clt_r(t64, t63);
							t61 = t61 & t65;
							if !any(&t61) { break; }
							let t66 = x4 + x8;
							let t67 = splat(x14);
							let t68 = i86d79f21cbc1c474(l, lid0, t61, x0, x11, x13, t67);
							let t69 = bits(&t61);
							if t69.count_ones() <= 2 {
								let t70 = words2(t66);
								let t71 = words4(t68);
								let mut t72 = t69;
								while t72 != 0 {
									let j = t72.trailing_zeros() as usize;
									t72 &= t72 - 1;
									ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x3, t70[j], x14, ((t71[8 + j] as u64) << 32 | t71[j] as u64) as i64);
								}
							} else {
								let t73 = splat64(x3 as usize as u64);
								let t74 = splat(x14);
								i82f47eb9807485e2(l, lid0, t61, t73, t66, t74, t68);
							}
							let t75 = t61 & live;
							let t76 = x14;
							x14 = x14.wrapping_add(1u32);
						}
						let t77 = x4 + x8;
						let t78 = splat64(x3 as usize as u64);
						let t79 = splat(x5 as u32);
						i348306eb0544d8ea(l, lid0, t60, t78, t77, t79);
					}
					let t80 = x8;
					x8 = x8 - t60;
				}
			}
		}
		let t81 = t7 & live;
		t7 = t7 & live;
	}
	res
}

/// `atom_is`.
pub(super) unsafe fn i4abd0f1cd393db9f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i34e4134dbb25b0cc(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = cne_r(t16, t0);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x8, t18);
		let t20 = t17 & t19;
		t15 = t15 & t20;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23 = clt_r(t22, x8);
			t21 = t21 & t23;
			if !any(&t21) { break; }
			let t24 = cge_r(x4, x5);
			let t25 = splat(x3);
			let t26 = t25 + x4;
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t24 | t32;
			let t34 = t21 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t21 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = x4 - t36;
			t21 = t21 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t39 = ceq_r(x8, t0);
		let t40 = ceq_r(x4, x5);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `own_live`.
pub(super) unsafe fn i4acdddce3db3d6e6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i57721dfc3661c2af(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i79c4d326e56a9027(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = if84c40cbc82f0e8e(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_reaches`.
pub(super) unsafe fn i4ad3bd43ee4dd093(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = ib26cc1947431fdf4(l, lid0, live, x0, x5);
		(x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i43c2095acf818910(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = ib26cc1947431fdf4(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = idf71b49ab0a8f5b6(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i43c2095acf818910(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = idf71b49ab0a8f5b6(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = ib26cc1947431fdf4(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15 = splat(if t11 { u32::MAX } else { 0 });
						if !(t11) {
							let t16 = i9673dfc59cbb0759(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						let t17 = t15 & live;
						if any(&t17) {
							break 't9;
						}
						let t18 = ib26cc1947431fdf4(l, lid0, live, x0, x7);
						(x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t18 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t19 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t20 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t21 = ib26cc1947431fdf4(l, lid0, live, x0, x11);
		let mut t22: bool = (t21 & 4u32) != 0u32;
		if t22 {
			let t23 = idf71b49ab0a8f5b6(l, lid0, live, x0, x2, x11);
			t22 = t23 == x4;
		}
		if t22 {
			x10 = 1i32 != 0;
		}
		let t24 = ib26cc1947431fdf4(l, lid0, live, x0, x11);
		(x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t24 & (!4u32));
		let t25 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `probe_none`.
pub(super) unsafe fn i4adc73ec7020fc0b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 208]; 8] {
	let mut x2 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 208));
	let t2 = words2(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(140u64 as usize) as *mut u8).add(t2[j] as usize * 208));
	let t3 = splat(4294967295u32);
	let t4 = words2(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(144u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = words2(t0);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(148u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = Z2;
	let t7 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	let t8 = splat(2u32);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(152u64 as usize) as *mut u8).add(t9[j] as usize * 208));
	let t10 = words2(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(156u64 as usize) as *mut u8).add(t10[j] as usize * 208));
	let t11 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(160u64 as usize) as *mut u8).add(t11[j] as usize * 208));
	let t12 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(164u64 as usize) as *mut u8).add(t12[j] as usize * 208));
	let t13 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(168u64 as usize) as *mut u8).add(t13[j] as usize * 208));
	let t14 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(172u64 as usize) as *mut u8).add(t14[j] as usize * 208));
	let t15 = splat64(0u64);
	let t16 = words2(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 208));
	let t17 = words2(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t17[j] as usize * 208));
	let t18 = splat64(0i64 as u64);
	let t19 = words2(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t19[j] as usize * 208));
	let t20 = words2(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(200u64 as usize) as *mut u8).add(t20[j] as usize * 208));
	let t21 = words2(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t21[j] as usize * 208));
	let t22 = words2(t0);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t22[j] as usize * 208));
	let t23 = words2(t0);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t23[j] as usize * 208));
	let t24 = words2(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t24[j] as usize * 208));
	let t25 = words2(t0);
	stj_u64(live, t18, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t25[j] as usize * 208));
	let t26 = words2(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t26[j] as usize * 208));
	let t27 = words2(t0);
	stj_u64(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t27[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4aeee474343c4bce(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: *const u8) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = id5f3bfe3600ac355(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = t0 & t1;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x6;
		let t6 = splat(x5);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x7, t9);
		let t11 = t2 & t10;
		{
			let t12 = splat(4294967295u32);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t2 & live;
		if any(&t13) {
			let t14: R<2>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = words2(x7);
				let t17 = words2(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib7152969f18dc84c(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = regs2(t18);
			} else {
				t14 = i3a66735e65fecdee(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21 = t13 & t14;
			{
				res = bsl_r(t21, x7, res);
				live = live & !t21;
			}
		}
		let t22 = t2 & live;
		let t23 = splat(1u32);
		let t24 = x6 + t23;
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = t24 & t25;
		t2 = t2 & live;
	}
	res
}

/// `kctx`.
pub(super) unsafe fn i4b04de308366e025(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i4b09f1674e15d1ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 2])))))));
	return res;
}

/// `by_pos`.
#[inline]
pub(super) unsafe fn i4b30c8fc9936e08b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = t0 + x1;
	let t2 = iota(x2.wrapping_add(a0));
	res = i4826cab66bce2f14(l, lid0, live, x0, t1, t2);
	return res;
}

/// `wv_find`.
pub(super) unsafe fn i4b3876089d034568(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = ic33ead23e7961d40(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = t0 & t1;
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x14;
		let t6 = Z2;
		let t7 = t5 + t6;
		let t8 = t4 * t7;
		let t9 = splat(384u32);
		let t10 = t9 + t8;
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12 = ceq_r(x16, t6);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x16 - t16;
			let t18 = i13cf9a548c5bae7a(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x14, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x14 + t16;
				let t22 = splat(x13);
				x14 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `wv_row_hash`.
pub(super) unsafe fn i4b40d37aee642f66(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x10 = t0 ^ x9;
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<2>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = words2(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = regs2(t5);
		} else {
			t2 = i6ef72e7722b16952(l, lid0, t1, x1, x8);
		}
		let t8 = splat(x11);
		let t9 = clt_r(t8, t2);
		t1 = t1 & t9;
		if !any(&t1) { break; }
		let t10 = splat(x11);
		x12 = i83f63a50e0510c0c(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t10);
		let t11: R<2> = lo(x12);
		let t12 = x10 ^ t11;
		let t13 = splat(2246822519u32);
		let t14 = t12 * t13;
		x10 = bsl_r(t1, t14, x10);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<2> = lo(t15);
		let t17 = x10 ^ t16;
		let t18 = splat(3266489917u32);
		let t19 = t17 * t18;
		x10 = bsl_r(t1, t19, x10);
		let t20 = t1 & live;
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x10 ^ t22;
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i4b62cc365a9eee01(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u64) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2.wrapping_shr(32u64 as u32) as u32;
	x8 = (x2 as u32) & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x9 = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u32).read_unaligned();
		if ((x9) == (0u32)) {
			let t3 = splat(4294967295u32);
			res = bsl_r(t1, t3, res);
			live = live & !t1;
		}
		let t4 = t1 & live;
		if any(&t4) {
			x10 = x9.wrapping_sub(1u32);
			let mut t5: bool = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x7;
			if t5 {
				t5 = x10 >= x3;
			}
			let mut t6: bool = t5;
			if t6 {
				t6 = x10 < x4;
			}
			let mut t7 = splat(if t6 { u32::MAX } else { 0 });
			if (t6) {
				let t8: R<2>;
				let t9 = bits(&t4);
				if t9.count_ones() <= 2 {
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, x10.wrapping_sub(x3), x1);
						t10[j] = vgetq_lane_u32::<0>(t12[0]);
					}
					t8 = regs2(t10);
				} else {
					t8 = i2bde88909a74ba64(l, lid0, t4, x0, x10.wrapping_sub(x3), x1);
				}
				t7 = t8;
			}
			let t13 = t4 & t7;
			{
				let t14 = splat(x10);
				res = bsl_r(t13, t14, res);
				live = live & !t13;
			}
		}
		let t15 = t1 & live;
		x8 = x8.wrapping_add(1u32) & x5;
		t1 = t1 & live;
	}
	res
}

/// `wv_present`.
pub(super) unsafe fn i4b9d51d18c0f8100(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) -> R<2> {
	let mut x11: [R<4>; 16] = [Z4; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iac98e9ce7091c25a(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = t0 - t1;
	x9 = i475c2383d8ba51d9(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = i8c247c23cc22bd14(l, lid0, live, x2b, x2i);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t4, 120);
	let t6: R<2> = lo(t5);
	let t7 = lt64s(cat_w(t6, Z2), x9);
	let t8 = t2 & t7;
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = regs2(t13);
		} else {
			t11 = i8c247c23cc22bd14(l, lid0, live, x2b, x2i);
		}
		let t16 = ix_on(live, t3);
		let t17 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t16, 120);
		let t18: R<2> = lo(t17);
		let t19 = eq64(x9, cat_w(t18, Z2));
		x10 = t11 & t19;
		x12 = 0u32;
		let mut t20 = live;
		loop {
			let t21 = splat(x12);
			let t22 = clt_r(t21, x8);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = splat(x12);
			let t24 = i475c2383d8ba51d9(l, lid0, t20, x0, x1, x3, x5, x6, t23);
			let t25 = (x12 as u64).wrapping_mul(8u64) as usize / 8;
			x11[t25] = bsl_w(t20, t24, x11[t25]);
			let t26 = t20 & live;
			let t27 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = i168e28a083ff6039(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t28 = Z2;
		let t29 = ceq_r(x13, t28);
		let t30 = live & t29;
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t30, t31, res);
			live = live & !t30;
		}
		if any(&live) {
			let t32 = splat(2147483648u32);
			let t33 = x13 & t32;
			let t34 = cne_r(t33, t28);
			let t35 = live & t34;
			{
				let t36 = !x10;
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			if any(&live) {
				let t37 = splat(268435455u32);
				let t38 = x13 & t37;
				x14 = t38 - t1;
				let t39 = live & x7;
				let mut t40: R<2> = x7;
				if any(&t39) {
					let t41: R<2>;
					let t42 = bits(&t39);
					if t42.count_ones() <= 2 {
						let t43 = words2(x4);
						let mut t44 = [0u32; 8];
						let mut t45 = t42;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t43[j]);
							t44[j] = t46;
						}
						t41 = regs2(t44);
					} else {
						t41 = ib02e2bdb232ec22f(l, lid0, t39, x2b, x2i, x4);
					}
					let t47 = cge_r(x14, t41);
					t40 = bsl_r(t39, t47, t40);
				}
				let t48 = live & t40;
				let mut t49: R<2> = t40;
				if any(&t48) {
					let t50: R<2>;
					let t51 = bits(&t48);
					if t51.count_ones() <= 2 {
						let t52 = words2(x4);
						let mut t53 = [0u32; 8];
						let mut t54 = t51;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55 = i88757a78aa575d89(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t52[j]);
							t53[j] = t55;
						}
						t50 = regs2(t53);
					} else {
						t50 = i1d90177fe1bf76b0(l, lid0, t48, x2b, x2i, x4);
					}
					let t56 = clt_r(x14, t50);
					t49 = bsl_r(t48, t56, t49);
				}
				let t57 = live & t49;
				let mut t58: R<2> = t49;
				if any(&t57) {
					let t59: R<2>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let mut t61 = [0u32; 8];
						let mut t62 = t60;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i7a0335b93e6afd38(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t61[j] = if t63 { u32::MAX } else { 0 };
						}
						t59 = regs2(t61);
					} else {
						t59 = idc387e634f61b641(l, lid0, t57, x2b, x2i);
					}
					let t64 = t57 & !t59;
					let mut t65: R<2> = t59;
					if any(&t64) {
						let t66: R<4>;
						let t67 = bits(&t64);
						if t67.count_ones() <= 2 {
							let t68 = words4(x0);
							let t69 = words2(x4);
							let mut t70 = [0u32; 16];
							let mut t71 = t67;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t69[j]);
								let t73: u64 = t72 as usize as u64;
								t70[j] = t73 as u32;
								t70[8 + j] = (t73 >> 32) as u32;
							}
							t66 = regs4(t70);
						} else {
							t66 = i267111b96051d50f(l, lid0, t64, x0, x2b, x2i, x4);
						}
						let t74: R<2>;
						let t75 = bits(&t64);
						if t75.count_ones() <= 2 {
							let t76 = words4(t66);
							let t77 = words2(x14);
							let mut t78 = [0u32; 8];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
								t78[j] = t80 as u32;
							}
							t74 = regs2(t78);
						} else {
							t74 = i3a9a1e2bf6fa96be(l, lid0, t64, t66, x14);
						}
						let t81 = splat(0i32 as u32);
						let t82: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t74[r]), vreinterpretq_s32_u32(t81[r]))));
						t65 = bsl_r(t64, t82, t65);
					}
					t58 = bsl_r(t57, t65, t58);
				}
				res = bsl_r(live, t58, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `enc_end_field`.
pub(super) unsafe fn i4bc1bbeb77100948(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x0[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x0[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64((63u64 as usize as *const u8) as usize as u64) + t2;
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t3[2]); vst1q_u32(t4yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t4xl.as_mut_ptr().add(4), t3[1]); vst1q_u32(t4xh.as_mut_ptr().add(4), t3[3]); vst1q_u32(t4yl.as_mut_ptr().add(4), x1[1]); vst1q_u32(t4yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<2> = R([vld1q_u32(t4xl.as_ptr().add(0)), vld1q_u32(t4xl.as_ptr().add(4))]);
	let t6: R<2> = R([vld1q_u32(t4xh.as_ptr().add(0)), vld1q_u32(t4xh.as_ptr().add(4))]);
	let t7 = cat_w(t5, t6);
	x3 = t7 + splat64(1u64);
	let t8: R<2> = lo(x2);
	let t9 = lt64(x3, cat_w(t8, Z2));
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13: R<2> = lo(x3);
		t10 = bsl_r(t11, t13, t10);
	}
	{
		t10 = bsl_r(t12, x2, t10);
	}
	res = t10;
	return res;
}

/// `wave_filter_scan_inner`.
pub(super) unsafe fn i4bc351da0563c0c1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
		x16 = 0u32;
		x17 = ic989400e34b835cf(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = i42df9b8a8d868343(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't12;
				}
				let t14 = id6832111927e4854(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = ib088d4c63183690b(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = ib088d4c63183690b(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i8e0c80718530827d(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d2aac030367f64f(l, lid0, live, x11, x12, t24, x13, x18, 5u32);
		x23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = id6832111927e4854(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 5u32 == 1u32;
		if !t32 {
			t32 = 5u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 5u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `po_price`.
pub(super) unsafe fn i4bc5964da5a5b8b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> [[u8; 48]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4 = [[0u8; 48]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x15, mut x16, mut x18, mut x21, mut x22] = [Z2; 14];
	let [mut x13, mut x17, mut x19, mut x20, mut x23, mut x24] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 48));
	let t3 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t3[j] as usize * 48));
	let t4 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t4[j] as usize * 48));
	let t5 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t5[j] as usize * 48));
	let t6 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t6[j] as usize * 48));
	let t7 = Z2;
	let t8 = words2(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t8[j] as usize * 48));
	let t9 = words2(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t9[j] as usize * 48));
	x5 = i56d35e1a02ec3337(l, lid0, live, x0, x1b, x1i, x2);
	x8 = i3ad5e87615cef571(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x6);
	let t10 = splat(4294967295u32);
	x9 = t10;
	x10 = i937b2c091149540e(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x9);
	let t11 = iota(x1i);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t12, 128);
	let t14 = ix_on(live, t11);
	let t15 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t14, 128);
	let t16 = splat(1448u32);
	let t17 = t15 + t16;
	let t18 = splat(4u32);
	let t19 = t18 * x2;
	let t20 = t17 + t19;
	let t21: R<2> = lo(t20);
	let t22 = t13 + cat_w(t21, Z2);
	let t23 = lda_u32(t22, live);
	x11 = ceq_r(t23, x8);
	let t24 = ix_on(live, t11);
	let t25 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t24, 128);
	let t26 = ix_on(live, t11);
	let t27 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t26, 128);
	let t28 = t27 + t16;
	let t29 = t18 * x2;
	let t30 = t28 + t29;
	let t31: R<2> = lo(t30);
	let t32 = t25 + cat_w(t31, Z2);
	let t33 = lda_u32(t32, live);
	let t34 = cne_r(x10, t10);
	let mut t35 = Z2;
	let t36 = live & t34;
	let t37 = live & !t34;
	{
		let t38 = splat(2147483648u32);
		t35 = bsl_r(t36, t38, t35);
	}
	{
		t35 = bsl_r(t37, t7, t35);
	}
	let t39 = x8 | t35;
	x12 = ceq_r(t33, t39);
	let t40 = ix_on(live, t11);
	let t41 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t40, 128);
	let t42 = ix_on(live, t11);
	let t43 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t42, 128);
	let t44 = splat(936u32);
	let t45 = t43 + t44;
	let t46 = splat(8u32);
	let t47 = t46 * x2;
	let t48 = t45 + t47;
	let t49: R<2> = lo(t48);
	let t50 = t41 + cat_w(t49, Z2);
	x13 = lda_u64(t50, live);
	let t51 = i60f1dc78cb417d69(l, lid0, live, x0, x1b, x1i, x2);
	let t52 = !t51;
	let t53 = live & t52;
	let mut t54: R<2> = t52;
	if any(&t53) {
		let t55 = ix_on(t53, t11);
		let t56 = ld_u64(x1b as *const u8, t55, 128);
		let t57 = id6083e0096e6dcb3(l, lid0, t53, x0, x1b, x1i, x2);
		let t58: R<2>;
		let t59 = bits(&t53);
		if t59.count_ones() <= 2 {
			let t60 = words4(t56);
			let t61 = words4(t57);
			let mut t62 = [0u32; 8];
			let mut t63 = t59;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = icbed154f2bface7a(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, ((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64);
				t62[j] = if t64 { u32::MAX } else { 0 };
			}
			t58 = regs2(t62);
		} else {
			t58 = i8b09ae887d7f6382(l, lid0, t53, t56, t57);
		}
		t54 = bsl_r(t53, t58, t54);
	}
	let t65 = live & t54;
	if any(&t65) {
		let t66 = splat(1u32);
		let t67 = words2(t1);
		stj_u32(t65, t66, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t67[j] as usize * 48));
		let mut t68 = Z4;
		let t69 = t65 & x11;
		let t70 = t65 & !x11;
		{
			let t71 = lt64(x13, splat64(65536u64));
			let mut t72 = Z4;
			let t73 = t69 & t71;
			let t74 = t69 & !t71;
			{
				t72 = bsl_w(t73, x13, t72);
			}
			{
				let t75 = splat64(65536u64);
				t72 = bsl_w(t74, t75, t72);
			}
			t68 = bsl_w(t69, t72, t68);
		}
		{
			let t76 = splat64(65536u64);
			t68 = bsl_w(t70, t76, t68);
		}
		let t77 = words2(t1);
		stj_u64(t65, t68, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t77[j] as usize * 48));
		let mut t78 = Z2;
		let t79 = t65 & x11;
		let t80 = t65 & !x11;
		{
			let t81 = splat(7u32);
			t78 = bsl_r(t79, t81, t78);
		}
		{
			let t82 = splat(5u32);
			t78 = bsl_r(t80, t82, t78);
		}
		let t83 = splat(128u32);
		let t84 = t78 | t83;
		let t85 = words2(t1);
		stj_u32(t65, t84, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 48));
		let t86 = ix_on(t65, t1);
		let t87 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t86, 48);
		let t88 = words2(t1);
		stj_u64(t65, t87, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t88[j] as usize * 48));
		let t89 = words2(t65);
		for j in 0..8 { if t89[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		live = live & !t65;
	}
	if any(&live) {
		let t90 = i4579016d8ac9ffbf(l, lid0, live, x0, x1b, x1i, x2, &mut x14, &mut x15);
		let t91 = ceq_r(t90, t10);
		let t92 = live & t91;
		let mut t93: R<2> = t91;
		if any(&t92) {
			let t94 = ix_on(t92, t11);
			let t95 = ld_u64(x1b as *const u8, t94, 128);
			let t96 = iecaf5ad5d1874416(l, lid0, t92, x0, x1b, x1i, x2);
			let t97 = i56d35e1a02ec3337(l, lid0, t92, x0, x1b, x1i, x2);
			let t98: R<2>;
			let t99 = bits(&t92);
			if t99.count_ones() <= 2 {
				let t100 = words4(t95);
				let t101 = words4(t96);
				let t102 = words2(t97);
				let mut t103 = [0u32; 8];
				let mut t104 = t99;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, ((t101[8 + j] as u64) << 32 | t101[j] as u64) as i64, t102[j]);
					t103[j] = t105;
				}
				t98 = regs2(t103);
			} else {
				t98 = iec951196566f6949(l, lid0, t92, t95, t96, t97);
			}
			let t106 = cne_r(t98, t10);
			t93 = bsl_r(t92, t106, t93);
		}
		let t107 = live & t93;
		{
			let t108 = words2(t107);
			for j in 0..8 { if t108[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = live & !t107;
		}
		if any(&live) {
			let t109 = cne_r(x15, t10);
			let mut t110 = Z2;
			let t111 = live & t109;
			let t112 = live & !t109;
			{
				t110 = bsl_r(t111, x15, t110);
			}
			{
				t110 = bsl_r(t112, x14, t110);
			}
			x16 = t110;
			x17 = ic6fe18415dee801c(l, lid0, live, x5, x8, &mut x7);
			let t113 = splat(1u32);
			let t114 = words2(t1);
			stj_u32(live, t113, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t114[j] as usize * 48));
			let t115: R<4>;
			let t116 = bits(&live);
			if t116.count_ones() <= 2 {
				let t117 = words2(x16);
				let mut t118 = [0u32; 16];
				let mut t119 = t116;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t117[j], 0u64, 0u32);
					t118[j] = vgetq_lane_u32::<0>(t120[0]);
					t118[8 + j] = vgetq_lane_u32::<0>(t120[2]);
				}
				t115 = regs4(t118);
			} else {
				t115 = i977548d325894b7d(l, lid0, live, a0, x16, t0, t7);
			}
			let t121 = words2(t1);
			stj_u64(live, t115, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t121[j] as usize * 48));
			let t122 = cne_r(x10, t10);
			let mut t123 = Z4;
			let t124 = live & t122;
			let t125 = live & !t122;
			if any(&t124) {
				let t126 = t18 * x7;
				let t127: R<2> = lo(x9);
				let t128: R<2> = lo(t126);
				let t129 = shlv64(cat_w(t127, Z2), t128);
				let t130 = x17 | t129;
				let t131 = x7 + t113;
				let t132: R<4>;
				let t133 = bits(&t124);
				if t133.count_ones() <= 2 {
					let t134 = words2(x16);
					let t135 = words4(t130);
					let t136 = words2(t131);
					let mut t137 = [0u32; 16];
					let mut t138 = t133;
					while t138 != 0 {
						let j = t138.trailing_zeros() as usize;
						t138 &= t138 - 1;
						let t139: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
						let t140 = ic77589f597a598e5(l, lid0, a0, t134[j], (t135[8 + j] as u64) << 32 | t135[j] as u64, t136[j], t139);
						t137[j] = vgetq_lane_u32::<0>(t140[0]);
						t137[8 + j] = vgetq_lane_u32::<0>(t140[2]);
					}
					t132 = regs4(t137);
				} else {
					t132 = if00dbc03412af296(l, lid0, t124, a0, x16, t130, t131, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
				}
				t123 = bsl_w(t124, t132, t123);
			}
			if any(&t125) {
				let t141: R<4>;
				let t142 = bits(&t125);
				if t142.count_ones() <= 2 {
					let t143 = words2(x16);
					let t144 = words4(x17);
					let t145 = words2(x7);
					let mut t146 = [0u32; 16];
					let mut t147 = t142;
					while t147 != 0 {
						let j = t147.trailing_zeros() as usize;
						t147 &= t147 - 1;
						let t148: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
						let t149 = ic77589f597a598e5(l, lid0, a0, t143[j], (t144[8 + j] as u64) << 32 | t144[j] as u64, t145[j], t148);
						t146[j] = vgetq_lane_u32::<0>(t149[0]);
						t146[8 + j] = vgetq_lane_u32::<0>(t149[2]);
					}
					t141 = regs4(t146);
				} else {
					t141 = if00dbc03412af296(l, lid0, t125, a0, x16, x17, x7, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
				}
				t123 = bsl_w(t125, t141, t123);
			}
			let t150 = words2(t1);
			stj_u64(live, t123, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t150[j] as usize * 48));
			let t151 = i60f1dc78cb417d69(l, lid0, live, x0, x1b, x1i, x2);
			let t152 = !t151;
			let t153 = live & t152;
			if any(&t153) {
				let t154 = splat64(65536u64);
				let t155 = words2(t1);
				stj_u64(t153, t154, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t155[j] as usize * 48));
				let t156 = splat(5u32);
				let t157 = words2(t1);
				stj_u32(t153, t156, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t157[j] as usize * 48));
				let t158 = t153 & x11;
				{
					let t159 = lt64(x13, splat64(65536u64));
					let mut t160 = Z4;
					let t161 = t158 & t159;
					let t162 = t158 & !t159;
					{
						t160 = bsl_w(t161, x13, t160);
					}
					{
						t160 = bsl_w(t162, t154, t160);
					}
					let t163 = words2(t1);
					stj_u64(t158, t160, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t163[j] as usize * 48));
					let t164 = splat(7u32);
					let t165 = words2(t1);
					stj_u32(t158, t164, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t165[j] as usize * 48));
				}
				let t166 = ix_on(t153, t1);
				let t167 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t166, 48);
				let t168 = splat(128u32);
				let t169 = t167 | t168;
				let t170 = words2(t1);
				stj_u32(t153, t169, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t170[j] as usize * 48));
				let t171 = ix_on(t153, t1);
				let t172 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t171, 48);
				let t173 = words2(t1);
				stj_u64(t153, t172, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t173[j] as usize * 48));
				let t174 = words2(t153);
				for j in 0..8 { if t174[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = live & !t153;
			}
			if any(&live) {
				let t175 = ix_on(live, t1);
				let t176 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t175, 48);
				x19 = i97888d01343faabd(l, lid0, live, x0, x1b, x1i, x2, x16, x8, t176, &mut x18);
				let mut t177 = Z4;
				let t178 = live & x12;
				let t179 = live & !x12;
				{
					t177 = bsl_w(t178, x13, t177);
				}
				{
					t177 = bsl_w(t179, x19, t177);
				}
				let t180 = words2(t1);
				stj_u64(live, t177, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t180[j] as usize * 48));
				let mut t181 = Z2;
				let t182 = live & x12;
				let t183 = live & !x12;
				{
					let t184 = splat(7u32);
					t181 = bsl_r(t182, t184, t181);
				}
				{
					t181 = bsl_r(t183, x18, t181);
				}
				let t185 = words2(t1);
				stj_u32(live, t181, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t185[j] as usize * 48));
				let t186 = cne_r(x6, t7);
				let t187 = live & t186;
				if any(&t187) {
					let t188 = ix_on(t187, t1);
					let t189 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t188, 48);
					let t190 = lt64(splat64(65536u64), t189);
					let t191 = t187 & t190;
					{
						let t192 = splat64(65536u64);
						let t193 = words2(t1);
						stj_u64(t191, t192, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t193[j] as usize * 48));
					}
					let t194 = ix_on(t187, t1);
					let t195 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t194, 48);
					let t196 = splat(128u32);
					let t197 = t195 | t196;
					let t198 = words2(t1);
					stj_u32(t187, t197, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t198[j] as usize * 48));
				}
				let t199 = splat64(65536u64);
				x20 = t199;
				let t200 = cne_r(x10, t10);
				let t201 = live & t200;
				if any(&t201) {
					let t202: R<2> = lo(x2);
					let t203 = shlv64(splat64(1u64), t202);
					let t204 = x3 | t203;
					x22 = i3ad5e87615cef571(l, lid0, t201, x0, x1b, x1i, x10, t204, &mut x21);
					let t205 = ix_on(t201, t11);
					let t206 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t205, 128);
					let t207 = ix_on(t201, t11);
					let t208 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t207, 128);
					let t209 = t208 + t16;
					let t210 = t18 * x10;
					let t211 = t209 + t210;
					let t212: R<2> = lo(t211);
					let t213 = t206 + cat_w(t212, Z2);
					let t214 = lda_u32(t213, t201);
					let t215 = ceq_r(t214, x22);
					let t216 = t201 & t215;
					if any(&t216) {
						let t217 = ix_on(t216, t11);
						let t218 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t217, 128);
						let t219 = ix_on(t216, t11);
						let t220 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t219, 128);
						let t221 = t220 + t44;
						let t222 = t46 * x10;
						let t223 = t221 + t222;
						let t224: R<2> = lo(t223);
						let t225 = t218 + cat_w(t224, Z2);
						x23 = lda_u64(t225, t216);
						let t226 = lt64(x23, splat64(65536u64));
						let mut t227 = Z4;
						let t228 = t216 & t226;
						let t229 = t216 & !t226;
						{
							t227 = bsl_w(t228, x23, t227);
						}
						{
							t227 = bsl_w(t229, t199, t227);
						}
						x20 = bsl_w(t216, t227, x20);
					}
				}
				let t230 = ix_on(live, t1);
				let t231 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t230, 48);
				let t232: R<4>;
				let t233 = bits(&live);
				if t233.count_ones() <= 2 {
					let t234 = words4(t231);
					let t235 = words4(x20);
					let mut t236 = [0u32; 16];
					let mut t237 = t233;
					while t237 != 0 {
						let j = t237.trailing_zeros() as usize;
						t237 &= t237 - 1;
						let t238 = ie070f1a2064cd147(l, lid0, splat(u32::MAX), (t234[8 + j] as u64) << 32 | t234[j] as u64, (t235[8 + j] as u64) << 32 | t235[j] as u64);
						let t239: u64 = t238;
						t236[j] = t239 as u32;
						t236[8 + j] = (t239 >> 32) as u32;
					}
					t232 = regs4(t236);
				} else {
					t232 = i6ed99ee7df14066b(l, lid0, live, t231, x20);
				}
				let t240 = words2(t1);
				stj_u64(live, t232, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t240[j] as usize * 48));
				let t241 = cne_r(x6, t7);
				let mut t242 = Z4;
				let t243 = live & t241;
				let t244 = live & !t241;
				{
					let t245 = splat64(18446744073709551615u64);
					t242 = bsl_w(t243, t245, t242);
				}
				if any(&t244) {
					let t246 = i61895c1fc59b20cf(l, lid0, t244, x0, x1b, x1i, x2, x3, x19);
					t242 = bsl_w(t244, t246, t242);
				}
				x24 = t242;
				let t247 = ne64(x24, splat64(18446744073709551615u64));
				let t248 = live & t247;
				{
					let t249 = words2(t1);
					stj_u64(t248, x24, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t249[j] as usize * 48));
				}
				let t250 = words2(live);
				for j in 0..8 { if t250[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = live & !live;
			}
		}
	}
	res
}

/// `rec_a`.
pub(super) unsafe fn i4bda9d76e9432d3a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t3, 192);
	let t5 = x1 * t4;
	let t6 = t5 + x2;
	let t7 = splat(6u32);
	let t8 = t6 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `ch_fn_f`.
#[inline]
pub(super) unsafe fn i4c1cc5e47916e4ac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = i964e6830cbee7fa4(l, lid0, live, t0, x1, t1);
	let t3 = splat(255u32);
	res = t2 & t3;
	return res;
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i4c4ae921d2e5a9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_seal_inner`.
pub(super) unsafe fn i4c569f0060cac15a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x11_116: u32 = 0;
	let mut x11_128: u32 = 0;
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
		let t11 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		x11_116 = (t11.as_ptr().wrapping_add(116) as *const u32).read_unaligned();
		x11_128 = (t11.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x12.wrapping_add(352usize) as *mut u64).write_unaligned(x11_128.wrapping_sub(384u32) as u64);
		ie883873d3317f3e4(l, lid0, live, x12, x11_116);
	}
}

/// `wv_proposer`.
pub(super) unsafe fn i4c77a01dfc5ebdf9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x9] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i6e2c083dc4d1a87d(l, lid0, live, x0b, x0i, x1);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	let t1 = Z2;
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = splat(12u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo(t6);
	let t8 = t4 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = splat(33423360u32);
	let t11 = t9 & t10;
	x4 = R(core::array::from_fn(|r| vshlq_u32(t11[r], vnegq_s32(vdupq_n_s32((17u32 & 31) as i32)))));
	let t12 = splat(4294967295u32);
	x5 = t12;
	x6 = x1;
	let t13 = ix_on(live, t2);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
	let t15 = i57573a10148c7564(l, lid0, live, t14, x1);
	let t16 = splat(2u32);
	let t17 = cne_r(t15, t16);
	let t18 = ceq_r(x4, t1);
	let t19 = t17 | t18;
	let t20 = live & !t19;
	let mut t21: R<2> = t19;
	if any(&t20) {
		let t22: R<2>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = words2(x1);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i4dc901fefce0031e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t22 = regs2(t25);
		} else {
			t22 = if5f5f60914b9f7e2(l, lid0, t20, x0b, x0i, x1);
		}
		t21 = bsl_r(t20, t22, t21);
	}
	let t28 = live & t21;
	{
		res = bsl_r(t28, t12, res);
		live = live & !t28;
	}
	if any(&live) {
		let t29 = ix_on(live, t2);
		let t30 = ld_u64(x0b as *const u8, t29, 120);
		let t31 = ix_on(live, t2);
		let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 120);
		let t33 = ix_on(live, t2);
		let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
		let t35 = ix_on(live, t2);
		let t36 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t35, 120);
		let t37 = ix_on(live, t2);
		let t38 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t37, 120);
		let t39 = ix_on(live, t2);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(t40);
			let t44 = words2(x1);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
				t45[j] = t47;
			}
			t41 = regs2(t45);
		} else {
			t41 = ic0feac778f5355a9(l, lid0, live, t40, x1);
		}
		let t48 = i926b6ac31b2c1475(l, lid0, live, t30, t32, t34, t36, t38, x0b.wrapping_add(40u64 as usize), x0i, t41, t12, t1, t1, t1, t12);
		x8 = 0u32;
		let mut t49 = live;
		loop {
			let t50: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))));
			let t51 = cne_r(t50, t1);
			let t52: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x8 < 8u32 { u32::MAX } else { 0 }), t51[r])));
			t49 = t49 & t52;
			if !any(&t49) { break; }
			let mut t53 = Z2;
			let t54 = ix_on(t49, t2);
			let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 120);
			let t56: R<2>;
			let t57 = bits(&t49);
			if t57.count_ones() <= 2 {
				let t58 = words4(t55);
				let t59 = words2(x6);
				let mut t60 = [0u32; 8];
				let mut t61 = t57;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
					t60[j] = t62;
				}
				t56 = regs2(t60);
			} else {
				t56 = icbe997ebadc373c4(l, lid0, t49, t55, x6);
			}
			let t63 = splat(4u32);
			let t64 = t63 * t56;
			let t65 = splat(8u32);
			let t66 = t65 + t64;
			let t67 = t63 * t66;
			let t68 = x6 + t67;
			x6 = bsl_r(t49, t68, x6);
			let t69: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))));
			let t70 = splat(1u32);
			let t71 = t69 & t70;
			let t72 = ceq_r(t71, t1);
			let t73 = t49 & !t72;
			let mut t74: R<2> = t72;
			if any(&t73) {
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words2(x6);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i4dc901fefce0031e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t77[j]);
						t78[j] = vgetq_lane_u32::<0>(t80[0]);
					}
					t75 = regs2(t78);
				} else {
					t75 = if5f5f60914b9f7e2(l, lid0, t73, x0b, x0i, x6);
				}
				t74 = bsl_r(t73, t75, t74);
			}
			let t81 = t49 & t74;
			if any(&t81) {
				t53 = t53 | t81;
			}
			let t82: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t49[r], live[r]), t53[r])));
			if any(&t82) {
				let t83 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] + t70;
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t82, t83, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				x9 = i6e2c083dc4d1a87d(l, lid0, t82, t48.as_ptr() as *const u8, 0u32, x6);
				let t84 = clt_r(x9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t85 = t82 & t84;
				{
					(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t85, x9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
					x5 = bsl_r(t85, x6, x5);
				}
			}
			let t86 = t49 & live;
			let t87 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		res = bsl_r(live, x5, res);
		live = live & !live;
	}
	res
}

/// `sk_end_few`.
pub(super) unsafe fn i4cae126d0d30f3f4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ica40f2af5d38ade3(l, lid0, live, x1);
	x6 = ica40f2af5d38ade3(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1 = x5 & t0;
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = t1 & t3;
		let t4 = live & x6;
		let mut t5: R<2> = x6;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i19fcaa672e9c3893(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15 = live & x5;
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = words4(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<2> = lo(t20);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words2(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<2>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = words4(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ib6c1b771b1ad202b(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = regs2(t28);
		} else {
			t25 = i2aa2da3c20e2ba1b(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31 = live & !x5;
	if any(&t31) {
		let t32 = t31 & x6;
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id84be3b65dfadb76(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i86f4914f715e4109(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<2>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = words4(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ifa49ba47416eaa35(l, lid0, splat(u32::MAX), x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = regs2(t45);
			} else {
				t42 = i7d46a77c76a00f34(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48 = t31 & !x6;
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i7d8b1704d682291d(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					ibbc77d3b7a0c1334(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = words4(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				ia05117e733b86a7c(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i994006b7f41d1245(l, lid0, t48, x0);
			}
		}
	}
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i4cc41b728f0ef811(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ib71c8d8ca96837e1(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `rr_sym_value`.
#[inline]
pub(super) unsafe fn i4cc6d9b977b01ede(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `col_val`.
pub(super) unsafe fn i4cd05dd80ba711de(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = shl64(cat_w(t10, Z2), 32u64 as u32);
	let t12: R<2> = lo(t4);
	res = cat_w(t12, Z2) | t11;
	return res;
}

