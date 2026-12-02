//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_stats`.
pub(super) unsafe fn ie2b33aa4bdde4ed5(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z4; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		if !(x8 >= (x2.wrapping_add(12usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) { break; }
		x8 = x8.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x9 = x8.checked_div((x2.wrapping_add(24usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).unwrap_or(0);
	x10 = x8.checked_rem((x2.wrapping_add(24usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).unwrap_or(0);
	x11 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x0, (x2.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if ((((x10).wrapping_add(1u32)).wrapping_mul(1024u32)) < (x11)) {
		t1 = x10.wrapping_add(1u32).wrapping_mul(1024u32);
	} else {
		t1 = x11;
	}
	x12 = t1;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x15 = x4.wrapping_add(x10.wrapping_mul(1024u32));
	loop {
		let t2 = iota(x15);
		let t3 = splat(x12);
		let t4 = clt_r(t2, t3);
		if !all(&t4) { break; }
		let t5 = splat64(x0 as usize as u64);
		let t6 = splat((x2.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t7 = splat(x9);
		x16 = i947fcedc5fa78b41(l, lid0, splat(u32::MAX), t5, t6, t2, t7);
		let t8 = lt64s(x16, x13);
		let mut t9 = Z4;
		let t10 = !t8;
		{
			t9 = bsl_w(t8, x16, t9);
		}
		{
			t9 = bsl_w(t10, x13, t9);
		}
		x13 = t9;
		let t11 = lt64s(x14, x16);
		let mut t12 = Z4;
		let t13 = !t11;
		{
			t12 = bsl_w(t11, x16, t12);
		}
		{
			t12 = bsl_w(t13, x14, t12);
		}
		x14 = t12;
		x15 = x15.wrapping_add(x5);
	}
	let mut t14 = live;
	loop {
		let t15 = iota(x15);
		let t16 = splat(x12);
		let t17 = clt_r(t15, t16);
		t14 = t14 & t17;
		if !any(&t14) { break; }
		let t18: R<4>;
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, (x2.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned(), x15.wrapping_add(j as u32), x9);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t22[2]);
			}
			t18 = regs4(t20);
		} else {
			let t23 = splat64(x0 as usize as u64);
			let t24 = splat((x2.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t25 = splat(x9);
			t18 = i947fcedc5fa78b41(l, lid0, t14, t23, t24, t15, t25);
		}
		x16 = t18;
		let t26 = lt64s(x16, x13);
		let mut t27 = Z4;
		let t28 = t14 & t26;
		let t29 = t14 & !t26;
		{
			t27 = bsl_w(t28, x16, t27);
		}
		{
			t27 = bsl_w(t29, x13, t27);
		}
		x13 = bsl_w(t14, t27, x13);
		let t30 = lt64s(x14, x16);
		let mut t31 = Z4;
		let t32 = t14 & t30;
		let t33 = t14 & !t30;
		{
			t31 = bsl_w(t32, x16, t31);
		}
		{
			t31 = bsl_w(t33, x14, t31);
		}
		x14 = bsl_w(t14, t31, x14);
		let t34 = t14 & live;
		x15 = x15.wrapping_add(x5);
	}
	x13 = i24871e9c6b1eb006(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i24871e9c6b1eb006(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
		return;
	} else {
		let t35 = iota(x4);
		let t36 = Z2;
		let t37 = cne_r(t35, t36);
		let t38 = live & t37;
		{
			live = live & !t38;
		}
		if any(&live) {
			let t39 = words4(x13);
			let t40 = bits(&live);
			if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(16usize) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *mut i64).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as i64); }
			let t41 = words4(x14);
			let t42 = bits(&live);
			if t42 != 0 { let j = 31 - t42.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(16usize) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x3)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((t41[8 + j] as u64) << 32 | t41[j] as u64) as i64); }
		}
	}
}

/// `cache_index_room`.
pub(super) unsafe fn ie2d6c786589e560b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i27e58c64bb71e7c3(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `sk_decode_cleared`.
#[inline]
pub(super) unsafe fn ie2e650408f56415c(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x4 = i544b2f19d30962d2(l, lid0, x0, x1, x2, x3, 1i32 != 0);
	if !(x4) {
		iea1a89895a6ffe6b(l, lid0, x0);
	}
	res = x4;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ie34c4b48ba7d2636(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i38c0e33d6ec6cb7e(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(x2.wrapping_add(1u32));
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `refs_header_items_inner`.
pub(super) unsafe fn ie3a2d20b8373367f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = i17c745d6183412e9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i17c745d6183412e9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_passes_items_n`.
pub(super) unsafe fn ie3a42947ca1a5272(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = i87c56e5e4d20cdae(l, lid0, live, x7, x6_128, x6_108);
	}
	res = t1;
	return res;
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn ie3d5e0ed72f41867(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15: u32 = 0;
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
		let t11 = i967e50dd4d3dab34(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i9aad7ab56b3e501b(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7175223e6453d0d0(l, lid0, live, t11.as_ptr());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t17 = i53667d1c4fe1f209(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		x15 = i87c56e5e4d20cdae(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, t18);
		let t19 = splat(x15);
		let t20 = clt_r(t0, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = id589ca3b593926d4(l, lid0, t21, t13.as_ptr());
			let t23: R<2>;
			let t24 = bits(&t21);
			if t24.count_ones() <= 2 {
				let mut t25 = [0u32; 8];
				let mut t26 = t24;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i09079509f58307b1(l, lid0, splat(u32::MAX), t13.as_ptr());
					t25[j] = t27;
				}
				t23 = regs2(t25);
			} else {
				let t28 = i09079509f58307b1(l, lid0, t21, t13.as_ptr());
				t23 = splat(t28);
			}
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let t30 = words2(t23);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i61293251d7a0c423(l, lid0, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t30[j], x10.wrapping_add(j as u32));
				}
			} else {
				i147b1cfd5e92e517(l, lid0, t21, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t23, x10);
			}
		}
		let t32 = live & !t20;
		if any(&t32) {
			let t33 = i3acdd0c90f19215f(l, lid0, t32, t11.as_ptr(), x13);
			let t34 = ie0c31fd47f4ae77a(l, lid0, t32, t17.as_ptr(), t33.as_ptr(), x13);
			let t35 = i7175223e6453d0d0(l, lid0, t32, t11.as_ptr());
			let t36: R<2>;
			let t37 = bits(&t32);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t13.as_ptr());
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = i5530df9743aa1ba0(l, lid0, t32, t13.as_ptr());
				t36 = splat(t41);
			}
			let t42 = splat((t35.as_ptr() as *const u32).read_unaligned());
			let t43 = t42 * t36;
			let t44 = bits(&t32);
			if t44.count_ones() <= 2 {
				let t45 = words2(t43);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					i356329dce1f7b20d(l, lid0, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t45[j], x10.wrapping_sub(x15).wrapping_add(j as u32));
				}
			} else {
				i60202f55ef180494(l, lid0, t32, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t43, x10.wrapping_sub(x15));
			}
		}
	}
}

/// `runs_nets`.
#[inline]
pub(super) unsafe fn ie4787f40faf932a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(624usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `ukl_atomic_exchange`.
pub(super) unsafe fn ie4fc8ca953bb18c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).swap(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4))]);
	return res;
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn ie527b10443531526(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(328u32);
	let t3 = t2 + t1;
	res = cat_w(lo(t3), Z2);
	return res;
}

/// `killed_above`.
pub(super) unsafe fn ie5804a1bafd26f62(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = idc347772174dacfc(l, lid0, live, x0, x1, x3);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(x4);
			let t6 = clt_r(t5, x1);
			t4 = t4 & t6;
			if !any(&t4) { break; }
			let t7 = i80d66dbc905c3485(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			let t11 = x4;
			x4 = x4.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t12, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_tg_agree`.
pub(super) unsafe fn ie582e0d07ffefe09(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, arg8: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x0)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	x3 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i07563fa947a53de0(l, lid0, live);
	res = x3;
	return res;
}

/// `consolidate_count_items_inner`.
pub(super) unsafe fn ie5fd30e071fe1e0e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = ia7ef0c64f97176b2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia7ef0c64f97176b2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_kills`.
pub(super) unsafe fn ie6024811b42918d3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t10 = regs4(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = iafb2cfadabd7f763(l, lid0, live, t16, x3, t17);
		}
		let t18: R<2> = lo(t10);
		x4 = t4 + t18;
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t19 = regs4(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t26);
		}
		x5 = lo(t19);
		x6 = x4;
		x7 = x4 + x5;
		let mut t27 = live;
		loop {
			let t28 = clt_r(x6, x7);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			ied0335fec0661bcb(l, lid0, t27, a2, 1u32);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
				}
				t30 = regs4(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = iafb2cfadabd7f763(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<2> = lo(t30);
			let t39 = clt_r(t38, x2);
			let t40 = t27 & t39;
			{
				let t41 = splat(1u32);
				let t42 = x8 + t41;
				x6 = bsl_r(t40, t42, x6);
			}
			let t43 = t27 & !t39;
			{
				x7 = bsl_r(t43, x8, x7);
			}
		}
		let t44 = x4 + x5;
		let t45 = clt_r(x6, t44);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words2(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = iafb2cfadabd7f763(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<2> = lo(t48);
			let t57 = ceq_r(t56, x2);
			t47 = bsl_r(t46, t57, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `order_rank_items_inner`.
pub(super) unsafe fn ie6a05c0d6799f5ae(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = ib15f82c0e62f7ec6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib15f82c0e62f7ec6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_entry`.
pub(super) unsafe fn ie6b064f2456bffec(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i84342b91e35797ad(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(336u32);
	let t5 = t4 + t3;
	let t6: R<2> = lo(t5);
	let t7 = (*x0)[3] + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `phase_dscan`.
pub(super) unsafe fn ie6dc338a1aad12d7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	x5 = t0.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4 = clt_r(t2, t3);
		let mut t5 = Z4;
		let t6 = !t4;
		if any(&t4) {
			let t7: R<4>;
			if (8u32) == 8u32 && ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
				let t8 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
				let t9 = vld2q_u32((t8 as *const u32).add(0));
				let t10 = vld2q_u32((t8 as *const u32).add(8));
				t7 = R([t9.0, t10.0, t9.1, t10.1]);
			} else {
				let mut t11 = Z4;
				if ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
					let t12 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
					let t13 = (8u32 as usize) * 1;
					t11 = ldj_u64(|j| t12.add(j * t13) as *const u8);
				} else {
					let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t15 = ix_on(t4, t14);
					t11 = ld_u64((x1 as *const *const u8).read_unaligned() as *const u8, t15, 1);
				}
				t7 = t11;
			}
			t5 = bsl_w(t4, t7, t5);
		}
		{
			t5 = bsl_w(t6, t1, t5);
		}
		x9 = t5;
		let t16 = i24f7515e5b43807d(l, lid0, x9, x2, x3, arg8_x4);
		let t17 = iota(0u32);
		x10_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 16);
		x10_8 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t17, 16);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 7) < ((x5) as u64) {
			let t18 = x6 + x10_0;
			let t19: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t20 = words2(t19);
			stjf_u64(t18, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t20[j] as usize * 1));
		} else {
			let t21 = splat(x5);
			let t22 = clt_r(t2, t21);
			let t23 = live & t22;
			{
				let t24 = x6 + x10_0;
				let t25: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t26 = words2(t25);
				stj_u64(t23, t24, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t26[j] as usize * 1));
			}
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t27 = iota(x2);
		let t28 = Z2;
		let t29 = cne_r(t27, t28);
		let t30 = live & t29;
		{
			live = live & !t30;
		}
		if any(&live) {
			let t31 = words4(x6);
			let t32 = bits(&live);
			if t32 != 0 { let j = 31 - t32.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned((t31[8 + j] as u64) << 32 | t31[j] as u64); }
			let t33 = words4(x6);
			let t34 = bits(&live);
			if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40usize) as *mut u64).write_unaligned((t33[8 + j] as u64) << 32 | t33[j] as u64); }
		}
	}
}

