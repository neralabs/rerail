//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `atoms_end`.
#[inline(never)]
pub(super) unsafe fn i000d92a8786cb7a3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i5fe9df12155a3582(l, lid0, live, x0, 64u32, 8u32);
	let t1 = mul64(splat64(8u64), x1);
	let t2 = add64(splat64(t0), t1);
	let t3 = cat_w(live, live);
	let t4 = and_r(t2, t3);
	let t5 = add64(splat64(a0 as usize as u64), t4);
	res = lda_u64(t5, live);
	return res;
}

/// `ukl_atomic_add`.
#[inline(never)]
pub(super) unsafe fn i009263f3636abd44(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = [vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4)), vld1q_u32(t2.as_ptr().add(8)), vld1q_u32(t2.as_ptr().add(12)), vld1q_u32(t2.as_ptr().add(16)), vld1q_u32(t2.as_ptr().add(20)), vld1q_u32(t2.as_ptr().add(24)), vld1q_u32(t2.as_ptr().add(28))];
	return res;
}

/// `merge_digests_inner`.
#[inline(never)]
pub(super) unsafe fn i02c648c571624d54(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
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
	let t16 = ic1a159f529d64ab2(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i7607da738565e078(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i78ad720d6cd5c0eb(l, lid0, splat(u32::MAX), t28, t29, t33);
	ic5abe23d6538f342(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `consolidate_segments_inner`.
#[inline(never)]
pub(super) unsafe fn i03db7b6bf916d9d7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		i824ef4def977630c(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `consolidate_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn i0449e774938598c5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i0872134287bc177c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `text_it`.
#[inline(never)]
pub(super) unsafe fn i04e905d9d6113329(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 40]; 32] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [[Z; 8]; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 32];
	let t9 = words8(x1_0);
	let t10 = words8(x1_4);
	let t11 = words8(x1_8);
	let t12 = words8(x1_12);
	let t13 = words8(x1_16);
	let t14 = words8(x1_20);
	let t15 = words8(x1_24);
	for j in 0..32 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..32 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `clif_rows_at`.
#[inline(never)]
pub(super) unsafe fn i0549d62d66d33aa2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [[Z; 8]; 2];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = [Z; 8];
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t0 = add64(x4, splat64(8u64));
	let t1 = add64(x0, t0);
	x7 = lda_u32(t1, live);
	let t2 = splat(x6);
	x8 = ie3ebcf7546d715cd(l, lid0, live, x0, x4, t2);
	x9 = i22d747af56b4ed5e(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `text_len`.
#[inline(never)]
pub(super) unsafe fn i060877bd0e4a1d13(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = [Z; 8];
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i4fa938e6f5a1f3f4(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = and_r(t5, t7);
		t3 = and_r(t3, t8);
		if !any(&t3) { break; }
		let t9 = add_r(x4, x3);
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `replace_rows_replace_items_n`.
#[inline(always)]
pub(super) unsafe fn i064c35ef319d2115(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_kind`.
#[inline(always)]
pub(super) unsafe fn i068857783951e6bd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i09c8767c53936eb8(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = and_r(t0, t1);
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i0748bb7f8d7fa7f9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i4fa938e6f5a1f3f4(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !any(&t10) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32))));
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
				let t27 = i4e3f06b1e8c7ace3(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = i4e3f06b1e8c7ace3(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = i4e3f06b1e8c7ace3(l, lid0, live, x1, t35);
	return res;
}

/// `sk_register`.
#[inline(never)]
pub(super) unsafe fn i07e78e6e6ffc0e7c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		let t1 = add64(x0, splat64(51536u64));
		let t2 = splat(32u32);
		let t3 = mul_r(x1, t2);
		let t4 = splat(x2);
		let t5 = add_r(t3, t4);
		let t6 = splat(1u32);
		let t7 = sub_r(t5, t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t7[r]));
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t7[r]));
		let t10 = cat_w(t8, t9);
		let t11 = add64(t1, t10);
		let t12 = lda_u32(t11, live);
		let t13 = [Z; 8];
		let t14 = cgt_r(t12, t13);
		let t15 = and_r(t14, live);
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

/// `square_map_inner`.
#[inline(never)]
pub(super) unsafe fn i08316a2de2aeadff(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 4];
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
		let t10 = splat64(arg0 as usize as u64);
		let t11 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifc3b415854bb4f11(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifc3b415854bb4f11(l, lid0, live, t13, t14);
		let t15 = addrs_w(x11, live);
		let t16 = add64(x10, splat64(328u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
		let t18 = mul64(splat64(8u64), x12);
		let t19 = add64(splat64(16u64), t18);
		let t20 = add64(x11, splat64(320u64));
		let t21: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(320u64 as u64 as usize));
		sta_u64(t20, live, t19);
		let t22 = add64(x11, splat64(328u64));
		let t23: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(328u64 as u64 as usize));
		sta_u64(t22, live, x12);
		let t24 = add64(x10, splat64(336u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t28 = cat_w(t26, t27);
		let t29 = add64(t24, t28);
		x13 = lda_u64(t29, live);
		let t30 = mul64(x13, x13);
		let t31 = add64(x11, splat64(336u64));
		let t32: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add(336u64 as u64 as usize));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t35 = cat_w(t33, t34);
		let t36 = add64(t31, t35);
		sta_u64(t36, live, t30);
	}
}

/// `consolidate_sketch_items_inner`.
#[inline(never)]
pub(super) unsafe fn i0834490a87e138e8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i6f69a71c4c64190c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `consolidate_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn i0872134287bc177c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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

/// `square_map_items_n`.
#[inline(never)]
pub(super) unsafe fn i08b26d960f169550(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia80f21088587b443(l, lid0, live, t0, t1);
	let t3 = add64(t2, splat64(328u64));
	let t4 = lda_u64(t3, live);
	res = lo(t4);
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline(always)]
pub(super) unsafe fn i08c36dd80146bed0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_ixopen`.
#[inline(never)]
pub(super) unsafe fn i08eee6d91ba9d0c3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b as *const u8, t2, 200);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !any(&t0) { break; }
		let mut t6 = [Z; 8];
		let t7 = splat(x3);
		x4 = if3d2942da3dcd8b5(l, lid0, t0, x0, x1b, x1i, t7);
		let t8 = ix_on(t0, t1);
		x5 = ld_u32(x1b.wrapping_add(4u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 200);
		let t9 = [Z; 8];
		let t10 = add_r(x4, t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = add64(x0, cat_w(t11, [Z; 8]));
		sta_u32(t12, t0, x5);
		x6 = 0u32;
		loop {
			let t13 = splat(x6);
			let t14 = clt_r(t13, x5);
			let t15 = and_r(t14, t0);
			if !any(&t15) { break; }
			let t16 = ix_on(t0, t1);
			let t17 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 200);
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(65535)));
			let t19: [uint32x4_t; 8] = lo(x4);
			let t20 = add64(x0, cat_w(t19, [Z; 8]));
			let t21 = add64(t20, splat64(8u64));
			let t22 = add64(t21, splat64(2u32.wrapping_mul(x6) as u64));
			sta_u16(t22, t0, t18);
			let t23 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t24 = splat(1u32);
		let t25 = ceq_r(x5, t24);
		let t26 = ix_on(t0, t1);
		let t27 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t26, 200);
		let t28 = splat(32u32);
		let t29 = add_r(t27, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = lda_u32(t31, t0);
		let t33 = ceq_r(t32, t24);
		let t34 = and_r(t25, t33);
		let t35 = ix_on(t0, t1);
		let t36 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t35, 200);
		let t37: [uint32x4_t; 8] = lo(t36);
		let t38 = add64(x0, cat_w(t37, [Z; 8]));
		let t39 = add64(t38, splat64(16u64));
		let t40 = lda_u16(t39, t0);
		let t41 = ix_on(t0, t1);
		let t42 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t41, 200);
		let t43 = ceq_r(t40, t42);
		let t44 = and_r(t34, t43);
		let t45 = and_r(t44, t0);
		if any(&t45) {
			let t46 = splat(4u32);
			let t47 = add_r(x4, t46);
			let t48: [uint32x4_t; 8] = lo(t47);
			let t49 = add64(x0, cat_w(t48, [Z; 8]));
			sta_u32(t49, t0, t24);
			t6 = orr_r(t6, t0);
		}
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r]));
		if any(&t50) {
			let t51 = ix_on(t0, t1);
			let t52 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t51, 200);
			let t53 = add_r(t52, t24);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, t53);
			let t56 = splat(8u32);
			x7 = i5d08ca41c921edbb(l, lid0, t0, arg5, 1u32, t55, t56);
			let t57 = ix_on(t0, t1);
			let t58 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t57, 200);
			let t59 = cgt_r(t58, t24);
			let mut t60 = [Z; 8];
			let t61 = and_r(t0, t59);
			let t62 = bic_r(t0, t59);
			if any(&t61) {
				let t63 = ix_on(t61, t1);
				let t64 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t63, 200);
				t60 = bsl_r(t61, t64, t60);
			}
			{
				t60 = bsl_r(t62, t24, t60);
			}
			let t65 = mul_r(t56, t60);
			x8 = i5d08ca41c921edbb(l, lid0, t0, arg5, 1u32, t65, t56);
			let t66 = splat(4294967295u32);
			let t67 = ceq_r(x7, t66);
			let t68 = ceq_r(x8, t66);
			let t69 = orr_r(t67, t68);
			let t70 = and_r(t0, t69);
			{
				live = bic_r(live, t70);
			}
			let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r]));
			if any(&t71) {
				let t72 = ix_on(t71, t1);
				let t73 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t72, 200);
				let t74 = sub_r(t73, t24);
				let t75 = splat(24u32);
				let t76 = add_r(x4, t75);
				let t77: [uint32x4_t; 8] = lo(t76);
				let t78 = add64(x0, cat_w(t77, [Z; 8]));
				let t79 = cat_w(lo(t74), [Z; 8]);
				sta_u64(t78, t71, t79);
				let t80 = add_r(x4, t28);
				let t81 = ix_on(t71, t1);
				let t82 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t81, 200);
				let t83 = add_r(t82, t24);
				i180bc594eb6abc0e(l, lid0, t71, x0, t80, x7, t83, 4u32);
				let t84 = splat(40u32);
				let t85 = add_r(x4, t84);
				let t86 = ix_on(t71, t1);
				let t87 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t86, 200);
				i180bc594eb6abc0e(l, lid0, t71, x0, t85, x8, t87, 4u32);
				let t88 = splat(48u32);
				let t89 = add_r(x4, t88);
				let t90 = ix_on(t71, t1);
				let t91 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t90, 200);
				let t92 = mul_r(t54, t91);
				let t93 = add_r(x8, t92);
				let t94 = ix_on(t71, t1);
				let t95 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t94, 200);
				i180bc594eb6abc0e(l, lid0, t71, x0, t89, t93, t95, 4u32);
			}
		}
		let t96 = and_r(t0, live);
		let t97 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i093f0ad9ba056d1f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i1cbab2a2d5c772d9(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i1aae886c4512f3bb(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i1aae886c4512f3bb(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !any(&t17) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			i5ecb9fc1db2c1ef7(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i1aae886c4512f3bb(l, lid0, t17, t23, x8, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = and_r(t17, t27);
			{
				let t29 = add_r(x8, t24);
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = bic_r(t17, t27);
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = add_r(x4, x5);
		let t32 = clt_r(x6, t31);
		let t33 = and_r(live, t32);
		let mut t34: [uint32x4_t; 8] = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i1aae886c4512f3bb(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `semi_row`.
#[inline(never)]
pub(super) unsafe fn i09865ac6f4c8f734(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg2: *const u8, x2: bool, x3: [uint32x4_t; 8], x4: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [[Z; 8]; 4];
	let mut x10 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i40e011f09a02e2f5(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i25079785ac36411c(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i967c0f9fb4c69b5d(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i967c0f9fb4c69b5d(l, lid0, live, t4, t5, x3);
	let t6 = mvn_r(x9);
	let t7 = and_r(x8, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!(*x4) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = ic97b78eb45abbf14(l, lid0, t8, t11, t12, x3, t13);
			let t15 = ia96d397594f97795(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r]));
			let t17 = splat((x7 as i32) as u32);
			t10 = cne_r(t16, t17);
		}
		let mut t18 = [Z; 8];
		let t19 = and_r(t8, t10);
		let t20 = bic_r(t8, t10);
		{
			let t21 = splat((-1i32) as u32);
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = bsl_r(t20, t22, t18);
		}
		res = bsl_r(t8, t18, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t23 = mvn_r(x8);
		let t24 = and_r(x9, t23);
		let t25 = and_r(live, t24);
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!(*x4) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = ic97b78eb45abbf14(l, lid0, t25, t28, t29, x3, t30);
				let t32 = ia96d397594f97795(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r]));
				let t34 = splat((x7 as i32) as u32);
				t27 = cne_r(t33, t34);
			}
			let mut t35 = [Z; 8];
			let t36 = and_r(t25, t27);
			let t37 = bic_r(t25, t27);
			{
				let t38 = splat(1i32 as u32);
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = bic_r(live, t25);
		}
		if any(&live) {
			let t40 = mvn_r(x8);
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42 = orr_r(t40, t41);
			let t43 = and_r(live, t42);
			{
				let t44 = splat(0i32 as u32);
				res = bsl_r(t43, t44, res);
				live = bic_r(live, t43);
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x4) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = ic97b78eb45abbf14(l, lid0, live, t46, t47, x3, t48);
				x11 = ia96d397594f97795(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = ia96d397594f97795(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r]));
				let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r]));
				let t51 = ceq_r(t49, t50);
				let t52 = and_r(live, t51);
				{
					let t53 = splat(0i32 as u32);
					res = bsl_r(t52, t53, res);
					live = bic_r(live, t52);
				}
				if any(&live) {
					let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r]));
					let t55 = splat((x7 as i32) as u32);
					let t56 = cne_r(t54, t55);
					let mut t57 = [Z; 8];
					let t58 = and_r(live, t56);
					let t59 = bic_r(live, t56);
					{
						let t60 = splat(1i32 as u32);
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = bsl_r(t59, t61, t57);
					}
					res = bsl_r(live, t57, res);
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `rr_entry`.
#[inline(never)]
pub(super) unsafe fn i09c8767c53936eb8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(24u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(8u64));
	let t3 = lda_u64(t2, live);
	let t4 = add64(x0, splat64(32u64));
	let t5 = ib29708523b2e9ef4(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7 = mul_r(t6, t5);
	let t8 = splat(336u32);
	let t9 = add_r(t8, t7);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(t1, cat_w(t10, [Z; 8]));
	res = lda_u32(t11, live);
	return res;
}

/// `parts_seal`.
#[inline(never)]
pub(super) unsafe fn i0a03755f3a000acc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x2)) as u64));
		x3 = lda_u64(t3, t0);
		x4 = splat(x2);
		let mut t4 = t0;
		loop {
			let t5 = [Z; 8];
			let t6 = cgt_r(x4, t5);
			let t7 = splat(1u32);
			let t8 = sub_r(x4, t7);
			let t9 = splat(8u32);
			let t10 = mul_r(t9, t8);
			let t11 = splat(336u32);
			let t12 = add_r(t11, t10);
			let t13: [uint32x4_t; 8] = lo(t12);
			let t14 = add64(x0, cat_w(t13, [Z; 8]));
			let t15 = lda_u64(t14, t4);
			let t16 = lt64s(x3, t15);
			let t17 = and_r(t6, t16);
			t4 = and_r(t4, t17);
			if !any(&t4) { break; }
			let t18 = sub_r(x4, t7);
			let t19 = mul_r(t9, t18);
			let t20 = add_r(t11, t19);
			let t21: [uint32x4_t; 8] = lo(t20);
			let t22 = add64(x0, cat_w(t21, [Z; 8]));
			let t23 = lda_u64(t22, t4);
			let t24 = mul_r(t9, x4);
			let t25 = add_r(t11, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = add64(x0, cat_w(t26, [Z; 8]));
			sta_u64(t27, t4, t23);
			let t28 = and_r(t4, live);
			let t29 = x4;
			x4 = add_r(x4, t28);
		}
		let t30 = splat(8u32);
		let t31 = mul_r(t30, x4);
		let t32 = splat(336u32);
		let t33 = add_r(t32, t31);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u64(t35, t0, x3);
		let t36 = and_r(t0, live);
		let t37 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t38 = [Z; 8];
	x5 = t38;
	x6 = 0u32;
	let mut t39 = live;
	loop {
		let t40 = splat(x6);
		let t41 = clt_r(t40, x1);
		t39 = and_r(t39, t41);
		if !any(&t39) { break; }
		let t42 = ceq_r(x5, t38);
		let t43 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64));
		let t44 = lda_u64(t43, t39);
		let t45 = splat(1u32);
		let t46 = sub_r(x5, t45);
		let t47 = splat(8u32);
		let t48 = mul_r(t47, t46);
		let t49 = splat(336u32);
		let t50 = add_r(t49, t48);
		let t51: [uint32x4_t; 8] = lo(t50);
		let t52 = add64(x0, cat_w(t51, [Z; 8]));
		let t53 = lda_u64(t52, t39);
		let t54 = ne64(t44, t53);
		let t55 = orr_r(t42, t54);
		let t56 = and_r(t39, t55);
		{
			let t57 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64));
			let t58 = lda_u64(t57, t56);
			let t59 = x5;
			x5 = sub_r(x5, t56);
			let t60 = mul_r(t47, t59);
			let t61 = add_r(t49, t60);
			let t62: [uint32x4_t; 8] = lo(t61);
			let t63 = add64(x0, cat_w(t62, [Z; 8]));
			sta_u64(t63, t56, t58);
		}
		let t64 = and_r(t39, live);
		let t65 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t66 = splat(8u32);
	let t67 = mul_r(t66, x5);
	let t68 = splat(16u32);
	let t69 = add_r(t68, t67);
	let t70 = add64(x0, splat64(320u64));
	let t71 = cat_w(lo(t69), [Z; 8]);
	sta_u64(t70, live, t71);
	let t72 = add64(x0, splat64(328u64));
	let t73 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t72, live, t73);
	res = x5;
	return res;
}

