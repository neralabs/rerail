//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `intern_hash_inner`.
pub(super) unsafe fn i6e366c5b45e2e5af(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9, mut x13, mut x14] = [[Z; 8]; 4];
	let [mut x15, mut x16] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t1, &mut x7);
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
		let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = i01f4ad6e4650b713(l, lid0, live, arg0, arg1, arg2);
		let t12 = splat64(arg0 as usize as u64);
		let t13 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i3aa3db96d2048988(l, lid0, live, t12, t13);
		let t15 = i543ae7f06b45c27e(l, lid0, live, t14);
		let t16 = iota(0u32);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168)));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168)));
		let t19 = cat_w(lo(t17), lo(t18));
		let t20 = add64(splat64((t11.as_ptr() as *const u8) as usize as u64), t19);
		let t21 = cat_w(lo(t20), hi(t20));
		let t22 = i52077174cc413ce0(l, lid0, live, t21, x9);
		x13 = t0;
		x14 = t0;
		let t23 = ix_on(live, t16);
		let t24 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t23, 56);
		let t25 = tst_r(t24, t24);
		let t26 = and_r(live, t25);
		if any(&t26) {
			let t27 = i6c394b70b3f29a51(l, lid0, t26, t22.as_ptr() as *const u8, 0u32);
			let t28 = i805d956b93d87938(l, lid0, t26, t15.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t27);
			x13 = bsl_r(t26, t28, x13);
			let t29 = splat(4294967295u32);
			let t30 = ceq_r(x13, t29);
			let t31 = and_r(t26, t30);
			if any(&t31) {
				let t32 = ix_on(t31, t16);
				let t33 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t32, 56);
				let t34 = tst_r(t33, t33);
				let mut t35 = [Z; 8];
				let t36 = and_r(t31, t34);
				let t37 = bic_r(t31, t34);
				{
					t35 = bsl_r(t36, t29, t35);
				}
				{
					let t38 = splat(4294967294u32);
					t35 = bsl_r(t37, t38, t35);
				}
				x13 = bsl_r(t31, t35, x13);
			}
		}
		let t39 = ix_on(live, t16);
		let t40 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t39, 56);
		let t41 = tst_r(t40, t40);
		let t42 = and_r(live, t41);
		if any(&t42) {
			let t43 = i6c394b70b3f29a51(l, lid0, t42, (t22.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			let t44 = i805d956b93d87938(l, lid0, t42, t15.as_ptr() as *const u8, 0u32, (t22.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t43);
			x14 = bsl_r(t42, t44, x14);
			let t45 = splat(4294967295u32);
			let t46 = ceq_r(x14, t45);
			let t47 = and_r(t42, t46);
			{
				x14 = bsl_r(t47, t45, x14);
			}
		}
		let t48 = splat64(arg0 as usize as u64);
		let t49 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i3aa3db96d2048988(l, lid0, live, t48, t49);
		let t50 = addrs_w(x15, live);
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168)));
		let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168)));
		let t53 = cat_w(lo(t51), lo(t52));
		let t54 = add64(splat64((t11.as_ptr() as *const u8) as usize as u64), t53);
		let t55 = cat_w(lo(t54), hi(t54));
		x16 = i5103b4c9a40ad0c8(l, lid0, live, t55, x9);
		let t56 = add64(x15, x16);
		sta_u32(t56, live, x13);
		let t57 = add64(x16, splat64(4u64));
		let t58 = add64(x15, t57);
		sta_u32(t58, live, x14);
	}
}