/// `kept_of`.
pub(super) unsafe fn ie74ec9c289fdf4d4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: *const u8, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ic5b65a76b9557705(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z2;
	x13 = i6f330c2111b60337(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x13, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let mut t4 = Z2;
		let t5 = if62ccfa0f82a1cde(l, lid0, t1, arg0, x1, x13);
		let t6 = !t5;
		let t7 = t1 & t6;
		if any(&t7) {
			t4 = t4 | t7;
		}
		let t8: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t4[r])));
		if any(&t8) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t9 = x7 + x12;
					let t10 = splat64(arg0 as usize as u64);
					let t11 = splat(a0);
					let t12 = splat(x14);
					let t13 = ic31f41345bca9bca(l, lid0, t8, t10, t11, x13, t12);
					let t14 = bits(&t8);
					if t14.count_ones() <= 2 {
						let t15 = words2(t9);
						let t16 = words4(t13);
						let mut t17 = t14;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t15[j], x14, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64);
						}
					} else {
						let t18 = splat64(x6 as usize as u64);
						i38db9bbbc7b2a317(l, lid0, t8, t18, t9, x14, t13);
					}
					let t19 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t20 = x7 + x12;
				let t21 = splat64(x6 as usize as u64);
				ic32ca02fe5bc3792(l, lid0, t8, t21, t20, x5);
			}
			let t22 = splat(x10);
			let t23 = ceq_r(x5, t22);
			let t24: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t23[r])));
			let t25 = t24 & t8;
			if any(&t25) {
				let t26 = x9 + x12;
				let t27 = bits(&t8);
				if t27.count_ones() <= 2 {
					let t28 = words2(t26);
					let t29 = words4(x4);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i48e67b186993ebd1(l, lid0, splat(u32::MAX), x8, t28[j], ((t29[8 + j] as u64) << 32 | t29[j] as u64) as i64);
					}
				} else {
					i4ffaa5eee5fc2c74(l, lid0, t8, x8, t26, x4);
				}
			}
			let t31 = x12;
			x12 = x12 - t8;
		}
		let t32 = t1 & live;
		let t33 = i6f330c2111b60337(l, lid0, t32, t0.as_ptr() as *const u8, 0u32);
		x13 = bsl_r(t32, t33, x13);
	}
	res = x12;
	return res;
}

