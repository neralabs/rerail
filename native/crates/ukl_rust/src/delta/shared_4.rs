//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_stmts_items_inner`.
pub(super) unsafe fn i3d5a9d41c87c553f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i04afffa580980fd5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_t_mask`.
pub(super) unsafe fn i3da65023e93e3119(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = Z16;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(!0u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 * t0;
		let t7: R<8> = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = t8 - splat64(1u64);
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `rr_sym_at`.
pub(super) unsafe fn i3e68c44dcc5da065(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = (*x0)[2] + splat64(344u64);
	let t1 = lda_u32(t0, live);
	let t2 = (*x0)[2] + splat64(348u64);
	let t3 = lda_u32(t2, live);
	let t4 = t1 + t3;
	let t5 = splat(7u32);
	let t6 = t4 + t5;
	let t7 = splat(!7u32);
	let t8 = t6 & t7;
	let t9 = splat(488u32);
	let t10 = t9 + t8;
	let t11 = splat(8u32);
	let t12 = t11 * x1;
	let t13 = t10 + t12;
	res = cat_w(lo(t13), Z8);
	return res;
}

/// `merge_digests_inner`.
pub(super) unsafe fn i3e77bd9eefcbe0be(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = ie5864b40441d90c9(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = id82e3f7ba45cd0d0(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = if446495c980f9979(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = if641a39680684fdd(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t28, t29, t33);
	i6d724a9d46288502(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `state_has`.
#[inline]
pub(super) unsafe fn i3e9a5fc5dfa110d9(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: u32, x3: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = icae88bbb04de36cd(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn i3ea98e78b403d03a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 6];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = idd926cf15fa8fb1a(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = if47e88e206054137(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i9f4b759c72a7bdff(l, lid0, live, t9, x3, t10);
		let t12: R<8> = lo(t11);
		x4 = t7 + t12;
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i9f4b759c72a7bdff(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			i4020ca69da67609f(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i9f4b759c72a7bdff(l, lid0, t17, t23, x8, t24);
			let t26: R<8> = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<8> = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i9f4b759c72a7bdff(l, lid0, t33, t36, x6, t37);
			let t39: R<8> = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `ukl_tg_exclusive_sum`.
pub(super) unsafe fn i3ebf1609fc7aaec5(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z8; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z8;
		let t0 = iota(x4);
		x9 = i17f6d0e8ae24033d(l, lid0, live, x0, t0, &mut x8);
		x7_0 = x9 - x0;
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 32];
		let t2 = words8(x7_0);
		let t3 = words8(x7_4);
		for j in 0..32 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..32 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i8e3e002bb8e55d99(l, lid0, live, x0, t4);
	let t5 = splat(31u32);
	let t6 = ceq_r(t4, t5);
	let t7 = live & t6;
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x10)[j]);
		}
	}
	i69f5de72baf24582(l, lid0, live);
	if ((x6) <= (32u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = Z8;
		let t12 = live & t10;
		let t13 = live & !t10;
		if any(&t12) {
			let mut t14: R<8>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4)), vld1q_u32(t15.add(8)), vld1q_u32(t15.add(12)), vld1q_u32(t15.add(16)), vld1q_u32(t15.add(20)), vld1q_u32(t15.add(24)), vld1q_u32(t15.add(28))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z8;
				let t19 = words8(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = Z8;
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i8e3e002bb8e55d99(l, lid0, live, x11, t4);
		let t21 = x12 - x11;
		let t22 = splat(x5);
		let t23 = i8576257fb07856a1(l, lid0, live, t21, t22);
		let t24 = t23 + x10;
		x7_0 = t24 - x0;
		x7_4 = i8576257fb07856a1(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z8;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i69f5de72baf24582(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = t30 + x10;
		x7_0 = t31 - x0;
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i69f5de72baf24582(l, lid0, live);
	let mut t32 = [[0u8; 8]; 32];
	let t33 = words8(x7_0);
	let t34 = words8(x7_4);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i3f5bbda40cfbf465(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = ic420e9494cae204d(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i065a23e416a6a2b4(l, lid0, live, x0, &mut (*x1), x2);
	res = t0 + t1;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn i3f99aff304481ec8(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1b: *const u8, x1i: u32, x2: R<8>, x3: R<16>, x4: R<16>, x5: R<8>, x6: &mut R<8>) -> R<8> {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i976b63add6036253(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(0u32);
			let t7 = words8(t6);
			stj_u64(live, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t7[j] as usize * 48));
			let t8 = cat_w(lo(x2), Z8);
			let t9 = words8(t6);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t9[j] as usize * 48));
			let t10 = words8(t6);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t10[j] as usize * 48));
			let t11 = splat64(((-1i32) as i64) as u64);
			let t12 = words8(t6);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t6);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t13[j] as usize * 48));
			let t14 = words8(t6);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t14[j] as usize * 48));
			let t15: R<8> = R(core::array::from_fn(|r| vmulq_u32(t6[r], vdupq_n_u32(48))));
			let t16: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t6[r], vdupq_n_u32(48))));
			let t17 = cat_w(lo(t15), lo(t16));
			let t18 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t17;
			let t19 = cat_w(lo(t18), hi(t18));
			i6ca2dbef85233c18(l, lid0, live, x1b, x1i, 1u32, t19);
			if !(0i32 != 0) { break; }
		}
		x10 = i3c514a24a5552fbd(l, lid0, live, &mut (*x0), x5, 30u32);
		let t20 = splat(4294967295u32);
		let t21 = ceq_r(x10, t20);
		let mut t22 = Z8;
		let t23 = live & t21;
		let t24 = live & !t21;
		{
			t22 = bsl_r(t23, t20, t22);
		}
		if any(&t24) {
			let t25 = i81e16b9ef56b2757(l, lid0, t24, &mut (*x0), x1b, x1i, x2, x3, x10, &mut (*x6));
			t22 = bsl_r(t24, t25, t22);
		}
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `order_open_items_inner`.
pub(super) unsafe fn i3fb144f9e282f1a8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i6df8e648c22ad113(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i3fc411b50277180c(l: &Launch, lid0: u32, x0: R<16>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z16; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 32u32) { break; }
		x9 = i740e1b99fa52302b(l, lid0, x7, x8);
		if ((x4) as u64 + 31) < ((x8) as u64) {
		} else if (((x4) as u64 + 31) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = x7 + x9;
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(31u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<8> = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<8> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t12)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 32];
	let t18 = words16(x14_0);
	for j in 0..32 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[32 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..32 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rel_open`.
