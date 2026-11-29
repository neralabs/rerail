//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_stats_items_inner`.
pub(super) unsafe fn i989d806a8942bd8a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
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
							let t22 = i1d7f7e9c74177ae7(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i1d7f7e9c74177ae7(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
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

/// `sk_varint`.
pub(super) unsafe fn i98c6d415438699b0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	't1: loop {
		if !(x2 < 64u32) { break; }
		x3 = i3e4ad8d6b67ffdc0(l, lid0, live, x0b, x0i);
		let t2 = splat(127u32);
		let t3 = x3 & t2;
		let t4: R<2> = lo(t3);
		let t5 = shl64(cat_w(t4, Z2), (x2 as u64) as u32);
		x1 = x1 | t5;
		let t6 = splat(128u32);
		let t7 = x3 & t6;
		let t8 = Z2;
		let t9 = ceq_r(t7, t8);
		let t10 = t9 & live;
		if any(&t10) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	let t11 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t12 = iota(x0i);
	let t13 = words2(t12);
	stj_u8(live, t11, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t13[j] as usize * 24));
	res = t0;
	return res;
}

/// `phase_ixmarks`.
pub(super) unsafe fn i98fea18c9e2fadc5(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0).unwrap_or(0);
	x6 = x4.checked_rem(a0).unwrap_or(0);
	x7 = i3e218a46fd516bc2(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = id89867702cc00b69(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	x9 = (a1.wrapping_add((a2.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u64).read_unaligned();
	let t1 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	x10 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul((x9 as u32) & a3.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	x11 = (x9.wrapping_shr(32u64 as u32) as u32) & (!1u32);
	x12 = x6;
	't2: loop {
		let mut t3: bool = x12 > x10;
		if t3 {
			t3 = x12.wrapping_add(8u32) > x6;
		}
		if !t3 { break; }
		't4: {
			x13 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a0).wrapping_add(x12).wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
			if ((((((((a1.wrapping_add((((a2).wrapping_add((8u32).wrapping_mul(x13))) as u64) as usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32)) & (!(1u32)))) != (x11)) {
				break 't4;
			}
			let t5: u32 = (x2.wrapping_add(4usize).wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t6 = ic738bcdfe7748d31(l, lid0, splat(u32::MAX), x0, a4, x13.checked_rem(a0).unwrap_or(0), x8.checked_rem(a0).unwrap_or(0), x2.wrapping_add(24usize).wrapping_add((x5 as u64).wrapping_mul(32u64) as usize), t5);
			if any(&t6) {
				let t7: R<2>;
				let t8 = bits(&t6);
				if t8.count_ones() <= 2 {
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(48u32), 4u32);
						t9[j] = t11;
					}
					t7 = regs2(t9);
				} else {
					let t12 = ie0ed307f4b175115(l, lid0, t6, x0, x7.wrapping_add(48u32), 4u32);
					t7 = splat(t12);
				}
				let t13 = splat(4u32.wrapping_mul(x6));
				let t14 = t7 + t13;
				let t15 = ix_on(t6, t14);
				let t16 = ld_u32(x0 as *const u8, t15, 1);
				let t17 = splat(1u32);
				let t18 = t16 | t17;
				let t19 = words2(t14);
				stj_u32(t6, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
			}
			break 't2;
		}
		let t20 = x12;
		x12 = x12.wrapping_sub(1u32);
	}
}

/// `square_map_items_n`.
#[inline]
pub(super) unsafe fn i9914edf5b12eebbf(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `clif_t_mask`.
#[inline]
pub(super) unsafe fn i994290b359c24673(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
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

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i9996e38d7b608f9f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i38c0e33d6ec6cb7e(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = splat64(x1 as usize as u64);
	let t3 = splat(x2);
	res = i82fb0a6a0a57f8c2(l, lid0, live, t1, t2, t3, t0);
	return res;
}

/// `intern_scan_inner`.
pub(super) unsafe fn i99d6f9f659f152ac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x51, mut x52, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [Z2; 31];
	let mut x30 = Z4;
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
	let t15 = i0929cb23e772b456(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = ifcad5b58eb78c146(l, lid0, splat(u32::MAX), t16);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = iota(0u32);
	let t19 = ld_u64((t15.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t18, 168);
	x18 = ie49802bce6f98b47(l, lid0, t19);
	let t20 = ld_u64((t15.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t18, 168);
	let t21 = splat(1u32);
	let t22 = x18 - t21;
	let t23 = ibef4860cc9073cb2(l, lid0, splat(u32::MAX), t20, t22);
	let t24 = id5848830e09731fe(l, lid0, splat(u32::MAX), t23.as_ptr() as *const u8, 0u32);
	let t25 = i207dffef75481bb0(l, lid0, splat(u32::MAX), t17.as_ptr(), t23.as_ptr() as *const u8, 0u32, t24);
	let t26 = splat(4294967295u32);
	let t27 = ceq_r(t25, t26);
	let mut t28 = Z2;
	let t29 = !t27;
	{
		t28 = bsl_r(t27, x18, t28);
	}
	{
		let t30 = Z2;
		t28 = bsl_r(t29, t30, t28);
	}
	x20 = t28;
	let t31 = splat(2u32);
	let t32 = x20 + t31;
	let t33 = i1535c0e19d3e7517(l, lid0, splat(u32::MAX), x17);
	let t34 = splat(2u32.wrapping_mul(t33));
	x21 = t32 + t34;
	x22 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x23 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x24 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t35 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x25 = t35.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x26 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t36 = live;
	loop {
		let t37 = splat(x27);
		let t38 = clt_r(t37, x21);
		t36 = t36 & t38;
		if !any(&t36) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x29_28 = t26;
		let t39 = iota(x28);
		let t40 = clt_r(t39, x21);
		let t41 = t36 & t40;
		if any(&t41) {
			let t42: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(168))));
			let t43: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(168))));
			let t44 = cat_w(lo(t42), lo(t43));
			let t45 = splat64((t15.as_ptr() as *const u8) as usize as u64) + t44;
			let t46 = cat_w(lo(t45), hi(t45));
			let t47 = i8d745efe24a7968d(l, lid0, t41, t46, x17, x20, t39);
			let t48 = ix_on(t41, t18);
			let t49 = ld_u32((t47.as_ptr() as *const u8) as *const u8, t48, 32);
			x29_0 = bsl_r(t41, t49, x29_0);
			let t50 = ix_on(t41, t18);
			let t51 = ld_u32((t47.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 32);
			x29_4 = bsl_r(t41, t51, x29_4);
			let t52 = ix_on(t41, t18);
			let t53 = ld_u32((t47.as_ptr() as *const u8).wrapping_add(8) as *const u8, t52, 32);
			x29_8 = bsl_r(t41, t53, x29_8);
			let t54 = ix_on(t41, t18);
			let t55 = ld_u32((t47.as_ptr() as *const u8).wrapping_add(12) as *const u8, t54, 32);
			x29_12 = bsl_r(t41, t55, x29_12);
			let t56 = ix_on(t41, t18);
			let t57 = ld_u32((t47.as_ptr() as *const u8).wrapping_add(16) as *const u8, t56, 32);
			x29_16 = bsl_r(t41, t57, x29_16);
			let t58 = ix_on(t41, t18);
			let t59 = ld_u32((t47.as_ptr() as *const u8).wrapping_add(20) as *const u8, t58, 32);
			x29_20 = bsl_r(t41, t59, x29_20);
			let t60 = ix_on(t41, t18);
			let t61 = ld_u8((t47.as_ptr() as *const u8).wrapping_add(24) as *const u8, t60, 32);
			let t62 = tst_r(t61, t61);
			x29_24 = bsl_r(t41, t62, x29_24);
			let t63 = ix_on(t41, t18);
			let t64 = ld_u8((t47.as_ptr() as *const u8).wrapping_add(25) as *const u8, t63, 32);
			let t65 = tst_r(t64, t64);
			x29_25 = bsl_r(t41, t65, x29_25);
			let t66 = ix_on(t41, t18);
			let t67 = ld_u16((t47.as_ptr() as *const u8).wrapping_add(26) as *const u8, t66, 32);
			x29_26 = bsl_r(t41, t67, x29_26);
			let t68 = ix_on(t41, t18);
			let t69 = ld_u32((t47.as_ptr() as *const u8).wrapping_add(28) as *const u8, t68, 32);
			x29_28 = bsl_r(t41, t69, x29_28);
		}
		let mut t70 = Z4;
		let t71 = t36 & x29_24;
		let t72 = t36 & !x29_24;
		if any(&t71) {
			let mut t73 = [[0u8; 32]; 8];
			let t74 = words2(x29_0);
			let t75 = words2(x29_4);
			let t76 = words2(x29_8);
			let t77 = words2(x29_12);
			let t78 = words2(x29_16);
			let t79 = words2(x29_20);
			let t80 = words2(x29_24);
			let t81 = words2(x29_25);
			let t82 = words2(x29_26);
			let t83 = words2(x29_28);
			for j in 0..8 { (t73[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t74[j]); (t73[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t75[j]); (t73[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t76[j]); (t73[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t77[j]); (t73[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t78[j]); (t73[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t79[j]); (t73[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t80[j] != 0); (t73[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t81[j] != 0); (t73[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t82[j] as u16); (t73[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t83[j]); }
			let t84: R<4>;
			let t85 = bits(&t71);
			if t85.count_ones() <= 2 {
				let mut t86 = [0u32; 16];
				let mut t87 = t85;
				while t87 != 0 {
					let j = t87.trailing_zeros() as usize;
					t87 &= t87 - 1;
					let t88: *const u8 = ((t73.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t89 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t88);
					t86[j] = vgetq_lane_u32::<0>(t89[0]);
					t86[8 + j] = vgetq_lane_u32::<0>(t89[2]);
				}
				t84 = regs4(t86);
			} else {
				t84 = i92e04dbaf0be5e16(l, lid0, t71, t73.as_ptr() as *const u8, 0u32);
			}
			t70 = bsl_w(t71, t84, t70);
		}
		{
			let t90 = splat64(0u64);
			t70 = bsl_w(t72, t90, t70);
		}
		x30 = t70;
		let mut t91 = Z2;
		let t92 = t36 & x29_24;
		let t93 = t36 & !x29_24;
		if any(&t92) {
			let mut t94 = [[0u8; 32]; 8];
			let t95 = words2(x29_0);
			let t96 = words2(x29_4);
			let t97 = words2(x29_8);
			let t98 = words2(x29_12);
			let t99 = words2(x29_16);
			let t100 = words2(x29_20);
			let t101 = words2(x29_24);
			let t102 = words2(x29_25);
			let t103 = words2(x29_26);
			let t104 = words2(x29_28);
			for j in 0..8 { (t94[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t95[j]); (t94[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t96[j]); (t94[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t97[j]); (t94[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t98[j]); (t94[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t99[j]); (t94[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t100[j]); (t94[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t101[j] != 0); (t94[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t102[j] != 0); (t94[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t103[j] as u16); (t94[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t104[j]); }
			let t105: R<2>;
			let t106 = bits(&t92);
			if t106.count_ones() <= 2 {
				let t107 = words4(x30);
				let mut t108 = [0u32; 8];
				let mut t109 = t106;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110: *const u8 = ((t94.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t111 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t17.as_ptr(), t110, (t107[8 + j] as u64) << 32 | t107[j] as u64);
					t108[j] = vgetq_lane_u32::<0>(t111[0]);
				}
				t105 = regs2(t108);
			} else {
				t105 = i0fe92a222daf68b8(l, lid0, t92, t17.as_ptr(), t94.as_ptr() as *const u8, 0u32, x30);
			}
			t91 = bsl_r(t92, t105, t91);
		}
		{
			t91 = bsl_r(t93, t26, t91);
		}
		x31 = t91;
		let t112 = x29_24 & x29_25;
		let t113 = ceq_r(x31, t26);
		x32 = t112 & t113;
		let mut t114 = Z2;
		let t115 = t36 & x32;
		let t116 = t36 & !x32;
		{
			t114 = bsl_r(t115, t39, t114);
		}
		{
			t114 = bsl_r(t116, t26, t114);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t117 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t118 = 2u32 as usize;
			stj_u32(t36, t114, |j| t117.add(j * t118) as *mut u8);
		} else {
			let t119: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t120 = words2(t119);
			stj_u32(t36, t114, |j| (arg8_x7 as *mut u32).add(t120[j] as usize) as *mut u8);
		}
		let t121: R<2> = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t122 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t123 = 2u32 as usize;
			stj_u32(t36, t121, |j| t122.add(j * t123) as *mut u8);
		} else {
			let t124: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t125 = words2(t124);
			stj_u32(t36, t121, |j| (arg8_x7 as *mut u32).add(t125[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t36);
		x33 = t26;
		x34 = 0u32;
		let mut t126 = t36;
		loop {
			let t127 = iota(x9);
			let t128 = splat(x34);
			let t129 = cgt_r(t127, t128);
			let t130 = x32 & t129;
			let t131 = ceq_r(x33, t26);
			let t132 = t130 & t131;
			t126 = t126 & t132;
			if !any(&t126) { break; }
			let mut t133 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t134: R<2> = lo(x30);
				let t135 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x34).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t133 = ceq_r(t135, t134);
			}
			let t136 = t126 & t133;
			let mut t137: R<2> = t133;
			if any(&t136) {
				let t138: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t139: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(168))));
				let t140: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(168))));
				let t141 = cat_w(lo(t139), lo(t140));
				let t142 = splat64((t15.as_ptr() as *const u8) as usize as u64) + t141;
				let t143 = cat_w(lo(t142), hi(t142));
				let t144 = splat(t138);
				let t145 = i8d745efe24a7968d(l, lid0, t136, t143, x17, x20, t144);
				let mut t146 = [[0u8; 32]; 8];
				let t147 = words2(x29_0);
				let t148 = words2(x29_4);
				let t149 = words2(x29_8);
				let t150 = words2(x29_12);
				let t151 = words2(x29_16);
				let t152 = words2(x29_20);
				let t153 = words2(x29_24);
				let t154 = words2(x29_25);
				let t155 = words2(x29_26);
				let t156 = words2(x29_28);
				for j in 0..8 { (t146[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t147[j]); (t146[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t148[j]); (t146[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t149[j]); (t146[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t150[j]); (t146[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t151[j]); (t146[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t152[j]); (t146[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t153[j] != 0); (t146[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t154[j] != 0); (t146[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t155[j] as u16); (t146[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t156[j]); }
				let t157: R<2>;
				let t158 = bits(&t136);
				if t158.count_ones() <= 2 {
					let mut t159 = [0u32; 8];
					let mut t160 = t158;
					while t160 != 0 {
						let j = t160.trailing_zeros() as usize;
						t160 &= t160 - 1;
						let t161: *const u8 = ((t145.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t162: *const u8 = ((t146.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t163 = ic8393712a0f7cce7(l, lid0, splat(u32::MAX), t161, t162);
						t159[j] = if t163 { u32::MAX } else { 0 };
					}
					t157 = regs2(t159);
				} else {
					t157 = i0ade756fd28cff23(l, lid0, t136, t145.as_ptr() as *const u8, 0u32, t146.as_ptr() as *const u8, 0u32);
				}
				t137 = bsl_r(t136, t157, t137);
			}
			let t164 = t126 & t137;
			{
				let t165 = splat(x34);
				x33 = bsl_r(t164, t165, x33);
			}
			let t166 = t126 & live;
			let t167 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		let t168 = ceq_r(x33, t26);
		x35 = x32 & t168;
		let mut t169 = Z2;
		let t170 = t36 & x35;
		let t171 = t36 & !x35;
		if any(&t170) {
			let mut t172 = [[0u8; 32]; 8];
			let t173 = words2(x29_0);
			let t174 = words2(x29_4);
			let t175 = words2(x29_8);
			let t176 = words2(x29_12);
			let t177 = words2(x29_16);
			let t178 = words2(x29_20);
			let t179 = words2(x29_24);
			let t180 = words2(x29_25);
			let t181 = words2(x29_26);
			let t182 = words2(x29_28);
			for j in 0..8 { (t172[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t173[j]); (t172[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t174[j]); (t172[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t175[j]); (t172[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t176[j]); (t172[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t177[j]); (t172[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t178[j]); (t172[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t179[j] != 0); (t172[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t180[j] != 0); (t172[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t181[j] as u16); (t172[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t182[j]); }
			let t183: R<2>;
			let t184 = bits(&t170);
			if t184.count_ones() <= 2 {
				let mut t185 = [0u32; 8];
				let mut t186 = t184;
				while t186 != 0 {
					let j = t186.trailing_zeros() as usize;
					t186 &= t186 - 1;
					let t187: *const u8 = ((t172.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t188 = if07a14d06792504b(l, lid0, t187);
					t185[j] = vgetq_lane_u32::<0>(t188[0]);
				}
				t183 = regs2(t185);
			} else {
				t183 = i7290521960c4fbd7(l, lid0, t170, t172.as_ptr() as *const u8, 0u32);
			}
			t169 = bsl_r(t170, t183, t169);
		}
		{
			let t189 = Z2;
			t169 = bsl_r(t171, t189, t169);
		}
		x36 = t169;
		let mut t190 = Z2;
		let t191 = t36 & x35;
		let t192 = t36 & !x35;
		{
			t190 = bsl_r(t191, t21, t190);
		}
		{
			let t193 = Z2;
			t190 = bsl_r(t192, t193, t190);
		}
		let t194 = i0f499d605d2cc203(l, lid0, t36, t190, x9, x10, arg8);
		let t195 = ix_on(t36, t18);
		x37_0 = ld_u32((t194.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196 = i0f499d605d2cc203(l, lid0, t36, x36, x9, x10, arg8);
		let t197 = ix_on(t36, t18);
		x38_0 = ld_u32((t196.as_ptr() as *const u8) as *const u8, t197, 8);
		let t198: R<2>;
		let t199 = bits(&t36);
		if t199.count_ones() <= 2 {
			let mut t200 = [0u32; 8];
			let mut t201 = t199;
			while t201 != 0 {
				let j = t201.trailing_zeros() as usize;
				t201 &= t201 - 1;
				let t202 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t200[j] = t202;
			}
			t198 = regs2(t200);
		} else {
			let t203 = i0770a6795668aa05(l, lid0, t36, t17.as_ptr(), 32u32);
			t198 = splat(t203);
		}
		x39 = t198;
		let t204: R<2>;
		let t205 = bits(&t36);
		if t205.count_ones() <= 2 {
			let mut t206 = [0u32; 8];
			let mut t207 = t205;
			while t207 != 0 {
				let j = t207.trailing_zeros() as usize;
				t207 &= t207 - 1;
				let t208 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t206[j] = t208;
			}
			t204 = regs2(t206);
		} else {
			let t209 = i0770a6795668aa05(l, lid0, t36, t17.as_ptr(), 40u32);
			t204 = splat(t209);
		}
		x40 = t204;
		let t210: R<2>;
		let t211 = bits(&t36);
		if t211.count_ones() <= 2 {
			let mut t212 = [0u32; 8];
			let mut t213 = t211;
			while t213 != 0 {
				let j = t213.trailing_zeros() as usize;
				t213 &= t213 - 1;
				let t214 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t212[j] = t214;
			}
			t210 = regs2(t212);
		} else {
			let t215 = i0770a6795668aa05(l, lid0, t36, t17.as_ptr(), 56u32);
			t210 = splat(t215);
		}
		x41 = t210;
		let t216 = x39 + x37_0;
		let t217 = splat(x23);
		let t218 = clt_r(t216, t217);
		let t219 = x35 & t218;
		let t220 = x40 + x38_0;
		let t221 = t220 + x36;
		let t222 = splat(x24);
		let t223 = cle_r(t221, t222);
		let t224 = t219 & t223;
		let t225 = x41 + x37_0;
		let t226 = splat(x25);
		let t227 = clt_r(t225, t226);
		x42 = t224 & t227;
		x43 = t26;
		let t228 = t36 & x42;
		if any(&t228) {
			let t229: R<2>;
			let t230 = bits(&t228);
			if t230.count_ones() <= 2 {
				let mut t231 = [0u32; 8];
				let mut t232 = t230;
				while t232 != 0 {
					let j = t232.trailing_zeros() as usize;
					t232 &= t232 - 1;
					let t233 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t231[j] = t233;
				}
				t229 = regs2(t231);
			} else {
				let t234 = ib161abb0e61ee47a(l, lid0, t228, t17.as_ptr(), 88u32, 1u32);
				t229 = splat(t234);
			}
			let t235 = t229 + x40;
			x44 = t235 + x38_0;
			x45 = x29_8;
			let mut t236 = t228;
			loop {
				let mut t237 = [[0u8; 32]; 8];
				let t238 = words2(x29_0);
				let t239 = words2(x29_4);
				let t240 = words2(x29_8);
				let t241 = words2(x29_12);
				let t242 = words2(x29_16);
				let t243 = words2(x29_20);
				let t244 = words2(x29_24);
				let t245 = words2(x29_25);
				let t246 = words2(x29_26);
				let t247 = words2(x29_28);
				for j in 0..8 { (t237[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t238[j]); (t237[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t239[j]); (t237[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t240[j]); (t237[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t241[j]); (t237[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t242[j]); (t237[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t243[j]); (t237[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t244[j] != 0); (t237[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t245[j] != 0); (t237[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t246[j] as u16); (t237[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t247[j]); }
				let t248 = t237.as_ptr() as *const u8;
				let t249 = i65d3f2a85b7d1d24(l, lid0, t236, t248, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t236, t249, x47);
				let t250 = Z2;
				let t251 = cne_r(t249, t250);
				let t252 = cne_r(x47, t26);
				let t253 = t251 & t252;
				t236 = t236 & t253;
				if !any(&t236) { break; }
				x48 = 0u32;
				let mut t254 = t236;
				loop {
					let t255 = splat(x48);
					let t256 = clt_r(t255, x47);
					t254 = t254 & t256;
					if !any(&t254) { break; }
					let t257: R<2> = R(core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x48) & 31) as i32)))));
					let t258: R<2> = R(core::array::from_fn(|r| vandq_u32(t257[r], vdupq_n_u32(255))));
					let t259 = x44;
					x44 = x44 - t254;
					let t260 = words2(t259);
					stj_u8(t254, t258, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t260[j] as usize * 1));
					let t261 = t254 & live;
					let t262 = x48;
					x48 = x48.wrapping_add(1u32);
				}
			}
			let t263 = x40 + x38_0;
			let t264 = t263 + x36;
			let t265: R<2>;
			let t266 = bits(&t228);
			if t266.count_ones() <= 2 {
				let mut t267 = [0u32; 8];
				let mut t268 = t266;
				while t268 != 0 {
					let j = t268.trailing_zeros() as usize;
					t268 &= t268 - 1;
					let t269 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t267[j] = t269;
				}
				t265 = regs2(t267);
			} else {
				let t270 = ib161abb0e61ee47a(l, lid0, t228, t17.as_ptr(), 64u32, 8u32);
				t265 = splat(t270);
			}
			let t271 = x39 + x37_0;
			let t272 = splat(8u32);
			let t273 = t272 * t271;
			let t274 = t265 + t273;
			let t275 = cat_w(lo(t264), Z2);
			let t276 = words2(t274);
			stj_u64(t228, t275, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t276[j] as usize * 1));
			let t277: R<2>;
			let t278 = bits(&t228);
			if t278.count_ones() <= 2 {
				let mut t279 = [0u32; 8];
				let mut t280 = t278;
				while t280 != 0 {
					let j = t280.trailing_zeros() as usize;
					t280 &= t280 - 1;
					let t281 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t279[j] = t281;
				}
				t277 = regs2(t279);
			} else {
				let t282 = ib161abb0e61ee47a(l, lid0, t228, t17.as_ptr(), 72u32, 8u32);
				t277 = splat(t282);
			}
			let t283 = x39 + x37_0;
			let t284 = t272 * t283;
			let t285 = t277 + t284;
			let t286 = words2(t285);
			stj_u64(t228, x30, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t286[j] as usize * 1));
			let t287 = splat(x22);
			let t288 = t287 + x39;
			let t289 = t288 + x37_0;
			x43 = bsl_r(t228, t289, x43);
		}
		let t290 = (x26 as *mut u32).add(x9 as usize);
		if all(&t36) {
			vst1q_u32(t290.add(0), x43[0]);
			vst1q_u32(t290.add(4), x43[1]);
		} else {
			stj_u32(t36, x43, |j| t290.add(j) as *mut u8);
		}
		let mut t291 = Z2;
		let t292 = t36 & x42;
		let t293 = t36 & !x42;
		{
			t291 = bsl_r(t292, t21, t291);
		}
		{
			let t294 = Z2;
			t291 = bsl_r(t293, t294, t291);
		}
		x49 = i095ce40603a4dd25(l, lid0, t36, t291, x9, x10, arg8);
		let mut t295 = Z2;
		let t296 = t36 & x42;
		let t297 = t36 & !x42;
		{
			t295 = bsl_r(t296, x36, t295);
		}
		{
			let t298 = Z2;
			t295 = bsl_r(t297, t298, t295);
		}
		x50 = i095ce40603a4dd25(l, lid0, t36, t295, x9, x10, arg8);
		i33c4e8cd5e2c45f5(l, lid0, t36);
		let t299 = iota(x9);
		let t300 = Z2;
		let t301 = ceq_r(t299, t300);
		let t302 = t36 & t301;
		{
			let t303 = bits(&t302);
			let t304 = words2(x39);
			let t305 = words2(x41);
			let t306 = words2(x40);
			let mut t307 = t303;
			while t307 != 0 {
				let j = t307.trailing_zeros() as usize;
				t307 &= t307 - 1;
				i6539dc1390e92472(l, lid0, t17.as_ptr(), x22, t304[j], x49, t305[j], t306[j], x50);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, t36);
		let t308 = cne_r(x29_28, t26);
		let t309 = x29_24 & t308;
		let t310 = t36 & t309;
		if any(&t310) {
			x51 = x31;
			let t311 = !x29_25;
			let t312 = ceq_r(x31, t26);
			let t313 = t311 & t312;
			let t314 = t310 & t313;
			if any(&t314) {
				let mut t315 = [[0u8; 32]; 8];
				let t316 = words2(x29_0);
				let t317 = words2(x29_4);
				let t318 = words2(x29_8);
				let t319 = words2(x29_12);
				let t320 = words2(x29_16);
				let t321 = words2(x29_20);
				let t322 = words2(x29_24);
				let t323 = words2(x29_25);
				let t324 = words2(x29_26);
				let t325 = words2(x29_28);
				for j in 0..8 { (t315[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t316[j]); (t315[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t317[j]); (t315[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t318[j]); (t315[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t319[j]); (t315[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t320[j]); (t315[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t321[j]); (t315[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t322[j] != 0); (t315[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t323[j] != 0); (t315[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t324[j] as u16); (t315[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t325[j]); }
				let t326: R<2>;
				let t327 = bits(&t314);
				if t327.count_ones() <= 2 {
					let t328 = words4(x30);
					let mut t329 = [0u32; 8];
					let mut t330 = t327;
					while t330 != 0 {
						let j = t330.trailing_zeros() as usize;
						t330 &= t330 - 1;
						let t331: *const u8 = ((t315.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t332 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t17.as_ptr(), t331, (t328[8 + j] as u64) << 32 | t328[j] as u64);
						t329[j] = vgetq_lane_u32::<0>(t332[0]);
					}
					t326 = regs2(t329);
				} else {
					t326 = i0fe92a222daf68b8(l, lid0, t314, t17.as_ptr(), t315.as_ptr() as *const u8, 0u32, x30);
				}
				x52 = t326;
				let t333 = cne_r(x52, t26);
				let t334 = splat(x22);
				let t335 = t334 + x39;
				let t336 = t335 + x37_0;
				let t337 = clt_r(x52, t336);
				let t338 = t333 & t337;
				let mut t339 = Z2;
				let t340 = t314 & t338;
				let t341 = t314 & !t338;
				{
					t339 = bsl_r(t340, x52, t339);
				}
				{
					t339 = bsl_r(t341, t300, t339);
				}
				x51 = bsl_r(t314, t339, x51);
			}
			let t342 = t310 & !t313;
			if any(&t342) {
				let t343 = t342 & x35;
				{
					x51 = bsl_r(t343, x43, x51);
				}
				let t344 = t342 & !x35;
				if any(&t344) {
					let t345 = t344 & x32;
					if any(&t345) {
						let t346 = ix_on(t345, x33);
						let t347 = x26 as *const u32;
						let mut t348 = Z2;
						let t349 = words2(t346);
						t348 = ldj_u32(|j| t347.add(t349[j] as usize) as *const u8);
						x51 = bsl_r(t345, t348, x51);
					}
				}
			}
			let t350 = words2(x29_28);
			stj_u32(t310, x51, |j| (x17 as *mut u8).add(t350[j] as usize * 1));
		}
		i07563fa947a53de0(l, lid0, t36);
		let t351 = t36 & live;
		x27 = x27.wrapping_add(x10);
	}
}

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn i99da79998611ed9f(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).leading_zeros() as u64) as u32;
	return res;
}

/// `text_hex`.
pub(super) unsafe fn i9a2495a57453add1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x1 < x2;
	if t0 {
		t0 = ((x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as i32) == 43i32;
	}
	if t0 {
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	if ((x1) == (x2)) {
		res = 4294967295u32;
		return res;
	}
	x3 = 0u64;
	't2: loop {
		if !(x1 < x2) { break; }
		x4 = (x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t3: u32;
		if (((x4).wrapping_sub(48u32)) < (10u32)) {
			t3 = x4.wrapping_sub(48u32);
		} else {
			let t4: u32;
			if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
				t4 = (x4 | 32u32).wrapping_sub(97u32).wrapping_add(10u32);
			} else {
				t4 = 16u32;
			}
			t3 = t4;
		}
		x5 = t3;
		if ((x5) == (16u32)) {
			res = 4294967295u32;
			return res;
		}
		x3 = x3.wrapping_mul(16u64).wrapping_add(x5 as u64);
		if ((x3) > (4294967295u64)) {
			res = 4294967295u32;
			return res;
		}
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	res = x3 as u32;
	return res;
}

/// `sk_vlen`.
pub(super) unsafe fn i9aad63a0f8b8847a(l: &Launch, lid0: u32, k: R<2>, mut x0: u64) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		if !(x0 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = x0.wrapping_shr(7u64 as u32);
	}
	res = x1;
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i9bd58a46392f8eaa(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 1u32;
	loop {
		if !(x2 < x1) { break; }
		x3 = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
		x4 = x2;
		loop {
			let mut t0: bool = x4 > 0u32;
			if t0 {
				t0 = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64) as usize) as *const i64).read_unaligned() > x3;
			}
			if !t0 { break; }
			(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64) as usize) as *const i64).read_unaligned());
			let t1 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as usize) as *mut i64).write_unaligned(x3);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	x5 = 0u32;
	x6 = 0u32;
	loop {
		if !(x6 < x1) { break; }
		let mut t3: bool = x5 == 0u32;
		if !t3 {
			t3 = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64) as usize) as *const i64).read_unaligned() != (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x5.wrapping_sub(1u32))) as u64) as usize) as *const i64).read_unaligned();
		}
		if t3 {
			let t4 = x5;
			x5 = x5.wrapping_add(1u32);
			(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(t4)) as u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64) as usize) as *const i64).read_unaligned());
		}
		let t5 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(16u32.wrapping_add(8u32.wrapping_mul(x5)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x5 as u64);
	res = x5;
	return res;
}

/// `src_of`.
pub(super) unsafe fn i9bfa8d0cce30756f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 40] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_16 = x4_8.wrapping_add(344usize);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t0 = [0u8; 40];
		(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
		(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
		(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
		(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
		(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	x4_16 = t1.wrapping_add(424usize);
	x4_36 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t2 = i172eb44f22aeaa43(l, lid0, live, arg0, x6);
		let t3 = i2502156cfe879e22(l, lid0, live, t2.as_ptr());
		x4_36 = x4_36.wrapping_add((t2.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub((t2.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_add(t3));
		x6 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t5 = [0u8; 40];
	(t5.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
	(t5.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
	(t5.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
	(t5.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
	(t5.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
	(t5.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
	(t5.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
	res = (t5.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i9cbdf4098a24124e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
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
				let t8 = words4(x3);
				let mut x3_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = words2(x4);
				let mut x4_j: u32 = t9[j];
				let t10 = words2(x5);
				let mut x5_j: u32 = t10[j];
				let t11 = words2(x6);
				let mut x6_j: u32 = t11[j];
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((x6_j) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u32);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t12 = words2(x4);
				t12[j] = x4_j as u32;
				x4 = regs2(t12);
				let mut t13 = words2(x5);
				t13[j] = x5_j as u32;
				x5 = regs2(t13);
				let mut t14 = words2(x6);
				t14[j] = x6_j as u32;
				x6 = regs2(t14);
			}
			break;
		}
		let t15 = clt_r(x4, x5);
		t4 = t4 & t15;
		if !any(&t4) { break; }
		let t16 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t16[r], vdupq_n_s32(-1))));
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t19 = cat_w(t17, t18);
		let t20 = x3 + t19;
		let t21 = lda_u32(t20, t4);
		let t22 = clt_r(t21, x1);
		let t23 = t4 & t22;
		{
			let t24 = splat(1u32);
			let t25 = x6 + t24;
			x4 = bsl_r(t23, t25, x4);
		}
		let t26 = t4 & !t22;
		{
			x5 = bsl_r(t26, x6, x5);
		}
	}
	let t27 = clt_r(x4, x2);
	let t28: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
	let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
	let t30 = cat_w(t28, t29);
	let t31 = x3 + t30;
	let t32 = lda_u32(t31, live);
	let t33 = ceq_r(t32, x1);
	let t34 = t27 & t33;
	let mut t35 = Z4;
	let t36 = live & t34;
	let t37 = live & !t34;
	{
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = x3 + t40;
		t35 = bsl_w(t36, t41, t35);
	}
	{
		let t42 = splat64(0u64);
		t35 = bsl_w(t37, t42, t35);
	}
	res = t35;
	return res;
}

/// `order_fences_items_inner`.
pub(super) unsafe fn i9cfaa18c4257a506(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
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
							let t22 = ia9c6eab6474d4223(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = vgetq_lane_u32::<0>(t22[0]);
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						t14 = ia9c6eab6474d4223(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t27 = bits(&live);
				let t28 = words2(t11);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t28[j]);
				}
				let t30 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t31 = bits(&live);
			let mut t32 = t31;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `own_hash`.
pub(super) unsafe fn i9d09ef9ca8b46569(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32) -> R<4> {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = i0cf0097f024df43d(l, lid0, splat(u32::MAX), x0, x1, x2, (x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t1 = splat64(x0 as usize as u64);
		x5 = i06d6c318889a1118(l, lid0, splat(u32::MAX), t1, 0u64, x5, t0);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn i9d514009506246fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `sk_decode_in`.
pub(super) unsafe fn i9dce188163b4339d(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> R<2> {
	let mut x5 = [[0u8; 24]; 8];
	let mut x16 = [[0u8; 24]; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u64 = 0;
	let mut x17: u64 = 0;
	let mut x19: u64 = 0;
	let mut x22: u64 = 0;
	let mut x6 = Z2;
	let [mut x9, mut x12, mut x14, mut x15, mut x18, mut x20, mut x21, mut x23] = [Z4; 8];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	for j in 0..8 { { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stjf_u64(t0, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 24));
	let t3 = splat(x2);
	let t4 = words2(t1);
	stjf_u32(t3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t4[j] as usize * 24));
	let t5 = splat(x3);
	let t6 = words2(t1);
	stjf_u32(t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 24));
	let t7 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t8 = words2(t1);
	stjf_u8(t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 24));
	let t9 = i3e4ad8d6b67ffdc0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
	let t10 = splat(1u32);
	let t11 = cne_r(t9, t10);
	if any(&t11) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x6 = i3e4ad8d6b67ffdc0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
	iea1a89895a6ffe6b(l, lid0, x0);
	let t12 = i98c6d415438699b0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
	let t13 = words4(t12);
	{ let j = 7; (x0 as *mut u64).write_unaligned((t13[8 + j] as u64) << 32 | t13[j] as u64); }
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t14 = i3e4ad8d6b67ffdc0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
		let t15 = words2(t14);
		{ let j = 7; (x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t15[j] as u8); }
		let t16 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t17 = i98c6d415438699b0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
		let t18 = i6aceca05c04ef364(l, lid0, t17);
		let t19: R<2> = lo(t18);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t19[1]));
		let t20 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i98c6d415438699b0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
	let t21 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t1, 24);
	let t22: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t21[r])));
	if any(&t22) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t23 = Z2;
	let t24 = ceq_r(x6, t23);
	if any(&t24) {
		let t25 = lt64(splat64(64u64), x9);
		if any(&t25) {
			res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			return res;
		}
		x10 = 0u32;
		loop {
			let t26 = lt64(splat64(x10 as u64), x9);
			if !any(&t26) { break; }
			let t27 = i98c6d415438699b0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
			let t28 = i6aceca05c04ef364(l, lid0, t27);
			let t29 = words4(t28);
			{ let j = 7; (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(((t29[8 + j] as u64) << 32 | t29[j] as u64) as i64); }
			let t30 = i98c6d415438699b0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
			let t31 = words4(t30);
			{ let j = 7; (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64); }
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t32 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		let t33 = ceq_r(x6, t10);
		if any(&t33) {
			let t34 = i98c6d415438699b0(l, lid0, splat(u32::MAX), x5.as_mut_ptr() as *const u8, 0u32);
			let t35 = i6aceca05c04ef364(l, lid0, t34);
			let t36 = words4(t35);
			{ let j = 7; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t36[8 + j] as u64) << 32 | t36[j] as u64) as i64); }
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t37 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = splat64(0u64);
			x13 = 0u64;
			let mut t38 = live;
			loop {
				let t39 = lt64(splat64(x13), x9);
				t38 = t38 & t39;
				if !any(&t38) { break; }
				let t40: R<4>;
				let t41 = bits(&t38);
				if t41.count_ones() <= 2 {
					let mut t42 = [0u32; 16];
					let mut t43 = t41;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
						let t45 = i5ad7abb50c6bcaf2(l, lid0, t44);
						let t46: u64 = t45;
						t42[j] = t46 as u32;
						t42[8 + j] = (t46 >> 32) as u32;
					}
					t40 = regs4(t42);
				} else {
					t40 = i98c6d415438699b0(l, lid0, t38, x5.as_mut_ptr() as *const u8, 0u32);
				}
				x14 = t40;
				x12 = x12 + x14;
				let t47 = eq64(x14, splat64(0u64));
				let t48: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 > 0u64 { u32::MAX } else { 0 }), t47[r])));
				let t49 = ge64(x12, splat64(4096u64));
				let t50 = t48 | t49;
				let t51 = t50 & t38;
				if any(&t51) {
					let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t38, t52, res);
					live = live & !t38;
				}
				let t53 = t38 & live;
				if any(&t53) {
					let t54: R<4>;
					let t55 = bits(&t38);
					if t55.count_ones() <= 2 {
						let mut t56 = [0u32; 16];
						let mut t57 = t55;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							let t58: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t59 = i5ad7abb50c6bcaf2(l, lid0, t58);
							let t60: u64 = t59;
							t56[j] = t60 as u32;
							t56[8 + j] = (t60 >> 32) as u32;
						}
						t54 = regs4(t56);
					} else {
						t54 = i98c6d415438699b0(l, lid0, t38, x5.as_mut_ptr() as *const u8, 0u32);
					}
					x15 = t54;
					let t61: R<2> = lo(x15);
					let t62 = x12 * splat64(4u64);
					let t63 = cat_w(t38, t38);
					let t64 = t62 & t63;
					let t65 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t64;
					sta_u32(t65, t38, t61);
					let t66 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
					if any(&t38) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
					let t67 = x15 * x15;
					let t68 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) + t67;
					let t69 = words4(t68);
					let t70 = bits(&t38);
					if t70 != 0 { let j = 31 - t70.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t69[8 + j] as u64) << 32 | t69[j] as u64); }
				}
				let t71 = t38 & live;
				let t72 = x13;
				x13 = x13.wrapping_add(1u64);
				t38 = t38 & live;
			}
			if any(&live) {
				(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
				(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
			}
		} else {
			let t73 = splat(2u32);
			let t74 = ceq_r(x6, t73);
			if any(&t74) {
				for j in 0..8 { { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t75 = live;
				loop {
					let t76 = lt64(splat64(x17), x9);
					t75 = t75 & t76;
					if !any(&t75) { break; }
					let t77: R<4>;
					let t78 = bits(&t75);
					if t78.count_ones() <= 2 {
						let mut t79 = [0u32; 16];
						let mut t80 = t78;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t82 = i5ad7abb50c6bcaf2(l, lid0, t81);
							let t83: u64 = t82;
							t79[j] = t83 as u32;
							t79[8 + j] = (t83 >> 32) as u32;
						}
						t77 = regs4(t79);
					} else {
						t77 = i98c6d415438699b0(l, lid0, t75, x5.as_mut_ptr() as *const u8, 0u32);
					}
					x18 = t77;
					let t84: R<4>;
					let t85 = bits(&t75);
					if t85.count_ones() <= 2 {
						let mut t86 = [0u32; 16];
						let mut t87 = t85;
						while t87 != 0 {
							let j = t87.trailing_zeros() as usize;
							t87 &= t87 - 1;
							let t88: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t89 = i5ad7abb50c6bcaf2(l, lid0, t88);
							let t90: u64 = t89;
							t86[j] = t90 as u32;
							t86[8 + j] = (t90 >> 32) as u32;
						}
						t84 = regs4(t86);
					} else {
						t84 = i98c6d415438699b0(l, lid0, t75, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t91: R<2>;
					let t92 = bits(&t75);
					if t92.count_ones() <= 2 {
						let t93 = words4(x18);
						let mut t94 = [0u32; 8];
						let mut t95 = t92;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = ic86c2a1443783790(l, lid0, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64);
							t94[j] = if t96 { u32::MAX } else { 0 };
						}
						t91 = regs2(t94);
					} else {
						t91 = ica40f2af5d38ade3(l, lid0, t75, x18);
					}
					let t97 = !t91;
					let t98 = t97 & t75;
					if any(&t98) {
						let t99 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t75, t99, res);
						live = live & !t75;
					}
					let t100 = t75 & live;
					let t101 = x17;
					x17 = x17.wrapping_add(1u64);
					t75 = t75 & live;
				}
				if any(&live) {
					let t102 = lt64(splat64(1024u64), x9);
					let t103 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t1, 24);
					let t104: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t103[r])));
					let t105 = t102 | t104;
					if any(&t105) {
						let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t106, res);
						return res;
					}
					i778dd23b3dfd986a(l, lid0, x0);
					x19 = 0u64;
					loop {
						let t107 = lt64(splat64(x19), x9);
						if !any(&t107) { break; }
						x20 = i98c6d415438699b0(l, lid0, splat(u32::MAX), x16.as_mut_ptr() as *const u8, 0u32);
						let t108 = i98c6d415438699b0(l, lid0, splat(u32::MAX), x16.as_mut_ptr() as *const u8, 0u32);
						i3649a242e02ba22c(l, lid0, x0, x20, t108);
						let t109 = x19;
						x19 = x19.wrapping_add(1u64);
					}
				}
			} else {
				let t110 = splat(3u32);
				let t111 = ceq_r(x6, t110);
				if any(&t111) {
					if !(x4) {
						i7dbe1676cdd622c1(l, lid0, x0);
					}
					x21 = splat64(0u64);
					x22 = 0u64;
					let mut t112 = live;
					loop {
						let t113 = lt64(splat64(x22), x9);
						t112 = t112 & t113;
						if !any(&t112) { break; }
						let t114: R<4>;
						let t115 = bits(&t112);
						if t115.count_ones() <= 2 {
							let mut t116 = [0u32; 16];
							let mut t117 = t115;
							while t117 != 0 {
								let j = t117.trailing_zeros() as usize;
								t117 &= t117 - 1;
								let t118: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t119 = i5ad7abb50c6bcaf2(l, lid0, t118);
								let t120: u64 = t119;
								t116[j] = t120 as u32;
								t116[8 + j] = (t120 >> 32) as u32;
							}
							t114 = regs4(t116);
						} else {
							t114 = i98c6d415438699b0(l, lid0, t112, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x23 = t114;
						x21 = x21 + x23;
						let t121 = eq64(x23, splat64(0u64));
						let t122: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x22 > 0u64 { u32::MAX } else { 0 }), t121[r])));
						let t123 = ge64(x21, splat64(8192u64));
						let t124 = t122 | t123;
						let t125 = t124 & t112;
						if any(&t125) {
							let t126 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t112, t126, res);
							live = live & !t112;
						}
						let t127 = t112 & live;
						if any(&t127) {
							let t128: R<4>;
							let t129 = bits(&t112);
							if t129.count_ones() <= 2 {
								let mut t130 = [0u32; 16];
								let mut t131 = t129;
								while t131 != 0 {
									let j = t131.trailing_zeros() as usize;
									t131 &= t131 - 1;
									let t132: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t133 = i5ad7abb50c6bcaf2(l, lid0, t132);
									let t134: u64 = t133;
									t130[j] = t134 as u32;
									t130[8 + j] = (t134 >> 32) as u32;
								}
								t128 = regs4(t130);
							} else {
								t128 = i98c6d415438699b0(l, lid0, t112, x5.as_mut_ptr() as *const u8, 0u32);
							}
							let t135: R<2> = lo(t128);
							let t136 = x21 * splat64(4u64);
							let t137 = cat_w(t112, t112);
							let t138 = t136 & t137;
							let t139 = splat64(x0.wrapping_add(51536usize) as usize as u64) + t138;
							sta_u32(t139, t112, t135);
						}
						let t140 = t112 & live;
						let t141 = x22;
						x22 = x22.wrapping_add(1u64);
						t112 = t112 & live;
					}
					if any(&live) {
						(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
						(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
					}
				} else {
					let t142 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t142, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t143 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t1, 24);
		let t144 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t1, 24);
		let t145 = splat(x3);
		let t146 = ceq_r(t144, t145);
		let t147 = tst_r(t143, t143);
		let t148 = t147 & t146;
		res = bsl_r(live, t148, res);
		return res;
	}
	res
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i9e044b8f013a640e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied776bcf0e71166d(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i9e22a27dcbc84157(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	icb5db07f631dced2(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = ibfe467d69f6439e0(l, lid0, live, t4, x1, x2);
	return res;
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn i9eb8b08daae6946a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	res = ie34c4b48ba7d2636(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	return res;
}

/// `sk_rho`.
pub(super) unsafe fn i9f76e8cbf8a50e6e(l: &Launch, lid0: u32, x0: u64) -> u32 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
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

/// `cache_sizes`.
pub(super) unsafe fn i9fcb04db0bf13c8d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2 = [[0u8; 16]; 8];
	let mut live = k;
	let mut res = Z2;
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = Z2;
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7 = splat(x1);
	let t8: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r])));
	let t9: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r])));
	let t10 = cat_w(t8, t9);
	let t11 = splat64((x2.as_mut_ptr() as *const u8) as usize as u64) + t10;
	let t12 = cat_w(lo(t11), hi(t11));
	res = i543cfee281198584(l, lid0, live, x0, t7, t1, t12);
	return res;
}

/// `part_at`.
pub(super) unsafe fn i9fefa95a0a4b3b71(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 24]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(a1);
	let t3 = t2 + t1;
	let t4 = ix_on(live, t3);
	x2_0 = ld_u32(a0 as *const u8, t4, 1);
	let t5 = splat(1u32);
	let t6 = x1 + t5;
	let t7 = t0 * t6;
	let t8 = t2 + t7;
	let t9 = ix_on(live, t8);
	x2_4 = ld_u32(a0 as *const u8, t9, 1);
	let t10 = t0 * x2_0;
	let t11 = splat(a2);
	let t12 = t11 + t10;
	let t13 = ix_on(live, t12);
	x2_8 = ld_u32(a0 as *const u8, t13, 1);
	let t14 = t0 * x2_4;
	let t15 = t11 + t14;
	let t16 = ix_on(live, t15);
	let t17 = ld_u32(a0 as *const u8, t16, 1);
	x2_12 = t17 - x2_8;
	let t18 = x2_4 - x2_0;
	x2_16 = t18 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t19 = [[0u8; 24]; 8];
	let t20 = words2(x2_0);
	let t21 = words2(x2_4);
	let t22 = words2(x2_8);
	let t23 = words2(x2_12);
	let t24 = words2(x2_16);
	let t25 = words2(x2_20);
	for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t25[j]); }
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `state_live`.
pub(super) unsafe fn i9ff7613e0e4b58ee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x1);
	x3 = ieb0ea6dc7ec25aab(l, lid0, live, x0, t0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(x0 as usize as u64);
		let t6 = i31095331b5f94de9(l, lid0, live, t5, x3);
		x4 = i4f8fb7e5abbe75b8(l, lid0, live, t6.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t7 = live;
		loop {
			let t8 = splat(x5);
			let t9 = cne_r(t8, x3);
			t7 = t7 & t9;
			if !any(&t7) { break; }
			let t10 = i172eb44f22aeaa43(l, lid0, t7, x0, x5);
			let t11 = ibcebed7f267ffde7(l, lid0, t7, t10.as_ptr(), x4, x2);
			let t12 = t7 & t11;
			{
				let t13 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t12, t13, res);
				live = live & !t12;
			}
			let t14 = t7 & live;
			if any(&t14) {
				x5 = (t10.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
			}
			let t15 = t7 & live;
			t7 = t7 & live;
		}
		if any(&live) {
			let t16 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t16, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_side`.
pub(super) unsafe fn i9ffe2023ea0d1fe7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = x3.wrapping_shr(10u32 as u32);
	let t0 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32), 4u32);
	x7 = t0 as u32;
	let t1 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x8 = t1 as u32;
	let t2 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 4u32);
	x9 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x10 = i27dadecff22edf84(l, lid0, splat(u32::MAX), 4u32, x9.wrapping_sub(x6.wrapping_mul(4u32)));
	x11 = x3.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x11) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x8);
		let t5 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t4, 2u32);
		t3 = t5 as u32;
	}
	x12 = t3;
	let t6 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11)), x8);
	let t7 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t6, 2u32);
	x13 = t7 as u32;
	x14 = x7.wrapping_add(2u32.wrapping_mul(x10));
	x15 = x3 & 255u32;
	x16 = 9259542123273814144u64;
	x17 = (x15 as u64).wrapping_mul(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	loop {
		if !(x19 < x13) { break; }
		let t8 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x14.wrapping_add(x19), x8);
		x20 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t8, 8u32);
		x21 = (x20 | x16).wrapping_sub(x17 & (!x16));
		x22 = x16 & (((!x20) & x17) | ((!(x20 ^ x17)) & (!x21)));
		x23 = x13.wrapping_sub(x19);
		let t9: u64;
		if ((x23) >= (8u32)) {
			t9 = x22;
		} else {
			t9 = x22 & 1u64.wrapping_shl((8u32.wrapping_mul(x23) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), t9);
		x18 = x18.wrapping_add(t10);
		x19 = x19.wrapping_add(8u32);
	}
	x12 = x18;
	let t11 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 16u32);
	x24 = t11.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x10.wrapping_sub(1u32))), x8);
	let t13 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t12, 2u32);
	x25 = t13 as u32;
	x26 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x14.wrapping_add(x25).wrapping_add(x12.wrapping_mul(x24)), x8);
	let t14 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, x26, 8u32);
	let t15 = i994290b359c24673(l, lid0, splat(u32::MAX), x24);
	res = t14 & t15;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ia030db4113af74fb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 112);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 112);
	res = i8ebaaca12c6c1cf4(l, lid0, live, t4, x1, x2);
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn ia0457a273a0244b2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = id24ad362ddeee67f(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = ie952ef4b7529861b(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = splat(x3);
		return res;
	}
	let t2: R<4>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 16];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[8 + j] = (t7 >> 32) as u32;
	}
	t2 = regs4(t4);
	x5 = lo(t2);
	let t8 = ie952ef4b7529861b(l, lid0, live, x0, x1, 80u32);
	let t9 = splat(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8)));
	res = t9 + x5;
	return res;
}

/// `merge_ranges_inner`.
pub(super) unsafe fn ia05040bfeac61d37(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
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
		let t11 = i9bfa8d0cce30756f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = ic7a7950f2e7b8bd6(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i20fd5c7dce12d036(l, lid0, live, t11.as_ptr());
		let t24 = splat(t23.wrapping_add(8u32));
		let t25 = clt_r(t0, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27: R<2>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t11.as_ptr());
					t29[j] = t31;
				}
				t27 = regs2(t29);
			} else {
				let t32 = i20fd5c7dce12d036(l, lid0, t26, t11.as_ptr());
				t27 = splat(t32);
			}
			let t33 = ifa6d6f3a507d01a4(l, lid0, t26, x12, t27);
			let t34 = bits(&t26);
			if t34.count_ones() <= 2 {
				let mut t35 = t34;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t37: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
					i135d85f188c0fbce(l, lid0, x12, t36, t37, x9.wrapping_add(j as u32));
				}
			} else {
				ibd7c8792564298a6(l, lid0, t26, x12, t22.as_ptr() as *const u8, 0u32, t33.as_ptr() as *const u8, 0u32, x9);
			}
		}
		let t38 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t39 = ix_on(live, t16);
		let t40 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t39, 184);
		let t41 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t42 = splat(t41);
		let t43 = t40 * t42;
		let t44 = clt_r(t0, t43);
		let t45 = live & t44;
		if any(&t45) {
			let t46 = i226ea8f45de36e2d(l, lid0, t45, t11.as_ptr(), x12);
			let t47 = ix_on(t45, t16);
			let t48 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t47, 40);
			let t49 = ix_on(t45, t16);
			let t50 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t49, 40);
			let t51: R<2>;
			let t52 = bits(&t45);
			if t52.count_ones() <= 2 {
				let t53 = words2(t48);
				let t54 = words2(t50);
				let mut t55 = [0u32; 8];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = ice860f928a9372d0(l, lid0, splat(u32::MAX), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = regs2(t55);
			} else {
				let t58 = splat(32u32);
				t51 = ic33f2daa860d4a89(l, lid0, t45, (t13.as_ptr() as *const *const u8).read_unaligned(), t58, t48, t50);
			}
			let t59 = bits(&t45);
			if t59.count_ones() <= 2 {
				let t60 = words2(t51);
				let mut t61 = t59;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t63: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i98fea18c9e2fadc5(l, lid0, x12, t62, t63, t60[j], x9.wrapping_add(j as u32));
				}
			} else {
				i171e4f3dc609f26b(l, lid0, t45, x12, t22.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t51, x9);
			}
		}
	}
}

/// `clif_f16_size`.
pub(super) unsafe fn ia061ef9dd1b68524(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i6a4a96988d5c3e82(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn ia06205cb649db67e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t2 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `layer_kills`.
pub(super) unsafe fn ia0a47588c987b26c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = icd029352fa5e953b(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 4160);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 4160);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i07b8ffcbb6a71b96(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
			}
			t15 = regs4(t19);
		} else {
			let t22 = splat(5u32);
			t15 = i8ebaaca12c6c1cf4(l, lid0, live, t14, x3, t22);
		}
		let t23: R<2> = lo(t15);
		x4 = t7 + t23;
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 4160);
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words4(t25);
			let t29 = words2(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i07b8ffcbb6a71b96(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
			}
			t26 = regs4(t30);
		} else {
			let t33 = splat(3u32);
			t26 = i8ebaaca12c6c1cf4(l, lid0, live, t25, x3, t33);
		}
		x5 = lo(t26);
		x6 = x4;
		x7 = x4 + x5;
		let mut t34 = live;
		loop {
			let t35 = clt_r(x6, x7);
			t34 = t34 & t35;
			if !any(&t34) { break; }
			let t36 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32(-1))));
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t37, 4160);
			ieed7a9f8320a919b(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 4160);
			let t41: R<4>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = words4(t40);
				let t44 = words2(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i07b8ffcbb6a71b96(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[2]);
				}
				t41 = regs4(t45);
			} else {
				let t48 = splat(1u32);
				t41 = i8ebaaca12c6c1cf4(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<2> = lo(t41);
			let t50 = clt_r(t49, x2);
			let t51 = t34 & t50;
			{
				let t52 = splat(1u32);
				let t53 = x8 + t52;
				x6 = bsl_r(t51, t53, x6);
			}
			let t54 = t34 & !t50;
			{
				x7 = bsl_r(t54, x8, x7);
			}
		}
		let t55 = x4 + x5;
		let t56 = clt_r(x6, t55);
		let t57 = live & t56;
		let mut t58: R<2> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 4160);
			let t61: R<4>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = words4(t60);
				let t64 = words2(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i07b8ffcbb6a71b96(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[2]);
				}
				t61 = regs4(t65);
			} else {
				let t68 = splat(1u32);
				t61 = i8ebaaca12c6c1cf4(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<2> = lo(t61);
			let t70 = ceq_r(t69, x2);
			t58 = bsl_r(t57, t70, t58);
		}
		res = bsl_r(live, t58, res);
		live = live & !live;
	}
	res
}

/// `merge_ranks_inner`.
pub(super) unsafe fn ia10b2511bf5ab70a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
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
		let t11 = i9bfa8d0cce30756f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = ic7a7950f2e7b8bd6(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = splat(((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned());
		let t24 = clt_r(t0, t23);
		let t25 = live & t24;
		if any(&t25) {
			if063e6cb99cbab56(l, lid0, t25, t11.as_ptr(), t13.as_ptr(), t22.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t26 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		let t27 = splat(t26);
		let t28 = clt_r(t0, t27);
		let t29 = live & t28;
		if any(&t29) {
			let t30 = id589ca3b593926d4(l, lid0, t29, t13.as_ptr());
			let t31: R<2>;
			let t32 = bits(&t29);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 8];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i09079509f58307b1(l, lid0, splat(u32::MAX), t13.as_ptr());
					t33[j] = t35;
				}
				t31 = regs2(t33);
			} else {
				let t36 = i09079509f58307b1(l, lid0, t29, t13.as_ptr());
				t31 = splat(t36);
			}
			let t37: R<2>;
			let t38 = bits(&t29);
			if t38.count_ones() <= 2 {
				let t39 = words2(t31);
				let mut t40 = [0u32; 8];
				let mut t41 = t38;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i60602e4611bc1d82(l, lid0, t30.as_ptr(), t39[j], x9.wrapping_add(j as u32));
					t40[j] = t42;
				}
				t37 = regs2(t40);
			} else {
				t37 = i71f178a47eaed4f8(l, lid0, t29, t30.as_ptr(), t31, x9);
			}
			let t43 = splat(4u32);
			let t44 = t43 * t37;
			let t45 = splat((t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned());
			let t46 = t45 + t44;
			let t47 = words2(t46);
			stj_u32(t29, t0, |j| ((t13.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t47[j] as usize * 1));
		}
		let t48 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t49 = ix_on(live, t16);
		let t50 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t49, 184);
		let t51 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t52 = splat(t51);
		let t53 = t50 * t52;
		let t54 = clt_r(t0, t53);
		let t55 = live & t54;
		if any(&t55) {
			let t56 = ix_on(t55, t16);
			let t57 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t56, 40);
			let t58 = ix_on(t55, t16);
			let t59 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t58, 40);
			let t60 = i226ea8f45de36e2d(l, lid0, t55, t11.as_ptr(), x12);
			let t61 = ibceab667c14e2703(l, lid0, t55, t22.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32);
			let t62 = i7f1f214cc5ebc00d(l, lid0, t55, t11.as_ptr());
			let t63 = ix_on(t55, t16);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 184);
			let t65: R<2>;
			let t66 = bits(&t55);
			if t66.count_ones() <= 2 {
				let mut t67 = [0u32; 8];
				let mut t68 = t66;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					let t69 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t13.as_ptr());
					t67[j] = t69;
				}
				t65 = regs2(t67);
			} else {
				let t70 = i5530df9743aa1ba0(l, lid0, t55, t13.as_ptr());
				t65 = splat(t70);
			}
			let t71 = t64 * t65;
			let t72: R<2>;
			let t73 = bits(&t55);
			if t73.count_ones() <= 2 {
				let t74 = words2(t71);
				let mut t75 = [0u32; 8];
				let mut t76 = t73;
				while t76 != 0 {
					let j = t76.trailing_zeros() as usize;
					t76 &= t76 - 1;
					let t77: *const u8 = ((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t78 = ibed7edf0f97bcfae(l, lid0, t77, t74[j], x9.wrapping_add(j as u32));
					t75[j] = t78;
				}
				t72 = regs2(t75);
			} else {
				t72 = i1f60524bc1de4293(l, lid0, t55, t61.as_ptr() as *const u8, 0u32, t71, x9);
			}
			let t79 = splat(4u32);
			let t80 = t79 * t72;
			let t81 = t59 + t80;
			let t82: R<2> = lo(t81);
			let t83 = t57 + cat_w(t82, Z2);
			sta_u32(t83, t55, t0);
		}
	}
}

/// `src_get`.
pub(super) unsafe fn ia16befa367a57072(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		res = ib6cb864c58723b56(l, lid0, live, a0, x1, x2);
		return res;
	}
	let t0 = i528abe2a7e6f0669(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t1 = Z4;
	let t2 = live & x4;
	let t3 = live & !x4;
	if any(&t2) {
		let t4 = splat(a2);
		let t5 = i4f89fab74dd3031c(l, lid0, t2, a1, t4, x3, x2);
		t1 = bsl_w(t2, t5, t1);
	}
	if any(&t3) {
		let t6 = i5d7cf0e3e849ce2b(l, lid0, t3, t0.as_ptr() as *const u8, 0u32, x3, x2);
		t1 = bsl_w(t3, t6, t1);
	}
	res = t1;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ia179677e1ebaf64a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = id5a932b1465afc85(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i05d8562f3c727123(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = regs2(t9);
		} else {
			t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13 = ceq_r(t5, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t16: R<2>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words4(x1);
				let t20 = words2(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = iaeda6d3dce6dac8f(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = regs2(t21);
			} else {
				t16 = i8c4b0bf47ab15e17(l, lid0, t14, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25 = x5 & t24;
			let t26: R<4>;
			let t27 = bits(&t14);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words4(x1);
				let t30 = words2(t16);
				let t31 = words2(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = regs4(t32);
			} else {
				t26 = ic65a01c882b55ec6(l, lid0, t14, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37 = t36 - x6;
			let t38 = t37 * t0;
			let t39: R<2> = lo(t38);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47 = t14 & t46;
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = bsl_w(t47, t51, x7);
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = bsl_w(t47, t55, x7);
				let t56 = splat(4294967295u32);
				let t57 = lo(x7) & t56;
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z2) + t58;
				x7 = bsl_w(t47, t59, x7);
				let t60 = x4 + x7;
				let t61: R<2> = lo(t60);
				res = bsl_r(t47, t61, res);
				live = live & !t47;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t12;
			let mut t62 = live;
			loop {
				let t63 = cle_r(x12, x2);
				t62 = t62 & t63;
				if !any(&t62) { break; }
				let t64: R<4>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = words4(x0);
					let t67 = words4(x1);
					let t68 = words2(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i7403ab9df5a606ff(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t69);
				} else {
					t64 = ib08d0af99551e023(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = bsl_w(t62, t72, x11);
				let t73 = t62 & live;
				let t74 = x12 + t12;
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<2> = lo(x11);
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
	}
	res
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn ia270deb61e2366e9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = splat64(x0 as usize as u64);
	let t3 = cat_w(lo(t1), Z2);
	res = iaf619494a0055a53(l, lid0, live, t2, t3, x2, x3);
	return res;
}

/// `clif_rows_width`.
pub(super) unsafe fn ia2d916401996088c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x6 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x4);
	x5 = if0453ac4a31baddb(l, lid0, live, t0, x3, t1);
	let t2 = cat_w(live, live);
	let t3 = x5 & t2;
	let t4 = splat64(x0 as usize as u64) + t3;
	x6 = lda_u32(t4, live);
	res = x6;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn ia32b6e34713301e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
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
	let t0 = i37a6938286dd50dd(l, lid0, live, x1, x2, x3);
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
				let t18 = words2(x2);
				let t19 = words4(x3);
				let mut t20 = [0u32; 8];
				let mut t21 = t15;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i549d0d3e45384cc3(l, lid0, x0, t16[j], t17[j], t18[j], ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8);
					t20[j] = if t22 { u32::MAX } else { 0 };
				}
				t14 = regs2(t20);
			} else {
				t14 = i00a32bf6d83a3e87(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t23 = t13 & t14;
			{
				res = bsl_r(t23, x7, res);
				live = live & !t23;
			}
		}
		let t24 = t2 & live;
		let t25 = splat(1u32);
		let t26 = x6 + t25;
		let t27 = splat(x4.wrapping_sub(1u32));
		x6 = t26 & t27;
		t2 = t2 & live;
	}
	res
}

/// `stats_of`.
pub(super) unsafe fn ia3bee945b9f52320(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [[u8; 36]; 8] {
	let mut x2 = [[0u8; 36]; 8];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 8] = [[0u8; 36]; 8];
	if !any(&live) { return res; }
	let t0 = ib9507f17ac7b4be4(l, lid0, live, x0);
	let t1 = splat(t0);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t3[j] as usize * 36));
	let t4 = i9d514009506246fc(l, lid0, live, x0);
	let t5 = splat(t4);
	let t6 = words2(t2);
	stj_u32(live, t5, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = ieae8c45a690e4b58(l, lid0, live, x0);
	let t8 = splat(t7);
	let t9 = words2(t2);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat(x1);
	let t11 = words2(t2);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 36));
	let t12 = splat(6u32);
	let t13 = words2(t2);
	stj_u32(live, t12, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t13[j] as usize * 36));
	let t14 = splat(2u32);
	let t15 = words2(t2);
	stj_u32(live, t14, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t15[j] as usize * 36));
	x3 = 0u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 36);
		let t18 = i299ded9202e9e976(l, lid0, live, x0, t17);
		let t19 = splat(1024u32);
		let t20 = t18 + t19;
		let t21 = splat(1u32);
		let t22 = t20 - t21;
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(t22[r], vdupq_n_s32(-10))));
		let t24 = words2(t2);
		stj_u32(live, t23, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t24[j] as usize * 36));
		let t25 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `sk_label_slot`.
pub(super) unsafe fn ia3f64b8e235d1ee9(l: &Launch, lid0: u32, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i33e34eaa1a1483fc(l, lid0, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `cache_slots_at`.
#[inline]
pub(super) unsafe fn ia472937c579aa773(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `clif_rows_width`.
pub(super) unsafe fn ia48261616eba0bee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = ib5b71fa2a329b248(l, lid0, live, x0, x3, x4);
	x6 = (x0.wrapping_add(x5 as usize) as *const u32).read_unaligned();
	res = x6;
	return res;
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn ia48b4985d15e3109(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = 488u32.wrapping_add(((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(344usize) as *const u32).read_unaligned().wrapping_add(((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(348usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn ia4ac07dfdbc72a06(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `sk_group_steps`.
pub(super) unsafe fn ia4c3a1814736d2f9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<2>, x5: u32, x6: u32, arg8: *const u8) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z2; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let mut t6: R<2>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0)), vld1q_u32(t7.add(4))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z2;
				let t11 = words2(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x11 = t4;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z2;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i0b37bc2e7fa0b135(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z2;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z2;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t1 - x13;
			let t27: R<2>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = words2(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				let t33 = cat_w(lo(t26), Z2);
				t27 = iccde66a80b979156(l, lid0, t23, t33);
			}
			let t34: R<2>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = words2(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = cat_w(lo(x11), Z2);
				t34 = iccde66a80b979156(l, lid0, t23, t40);
			}
			let t41 = t27 + t34;
			t24 = bsl_r(t23, t41, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t42 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43 = cne_r(x11, t0);
		let t44: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[r])));
		{
			let t45 = splat(x3);
			let t46 = t45 + x4;
			let t47 = t46 + x14_0;
			let t48 = t1 - x13;
			let t49: R<2>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = words2(t47);
				let t52 = words2(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = regs2(t53);
			} else {
				let t56 = cat_w(lo(t48), Z2);
				t49 = i6bfa34284e90deaa(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<2>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = words2(t49);
				let t60 = words2(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = regs2(t61);
			} else {
				let t64 = cat_w(lo(x11), Z2);
				t57 = i6bfa34284e90deaa(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = x4 + x14_4;
		let t65 = cne_r(x12_4, t0);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = x12_4 - t66;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