/// `entry_col`.
#[inline]
pub(super) unsafe fn ie75e9e4cef5c6720(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = t0 + splat64(2u32.wrapping_mul(x1) as u64);
	res = lda_u16(t1, live);
	return res;
}

/// `clif_t_ld`.
pub(super) unsafe fn ie75edc22f2c4ec81(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = i40f0a2e2ea178c11(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = i344bf3fe82f86c8c(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn ie83aca704b3666ee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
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
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i65d3f2a85b7d1d24(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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

/// `delta_key_next_at`.
#[inline]
pub(super) unsafe fn ie86df168e04c778f(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i0139c86ddb239e64(l, lid0, live, x0.wrapping_add(4u64.wrapping_mul((x1 as u64).wrapping_add(1u64))));
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn ie883873d3317f3e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	loop {
		let t7 = splat(4u32);
		let t8 = t7 * x7;
		let t9 = splat(x3);
		let t10 = t9 + t8;
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z2;
		let t14 = cne_r(t12, t13);
		let t15 = t14 & live;
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17 = x7 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = t17 & t18;
	}
	let t19 = splat(4u32);
	let t20 = t19 * x7;
	let t21 = splat(x3);
	let t22 = t21 + t20;
	let t23 = splat(x1);
	let t24 = words2(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `blooms_n`.
pub(super) unsafe fn ie887d30dd9d84611(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `k0_index_for`.
pub(super) unsafe fn ie8c4148a3aa998d1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `sk_page_add`.
pub(super) unsafe fn ie951e060103e5fb2(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = i5bb967b4933df6de(l, lid0, splat(u32::MAX), x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ie952ef4b7529861b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `blooms_n`.
pub(super) unsafe fn ie97465fd132fcc5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = x0 + splat64(24u64);
		let t3 = lda_u32(t2, t1);
		let t4 = splat(x2);
		let t5 = clt_r(t4, t3);
		t1 = t1 & t5;
		if !any(&t1) { break; }
		let t6: R<2>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = words4(x0);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, x2);
				t9[j] = t11;
			}
			t6 = regs2(t9);
		} else {
			t6 = ie9863a6d6cb49d5e(l, lid0, t1, x0, x2);
		}
		let t12 = splat(16u32);
		let t13 = ceq_r(t6, t12);
		let mut t14 = Z2;
		let t15 = t1 & t13;
		let t16 = t1 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			t14 = bsl_r(t16, t0, t14);
		}
		let t18 = x1 + t14;
		x1 = bsl_r(t1, t18, x1);
		let t19 = t1 & live;
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ie9863a6d6cb49d5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn ie9a2f4f934f4178a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 5200];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z2; 5];
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i442181224e1dc581(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z2;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i88e56abce5b03c59(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = x21 + t20;
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24 = clt_r(t22, t23);
		t21 = t21 & t24;
		if !any(&t21) { break; }
		let t25: R<4>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = regs4(t27);
		} else {
			t25 = i5b44927bd5e820af(l, lid0, t21, x16, x22);
		}
		let t31 = i88e56abce5b03c59(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32 = x21 + t31;
		x21 = bsl_r(t21, t32, x21);
		let t33 = t21 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36 = ceq_r(t35, t15);
		let t37 = live & t36;
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = ifdd8b38b53c3bef1(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t39)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43 = clt_r(t41, t42);
		let mut t44 = Z2;
		let t45 = !t43;
		if any(&t43) {
			let t46: R<4>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = regs4(t48);
			} else {
				t46 = i5b44927bd5e820af(l, lid0, t43, x16, x26);
			}
			let t52 = i88e56abce5b03c59(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = bsl_r(t43, t52, t44);
		}
		{
			t44 = bsl_r(t45, t15, t44);
		}
		x27 = t44;
		let t53 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55 = cne_r(x27, t15);
		if any(&t55) {
			let t56: R<4>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = regs4(t58);
			} else {
				t56 = i5b44927bd5e820af(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63 = t62 + x24;
			let t64 = t63 + x28_0;
			let t65 = i88e56abce5b03c59(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `span_len`.
pub(super) unsafe fn ie9d32d32f2cbad6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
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

/// `sk_clear`.
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `text_utf8`.
pub(super) unsafe fn iea4ea46c36fcc1b9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		(x1 as *mut u32).write_unaligned((192u32 | x0.wrapping_shr(6u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(8u32 as u32));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		(x1 as *mut u32).write_unaligned(((224u32 | x0.wrapping_shr(12u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(16u32 as u32));
		res = 3u32;
		return res;
	}
	(x1 as *mut u32).write_unaligned((((240u32 | x0.wrapping_shr(18u32 as u32)) | (128u32 | (x0.wrapping_shr(12u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(16u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(24u32 as u32));
	res = 4u32;
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
pub(super) unsafe fn iea504be7be73463c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn iea78971b3326b1b8(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat(1u32);
	let t2 = t0 + t1;
	let t3 = splat(24u32);
	res = t3 * t2;
	return res;
}

/// `sk_group_remove`.
pub(super) unsafe fn iea7cb5f1aa6c0ca8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let mut x13 = Z4;
	let mut live = splat(u32::MAX);
	x9 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x3, x4);
	if ((x9) == (0u32)) {
		return;
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) != (3u64)) {
		if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
		} else {
			let t0 = iota(x6);
			let t1 = Z2;
			let t2 = ceq_r(t0, t1);
			let t3 = live & t2;
			if any(&t3) {
				ia808dcde789ad78f(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		return;
	}
	x10 = (x0 as *const u64).read_unaligned();
	let t4: u32;
	if ((x10) < (((x9) as u64))) {
		t4 = x10 as u32;
	} else {
		t4 = x9;
	}
	x11 = t4;
	x12 = x6;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7 = clt_r(t5, t6);
		if !all(&t7) { break; }
		let t8 = splat64(x3 as usize as u64);
		let t9 = splat(x4);
		let t10 = splat(1u32);
		let t11 = i947fcedc5fa78b41(l, lid0, splat(u32::MAX), t8, t9, t5, t10);
		let t12: R<2> = lo(t11);
		let t13 = splat64(x1 as usize as u64);
		let t14 = splat(x2);
		let t15 = splat(x5);
		let t16 = i9056da6a68153669(l, lid0, splat(u32::MAX), t13, t14, t12, t15);
		x13 = ia759442367c80db3(l, lid0, splat(u32::MAX), t16);
		let t17 = ice2ec0769c6f4f4a(l, lid0, splat(u32::MAX), x13);
		let t18 = i9d70ab63abee4082(l, lid0, splat(u32::MAX), x13);
		let t19: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t18[r])))));
		i5913919535e29cd7(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t17, t19);
		let t20 = id3920262b53e903a(l, lid0, splat(u32::MAX), x13);
		let t21 = i43d0fbee369d1fce(l, lid0, splat(u32::MAX), x13);
		let t22 = ib0878767ac240d2f(l, lid0, splat(u32::MAX), t20, t21);
		iaff159e42d515186(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t22);
		x12 = x12.wrapping_add(x7);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x12);
		let t25 = splat(x11);
		let t26 = clt_r(t24, t25);
		t23 = t23 & t26;
		if !any(&t23) { break; }
		let t27: R<4>;
		let t28 = bits(&t23);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 16];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				t29[j] = vgetq_lane_u32::<0>(t31[0]);
				t29[8 + j] = vgetq_lane_u32::<0>(t31[2]);
			}
			t27 = regs4(t29);
		} else {
			let t32 = splat64(x3 as usize as u64);
			let t33 = splat(x4);
			let t34 = splat(1u32);
			t27 = i947fcedc5fa78b41(l, lid0, t23, t32, t33, t24, t34);
		}
		let t35: R<2> = lo(t27);
		let t36 = splat64(x1 as usize as u64);
		let t37 = splat(x2);
		let t38 = splat(x5);
		let t39 = i9056da6a68153669(l, lid0, t23, t36, t37, t35, t38);
		let t40: R<4>;
		let t41 = bits(&t23);
		if t41.count_ones() <= 2 {
			let t42 = words4(t39);
			let mut t43 = [0u32; 16];
			let mut t44 = t41;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i82d5e9f9a24ae36f(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t40 = regs4(t43);
		} else {
			t40 = ia759442367c80db3(l, lid0, t23, t39);
		}
		x13 = t40;
		let t47: R<2>;
		let t48 = bits(&t23);
		if t48.count_ones() <= 2 {
			let t49 = words4(x13);
			let mut t50 = [0u32; 8];
			let mut t51 = t48;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = if13626cb31185d47(l, lid0, splat(u32::MAX), (t49[8 + j] as u64) << 32 | t49[j] as u64);
				t50[j] = t52;
			}
			t47 = regs2(t50);
		} else {
			t47 = ice2ec0769c6f4f4a(l, lid0, t23, x13);
		}
		let t53: R<2>;
		let t54 = bits(&t23);
		if t54.count_ones() <= 2 {
			let t55 = words4(x13);
			let mut t56 = [0u32; 8];
			let mut t57 = t54;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i64c2240d64edb36c(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64);
				t56[j] = t58 as u32;
			}
			t53 = regs2(t56);
		} else {
			t53 = i9d70ab63abee4082(l, lid0, t23, x13);
		}
		let t59: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t53[r])))));
		i5913919535e29cd7(l, lid0, t23, x0.wrapping_add(336usize), t47, t59);
		let t60: R<2>;
		let t61 = bits(&t23);
		if t61.count_ones() <= 2 {
			let t62 = words4(x13);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i9c95cad1ff42e2de(l, lid0, splat(u32::MAX), (t62[8 + j] as u64) << 32 | t62[j] as u64);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = id3920262b53e903a(l, lid0, t23, x13);
		}
		let t66: R<2>;
		let t67 = bits(&t23);
		if t67.count_ones() <= 2 {
			let t68 = words4(x13);
			let mut t69 = [0u32; 8];
			let mut t70 = t67;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i57e3d928ef3cb995(l, lid0, splat(u32::MAX), (t68[8 + j] as u64) << 32 | t68[j] as u64);
				t69[j] = t71;
			}
			t66 = regs2(t69);
		} else {
			t66 = i43d0fbee369d1fce(l, lid0, t23, x13);
		}
		let t72: R<2>;
		let t73 = bits(&t23);
		if t73.count_ones() <= 2 {
			let t74 = words2(t60);
			let t75 = words2(t66);
			let mut t76 = [0u32; 8];
			let mut t77 = t73;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = i1e17bc04b79df553(l, lid0, splat(u32::MAX), t74[j], t75[j]);
				t76[j] = t78;
			}
			t72 = regs2(t76);
		} else {
			t72 = ib0878767ac240d2f(l, lid0, t23, t60, t66);
		}
		iaff159e42d515186(l, lid0, t23, x0.wrapping_add(51536usize), t72);
		let t79 = t23 & live;
		x12 = x12.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t80 = iota(x6);
		let t81 = Z2;
		let t82 = ceq_r(t80, t81);
		let t83 = live & t82;
		{
			if any(&t83) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t84 = iota(x14);
			let t85 = splat(256u32);
			let t86 = clt_r(t84, t85);
			if !all(&t86) { break; }
			let t87 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t88 = vmovl_u8(vld1_u8(t87.add(0)));
			let t89: R<2> = R([vmovl_u16(vget_low_u16(t88)), vmovl_u16(vget_high_u16(t88))]);
			let t90 = splat(32u32);
			let t91 = cle_r(t89, t90);
			if any(&t91) {
				let t92 = i8023114378e37f59(l, lid0, t91, x0, t84);
				let t93 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t91) {
					stjf_u8(t92, |j| (t93 as *mut u8).add(j));
				} else {
					stj_u8(t91, t92, |j| (t93 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t94 = live;
		loop {
			let t95 = iota(x14);
			let t96 = splat(256u32);
			let t97 = clt_r(t95, t96);
			t94 = t94 & t97;
			if !any(&t94) { break; }
			let t98 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t99: R<2>;
			if all(&t94) {
				let t100 = vmovl_u8(vld1_u8(t98.add(0)));
				t99 = R([vmovl_u16(vget_low_u16(t100)), vmovl_u16(vget_high_u16(t100))]);
			} else {
				let t101 = ix_on(t94, t95);
				t99 = ld_u8(x0.wrapping_add(80usize) as *const u8, t101, 1);
			}
			let t102 = splat(32u32);
			let t103 = cle_r(t99, t102);
			let t104 = t94 & t103;
			if any(&t104) {
				let t105 = i8023114378e37f59(l, lid0, t104, x0, t95);
				let t106 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t104) {
					stjf_u8(t105, |j| (t106 as *mut u8).add(j));
				} else {
					stj_u8(t104, t105, |j| (t106 as *mut u8).add(j) as *mut u8);
				}
			}
			let t107 = t94 & live;
			x14 = x14.wrapping_add(x7);
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
}

/// `consolidate_sketch_items_n`.
pub(super) unsafe fn ieab38e7a872b2410(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i9aad7ab56b3e501b(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn ieae8c45a690e4b58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `rel_continue_far`.
pub(super) unsafe fn ieb6d1902bf2cca7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2 = splat(x4);
	let t3 = words2(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5 = x1 + t4;
	let t6 = splat(x2);
	let t7 = words2(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9 = x1 + t8;
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words2(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13 = x1 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17 = t15 | t16;
	let t18 = words2(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `shape_ix_key`.
pub(super) unsafe fn ieb7c7d5648b11926(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7 = t1 & live;
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `merge_places_items_inner`.
pub(super) unsafe fn ieb7ee9adb60dc6aa(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = ic880803c1ebe343b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic880803c1ebe343b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_digests_inner`.
pub(super) unsafe fn iebebf353b364fa3e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i2d77f76d95ae4c9c(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = if7a3e79a2d9d955d(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t22 = i47b8dec055706346(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32);
	let t23 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t17, 208);
	let t24 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t25 = t23 * t24;
	let t26 = i2e024f5d6ef61a6d(l, lid0, splat(u32::MAX), t20, t21, t25);
	i888f9be7559efe50(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_place_items_inner`.
pub(super) unsafe fn iec114db34b2e9307(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = i9056a6f90b46e987(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9056a6f90b46e987(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ied0335fec0661bcb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0, x1);
	}
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn ied1a1717c6a5b3c8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn ied776bcf0e71166d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia0457a273a0244b2(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = splat(4u32);
	let t2 = t1 * t0;
	let t3 = splat(336u32);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn iedffcc8985d70d1a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z2;
	let t4 = cne_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<2> = lo(t7);
		let t9 = x4 + cat_w(t8, Z2);
		let t10 = x0 + t9;
		sta_u64(t10, t5, x3);
	}
	let t11 = live & !t4;
	{
		let t12: R<2> = lo(x3);
		let t13 = splat(4u32);
		let t14 = t13 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u32(t17, t11, t12);
	}
}

/// `rr_view`.
pub(super) unsafe fn iee30e168c936a90a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32) {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(36u64);
	x3 = lda_u8(t0, live);
	let t1 = x0 + splat64(37u64);
	x4 = lda_u8(t1, live);
	let t2 = x0 + splat64(38u64);
	x5 = lda_u8(t2, live);
	let t3: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32((4u32 & 31) as i32))));
	let t4 = x3 | t3;
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t6 = t4 | t5;
	let t7 = x0 + splat64(10u64);
	let t8 = lda_u8(t7, live);
	let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(t8[r], vdupq_n_s32((12u32 & 31) as i32))));
	x6 = t6 | t9;
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t10 = x0 + splat64(32u32.wrapping_add(x7) as u64);
		let t11 = lda_u8(t10, live);
		let t12: R<2> = R(core::array::from_fn(|r| vshlq_u32(t11[r], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x7)) & 31) as i32))));
		x6 = x6 | t12;
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = ic9055e7edbf5b0da(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		let t14 = Z2;
		let t15 = iota(x2i);
		let t16 = words2(t15);
		stj_u32(live, t14, |j| (x2b.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t16[j] as usize * 168));
		let t17 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t18 = ic9055e7edbf5b0da(l, lid0, live, x0, 24u64);
	let t19 = iota(x2i);
	let t20 = words2(t19);
	stj_u32(live, t18, |j| (x2b.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t20[j] as usize * 168));
	let t21 = splat(16u32);
	let t22 = words2(t19);
	stj_u32(live, t21, |j| (x2b.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u8).add(t22[j] as usize * 168));
	let t23 = words2(t19);
	stj_u32(live, x6, |j| (x2b.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u8).add(t23[j] as usize * 168));
	let t24 = ic9055e7edbf5b0da(l, lid0, live, x0, 44u64);
	let t25 = words2(t19);
	stj_u32(live, t24, |j| (x2b.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u8).add(t25[j] as usize * 168));
	let t26 = splat(1u32);
	let t27 = words2(t19);
	stj_u32(live, t26, |j| (x2b.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u8).add(t27[j] as usize * 168));
	let t28 = t26 + x3;
	let t29 = words2(t19);
	stj_u32(live, t28, |j| (x2b.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u8).add(t29[j] as usize * 168));
	let t30 = t26 + x3;
	let t31 = t30 + x4;
	let t32 = words2(t19);
	stj_u32(live, t31, |j| (x2b.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u8).add(t32[j] as usize * 168));
	let t33 = t26 + x3;
	let t34 = t33 + x4;
	let t35 = t34 + x5;
	let t36 = words2(t19);
	stj_u32(live, t35, |j| (x2b.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u8).add(t36[j] as usize * 168));
	let t37 = ic9055e7edbf5b0da(l, lid0, live, x0, 40u64);
	let t38 = words2(t19);
	stj_u32(live, t37, |j| (x2b.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u8).add(t38[j] as usize * 168));
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t39 = ic9055e7edbf5b0da(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		let t40 = words2(t19);
		stj_u32(live, t39, |j| (x2b.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t40[j] as usize * 168));
		let t41 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t42 = splat(255u32);
	let t43 = words2(t19);
	stj_u32(live, t42, |j| (x2b.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u8).add(t43[j] as usize * 168));
	let t44 = splat(14641u32);
	let t45 = words2(t19);
	stj_u32(live, t44, |j| (x2b.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u8).add(t45[j] as usize * 168));
	let t46 = ic9055e7edbf5b0da(l, lid0, live, x0, 16u64);
	let t47 = words2(t19);
	stj_u32(live, t46, |j| (x2b.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u8).add(t47[j] as usize * 168));
	let t48 = ic9055e7edbf5b0da(l, lid0, live, x0, 80u64);
	let t49 = words2(t19);
	stj_u32(live, t48, |j| (x2b.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u8).add(t49[j] as usize * 168));
	let t50 = ic9055e7edbf5b0da(l, lid0, live, x0, 12u64);
	let t51 = t50 + t26;
	let t52 = words2(t19);
	stj_u32(live, t51, |j| (x2b.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u8).add(t52[j] as usize * 168));
	let t53: R<2> = lo(x8);
	let t54 = lt64(cat_w(t53, Z2), x1);
	let mut t55 = Z2;
	let t56 = live & t54;
	let t57 = live & !t54;
	{
		let t58 = splat(7u32);
		let t59 = x8 + t58;
		let t60: R<2> = R(core::array::from_fn(|r| vshlq_u32(t59[r], vdupq_n_s32(-3))));
		let t61 = splat(8u32);
		let t62 = t60 * t61;
		t55 = bsl_r(t56, t62, t55);
	}
	{
		let t63 = Z2;
		t55 = bsl_r(t57, t63, t55);
	}
	let t64 = words2(t19);
	stj_u32(live, t55, |j| (x2b.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u8).add(t64[j] as usize * 168));
}

/// `sk_count`.
pub(super) unsafe fn iee4d143567b94949(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice2ec0769c6f4f4a(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z2;
	let t3 = words2(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i9d70ab63abee4082(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6 = t4 * t5;
	let t7 = t2 + t6;
	let t8 = words2(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn iee58707c3c356a0e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}

/// `sk_group_emit`.
pub(super) unsafe fn iee8fcca0b7354292(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z2; 10];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z2;
	let t3 = ceq_r(t1, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[r])));
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<2>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 8];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = regs2(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12 = clt_r(t10, t11);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14 = vmovl_u8(vld1_u8(t13.add(0)));
			let t15: R<2> = R([vmovl_u16(vget_low_u16(t14)), vmovl_u16(vget_high_u16(t14))]);
			let t16 = splat(x2);
			let t17 = t16 + x7;
			let t18 = t17 + t10;
			let t19 = words2(t18);
			stjf_u8(t15, |j| (x1 as *mut u8).add(t19[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t20 = live;
		loop {
			let t21 = iota(x8);
			let t22 = splat(256u32);
			let t23 = clt_r(t21, t22);
			t20 = t20 & t23;
			if !any(&t20) { break; }
			let t24 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t25: R<2>;
			if all(&t20) {
				let t26 = vmovl_u8(vld1_u8(t24.add(0)));
				t25 = R([vmovl_u16(vget_low_u16(t26)), vmovl_u16(vget_high_u16(t26))]);
			} else {
				let t27 = ix_on(t20, t21);
				t25 = ld_u8(x0.wrapping_add(80usize) as *const u8, t27, 1);
			}
			let t28 = splat(x2);
			let t29 = t28 + x7;
			let t30 = t29 + t21;
			let t31 = words2(t30);
			stj_u8(t20, t25, |j| (x1 as *mut u8).add(t31[j] as usize * 1));
			let t32 = t20 & live;
			x8 = x8.wrapping_add(x4);
		}
	}
	let t33 = splat(256u32);
	x7 = x7 + t33;
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t34 = iota(x10);
		let t35 = clt_r(t34, t33);
		let mut t36 = Z4;
		let t37 = !t35;
		if any(&t35) {
			let mut t38: R<2>;
			if all(&t35) {
				let t39 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t38 = R([vld1q_u32(t39.add(0)), vld1q_u32(t39.add(4))]);
			} else {
				let t40 = ix_on(t35, t34);
				let t41 = x0.wrapping_add(336usize) as *const u32;
				let mut t42 = Z2;
				let t43 = words2(t40);
				t42 = ldj_u32(|j| t41.add(t43[j] as usize) as *const u8);
				t38 = t42;
			}
			let t44 = sx64(t38);
			let t45: R<4>;
			let t46 = bits(&t35);
			if t46.count_ones() <= 2 {
				let t47 = words4(t44);
				let mut t48 = [0u32; 16];
				let mut t49 = t46;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = i421b93e78ad0d1d4(l, lid0, ((t47[8 + j] as u64) << 32 | t47[j] as u64) as i64);
					let t51: u64 = t50;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t45 = regs4(t48);
			} else {
				t45 = i26baeda43a1752b9(l, lid0, t35, t44);
			}
			t36 = bsl_w(t35, t45, t36);
		}
		{
			let t52 = splat64(0u64);
			t36 = bsl_w(t37, t52, t36);
		}
		x11 = t36;
		let t53 = clt_r(t34, t33);
		let mut t54 = Z2;
		let t55 = !t53;
		if any(&t53) {
			let t56: R<2>;
			let t57 = bits(&t53);
			if t57.count_ones() <= 2 {
				let t58 = words4(x11);
				let mut t59 = [0u32; 8];
				let mut t60 = t57;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t58[8 + j] as u64) << 32 | t58[j] as u64);
					t59[j] = t61;
				}
				t56 = regs2(t59);
			} else {
				t56 = iccde66a80b979156(l, lid0, t53, x11);
			}
			t54 = bsl_r(t53, t56, t54);
		}
		{
			t54 = bsl_r(t55, t2, t54);
		}
		let t62 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t54, x3, x4, arg8);
		let t63 = iota(0u32);
		x12_0 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 8);
		x12_4 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(4) as *const u8, t63, 8);
		let t64 = clt_r(t34, t33);
		let t65: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t64[r])));
		{
			let t66 = splat(x2);
			let t67 = t66 + x7;
			let t68 = t67 + x12_0;
			let t69: R<2>;
			let t70 = bits(&t65);
			if t70.count_ones() <= 2 {
				let t71 = words2(t68);
				let t72 = words4(x11);
				let mut t73 = [0u32; 8];
				let mut t74 = t70;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = ic5de1b2bef998174(l, lid0, x1, t71[j], (t72[8 + j] as u64) << 32 | t72[j] as u64);
					t73[j] = t75;
				}
				t69 = regs2(t73);
			} else {
				t69 = i6bfa34284e90deaa(l, lid0, t65, x1, t68, x11);
			}
		}
		x7 = x7 + x12_4;
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t76: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t77 = i421b93e78ad0d1d4(l, lid0, t76);
			let t78 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t77);
			let t79: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t80 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t79);
			x14 = x14.wrapping_add(t78.wrapping_add(t80));
			let t81 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t82 = ceq_r(t1, t2);
		let t83: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t82[r])));
		{
			let t84 = splat(x2);
			let t85 = t84 + x7;
			let t86: R<2>;
			let t87 = bits(&t83);
			let t88 = words2(t85);
			let mut t89 = [0u32; 8];
			let mut t90 = t87;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = ic5de1b2bef998174(l, lid0, x1, t88[j], x13 as u64);
				t89[j] = t91;
			}
			t86 = regs2(t89);
			x16 = t86;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t92: R<4>;
				let t93 = bits(&t83);
				let mut t94 = [0u32; 16];
				let mut t95 = t93;
				while t95 != 0 {
					let j = t95.trailing_zeros() as usize;
					t95 &= t95 - 1;
					let t96: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t97 = i421b93e78ad0d1d4(l, lid0, t96);
					let t98: u64 = t97;
					t94[j] = t98 as u32;
					t94[8 + j] = (t98 >> 32) as u32;
				}
				t92 = regs4(t94);
				let t99: R<2>;
				let t100 = bits(&t83);
				let t101 = words2(x16);
				let t102 = words4(t92);
				let mut t103 = [0u32; 8];
				let mut t104 = t100;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105 = ic5de1b2bef998174(l, lid0, x1, t101[j], (t102[8 + j] as u64) << 32 | t102[j] as u64);
					t103[j] = t105;
				}
				t99 = regs2(t103);
				let t106: R<2>;
				let t107 = bits(&t83);
				let t108 = words2(t99);
				let mut t109 = [0u32; 8];
				let mut t110 = t107;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t112 = ic5de1b2bef998174(l, lid0, x1, t108[j], t111);
					t109[j] = t112;
				}
				t106 = regs2(t109);
				x16 = t106;
				let t113 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t114 = splat(x14);
		res = x7 + t114;
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t115 = iota(x20);
			let t116 = splat(x18);
			let t117 = clt_r(t115, t116);
			if !all(&t117) { break; }
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t115, 16);
			let t119 = ne64(t118, splat64((-1i64) as u64));
			let t120 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t115, 16);
			let t121 = lt64s(splat64(0i64 as u64), t120);
			let t122 = t119 & t121;
			let mut t123 = Z2;
			let t124 = !t122;
			{
				let t125 = splat(1u32);
				t123 = bsl_r(t122, t125, t123);
			}
			{
				t123 = bsl_r(t124, t2, t123);
			}
			x19 = x19 + t123;
			x20 = x20.wrapping_add(x4);
		}
		let mut t126 = live;
		loop {
			let t127 = bits(&t126);
			if t127.count_ones() <= 2 {
				let mut t128 = t127;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = words2(x19);
					let mut x19_j: u32 = t129[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t130: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t130 {
							t130 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t131: u32;
						if t130 {
							t131 = 1u32;
						} else {
							t131 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t131);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t132 = words2(x19);
					t132[j] = x19_j as u32;
					x19 = regs2(t132);
				}
				break;
			}
			let t133 = iota(x20);
			let t134 = splat(x18);
			let t135 = clt_r(t133, t134);
			t126 = t126 & t135;
			if !any(&t126) { break; }
			let t136 = ix_on(t126, t133);
			let t137 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t136, 16);
			let t138 = ne64(t137, splat64((-1i64) as u64));
			let t139 = ix_on(t126, t133);
			let t140 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t139, 16);
			let t141 = lt64s(splat64(0i64 as u64), t140);
			let t142 = t138 & t141;
			let mut t143 = Z2;
			let t144 = t126 & t142;
			let t145 = t126 & !t142;
			{
				let t146 = splat(1u32);
				t143 = bsl_r(t144, t146, t143);
			}
			{
				t143 = bsl_r(t145, t2, t143);
			}
			let t147 = x19 + t143;
			x19 = bsl_r(t126, t147, x19);
			let t148 = t126 & live;
			x20 = x20.wrapping_add(x4);
		}
		let t149 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t149);
		let t150 = ceq_r(t1, t2);
		let t151: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t150[r])));
		{
			let t152 = splat(x2);
			let t153 = t152 + x7;
			let t154: R<2>;
			let t155 = bits(&t151);
			let t156 = words2(t153);
			let t157 = words2(x19);
			let mut t158 = [0u32; 8];
			let mut t159 = t155;
			while t159 != 0 {
				let j = t159.trailing_zeros() as usize;
				t159 &= t159 - 1;
				let t160 = ic5de1b2bef998174(l, lid0, x1, t156[j], (t157[j] as usize).wrapping_mul(1) as u64);
				t158[j] = t160;
			}
			t154 = regs2(t158);
		}
		let t161 = cat_w(lo(x19), Z2);
		let t162 = iccde66a80b979156(l, lid0, splat(u32::MAX), t161);
		x7 = x7 + t162;
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t163 = iota(x22);
			let t164 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t163, 16);
			let t165 = ne64(t164, splat64((-1i64) as u64));
			let t166 = splat(x18);
			let t167 = clt_r(t163, t166);
			let t168 = t167 & t165;
			let t169 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t163, 16);
			let t170 = lt64s(splat64(0i64 as u64), t169);
			x23 = t168 & t170;
			let mut t171 = Z2;
			let t172 = !x23;
			if any(&x23) {
				let t173 = ix_on(x23, t163);
				let t174 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t173, 16);
				let t175: R<2>;
				let t176 = bits(&x23);
				if t176.count_ones() <= 2 {
					let t177 = words4(t174);
					let mut t178 = [0u32; 8];
					let mut t179 = t176;
					while t179 != 0 {
						let j = t179.trailing_zeros() as usize;
						t179 &= t179 - 1;
						let t180 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t177[8 + j] as u64) << 32 | t177[j] as u64);
						t178[j] = t180;
					}
					t175 = regs2(t178);
				} else {
					t175 = iccde66a80b979156(l, lid0, x23, t174);
				}
				let t181 = ix_on(x23, t163);
				let t182 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t181, 16);
				let t183: R<2>;
				let t184 = bits(&x23);
				if t184.count_ones() <= 2 {
					let t185 = words4(t182);
					let mut t186 = [0u32; 8];
					let mut t187 = t184;
					while t187 != 0 {
						let j = t187.trailing_zeros() as usize;
						t187 &= t187 - 1;
						let t188 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t185[8 + j] as u64) << 32 | t185[j] as u64);
						t186[j] = t188;
					}
					t183 = regs2(t186);
				} else {
					t183 = iccde66a80b979156(l, lid0, x23, t182);
				}
				let t189 = t175 + t183;
				t171 = bsl_r(x23, t189, t171);
			}
			{
				t171 = bsl_r(t172, t2, t171);
			}
			let t190 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t171, x3, x4, arg8);
			let t191 = iota(0u32);
			x24_0 = ld_u32((t190.as_ptr() as *const u8) as *const u8, t191, 8);
			x24_4 = ld_u32((t190.as_ptr() as *const u8).wrapping_add(4) as *const u8, t191, 8);
			let t192: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[r])));
			if any(&t192) {
				let t193 = splat(x2);
				let t194 = t193 + x7;
				let t195 = t194 + x24_0;
				let t196 = ix_on(t192, t163);
				let t197 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t196, 16);
				let t198: R<2>;
				let t199 = bits(&t192);
				if t199.count_ones() <= 2 {
					let t200 = words2(t195);
					let t201 = words4(t197);
					let mut t202 = [0u32; 8];
					let mut t203 = t199;
					while t203 != 0 {
						let j = t203.trailing_zeros() as usize;
						t203 &= t203 - 1;
						let t204 = ic5de1b2bef998174(l, lid0, x1, t200[j], (t201[8 + j] as u64) << 32 | t201[j] as u64);
						t202[j] = t204;
					}
					t198 = regs2(t202);
				} else {
					t198 = i6bfa34284e90deaa(l, lid0, t192, x1, t195, t197);
				}
				let t205 = ix_on(t192, t163);
				let t206 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t205, 16);
				let t207: R<2>;
				let t208 = bits(&t192);
				if t208.count_ones() <= 2 {
					let t209 = words2(t198);
					let t210 = words4(t206);
					let mut t211 = [0u32; 8];
					let mut t212 = t208;
					while t212 != 0 {
						let j = t212.trailing_zeros() as usize;
						t212 &= t212 - 1;
						let t213 = ic5de1b2bef998174(l, lid0, x1, t209[j], (t210[8 + j] as u64) << 32 | t210[j] as u64);
						t211[j] = t213;
					}
					t207 = regs2(t211);
				} else {
					t207 = i6bfa34284e90deaa(l, lid0, t192, x1, t198, t206);
				}
			}
			x7 = x7 + x24_4;
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t214: *const u8;
	if x25 {
		t214 = x0.wrapping_add(2384usize);
	} else {
		t214 = x0.wrapping_add(51536usize);
	}
	x26 = t214;
	let t215: u32;
	if x25 {
		t215 = 4096u32;
	} else {
		t215 = 8192u32;
	}
	x27 = t215;
	x28 = t2;
	x29 = x3;
	loop {
		let t216 = iota(x29);
		let t217 = splat(x27);
		let t218 = clt_r(t216, t217);
		if !all(&t218) { break; }
		let t219 = (x26 as *const u32).add(x29 as usize);
		let t220: R<2> = R([vld1q_u32(t219.add(0)), vld1q_u32(t219.add(4))]);
		let t221 = cne_r(t220, t2);
		let mut t222 = Z2;
		let t223 = !t221;
		{
			let t224 = splat(1u32);
			t222 = bsl_r(t221, t224, t222);
		}
		{
			t222 = bsl_r(t223, t2, t222);
		}
		x28 = x28 + t222;
		x29 = x29.wrapping_add(x4);
	}
	let mut t225 = live;
	loop {
		let t226 = bits(&t225);
		if t226.count_ones() <= 2 {
			let mut t227 = t226;
			while t227 != 0 {
				let j = t227.trailing_zeros() as usize;
				t227 &= t227 - 1;
				let t228 = words2(x28);
				let mut x28_j: u32 = t228[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t229: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t229 = 1u32;
					} else {
						t229 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t229);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t230 = words2(x28);
				t230[j] = x28_j as u32;
				x28 = regs2(t230);
			}
			break;
		}
		let t231 = iota(x29);
		let t232 = splat(x27);
		let t233 = clt_r(t231, t232);
		t225 = t225 & t233;
		if !any(&t225) { break; }
		let mut t234: R<2>;
		if all(&t225) {
			let t235 = (x26 as *const u32).add(x29 as usize);
			t234 = R([vld1q_u32(t235.add(0)), vld1q_u32(t235.add(4))]);
		} else {
			let t236 = ix_on(t225, t231);
			let t237 = x26 as *const u32;
			let mut t238 = Z2;
			let t239 = words2(t236);
			t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
			t234 = t238;
		}
		let t240 = cne_r(t234, t2);
		let mut t241 = Z2;
		let t242 = t225 & t240;
		let t243 = t225 & !t240;
		{
			let t244 = splat(1u32);
			t241 = bsl_r(t242, t244, t241);
		}
		{
			t241 = bsl_r(t243, t2, t241);
		}
		let t245 = x28 + t241;
		x28 = bsl_r(t225, t245, x28);
		let t246 = t225 & live;
		x29 = x29.wrapping_add(x4);
	}
	let t247 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t247);
	let t248 = ceq_r(t1, t2);
	let t249: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t248[r])));
	{
		let t250 = splat(x2);
		let t251 = t250 + x7;
		let t252: R<2>;
		let t253 = bits(&t249);
		let t254 = words2(t251);
		let t255 = words2(x28);
		let mut t256 = [0u32; 8];
		let mut t257 = t253;
		while t257 != 0 {
			let j = t257.trailing_zeros() as usize;
			t257 &= t257 - 1;
			let t258 = ic5de1b2bef998174(l, lid0, x1, t254[j], (t255[j] as usize).wrapping_mul(1) as u64);
			t256[j] = t258;
		}
		t252 = regs2(t256);
		x30 = t252;
		if x25 {
			let t259: R<4>;
			let t260 = bits(&t249);
			let mut t261 = [0u32; 16];
			let mut t262 = t260;
			while t262 != 0 {
				let j = t262.trailing_zeros() as usize;
				t262 &= t262 - 1;
				let t263 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t264: u64 = t263;
				t261[j] = t264 as u32;
				t261[8 + j] = (t264 >> 32) as u32;
			}
			t259 = regs4(t261);
			let t265: R<2>;
			let t266 = bits(&t249);
			let t267 = words2(x30);
			let t268 = words4(t259);
			let mut t269 = [0u32; 8];
			let mut t270 = t266;
			while t270 != 0 {
				let j = t270.trailing_zeros() as usize;
				t270 &= t270 - 1;
				let t271 = ic5de1b2bef998174(l, lid0, x1, t267[j], (t268[8 + j] as u64) << 32 | t268[j] as u64);
				t269[j] = t271;
			}
			t265 = regs2(t269);
		}
	}
	let t272 = cat_w(lo(x28), Z2);
	let t273 = iccde66a80b979156(l, lid0, splat(u32::MAX), t272);
	let t274: u32;
	if x25 {
		let t275 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t274 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t275);
	} else {
		t274 = 0u32;
	}
	let t276 = splat(t274);
	let t277 = t273 + t276;
	x7 = x7 + t277;
	res = ia4c3a1814736d2f9(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ieed7a9f8320a919b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i1e5b5188ef48fa5e(l, lid0, t1, x0, t2);
	}
}