/// `order_passes_more`.
pub(super) unsafe fn i6e379b791c2b6c0b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_112] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i918684c39de6c31a(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id3009ad437822de7(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	res = i5ce88742d7990184(l, lid0, live, x7, x6_112, x6_92);
	return res;
}

/// `consolidate_place_items_inner`.
pub(super) unsafe fn i6e3852bdb0389456(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					let t11 = i7177e60dc9dd20e1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `ix_ordered`.
pub(super) unsafe fn i6e57cc9e5a5058e3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ibec3ddd9b3b20463(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = add_r(t0, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6 = [Z; 8];
	res = cne_r(t5, t6);
	return res;
}

/// `kctx`.
pub(super) unsafe fn i6ec95f82969cc5c1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 16]; 32] {
	let [mut x1_8, mut x1_12] = [[Z; 8]; 2];
	let mut x1_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 32];
	let t6 = words16(x1_0);
	let t7 = words8(x1_8);
	let t8 = words8(x1_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i6f2b3e0d80838e58(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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

/// `cache_sizes`.
pub(super) unsafe fn i6f9bc2d1ec0647cc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	res = i07de39ea21d21c52(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn i6f9be062f0aa221e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					t6 = i707f52abb981d287(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn i703d19320c35c758(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = id3009ad437822de7(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = if603fa5a2cbdef92(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i560f8a67448c17b2(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = ie56fccb7fd9ac568(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t19 = splat(24u32);
		let t20 = i586c31f8b5cdc305(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = iab5d927c3ba020ce(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = ib0396d47fde2d2b9(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t27 = mul_r(t25, t26);
		let t28 = splat(32u32);
		let t29 = i586c31f8b5cdc305(l, lid0, t14, t22, t28, t27);
		let t30 = add_r(t20, t29);
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
pub(super) unsafe fn i707f52abb981d287(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i7111500f0ffa280b(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8_x4: *const u8) -> [uint32x4_t; 16] {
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
		let t0 = ifce6a98ea1ced818(l, lid0, x1, x8);
		x1 = i15a07e0c18c6f519(l, lid0, x0, x1, t0);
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
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: [uint32x4_t; 8] = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = ie67720e8fa58ae66(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn i7177e60dc9dd20e1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id3009ad437822de7(l, lid0, live, t3, t4);
	let t6 = if603fa5a2cbdef92(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i560f8a67448c17b2(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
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

/// `ix_place`.
pub(super) unsafe fn i71d032ed7962ba01(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [[Z; 8]; 10];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = mul_r(x4, t0);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	x7 = mul_r(t2, x6);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x8 = mul_r(t4, x4);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x5);
	let t7 = add_r(x2, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x1, cat_w(t8, [Z; 8]));
	x9 = lda_u32(t9, live);
	let t10 = sub_r(x5, x8);
	x10 = add_r(x7, t10);
	let t11 = sub_r(x3, x7);
	let t12 = clt_r(t11, x6);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = add_r(x7, x6);
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !any(&t17) { break; }
		let mut t19 = [Z; 8];
		let t20 = ceq_r(x12, x8);
		let t21 = and_r(t17, t20);
		if any(&t21) {
			t19 = orr_r(t19, t21);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r]));
		if any(&t22) {
			x13 = x12;
			let t23 = sub_r(x11, x12);
			let t24 = clt_r(t23, x4);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = add_r(x12, x4);
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !any(&t29) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = i5626d438853a3372(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = and_r(t29, t37);
				{
					let t39 = splat(1u32);
					let t40 = add_r(x15, t39);
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = bic_r(t29, t37);
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = sub_r(x13, x12);
			let t43 = add_r(x10, t42);
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = and_r(t17, live);
		let t45 = add_r(x12, x4);
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `live_row`.
pub(super) unsafe fn i720303b75c24b1b5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = if51009644a07d42b(l, lid0, t0, t5, x3);
		x5 = ib11c4795ac25a6c6(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = and_r(t0, t7);
		let mut t9: [uint32x4_t; 8] = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 40);
			let t12 = ic766acad52c9249a(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = and_r(t0, t9);
		{
			res = bsl_r(t13, x5, res);
			live = bic_r(live, t13);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t16, 64);
		}
		let t17 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = bic_r(live, live);
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn i721ff65ecea11212(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x10 = [Z; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [[Z; 16]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i4f5823de81406350(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i4f5823de81406350(l, lid0, live, x0b, x0i, 32u32);
	x4 = add64(x3, t0);
	x5 = i4f5823de81406350(l, lid0, live, x0b, x0i, 48u32);
	x6 = ic47ea85c887326d9(l, lid0, live, x0b, x0i, 80u32, 8u32);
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
				let t27 = ia87a7e6c969c02cd(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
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

/// `merge_seal_items_inner`.
pub(super) unsafe fn i72cca21d1addaec6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					t6 = i35734a1bfff3cade(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_sort_start`.
pub(super) unsafe fn i72f69729d9d58a91(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = splat(64u32);
	sta_u32(t1, live, t2);
	let t3 = splat(4u32);
	let t4 = add_r(x1, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x0, cat_w(t5, [Z; 8]));
	let t7 = [Z; 8];
	sta_u32(t6, live, t7);
}

/// `order_rank_inner`.
pub(super) unsafe fn i734c933d4f240702(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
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
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i5890ccb7c6fb5a2c(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t15, 128);
		let t17 = add_r(t16, x9);
		let t18 = i24fca516fd738b9c(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		let t21 = i00230ba43d7b5e58(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t20, x9);
		let t22 = splat(4u32);
		let t23 = mul_r(t22, t21);
		let t24 = add_r(t18, t23);
		let t25: [uint32x4_t; 8] = lo(t24);
		let t26 = add64(x11, cat_w(t25, [Z; 8]));
		sta_u32(t26, live, t17);
	}
}

/// `atom_hash`.
pub(super) unsafe fn i735310ba0bae4931(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ie32bc0c1b30dd40b(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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
				let t27 = i7e6161964ad8fb6b(l, lid0, t26, x1, x2);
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
		let t34 = i7e6161964ad8fb6b(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = i7e6161964ad8fb6b(l, lid0, live, x1, t35);
	return res;
}

/// `ukl_sg_shuffle_up`.
pub(super) unsafe fn i73b915218d3733dc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let t2 = splat(x1);
	let t3 = words8(t2);
	let mut t4 = [0u32; 32];
	for j in 0..32 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs8(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

/// `semi_flipped`.
pub(super) unsafe fn i73c725b4b9d339a1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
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
	let t4 = ife5d9eed14f79788(l, lid0, live, t2, t3, x4);
	let t5 = mvn_r(t4);
	let t6 = bic_r(live, t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = ife5d9eed14f79788(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = and_r(live, t7);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = i1e74a478dc854853(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t17 = i0d4d4ab28608e86f(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t18 = mvn_r(t17);
		let t19 = and_r(live, t18);
		let mut t20: [uint32x4_t; 8] = t18;
		if any(&t19) {
			let t21 = i408611cebe3563ea(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 16]; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = bic_r(live, live);
	}
	res
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn i73c98f8400ee4390(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(344u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `k0_pass_keep_items_inner`.
pub(super) unsafe fn i7454dd1c34fb59b3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					t6 = i522632a288ddf539(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `blob_find`.
pub(super) unsafe fn i7472e2d34b728c1c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3: &mut [[uint32x4_t; 8]; 6]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i2aa68c041d34e609(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = i5f21ac5516a41319(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = and_r(t8, t10);
		if !any(&t8) { break; }
		let mut t11 = [Z; 8];
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r]));
			t12 = and_r(t12, t13);
			if !any(&t12) { break; }
			let t14 = splat64(arg0 as usize as u64);
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i2e3aab8968491d91(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = and_r(t12, live);
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = mvn_r(x6);
		let t23 = and_r(t8, t22);
		if any(&t23) {
			t11 = orr_r(t11, t23);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r]));
		if any(&t24) {
			let t25 = splat64(arg0 as usize as u64);
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i2e3aab8968491d91(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			(*x3)[0] = bsl_r(t24, t29, (*x3)[0]);
			let t30 = splat64(arg0 as usize as u64);
			let t31 = splat(x1);
			let t32 = splat(5u32);
			let t33 = i2e3aab8968491d91(l, lid0, t24, t30, t31, x5, t32);
			(*((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16])) = bsl_w(t24, t33, *((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16]));
			let t34 = splat64(arg0 as usize as u64);
			let t35 = splat(x1);
			let t36 = splat(6u32);
			let t37 = i2e3aab8968491d91(l, lid0, t24, t34, t35, x5, t36);
			(*((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16])) = bsl_w(t24, t37, *((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16]));
			let t38 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t38, res);
			live = bic_r(live, t24);
		}
		let t39 = and_r(t8, live);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t42 = cat_w(lo(t40), lo(t41));
		let t43 = add64(splat64((t1.as_ptr() as *const u8) as usize as u64), t42);
		let t44 = cat_w(lo(t43), hi(t43));
		let t45 = i5f21ac5516a41319(l, lid0, t39, t44);
		x5 = bsl_r(t39, t45, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_digests_items_n`.
pub(super) unsafe fn i7479d538ebec64a9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id3009ad437822de7(l, lid0, live, t3, t4);
	let t6 = if603fa5a2cbdef92(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i560f8a67448c17b2(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ie56fccb7fd9ac568(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		let t16 = splat(64u32);
		let t17 = add_r(t15, t16);
		let t18 = splat(1u32);
		let t19 = sub_r(t17, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6)));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `kill_less`.
pub(super) unsafe fn i76359b6e8c467625(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x1);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14 = mul_r(t5, x2);
	let t15 = add_r(t13, t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17 = add64(t11, cat_w(t16, [Z; 8]));
	x4 = lda_u32(t17, live);
	let t18 = cne_r(x3, x4);
	let t19 = and_r(live, t18);
	{
		let t20 = clt_r(x3, x4);
		res = bsl_r(t19, t20, res);
		live = bic_r(live, t19);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25 = mul_r(t5, x1);
		let t26 = add_r(t24, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t22, cat_w(t27, [Z; 8]));
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33 = mul_r(t5, x2);
		let t34 = add_r(t32, t33);
		let t35: [uint32x4_t; 8] = lo(t34);
		let t36 = add64(t30, cat_w(t35, [Z; 8]));
		x6 = lda_u32(t36, live);
		let t37 = cne_r(x5, x6);
		let t38 = and_r(live, t37);
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = bic_r(live, t38);
		}
		if any(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `consolidate_rowsout_inner`.
pub(super) unsafe fn i764684233915c32a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	x8 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, t0, &mut x7);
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
		let t8 = ic1bcbe92aa148037(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i8d9c649eff7b3de5(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = if603fa5a2cbdef92(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i3aa3db96d2048988(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = i3aa3db96d2048988(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = if446697f461d4b94(l, lid0, live, t23, t25, t30);
		let t32 = ie56fccb7fd9ac568(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			i4b7b483fb4257258(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
			ib6914b1a71457aa2(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
		}
		let t35 = ifbe08c4a43bfefb1(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = ib0396d47fde2d2b9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = mul_r(t37, t38);
		let t40 = clt_r(x9, t39);
		let t41 = and_r(live, t40);
		if any(&t41) {
			let t42 = i6ddc94641ac60ef4(l, lid0, t41, t10.as_ptr() as *const u8, 0u32, x12);
			iaaf77e490668ede2(l, lid0, t41, x12, t31.as_ptr() as *const u8, 0u32, t42.as_ptr() as *const u8, 0u32, x9);
		}
	}
}

/// `stats_of`.
pub(super) unsafe fn i76642e1212a216b0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 36]; 32] {
	let mut x2 = [[0u8; 36]; 32];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 32] = [[0u8; 36]; 32];
	if !any(&live) { return res; }
	let t0 = i4e4e6f6e3f5f1a18(l, lid0, live, x0);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t2[j] as usize * 36));
	let t3 = i73c98f8400ee4390(l, lid0, live, x0);
	let t4 = words8(t1);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t4[j] as usize * 36));
	let t5 = iaa2f8b4993a631b0(l, lid0, live, x0);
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
		let t14 = if77a290e38ab83ec(l, lid0, live, x0, t13);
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

/// `clif_f16_side`.
pub(super) unsafe fn i76d95dca4fb6437a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = if3d55957e08392f8(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = if3d55957e08392f8(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
	let t0 = splat(4u32);
	let t1 = mul_r(x6, t0);
	let t2 = if3baf779d656b2d7(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = mul_r(x6, t0);
	let t4 = add_r(t3, t0);
	let t5 = if3baf779d656b2d7(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = if3d55957e08392f8(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8 = add_r(t6, t7);
	x9 = core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))));
	let t9 = mul_r(x6, t0);
	let t10 = sub_r(x9, t9);
	x10 = idbca84e620c455c9(l, lid0, live, t0, t10);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))));
	let t12 = splat(3u32);
	x11 = and_r(t11, t12);
	let t13 = [Z; 8];
	let t14 = ceq_r(x11, t13);
	let mut t15 = [Z; 8];
	let t16 = and_r(live, t14);
	let t17 = bic_r(live, t14);
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = sub_r(x11, t18);
		let t20 = splat(2u32);
		let t21 = mul_r(t20, t19);
		let t22 = add_r(x7, t21);
		let t23 = idbca84e620c455c9(l, lid0, t17, t22, x8);
		let t24 = if3baf779d656b2d7(l, lid0, t17, x0, x1, x4, t23, 2u32);
		let t25: [uint32x4_t; 8] = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = mul_r(t26, x11);
	let t28 = add_r(x7, t27);
	let t29 = idbca84e620c455c9(l, lid0, live, t28, x8);
	let t30 = if3baf779d656b2d7(l, lid0, live, x0, x1, x4, t29, 2u32);
	x13 = lo(t30);
	let t31 = mul_r(t26, x10);
	x14 = add_r(x7, t31);
	x15 = and_r(x3, t7);
	x16 = 9259542123273814144u64;
	let t32: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t32, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		let t34 = clt_r(x19, x13);
		t33 = and_r(t33, t34);
		if !any(&t33) { break; }
		let t35 = add_r(x14, x19);
		let t36 = idbca84e620c455c9(l, lid0, t33, t35, x8);
		x20 = if3baf779d656b2d7(l, lid0, t33, x0, x1, x4, t36, 8u32);
		let t37 = orr_r(x20, splat64(x16));
		let t38 = and_r(x17, splat64(!x16));
		x21 = sub64(t37, t38);
		let t39: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t40 = and_r(t39, x17);
		let t41 = eor_r(x20, x17);
		let t42 = mvn_r(t41);
		let t43 = mvn_r(x21);
		let t44 = and_r(t42, t43);
		let t45 = orr_r(t40, t44);
		x22 = and_r(splat64(x16), t45);
		x23 = sub_r(x13, x19);
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = [Z; 16];
		let t49 = and_r(t33, t47);
		let t50 = bic_r(t33, t47);
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = mul_r(t46, x23);
			let t52: [uint32x4_t; 8] = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = sub64(t53, splat64(1u64));
			let t55 = and_r(x22, t54);
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = ia3eb2348555f2fa4(l, lid0, t33, t48);
		let t57 = add_r(x18, t56);
		x18 = bsl_r(t33, t57, x18);
		let t58 = and_r(t33, live);
		x19 = add_r(x19, t46);
	}
	x12 = x18;
	let t59 = if3d55957e08392f8(l, lid0, live, x0, x1, 16u32);
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32))));
	let t61 = splat(15u32);
	x24 = and_r(t60, t61);
	let t62 = splat(1u32);
	let t63 = sub_r(x10, t62);
	let t64 = mul_r(t26, t63);
	let t65 = add_r(x7, t64);
	let t66 = idbca84e620c455c9(l, lid0, live, t65, x8);
	let t67 = if3baf779d656b2d7(l, lid0, live, x0, x1, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = add_r(x14, x25);
	let t69 = mul_r(x12, x24);
	let t70 = add_r(t68, t69);
	x26 = idbca84e620c455c9(l, lid0, live, t70, x8);
	let t71 = if3baf779d656b2d7(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t72 = i3e43f4f468bc5637(l, lid0, live, x24);
	res = and_r(t71, t72);
	return res;
}

/// `sk_ranks_made`.
pub(super) unsafe fn i76daa2a0ebd7ada0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = splat(x1);
		let t1 = i6a93d7b479b03dc1(l, lid0, live, x0, t0);
		let t2 = add64(x0, splat64(80u64));
		let t3 = add64(t2, splat64(x1 as u64));
		let t4 = splat(t1 as u32);
		sta_u8(t3, live, t4);
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t6 = add64(x0, splat64(8u64));
	let t7 = splat64(3u64);
	sta_u64(t6, live, t7);
	let t8 = add64(x0, splat64(16u64));
	let t9 = splat64(18446744073709551615u64);
	sta_u64(t8, live, t9);
}

/// `rr_text`.
pub(super) unsafe fn i76e60c8dc53ad20f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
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
	x2_8 = id9bee89380294ba2(l, lid0, live, t6, t7, x1);
	let t9 = add64(x0, splat64(8u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = add64(x0, splat64(32u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = if686f27627417f21(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 32];
	let t15 = words16(x2_0);
	let t16 = words8(x2_8);
	let t17 = words8(x2_12);
	for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `consolidate_passes_items_n`.
pub(super) unsafe fn i7799c08eae2b9266(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id3009ad437822de7(l, lid0, live, t3, t4);
	let t6 = if603fa5a2cbdef92(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = i586c31f8b5cdc305(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i77c73343185bf453(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [uint32x4_t; 16] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = [Z; 8];
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = i16f7d3ff32201b3a(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = and_r(t4, t6);
		t2 = and_r(t2, t7);
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10 = clt_r(t9, x5);
			t8 = and_r(t8, t10);
			if !any(&t8) { break; }
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32))));
			let t12 = splat(255u32);
			let t13 = and_r(t11, t12);
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t15 = splat(8u32);
			let t16 = mul_r(t15, t14);
			let t17: [uint32x4_t; 8] = lo(t13);
			let t18: [uint32x4_t; 8] = lo(t16);
			let t19 = shlv64(cat_w(t17, [Z; 8]), t18);
			let t20 = orr_r(x2, t19);
			x2 = bsl_w(t8, t20, x2);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t22 = splat(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = and_r(t8, t23);
			{
				let t25 = i7e6161964ad8fb6b(l, lid0, t24, x1, x2);
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t26 = and_r(t8, live);
			let t27 = x7;
			x7 = x7.wrapping_add(1u32);
			let t28 = x6;
			x6 = sub_r(x6, t26);
		}
	}
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t30 = cne_r(t29, t1);
	let t31 = and_r(live, t30);
	{
		let t32 = i7e6161964ad8fb6b(l, lid0, t31, x1, x2);
		x1 = bsl_w(t31, t32, x1);
	}
	let t33 = cat_w(lo(x6), [Z; 8]);
	res = i7e6161964ad8fb6b(l, lid0, live, x1, t33);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i77cd1352d7ddb992(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 4160);
	ib92b121bf453a12e(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 4160);
	res = i24ece5afc9166e0f(l, lid0, live, t4, x1, x2);
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i7834e10f93c4d2b3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = iafab7ef9b7ca4694(l, lid0, live, x0, &mut (*x1), x2);
	res = ia4b02328729ab634(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `drop_part`.
pub(super) unsafe fn i787c9753e7e460c3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: i32) -> [uint32x4_t; 8] {
	let mut x6: [[uint32x4_t; 8]; 65] = [[Z; 8]; 65];
	let mut x7: [[uint32x4_t; 8]; 65] = [[Z; 8]; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [[Z; 8]; 5];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x8 = [Z; 8];
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i63c78e195a0aa5bf(l, lid0, live, x0b.wrapping_add((x9 as u64).wrapping_mul(64u64) as usize), x0i, x2);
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
		t7 = and_r(t7, t8);
		if !any(&t7) { break; }
		let mut t9 = [Z; 8];
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13 = clt_r(x6[t11], x7[t12]);
			let t14 = and_r(t7, t13);
			let mut t15: [uint32x4_t; 8] = t13;
			if any(&t14) {
				let t16 = ceq_r(x11, t10);
				let t17 = bic_r(t14, t16);
				let mut t18: [uint32x4_t; 8] = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20 = iota(x0i);
					let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t20[r], vdupq_n_u32(4160)));
					let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t20[r], vdupq_n_u32(4160)));
					let t23 = cat_w(lo(t21), lo(t22));
					let t24 = add64(splat64(x0b as usize as u64), t23);
					let t25 = cat_w(lo(t24), hi(t24));
					let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
					let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
					let t28 = cat_w(t26, t27);
					let t29 = add64(t25, t28);
					let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t32 = cat_w(t30, t31);
					let t33: [u32; 32] = words8(t17);
					let t34: [u32; 32] = core::array::from_fn(|j| if t33[j] != 0 { let e = words8(lo(t32))[j] / 4; assert!(e < 65); e } else { 0 });
					let t35 = regs8(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t34[j] as usize * 32 + j)));
					let t36 = i4c4b68edb4f41cad(l, lid0, t17, x0b.wrapping_add((x12 as u64).wrapping_mul(64u64) as usize), x0i, x6[t19], t29, t35);
					t18 = bsl_r(t17, t36, t18);
				}
				t15 = bsl_r(t14, t18, t15);
			}
			let t37 = and_r(t7, t15);
			{
				let t38 = splat(x12);
				x11 = bsl_r(t37, t38, x11);
			}
			let t39 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t40 = ceq_r(x11, t10);
		let t41 = and_r(t7, t40);
		{
			res = bsl_r(t41, x8, res);
			live = bic_r(live, t41);
		}
		let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t9[r]));
		if any(&t42) {
			let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
			let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
			let t45 = cat_w(t43, t44);
			let t46: [u32; 32] = words8(t42);
			let t47: [u32; 32] = core::array::from_fn(|j| if t46[j] != 0 { let e = words8(lo(t45))[j] / 4; assert!(e < 65); e } else { 0 });
			let t48 = regs8(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t47[j] as usize * 32 + j)));
			let t49 = t48;
			let t50 = splat(1u32);
			let t51 = add_r(t48, t50);
			let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
			let t54 = cat_w(t52, t53);
			let t55: [u32; 32] = words8(t42);
			let t56: [u32; 32] = core::array::from_fn(|j| if t55[j] != 0 { let e = words8(lo(t54))[j] / 4; assert!(e < 65); e } else { 0 });
			let t57: [u32; 32] = words8(t42);
			let t58 = words8(t51);
			for j in 0..32 { if t57[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t56[j] as usize * 32 + h * 32 + j) = t58[h * 32 + j]; } } }
			x13 = t49;
			let t59 = if288d29527766310(l, lid0, t42, x0b, x0i, x11, x2, x13);
			let t60 = and_r(t42, t59);
			if any(&t60) {
				t9 = orr_r(t9, t60);
			}
			let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t9[r]));
			if any(&t61) {
				let t62 = ne64(x3, splat64(0u64));
				let t63 = and_r(t62, t61);
				if any(&t63) {
					x14 = 0u32;
					let mut t64 = t61;
					loop {
						let t65 = iota(x0i);
						let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160)));
						let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160)));
						let t68 = cat_w(lo(t66), lo(t67));
						let t69 = add64(splat64(x0b as usize as u64), t68);
						let t70 = cat_w(lo(t69), hi(t69));
						let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
						let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
						let t73 = cat_w(t71, t72);
						let t74 = add64(t70, t73);
						let t75 = add64(t74, splat64(44u64));
						let t76 = lda_u32(t75, t64);
						let t77 = splat(x14);
						let t78 = clt_r(t77, t76);
						t64 = and_r(t64, t78);
						if !any(&t64) { break; }
						let t79 = add_r(x4, x8);
						let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t65[r], vdupq_n_u32(4160)));
						let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t65[r], vdupq_n_u32(4160)));
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = add64(splat64(x0b as usize as u64), t82);
						let t84 = cat_w(lo(t83), hi(t83));
						let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<6>(x11[r]));
						let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<26>(x11[r]));
						let t87 = cat_w(t85, t86);
						let t88 = add64(t84, t87);
						let t89 = splat(x14);
						let t90 = i1ba408776a89d226(l, lid0, t64, t88, x13, t89);
						i43f870b59a4c793c(l, lid0, t64, x3, t79, x14, t90);
						let t91 = and_r(t64, live);
						let t92 = x14;
						x14 = x14.wrapping_add(1u32);
					}
					let t93 = add_r(x4, x8);
					let t94 = splat(x5 as u32);
					i9cf9a95a46b6e22b(l, lid0, t61, x3, t93, t94);
				}
				let t95 = x8;
				x8 = sub_r(x8, t61);
			}
		}
		let t96 = and_r(t7, live);
		t7 = and_r(t7, live);
	}
	res
}