pub(super) unsafe fn i3ffdca4c6791deb8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg5: *const u8, x2: u32, x3: R<8>, x4: R<8>, x5: bool) -> R<8> {
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x13] = [Z8; 6];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = Z8;
	let t1 = x3 + t0;
	let t2: R<8> = lo(t1);
	let t3 = x0 + cat_w(t2, Z8);
	x6 = lda_u32(t3, live);
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = Z8;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9 = splat(16u32);
	let t10 = cgt_r(x4, t9);
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		t11 = bsl_r(t12, x4, t11);
	}
	{
		t11 = bsl_r(t13, t9, t11);
	}
	x8 = t11;
	let t14 = t9 * x7;
	let t15 = splat(8u32);
	x9 = i2eae0f7f2024913d(l, lid0, live, arg5, x2, t14, t15);
	let t16 = splat(120u32);
	let t17 = t16 * x8;
	x10 = i2eae0f7f2024913d(l, lid0, live, arg5, x2, t17, t15);
	let t18 = splat(4294967295u32);
	let t19 = ceq_r(x9, t18);
	let t20 = ceq_r(x10, t18);
	let t21 = t19 | t20;
	let t22 = live & t21;
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = live & !t22;
	}
	if any(&live) {
		x11 = 0u32;
		let mut t24 = live;
		loop {
			let t25 = splat(x11);
			let t26 = clt_r(t25, x6);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			let t27 = splat(16u32.wrapping_mul(x11));
			let t28 = x9 + t27;
			let t29: R<8> = lo(t28);
			let t30 = x0 + cat_w(t29, Z8);
			let t31 = splat64(9223372036854775807i64 as u64);
			sta_u64(t30, t24, t31);
			let t32 = splat(16u32.wrapping_mul(x11));
			let t33 = x9 + t32;
			let t34 = t33 + t15;
			let t35: R<8> = lo(t34);
			let t36 = x0 + cat_w(t35, Z8);
			let t37 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			sta_u64(t36, t24, t37);
			let t38 = t24 & live;
			let t39 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			let t40 = t16 * x8;
			let t41 = splat(x12);
			let t42 = clt_r(t41, t40);
			let t43 = t42 & live;
			if !any(&t43) { break; }
			let t44 = splat(x12);
			let t45 = x10 + t44;
			let t46: R<8> = lo(t45);
			let t47 = x0 + cat_w(t46, Z8);
			let t48 = splat64(0u64);
			sta_u64(t47, live, t48);
			x12 = x12.wrapping_add(8u32);
		}
		let t49 = x3 + t16;
		i0bd272bbcaad3414(l, lid0, live, x0, t49, x9, x6, 8u32);
		let t50 = splat(112u32);
		let t51 = x3 + t50;
		i0bd272bbcaad3414(l, lid0, live, x0, t51, x10, x8, 8u32);
		if x5 {
			let t52 = t15 * x7;
			x13 = i2eae0f7f2024913d(l, lid0, live, arg5, x2, t52, t15);
			let t53 = ceq_r(x13, t18);
			let t54 = live & t53;
			{
				let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = live & !t54;
			}
			if any(&live) {
				x14 = 0u32;
				let mut t56 = live;
				loop {
					let t57 = splat(x14);
					let t58 = clt_r(t57, x7);
					t56 = t56 & t58;
					if !any(&t56) { break; }
					let t59 = splat(8u32.wrapping_mul(x14));
					let t60 = x13 + t59;
					let t61: R<8> = lo(t60);
					let t62 = x0 + cat_w(t61, Z8);
					let t63 = splat64(0u64);
					sta_u64(t62, t56, t63);
					let t64 = t56 & live;
					let t65 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t66 = splat(216u32);
				let t67 = x3 + t66;
				let t68 = t15 * x6;
				i0bd272bbcaad3414(l, lid0, live, x0, t67, x13, t68, 1u32);
			}
		}
		if any(&live) {
			let t69 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t69, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i4020ca69da67609f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i18264efa02b95c6b(l, lid0, t1, x0, t2);
	}
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn i403e458849d648b1(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22: R<8>;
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
				let t30 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs8(t26);
		} else {
			t22 = iec923a33b47f9a1a(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `consolidate_rowsout_inner`.
pub(super) unsafe fn i404cc68cbe96bf18(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z8; 2];
	let mut x12 = Z16;
	let mut live = splat(u32::MAX);
	x7 = Z8;
	let t0 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<8> = t5;
	if any(&t6) {
		let t8 = iac1e5aade7120a4a(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = ie5864b40441d90c9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = icbb0833934d4103a(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = id82e3f7ba45cd0d0(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = id82e3f7ba45cd0d0(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = i23ab1fbdaf8fc6fa(l, lid0, live, t23, t25, t30);
		let t32 = i52a33c8f4bf24118(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = live & t33;
		if any(&t34) {
			i9b4960f545ac5fef(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
			ie0030a961c9d36e2(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
		}
		let t35 = if446495c980f9979(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = if641a39680684fdd(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = t37 * t38;
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any(&t41) {
			let t42 = i208733703cf6c2c5(l, lid0, t41, t10.as_ptr() as *const u8, 0u32, x12);
			i254340e4809c60ae(l, lid0, t41, x12, t31.as_ptr() as *const u8, 0u32, t42.as_ptr() as *const u8, 0u32, x9);
		}
	}
}

/// `text_unicode`.
pub(super) unsafe fn i41329ebe822d8b39(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>) -> R<8> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = lda_u32(x1, live);
	let t0 = x0 + splat64(12u64);
	let t1 = lda_u32(t0, live);
	let t2 = clt_r(x2, t1);
	let t3 = addrs_w(x0, live);
	let t4 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
	let t5: R<8> = lo(x2);
	let t6 = t4 + cat_w(t5, Z8);
	let t7 = lda_u8(t6, live);
	let t8 = splat(123i32 as u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t2 & t9;
	let t11 = live & t10;
	if any(&t11) {
		let t12 = splat(1u32);
		let t13 = x2 + t12;
		x3 = bsl_r(t11, t13, x3);
		x4 = bsl_r(t11, x3, x4);
		let mut t14 = t11;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = words16(x0);
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8).wrapping_add(12usize) as *const u32).read_unaligned();
						if t19 {
							t19 = ((((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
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
			let t22 = x0 + splat64(12u64);
			let t23: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
			let t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
			let t25 = clt_r(x4, t24);
			let t26 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t27: R<8> = lo(x4);
			let t28 = t26 + cat_w(t27, Z8);
			let t29 = lda_u8(t28, t14);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t25 & t31;
			t14 = t14 & t32;
			if !any(&t14) { break; }
			let t33 = t14 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = x0 + splat64(12u64);
		let t36: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = clt_r(x4, t37);
		let mut t39 = Z8;
		let t40 = t11 & t38;
		let t41 = t11 & !t38;
		{
			let t42 = x4 + t12;
			t39 = bsl_r(t40, t42, t39);
		}
		{
			t39 = bsl_r(t41, x4, t39);
		}
		x5 = bsl_r(t11, t39, x5);
	}
	let t43 = live & !t10;
	if any(&t43) {
		x3 = bsl_r(t43, x2, x3);
		let t44 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		let t45 = x0 + splat64(12u64);
		let t46: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
		let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
		let t48 = i6338a85874ec2438(l, lid0, t43, t44, x2, t47, 4u32);
		x5 = bsl_r(t43, t48, x5);
		x4 = bsl_r(t43, t48, x4);
		let t49 = splat(4294967295u32);
		let t50 = ceq_r(x4, t49);
		let t51 = t43 & t50;
		{
			res = bsl_r(t51, t49, res);
			live = live & !t51;
		}
	}
	if any(&live) {
		let t52 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		x6 = icf91308ea8f8bc07(l, lid0, live, t52, x3, x4);
		sta_u32(x1, live, x5);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = live & t54;
		{
			res = bsl_r(t55, t53, res);
			live = live & !t55;
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = t57 & t59;
			let t61 = splat(1u32);
			let t62 = x5 + t61;
			let t63 = x0 + splat64(12u64);
			let t64: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = clt_r(t62, t65);
			let t67 = t60 & t66;
			let t68 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t69: R<8> = lo(x5);
			let t70 = t68 + cat_w(t69, Z8);
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = t67 & t73;
			let t75 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t76 = x5 + t61;
			let t77: R<8> = lo(t76);
			let t78 = t75 + cat_w(t77, Z8);
			let t79 = lda_u8(t78, live);
			let t80 = splat(117i32 as u32);
			let t81 = ceq_r(t79, t80);
			let t82 = t74 & t81;
			let t83 = live & t82;
			if any(&t83) {
				let t84 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
				let t85 = splat(2u32);
				let t86 = x5 + t85;
				let t87 = x0 + splat64(12u64);
				let t88: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
				let t89 = ldj_u32(|j| (t88[j] as *const u8) as *const u8);
				x7 = i6338a85874ec2438(l, lid0, t83, t84, t86, t89, 4u32);
				let t90 = ceq_r(x7, t53);
				let mut t91 = Z8;
				let t92 = t83 & t90;
				let t93 = t83 & !t90;
				{
					t91 = bsl_r(t92, t53, t91);
				}
				if any(&t93) {
					let t94 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
					let t95 = x5 + t85;
					let t96: R<8>;
					let t97 = bits(&t93);
					if t97.count_ones() <= 2 {
						let t98 = words16(t94);
						let t99 = words8(t95);
						let t100 = words8(x7);
						let mut t101 = [0u32; 32];
						let mut t102 = t97;
						while t102 != 0 {
							let j = t102.trailing_zeros() as usize;
							t102 &= t102 - 1;
							let t103 = splat64((((t98[32 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8) as usize as u64);
							let t104 = splat(t99[j]);
							let t105 = splat(t100[j]);
							let t106 = icf91308ea8f8bc07(l, lid0, splat(u32::MAX), t103, t104, t105);
							t101[j] = vgetq_lane_u32::<0>(t106[0]);
						}
						t96 = regs8(t101);
					} else {
						t96 = icf91308ea8f8bc07(l, lid0, t93, t94, t95, x7);
					}
					t91 = bsl_r(t93, t96, t91);
				}
				x8 = t91;
				let t107 = cge_r(x8, t58);
				let t108 = splat(57344u32);
				let t109 = clt_r(x8, t108);
				let t110 = t107 & t109;
				let t111 = t83 & t110;
				if any(&t111) {
					sta_u32(x1, t111, x7);
					let t112 = x6 - t56;
					let t113: R<8> = R(core::array::from_fn(|r| vshlq_u32(t112[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t114 = splat(65536u32);
					let t115 = t114 + t113;
					let t116 = x8 - t58;
					let t117 = t115 + t116;
					res = bsl_r(t111, t117, res);
					live = live & !t111;
				}
			}
			if any(&live) {
				let t118 = i013be842b569b9f4(l, lid0, live, x6);
				let mut t119 = Z8;
				let t120 = live & t118;
				let t121 = live & !t118;
				{
					t119 = bsl_r(t120, x6, t119);
				}
				{
					t119 = bsl_r(t121, t53, t119);
				}
				res = bsl_r(live, t119, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `change_rows_change_inner`.
pub(super) unsafe fn i4252f038de54f09f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [Z8; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(0u64);
	idda208f2ecf87e7f(l, lid0, arg0, arg2, 0i32 != 0, t18, t21, t22, x9, x10, arg8, arg8_x7);
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i43e5f749b7c76f84(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = i974fc422fa7e0320(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i4406fdc793b5f108(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i3e68c44dcc5da065(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `kill_place_pass`.
pub(super) unsafe fn i440fe0897eeb06f2(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: u32, x3: R<16>, x4: R<8>, x5: R<8>, x6: R<8>, x7: R<8>) {
	let [mut x8, mut x9] = [Z8; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = ifcdb611415f47ad9(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = icc0bded01d26610c(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<8> = lo(t4);
	let t6 = x3 + cat_w(t5, Z8);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = iab54913b046fee00(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<8> = lo(t12);
	let t14 = x3 + cat_w(t13, Z8);
	sta_u32(t14, live, t7);
}

/// `cache_order`.
pub(super) unsafe fn i44263a26bb17a8f7(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32, x2b: *const u8, x2i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r])));
	let t6 = cat_w(t4, t5);
	let t7 = splat64(x2b.wrapping_add(64u64 as usize) as usize as u64) + t6;
	let t8 = cat_w(lo(t7), hi(t7));
	res = i65bb99cd0f5d924d(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `src_of`.
pub(super) unsafe fn i44672e7a7c238691(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z8; 2];
	let [mut x4_8, mut x4_16] = [Z16; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = x4_8 + splat64(344u64);
		let t4: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i112ab5d1cad8a56e(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 32];
		let t7 = words16(x4_8);
		let t8 = words16(x4_16);
		let t9 = words8(x4_36);
		for j in 0..32 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..32 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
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
	let t11 = splat64(arg0 as usize as u64);
	let t12 = splat(x5_0);
	let t13 = i14dcb7a8e787edf1(l, lid0, live, t11, t12);
	x4_16 = t13 + splat64(424u64);
	let t14 = addrs_w(x4_16, live);
	x4_36 = Z8;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = id5833010f269c4c7(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = t19 - t21;
		let t23 = ic464e8e9a76a3c88(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 + t23;
		x4_36 = x4_36 + t24;
		let t25 = ix_on(live, t17);
		x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 32];
	let t28 = words16(x4_8);
	let t29 = words16(x4_16);
	let t30 = words8(x4_36);
	for j in 0..32 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t29[32 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..32 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i44dfbb3591b513b3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z16;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat64(0i64 as u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = x0 + splat64(48u64);
		let t9 = lda_u32(t8, t6);
		let t10 = i6f87f41d98fb1ad6(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn i454580e6b8e2ed64(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: *const u8) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = bits(&t2);
		if t3 != 0 {
		    let j = 31 - t3.leading_zeros() as usize;
		    (x1 as *mut u32).write_unaligned(words8(x0)[j]);
		}
		let t4 = splat(1u32);
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(2048u32);
		let t6 = clt_r(x0, t5);
		let t7 = live & t6;
		if any(&t7) {
			let t8: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t9 = splat(192u32);
			let t10 = t9 | t8;
			let t11 = splat(63u32);
			let t12 = x0 & t11;
			let t13 = t0 | t12;
			let t14: R<8> = R(core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t15 = t10 | t14;
			let t16 = bits(&t7);
			if t16 != 0 {
			    let j = 31 - t16.leading_zeros() as usize;
			    (x1 as *mut u32).write_unaligned(words8(t15)[j]);
			}
			let t17 = splat(2u32);
			res = bsl_r(t7, t17, res);
			live = live & !t7;
		}
		if any(&live) {
			let t18 = splat(65536u32);
			let t19 = clt_r(x0, t18);
			let t20 = live & t19;
			if any(&t20) {
				let t21: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t22 = splat(224u32);
				let t23 = t22 | t21;
				let t24: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t25 = splat(63u32);
				let t26 = t24 & t25;
				let t27 = t0 | t26;
				let t28: R<8> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t29 = t23 | t28;
				let t30 = x0 & t25;
				let t31 = t0 | t30;
				let t32: R<8> = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t33 = t29 | t32;
				let t34 = bits(&t20);
				if t34 != 0 {
				    let j = 31 - t34.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t33)[j]);
				}
				let t35 = splat(3u32);
				res = bsl_r(t20, t35, res);
				live = live & !t20;
			}
			if any(&live) {
				let t36: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t37 = splat(240u32);
				let t38 = t37 | t36;
				let t39: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t40 = splat(63u32);
				let t41 = t39 & t40;
				let t42 = t0 | t41;
				let t43: R<8> = R(core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t44 = t38 | t43;
				let t45: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t46 = t45 & t40;
				let t47 = t0 | t46;
				let t48: R<8> = R(core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t49 = t44 | t48;
				let t50 = x0 & t40;
				let t51 = t0 | t50;
				let t52: R<8> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t53 = t49 | t52;
				let t54 = bits(&live);
				if t54 != 0 {
				    let j = 31 - t54.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t53)[j]);
				}
				let t55 = splat(4u32);
				res = bsl_r(live, t55, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `layer_part`.
pub(super) unsafe fn i466992e238c0aa9e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>) -> R<8> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 4160);
	x2 = if47e88e206054137(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 4160);
	x3 = i5c582d5f67deb08d(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
		let t10 = Z8;
		let t11 = i9f4b759c72a7bdff(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = t5 & t12;
		{
			let t14 = splat(1u32);
			let t15 = x5 + t14;
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = t5 & !t12;
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = live & t17;
	let mut t19: R<8> = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22 = Z8;
		let t23 = i9f4b759c72a7bdff(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = Z8;
	let t26 = live & t19;
	let t27 = live & !t19;
	{
		t25 = bsl_r(t26, x2, t25);
	}
	{
		let t28 = splat(4294967295u32);
		t25 = bsl_r(t27, t28, t25);
	}
	res = t25;
	return res;
}

/// `bi_kept`.
pub(super) unsafe fn i468c11b62b365352(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i1de6765a1ff50949(l, lid0, live, t0, t1, x2);
	let t3 = live & t2;
	let mut t4: R<8> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i1de6765a1ff50949(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn i478cd99a5092fe7b(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1b: *const u8, x1i: u32, x2: R<8>, x3: &mut R<8>) -> R<8> {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x4: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z8; 15];
	let [mut x8, mut x14] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ied54200dad0485e4(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = live & !t4;
			t4 = t4 & live;
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = t4 & t6;
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z8;
		x6 = t8;
		x7 = ia6f162907a62499a(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10 = cne_r(x7, t7);
			t9 = t9 & t10;
			if !any(&t9) { break; }
			let t11 = i877fb0a514748ef1(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = t9 & t13;
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = Z8;
				let t17 = t14 & t15;
				let t18 = t14 & !t15;
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = x6 - t14;
			}
			let t20 = t9 & live;
			x7 = i32e31affdd7f14a0(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = live & t22;
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = live & !t24;
				t24 = t24 & live;
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = t24 & t26;
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = i3c514a24a5552fbd(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = live & t28;
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = live & !t30;
					t30 = t30 & live;
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = t30 & t32;
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = i3c514a24a5552fbd(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = live & t34;
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = live & !t36;
						t36 = t36 & live;
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = t36 & t38;
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i976b63add6036253(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = t39 & t40;
						{
							res = bsl_r(t41, x9, res);
							live = live & !t41;
						}
						t39 = t39 & live;
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = t39 & t42;
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						loop {
							let t43 = words8(live);
							for j in 0..32 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t44 = iota(0u32);
							let t45 = words8(t44);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 24));
							let t46 = cat_w(lo(x2), Z8);
							let t47 = words8(t44);
							stj_u64(live, t46, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t47[j] as usize * 24));
							let t48 = words8(t44);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t48[j] as usize * 24));
							let t49: R<8> = R(core::array::from_fn(|r| vmulq_u32(t44[r], vdupq_n_u32(24))));
							let t50: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t44[r], vdupq_n_u32(24))));
							let t51 = cat_w(lo(t49), lo(t50));
							let t52 = splat64((x10.as_mut_ptr() as *const u8) as usize as u64) + t51;
							let t53 = cat_w(lo(t52), hi(t52));
							i6ca2dbef85233c18(l, lid0, live, x1b, x1i, 0u32, t53);
							if !(0i32 != 0) { break; }
						}
						x11 = i3c514a24a5552fbd(l, lid0, live, &mut (*x0), x5, 30u32);
						let t54 = cne_r(x11, t7);
						let t55 = live & t54;
						if any(&t55) {
							let mut t56 = t55;
							loop {
								let t57 = splat64(((-1i32) as i64) as u64);
								x12 = i81e16b9ef56b2757(l, lid0, t56, &mut (*x0), x1b, x1i, x2, t57, x11, &mut (*x3));
								let t58 = cne_r(x12, t7);
								let t59 = t56 & t58;
								{
									res = bsl_r(t59, x12, res);
									live = live & !t59;
								}
								t56 = t56 & live;
								if any(&t56) {
									let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t56 = t56 & t60;
								}
								if !any(&t56) { break; }
							}
						}
						if any(&live) {
							x13 = i3c514a24a5552fbd(l, lid0, live, &mut (*x0), x2, 27u32);
							let t61 = ceq_r(x13, t7);
							let t62 = live & t61;
							{
								res = bsl_r(t62, t7, res);
								live = live & !t62;
							}
							if any(&live) {
								let t63 = ied54200dad0485e4(l, lid0, live, &mut (*x0), x13);
								let t64 = splat(23u32);
								let t65 = cne_r(t63, t64);
								let t66 = live & t65;
								if any(&t66) {
									let mut t67 = t66;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t67, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
										let t68 = splat(8u32);
										res = bsl_r(t67, t68, res);
										live = live & !t67;
										t67 = t67 & live;
										if any(&t67) {
											let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t67 = t67 & t69;
										}
										if !any(&t67) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(0i64 as u64);
									x15 = ia6f162907a62499a(l, lid0, live, &mut (*x0), x13);
									let mut t70 = live;
									loop {
										let t71 = cne_r(x15, t7);
										t70 = t70 & t71;
										if !any(&t70) { break; }
										let mut t72 = Z8;
										let t73 = if484386144fcc1ba(l, lid0, t70, &mut (*x0), x15);
										let t74 = !t73;
										let t75 = t70 & t74;
										if any(&t75) {
											t72 = t72 | t75;
										}
										let t76: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t72[r])));
										if any(&t76) {
											x16 = ied54200dad0485e4(l, lid0, t76, &mut (*x0), x15);
											let t77 = splat(25u32);
											let t78 = ceq_r(x16, t77);
											let t79 = t76 & t78;
											if any(&t79) {
												let mut t80 = t79;
												loop {
													let t81 = (*x0)[22];
													x17 = i3f99aff304481ec8(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x14, t81, x15, &mut (*x3));
													let t82 = cne_r(x17, t7);
													let t83 = t80 & t82;
													{
														res = bsl_r(t83, x17, res);
														live = live & !t83;
													}
													t80 = t80 & live;
													if any(&t80) {
														let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t80 = t80 & t84;
													}
													if !any(&t80) { break; }
												}
											}
											let t85 = t76 & !t78;
											if any(&t85) {
												let t86 = splat(26u32);
												let t87 = ceq_r(x16, t86);
												let t88 = t85 & t87;
												if any(&t88) {
													x18 = i3c514a24a5552fbd(l, lid0, t88, &mut (*x0), x15, 33u32);
													let t89 = ceq_r(x18, t7);
													let t90 = t88 & t89;
													if any(&t90) {
														let mut t91 = t90;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t91, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
															let t92 = splat(9u32);
															res = bsl_r(t91, t92, res);
															live = live & !t91;
															t91 = t91 & live;
															if any(&t91) {
																let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t91 = t91 & t93;
															}
															if !any(&t91) { break; }
														}
													}
													let t94: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t88[r], live[r]), t72[r])));
													if any(&t94) {
														let t95 = ied54200dad0485e4(l, lid0, t94, &mut (*x0), x18);
														let t96 = cne_r(t95, t77);
														let t97 = t94 & t96;
														if any(&t97) {
															let mut t98 = t97;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t98, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																let t99 = splat(10u32);
																res = bsl_r(t98, t99, res);
																live = live & !t98;
																t98 = t98 & live;
																if any(&t98) {
																	let t100 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = t98 & t100;
																}
																if !any(&t98) { break; }
															}
														}
														let t101: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t72[r])));
														if any(&t101) {
															let mut t102 = t101;
															loop {
																let t103 = (*x0)[23];
																x19 = i3f99aff304481ec8(l, lid0, t102, &mut (*x0), x1b, x1i, x2, x14, t103, x18, &mut (*x3));
																let t104 = cne_r(x19, t7);
																let t105 = t102 & t104;
																{
																	res = bsl_r(t105, x19, res);
																	live = live & !t105;
																}
																t102 = t102 & live;
																if any(&t102) {
																	let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t102 = t102 & t106;
																}
																if !any(&t102) { break; }
															}
														}
													}
												}
												let t107 = t85 & !t87;
												if any(&t107) {
													let t108 = splat(27u32);
													let t109 = ceq_r(x16, t108);
													let t110 = t107 & t109;
													if any(&t110) {
														x20 = i3c514a24a5552fbd(l, lid0, t110, &mut (*x0), x15, 35u32);
														let t111 = ceq_r(x20, t7);
														let t112 = t110 & t111;
														if any(&t112) {
															let mut t113 = t112;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t113, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																let t114 = splat(11u32);
																res = bsl_r(t113, t114, res);
																live = live & !t113;
																t113 = t113 & live;
																if any(&t113) {
																	let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t113 = t113 & t115;
																}
																if !any(&t113) { break; }
															}
														}
														let t116: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t110[r], live[r]), t72[r])));
														if any(&t116) {
															loop {
																let t117 = words8(t116);
																for j in 0..32 { if t117[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t118 = iota(0u32);
																let t119 = words8(t118);
																stj_u64(t116, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t119[j] as usize * 48));
																let t120 = cat_w(lo(x2), Z8);
																let t121 = words8(t118);
																stj_u64(t116, t120, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t121[j] as usize * 48));
																let t122 = words8(t118);
																stj_u64(t116, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t122[j] as usize * 48));
																let t123 = splat64(((-1i32) as i64) as u64);
																let t124 = words8(t118);
																stj_u64(t116, t123, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t124[j] as usize * 48));
																let t125 = words8(t118);
																stj_u64(t116, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t125[j] as usize * 48));
																let t126 = i2ad8ce84b6a27182(l, lid0, t116, &mut (*x0), x20);
																let t127 = words8(t118);
																stj_u64(t116, t126, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t127[j] as usize * 48));
																let t128: R<8> = R(core::array::from_fn(|r| vmulq_u32(t118[r], vdupq_n_u32(48))));
																let t129: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t118[r], vdupq_n_u32(48))));
																let t130 = cat_w(lo(t128), lo(t129));
																let t131 = splat64((x21.as_mut_ptr() as *const u8) as usize as u64) + t130;
																let t132 = cat_w(lo(t131), hi(t131));
																i6ca2dbef85233c18(l, lid0, t116, x1b, x1i, 1u32, t132);
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t133 = t116;
															loop {
																let t134 = splat(if x22 < 2u32 { u32::MAX } else { 0 });
																t133 = t133 & t134;
																if !any(&t133) { break; }
																let t135: u32;
																if ((x22) == (0u32)) {
																	t135 = 34u32;
																} else {
																	t135 = 36u32;
																}
																x23 = i3c514a24a5552fbd(l, lid0, t133, &mut (*x0), x15, t135);
																let t136 = ceq_r(x23, t7);
																let t137 = t133 & t136;
																if any(&t137) {
																	let mut t138 = t137;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t138, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
																		let t139 = splat(12u32);
																		res = bsl_r(t138, t139, res);
																		live = live & !t138;
																		t138 = t138 & live;
																		if any(&t138) {
																			let t140 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t138 = t138 & t140;
																		}
																		if !any(&t138) { break; }
																	}
																}
																let t141 = t133 & live;
																if any(&t141) {
																	loop {
																		let t142 = words8(t141);
																		for j in 0..32 { if t142[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t143 = iota(0u32);
																		let t144 = words8(t143);
																		stj_u64(t141, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t144[j] as usize * 48));
																		let t145 = cat_w(lo(x2), Z8);
																		let t146 = words8(t143);
																		stj_u64(t141, t145, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t146[j] as usize * 48));
																		let t147 = words8(t143);
																		stj_u64(t141, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t147[j] as usize * 48));
																		let t148 = splat64(((-1i32) as i64) as u64);
																		let t149 = words8(t143);
																		stj_u64(t141, t148, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t149[j] as usize * 48));
																		let t150 = splat64((x22 as i64) as u64);
																		let t151 = words8(t143);
																		stj_u64(t141, t150, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t151[j] as usize * 48));
																		let t152 = cat_w(lo(x23), Z8);
																		let t153 = words8(t143);
																		stj_u64(t141, t152, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t153[j] as usize * 48));
																		let t154: R<8> = R(core::array::from_fn(|r| vmulq_u32(t143[r], vdupq_n_u32(48))));
																		let t155: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t143[r], vdupq_n_u32(48))));
																		let t156 = cat_w(lo(t154), lo(t155));
																		let t157 = splat64((x24.as_mut_ptr() as *const u8) as usize as u64) + t156;
																		let t158 = cat_w(lo(t157), hi(t157));
																		i6ca2dbef85233c18(l, lid0, t141, x1b, x1i, 2u32, t158);
																		if !(0i32 != 0) { break; }
																	}
																	let mut t159 = t141;
																	loop {
																		x25 = i4c21abee009fcf1e(l, lid0, t159, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t160 = cne_r(x25, t7);
																		let t161 = t159 & t160;
																		{
																			res = bsl_r(t161, x25, res);
																			live = live & !t161;
																		}
																		t159 = t159 & live;
																		if any(&t159) {
																			let t162 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t159 = t159 & t162;
																		}
																		if !any(&t159) { break; }
																	}
																}
																let t163 = t133 & live;
																let t164 = x22;
																x22 = x22.wrapping_add(1u32);
																t133 = t133 & live;
															}
														}
													}
													let t165 = t107 & !t109;
													if any(&t165) {
														let mut t166 = t165;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t166, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
															let t167 = splat(13u32);
															res = bsl_r(t166, t167, res);
															live = live & !t166;
															t166 = t166 & live;
															if any(&t166) {
																let t168 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t166 = t166 & t168;
															}
															if !any(&t166) { break; }
														}
													}
												}
											}
											let t169: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t76[r], live[r]), t72[r])));
											if any(&t169) {
												let t170 = x14 + splat64(1i64 as u64);
												let t171 = x14;
												x14 = bsl_w(t169, t170, x14);
											}
										}
										let t172 = t70 & live;
										let t173 = i32e31affdd7f14a0(l, lid0, t172, &mut (*x0), x13, x15);
										x15 = bsl_r(t172, t173, x15);
										t70 = t70 & live;
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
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

/// `text_ok`.
pub(super) unsafe fn i489ce089cc686289(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let [mut x1, mut x2, mut x3] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = ic7d79bdea2f1b107(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z8;
		let t5 = cne_r(t3, t4);
		t2 = t2 & t5;
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = t2 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		t2 = t2 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn i48d315e70bc1fd91(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_passes_more`.
pub(super) unsafe fn i494b7870e2a755c9(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x6_92, mut x6_112] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i55fcc1d4b616d76b(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	res = id97c268fb67d6501(l, lid0, live, x7, x6_112, x6_92);
	return res;
}

/// `sk_register`.
pub(super) unsafe fn i49542cd2063b140d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> u8 {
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
		let t8: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t7[r])));
		let t9: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t7[r])));
		let t10 = cat_w(t8, t9);
		let t11 = t1 + t10;
		let t12 = lda_u32(t11, live);
		let t13 = Z8;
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

/// `cache_open_open_items_n`.
#[inline]
pub(super) unsafe fn i49beebd03a201b1d(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn i49c910f5b3ad1f9e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = t0 & t1;
	return res;
}

/// `cand_key`.
pub(super) unsafe fn i4a62810212f17c5a(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: R<8>, x5: &mut R<16>) -> R<8> {
	let mut x6 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x4, t2);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7: R<8>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words8(x4);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat(t9[j]);
				let t13 = ifce72b98f3ab01f2(l, lid0, splat(u32::MAX), arg0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24)), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs8(t10);
		} else {
			t7 = ife2fde5377374ec4(l, lid0, t5, arg0, x1b, x1i, x4);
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
	let mut t17 = Z8;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat(0i32 as u32);
		t17 = bsl_r(t18, t20, t17);
	}
	if any(&t19) {
		let t21 = i5c991ad5a0b31992(l, lid0, t19, arg0, x2, x3, x6, &mut (*x5));
		t17 = bsl_r(t19, t21, t17);
	}
	res = t17;
	return res;
}

/// `rel_create`.
pub(super) unsafe fn i4b07a61ca95fd312(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg5: *const u8, x2: u32, x3: &mut [R<8>; 16], x4: R<8>, x5: R<8>, x6: R<8>) -> R<8> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x4 + t0;
	let t2 = splat(776u32);
	let t3 = t1 * t2;
	let t4 = splat(256u32);
	x7 = t4 + t3;
	let t5 = splat(64u32);
	x8 = i2eae0f7f2024913d(l, lid0, live, arg5, x2, x7, t5);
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
			let t14: R<8> = lo(t13);
			let t15 = x0 + cat_w(t14, Z8);
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z8;
		let t18 = x8 + t17;
		let t19: R<8> = lo(t18);
		let t20 = x0 + cat_w(t19, Z8);
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = x8 + t21;
		let t23: R<8> = lo(t22);
		let t24 = x0 + cat_w(t23, Z8);
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z8;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<8> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<8> = lo(x8);
		let t31 = x0 + cat_w(t30, Z8);
		let t32 = t31 + splat64(16u64);
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z8;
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
		let t39: R<8> = lo(t38);
		let t40 = x0 + cat_w(t39, Z8);
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44 = i956762284a1247a8(l, lid0, live, x6);
		ie6f0417c0a715430(l, lid0, live, x0, t42, t43, &mut (*x3), x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t45 = splat(72u32);
		let t46 = x8 + t45;
		let t47 = x8 + t4;
		let t48 = x4 * t2;
		let t49 = t47 + t48;
		i02e087f98f40882c(l, lid0, live, x0, t46, t49, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `consolidate_segments_items_n`.
pub(super) unsafe fn i4b1967edc5600c43(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	res = x6_36;
	return res;
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn i4b5e6080fff9eaa6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i82db172713f8779d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `keys_of`.
pub(super) unsafe fn i4beaff460365082e(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [Z8; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = Z8;
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = id3e580d9edf3d164(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64(24u64);
		let t7 = lda_u32(t6, live);
		let t8 = splat(x4);
		let t9 = clt_r(t8, t7);
		let t10 = t9 & live;
		if !any(&t10) { break; }
		let t11 = ix_on(live, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(live, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t16: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r])));
		let t21: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r])));
		let t22 = cat_w(t20, t21);
		let t23 = t19 + t22;
		x5 = iaf48b123a28c103f(l, lid0, live, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		loop {
			let t24 = splat(x7);
			let t25 = clt_r(t24, x5);
			let t26 = t25 & x6;
			let t27 = t26 & live;
			if !any(&t27) { break; }
			let t28 = ix_on(live, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t31: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r])));
			let t36: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r])));
			let t37 = cat_w(t35, t36);
			let t38 = t34 + t37;
			let t39 = t38 + splat64((x7 as u64).wrapping_mul(4u64));
			let t40 = lda_u32(t39, live);
			let t41 = splat(x7);
			x6 = ceq_r(t40, t41);
			let t42 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x3 = x3 | x6;
		let t43 = ix_on(live, t1);
		let t44 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = t44;
		let t46 = splat(1u32);
		let t47 = t44 + t46;
		let t48 = words8(t1);
		stj_u32(live, t47, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 184));
		let t49: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t50: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t51 = cat_w(lo(t49), lo(t50));
		let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t51;
		let t53 = cat_w(lo(t52), hi(t52));
		let t54: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r])));
		let t55: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r])));
		let t56 = cat_w(t54, t55);
		let t57 = t53 + t56;
		sta_u32(t57, live, x5);
		let t58 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t59 = splat(8u32);
	let t60 = cle_r(x2, t59);
	let t61 = !x3;
	let t62 = t60 & t61;
	let t63 = t62 & live;
	if any(&t63) {
		x8 = 0u32;
		loop {
			let t64 = splat(x8);
			let t65 = clt_r(t64, x2);
			let t66 = t65 & live;
			if !any(&t66) { break; }
			let t67 = ix_on(live, t1);
			let t68 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t67, 184);
			let t69: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t70: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t71 = cat_w(lo(t69), lo(t70));
			let t72 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t71;
			let t73 = cat_w(lo(t72), hi(t72));
			let t74: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t68[r])));
			let t75: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t68[r])));
			let t76 = cat_w(t74, t75);
			let t77 = t73 + t76;
			let t78 = t77 + splat64((x8 as u64).wrapping_mul(4u64));
			let t79 = splat(x8);
			sta_u32(t78, live, t79);
			let t80 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t81 = ix_on(live, t1);
		let t82 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t81, 184);
		let t83 = t82;
		let t84 = splat(1u32);
		let t85 = t82 + t84;
		let t86 = words8(t1);
		stj_u32(live, t85, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t86[j] as usize * 184));
		let t87: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t88: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t83[r])));
		let t93: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t83[r])));
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		sta_u32(t95, live, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `k0_term`.
pub(super) unsafe fn i4c21abee009fcf1e(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1b: *const u8, x1i: u32, x2: R<8>, x3: &mut R<8>) -> R<8> {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = Z8;
	let mut x5 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = ied54200dad0485e4(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		loop {
			let t3 = words8(t2);
			for j in 0..32 { if t3[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t4 = iota(0u32);
			let t5 = words8(t4);
			stj_u64(t2, (*x0)[21], |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 24));
			let t6 = cat_w(lo(x2), Z8);
			let t7 = words8(t4);
			stj_u64(t2, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 24));
			let t8 = i2ad8ce84b6a27182(l, lid0, t2, &mut (*x0), x2);
			let t9 = words8(t4);
			stj_u64(t2, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t9[j] as usize * 24));
			let t10: R<8> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(24))));
			let t11: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(24))));
			let t12 = cat_w(lo(t10), lo(t11));
			let t13 = splat64((x6.as_mut_ptr() as *const u8) as usize as u64) + t12;
			let t14 = cat_w(lo(t13), hi(t13));
			i6ca2dbef85233c18(l, lid0, t2, x1b, x1i, 3u32, t14);
			if !(0i32 != 0) { break; }
		}
	}
	let t15 = live & !t1;
	if any(&t15) {
		let t16 = splat(46u32);
		let t17 = ceq_r(x4, t16);
		let t18 = t15 & t17;
		if any(&t18) {
			let t19 = id26fd233f99b83e9(l, lid0, t18, &mut (*x0), x2);
			let t20 = Z8;
			let t21 = ceq_r(t19, t20);
			let t22 = t18 & t21;
			if any(&t22) {
				let mut t23 = t22;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t23, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
					res = bsl_r(t23, t20, res);
					live = live & !t23;
					t23 = t23 & live;
					if any(&t23) {
						let t24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t23 = t23 & t24;
					}
					if !any(&t23) { break; }
				}
			}
			let t25 = t18 & live;
			if any(&t25) {
				loop {
					let t26 = words8(t25);
					for j in 0..32 { if t26[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t27 = iota(0u32);
					let t28 = words8(t27);
					stj_u64(t25, (*x0)[21], |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t28[j] as usize * 24));
					let t29 = cat_w(lo(x2), Z8);
					let t30 = words8(t27);
					stj_u64(t25, t29, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t30[j] as usize * 24));
					let t31 = id26fd233f99b83e9(l, lid0, t25, &mut (*x0), x2);
					let t32 = cat_w(lo(t31), Z8);
					let t33 = words8(t27);
					stj_u64(t25, t32, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t33[j] as usize * 24));
					let t34: R<8> = R(core::array::from_fn(|r| vmulq_u32(t27[r], vdupq_n_u32(24))));
					let t35: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t27[r], vdupq_n_u32(24))));
					let t36 = cat_w(lo(t34), lo(t35));
					let t37 = splat64((x7.as_mut_ptr() as *const u8) as usize as u64) + t36;
					let t38 = cat_w(lo(t37), hi(t37));
					i6ca2dbef85233c18(l, lid0, t25, x1b, x1i, 4u32, t38);
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t39 = t15 & !t17;
		if any(&t39) {
			let t40 = splat(44u32);
			let t41 = ceq_r(x4, t40);
			let t42 = t39 & t41;
			if any(&t42) {
				let t43 = ia8f65ed5b95490f7(l, lid0, t42, &mut (*x0), x2, &mut x5);
				let t44 = !t43;
				let t45 = t42 & t44;
				if any(&t45) {
					let mut t46 = t45;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t46, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t47 = splat(1u32);
						res = bsl_r(t46, t47, res);
						live = live & !t46;
						t46 = t46 & live;
						if any(&t46) {
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t46 = t46 & t48;
						}
						if !any(&t46) { break; }
					}
				}
				let t49 = t42 & live;
				if any(&t49) {
					loop {
						let t50 = words8(t49);
						for j in 0..32 { if t50[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t51 = iota(0u32);
						let t52 = words8(t51);
						stj_u64(t49, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 24));
						let t53 = cat_w(lo(x2), Z8);
						let t54 = words8(t51);
						stj_u64(t49, t53, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t54[j] as usize * 24));
						let t55 = words8(t51);
						stj_u64(t49, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t55[j] as usize * 24));
						let t56: R<8> = R(core::array::from_fn(|r| vmulq_u32(t51[r], vdupq_n_u32(24))));
						let t57: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t51[r], vdupq_n_u32(24))));
						let t58 = cat_w(lo(t56), lo(t57));
						let t59 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t58;
						let t60 = cat_w(lo(t59), hi(t59));
						i6ca2dbef85233c18(l, lid0, t49, x1b, x1i, 5u32, t60);
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t61 = t39 & !t41;
			if any(&t61) {
				let t62 = splat(43u32);
				let t63 = ceq_r(x4, t62);
				let t64 = t61 & t63;
				if any(&t64) {
					loop {
						let t65 = words8(t64);
						for j in 0..32 { if t65[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t66 = iota(0u32);
						let t67 = words8(t66);
						stj_u64(t64, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t67[j] as usize * 16));
						let t68 = cat_w(lo(x2), Z8);
						let t69 = words8(t66);
						stj_u64(t64, t68, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t69[j] as usize * 16));
						let t70: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t66[r])));
						let t71: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t66[r])));
						let t72 = cat_w(t70, t71);
						let t73 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t72;
						let t74 = cat_w(lo(t73), hi(t73));
						i6ca2dbef85233c18(l, lid0, t64, x1b, x1i, 6u32, t74);
						if !(0i32 != 0) { break; }
					}
				}
				let t75 = t61 & !t63;
				if any(&t75) {
					let mut t76 = t75;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0] = bsl_r(t76, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[0]);
						let t77 = splat(2u32);
						res = bsl_r(t76, t77, res);
						live = live & !t76;
						t76 = t76 & live;
						if any(&t76) {
							let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t76 = t76 & t78;
						}
						if !any(&t76) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t79 = splat(4294967295u32);
		res = bsl_r(live, t79, res);
		live = live & !live;
	}
	res
}

/// `doc_of`.
pub(super) unsafe fn i4c85675332523968(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = i14dcb7a8e787edf1(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = i14dcb7a8e787edf1(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = id8ae0fef815d7d2c(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn i4c99a37042755def(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut x14: u64 = 0;
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let [mut x4, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z16; 26];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z8;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + x4;
	x7 = lda_u32(t1, live);
	x8 = cat_w(lo(x5), Z8);
	x9 = cat_w(lo(x6), Z8);
	let t2: R<8> = lo(x8);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<8> = lo(t4);
	x10 = shrv64(x9, t5);
	x11 = x10 + splat64(1u64);
	let t6 = ia50f8f01f1558ab1(l, lid0, live, x11);
	x12 = cat_w(lo(t6), Z8);
	x13 = splat64(63u64) - x12;
	x14 = 1u64;
	let t7: R<8> = lo(x13);
	let t8 = t7 & t3;
	let t9: R<8> = lo(t8);
	x15 = shlv64(splat64(x14), t9);
	x16 = x15 + splat64(18446744073709551615u64);
	let t10: R<8> = lo(x8);
	let t11 = t10 & t3;
	let t12: R<8> = lo(t11);
	x17 = shlv64(x16, t12);
	x18 = x9 - x17;
	x19 = x8 + x13;
	x20 = x19 + splat64(18446744073709551614u64);
	let t13: R<8> = lo(x20);
	let t14 = t13 & t3;
	let t15: R<8> = lo(t14);
	x21 = shrv64(x18, t15);
	x22 = shl64(x13, 2u64 as u32);
	x23 = x22 + x21;
	let t16: R<8> = lo(x20);
	let t17 = t16 & t3;
	let t18: R<8> = lo(t17);
	x24 = shlv64(splat64(x14), t18);
	x25 = x24 + splat64(18446744073709551615u64);
	x26 = x18 & x25;
	x27 = shl64(x23, 3u64 as u32);
	x28 = x4 + x27;
	let t19 = x28 + splat64(8u64);
	let t20 = x0 + t19;
	x29 = lda_u64(t20, live);
	x30 = x4 + x29;
	x31 = cat_w(lo(x7), Z8);
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i4d19d0b713370abe(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i974fc422fa7e0320(l, lid0, live, x0, x1, 16u32);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn i4d44ce1c9aa06ea5(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = i6b6a5ac38f437ec8(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `rr_sym_text`.
pub(super) unsafe fn i4d6fd0541eeaae2a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t4: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64(x0b as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = i07e93547c08fa5dd(l, lid0, live, t7, x1);
	let t9 = t2 + t8;
	res = lda_u32(t9, live);
	return res;
}

/// `merge_places_items_inner`.
pub(super) unsafe fn i4db861f729cabb54(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i646dce5ba055d9fc(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_text`.
pub(super) unsafe fn i4dc21dd08e7b6653(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z8; 2];
	let mut x2_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z8;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i06c3bb2863700b31(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = iee35bd8658f1e728(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<16>; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 32];
	let t6 = words16(x2_0);
	let t7 = words8(x2_8);
	let t8 = words8(x2_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `merge_pscan_inner`.
pub(super) unsafe fn i4dde51af334a24ec(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i4beaff460365082e(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = if641a39680684fdd(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t28, t29, t33);
	ib7ba181c6b3f6e39(l, lid0, t22.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	i96253a7312e72422(l, lid0, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn i4e17cdb85673e750(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i4beaff460365082e(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = if641a39680684fdd(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = i23ab1fbdaf8fc6fa(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = id3e580d9edf3d164(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t36 = i95f354e845394004(l, lid0, splat(u32::MAX), x17, t35);
	ied938155b21a2aec(l, lid0, x17, t34.as_ptr() as *const u8, 0u32, t36.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn i4e1fc2806724679f(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_sg_sum`.
#[inline]
pub(super) unsafe fn i4e60fd31b221e142(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i3c8129a70acec6d3(l, lid0, live, x0);
	return res;
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn i4e95873017438a75(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

