//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_rel_len`.
pub(super) unsafe fn i00e4ed150a744ef1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i1d2b5c29f824b902(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `order_fences_items_inner`.
pub(super) unsafe fn i00e7d44d6b149976(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0ade1cf382c99876(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0ade1cf382c99876(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_r64`.
#[inline]
pub(super) unsafe fn i0139c86ddb239e64(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	return res;
}

/// `order_fences_inner`.
pub(super) unsafe fn i01668dc1daa70ad0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<2>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
		} else {
			let mut t14 = Z2;
			if ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
				let t16 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))));
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x12 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19: u32 = (t11.as_ptr().wrapping_add(80usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t20 = splat(t19);
		let t21 = i594446d77c34e6b4(l, lid0, live, t11.as_ptr(), t12, t20);
		let t22: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add((t11.as_ptr().wrapping_add(124usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
		let t23 = words2(t22);
		stj_u64(live, t21, |j| (x12 as *mut u8).add(t23[j] as usize * 1));
	}
}

/// `ukl_sg_shuffle_xor_u64`.
pub(super) unsafe fn i019acc75ad7e3ec8(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = i02ddb411f03190c7(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = i02ddb411f03190c7(l, lid0, t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `extra_col`.
pub(super) unsafe fn i01c3737e505defc3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			t5 = ie9863a6d6cb49d5e(l, lid0, t0, x0, x2);
		}
		let t11 = splat(32u32);
		let t12 = ceq_r(t5, t11);
		let t13 = t0 & t12;
		let mut t14: R<2> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = x1 + t13;
			let t16 = Z2;
			let t17 = ceq_r(t15, t16);
			t14 = bsl_r(t13, t17, t14);
		}
		let t18 = t0 & t14;
		{
			let t19 = x0 + splat64(64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64);
			let t20 = lda_u8(t19, t18);
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t21 = t0 & live;
		let t22 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x1, res);
		live = live & !live;
	}
	res
}

/// `merge_passes_more`.
pub(super) unsafe fn i01e670ff6be8f649(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `rr_tape_u32`.
#[inline]
pub(super) unsafe fn i020a41f1fc91f3cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned();
	return res;
}

/// `bi_kept`.
pub(super) unsafe fn i02199ce381e56ffe(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i3a6737fe9119ad83(l, lid0, live, t0, t1, x2);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i3a6737fe9119ad83(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i025a941ee5b8aeb6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = 0u32;
		return res;
	}
	let t0 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x3 = (a1.wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned() as u32;
	let mut t1: bool = !a2;
	if !t1 {
		t1 = x3 != 92u32;
	}
	if t1 {
		let t2: u32;
		if ((x3) < (128u32)) {
			t2 = 1u32;
		} else {
			let t3: u32;
			if ((x3) < (224u32)) {
				t3 = 2u32;
			} else {
				let t4: u32;
				if ((x3) < (240u32)) {
					t4 = 3u32;
				} else {
					t4 = 4u32;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		x4 = t2;
		(x2 as *mut u32).write_unaligned(x3);
		x5 = 1u32;
		loop {
			let mut t5: bool = x5 < x4;
			if t5 {
				t5 = (x1 as *const u32).read_unaligned() < a0;
			}
			if !t5 { break; }
			let t6 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
			(x2 as *mut u32).write_unaligned((x2 as *const u32).read_unaligned() | ((a1.wrapping_add((t6 as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(8u32.wrapping_mul(x5) as u32));
			let t7 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = iea4ea46c36fcc1b9(l, lid0, live, 92u32, x2);
		return res;
	}
	let t8 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x6 = (a1.wrapping_add((t8 as u64) as usize) as *const u8).read_unaligned() as u32;
	let t9: u32 = match x6 { 34u32 => 0u32, 92u32 => 1u32, 110u32 => 2u32, 116u32 => 3u32, 114u32 => 4u32, 117u32 => 5u32, _ => 6u32 };
	't10: {
		if t9 <= 0u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 34u32, x2);
			return res;
		}
		if t9 <= 1u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 92u32, x2);
			return res;
		}
		if t9 <= 2u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 10u32, x2);
			return res;
		}
		if t9 <= 3u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 9u32, x2);
			return res;
		}
		if t9 <= 4u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 13u32, x2);
			return res;
		}
		if t9 <= 5u32 {
			x7 = i950209009d5215f6(l, lid0, live, x0, x1);
			let t11: u32;
			if ((x7) == (4294967295u32)) {
				t11 = 4294967295u32;
			} else {
				t11 = iea4ea46c36fcc1b9(l, lid0, live, x7, x2);
			}
			res = t11;
			return res;
		}
		if t9 <= 6u32 {
			let t12 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_sub(1u32));
			res = iea4ea46c36fcc1b9(l, lid0, live, 92u32, x2);
			return res;
		}
	}
	res
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn i027c43adc7584016(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z2; 4];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(40u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z2;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = x20 + t19;
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = i29b600bfa9ac520f(l, lid0, arg0, x16, x17, x13);
	x23 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24 = clt_r(t22, t23);
		let mut t25: R<2> = t24;
		if any(&t24) {
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i1aac09003a117931(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = regs2(t28);
			} else {
				t26 = i13e1e18efaed6f01(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = bsl_r(t24, t26, t25);
		}
		x26 = t25;
		let mut t31 = Z2;
		let t32 = !x26;
		{
			let t33 = splat(1u32);
			t31 = bsl_r(x26, t33, t31);
		}
		{
			t31 = bsl_r(t32, t18, t31);
		}
		let t34 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<2>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = ia4ac07dfdbc72a06(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = regs2(t44);
			} else {
				let t47 = i1bb0b02f9dad0f9f(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(32u32);
			let t49 = t48 * t42;
			let t50 = t36 + t49;
			let t51 = x20 + x27_0;
			let t52 = splat(2u32);
			let t53 = t52 * t51;
			let t54 = t53 + t18;
			let t55 = splat(4u32);
			let t56 = t55 * t54;
			let t57 = t50 + t56;
			let t58 = splat(x13);
			let t59 = words2(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<2>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				let t65 = ia4ac07dfdbc72a06(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<2>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = regs2(t68);
			} else {
				let t71 = i1bb0b02f9dad0f9f(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72 = t48 * t66;
			let t73 = t60 + t72;
			let t74 = x20 + x27_0;
			let t75 = t52 * t74;
			let t76 = splat(1u32);
			let t77 = t75 + t76;
			let t78 = t55 * t77;
			let t79 = t73 + t78;
			let t80 = words2(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `semi_flipped`.
pub(super) unsafe fn i028ee93f77b5f779(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<2>, x5: &mut R<4>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x6);
	let t4 = i3a6737fe9119ad83(l, lid0, live, t2, t3, x4);
	let t5 = !t4;
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = i3a6737fe9119ad83(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = live & t7;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = if08e35f1cfba5c48(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		let t17 = ib18deb1e41de201e(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		let t18 = !t17;
		let t19 = live & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21 = i1c9ef5aaf292c9f2(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_header_items_inner`.
pub(super) unsafe fn i02c472e30dfcbc78(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7d95f306e190d22a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7d95f306e190d22a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_sg_shuffle_xor`.
#[inline]
pub(super) unsafe fn i02ddb411f03190c7(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = words2(x0);
	let t1 = splat(x1 & 7u32);
	let t2 = words2(t1);
	let mut t3 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some((j ^ t2[j] as usize) & 7) { Some(s) if (255u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs2(t3);
	return res;
}

/// `bloom_word_at`.
#[inline]
pub(super) unsafe fn i0364c46fd3f8f4b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i189b1b28db1003b4(l, lid0, live, x1, x3.checked_div(x2).unwrap_or(0));
	x4 = (x0.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(t0)) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = ie0ed307f4b175115(l, lid0, live, x0, x4, 8u32);
	res = t1.wrapping_add(8u32.wrapping_mul(x3.checked_rem(x2).unwrap_or(0)));
	return res;
}

/// `merge_ranks_inner`.
pub(super) unsafe fn i03c0532e068ae1bb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24 = clt_r(t0, t23);
		let t25 = live & t24;
		if any(&t25) {
			ic2c620df1c81021e(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27 = clt_r(t0, t26);
		let t28 = live & t27;
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i4b04de308366e025(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<2>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<2>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = words2(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i60602e4611bc1d82(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = regs2(t43);
			} else {
				t40 = i8e4fe1c72b7f27c6(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48 = t47 * t40;
			let t49 = t32 + t48;
			let t50: R<2> = lo(t49);
			let t51 = t30 + cat_w(t50, Z2);
			sta_u32(t51, t28, t0);
		}
		let t52 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58 = t54 + t57;
		let t59 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60 = t58 * t59;
		let t61 = clt_r(t0, t60);
		let t62 = live & t61;
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = ib168dc9bf30b59ac(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = i425792c10bbc355b(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = id620926582a9821e(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = id620926582a9821e(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75 = t71 + t74;
			let t76: R<2>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = regs2(t78);
			} else {
				t76 = i85c279888c4e1613(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82 = t75 * t76;
			let t83 = i2899defb0f5a352a(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85 = t84 * t83;
			let t86 = t66 + t85;
			let t87: R<2> = lo(t86);
			let t88 = t64 + cat_w(t87, Z2);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `merge_encruns_items_n`.
pub(super) unsafe fn i044f07b2fefd1ff4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `consolidate_enc_items_n`.
pub(super) unsafe fn i047446f8a6207346(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `enc_clear`.
pub(super) unsafe fn i04835d204196c61c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		let t0 = splat(x3);
		let t1 = x1 + t0;
		let t2 = Z2;
		let t3 = words2(t1);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
		x3 = x3.wrapping_add(4u32);
	}
}

/// `sk_group_add_own`.
pub(super) unsafe fn i0491c924fc509f51(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x11 = Z2;
	let [mut x10, mut x13] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x6 = id0f7700759e2e227(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x6) { break; }
		x8 = x3.wrapping_add(x7);
		x9 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x8);
		let t1 = splat(x6);
		let t2 = clt_r(t0, t1);
		let mut t3 = Z4;
		let t4 = !t2;
		if any(&t2) {
			let t5 = splat(x2);
			let t6 = i99294a4c0f5f55d3(l, lid0, t2, x1, t0, t5);
			t3 = bsl_w(t2, t6, t3);
		}
		{
			let t7 = splat64(0i64 as u64);
			t3 = bsl_w(t4, t7, t3);
		}
		x10 = t3;
		let mut t8 = splat(if x9 == 3u32 { u32::MAX } else { 0 });
		if !(((x9) == (3u32))) {
			let mut t9 = splat(if x9 == 1u32 { u32::MAX } else { 0 });
			if (((x9) == (1u32))) {
				let t10 = splat(x6);
				let t11 = cge_r(t0, t10);
				let t12 = !t11;
				let mut t13: R<2> = t11;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let t16 = words4(x10);
						let mut t17 = [0u32; 8];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i5bb967b4933df6de(l, lid0, splat(u32::MAX), x0, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = regs2(t17);
					} else {
						t14 = i68763132ef77cfc5(l, lid0, t12, x0, x10);
					}
					let t20 = splat(4294967295u32);
					let t21 = cne_r(t14, t20);
					t13 = bsl_r(t12, t21, t13);
				}
				t9 = t13;
			}
			t8 = t9;
		}
		x11 = t8;
		let mut t22 = Z2;
		let t23 = !x11;
		{
			let t24 = splat(1u32);
			t22 = bsl_r(x11, t24, t22);
		}
		{
			let t25 = Z2;
			t22 = bsl_r(t23, t25, t22);
		}
		let t26 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30 = clt_r(t0, t29);
			let mut t31 = Z4;
			let t32 = !t30;
			if any(&t30) {
				let t33 = i6fecfff11814710f(l, lid0, t30, x0, x10);
				t31 = bsl_w(t30, t33, t31);
			}
			{
				let t34 = splat64(0u64);
				t31 = bsl_w(t32, t34, t31);
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36 = lo(x13) & t35;
			x14 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<2> = lo(t37);
			x15 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
			let t39 = eq64(x13, splat64(1u64));
			let mut t40 = Z2;
			let t41 = !t39;
			{
				let t42 = splat(1u32);
				t40 = bsl_r(t39, t42, t40);
			}
			{
				let t43 = Z2;
				t40 = bsl_r(t41, t43, t40);
			}
			x16 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 7))) {
			} else {
				let t44 = iota(x3);
				let t45 = Z2;
				let t46 = ceq_r(t44, t45);
				let t47 = live & t46;
				{
					let t48: u32;
					if (((x6).wrapping_sub(x7)) < (x4)) {
						t48 = x6.wrapping_sub(x7);
					} else {
						t48 = x4;
					}
					if any(&t47) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t48 as u64)); }
					if ((x9) == (1u32)) {
						if any(&t47) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x14 as u64).wrapping_add((x15 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t47) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x16 as u64)); }
					}
				}
			}
		} else {
			let t49 = iota(x3);
			let t50 = Z2;
			let t51 = ceq_r(t49, t50);
			if any(&t51) {
				let t52: u32;
				if (((x6).wrapping_sub(x7)) < (x4)) {
					t52 = x6;
				} else {
					t52 = x7.wrapping_add(x4);
				}
				ic2b7fe42df2b7339(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i04a02a0bfd8b94c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `consolidate_place_items_inner`.
pub(super) unsafe fn i04ad5cd39f9fb210(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iee23d09b1081c200(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iee23d09b1081c200(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `replace_rows_replace_inner`.
pub(super) unsafe fn i04f72013bab8286e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i8b695b2f7e4ed634(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `probe_open`.
pub(super) unsafe fn i053f95f8424ba1e3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 176);
	let t3 = ief9a5e5d927dcf60(l, lid0, live, t2, x1);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *mut u8, 80); } }
	let t5 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(132u64 as usize) as *mut u8).add(t5[j] as usize * 176));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(136u64 as usize) as *mut u8).add(t9[j] as usize * 176));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words2(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t12[j] as usize * 176));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words2(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t15[j] as usize * 176));
	let t16 = splat(2u32);
	let t17 = words2(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t17[j] as usize * 176));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22 = ceq_r(t19, t21);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t23, 176);
	let t25 = Z2;
	let t26 = ceq_r(t24, t25);
	let t27 = t22 | t26;
	let t28 = live & t27;
	{
		live = live & !t28;
	}
	if any(&live) {
		let t29 = ix_on(live, t6);
		let t30 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t29, 80);
		let t31 = tst_r(t30, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33: R<2>;
			let t34 = bits(&t32);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 8];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i745b9443b69b4f9b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), 0u32);
					t35[j] = t37;
				}
				t33 = regs2(t35);
			} else {
				let t38: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
				let t39: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
				let t40 = cat_w(lo(t38), lo(t39));
				let t41 = splat64(x0b as usize as u64) + t40;
				let t42 = cat_w(lo(t41), hi(t41));
				t33 = iffd1e9306256e7ab(l, lid0, t32, t42, t25);
			}
			let t43 = splat(16u32);
			let t44 = clt_r(t33, t43);
			let mut t45 = Z4;
			let t46 = t32 & t44;
			let t47 = t32 & !t44;
			if any(&t46) {
				let t48 = ix_on(t46, t6);
				let t49 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t48, 80);
				let t50: R<2>;
				let t51 = bits(&t46);
				if t51.count_ones() <= 2 {
					let mut t52 = [0u32; 8];
					let mut t53 = t51;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i745b9443b69b4f9b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), 0u32);
						t52[j] = t54;
					}
					t50 = regs2(t52);
				} else {
					let t55: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
					let t56: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
					let t57 = cat_w(lo(t55), lo(t56));
					let t58 = splat64(x0b as usize as u64) + t57;
					let t59 = cat_w(lo(t58), hi(t58));
					t50 = iffd1e9306256e7ab(l, lid0, t46, t59, t25);
				}
				let t60 = splat(8u32);
				let t61 = t60 * t50;
				let t62 = splat(648u32);
				let t63 = t62 + t61;
				let t64: R<2> = lo(t63);
				let t65 = t49 + cat_w(t64, Z2);
				let t66 = lda_u64(t65, t46);
				t45 = bsl_w(t46, t66, t45);
			}
			{
				let t67 = splat64(0u64);
				t45 = bsl_w(t47, t67, t45);
			}
			x3 = t45;
			let t68 = eq64(x3, splat64(0u64));
			let t69 = t32 & t68;
			{
				live = live & !t69;
			}
			let t70 = t32 & live;
			if any(&t70) {
				let t71 = ix_on(t70, t6);
				let t72 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t71, 80);
				let t73 = t72 + splat64(632u64);
				x4 = lda_u32(t73, t70);
				let t74 = splat(3u32);
				let t75 = words2(t0);
				stj_u32(t70, t74, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t75[j] as usize * 176));
				let t76: R<4>;
				let t77 = bits(&t70);
				if t77.count_ones() <= 2 {
					let t78 = words4(x3);
					let t79 = words2(x4);
					let mut t80 = [0u32; 16];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t78[8 + j] as u64) << 32 | t78[j] as u64, t79[j]);
						let t83: u64 = t82;
						t80[j] = t83 as u32;
						t80[8 + j] = (t83 >> 32) as u32;
					}
					t76 = regs4(t80);
				} else {
					t76 = ib9319917d47ffa77(l, lid0, t70, x3, x4);
				}
				let t84 = words2(t0);
				stj_u64(t70, t76, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t84[j] as usize * 176));
				let t85 = ix_on(t70, t6);
				let t86 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t85, 80);
				let t87: R<4>;
				let t88 = bits(&t70);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 16];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i1b4b2bdb2aa0e9e2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), 0u32);
						let t92: u64 = t91 as u64;
						t89[j] = t92 as u32;
						t89[8 + j] = (t92 >> 32) as u32;
					}
					t87 = regs4(t89);
				} else {
					let t93: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
					let t94: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
					let t95 = cat_w(lo(t93), lo(t94));
					let t96 = splat64(x0b as usize as u64) + t95;
					let t97 = cat_w(lo(t96), hi(t96));
					t87 = i56868b9ceab1296b(l, lid0, t70, t97, 0u32);
				}
				let t98: R<2>;
				let t99 = bits(&t70);
				if t99.count_ones() <= 2 {
					let t100 = words4(t87);
					let t101 = words2(x4);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as i64, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = i6d69a71eb8b38c81(l, lid0, t70, t87, x4);
				}
				let t105 = splat(4u32);
				let t106 = t105 * t98;
				let t107: R<2> = lo(t106);
				let t108 = x3 + cat_w(t107, Z2);
				let t109 = t86 + t108;
				let t110 = lda_u32(t109, t70);
				let t111 = words2(t0);
				stj_u32(t70, t110, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t111[j] as usize * 176));
				let t112 = words2(t0);
				stj_u32(t70, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t112[j] as usize * 176));
				live = live & !t70;
			}
		}
		if any(&live) {
			let t113 = i9ee169acce8a685a(l, lid0, live, x0b, x0i, x1);
			let t114 = !t113;
			let t115 = live & t114;
			if any(&t115) {
				let t116 = ix_on(t115, t0);
				let t117 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t116, 176);
				let t118 = words2(t0);
				stj_u32(t115, t117, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t118[j] as usize * 176));
				live = live & !t115;
			}
			if any(&live) {
				x5 = t25;
				let mut t119 = live;
				loop {
					let t120 = ix_on(t119, t0);
					let t121 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t120, 176);
					let t122 = clt_r(x5, t121);
					let t123 = ix_on(t119, t6);
					let t124 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t123, 80);
					let t125 = clt_r(x5, t124);
					let t126 = t122 & t125;
					let t127 = t119 & t126;
					let mut t128: R<2> = t126;
					if any(&t127) {
						let t129 = ix_on(t127, t6);
						let t130 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t129, 80);
						let t131: R<2> = lo(x5);
						let t132 = t130 + cat_w(t131, Z2);
						let t133 = lda_u8(t132, t127);
						let t134: R<2>;
						let t135 = bits(&t127);
						if t135.count_ones() <= 2 {
							let t136 = words2(x5);
							let mut t137 = [0u32; 8];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = i745b9443b69b4f9b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), t136[j]);
								t137[j] = t139;
							}
							t134 = regs2(t137);
						} else {
							let t140: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
							let t141: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
							let t142 = cat_w(lo(t140), lo(t141));
							let t143 = splat64(x0b as usize as u64) + t142;
							let t144 = cat_w(lo(t143), hi(t143));
							t134 = iffd1e9306256e7ab(l, lid0, t127, t144, x5);
						}
						let t145 = ceq_r(t133, t134);
						t128 = bsl_r(t127, t145, t128);
					}
					t119 = t119 & t128;
					if !any(&t119) { break; }
					let t146 = x5;
					x5 = x5 - t119;
				}
				x6 = 0u32;
				let mut t147 = live;
				loop {
					let mut t148 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
					if (((x6) < (2u32))) {
						let t149 = ix_on(t147, t0);
						let t150 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t149, 176);
						t148 = clt_r(x5, t150);
					}
					t147 = t147 & t148;
					if !any(&t147) { break; }
					let mut t151 = Z2;
					let mut t152 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
					if (((x6) == (1u32))) {
						let t153 = ix_on(t147, t0);
						let t154 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t153, 176);
						let t155 = splat(1u32);
						t152 = ceq_r(t154, t155);
					}
					let t156 = ix_on(t147, t6);
					let t157 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t156, 80);
					let t158 = ne64(t157, splat64(0u64));
					let t159 = t152 & t158;
					let t160 = ix_on(t147, t6);
					let t161 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t160, 80);
					let t162 = cne_r(t161, t16);
					let t163 = t159 & t162;
					let t164 = t147 & t163;
					if any(&t164) {
						let t165 = ix_on(t164, t6);
						let t166 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t165, 80);
						let t167: R<2>;
						let t168 = bits(&t164);
						if t168.count_ones() <= 2 {
							let mut t169 = [0u32; 8];
							let mut t170 = t168;
							while t170 != 0 {
								let j = t170.trailing_zeros() as usize;
								t170 &= t170 - 1;
								let t171 = i745b9443b69b4f9b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), 0u32);
								t169[j] = t171;
							}
							t167 = regs2(t169);
						} else {
							let t172: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
							let t173: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64(x0b as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t167 = iffd1e9306256e7ab(l, lid0, t164, t176, t25);
						}
						let t177: R<4>;
						let t178 = bits(&t164);
						if t178.count_ones() <= 2 {
							let t179 = words4(t166);
							let t180 = words2(t167);
							let mut t181 = [0u32; 16];
							let mut t182 = t178;
							while t182 != 0 {
								let j = t182.trailing_zeros() as usize;
								t182 &= t182 - 1;
								let t183 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t179[8 + j] as u64) << 32 | t179[j] as u64) as usize as *const u8, t180[j]);
								let t184: u64 = t183 as usize as u64;
								t181[j] = t184 as u32;
								t181[8 + j] = (t184 >> 32) as u32;
							}
							t177 = regs4(t181);
						} else {
							t177 = i36d67f34075042e9(l, lid0, t164, t166, t167);
						}
						x7 = t177;
						let t185 = addrs_w(x7, t164);
						let t186 = ne64(x7, splat64(0u64));
						let t187 = t164 & t186;
						if any(&t187) {
							let t188: R<4>;
							let t189 = bits(&t187);
							if t189.count_ones() <= 2 {
								let mut t190 = [0u32; 16];
								let mut t191 = t189;
								while t191 != 0 {
									let j = t191.trailing_zeros() as usize;
									t191 &= t191 - 1;
									let t192 = i1b4b2bdb2aa0e9e2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), 0u32);
									let t193: u64 = t192 as u64;
									t190[j] = t193 as u32;
									t190[8 + j] = (t193 >> 32) as u32;
								}
								t188 = regs4(t190);
							} else {
								let t194: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
								let t195: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
								let t196 = cat_w(lo(t194), lo(t195));
								let t197 = splat64(x0b as usize as u64) + t196;
								let t198 = cat_w(lo(t197), hi(t197));
								t188 = i56868b9ceab1296b(l, lid0, t187, t198, 0u32);
							}
							let t199 = i581794477f5ef7a3(l, lid0, t187, x7, t188);
							let t200 = ix_on(t187, t6);
							let t201 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
							x8_0 = bsl_r(t187, t201, x8_0);
							let t202 = ix_on(t187, t6);
							let t203 = ld_u32((t199.as_ptr() as *const u8).wrapping_add(4) as *const u8, t202, 8);
							x8_4 = bsl_r(t187, t203, x8_4);
							let t204 = splat(5u32);
							let t205 = words2(t0);
							stj_u32(t187, t204, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t205[j] as usize * 176));
							let t206 = x7 + splat64(136u64);
							let t207: [usize; 8] = core::array::from_fn(|j| t185[j].wrapping_add(136u64 as u64 as usize));
							let t208 = ix_on(t187, t6);
							let t209 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t208, 80);
							let t210 = t206 - t209;
							let t211: u64 = 1i64 as u64;
							let t212 = splat(t211 as u32);
							let t213 = splat((t211 >> 32) as u32);
							let (mut t214xl, mut t214xh, mut t214yl, mut t214yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t214xl.as_mut_ptr().add(0), t210[0]); vst1q_u32(t214xh.as_mut_ptr().add(0), t210[2]); vst1q_u32(t214yl.as_mut_ptr().add(0), t212[0]); vst1q_u32(t214yh.as_mut_ptr().add(0), t213[0]);
							vst1q_u32(t214xl.as_mut_ptr().add(4), t210[1]); vst1q_u32(t214xh.as_mut_ptr().add(4), t210[3]); vst1q_u32(t214yl.as_mut_ptr().add(4), t212[1]); vst1q_u32(t214yh.as_mut_ptr().add(4), t213[1]);
							for j in 0..8 { let q = (((t214xh[j] as u64) << 32 | t214xl[j] as u64) as i64).checked_div(((t214yh[j] as u64) << 32 | t214yl[j] as u64) as i64).unwrap_or(0) as u64; t214xl[j] = q as u32; t214xh[j] = (q >> 32) as u32; }
							let t215: R<2> = R([vld1q_u32(t214xl.as_ptr().add(0)), vld1q_u32(t214xl.as_ptr().add(4))]);
							let t216: R<2> = R([vld1q_u32(t214xh.as_ptr().add(0)), vld1q_u32(t214xh.as_ptr().add(4))]);
							let t217 = cat_w(t215, t216);
							let t218: R<2> = lo(t217);
							let t219 = words2(t0);
							stj_u32(t187, t218, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t219[j] as usize * 176));
							let t220 = words2(t0);
							stj_u32(t187, x8_0, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t220[j] as usize * 176));
							let t221 = words2(t0);
							stj_u32(t187, x8_4, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t221[j] as usize * 176));
							live = live & !t187;
						}
					}
					let t222: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t147[r], live[r]), t151[r])));
					if any(&t222) {
						x9 = 0u32;
						let t223: R<2>;
						let t224 = bits(&t222);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 8];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
								let t228 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t227);
								t225[j] = t228;
							}
							t223 = regs2(t225);
						} else {
							t223 = if0d8b5b59f0be40f(l, lid0, t222, t3.as_ptr() as *const u8, 0u32);
						}
						x10 = t223;
						let mut t229 = t222;
						loop {
							let t230 = splat(x9);
							let t231 = clt_r(t230, x10);
							t229 = t229 & t231;
							if !any(&t229) { break; }
							let mut t232 = Z2;
							let t233: R<4>;
							let t234 = bits(&t229);
							if t234.count_ones() <= 2 {
								let mut t235 = [0u32; 16];
								let mut t236 = t234;
								while t236 != 0 {
									let j = t236.trailing_zeros() as usize;
									t236 &= t236 - 1;
									let t237: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t238 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t237, x9);
									let t239: u64 = t238 as usize as u64;
									t235[j] = t239 as u32;
									t235[8 + j] = (t239 >> 32) as u32;
								}
								t233 = regs4(t235);
							} else {
								t233 = ia40b53429d39a233(l, lid0, t229, t3.as_ptr() as *const u8, 0u32, x9);
							}
							x11 = t233;
							let t240 = addrs_w(x11, t229);
							let t241 = x11 + splat64(0u64);
							let t242: [usize; 8] = core::array::from_fn(|j| t240[j].wrapping_add(0u64 as u64 as usize));
							x12 = ldj_u32(|j| (t242[j] as *const u8) as *const u8);
							let t243 = x11 + splat64(4u64);
							let t244: [usize; 8] = core::array::from_fn(|j| t240[j].wrapping_add(4u64 as u64 as usize));
							x13 = ldj_u32(|j| (t244[j] as *const u8) as *const u8);
							let t245: R<2>;
							if ((x6) == (0u32)) {
								let t246 = ceq_r(x13, t16);
								let t247 = ix_on(t229, t0);
								let t248 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t247, 176);
								let t249 = cge_r(x12, t248);
								let t250 = t246 & t249;
								t245 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t250[r])));
							} else {
								let t251 = ceq_r(x13, t25);
								let t252 = ix_on(t229, t0);
								let t253 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t252, 176);
								let t254 = ceq_r(x12, t253);
								let t255 = t251 & t254;
								t245 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t255[r])));
							}
							x14 = tst_r(t245, t245);
							x15 = 0u32;
							let mut t256 = t229;
							loop {
								let t257 = ix_on(t256, t0);
								let t258 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t257, 176);
								let t259 = splat(x15);
								let t260 = clt_r(t259, t258);
								let t261 = t260 & x14;
								t256 = t256 & t261;
								if !any(&t256) { break; }
								let t262: R<2>;
								let t263 = bits(&t256);
								if t263.count_ones() <= 2 {
									let t264 = words4(x11);
									let mut t265 = [0u32; 8];
									let mut t266 = t263;
									while t266 != 0 {
										let j = t266.trailing_zeros() as usize;
										t266 &= t266 - 1;
										let t267 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t264[8 + j] as u64) << 32 | t264[j] as u64) as usize as *const u8, x15);
										t265[j] = t267;
									}
									t262 = regs2(t265);
								} else {
									t262 = ie75e9e4cef5c6720(l, lid0, t256, x11, x15);
								}
								let t268: R<2>;
								let t269 = bits(&t256);
								if t269.count_ones() <= 2 {
									let mut t270 = [0u32; 8];
									let mut t271 = t269;
									while t271 != 0 {
										let j = t271.trailing_zeros() as usize;
										t271 &= t271 - 1;
										let t272 = i745b9443b69b4f9b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), x15);
										t270[j] = t272;
									}
									t268 = regs2(t270);
								} else {
									let t273: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
									let t274: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
									let t275 = cat_w(lo(t273), lo(t274));
									let t276 = splat64(x0b as usize as u64) + t275;
									let t277 = cat_w(lo(t276), hi(t276));
									let t278 = splat(x15);
									t268 = iffd1e9306256e7ab(l, lid0, t256, t277, t278);
								}
								let t279 = ceq_r(t262, t268);
								x14 = bsl_r(t256, t279, x14);
								let t280 = t256 & live;
								let t281 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t282 = !x14;
							let t283 = t229 & t282;
							if any(&t283) {
								t232 = t232 | t283;
							}
							let t284: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t229[r], live[r]), t232[r])));
							if any(&t284) {
								if ((x6) == (0u32)) {
									let t285 = splat(4u32);
									let t286 = words2(t0);
									stj_u32(t284, t285, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t286[j] as usize * 176));
									let t287: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
									let t288: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
									let t289 = cat_w(lo(t287), lo(t288));
									let t290 = splat64(x0b as usize as u64) + t289;
									let t291 = cat_w(lo(t290), hi(t290));
									ia1f8fca3e1703f50(l, lid0, t284, t291, x11);
									live = live & !t284;
								}
								let t292: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t284[r], live[r]), t232[r])));
								if any(&t292) {
									x16 = splat64(2611923443488327891u64);
									x17 = 0u32;
									let mut t293 = t292;
									loop {
										let t294 = ix_on(t293, t0);
										let t295 = ld_u32(x0b.wrapping_add(124u64 as usize) as *const u8, t294, 176);
										let t296 = splat(x17);
										let t297 = clt_r(t296, t295);
										t293 = t293 & t297;
										if !any(&t293) { break; }
										let t298 = ix_on(t293, t6);
										let t299 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t298, 80);
										let t300: R<4>;
										let t301 = bits(&t293);
										if t301.count_ones() <= 2 {
											let mut t302 = [0u32; 16];
											let mut t303 = t301;
											while t303 != 0 {
												let j = t303.trailing_zeros() as usize;
												t303 &= t303 - 1;
												let t304 = i1b4b2bdb2aa0e9e2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(176)), x17);
												let t305: u64 = t304 as u64;
												t302[j] = t305 as u32;
												t302[8 + j] = (t305 >> 32) as u32;
											}
											t300 = regs4(t302);
										} else {
											let t306: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
											let t307: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
											let t308 = cat_w(lo(t306), lo(t307));
											let t309 = splat64(x0b as usize as u64) + t308;
											let t310 = cat_w(lo(t309), hi(t309));
											t300 = i56868b9ceab1296b(l, lid0, t293, t310, x17);
										}
										let t311: R<4>;
										let t312 = bits(&t293);
										if t312.count_ones() <= 2 {
											let t313 = words4(t299);
											let t314 = words4(x16);
											let t315 = words4(t300);
											let mut t316 = [0u32; 16];
											let mut t317 = t312;
											while t317 != 0 {
												let j = t317.trailing_zeros() as usize;
												t317 &= t317 - 1;
												let t318 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t313[8 + j] as u64) << 32 | t313[j] as u64) as usize as *const u8, 0u32, (t314[8 + j] as u64) << 32 | t314[j] as u64, (t315[8 + j] as u64) << 32 | t315[j] as u64);
												let t319: u64 = t318;
												t316[j] = t319 as u32;
												t316[8 + j] = (t319 >> 32) as u32;
											}
											t311 = regs4(t316);
										} else {
											t311 = icc0936314fd6ce59(l, lid0, t293, t299, 0u32, x16, t300);
										}
										x16 = bsl_w(t293, t311, x16);
										let t320 = t293 & live;
										let t321 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t322 = ix_on(t292, t6);
									let t323 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t322, 80);
									let t324: R<4>;
									let t325 = bits(&t292);
									if t325.count_ones() <= 2 {
										let t326 = words4(t323);
										let t327 = words4(x16);
										let mut t328 = [0u32; 16];
										let mut t329 = t325;
										while t329 != 0 {
											let j = t329.trailing_zeros() as usize;
											t329 &= t329 - 1;
											let t330 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t326[8 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, 0u32, x9, (t327[8 + j] as u64) << 32 | t327[j] as u64);
											let t331: u64 = t330;
											t328[j] = t331 as u32;
											t328[8 + j] = (t331 >> 32) as u32;
										}
										t324 = regs4(t328);
									} else {
										t324 = i121ee0d20bc50bf1(l, lid0, t292, t323, 0u32, x9, x16);
									}
									x18 = t324;
									let t332 = splat(1u32);
									let t333 = words2(t0);
									stj_u32(t292, t332, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t333[j] as usize * 176));
									let t334 = splat(x9);
									let t335 = words2(t0);
									stj_u32(t292, t334, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t335[j] as usize * 176));
									let t336 = shr64(x18, 32u64 as u32);
									let t337: R<2> = lo(t336);
									let t338 = words2(t0);
									stj_u32(t292, t337, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t338[j] as usize * 176));
									let t339 = ix_on(t292, t0);
									let t340 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t339, 176);
									let t341: R<2> = lo(x18);
									let t342 = t340 + t341;
									let t343 = words2(t0);
									stj_u32(t292, t342, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t343[j] as usize * 176));
									live = live & !t292;
								}
							}
							let t344 = t229 & live;
							let t345 = x9;
							x9 = x9.wrapping_add(1u32);
							t229 = t229 & live;
						}
					}
					let t346 = t147 & live;
					let t347 = x6;
					x6 = x6.wrapping_add(1u32);
					t147 = t147 & live;
				}
				if any(&live) {
					let t348 = ceq_r(x5, t25);
					let t349 = live & t348;
					{
						live = live & !t349;
					}
					if any(&live) {
						let t350 = ix_on(live, t6);
						x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t350, 80);
						let t351 = ix_on(live, t6);
						x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t351, 80);
						let mut t352 = live;
						loop {
							let t353 = clt_r(x19, x20);
							t352 = t352 & t353;
							if !any(&t352) { break; }
							let t354 = x19 + x20;
							x21 = R(core::array::from_fn(|r| vshlq_u32(t354[r], vdupq_n_s32(-1))));
							let t355: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(176))));
							let t356: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(176))));
							let t357 = cat_w(lo(t355), lo(t356));
							let t358 = splat64(x0b as usize as u64) + t357;
							let t359 = cat_w(lo(t358), hi(t358));
							let t360 = i6ff17b989f33508a(l, lid0, t352, t359, t3.as_ptr() as *const u8, 0u32, x21, x5);
							let t361 = splat(0i32 as u32);
							let t362: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t360[r]), vreinterpretq_s32_u32(t361[r]))));
							let t363 = t352 & t362;
							{
								let t364 = splat(1u32);
								let t365 = x21 + t364;
								x19 = bsl_r(t363, t365, x19);
							}
							let t366 = t352 & !t362;
							{
								x20 = bsl_r(t366, x21, x20);
							}
						}
						let t367 = words2(t0);
						stj_u32(live, t25, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t367[j] as usize * 176));
						let t368 = words2(t0);
						stj_u32(live, x5, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t368[j] as usize * 176));
						let t369 = words2(t0);
						stj_u32(live, x19, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t369[j] as usize * 176));
					}
				}
			}
		}
	}
}

/// `delta_key_slot`.
#[inline]
pub(super) unsafe fn i0564154e4e0dd4d3(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `consolidate_header_items_n`.
#[inline]
pub(super) unsafe fn i0585a0490821cf16(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i05d8562f3c727123(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie952ef4b7529861b(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `merge_place_items_n`.
pub(super) unsafe fn i05e206807addc872(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `enc_join`.
pub(super) unsafe fn i05eb755678f46d75(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 88];
	let mut x3: *const u8 = core::ptr::null();
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: i64 = 0;
	let mut x10: i64 = 0;
	let mut x13: u32 = 0;
	let mut x11_0: u64 = 0;
	let mut x12_0: u64 = 0;
	let mut x11_8: i64 = 0;
	let mut x12_8: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = a0;
	((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(9223372036854775807i64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((-9223372036854775807i64).wrapping_sub(1i64));
	((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	let t0 = i2cd832293d347ab1(l, lid0, live);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t1 = i49603c8a2b0ca8f2(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(a1);
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6.wrapping_mul(128u32) < a1) { break; }
		x7 = a2.wrapping_add(x6.wrapping_mul(a3));
		x8 = i5448c2ef59dd0f74(l, lid0, live, 128u32, a1.wrapping_sub(x6.wrapping_mul(128u32)));
		x9 = (x3.wrapping_add((x7 as u64) as usize) as *const i64).read_unaligned();
		x10 = (x3.wrapping_add((x7.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		x11_0 = (x3.wrapping_add((x7.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned();
		x11_8 = (x3.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned();
		x12_0 = (x3.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
		x12_8 = (x3.wrapping_add((x7.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned();
		x13 = (x3.wrapping_add((x7.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
		(x3.wrapping_add((x7.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
		(x3.wrapping_add((x7.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		let t2: i64;
		if ((x9) < (((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned())) {
			t2 = x9;
		} else {
			t2 = ((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(t2);
		let t3: i64;
		if ((x10) > (((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned())) {
			t3 = x10;
		} else {
			t3 = ((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(t3);
		let t4: i64;
		if ((x9) > (((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned())) {
			t4 = x9;
		} else {
			t4 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(t4);
		let mut t5 = [0u8; 16];
		(t5.as_mut_ptr().add(0) as *mut u64).write_unaligned(x11_0);
		(t5.as_mut_ptr().add(8) as *mut i64).write_unaligned(x11_8);
		let t6 = icd06b74128c6fbb7(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(40usize), t5.as_ptr());
		if any(&live) { core::ptr::copy(t6.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
		let mut t7 = [0u8; 16];
		(t7.as_mut_ptr().add(0) as *mut u64).write_unaligned(x12_0);
		(t7.as_mut_ptr().add(8) as *mut i64).write_unaligned(x12_8);
		let t8 = i6ace19d42906bf5d(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(56usize), t7.as_ptr());
		if any(&live) { core::ptr::copy(t8.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
		((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned().wrapping_add(x13 & 65535u32));
		let t9 = i5dff316fc1db7073(l, lid0, live, (x10 as u64).wrapping_sub(x9 as u64));
		((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add((x8 as u64).wrapping_mul(t9 as u64)));
		let mut t10: bool = x5;
		if !t10 {
			t10 = x13.wrapping_shr(16u32 as u32) != 0u32;
		}
		x5 = t10;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12: i64;
	if ((a1) == (0u32)) {
		t12 = 0i64;
	} else {
		t12 = id529a1d8985e3545(l, lid0, live, x0, x1, 0u32);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(t12);
	let t13: i64;
	if ((a1) == (0u32)) {
		t13 = 0i64;
	} else {
		let t14 = id529a1d8985e3545(l, lid0, live, x0, x1, a1.wrapping_sub(1u32));
		t13 = ibd7d757c3beef502(l, lid0, live, ((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned(), t14, a1);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(t13);
	(x3.wrapping_add((x2 as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(56u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(64u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(72u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(80u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const i64).read_unaligned());
	let t15: u32;
	if x5 {
		t15 = 1u32;
	} else {
		t15 = 0u32;
	}
	(x3.wrapping_add((x2.wrapping_add(88u32) as u64) as usize) as *mut u32).write_unaligned(t15);
}

/// `due_to_merge`.
pub(super) unsafe fn i068e497978ae1f36(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = if760e5411abc21d8(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = i73e42819266dde6d(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i06ea902436709e22(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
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
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ibaef8ffa532c78a1(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `semi_row`.
pub(super) unsafe fn i06f2101b14ace3f1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<2>, x4: &mut R<2>) -> R<2> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z2; 4];
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i53473e6930dfeb65(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = ie0aca342e0e9e438(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i3a6737fe9119ad83(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i3a6737fe9119ad83(l, lid0, live, t4, t5, x3);
	let t6 = !x9;
	let t7 = x8 & t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = if08e35f1cfba5c48(l, lid0, t8, t11, t12, x3, t13);
			let t15 = ib18deb1e41de201e(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r])));
			let t17 = splat((x7 as i32) as u32);
			t10 = cne_r(t16, t17);
		}
		let mut t18 = Z2;
		let t19 = t8 & t10;
		let t20 = t8 & !t10;
		{
			let t21 = splat((-1i32) as u32);
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = bsl_r(t20, t22, t18);
		}
		res = bsl_r(t8, t18, res);
		live = live & !t8;
	}
	if any(&live) {
		let t23 = !x8;
		let t24 = x9 & t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = if08e35f1cfba5c48(l, lid0, t25, t28, t29, x3, t30);
				let t32 = ib18deb1e41de201e(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
				let t34 = splat((x7 as i32) as u32);
				t27 = cne_r(t33, t34);
			}
			let mut t35 = Z2;
			let t36 = t25 & t27;
			let t37 = t25 & !t27;
			{
				let t38 = splat(1i32 as u32);
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = live & !t25;
		}
		if any(&live) {
			let t40 = !x8;
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42 = t40 | t41;
			let t43 = live & t42;
			{
				let t44 = splat(0i32 as u32);
				res = bsl_r(t43, t44, res);
				live = live & !t43;
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = if08e35f1cfba5c48(l, lid0, live, t46, t47, x3, t48);
				x11 = ib18deb1e41de201e(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = ib18deb1e41de201e(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
				let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r])));
				let t51 = ceq_r(t49, t50);
				let t52 = live & t51;
				{
					let t53 = splat(0i32 as u32);
					res = bsl_r(t52, t53, res);
					live = live & !t52;
				}
				if any(&live) {
					let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
					let t55 = splat((x7 as i32) as u32);
					let t56 = cne_r(t54, t55);
					let mut t57 = Z2;
					let t58 = live & t56;
					let t59 = live & !t56;
					{
						let t60 = splat(1i32 as u32);
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = bsl_r(t59, t61, t57);
					}
					res = bsl_r(live, t57, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i07563fa947a53de0(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `atoms_word`.
#[inline]
pub(super) unsafe fn i0770a6795668aa05(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
pub(super) unsafe fn i07894f43a3499c32(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let mut t2: u32 = 0;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `consolidate_seal_inner`.
pub(super) unsafe fn i07b6887859aa7417(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i967e50dd4d3dab34(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 1i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i6e6ec539398cf4ef(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i4e17779b8e3251a5(l, lid0, live, t11.as_ptr(), x13);
		}
		let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i3932f4846cef01c9(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16);
		let t17 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `enc_field_bits`.
pub(super) unsafe fn i07bd4dba42bff4f4(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `replace_rows_header_inner`.
pub(super) unsafe fn i08297e06bc79c72f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13: *const u8 = t12.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			i45fa684c90fd0cc6(l, lid0, live, t11, t13);
			let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