/// `rr_sym_text`.
#[inline(never)]
pub(super) unsafe fn i0a5bd84e15b9380d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64(x0b as usize as u64), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = i2fdb557d9ca2acd7(l, lid0, live, t7, x1);
	let t9 = add64(t2, t8);
	res = lda_u32(t9, live);
	return res;
}

/// `span_len`.
#[inline(never)]
pub(super) unsafe fn i0b4d1a0b8240c5f7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	res = lda_u32(t3, live);
	return res;
}

/// `cand_id`.
#[inline(never)]
pub(super) unsafe fn i0bb4ab9ea5ffb8ce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, mut x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [[Z; 8]; 5];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(a2);
		let t4 = add_r(t3, x2);
		res = bsl_r(t2, t4, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = sub_r(x2, t5);
		x3 = splat(a3);
		let mut t6 = live;
		loop {
			let t7 = splat(a4);
			let t8 = cne_r(x3, t7);
			let t9 = splat(4294967295u32);
			let t10 = cne_r(x3, t9);
			let t11 = and_r(t8, t10);
			t6 = and_r(t6, t11);
			if !any(&t6) { break; }
			let t12 = splat64(arg0 as usize as u64);
			let t13 = i82077382454d6ac7(l, lid0, t6, t12, x3);
			let t14 = iota(0u32);
			let t15 = ix_on(t6, t14);
			x4_16 = ld_u64((t13.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
			let t16 = addrs_w(x4_16, t6);
			let t17 = ix_on(t6, t14);
			x4_40 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
			x5 = i37fe9192d745a96a(l, lid0, t6, x4_16);
			let t18 = i7af55189104a6a9d(l, lid0, t6, x4_16);
			x6 = sub_r(t18, x5);
			let t19 = clt_r(x2, x6);
			let t20 = and_r(t6, t19);
			if any(&t20) {
				let t21 = add_r(x5, x2);
				let t22 = splat(1u32);
				let t23 = i1aae886c4512f3bb(l, lid0, t20, x4_16, t21, t22);
				x7 = lo(t23);
				let t24 = splat(a2);
				let t25 = clt_r(x7, t24);
				let mut t26 = [Z; 8];
				let t27 = and_r(t20, t25);
				let t28 = bic_r(t20, t25);
				{
					t26 = bsl_r(t27, x7, t26);
				}
				{
					t26 = bsl_r(t28, t9, t26);
				}
				res = bsl_r(t20, t26, res);
				live = bic_r(live, t20);
			}
			let t29 = and_r(t6, live);
			if any(&t29) {
				x2 = sub_r(x2, x6);
				x3 = x4_40;
			}
			let t30 = and_r(t6, live);
			t6 = and_r(t6, live);
		}
		if any(&live) {
			let t31 = splat(4294967295u32);
			res = bsl_r(live, t31, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `layer_part_rows`.
#[inline(never)]
pub(super) unsafe fn i0ce4b221cd30a9af(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 8]; 32] {
	let [mut x3, mut x2_0, mut x2_4] = [[Z; 8]; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	x2_0 = t0;
	x2_4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t2, 4160);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t3, 4160);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t4, 4160);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = and_r(t7, live);
	if any(&t8) {
		let mut t9 = [[0u8; 8]; 32];
		let t10 = words8(x2_0);
		let t11 = words8(x2_4);
		for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		for j in 0..32 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = i9706a68a936fcf95(l, lid0, live, x0b, x0i, x1);
	let t12 = ceq_r(x3, t6);
	let t13 = and_r(live, t12);
	if any(&t13) {
		x2_4 = bsl_r(t13, x2_0, x2_4);
		let mut t14 = [[0u8; 8]; 32];
		let t15 = words8(x2_0);
		let t16 = words8(x2_4);
		for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t15[j]); (t14[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words8(t13);
		for j in 0..32 { if t17[j] != 0 { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = bic_r(live, t13);
	}
	if any(&live) {
		let t18 = ix_on(live, t1);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t18, 4160);
		let t20 = ix_on(live, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22 = splat(4u32);
		let t23 = i1aae886c4512f3bb(l, lid0, live, t21, x3, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		x2_0 = add_r(t19, t24);
		let t25 = ix_on(live, t1);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 4160);
		let t27 = splat(2u32);
		let t28 = i1aae886c4512f3bb(l, lid0, live, t26, x3, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		x2_4 = add_r(x2_0, t29);
		let mut t30 = [[0u8; 8]; 32];
		let t31 = words8(x2_0);
		let t32 = words8(x2_4);
		for j in 0..32 { (t30[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t31[j]); (t30[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t32[j]); }
		let t33 = words8(live);
		for j in 0..32 { if t33[j] != 0 { res[j] = (((t30.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = bic_r(live, live);
	}
	res
}

/// `rr_lang_name`.
#[inline(never)]
pub(super) unsafe fn i0dc5b2f76eaae707(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6_8, mut x6_12] = [[Z; 8]; 6];
	let mut x6_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(332u64));
	x3 = lda_u32(t1, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x2);
	let t4 = splat(336u32);
	x4 = add_r(t4, t3);
	let t5 = mul_r(t2, x3);
	x5 = add_r(x4, t5);
	x6_0 = splat64((0usize as *const u8) as usize as u64);
	let t6 = addrs_w(x6_0, live);
	let t7 = [Z; 8];
	x6_8 = t7;
	x6_12 = t7;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t8 = addrs_w(x6_0, live);
	let t9 = cgt_r(x1, t7);
	let mut t10 = [Z; 8];
	let t11 = and_r(live, t9);
	let t12 = bic_r(live, t9);
	{
		let t13 = splat(1u32);
		let t14 = sub_r(x1, t13);
		let t15 = mul_r(t2, t14);
		let t16 = add_r(x4, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(x0, cat_w(t17, [Z; 8]));
		let t19 = lda_u32(t18, t11);
		t10 = bsl_r(t11, t19, t10);
	}
	{
		t10 = bsl_r(t12, t7, t10);
	}
	x6_8 = add_r(x5, t10);
	let t20 = mul_r(t2, x1);
	let t21 = add_r(x4, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(x0, cat_w(t22, [Z; 8]));
	let t24 = lda_u32(t23, live);
	x6_12 = add_r(x5, t24);
	x6_16 = 0i32 != 0;
	let mut t25 = [[0u8; 24]; 32];
	let t26 = words16(x6_0);
	let t27 = words8(x6_8);
	let t28 = words8(x6_12);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t25[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t25[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `phase_seal`.
#[inline(never)]
pub(super) unsafe fn i0dfbdb407578840f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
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
		let t44 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 40);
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
				let t55 = splat64((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
				let t56 = splat(t51[j]);
				let t57 = splat64((t52[32 + j] as u64) << 32 | t52[j] as u64);
				let t58 = ic759a8da0e2d9a35(l, lid0, splat(u32::MAX), t55, t56, t57);
				t53[j] = vgetq_lane_u32::<0>(t58[0]);
				t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
			}
			t48 = regs16(t53);
		} else {
			t48 = ic759a8da0e2d9a35(l, lid0, t38, t42, t44, t47);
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

/// `consolidate_sort_inner`.
#[inline(never)]
pub(super) unsafe fn i0e07ef91242d687d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16] = [[Z; 8]; 3];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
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
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t21, t22);
		let t23 = addrs_w(x12, live);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ic3ebf002afc5f71a(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t25, x9);
		let t27 = splat(4u32);
		let t28 = mul_r(t27, t26);
		let t29 = add_r(x11_16, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x11_0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x9);
	}
}

/// `consolidate_segments_items_n`.
#[inline(never)]
pub(super) unsafe fn i0e6c9841423b1561(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = i98ee053a308c1eb4(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	res = x6_36;
	return res;
}

/// `rr_field`.
#[inline(always)]
pub(super) unsafe fn i0fce76914efbaff6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4241e26883c84136(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2 = and_r(t0, t1);
	res = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32))));
	return res;
}

/// `consolidate_place_inner`.
#[inline(never)]
pub(super) unsafe fn i0fdec02ed8aa35b2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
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
	let t16 = ic1a159f529d64ab2(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ifc3b415854bb4f11(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	icab119337a3b4fa0(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i1003488dfa926c8b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i1cbab2a2d5c772d9(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i1aae886c4512f3bb(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i1aae886c4512f3bb(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !any(&t17) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			if632f7a3d9b781d3(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i1aae886c4512f3bb(l, lid0, t17, t23, x8, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = and_r(t17, t27);
			{
				let t29 = add_r(x8, t24);
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = bic_r(t17, t27);
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = add_r(x4, x5);
		let t32 = clt_r(x6, t31);
		let t33 = and_r(live, t32);
		let mut t34: [uint32x4_t; 8] = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i1aae886c4512f3bb(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_place_items_n`.
#[inline(never)]
pub(super) unsafe fn i110e395c7ea84204(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia80f21088587b443(l, lid0, live, t3, t4);
	let t6 = i98ee053a308c1eb4(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `phase_freeze`.
#[inline(never)]
pub(super) unsafe fn i11326ec98f893ca5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i21aa605487e56a14(l, lid0, live, x1);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t2, 40);
	let t4 = add64(t3, splat64(48u64));
	let t5 = lda_u8(t4, live);
	let t6 = i7607da738565e078(l, lid0, live, x0b, x0i);
	let t7 = iota(0u32);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
	iaa658ab439775097(l, lid0, live, x1, t0, t5, t9);
	let t10 = i336ea059f4954a88(l, lid0, live, x1);
	let t11 = [Z; 8];
	iaa658ab439775097(l, lid0, live, x1, t10, t11, t11);
	let t12 = id9cd7abb8bfde04c(l, lid0, live, x1);
	iaa658ab439775097(l, lid0, live, x1, t12, t11, t11);
}

/// `delta_sort_again`.
#[inline(never)]
pub(super) unsafe fn i11425e1f0f4cc7b9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	x3 = lda_u32(t1, live);
	let t2 = cge_r(x3, x2);
	let t3 = and_r(t2, live);
	if any(&t3) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t4 = splat(16u32);
	let t5 = mul_r(t4, x3);
	let t6: [uint32x4_t; 8] = lo(x1);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	sta_u32(t7, live, t5);
	let t8 = splat(4u32);
	let t9 = add_r(x1, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(x0, cat_w(t10, [Z; 8]));
	let t12 = lda_u32(t11, live);
	let t13 = splat(1u32);
	let t14 = eor_r(t12, t13);
	sta_u32(t11, live, t14);
	let t15 = mul_r(t4, x3);
	res = clt_r(t15, x2);
	return res;
}

/// `sk_page_remove`.
#[inline(never)]
pub(super) unsafe fn i1159e60f19ea159e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = iddfb8d58ea0104a1(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		return;
	}
	let t3 = add64(x0, splat64(2384u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), [Z; 8]);
	let t9 = lt64(x2, x4);
	let mut t10 = [Z; 16];
	let t11 = and_r(live, t9);
	let t12 = bic_r(live, t9);
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = eq64(x2, splat64(0u64));
	let t14 = and_r(t13, live);
	if any(&t14) {
		return;
	}
	let t15 = add64(x0, splat64(40u64));
	let t16 = lda_u64(t15, live);
	let t17 = mul64(splat64(2u64), x4);
	let t18 = mul64(t17, x2);
	let t19 = mul64(x2, x2);
	let t20 = sub64(t18, t19);
	let t21 = sub64(t16, t20);
	sta_u64(t15, live, t21);
	let t22 = add64(x0, splat64(2384u64));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t25 = cat_w(t23, t24);
	let t26 = add64(t22, t25);
	let t27 = lda_u32(t26, live);
	let t28: [uint32x4_t; 8] = lo(x2);
	let t29 = sub_r(t27, t28);
	sta_u32(t26, live, t29);
	let t30 = add64(x0, splat64(2384u64));
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t33 = cat_w(t31, t32);
	let t34 = add64(t30, t33);
	let t35 = lda_u32(t34, live);
	let t36 = [Z; 8];
	let t37 = ceq_r(t35, t36);
	let t38 = and_r(t37, live);
	if any(&t38) {
		let t39 = add64(x0, splat64(32u64));
		let t40 = lda_u64(t39, live);
		let t41 = t40;
		let t42 = sub64(t40, splat64(1u64));
		sta_u64(t39, live, t42);
	}
}

/// `stats_of`.
#[inline(never)]
pub(super) unsafe fn i1247c69c0756d331(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 36]; 32] {
	let mut x2 = [[0u8; 36]; 32];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 32] = [[0u8; 36]; 32];
	if !any(&live) { return res; }
	let t0 = i21aa605487e56a14(l, lid0, live, x0);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t2[j] as usize * 36));
	let t3 = i336ea059f4954a88(l, lid0, live, x0);
	let t4 = words8(t1);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t4[j] as usize * 36));
	let t5 = id9cd7abb8bfde04c(l, lid0, live, x0);
	let t6 = words8(t1);
	stj_u32(live, t5, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = words8(t1);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t7[j] as usize * 36));
	let t8 = splat(6u32);
	let t9 = words8(t1);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat(2u32);
	let t11 = words8(t1);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 36));
	x3 = 0u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t12 = ix_on(live, t1);
		let t13 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t12, 36);
		let t14 = iee18d63e4ba89977(l, lid0, live, x0, t13);
		let t15 = splat(1024u32);
		let t16 = add_r(t14, t15);
		let t17 = splat(1u32);
		let t18 = sub_r(t16, t17);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-10)));
		let t20 = words8(t1);
		stj_u32(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t20[j] as usize * 36));
		let t21 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `text_hex`.
#[inline(never)]
pub(super) unsafe fn i12732fbfe8186825(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: [uint32x4_t; 8] = lo(x1);
	let t2 = add64(x0, cat_w(t1, [Z; 8]));
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(t0, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = x1;
		x1 = sub_r(x1, t7);
	}
	let t9 = ceq_r(x1, x2);
	let t10 = and_r(live, t9);
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = bic_r(live, t10);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13 = clt_r(x1, x2);
			t12 = and_r(t12, t13);
			if !any(&t12) { break; }
			let t14: [uint32x4_t; 8] = lo(x1);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = sub_r(x4, t16);
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = [Z; 8];
			let t21 = and_r(t12, t19);
			let t22 = bic_r(t12, t19);
			{
				let t23 = sub_r(x4, t16);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = orr_r(x4, t24);
				let t26 = splat(97u32);
				let t27 = sub_r(t25, t26);
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = [Z; 8];
				let t31 = and_r(t22, t29);
				let t32 = bic_r(t22, t29);
				{
					let t33 = orr_r(x4, t24);
					let t34 = sub_r(t33, t26);
					let t35 = add_r(t34, t18);
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = and_r(t12, t38);
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = bic_r(live, t39);
			}
			let t41 = and_r(t12, live);
			if any(&t41) {
				let t42 = mul64(x3, splat64(16u64));
				let t43: [uint32x4_t; 8] = lo(x5);
				let t44 = add64(t42, cat_w(t43, [Z; 8]));
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = and_r(t41, t45);
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = bic_r(live, t46);
				}
			}
			let t48 = and_r(t12, live);
			let t49 = splat(1u32);
			let t50 = add_r(x1, t49);
			let t51 = x1;
			x1 = t50;
			t12 = and_r(t12, live);
		}
		if any(&live) {
			let t52: [uint32x4_t; 8] = lo(x3);
			res = bsl_r(live, t52, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `text_ascii`.
#[inline(never)]
pub(super) unsafe fn i12a40eee111ae7c8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	x4 = ic66877c3eb8a5d9c(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = and_r(t2, t3);
		if !any(&t2) { break; }
		let t4: [uint32x4_t; 8] = lo(x5);
		let t5 = add64(x0, cat_w(t4, [Z; 8]));
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = and_r(t2, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t2, live);
		let t12 = splat(1u32);
		let t13 = add_r(x5, t12);
		let t14 = x5;
		x5 = t13;
		t2 = and_r(t2, live);
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn i12bd7a990b51994e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(t1, t5);
	let t7 = and_r(live, t6);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = add_r(x2, t8);
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words8(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words8(x4);
					t16[j] = x4_j as u32;
					x4 = regs8(t16);
				}
				break;
			}
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21 = cne_r(t19, t20);
			let t22 = and_r(t17, t21);
			t10 = and_r(t10, t22);
			if !any(&t10) { break; }
			let t23 = and_r(t10, live);
			let t24 = x4;
			x4 = sub_r(x4, t23);
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = [Z; 8];
		let t27 = and_r(t7, t25);
		let t28 = bic_r(t7, t25);
		{
			let t29 = add_r(x4, t8);
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = bic_r(live, t6);
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31 = splat64(a1 as usize as u64);
		let t32 = i12a40eee111ae7c8(l, lid0, t30, t31, x2, t0, 4u32);
		x5 = bsl_r(t30, t32, x5);
		x4 = bsl_r(t30, t32, x4);
		let t33 = splat(4294967295u32);
		let t34 = ceq_r(x4, t33);
		let t35 = and_r(t30, t34);
		{
			res = bsl_r(t35, t33, res);
			live = bic_r(live, t35);
		}
	}
	if any(&live) {
		let t36 = splat64(a1 as usize as u64);
		x6 = i12732fbfe8186825(l, lid0, live, t36, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t37 = splat(4294967295u32);
		let t38 = ceq_r(x6, t37);
		let t39 = and_r(live, t38);
		{
			res = bsl_r(t39, t37, res);
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = splat(55296u32);
			let t41 = cge_r(x6, t40);
			let t42 = splat(56320u32);
			let t43 = clt_r(x6, t42);
			let t44 = and_r(t41, t43);
			let t45 = splat(1u32);
			let t46 = add_r(x5, t45);
			let t47 = clt_r(t46, t0);
			let t48 = and_r(t44, t47);
			let t49 = ix_on(live, x5);
			let t50 = ld_u8(a1 as *const u8, t49, 1);
			let t51 = splat(92i32 as u32);
			let t52 = ceq_r(t50, t51);
			let t53 = and_r(t48, t52);
			let t54 = add_r(x5, t45);
			let t55 = ix_on(live, t54);
			let t56 = ld_u8(a1 as *const u8, t55, 1);
			let t57 = splat(117i32 as u32);
			let t58 = ceq_r(t56, t57);
			let t59 = and_r(t53, t58);
			let t60 = and_r(live, t59);
			if any(&t60) {
				let t61 = splat(2u32);
				let t62 = add_r(x5, t61);
				x7 = i12a40eee111ae7c8(l, lid0, t60, t36, t62, t0, 4u32);
				let t63 = ceq_r(x7, t37);
				let mut t64 = [Z; 8];
				let t65 = and_r(t60, t63);
				let t66 = bic_r(t60, t63);
				{
					t64 = bsl_r(t65, t37, t64);
				}
				if any(&t66) {
					let t67 = add_r(x5, t61);
					let t68: [uint32x4_t; 8];
					let t69 = bits(&t66);
					if t69.count_ones() <= 2 {
						let t70 = words8(t67);
						let t71 = words8(x7);
						let mut t72 = [0u32; 32];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = splat(t70[j]);
							let t75 = splat(t71[j]);
							let t76 = i12732fbfe8186825(l, lid0, splat(u32::MAX), t36, t74, t75);
							t72[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t68 = regs8(t72);
					} else {
						t68 = i12732fbfe8186825(l, lid0, t66, t36, t67, x7);
					}
					t64 = bsl_r(t66, t68, t64);
				}
				x8 = t64;
				let t77 = cge_r(x8, t42);
				let t78 = splat(57344u32);
				let t79 = clt_r(x8, t78);
				let t80 = and_r(t77, t79);
				let t81 = and_r(t60, t80);
				if any(&t81) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t81, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t82 = sub_r(x6, t40);
					let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t82[r], vdupq_n_s32((10u32 & 31) as i32)));
					let t84 = splat(65536u32);
					let t85 = add_r(t84, t83);
					let t86 = sub_r(x8, t42);
					let t87 = add_r(t85, t86);
					res = bsl_r(t81, t87, res);
					live = bic_r(live, t81);
				}
			}
			if any(&live) {
				let t88 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t89 = [Z; 8];
				let t90 = and_r(live, t88);
				let t91 = bic_r(live, t88);
				{
					t89 = bsl_r(t90, x6, t89);
				}
				{
					t89 = bsl_r(t91, t37, t89);
				}
				res = bsl_r(live, t89, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `semi_group`.
#[inline(never)]
pub(super) unsafe fn i1328d9d2ceadca7b(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 16], x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x13, mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [[Z; 8]; 28];
	let [mut x26, mut x42] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = i40e011f09a02e2f5(l, lid0, splat(u32::MAX), arg2);
	let t1 = i25079785ac36411c(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let t4 = ne64(x5, splat64(0u64));
	let t5 = splat(if (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
	x13 = and_r(t4, t5);
	let t6 = i76118ce371601873(l, lid0, arg0, t0.as_ptr());
	let t7 = i76118ce371601873(l, lid0, arg0, t1.as_ptr());
	let t8: u32;
	if x12 {
		let t9 = iota(0u32);
		let t10 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t9, 24);
		let t11 = words8(t10);
		t8 = { let j = 0usize; t11[j] };
	} else {
		t8 = 0u32;
	}
	x16 = t8;
	let mut t12 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t13 = splat(if x12 { u32::MAX } else { 0 });
		if (x12) {
			let t14 = iota(0u32);
			let t15 = ld_u8((t6.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t14, 24);
			t13 = core::array::from_fn(|r| vceqzq_u32(t15[r]));
		}
		t12 = orr_r(x13, t13);
	}
	let mut t16 = [Z; 8];
	let t17 = mvn_r(t12);
	if any(&t12) {
		let t18 = iota(0u32);
		let t19 = ix_on(t12, t18);
		let t20 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t19, 24);
		t16 = bsl_r(t12, t20, t16);
	}
	{
		let t21 = [Z; 8];
		t16 = bsl_r(t17, t21, t16);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8((t6.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t24, 24);
		t23 = core::array::from_fn(|r| vceqzq_u32(t25[r]));
	}
	x18 = t23;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t26 = [Z; 8];
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29 = clt_r(t27, t28);
		if !all(&t29) { break; }
		x24 = i25170d045fec0f91(l, lid0, splat(u32::MAX), arg0, t6.as_ptr() as *const u8, 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: [uint32x4_t; 8] = t31;
		if any(&t31) {
			let t33 = i09865ac6f4c8f734(l, lid0, t31, arg0, arg2, x2, x24, &mut x23);
			let t34 = splat(0i32 as u32);
			let t35 = cne_r(t33, t34);
			t32 = bsl_r(t31, t35, t32);
		}
		let mut t36 = [Z; 8];
		let t37 = mvn_r(t32);
		{
			let t38 = splat(1u32);
			t36 = bsl_r(t32, t38, t36);
		}
		{
			t36 = bsl_r(t37, t26, t36);
		}
		x20 = add_r(x20, t36);
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42 = clt_r(t40, t41);
		t39 = and_r(t39, t42);
		if !any(&t39) { break; }
		x24 = i25170d045fec0f91(l, lid0, t39, arg0, t6.as_ptr() as *const u8, 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44 = cne_r(x24, t43);
		let t45 = and_r(t39, t44);
		let mut t46: [uint32x4_t; 8] = t44;
		if any(&t45) {
			let t47 = i09865ac6f4c8f734(l, lid0, t45, arg0, arg2, x2, x24, &mut x23);
			let t48 = splat(0i32 as u32);
			let t49 = cne_r(t47, t48);
			t46 = bsl_r(t45, t49, t46);
		}
		let mut t50 = [Z; 8];
		let t51 = and_r(t39, t46);
		let t52 = bic_r(t39, t46);
		{
			let t53 = splat(1u32);
			t50 = bsl_r(t51, t53, t50);
		}
		{
			t50 = bsl_r(t52, t26, t50);
		}
		let t54 = add_r(x20, t50);
		x20 = bsl_r(t39, t54, x20);
		let t55 = and_r(t39, live);
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		let t58 = clt_r(x25, x17);
		t57 = and_r(t57, t58);
		if !any(&t57) { break; }
		let mut t59 = [Z; 8];
		let t60 = t7.as_ptr() as *const u8;
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = ic3b77a2ff2c54ac0(l, lid0, t57, arg0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(0i32 as u32);
		let t64 = ceq_r(x27, t63);
		let t65 = and_r(t57, t64);
		if any(&t65) {
			t59 = orr_r(t59, t65);
		}
		let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t59[r]));
		if any(&t66) {
			let mut t67 = [Z; 8];
			let t68 = and_r(t66, x13);
			let t69 = bic_r(t66, x13);
			{
				let t70 = splat(1u32);
				t67 = bsl_r(t68, t70, t67);
			}
			{
				t67 = bsl_r(t69, t26, t67);
			}
			let t71 = add_r(x21, t67);
			x21 = bsl_r(t66, t71, x21);
			let t72 = and_r(x18, t66);
			if any(&t72) {
				let t73 = splat64(0u64);
				let t74 = i7ef319de2b78fda5(l, lid0, t66, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t63, 0u64 as u64 as usize as *const u8, t26, t73, t26, x19);
				let t75 = add_r(x20, t74);
				x20 = bsl_r(t66, t75, x20);
			}
		}
		let t76 = and_r(t57, live);
		let t77 = splat(x7);
		let t78 = add_r(x25, t77);
		x25 = bsl_r(t76, t78, x25);
	}
	let t79 = ia79d546f711e5d39(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t79);
	let t80 = ia79d546f711e5d39(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t80);
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		let t81 = ceq_r(t56, t26);
		let t82 = and_r(live, t81);
		{
			let t83: [uint32x4_t; 8];
			if x12 {
				t83 = i2f8c83c9c4679abf(l, lid0, t82, x3, x20);
			} else {
				t83 = splat(4294967295u32);
			}
			let t84 = bits(&t82);
			if t84 != 0 {
			    let j = 31 - t84.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t83)[j]);
			}
			let mut t85 = [Z; 8];
			let t86 = and_r(t82, x13);
			let t87 = bic_r(t82, x13);
			if any(&t86) {
				let t88 = i2f8c83c9c4679abf(l, lid0, t86, x5, x21);
				t85 = bsl_r(t86, t88, t85);
			}
			{
				let t89 = splat(4294967295u32);
				t85 = bsl_r(t87, t89, t85);
			}
			let t90 = bits(&t82);
			if t90 != 0 {
			    let j = 31 - t90.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t85)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t91 = splat(4294967295u32);
		x35 = t91;
		let t92 = iota(x34);
		let t93 = splat(x16);
		let t94 = clt_r(t92, t93);
		let mut t95 = [Z; 8];
		let t96 = mvn_r(t94);
		if any(&t94) {
			let t97: [uint32x4_t; 8];
			let t98 = bits(&t94);
			if t98.count_ones() <= 2 {
				let mut t99 = [0u32; 32];
				let mut t100 = t98;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t102 = splat(x34.wrapping_add(j as u32));
					let t103 = i0bb4ab9ea5ffb8ce(l, lid0, splat(u32::MAX), arg0, t101, t102);
					t99[j] = vgetq_lane_u32::<0>(t103[0]);
				}
				t97 = regs8(t99);
			} else {
				t97 = i25170d045fec0f91(l, lid0, t94, arg0, t6.as_ptr() as *const u8, 0u32, t92);
			}
			t95 = bsl_r(t94, t97, t95);
		}
		{
			t95 = bsl_r(t96, t91, t95);
		}
		x36 = t95;
		let t104 = cne_r(x36, t91);
		let mut t105 = [Z; 8];
		let t106 = mvn_r(t104);
		if any(&t104) {
			let t107 = i09865ac6f4c8f734(l, lid0, t104, arg0, arg2, x2, x36, &mut x35);
			t105 = bsl_r(t104, t107, t105);
		}
		{
			let t108 = splat(0i32 as u32);
			t105 = bsl_r(t106, t108, t105);
		}
		x37 = t105;
		let t109 = splat(0i32 as u32);
		let t110 = cne_r(x37, t109);
		let mut t111 = [Z; 8];
		let t112 = mvn_r(t110);
		{
			let t113 = splat(1u32);
			t111 = bsl_r(t110, t113, t111);
		}
		{
			t111 = bsl_r(t112, t26, t111);
		}
		let t114 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t111, x6, x7, arg8);
		let t115 = iota(0u32);
		x38_0 = ld_u32((t114.as_ptr() as *const u8) as *const u8, t115, 8);
		x38_4 = ld_u32((t114.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t116 = cne_r(x37, t109);
		let t117 = splat(x19);
		let t118 = ceq_r(x37, t117);
		let t119 = and_r(t116, t118);
		let mut t120 = [Z; 8];
		let t121 = mvn_r(t119);
		{
			let t122 = splat(1u32);
			t120 = bsl_r(t119, t122, t120);
		}
		{
			t120 = bsl_r(t121, t26, t120);
		}
		let t123 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t120, x6, x7, arg8);
		x39_0 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t115, 8);
		x39_4 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t124 = cne_r(x37, t109);
		let t125 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t126 = and_r(t124, t125);
		if any(&t126) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t127 = splat(x28);
				let t128 = add_r(t127, x30);
				let t129 = add_r(t128, x38_0);
				let t130 = splat64(arg0 as usize as u64);
				let t131 = splat(x40);
				let t132 = i6bbaf536519a0cad(l, lid0, t126, t130, x35, x36, t131);
				i2f74fb015bce0545(l, lid0, t126, x3, t129, x40, t132);
				let t133 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t134 = splat(x28);
			let t135 = add_r(t134, x30);
			let t136 = add_r(t135, x38_0);
			i8354c0011105e940(l, lid0, t126, x3, t136, x37);
		}
		let t137 = cne_r(x37, t109);
		let t138 = splat(x19);
		let t139 = ceq_r(x37, t138);
		let t140 = and_r(t137, t139);
		if any(&t140) {
			let t141 = add_r(x31, x39_0);
			let t142 = splat64(arg0 as usize as u64);
			let t143 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t144 = i6bbaf536519a0cad(l, lid0, t140, t142, x35, x36, t143);
			i570362f56da570fd(l, lid0, t140, x4, t141, t144);
		}
		x30 = add_r(x30, x38_4);
		x31 = add_r(x31, x39_4);
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		let t145 = splat(x41);
		let t146 = clt_r(t145, x17);
		if !any(&t146) { break; }
		x42 = splat64(0i64 as u64);
		let t147 = iota(x6.wrapping_add(x41));
		let t148 = splat(u32::MAX);
		let t149 = t7.as_ptr() as *const u8;
		let t150 = t1.as_ptr();
		let t151 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = ic3b77a2ff2c54ac0(l, lid0, t148, arg0, t149, 0u32, t150, t151, t147, &mut x42);
		let t152 = splat(1i32 as u32);
		let t153 = ceq_r(x43, t152);
		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t153[r]));
		let t155 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t156 = cne_r(t154, t155);
		let mut t157 = [Z; 8];
		let t158 = mvn_r(t156);
		{
			t157 = bsl_r(t156, t152, t157);
		}
		{
			let t159 = splat((-1i32) as u32);
			t157 = bsl_r(t158, t159, t157);
		}
		x44 = t157;
		let t160 = splat(0i32 as u32);
		let t161 = cne_r(x43, t160);
		let t162 = and_r(x18, t161);
		let mut t163 = [Z; 8];
		let t164 = mvn_r(t162);
		if any(&t162) {
			let t165 = splat64(0u64);
			let t166 = ib5abbcf890d2630e(l, lid0, t162, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t26, t165, t26, x19);
			t163 = bsl_r(t162, t166, t163);
		}
		{
			t163 = bsl_r(t164, t26, t163);
		}
		x45 = t163;
		let t167 = cne_r(x43, t160);
		let t168 = and_r(x13, t167);
		let mut t169 = [Z; 8];
		let t170 = mvn_r(t168);
		{
			let t171 = splat(1u32);
			t169 = bsl_r(t168, t171, t169);
		}
		{
			t169 = bsl_r(t170, t26, t169);
		}
		let t172 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t169, x6, x7, arg8);
		let t173 = iota(0u32);
		x46_0 = ld_u32((t172.as_ptr() as *const u8) as *const u8, t173, 8);
		x46_4 = ld_u32((t172.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t174 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t174.as_ptr() as *const u8) as *const u8, t173, 8);
		x47_4 = ld_u32((t174.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t175 = splat(x19);
		let t176 = ceq_r(x44, t175);
		let mut t177 = [Z; 8];
		let t178 = mvn_r(t176);
		{
			t177 = bsl_r(t176, x45, t177);
		}
		{
			t177 = bsl_r(t178, t26, t177);
		}
		let t179 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t177, x6, x7, arg8);
		x48_0 = ld_u32((t179.as_ptr() as *const u8) as *const u8, t173, 8);
		x48_4 = ld_u32((t179.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t180 = cne_r(x43, t160);
		let t181 = and_r(x13, t180);
		let t182 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t183 = and_r(t181, t182);
		{
			let t184 = splat(x29);
			let t185 = add_r(t184, x32);
			let t186 = add_r(t185, x46_0);
			i2f74fb015bce0545(l, lid0, t183, x5, t186, 0u32, x42);
			let t187 = splat(x29);
			let t188 = add_r(t187, x32);
			let t189 = add_r(t188, x46_0);
			i8354c0011105e940(l, lid0, t183, x5, t189, x43);
		}
		let t190 = cne_r(x45, t26);
		if any(&t190) {
			let t191: *const u8;
			if ((x28) != (4294967295u32)) {
				let t192 = (bits(&t190).trailing_zeros() as usize).min(31);
				let t193 = words16(x3);
				t191 = { let j = t192; (((t193[32 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8) };
			} else {
				t191 = 0u64 as u64 as usize as *const u8;
			}
			let t194 = splat(x28);
			let t195 = add_r(t194, x30);
			let t196 = add_r(t195, x47_0);
			let t197 = add_r(x31, x48_0);
			let t198 = ib5abbcf890d2630e(l, lid0, t190, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t191, t196, x4, t197, x19);
		}
		x32 = add_r(x32, x46_4);
		x30 = add_r(x30, x47_4);
		x31 = add_r(x31, x48_4);
		x41 = x41.wrapping_add(x7);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		let t199 = ceq_r(t56, t26);
		let t200 = and_r(live, t199);
		{
			let t201 = ic29912d03bba47ec(l, lid0, t200, x4, x31);
		}
	}
}

/// `clif_f16_length`.
#[inline(always)]
pub(super) unsafe fn i135458d29f89561b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i7ab2e84701c11358(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `merge_xpasses_items_inner`.
#[inline(never)]
pub(super) unsafe fn i137a15cbc6228886(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ieab8625e25830326(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `part_of`.
#[inline(never)]
pub(super) unsafe fn i13fa9d064379a817(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(4u64));
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = mul_r(t15, x2);
		let t17 = add_r(t14, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(t12, cat_w(t18, [Z; 8]));
		let t20 = lda_u32(t19, t8);
		let t21 = i2cb2db6054bee331(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `clif_f16_end`.
#[inline(never)]
pub(super) unsafe fn i14251cddaa567023(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i3cadeb3d07e16505(l, lid0, live, x0, x1, x2);
	let t0 = ifa64cc28e4987ce3(l, lid0, live, x0, x1, x2);
	let t1 = iea075fc73dd7856a(l, lid0, live, t0, x3);
	let t2 = add64(x1, splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t1, t3);
	return res;
}

/// `consolidate_segments_items_inner`.
#[inline(never)]
pub(super) unsafe fn i143dddccca1a3a3b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i0e6c9841423b1561(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `order_fences_items_n`.
#[inline(never)]
pub(super) unsafe fn i14d017ee9ad21553(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_96, mut x6_120] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i51d2bb07a337a1fd(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ia80f21088587b443(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, x6_120);
	let t10 = bic_r(live, x6_120);
	{
		let t11 = [Z; 8];
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_96, t8);
	}
	res = t8;
	return res;
}

/// `cache_open_open_items_n`.
#[inline(always)]
pub(super) unsafe fn i14fa43374e97afce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `src_cmp`.
#[inline(never)]
pub(super) unsafe fn i1504a5cad5e3d134(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = if10ad79210918743(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64(48u32.wrapping_add(x3) as u64));
		x5 = lda_u8(t6, t0);
		x6 = if86de6c19dcaa840(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = if86de6c19dcaa840(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = and_r(t0, t7);
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = [Z; 8];
			let t11 = and_r(t8, t9);
			let t12 = bic_r(t8, t9);
			{
				let t13 = splat((-1i32) as u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = bic_r(live, t8);
		}
		let t15 = and_r(t0, live);
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = bsl_r(live, t17, res);
		live = bic_r(live, live);
	}
	res
}

/// `ord_of`.
#[inline(never)]
pub(super) unsafe fn i152034257eaa98e4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = ifc3b415854bb4f11(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id98c1ebc14e880b5(l, lid0, live, t3, t4);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u32(live, t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words8(t8);
		stj_u32(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words8(t8);
	stj_u32(live, t14, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = idbb101980534bd19(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t20 = words8(t8);
	stj_u8(live, t19, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t23, 128);
	let t25 = sub_r(t22, t24);
	let t26 = words8(t8);
	stj_u32(live, t25, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = add_r(t28, t29);
	let t31 = splat(1u32);
	let t32 = sub_r(t30, t31);
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6)));
	let t34 = words8(t8);
	stj_u32(live, t33, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = add64(x4, splat64(352u64));
	let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(352u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: [uint32x4_t; 8] = lo(t37);
	let t39 = splat(384u32);
	let t40 = add_r(t39, t38);
	let t41 = words8(t8);
	stj_u32(live, t40, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = add_r(t43, t44);
	let t46 = words8(t8);
	stj_u32(live, t45, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = mul_r(t51, t50);
	let t53 = splat(7u32);
	let t54 = add_r(t52, t53);
	let t55 = splat(!7u32);
	let t56 = and_r(t54, t55);
	let t57 = add_r(t48, t56);
	let t58 = words8(t8);
	stj_u32(live, t57, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = mul_r(t63, t62);
	let t65 = add_r(t60, t64);
	let t66 = words8(t8);
	stj_u32(live, t65, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = add_r(t68, t69);
	let t71 = words8(t8);
	stj_u32(live, t70, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `cache_commit_commit_inner`.
#[inline(never)]
pub(super) unsafe fn i1548c907dd263833(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x10 = [Z; 16];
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
		let t10 = splat64(arg0 as usize as u64);
		let t11 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ifc3b415854bb4f11(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = add64(x10, splat64(328u64));
		let t14: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		let t15 = splat64((arg2 as *const u64).read_unaligned());
		sta_u64(t13, live, t15);
		let t16 = add64(x10, splat64(336u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t18 = splat64(0u64);
		sta_u64(t16, live, t18);
	}
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn i15a6c470cbc4be7d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = ia19e20c323b2d5a8(l, lid0, live, x0, t2, x2, x3);
	return res;
}