/// `src_diff`.
pub(super) unsafe fn ief14ea44ae8deec8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13 as u32;
			}
			t7 = regs2(t11);
		} else {
			t7 = i3a9a1e2bf6fa96be(l, lid0, t4, t6, x1);
		}
		res = bsl_r(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14 = i936d551614ac20db(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		x4_0 = ld_u64((t14.as_ptr() as *const u8) as *const u8, t16, 80);
		let t17 = addrs_w(x4_0, live);
		let t18 = ix_on(live, t15);
		x4_44 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 80);
		let t19 = ix_on(live, t15);
		let t20 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(64) as *const u8, t19, 80);
		x4_64 = tst_r(t20, t20);
		let mut t21 = Z2;
		let t22 = live & x3;
		let t23 = live & !x3;
		{
			let t24 = splat((-1i32) as u32);
			t21 = bsl_r(t22, t24, t21);
		}
		if any(&t23) {
			let mut t25 = Z2;
			let t26 = t23 & x4_64;
			let t27 = t23 & !x4_64;
			if any(&t26) {
				let t28 = x2 - x4_44;
				let t29: R<2>;
				let t30 = bits(&t26);
				if t30.count_ones() <= 2 {
					let t31 = words4(x4_0);
					let t32 = words2(t28);
					let mut t33 = [0u32; 8];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = t35 as u32;
					}
					t29 = regs2(t33);
				} else {
					t29 = i3a9a1e2bf6fa96be(l, lid0, t26, x4_0, t28);
				}
				t25 = bsl_r(t26, t29, t25);
			}
			{
				let t36 = splat(1i32 as u32);
				t25 = bsl_r(t27, t36, t25);
			}
			t21 = bsl_r(t23, t25, t21);
		}
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

