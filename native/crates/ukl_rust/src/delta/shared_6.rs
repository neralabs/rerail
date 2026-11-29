//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_vput`.
#[inline(never)]
pub(super) unsafe fn i619ad887c3397b6e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let t2 = orr_r(x2, splat64(128u64));
		let t3: [uint32x4_t; 8] = lo(t2);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255)));
		let t5 = x1;
		x1 = sub_r(x1, t0);
		let t6: [uint32x4_t; 8] = lo(t5);
		let t7 = add64(x0, cat_w(t6, [Z; 8]));
		sta_u8(t7, t0, t4);
		let t8 = and_r(t0, live);
		let t9 = shr64(x2, 7u64 as u32);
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

/// `merge_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn i6289314176ea8c48(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = i98ee053a308c1eb4(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = ief2a7f47b6ddd250(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `room_of_room_of_inner`.
#[inline(never)]
pub(super) unsafe fn i62d933530172eb6b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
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
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x16, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x17, splat(u32::MAX));
	let t25 = splat64(arg0 as usize as u64);
	let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t25, t26);
	let t27 = addrs_w(x18, splat(u32::MAX));
	let t28 = splat64(0u64);
	x20 = t28;
	x21 = 0u32;
	loop {
		if !(x21 < 8u32) { break; }
		let t29 = (x21 as u64).wrapping_mul(8u64) as usize / 8;
		x19[t29] = t28;
		let t30 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = i3c6dc8bcdedbe1e6(l, lid0, splat(u32::MAX), x16);
	x23 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t31 = live;
	loop {
		let t32 = iota(x24);
		let t33 = clt_r(t32, x22);
		t31 = and_r(t31, t33);
		if !any(&t31) { break; }
		let t34 = if618bfd2adfeebd2(l, lid0, t31, x16, t32);
		let t35: [uint32x4_t; 8] = lo(t34);
		i74818321ce453b20(l, lid0, t31, x15, t35, &mut x19);
		let t36 = and_r(t31, live);
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t37 = live;
	loop {
		let t38 = iota(x25);
		let t39 = clt_r(t38, x23);
		t37 = and_r(t37, t39);
		if !any(&t37) { break; }
		let t40 = i291654860ddab53b(l, lid0, t37, arg0, x17, t38);
		let t41: [uint32x4_t; 8] = lo(t40);
		let t42 = add64(x20, cat_w(t41, [Z; 8]));
		x20 = bsl_w(t37, t42, x20);
		let t43 = and_r(t37, live);
		x25 = x25.wrapping_add(x10);
	}
	x20 = i6862ea4977790119(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		if !(x26 < 8u32) { break; }
		let t44 = (x26 as u64).wrapping_mul(8u64) as usize / 8;
		x27 = i6862ea4977790119(l, lid0, 0u32, x19[t44], x9, x10, arg8);
		if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		} else {
			let t45 = iota(x9);
			let t46 = ceq_r(t45, t0);
			let t47 = and_r(live, t46);
			{
				let t48 = add64(x27, x20);
				let t49 = add64(x18, splat64(320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64));
				let t50: [usize; 32] = core::array::from_fn(|j| t27[j].wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64) as u64 as usize));
				sta_u64(t49, t47, t48);
			}
		}
		let t51 = x26;
		x26 = x26.wrapping_add(1u32);
	}
}