/// `semi_change_semi_items_inner`.
pub(super) unsafe fn i789042a4550ff939(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t5 = ic1bcbe92aa148037(l, lid0, live, x9);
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
					t6 = i80adef5544ea1f64(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6527d2cd9d76a5a9(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i3cc9a4d321dcce46(l, lid0, live, arg5, x3);
		}
	}
}

/// `cache_order`.
pub(super) unsafe fn i7956c3ff23419e78(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(splat64(x2b.wrapping_add(64u64 as usize) as usize as u64), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	res = i07de39ea21d21c52(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn i79c06f76253b0399(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x12 = ib511a4fd62fcbfa1(l, lid0, arg5, x3, x8, &mut x11);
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
				let t9 = ic1bcbe92aa148037(l, lid0, t7, arg5);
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
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id3009ad437822de7(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = id3009ad437822de7(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = iab5d927c3ba020ce(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = ib0396d47fde2d2b9(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = if446697f461d4b94(l, lid0, splat(u32::MAX), t28, t29, t33);
	i8f2a724ff48d2cd5(l, lid0, t22.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	ib92441d69bd926be(l, lid0, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i79e7e9b4de7e095e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `order_fences_items_n`.
pub(super) unsafe fn i7aec62212b32e0ad(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_96, mut x6_120] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i918684c39de6c31a(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id3009ad437822de7(l, lid0, live, t5, t6);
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

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn i7b32a62d965d1f0f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5_x0: *const u8, x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z));
	let t1 = vmaxvq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `runs_sign`.
pub(super) unsafe fn i7bdfe0ba808e2787(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(600u64));
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(t1, cat_w(t4, [Z; 8]));
	let t6 = add64(x0, t5);
	res = lda_u32(t6, live);
	return res;
}

/// `square_map_items_n`.
pub(super) unsafe fn i7cc2649181249acd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = id3009ad437822de7(l, lid0, live, t0, t1);
	let t3 = add64(t2, splat64(328u64));
	let t4 = lda_u64(t3, live);
	res = lo(t4);
	return res;
}

/// `sk_group_emit`.
pub(super) unsafe fn i7d1b8a9390a9489e(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x7, mut x13, mut x16, mut x18, mut x19, mut x23, mut x25, mut x27, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [[Z; 8]; 15];
	let [mut x11, mut x26] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, splat(u32::MAX));
	x6 = lo(t1);
	let t2 = addrs_w(x0, splat(u32::MAX));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4 = iaa18cfc11e03495d(l, lid0, splat(u32::MAX), t3);
	x7 = splat(2u32.wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = [Z; 8];
	let t8 = ceq_r(t6, t7);
	let t9 = and_r(t5, t8);
	{
		let t10 = add64(x1, splat64(x2 as u64));
		let t11 = splat(1u8 as u32);
		sta_u8(t10, t9, t11);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255)));
		let t13 = add64(x1, splat64(x2.wrapping_add(1u32) as u64));
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15 = splat(x2.wrapping_add(2u32));
		let t16 = ib27d42b5bebf3632(l, lid0, t9, x1, t15, t14);
	}
	let t17 = ne64(x1, splat64(0u64));
	if any(&t17) {
		x8 = x3;
		loop {
			let t18 = iota(x8);
			let t19 = splat(256u32);
			let t20 = clt_r(t18, t19);
			if !all(&t20) { break; }
			let t21 = add64(x0, splat64(80u64));
			let t22: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t23: [uint32x4_t; 8] = lo(t18);
			let t24 = add64(t21, cat_w(t23, [Z; 8]));
			let t25 = lda_u8(t24, splat(u32::MAX));
			let t26 = splat(x2);
			let t27 = add_r(t26, x7);
			let t28 = add_r(t27, t18);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = add64(x1, cat_w(t29, [Z; 8]));
			staf_u8(t30, t25);
			x8 = x8.wrapping_add(x4);
		}
		let mut t31 = live;
		loop {
			let t32 = iota(x8);
			let t33 = splat(256u32);
			let t34 = clt_r(t32, t33);
			t31 = and_r(t31, t34);
			if !any(&t31) { break; }
			let t35 = add64(x0, splat64(80u64));
			let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t37: [uint32x4_t; 8] = lo(t32);
			let t38 = add64(t35, cat_w(t37, [Z; 8]));
			let t39 = lda_u8(t38, t31);
			let t40 = splat(x2);
			let t41 = add_r(t40, x7);
			let t42 = add_r(t41, t32);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x1, cat_w(t43, [Z; 8]));
			sta_u8(t44, t31, t39);
			let t45 = and_r(t31, live);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t46 = splat(256u32);
	x7 = add_r(x7, t46);
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t47 = iota(x10);
		let t48 = clt_r(t47, t46);
		let mut t49 = [Z; 16];
		let t50 = mvn_r(t48);
		if any(&t48) {
			let t51 = add64(x0, splat64(336u64));
			let t52: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(336u64 as u64 as usize));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t47[r]));
			let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t47[r]));
			let t55 = cat_w(t53, t54);
			let t56 = add64(t51, t55);
			let t57 = lda_u32(t56, t48);
			let t58 = sx64(t57);
			let t59: [uint32x4_t; 16];
			let t60 = bits(&t48);
			if t60.count_ones() <= 2 {
				let t61 = words16(t58);
				let mut t62 = [0u32; 64];
				let mut t63 = t60;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = splat64((((t61[32 + j] as u64) << 32 | t61[j] as u64) as i64) as u64);
					let t65 = i8355e0f6722b35fe(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[32 + j] = vgetq_lane_u32::<0>(t65[8]);
				}
				t59 = regs16(t62);
			} else {
				t59 = i8355e0f6722b35fe(l, lid0, t48, t58);
			}
			t49 = bsl_w(t48, t59, t49);
		}
		{
			let t66 = splat64(0u64);
			t49 = bsl_w(t50, t66, t49);
		}
		x11 = t49;
		let t67 = clt_r(t47, t46);
		let mut t68 = [Z; 8];
		let t69 = mvn_r(t67);
		if any(&t67) {
			let t70: [uint32x4_t; 8];
			let t71 = bits(&t67);
			if t71.count_ones() <= 2 {
				let t72 = words16(x11);
				let mut t73 = [0u32; 32];
				let mut t74 = t71;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = splat64((t72[32 + j] as u64) << 32 | t72[j] as u64);
					let t76 = iac5494b1e7f66672(l, lid0, splat(u32::MAX), t75);
					t73[j] = vgetq_lane_u32::<0>(t76[0]);
				}
				t70 = regs8(t73);
			} else {
				t70 = iac5494b1e7f66672(l, lid0, t67, x11);
			}
			t68 = bsl_r(t67, t70, t68);
		}
		{
			t68 = bsl_r(t69, t7, t68);
		}
		let t77 = if3c3d359972b271b(l, lid0, splat(u32::MAX), t68, x3, x4, arg8);
		let t78 = iota(0u32);
		x12_0 = ld_u32((t77.as_ptr() as *const u8) as *const u8, t78, 8);
		x12_4 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(4) as *const u8, t78, 8);
		let t79 = ne64(x1, splat64(0u64));
		let t80 = clt_r(t47, t46);
		let t81 = and_r(t79, t80);
		{
			let t82 = splat(x2);
			let t83 = add_r(t82, x7);
			let t84 = add_r(t83, x12_0);
			let t85 = i59a95bed5648b12f(l, lid0, t81, x1, t84, x11);
		}
		x7 = add_r(x7, x12_4);
		x9 = x9.wrapping_add(x4);
	}
	let t86 = ceq_r(x6, t7);
	if any(&t86) {
		let t87 = add64(x0, splat64(16u64));
		let t88: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(16u64 as u64 as usize));
		let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
		x13 = lo(t89);
		let t90 = cat_w(lo(x13), [Z; 8]);
		x14 = iaa18cfc11e03495d(l, lid0, splat(u32::MAX), t90);
		x15 = 0u32;
		loop {
			let t91 = splat(x15);
			let t92 = clt_r(t91, x13);
			if !any(&t92) { break; }
			let t93 = add64(x0, splat64(1360u64));
			let t94: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t95 = add64(t93, splat64((x15 as u64).wrapping_mul(16u64)));
			let t96: [usize; 32] = core::array::from_fn(|j| t94[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t97 = add64(t95, splat64(0u64.wrapping_mul(8u64)));
			let t98: [usize; 32] = core::array::from_fn(|j| t96[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = i8355e0f6722b35fe(l, lid0, splat(u32::MAX), t99);
			let t101 = iaa18cfc11e03495d(l, lid0, splat(u32::MAX), t100);
			let t102 = add64(x0, splat64(1360u64));
			let t103: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t104 = add64(t102, splat64((x15 as u64).wrapping_mul(16u64)));
			let t105: [usize; 32] = core::array::from_fn(|j| t103[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t106 = add64(t104, splat64(1u64.wrapping_mul(8u64)));
			let t107: [usize; 32] = core::array::from_fn(|j| t105[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
			let t109 = iaa18cfc11e03495d(l, lid0, splat(u32::MAX), t108);
			x14 = x14.wrapping_add(t101.wrapping_add(t109));
			let t110 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t111 = ne64(x1, splat64(0u64));
		let t112 = ceq_r(t6, t7);
		let t113 = and_r(t111, t112);
		{
			let t114 = splat(x2);
			let t115 = add_r(t114, x7);
			let t116 = cat_w(lo(x13), [Z; 8]);
			x16 = ib27d42b5bebf3632(l, lid0, t113, x1, t115, t116);
			x17 = 0u32;
			loop {
				let t117 = splat(x17);
				let t118 = clt_r(t117, x13);
				let t119 = and_r(t118, t113);
				if !any(&t119) { break; }
				let t120 = add64(x0, splat64(1360u64));
				let t121: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t122 = add64(t120, splat64((x17 as u64).wrapping_mul(16u64)));
				let t123: [usize; 32] = core::array::from_fn(|j| t121[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t124 = add64(t122, splat64(0u64.wrapping_mul(8u64)));
				let t125: [usize; 32] = core::array::from_fn(|j| t123[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t126 = ldj_u64(|j| (t125[j] as *const u8) as *const u8);
				let t127 = i8355e0f6722b35fe(l, lid0, t113, t126);
				let t128 = ib27d42b5bebf3632(l, lid0, t113, x1, x16, t127);
				let t129 = add64(x0, splat64(1360u64));
				let t130: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t131 = add64(t129, splat64((x17 as u64).wrapping_mul(16u64)));
				let t132: [usize; 32] = core::array::from_fn(|j| t130[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t133 = add64(t131, splat64(1u64.wrapping_mul(8u64)));
				let t134: [usize; 32] = core::array::from_fn(|j| t132[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t135 = ldj_u64(|j| (t134[j] as *const u8) as *const u8);
				x16 = ib27d42b5bebf3632(l, lid0, t113, x1, t128, t135);
				let t136 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t137 = splat(x14);
		res = add_r(x7, t137);
		return res;
	}
	let t138 = splat(2u32);
	let t139 = ceq_r(x6, t138);
	if any(&t139) {
		let t140 = add64(x0, splat64(48u64));
		let t141: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(48u64 as u64 as usize));
		let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
		x18 = lo(t142);
		x19 = t7;
		x20 = x3;
		let mut t143 = live;
		loop {
			let t144 = bits(&t143);
			if t144.count_ones() <= 2 {
				let mut t145 = t144;
				while t145 != 0 {
					let j = t145.trailing_zeros() as usize;
					t145 &= t145 - 1;
					let t146 = words16(x0);
					let mut x0_j: *const u8 = ((t146[32 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8;
					let t147 = words8(x18);
					let mut x18_j: u32 = t147[j];
					let t148 = words8(x19);
					let mut x19_j: u32 = t148[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18_j) { break; }
						let mut t149: bool = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t149 {
							t149 = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t150: u32;
						if t149 {
							t150 = 1u32;
						} else {
							t150 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t150);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t151 = words8(x19);
					t151[j] = x19_j as u32;
					x19 = regs8(t151);
				}
				break;
			}
			let t152 = iota(x20);
			let t153 = clt_r(t152, x18);
			t143 = and_r(t143, t153);
			if !any(&t143) { break; }
			let t154 = add64(x0, splat64(18768u64));
			let t155: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t156: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t157: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t158 = cat_w(t156, t157);
			let t159 = add64(t154, t158);
			let t160 = add64(t159, splat64(0u64.wrapping_mul(8u64)));
			let t161 = lda_u64(t160, t143);
			let t162 = ne64(t161, splat64((-1i64) as u64));
			let t163 = add64(x0, splat64(18768u64));
			let t164: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t166: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t167 = cat_w(t165, t166);
			let t168 = add64(t163, t167);
			let t169 = add64(t168, splat64(1u64.wrapping_mul(8u64)));
			let t170 = lda_u64(t169, t143);
			let t171 = lt64s(splat64(0i64 as u64), t170);
			let t172 = and_r(t162, t171);
			let mut t173 = [Z; 8];
			let t174 = and_r(t143, t172);
			let t175 = bic_r(t143, t172);
			{
				let t176 = splat(1u32);
				t173 = bsl_r(t174, t176, t173);
			}
			{
				t173 = bsl_r(t175, t7, t173);
			}
			let t177 = add_r(x19, t173);
			x19 = bsl_r(t143, t177, x19);
			let t178 = and_r(t143, live);
			x20 = x20.wrapping_add(x4);
		}
		let t179 = ie19aa9177d8b4751(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t179);
		let t180 = ne64(x1, splat64(0u64));
		let t181 = ceq_r(t6, t7);
		let t182 = and_r(t180, t181);
		{
			let t183 = splat(x2);
			let t184 = add_r(t183, x7);
			let t185 = cat_w(lo(x19), [Z; 8]);
			let t186 = i59a95bed5648b12f(l, lid0, t182, x1, t184, t185);
		}
		let t187 = cat_w(lo(x19), [Z; 8]);
		let t188 = iac5494b1e7f66672(l, lid0, splat(u32::MAX), t187);
		x7 = add_r(x7, t188);
		x21 = 0u32;
		loop {
			let t189 = splat(x21);
			let t190 = clt_r(t189, x18);
			if !any(&t190) { break; }
			x22 = x3.wrapping_add(x21);
			let t191 = iota(x22);
			let t192 = clt_r(t191, x18);
			let t193 = add64(x0, splat64(18768u64));
			let t194: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t195: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t196: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t197 = cat_w(t195, t196);
			let t198 = add64(t193, t197);
			let t199 = add64(t198, splat64(0u64.wrapping_mul(8u64)));
			let t200 = lda_u64(t199, splat(u32::MAX));
			let t201 = ne64(t200, splat64((-1i64) as u64));
			let t202 = and_r(t192, t201);
			let t203 = add64(x0, splat64(18768u64));
			let t204: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t205: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t207 = cat_w(t205, t206);
			let t208 = add64(t203, t207);
			let t209 = add64(t208, splat64(1u64.wrapping_mul(8u64)));
			let t210 = lda_u64(t209, splat(u32::MAX));
			let t211 = lt64s(splat64(0i64 as u64), t210);
			x23 = and_r(t202, t211);
			let mut t212 = [Z; 8];
			let t213 = mvn_r(x23);
			if any(&x23) {
				let t214 = add64(x0, splat64(18768u64));
				let t215: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t216: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t217: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t218 = cat_w(t216, t217);
				let t219 = add64(t214, t218);
				let t220 = add64(t219, splat64(0u64.wrapping_mul(8u64)));
				let t221 = lda_u64(t220, x23);
				let t222 = iac5494b1e7f66672(l, lid0, x23, t221);
				let t223 = add64(x0, splat64(18768u64));
				let t224: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t227 = cat_w(t225, t226);
				let t228 = add64(t223, t227);
				let t229 = add64(t228, splat64(1u64.wrapping_mul(8u64)));
				let t230 = lda_u64(t229, x23);
				let t231 = iac5494b1e7f66672(l, lid0, x23, t230);
				let t232 = add_r(t222, t231);
				t212 = bsl_r(x23, t232, t212);
			}
			{
				t212 = bsl_r(t213, t7, t212);
			}
			let t233 = if3c3d359972b271b(l, lid0, splat(u32::MAX), t212, x3, x4, arg8);
			let t234 = iota(0u32);
			x24_0 = ld_u32((t233.as_ptr() as *const u8) as *const u8, t234, 8);
			x24_4 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(4) as *const u8, t234, 8);
			let t235 = ne64(x1, splat64(0u64));
			let t236 = and_r(t235, x23);
			{
				let t237 = splat(x2);
				let t238 = add_r(t237, x7);
				let t239 = add_r(t238, x24_0);
				let t240 = add64(x0, splat64(18768u64));
				let t241: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t243: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t244 = cat_w(t242, t243);
				let t245 = add64(t240, t244);
				let t246 = add64(t245, splat64(0u64.wrapping_mul(8u64)));
				let t247 = lda_u64(t246, t236);
				let t248 = i59a95bed5648b12f(l, lid0, t236, x1, t239, t247);
				let t249 = add64(x0, splat64(18768u64));
				let t250: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t253 = cat_w(t251, t252);
				let t254 = add64(t249, t253);
				let t255 = add64(t254, splat64(1u64.wrapping_mul(8u64)));
				let t256 = lda_u64(t255, t236);
				let t257 = i59a95bed5648b12f(l, lid0, t236, x1, t248, t256);
			}
			x7 = add_r(x7, x24_4);
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t258 = splat(1u32);
	x25 = ceq_r(x6, t258);
	let mut t259 = [Z; 16];
	let t260 = mvn_r(x25);
	{
		let t261 = add64(x0, splat64(2384u64));
		let t262: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(2384u64 as u64 as usize));
		t259 = bsl_w(x25, t261, t259);
	}
	{
		let t263 = add64(x0, splat64(51536u64));
		let t264: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(51536u64 as u64 as usize));
		t259 = bsl_w(t260, t263, t259);
	}
	x26 = t259;
	let t265 = addrs_w(x26, splat(u32::MAX));
	let mut t266 = [Z; 8];
	let t267 = mvn_r(x25);
	{
		let t268 = splat(4096u32);
		t266 = bsl_r(x25, t268, t266);
	}
	{
		let t269 = splat(8192u32);
		t266 = bsl_r(t267, t269, t266);
	}
	x27 = t266;
	x28 = t7;
	x29 = x3;
	let mut t270 = live;
	loop {
		let t271 = bits(&t270);
		if t271.count_ones() <= 2 {
			let mut t272 = t271;
			while t272 != 0 {
				let j = t272.trailing_zeros() as usize;
				t272 &= t272 - 1;
				let t273 = words16(x26);
				let mut x26_j: *const u8 = ((t273[32 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8;
				let t274 = words8(x27);
				let mut x27_j: u32 = t274[j];
				let t275 = words8(x28);
				let mut x28_j: u32 = t275[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27_j) { break; }
					let t276: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t276 = 1u32;
					} else {
						t276 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t276);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t277 = words8(x28);
				t277[j] = x28_j as u32;
				x28 = regs8(t277);
			}
			break;
		}
		let t278 = iota(x29);
		let t279 = clt_r(t278, x27);
		t270 = and_r(t270, t279);
		if !any(&t270) { break; }
		let t280: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t278[r]));
		let t281: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t278[r]));
		let t282 = cat_w(t280, t281);
		let t283 = add64(x26, t282);
		let t284 = lda_u32(t283, t270);
		let t285 = cne_r(t284, t7);
		let mut t286 = [Z; 8];
		let t287 = and_r(t270, t285);
		let t288 = bic_r(t270, t285);
		{
			t286 = bsl_r(t287, t258, t286);
		}
		{
			t286 = bsl_r(t288, t7, t286);
		}
		let t289 = add_r(x28, t286);
		x28 = bsl_r(t270, t289, x28);
		let t290 = and_r(t270, live);
		x29 = x29.wrapping_add(x4);
	}
	let t291 = ie19aa9177d8b4751(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t291);
	let t292 = ne64(x1, splat64(0u64));
	let t293 = ceq_r(t6, t7);
	let t294 = and_r(t292, t293);
	{
		let t295 = splat(x2);
		let t296 = add_r(t295, x7);
		let t297 = cat_w(lo(x28), [Z; 8]);
		x30 = i59a95bed5648b12f(l, lid0, t294, x1, t296, t297);
		let t298 = and_r(x25, t294);
		if any(&t298) {
			let t299 = add64(x0, splat64(24u64));
			let t300: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
			let t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302 = i8355e0f6722b35fe(l, lid0, t294, t301);
			let t303 = ib27d42b5bebf3632(l, lid0, t294, x1, x30, t302);
		}
	}
	let t304 = cat_w(lo(x28), [Z; 8]);
	let t305 = iac5494b1e7f66672(l, lid0, splat(u32::MAX), t304);
	let mut t306 = [Z; 8];
	let t307 = mvn_r(x25);
	if any(&x25) {
		let t308 = add64(x0, splat64(24u64));
		let t309: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
		let t310 = ldj_u64(|j| (t309[j] as *const u8) as *const u8);
		let t311 = i8355e0f6722b35fe(l, lid0, x25, t310);
		let t312: [uint32x4_t; 8];
		let t313 = bits(&x25);
		if t313.count_ones() <= 2 {
			let t314 = words16(t311);
			let mut t315 = [0u32; 32];
			let mut t316 = t313;
			while t316 != 0 {
				let j = t316.trailing_zeros() as usize;
				t316 &= t316 - 1;
				let t317 = splat64((t314[32 + j] as u64) << 32 | t314[j] as u64);
				let t318 = iaa18cfc11e03495d(l, lid0, splat(u32::MAX), t317);
				t315[j] = t318;
			}
			t312 = regs8(t315);
		} else {
			let t319 = iaa18cfc11e03495d(l, lid0, x25, t311);
			t312 = splat(t319);
		}
		t306 = bsl_r(x25, t312, t306);
	}
	{
		t306 = bsl_r(t307, t7, t306);
	}
	let t320 = add_r(t305, t306);
	x7 = add_r(x7, t320);
	res = ibc8e1fc11126fbcf(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn i7e6161964ad8fb6b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = eor_r(x0, x1);
	x0 = mul64(t0, splat64(11400714819323198485u64));
	let t1 = shr64(x0, 29u64 as u32);
	res = eor_r(x0, t1);
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn i7e7903407f1c4641(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i8874ab52f845d036(l, lid0, live, x0, 64u32, 8u32);
	let t1 = mul64(splat64(8u64), x1);
	let t2 = add64(splat64(t0), t1);
	let t3 = cat_w(live, live);
	let t4 = and_r(t2, t3);
	let t5 = add64(splat64(a0 as usize as u64), t4);
	res = lda_u64(t5, live);
	return res;
}

/// `phase_digests`.
pub(super) unsafe fn i7f5e63dc2327286a(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11] = [[Z; 8]; 3];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	x7 = ie56fccb7fd9ac568(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		let t1 = splat(64u32);
		let t2 = mul_r(x3, t1);
		let t3 = splat(x9);
		let t4 = add_r(t2, t3);
		let t5 = iota(x4);
		x10 = add_r(t4, t5);
		let t6 = clt_r(x10, x7);
		let t7 = iota(x4.wrapping_add(x9));
		let t8 = clt_r(t7, t1);
		x11 = and_r(t8, t6);
		x12 = t0;
		if any(&x11) {
			let t9 = iota(x1i);
			let t10 = ix_on(x11, t9);
			let t11 = ld_u64(x1b as *const u8, t10, 64);
			let t12 = ix_on(x11, t9);
			let t13 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t12, 64);
			let t14 = splat(4u32);
			let t15 = mul_r(t14, x10);
			let t16 = add_r(t13, t15);
			let t17: [uint32x4_t; 8] = lo(t16);
			let t18 = add64(t11, cat_w(t17, [Z; 8]));
			let t19 = lda_u32(t18, x11);
			let t20 = i1d19e0e03f38c63f(l, lid0, x11, x0b, x0i, t19);
			x12 = bsl_w(x11, t20, x12);
			let t21 = ix_on(x11, t9);
			let t22 = ld_u64(x1b as *const u8, t21, 64);
			let t23 = ix_on(x11, t9);
			let t24 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t23, 64);
			let t25 = mul_r(t14, x10);
			let t26 = add_r(t24, t25);
			let t27: [uint32x4_t; 8] = lo(t26);
			let t28 = add64(t22, cat_w(t27, [Z; 8]));
			let t29 = lda_u32(t28, x11);
			let t30 = splat(1u32);
			let t31 = ceq_r(t29, t30);
			let mut t32 = [Z; 16];
			let t33 = and_r(x11, t31);
			let t34 = bic_r(x11, t31);
			{
				t32 = bsl_w(t33, x12, t32);
			}
			{
				let t35 = sub64(splat64(0u64), x12);
				t32 = bsl_w(t34, t35, t32);
			}
			x12 = bsl_w(x11, t32, x12);
		}
		let t36 = i3be7c90ae2edef57(l, lid0, x12, x4, x5, arg8_x6);
		let t37 = iota(0u32);
		x13_0 = ld_u64((t36.as_ptr() as *const u8) as *const u8, t37, 16);
		x13_8 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(8) as *const u8, t37, 16);
		if any(&x11) {
			let t38 = add64(x8, x13_0);
			let t39 = iota(x2i);
			let t40 = ix_on(x11, t39);
			let t41 = ld_u64(x2b as *const u8, t40, 40);
			let t42 = ix_on(x11, t39);
			let t43 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = mul_r(t44, x10);
			let t46 = add_r(t43, t45);
			let t47: [uint32x4_t; 8] = lo(t46);
			let t48 = add64(t41, cat_w(t47, [Z; 8]));
			sta_u64(t48, x11, t38);
		}
		x8 = add64(x8, x13_8);
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t49 = iota(x4);
		let t50 = [Z; 8];
		let t51 = ceq_r(t49, t50);
		let t52 = and_r(live, t51);
		if any(&t52) {
			let t53 = iota(x2i);
			let t54 = ix_on(t52, t53);
			let t55 = ld_u64(x2b as *const u8, t54, 40);
			let t56 = ix_on(t52, t53);
			let t57 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t56, 40);
			let t58 = splat(8u32);
			let t59 = mul_r(t58, x3);
			let t60 = add_r(t57, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(t55, cat_w(t61, [Z; 8]));
			sta_u64(t62, t52, x8);
		}
	}
}

/// `clif_f16_side`.
pub(super) unsafe fn i7f8817a55ec199c9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), t1);
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
	let t2 = splat(4u32);
	let t3 = mul_r(x6, t2);
	let t4 = idce874f47629a28d(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = mul_r(x6, t2);
	let t6 = add_r(t5, t2);
	let t7 = idce874f47629a28d(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = add_r(t8, t9);
	x9 = core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))));
	let t11 = mul_r(x6, t2);
	let t12 = sub_r(x9, t11);
	x10 = idbca84e620c455c9(l, lid0, live, t2, t12);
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
		let t25 = idbca84e620c455c9(l, lid0, t19, t24, x8);
		let t26 = idce874f47629a28d(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t27: [uint32x4_t; 8] = lo(t26);
		t17 = bsl_r(t19, t27, t17);
	}
	x12 = t17;
	let t28 = splat(2u32);
	let t29 = mul_r(t28, x11);
	let t30 = add_r(x7, t29);
	let t31 = idbca84e620c455c9(l, lid0, live, t30, x8);
	let t32 = idce874f47629a28d(l, lid0, live, x0, &mut (*x1), x4, t31, 2u32);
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
		let t38 = idbca84e620c455c9(l, lid0, t35, t37, x8);
		x20 = idce874f47629a28d(l, lid0, t35, x0, &mut (*x1), x4, t38, 8u32);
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
		let t58 = ia3eb2348555f2fa4(l, lid0, t35, t50);
		let t59 = add_r(x18, t58);
		x18 = bsl_r(t35, t59, x18);
		let t60 = and_r(t35, live);
		x19 = add_r(x19, t48);
	}
	x12 = x18;
	let t61 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), 16u32);
	let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t61[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32))));
	let t63 = splat(15u32);
	x24 = and_r(t62, t63);
	let t64 = splat(1u32);
	let t65 = sub_r(x10, t64);
	let t66 = mul_r(t28, t65);
	let t67 = add_r(x7, t66);
	let t68 = idbca84e620c455c9(l, lid0, live, t67, x8);
	let t69 = idce874f47629a28d(l, lid0, live, x0, &mut (*x1), x4, t68, 2u32);
	x25 = lo(t69);
	let t70 = add_r(x14, x25);
	let t71 = mul_r(x12, x24);
	let t72 = add_r(t70, t71);
	x26 = idbca84e620c455c9(l, lid0, live, t72, x8);
	let t73 = idce874f47629a28d(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t74 = i3e43f4f468bc5637(l, lid0, live, x24);
	res = and_r(t73, t74);
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i805d956b93d87938(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x10 = [Z; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [[Z; 16]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i4f5823de81406350(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i4f5823de81406350(l, lid0, live, x0b, x0i, 32u32);
	x4 = add64(x3, t0);
	x5 = i4f5823de81406350(l, lid0, live, x0b, x0i, 48u32);
	x6 = ic47ea85c887326d9(l, lid0, live, x0b, x0i, 80u32, 8u32);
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
				let t27 = ide66d25e81e85d28(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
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

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn i80adef5544ea1f64(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