/// `merge_segments_inner`.
#[inline(never)]
pub(super) unsafe fn i632b4755286d2197(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ic1a159f529d64ab2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i98ee053a308c1eb4(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		i824ef4def977630c(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `killed_above`.
#[inline(never)]
pub(super) unsafe fn i6365ee4544a4894f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = i5f8c4d73d0a3e264(l, lid0, t0, x0b.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x0i, x2, x3);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `rr_next`.
#[inline(never)]
pub(super) unsafe fn i637701ddcd8f5bb7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = iba1d65252579dab3(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = iba1d65252579dab3(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t3 = clt_r(x3, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `sk_decode_cleared`.
#[inline(never)]
pub(super) unsafe fn i63cc125fe7784318(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x4 = ib735f27ca09ff4e2(l, lid0, live, x0, x1, x2, x3, 1i32 != 0);
	let t0 = mvn_r(x4);
	let t1 = and_r(t0, live);
	if any(&t1) {
		i769e57a0a3b89a76(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i63f48eede1cf0390(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(56u64));
	let t1 = lda_u64(t0, live);
	if632f7a3d9b781d3(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i1aae886c4512f3bb(l, lid0, live, t2, x1, x2);
	return res;
}

/// `k0_pass_stmts_inner`.
#[inline(never)]
pub(super) unsafe fn i65392882eeebcbc4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [[Z; 8]; 9];
	let [mut x15, mut x16, mut x17] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = ia80f21088587b443(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = ibc33ca054547fb87(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	x19 = i394eac75ede6698c(l, lid0, splat(u32::MAX), x15, x18);
	let t23 = i3ca098e3b64bf091(l, lid0, splat(u32::MAX), x18);
	let t24 = cgt_r(x19, t0);
	let mut t25 = [Z; 8];
	let t26 = mvn_r(t24);
	{
		t25 = bsl_r(t24, x19, t25);
	}
	{
		let t27 = splat(1u32);
		t25 = bsl_r(t26, t27, t25);
	}
	let t28 = splat(40u32);
	let t29 = mul_r(t28, t25);
	let t30 = add_r(t23, t29);
	let t31 = cat_w(lo(t30), [Z; 8]);
	let t32 = iae516e720b855b45(l, lid0, splat(u32::MAX), arg5, 2u32, t31);
	if !(t32) {
		return;
	}
	x20 = t0;
	x21 = 0u32;
	loop {
		let t33 = splat(x21);
		let t34 = clt_r(t33, x13);
		if !any(&t34) { break; }
		let t35 = add64(x15, splat64(400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64));
		let t36: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		x20 = add_r(x20, t37);
		let t38 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t39 = i85f3b3c772456681(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x23 = ifb29137c93a1c04d(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x24 = 0u32;
	loop {
		let t40 = splat(x24);
		let t41 = clt_r(t40, x23);
		if !any(&t41) { break; }
		x25 = x9.wrapping_add(x24);
		let t42 = iota(x25);
		let t43 = clt_r(t42, x23);
		let mut t44: [uint32x4_t; 8] = t43;
		if any(&t43) {
			let t45 = iota(0u32);
			let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(168)));
			let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(168)));
			let t48 = cat_w(lo(t46), lo(t47));
			let t49 = add64(splat64((t39.as_ptr() as *const u8) as usize as u64), t48);
			let t50 = cat_w(lo(t49), hi(t49));
			let t51 = ieb4b311b818146b3(l, lid0, t43, t50, t42);
			t44 = bsl_r(t43, t51, t44);
		}
		x26 = t44;
		let mut t52 = [Z; 8];
		let t53 = mvn_r(x26);
		{
			let t54 = splat(1u32);
			t52 = bsl_r(x26, t54, t52);
		}
		{
			t52 = bsl_r(t53, t0, t52);
		}
		let t55 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t52, x9, x10, arg8);
		let t56 = iota(0u32);
		x27_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x27_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		{
			let t57 = i3ca098e3b64bf091(l, lid0, x26, x18);
			let t58 = i394eac75ede6698c(l, lid0, x26, x15, x18);
			let t59 = splat(32u32);
			let t60 = mul_r(t59, t58);
			let t61 = add_r(t57, t60);
			let t62 = add_r(x20, x27_0);
			let t63 = splat(2u32);
			let t64 = mul_r(t63, t62);
			let t65 = add_r(t64, t0);
			let t66 = splat(4u32);
			let t67 = mul_r(t66, t65);
			let t68 = add_r(t61, t67);
			let t69: [uint32x4_t; 8] = lo(t68);
			let t70 = add64(x15, cat_w(t69, [Z; 8]));
			sta_u32(t70, x26, x13);
			let t71 = i3ca098e3b64bf091(l, lid0, x26, x18);
			let t72 = i394eac75ede6698c(l, lid0, x26, x15, x18);
			let t73 = mul_r(t59, t72);
			let t74 = add_r(t71, t73);
			let t75 = add_r(x20, x27_0);
			let t76 = mul_r(t63, t75);
			let t77 = splat(1u32);
			let t78 = add_r(t76, t77);
			let t79 = mul_r(t66, t78);
			let t80 = add_r(t74, t79);
			let t81: [uint32x4_t; 8] = lo(t80);
			let t82 = add64(x15, cat_w(t81, [Z; 8]));
			sta_u32(t82, x26, t42);
		}
		x20 = add_r(x20, x27_4);
		x24 = x24.wrapping_add(x10);
	}
}

/// `sk_vlen`.
#[inline(never)]
pub(super) unsafe fn i65691894e97b70aa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		let t0 = ge64(x0, splat64(128u64));
		let t1 = and_r(t0, live);
		if !any(&t1) { break; }
		let t2 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `merge_sort_items_n`.
#[inline(never)]
pub(super) unsafe fn i65917703b011995c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = i3bbee7cf94eadfa5(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `k0_docs`.
#[inline(always)]
pub(super) unsafe fn i65978f932063dead(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = ifc3b415854bb4f11(l, lid0, live, t0, t1);
	return res;
}

/// `consolidate_ranges_inner`.
#[inline(never)]
pub(super) unsafe fn i65cfb76baac4ae8e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ic1a159f529d64ab2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i98ee053a308c1eb4(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifc3b415854bb4f11(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i78ad720d6cd5c0eb(l, lid0, live, t23, t25, t30);
		let t32 = if10ad79210918743(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = splat(8u32);
		let t34 = add_r(t32, t33);
		let t35 = clt_r(x9, t34);
		let t36 = and_r(live, t35);
		if any(&t36) {
			let t37 = if10ad79210918743(l, lid0, t36, t10.as_ptr() as *const u8, 0u32);
			let t38 = i1247c69c0756d331(l, lid0, t36, x12, t37);
			i7051985969fea662(l, lid0, t36, x12, t31.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = i700a268a2eaa4296(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t43 = mul_r(t41, t42);
		let t44 = clt_r(x9, t43);
		let t45 = and_r(live, t44);
		if any(&t45) {
			let t46 = i32c6edf0058cd6df(l, lid0, t45, t10.as_ptr() as *const u8, 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t51, 40);
			let t53 = i2f55bcabb67d7702(l, lid0, t45, t48, t1, t50, t52);
			i3aaea964bd572705(l, lid0, t45, x12, t31.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `clif_f16_side`.
#[inline(never)]
pub(super) unsafe fn i65d3d057ff1daf27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = idbcfc6e26d9707bc(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = idbcfc6e26d9707bc(l, lid0, live, x0, &mut (*x1), t1);
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
	let t2 = splat(4u32);
	let t3 = mul_r(x6, t2);
	let t4 = ifec17e16d6a74b54(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = mul_r(x6, t2);
	let t6 = add_r(t5, t2);
	let t7 = ifec17e16d6a74b54(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = idbcfc6e26d9707bc(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = add_r(t8, t9);
	x9 = core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))));
	let t11 = mul_r(x6, t2);
	let t12 = sub_r(x9, t11);
	x10 = ic66877c3eb8a5d9c(l, lid0, live, t2, t12);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))));
	let t14 = splat(3u32);
	x11 = and_r(t13, t14);
	let t15 = [Z; 8];
	let t16 = ceq_r(x11, t15);
	let mut t17 = [Z; 8];
	let t18 = and_r(live, t16);
	let t19 = bic_r(live, t16);
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = sub_r(x11, t20);
		let t22 = splat(2u32);
		let t23 = mul_r(t22, t21);
		let t24 = add_r(x7, t23);
		let t25 = ic66877c3eb8a5d9c(l, lid0, t19, t24, x8);
		let t26 = ifec17e16d6a74b54(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t27: [uint32x4_t; 8] = lo(t26);
		t17 = bsl_r(t19, t27, t17);
	}
	x12 = t17;
	let t28 = splat(2u32);
	let t29 = mul_r(t28, x11);
	let t30 = add_r(x7, t29);
	let t31 = ic66877c3eb8a5d9c(l, lid0, live, t30, x8);
	let t32 = ifec17e16d6a74b54(l, lid0, live, x0, &mut (*x1), x4, t31, 2u32);
	x13 = lo(t32);
	let t33 = mul_r(t28, x10);
	x14 = add_r(x7, t33);
	x15 = and_r(x3, t9);
	x16 = 9259542123273814144u64;
	let t34: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t34, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t35 = live;
	loop {
		let t36 = clt_r(x19, x13);
		t35 = and_r(t35, t36);
		if !any(&t35) { break; }
		let t37 = add_r(x14, x19);
		let t38 = ic66877c3eb8a5d9c(l, lid0, t35, t37, x8);
		x20 = ifec17e16d6a74b54(l, lid0, t35, x0, &mut (*x1), x4, t38, 8u32);
		let t39 = orr_r(x20, splat64(x16));
		let t40 = and_r(x17, splat64(!x16));
		x21 = sub64(t39, t40);
		let t41: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t42 = and_r(t41, x17);
		let t43 = eor_r(x20, x17);
		let t44 = mvn_r(t43);
		let t45 = mvn_r(x21);
		let t46 = and_r(t44, t45);
		let t47 = orr_r(t42, t46);
		x22 = and_r(splat64(x16), t47);
		x23 = sub_r(x13, x19);
		let t48 = splat(8u32);
		let t49 = cge_r(x23, t48);
		let mut t50 = [Z; 16];
		let t51 = and_r(t35, t49);
		let t52 = bic_r(t35, t49);
		{
			t50 = bsl_w(t51, x22, t50);
		}
		{
			let t53 = mul_r(t48, x23);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55 = shlv64(splat64(1u64), t54);
			let t56 = sub64(t55, splat64(1u64));
			let t57 = and_r(x22, t56);
			t50 = bsl_w(t52, t57, t50);
		}
		let t58 = ia1bd8feb13b3d0d8(l, lid0, t35, t50);
		let t59 = add_r(x18, t58);
		x18 = bsl_r(t35, t59, x18);
		let t60 = and_r(t35, live);
		x19 = add_r(x19, t48);
	}
	x12 = x18;
	let t61 = idbcfc6e26d9707bc(l, lid0, live, x0, &mut (*x1), 16u32);
	let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t61[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32))));
	let t63 = splat(15u32);
	x24 = and_r(t62, t63);
	let t64 = splat(1u32);
	let t65 = sub_r(x10, t64);
	let t66 = mul_r(t28, t65);
	let t67 = add_r(x7, t66);
	let t68 = ic66877c3eb8a5d9c(l, lid0, live, t67, x8);
	let t69 = ifec17e16d6a74b54(l, lid0, live, x0, &mut (*x1), x4, t68, 2u32);
	x25 = lo(t69);
	let t70 = add_r(x14, x25);
	let t71 = mul_r(x12, x24);
	let t72 = add_r(t70, t71);
	x26 = ic66877c3eb8a5d9c(l, lid0, live, t72, x8);
	let t73 = ifec17e16d6a74b54(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t74 = ifa34b49ebd70137e(l, lid0, live, x24);
	res = and_r(t73, t74);
	return res;
}

/// `runs_get`.
#[inline(never)]
pub(super) unsafe fn i660936b70cfa89db(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x2);
	let t2 = splat(472u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = add_r(t6, x2);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x0, cat_w(t8, [Z; 8]));
	let t10 = lda_u8(t9, live);
	let t11 = [Z; 8];
	let t12 = cne_r(t10, t11);
	let mut t13 = [Z; 16];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		let t16 = mul_r(t0, x1);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(x3, cat_w(t17, [Z; 8]));
		let t19 = add64(x0, t18);
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = mul_r(t21, x1);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x3, cat_w(t23, [Z; 8]));
		let t25 = add64(x0, t24);
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `order_fences_items_inner`.
#[inline(never)]
pub(super) unsafe fn i6648969dfb7ef2cb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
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
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = i14d017ee9ad21553(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_count_inner`.
#[inline(never)]
pub(super) unsafe fn i66b25b8c49eda28f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x14 = [[0u8; 136]; 32];
	let mut x8: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x19] = [[Z; 8]; 7];
	let [mut x16, mut x17, mut x18] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = splat(4294967295u32);
		x12 = t11;
		let t12 = x10.as_mut_ptr() as *const u8;
		x13 = i6e9817b1f1304ac4(l, lid0, live, arg0, arg1, arg2, x9, t12, 0u32, &mut x11);
		let t13 = words8(live);
		for j in 0..32 { if t13[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t14 = words8(live);
		for j in 0..32 { if t14[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t15 = iota(0u32);
		let t16 = words8(t15);
		stj_u32(live, t0, |j| ((x14.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 136));
		let t17 = words8(live);
		for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t18 = words8(t15);
		stj_u32(live, t0, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 136));
		let t19 = words8(live);
		for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t20 = splat64(0u64);
		let t21 = words8(t15);
		stj_u64(live, t20, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t21[j] as usize * 136));
		let t22 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t23 = words8(t15);
		stj_u8(live, t22, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat(0i32 as u32);
		let t25 = words8(t15);
		stj_u32(live, t24, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t25[j] as usize * 136));
		let t26 = x10.as_mut_ptr() as *const u8;
		let t27 = x14.as_mut_ptr() as *const u8;
		x15 = id198acfe57832fae(l, lid0, live, t26, 0u32, t27, 0u32, x13, &mut x12);
		let t28 = splat64(arg0 as usize as u64);
		let t29 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ifc3b415854bb4f11(l, lid0, live, t28, t29);
		let t30 = addrs_w(x16, live);
		x17 = i65978f932063dead(l, lid0, live, arg0, arg2);
		let t31 = addrs_w(x17, live);
		let t32 = splat64(arg0 as usize as u64);
		let t33 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = ifc3b415854bb4f11(l, lid0, live, t32, t33);
		let t34 = addrs_w(x18, live);
		x19 = ifa3c062e7d5a68c9(l, lid0, live, x17);
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t35 = ix_on(live, t15);
			let t36 = ld_u32((x14.as_mut_ptr() as *const u8).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *const u8, t35, 136);
			let t37 = i3ca098e3b64bf091(l, lid0, live, x19);
			let t38 = splat(8u32);
			let t39 = mul_r(t38, x9);
			let t40 = splat(x20);
			let t41 = add_r(t39, t40);
			let t42 = splat(4u32);
			let t43 = mul_r(t42, t41);
			let t44 = add_r(t37, t43);
			let t45: [uint32x4_t; 8] = lo(t44);
			let t46 = add64(x16, cat_w(t45, [Z; 8]));
			sta_u32(t46, live, t36);
			let t47 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t48 = cne_r(x15, t11);
		let t49 = and_r(live, t48);
		{
			let t50 = i3ca098e3b64bf091(l, lid0, t49, x19);
			let t51 = splat(8u32);
			let t52 = mul_r(t51, x9);
			let t53 = add_r(t52, t0);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, t53);
			let t56 = add_r(t50, t55);
			let t57: [uint32x4_t; 8] = lo(t56);
			let t58 = add64(x16, cat_w(t57, [Z; 8]));
			sta_u32(t58, t49, t11);
		}
	}
}

/// `clif_f16_parent_step`.
#[inline(never)]
pub(super) unsafe fn i66e71ee808cc1f3f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = sub_r(x2, t4);
		x4 = i444cc91c20f6174f(l, lid0, live, x0, x1, x3);
		let t5 = and_r(lo(x4), t4);
		let t6 = eq64(cat_w(t5, [Z; 8]), splat64(0u64));
		let t7 = and_r(live, t6);
		{
			let t8 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t7, t8, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t9 = shr64(x4, 2u64 as u32);
			x5 = lo(t9);
			let t10 = sub_r(x5, t4);
			let t11 = cge_r(t10, x2);
			let t12 = and_r(live, t11);
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = bic_r(live, t12);
			}
			if any(&live) {
				x6 = sub_r(x2, x5);
				let t14 = splat(2u32);
				let t15 = and_r(lo(x4), t14);
				let t16 = ne64(cat_w(t15, [Z; 8]), splat64(0u64));
				let t17 = and_r(live, t16);
				{
					let t18 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t17, t18, res);
					live = bic_r(live, t17);
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = and_r(live, t19);
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = bic_r(live, t20);
					}
					if any(&live) {
						let t22: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t23 = splat(t22 as u32);
						let t24 = splat((t22 >> 32) as u32);
						let t25 = orr_r(t23, x6);
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i67a5a0cc289dbe8d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i84917fad0ec6b54e(l, lid0, live, x0, x1, x2);
	let t1 = id98c1ebc14e880b5(l, lid0, live, x0, t0);
	res = i3f4d245b0d082492(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `cache_index_one`.
#[inline(never)]
pub(super) unsafe fn i684c01982c996425(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x5: [[uint32x4_t; 8]; 4] = [[Z; 8]; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i957dd3e86c77cd55(l, lid0, live, x0);
	x3 = i8d3a53570ff4dfc9(l, lid0, live, x0);
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x4 = lda_u32(t3, live);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t4 = ib035e9504b977730(l, lid0, live, x0, x1, x6);
		let t5 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		x5[t5] = bsl_r(live, t4, x5[t5]);
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t7: [uint32x4_t; 8] = lo(x1);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	let t9 = lda_u32(t8, live);
	let t10 = ie7f36f9b45c52ad8(l, lid0, live, t9, x4, &mut x5);
	let t11 = splat(1u32);
	let t12 = sub_r(x2, t11);
	x7 = and_r(t10, t12);
	let mut t13 = live;
	loop {
		let t14 = bits(&t13);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = words16(x0);
				let mut x0_j: *const u8 = ((t16[32 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8;
				let t17 = words8(x2);
				let mut x2_j: u32 = t17[j];
				let t18 = words8(x3);
				let mut x3_j: u32 = t18[j];
				let t19 = words8(x7);
				let mut x7_j: u32 = t19[j];
				loop {
					if !((x0_j.wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2_j.wrapping_sub(1u32);
				}
				let mut t20 = words8(x7);
				t20[j] = x7_j as u32;
				x7 = regs8(t20);
			}
			break;
		}
		let t21 = mul_r(t0, x7);
		let t22 = add_r(x3, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		let t25 = lda_u32(t24, t13);
		let t26 = [Z; 8];
		let t27 = cne_r(t25, t26);
		t13 = and_r(t13, t27);
		if !any(&t13) { break; }
		let t28 = add_r(x7, t11);
		let t29 = sub_r(x2, t11);
		let t30 = and_r(t28, t29);
		x7 = bsl_r(t13, t30, x7);
	}
	let t31 = mul_r(t0, x7);
	let t32 = add_r(x3, t31);
	let t33: [uint32x4_t; 8] = lo(t32);
	let t34 = add64(x0, cat_w(t33, [Z; 8]));
	sta_u32(t34, live, x1);
	let t35 = add64(x0, splat64(368u64));
	let t36 = lda_u64(t35, live);
	let t37 = add64(t36, splat64(1u64));
	let t38 = add64(x0, splat64(368u64));
	sta_u64(t38, live, t37);
}

/// `ukl_tg_reduce64`.
#[inline(never)]
pub(super) unsafe fn i6862ea4977790119(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x5 = x2 & 31u32;
	x6 = x2 >> 5;
	x7 = x3.checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		let t0 = ieac2013e8e57999d(l, lid0, x1, x8);
		x1 = ie71897ca453534d2(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 31))) {
	} else {
		let t1 = iota(x5);
		let t2 = [Z; 8];
		let t3 = ceq_r(t1, t2);
		let t4 = and_r(live, t3);
		{
			let t5: [uint32x4_t; 8] = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: [uint32x4_t; 8] = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = i7b7c85acc02c2f8d(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `merge_rowsout_items_inner`.
#[inline(never)]
pub(super) unsafe fn i6875e3d65fe14347(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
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
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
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
					let t11 = i4d5ca257792c5500(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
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

/// `sk_labels_begin`.
#[inline(never)]
pub(super) unsafe fn i6906c8b0920887e2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = splat64(128u64);
	sta_u64(t0, live, t1);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		let t2 = add64(x0, splat64(18768u64));
		let t3 = add64(t2, splat64((x1 as u64).wrapping_mul(16u64)));
		let t4 = add64(t3, splat64(0u64.wrapping_mul(8u64)));
		let t5 = splat64((-1i64) as u64);
		sta_u64(t4, live, t5);
		let t6 = add64(x0, splat64(18768u64));
		let t7 = add64(t6, splat64((x1 as u64).wrapping_mul(16u64)));
		let t8 = add64(t7, splat64(1u64.wrapping_mul(8u64)));
		let t9 = splat64(0i64 as u64);
		sta_u64(t8, live, t9);
		let t10 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t11 = add64(x0, splat64(72u64));
	let t12 = splat64(0u64);
	sta_u64(t11, live, t12);
	let t13 = add64(x0, splat64(64u64));
	sta_u64(t13, live, t12);
	let t14 = add64(x0, splat64(56u64));
	sta_u64(t14, live, t12);
	let t15 = add64(x0, splat64(8u64));
	let t16 = splat64(2u64);
	sta_u64(t15, live, t16);
	let t17 = add64(x0, splat64(16u64));
	let t18 = splat64(18446744073709551615u64);
	sta_u64(t17, live, t18);
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn i6958df1de2a08bdf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = add64(x0, splat64(8u64));
	let t5: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = add64(x0, splat64(32u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i3cadeb3d07e16505(l, lid0, live, t6, t7, x1);
	let t9 = add64(x0, splat64(8u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = add64(x0, splat64(32u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i14251cddaa567023(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 32];
	let t15 = words16(x2_0);
	let t16 = words8(x2_8);
	let t17 = words8(x2_12);
	for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `text_same`.
#[inline(never)]
pub(super) unsafe fn i69820ae571640405(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i04e905d9d6113329(l, lid0, live, x0b, x0i);
	let t1 = i04e905d9d6113329(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = and_r(t2, t3);
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40)));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40)));
		let t7 = cat_w(lo(t5), lo(t6));
		let t8 = add64(splat64((t0.as_ptr() as *const u8) as usize as u64), t7);
		let t9 = cat_w(lo(t8), hi(t8));
		x4 = i8ba273ac94edb24d(l, lid0, t2, t9);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x5 = i8ba273ac94edb24d(l, lid0, t2, t14);
		let t15 = cne_r(x4, x5);
		let t16 = and_r(t2, t15);
		{
			let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t17, res);
			live = bic_r(live, t16);
		}
		let t18 = and_r(t2, live);
		if any(&t18) {
			let t19 = splat(0i32 as u32);
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t19[r])));
			let t21 = and_r(t18, t20);
			{
				let t22 = splat((-1i32) as u32);
				let t23 = ceq_r(x4, t22);
				res = bsl_r(t21, t23, res);
				live = bic_r(live, t21);
			}
		}
		let t24 = and_r(t2, live);
		t2 = and_r(t2, live);
	}
	res
}

/// `clif_rel_group_row`.
#[inline(never)]
pub(super) unsafe fn i6a1f9715f4790f56(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t1 = add64(x0, splat64(x4.wrapping_add(112u64)));
	x7 = lda_u32(t1, live);
	x8 = sx64(x7);
	x9 = x4.wrapping_add(112u64);
	x10 = x9 & 18446744073709551608u64;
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

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i6bbaf536519a0cad(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i84917fad0ec6b54e(l, lid0, live, x0, x1, x2);
	let t1 = id98c1ebc14e880b5(l, lid0, live, x0, t0);
	res = ib9e7dfcce713ad36(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `probe_next`.
#[inline(never)]
pub(super) unsafe fn i6bd205b451bb5546(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let mut t2 = [Z; 8];
		let mut t3 = t0;
		loop {
			let t4 = add64(x0, splat64(104u64));
			let t5 = lda_u32(t4, t3);
			let t6 = add64(x0, splat64(108u64));
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = and_r(t3, t8);
			if !any(&t3) { break; }
			let mut t9 = [Z; 8];
			let t10 = add64(x0, splat64(96u64));
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t3, t13);
			let t16 = bic_r(t3, t13);
			if any(&t15) {
				let t17 = add64(x0, splat64(8u64));
				let t18 = lda_u64(t17, t15);
				let t19 = add64(x0, splat64(100u64));
				let t20 = lda_u32(t19, t15);
				let t21 = add64(x0, splat64(104u64));
				let t22 = lda_u32(t21, t15);
				let t23: [uint32x4_t; 8];
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words16(t18);
					let t26 = words8(t20);
					let t27 = words8(t22);
					let mut t28 = [0u32; 32];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((t25[32 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = i6a1f9715f4790f56(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = i6a1f9715f4790f56(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = add64(x0, splat64(104u64));
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = add64(x0, splat64(104u64));
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = add_r(t37, t12);
			sta_u32(t36, t3, t39);
			let t40 = add64(x0, splat64(8u64));
			let t41 = add64(t40, splat64(32u64));
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = add64(x0, splat64(8u64));
			let t45 = add64(t44, splat64(36u64));
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = orr_r(t43, t47);
			let t49 = and_r(t3, t48);
			if any(&t49) {
				t9 = orr_r(t9, t49);
			}
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r]));
			if any(&t50) {
				let t51 = add64(x0, splat64(8u64));
				let t52 = add64(x0, splat64(92u64));
				let t53 = lda_u32(t52, t50);
				let t54 = i63f48eede1cf0390(l, lid0, t50, t51, x1, t53);
				let t55 = add64(x0, splat64(72u64));
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = and_r(t50, t57);
				if any(&t58) {
					let t59 = add64(x0, splat64(96u64));
					let t60 = lda_u32(t59, t58);
					let t61 = [Z; 8];
					let t62 = ceq_r(t60, t61);
					let t63 = and_r(t58, t62);
					{
						let t64 = add64(x0, splat64(108u64));
						let t65 = lda_u32(t64, t63);
						let t66 = add64(x0, splat64(104u64));
						sta_u32(t66, t63, t65);
					}
					t9 = orr_r(t9, t58);
				}
				let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r]));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = add64(x0, splat64(80u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(80u64 as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = add64(x0, splat64(84u64));
					let t74: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(84u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = add64(x0, splat64(8u64));
					let t77: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(8u64 as u64 as usize));
					let t78 = i8c96798cc2f1d96c(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = and_r(t67, t78);
					{
						res = bsl_r(t79, x1, res);
						live = bic_r(live, t79);
					}
				}
			}
			t3 = and_r(t3, live);
		}
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
		if any(&t80) {
			let t81 = add64(x0, splat64(88u64));
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = and_r(t80, t84);
			{
				res = bsl_r(t85, t83, res);
				live = bic_r(live, t85);
			}
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r]));
			if any(&t86) {
				let t87 = add64(x0, splat64(88u64));
				let t88 = lda_u32(t87, t86);
				ic0b39a71916a7e97(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `atoms_end`.
#[inline(never)]
pub(super) unsafe fn i6c23d56ae90451b9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = i394f468b676d9b28(l, lid0, live, x0b, x0i, 64u32, 8u32);
	let t4 = mul64(splat64(8u64), x1);
	let t5 = add64(t3, t4);
	let t6 = add64(t2, t5);
	res = lda_u64(t6, live);
	return res;
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn i6d08a8104d461358(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = ie07bdefa585e067a(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = i7f4221e07b5e2434(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 32];
	let t6 = words16(x2_0);
	let t7 = words8(x2_8);
	let t8 = words8(x2_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `cache_sizes`.
#[inline(never)]
pub(super) unsafe fn i6d9827d475a11cdb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = [Z; 8];
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r]));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r]));
	let t9 = cat_w(t7, t8);
	let t10 = add64(splat64((x2.as_mut_ptr() as *const u8) as usize as u64), t9);
	let t11 = cat_w(lo(t10), hi(t10));
	res = i4d462fd20ec2dedc(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `rr_number`.
#[inline(never)]
pub(super) unsafe fn i6df0c0e0e32fd8f5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(x0b as usize as u64), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i068857783951e6bd(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = bic_r(live, t9);
	}
	if any(&live) {
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = add64(splat64(x0b as usize as u64), t13);
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = ib4739bd6887624cb(l, lid0, live, t15, x1);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		x3_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t18, 24);
		let t19 = addrs_w(x3_0, live);
		let t20 = ix_on(live, t17);
		x3_8 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 24);
		let t21 = ix_on(live, t17);
		x3_12 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(12) as *const u8, t21, 24);
		x4 = x3_8;
		let t22 = clt_r(x4, x3_12);
		let t23: [uint32x4_t; 8] = lo(x4);
		let t24 = add64(x3_0, cat_w(t23, [Z; 8]));
		let t25 = lda_u8(t24, live);
		let t26 = splat(45i32 as u32);
		let t27 = ceq_r(t25, t26);
		x5 = and_r(t22, t27);
		let t28 = clt_r(x4, x3_12);
		let t29: [uint32x4_t; 8] = lo(x4);
		let t30 = add64(x3_0, cat_w(t29, [Z; 8]));
		let t31 = lda_u8(t30, live);
		let t32 = ceq_r(t31, t26);
		let t33: [uint32x4_t; 8] = lo(x4);
		let t34 = add64(x3_0, cat_w(t33, [Z; 8]));
		let t35 = lda_u8(t34, live);
		let t36 = splat(43i32 as u32);
		let t37 = ceq_r(t35, t36);
		let t38 = orr_r(t32, t37);
		let t39 = and_r(t28, t38);
		let t40 = and_r(live, t39);
		{
			let t41 = x4;
			x4 = sub_r(x4, t40);
		}
		let t42 = ceq_r(x4, x3_12);
		let t43 = and_r(live, t42);
		{
			let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t43, t44, res);
			live = bic_r(live, t43);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t45 = [Z; 16];
			let t46 = and_r(live, x5);
			let t47 = bic_r(live, x5);
			{
				let t48 = splat64(9223372036854775808u64);
				t45 = bsl_w(t46, t48, t45);
			}
			{
				let t49 = splat64(9223372036854775807u64);
				t45 = bsl_w(t47, t49, t45);
			}
			x7 = t45;
			let mut t50 = live;
			loop {
				let t51 = clt_r(x4, x3_12);
				t50 = and_r(t50, t51);
				if !any(&t50) { break; }
				let t52: [uint32x4_t; 8] = lo(x4);
				let t53 = add64(x3_0, cat_w(t52, [Z; 8]));
				let t54 = lda_u8(t53, t50);
				let t55 = splat(48u32);
				x8 = sub_r(t54, t55);
				let t56 = splat(9u32);
				let t57 = cgt_r(x8, t56);
				let t58: [uint32x4_t; 8] = lo(x8);
				let t59 = sub64(x7, cat_w(t58, [Z; 8]));
				let t60 = splat(10u32);
				let (mut t61xl, mut t61xh, mut t61yl, mut t61yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
				vst1q_u32(t61xl.as_mut_ptr().add(0), t59[0]); vst1q_u32(t61xh.as_mut_ptr().add(0), t59[8]); vst1q_u32(t61yl.as_mut_ptr().add(0), t60[0]); vst1q_u32(t61yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(4), t59[1]); vst1q_u32(t61xh.as_mut_ptr().add(4), t59[9]); vst1q_u32(t61yl.as_mut_ptr().add(4), t60[1]); vst1q_u32(t61yh.as_mut_ptr().add(4), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(8), t59[2]); vst1q_u32(t61xh.as_mut_ptr().add(8), t59[10]); vst1q_u32(t61yl.as_mut_ptr().add(8), t60[2]); vst1q_u32(t61yh.as_mut_ptr().add(8), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(12), t59[3]); vst1q_u32(t61xh.as_mut_ptr().add(12), t59[11]); vst1q_u32(t61yl.as_mut_ptr().add(12), t60[3]); vst1q_u32(t61yh.as_mut_ptr().add(12), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(16), t59[4]); vst1q_u32(t61xh.as_mut_ptr().add(16), t59[12]); vst1q_u32(t61yl.as_mut_ptr().add(16), t60[4]); vst1q_u32(t61yh.as_mut_ptr().add(16), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(20), t59[5]); vst1q_u32(t61xh.as_mut_ptr().add(20), t59[13]); vst1q_u32(t61yl.as_mut_ptr().add(20), t60[5]); vst1q_u32(t61yh.as_mut_ptr().add(20), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(24), t59[6]); vst1q_u32(t61xh.as_mut_ptr().add(24), t59[14]); vst1q_u32(t61yl.as_mut_ptr().add(24), t60[6]); vst1q_u32(t61yh.as_mut_ptr().add(24), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(28), t59[7]); vst1q_u32(t61xh.as_mut_ptr().add(28), t59[15]); vst1q_u32(t61yl.as_mut_ptr().add(28), t60[7]); vst1q_u32(t61yh.as_mut_ptr().add(28), Z);
				for j in 0..32 { let q = (((t61xh[j] as u64) << 32 | t61xl[j] as u64) as u64).checked_div(((t61yh[j] as u64) << 32 | t61yl[j] as u64) as u64).unwrap_or(0) as u64; t61xl[j] = q as u32; t61xh[j] = (q >> 32) as u32; }
				let t62: [uint32x4_t; 8] = [vld1q_u32(t61xl.as_ptr().add(0)), vld1q_u32(t61xl.as_ptr().add(4)), vld1q_u32(t61xl.as_ptr().add(8)), vld1q_u32(t61xl.as_ptr().add(12)), vld1q_u32(t61xl.as_ptr().add(16)), vld1q_u32(t61xl.as_ptr().add(20)), vld1q_u32(t61xl.as_ptr().add(24)), vld1q_u32(t61xl.as_ptr().add(28))];
				let t63: [uint32x4_t; 8] = [vld1q_u32(t61xh.as_ptr().add(0)), vld1q_u32(t61xh.as_ptr().add(4)), vld1q_u32(t61xh.as_ptr().add(8)), vld1q_u32(t61xh.as_ptr().add(12)), vld1q_u32(t61xh.as_ptr().add(16)), vld1q_u32(t61xh.as_ptr().add(20)), vld1q_u32(t61xh.as_ptr().add(24)), vld1q_u32(t61xh.as_ptr().add(28))];
				let t64 = cat_w(t62, t63);
				let t65 = lt64(t64, x6);
				let t66 = orr_r(t57, t65);
				let t67 = and_r(t50, t66);
				{
					let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t67, t68, res);
					live = bic_r(live, t67);
				}
				let t69 = and_r(t50, live);
				if any(&t69) {
					let t70 = mul64(x6, splat64(10u64));
					let t71: [uint32x4_t; 8] = lo(x8);
					let t72 = add64(t70, cat_w(t71, [Z; 8]));
					x6 = bsl_w(t69, t72, x6);
				}
				let t73 = and_r(t50, live);
				let t74 = splat(1u32);
				let t75 = add_r(x4, t74);
				let t76 = x4;
				x4 = t75;
				t50 = and_r(t50, live);
			}
			if any(&live) {
				let mut t77 = [Z; 16];
				let t78 = and_r(live, x5);
				let t79 = bic_r(live, x5);
				{
					let t80 = sub64(splat64(0u64), x6);
					t77 = bsl_w(t78, t80, t77);
				}
				{
					t77 = bsl_w(t79, x6, t77);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t77, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t81 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t81, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn i6e33c392e724a9ad(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !any(&t15) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47 = i12a40eee111ae7c8(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 24);
		x6 = i12732fbfe8186825(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t63, 24);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 24);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 24);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(117i32 as u32);
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 24);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t89, 24);
				x7 = i12a40eee111ae7c8(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 24);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8) as usize as u64);
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i12732fbfe8186825(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i12732fbfe8186825(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32((10u32 & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `k0_item`.
#[inline(never)]
pub(super) unsafe fn i6e9817b1f1304ac4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32, x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = ifc3b415854bb4f11(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i65978f932063dead(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ifc3b415854bb4f11(l, lid0, live, t4, t5);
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
	(*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t22 = i5e34ef8aac590d6b(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t23 = words8(live);
	for j in 0..32 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t24 = ie796b11575408d11(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t25 = iota(x4i);
	let t26 = words8(t25);
	stj_u64(live, t24, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t26[j] as usize * 200));
	let t27 = add64(x6, splat64(384u64));
	let t28: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t30 = cat_w(lo(t29), [Z; 8]);
	let t31 = words8(t25);
	stj_u64(live, t30, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t31[j] as usize * 200));
	let t32 = add64(x6, splat64(388u64));
	let t33: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
	let t35 = cat_w(lo(t34), [Z; 8]);
	let t36 = words8(t25);
	stj_u64(live, t35, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t36[j] as usize * 200));
	let t37 = add64(x6, splat64(392u64));
	let t38: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
	let t40 = cat_w(lo(t39), [Z; 8]);
	let t41 = words8(t25);
	stj_u64(live, t40, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t41[j] as usize * 200));
	let t42 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t43 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t44 = mul_r(t9, t43);
	let t45 = add_r(t42, t44);
	let t46 = mul_r(t12, x3);
	let t47 = splat(1u32);
	let t48 = add_r(t46, t47);
	let t49 = mul_r(t16, t48);
	let t50 = add_r(t45, t49);
	let t51: [uint32x4_t; 8] = lo(t50);
	let t52 = add64(x6, cat_w(t51, [Z; 8]));
	res = lda_u32(t52, live);
	return res;
}

/// `consolidate_sketch_items_n`.
#[inline(never)]
pub(super) unsafe fn i6f69a71c4c64190c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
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
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = i30d1b532cad8bc1b(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = if10ad79210918743(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn i6f823dffac607d29(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x10 = [Z; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [[Z; 16]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = idf6a1afc47b8bfd1(l, lid0, live, x0b, x0i, 0u32);
	let t0 = idf6a1afc47b8bfd1(l, lid0, live, x0b, x0i, 32u32);
	x4 = add64(x3, t0);
	x5 = idf6a1afc47b8bfd1(l, lid0, live, x0b, x0i, 48u32);
	x6 = i394f468b676d9b28(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, x5);
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !any(&t1) { break; }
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
				let t27 = i846956a7de9a73a5(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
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

/// `text_in`.
#[inline(never)]
pub(super) unsafe fn i6fcd899a41850f80(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [[Z; 8]; 2];
	let mut x3_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x3_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x3_0, live);
	let t1 = [Z; 8];
	x3_8 = t1;
	x3_12 = t1;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	let t2 = addrs_w(x3_0, live);
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t3 = [[0u8; 24]; 32];
	let t4 = words16(x3_0);
	let t5 = words8(x3_8);
	let t6 = words8(x3_12);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t6[j]); (t3[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t3[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t3[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t3[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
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

/// `phase_ranges`.
#[inline(never)]
pub(super) unsafe fn i7051985969fea662(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [[Z; 16]; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = [Z; 8];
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
				let t4 = words8(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = words8(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = words8(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words8(x4);
				t8[j] = x4_j as u32;
				x4 = regs8(t8);
				let mut t9 = words8(x5);
				t9[j] = x5_j as u32;
				x5 = regs8(t9);
				let mut t10 = words8(x6);
				t10[j] = x6_j as u32;
				x6 = regs8(t10);
			}
			break;
		}
		let t11 = iota(x2i);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = add64(splat64(x2b.wrapping_add(12u64 as usize) as usize as u64), t14);
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t19 = cat_w(t17, t18);
		let t20 = add64(t16, t19);
		let t21 = lda_u32(t20, t1);
		let t22 = cge_r(x5, t21);
		t1 = and_r(t1, t22);
		if !any(&t1) { break; }
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = add64(splat64(x2b.wrapping_add(12u64 as usize) as usize as u64), t25);
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t30 = cat_w(t28, t29);
		let t31 = add64(t27, t30);
		let t32 = lda_u32(t31, t1);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t35);
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t40 = cat_w(t38, t39);
		let t41 = add64(t37, t40);
		let t42 = lda_u32(t41, t1);
		let t43 = mul_r(t32, t42);
		let t44 = add_r(x6, t43);
		x6 = bsl_r(t1, t44, x6);
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = add64(splat64(x2b.wrapping_add(12u64 as usize) as usize as u64), t47);
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t52 = cat_w(t50, t51);
		let t53 = add64(t49, t52);
		let t54 = lda_u32(t53, t1);
		let t55 = sub_r(x5, t54);
		x5 = bsl_r(t1, t55, x5);
		let t56 = x4;
		x4 = sub_r(x4, t1);
	}
	let t57 = iota(x2i);
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t60);
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
	let t65 = cat_w(t63, t64);
	let t66 = add64(t62, t65);
	let t67 = lda_u32(t66, live);
	let t68 = mul_r(x5, t67);
	x6 = add_r(x6, t68);
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = bits(&t69);
		if t70.count_ones() <= 2 {
			let mut t71 = t70;
			while t71 != 0 {
				let j = t71.trailing_zeros() as usize;
				t71 &= t71 - 1;
				let t72 = words8(x4);
				let mut x4_j: u32 = t72[j];
				let t73 = words8(x6);
				let mut x6_j: u32 = t73[j];
				let t74 = words16(x7);
				let mut x7_j: i64 = ((t74[32 + j] as u64) << 32 | t74[j] as u64) as i64;
				let t75 = words16(x8);
				let mut x8_j: i64 = ((t75[32 + j] as u64) << 32 | t75[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t76 = words16(x10);
				let mut x10_j: i64 = ((t76[32 + j] as u64) << 32 | t76[j] as u64) as i64;
				let t77 = words16(x11);
				let mut x11_j: i64 = ((t77[32 + j] as u64) << 32 | t77[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t78: i64;
					if ((x10_j) < (x7_j)) {
						t78 = x10_j;
					} else {
						t78 = x7_j;
					}
					x7_j = t78;
					let t79: i64;
					if ((x11_j) > (x8_j)) {
						t79 = x11_j;
					} else {
						t79 = x8_j;
					}
					x8_j = t79;
					let t80 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t81 = words16(x7);
				t81[j] = x7_j as u32;
				t81[32 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs16(t81);
				let mut t82 = words16(x8);
				t82[j] = x8_j as u32;
				t82[32 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs16(t82);
				let mut t83 = words16(x10);
				t83[j] = x10_j as u32;
				t83[32 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs16(t83);
				let mut t84 = words16(x11);
				t84[j] = x11_j as u32;
				t84[32 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs16(t84);
			}
			break;
		}
		let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t87);
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t92 = cat_w(t90, t91);
		let t93 = add64(t89, t92);
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96 = clt_r(t95, t94);
		t69 = and_r(t69, t96);
		if !any(&t69) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 40);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
		let t102 = splat(x9);
		let t103 = add_r(x6, t102);
		let t104 = splat(16u32);
		let t105 = mul_r(t104, t103);
		let t106 = add_r(t101, t105);
		let t107: [uint32x4_t; 8] = lo(t106);
		let t108 = add64(t99, cat_w(t107, [Z; 8]));
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 40);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 40);
		let t113 = splat(x9);
		let t114 = add_r(x6, t113);
		let t115 = mul_r(t104, t114);
		let t116 = add_r(t112, t115);
		let t117 = splat(8u32);
		let t118 = add_r(t116, t117);
		let t119: [uint32x4_t; 8] = lo(t118);
		let t120 = add64(t110, cat_w(t119, [Z; 8]));
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = [Z; 16];
		let t123 = and_r(t69, t121);
		let t124 = bic_r(t69, t121);
		{
			t122 = bsl_w(t123, x10, t122);
		}
		{
			t122 = bsl_w(t124, x7, t122);
		}
		x7 = bsl_w(t69, t122, x7);
		let t125 = lt64s(x8, x11);
		let mut t126 = [Z; 16];
		let t127 = and_r(t69, t125);
		let t128 = bic_r(t69, t125);
		{
			t126 = bsl_w(t127, x11, t126);
		}
		{
			t126 = bsl_w(t128, x8, t126);
		}
		x8 = bsl_w(t69, t126, x8);
		let t129 = and_r(t69, live);
		let t130 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
	let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = add64(splat64(x2b as usize as u64), t133);
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
	let t138 = cat_w(t136, t137);
	let t139 = add64(t135, t138);
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142 = add_r(t140, t141);
	x12 = ie820b1b77c50be08(l, lid0, live, x0, t142, 8u32);
	let t143 = splat(16u32);
	let t144 = mul_r(t143, x5);
	let t145 = add_r(x12, t144);
	let t146: [uint32x4_t; 8] = lo(t145);
	let t147 = add64(x0, cat_w(t146, [Z; 8]));
	sta_u64(t147, live, x7);
	let t148 = mul_r(t143, x5);
	let t149 = add_r(x12, t148);
	let t150 = splat(8u32);
	let t151 = add_r(t149, t150);
	let t152: [uint32x4_t; 8] = lo(t151);
	let t153 = add64(x0, cat_w(t152, [Z; 8]));
	sta_u64(t153, live, x8);
}

/// `sk_ranks_begin`.
#[inline(never)]
pub(super) unsafe fn i72518e0056b2782a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		let t0 = add64(x0, splat64(51536u64));
		let t1 = add64(t0, splat64((x1 as u64).wrapping_mul(4u64)));
		let t2 = [Z; 8];
		sta_u32(t1, live, t2);
		let t3 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn i73354a7e7a0b120f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		let t7 = splat64(0i64 as u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = add64(x0, splat64(48u64));
		let t9 = lda_u32(t8, t6);
		let t10 = i63f48eede1cf0390(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `consolidate_stats_items_n`.
#[inline(never)]
pub(super) unsafe fn i738fb6cb2101a5a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = if10ad79210918743(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = i1247c69c0756d331(l, lid0, t14, x8, t16);
		let t18: [uint32x4_t; 8];
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t23 = ia8460821a6031a8c(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i944fd9d5a3b9a4b2(l, lid0, t14, t17.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `merge_sketch_items_n`.
#[inline(never)]
pub(super) unsafe fn i73fbc67d3bdc32dc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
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
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = i30d1b532cad8bc1b(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = if10ad79210918743(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i7447a881960b4bc9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	ia0b96b35010500eb(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i1aae886c4512f3bb(l, lid0, live, t4, x1, x2);
	return res;
}

/// `room_add`.
#[inline(never)]
pub(super) unsafe fn i74818321ce453b20(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 16]; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i7d2e013aa2a0db10(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4 = add_r(x3, t3);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = add64(x0, cat_w(t5, [Z; 8]));
		x5 = lda_u32(t6, live);
		let mut t7 = live;
		loop {
			let t8 = splat(x4);
			let t9 = clt_r(t8, x5);
			let t10 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t11 = and_r(t9, t10);
			t7 = and_r(t7, t11);
			if !any(&t7) { break; }
			let t12 = (x4 as u64).wrapping_mul(8u64) as usize / 8;
			let t13 = splat(32u32);
			let t14 = add_r(x3, t13);
			let t15 = splat(4u32.wrapping_mul(x4));
			let t16 = add_r(t14, t15);
			let t17: [uint32x4_t; 8] = lo(t16);
			let t18 = add64(x0, cat_w(t17, [Z; 8]));
			let t19 = lda_u32(t18, t7);
			let t20: [uint32x4_t; 8] = lo(t19);
			let t21 = add64((*x2)[t12], cat_w(t20, [Z; 8]));
			(*x2)[t12] = bsl_w(t7, t21, (*x2)[t12]);
			let t22 = and_r(t7, live);
			let t23 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `same_cols`.
#[inline(never)]
pub(super) unsafe fn i754518466c51669d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: u32) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let t2 = splat64(arg0 as usize as u64);
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = i536f10874a7de857(l, lid0, t0, t2, t3, x2, t4);
		let t6 = splat(x6);
		let t7 = i660936b70cfa89db(l, lid0, t0, x3, x4, t6);
		let t8 = ne64(t5, t7);
		let t9 = and_r(t0, t8);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t0, live);
		let t12 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = bic_r(live, live);
	}
	res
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

/// `keys_of`.
#[inline(never)]
pub(super) unsafe fn i7607da738565e078(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = if10ad79210918743(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = iota(x0i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 40);
		let t7 = add64(t6, splat64(24u64));
		let t8 = lda_u32(t7, t3);
		let t9 = splat(x4);
		let t10 = clt_r(t9, t8);
		t3 = and_r(t3, t10);
		if !any(&t3) { break; }
		let t11 = ix_on(t3, t4);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(t3, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		x5 = i2c4b0d9f5bcec494(l, lid0, t3, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		let mut t24 = t3;
		loop {
			let t25 = splat(x7);
			let t26 = clt_r(t25, x5);
			let t27 = and_r(t26, x6);
			t24 = and_r(t24, t27);
			if !any(&t24) { break; }
			let t28 = ix_on(t24, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t32);
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r]));
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r]));
			let t37 = cat_w(t35, t36);
			let t38 = add64(t34, t37);
			let t39 = add64(t38, splat64((x7 as u64).wrapping_mul(4u64)));
			let t40 = lda_u32(t39, t24);
			let t41 = splat(x7);
			let t42 = ceq_r(t40, t41);
			x6 = bsl_r(t24, t42, x6);
			let t43 = and_r(t24, live);
			let t44 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t45 = orr_r(x3, x6);
		x3 = bsl_r(t3, t45, x3);
		let t46 = ix_on(t3, t1);
		let t47 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t46, 184);
		let t48 = t47;
		let t49 = splat(1u32);
		let t50 = add_r(t47, t49);
		let t51 = words8(t1);
		stj_u32(t3, t50, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t51[j] as usize * 184));
		let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t54 = cat_w(lo(t52), lo(t53));
		let t55 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64), t54);
		let t56 = cat_w(lo(t55), hi(t55));
		let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t48[r]));
		let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t48[r]));
		let t59 = cat_w(t57, t58);
		let t60 = add64(t56, t59);
		sta_u32(t60, t3, x5);
		let t61 = and_r(t3, live);
		let t62 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t63 = splat(8u32);
	let t64 = cle_r(x2, t63);
	let t65 = mvn_r(x3);
	let t66 = and_r(t64, t65);
	let t67 = and_r(live, t66);
	if any(&t67) {
		x8 = 0u32;
		let mut t68 = t67;
		loop {
			let t69 = splat(x8);
			let t70 = clt_r(t69, x2);
			t68 = and_r(t68, t70);
			if !any(&t68) { break; }
			let t71 = ix_on(t68, t1);
			let t72 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t71, 184);
			let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t75 = cat_w(lo(t73), lo(t74));
			let t76 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64), t75);
			let t77 = cat_w(lo(t76), hi(t76));
			let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t72[r]));
			let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t72[r]));
			let t80 = cat_w(t78, t79);
			let t81 = add64(t77, t80);
			let t82 = add64(t81, splat64((x8 as u64).wrapping_mul(4u64)));
			let t83 = splat(x8);
			sta_u32(t82, t68, t83);
			let t84 = and_r(t68, live);
			let t85 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t86 = ix_on(t67, t1);
		let t87 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t86, 184);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90 = add_r(t87, t89);
		let t91 = words8(t1);
		stj_u32(t67, t90, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 184));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t94 = cat_w(lo(t92), lo(t93));
		let t95 = add64(splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64), t94);
		let t96 = cat_w(lo(t95), hi(t95));
		let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t88[r]));
		let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t88[r]));
		let t99 = cat_w(t97, t98);
		let t100 = add64(t96, t99);
		sta_u32(t100, t67, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

