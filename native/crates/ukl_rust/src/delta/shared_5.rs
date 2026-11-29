//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_digests_inner`.
pub(super) unsafe fn i4d247f45e87a4d20(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i8d9c649eff7b3de5(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = ifbe08c4a43bfefb1(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = ib0396d47fde2d2b9(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = if446697f461d4b94(l, lid0, splat(u32::MAX), t28, t29, t33);
	i7f5e63dc2327286a(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i4d5a6c6a683752ed(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `xctx`.
pub(super) unsafe fn i4d752c00c001b9f6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 24]; 32] {
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12, mut x2_16] = [[Z; 8]; 3];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x2_0 = ld_u64(x0b as *const u8, t1, 40);
	let t2 = addrs_w(x2_0, live);
	let t3 = ix_on(live, t0);
	x2_8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t3, 40);
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	x2_12 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let t6 = ix_on(live, t4);
	let t7 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = splat(1u32);
	x2_16 = sub_r(t7, t8);
	let mut t9 = [[0u8; 24]; 32];
	let t10 = words16(x2_0);
	let t11 = words8(x2_8);
	let t12 = words8(x2_12);
	let t13 = words8(x2_16);
	for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t10[32 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `order_rank_items_inner`.
pub(super) unsafe fn i4e0d8a3a26b2c255(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i573eb63c6598fdfd(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rows_rel`.
#[inline]
pub(super) unsafe fn i4e4e6f6e3f5f1a18(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `rr_leaf`.
pub(super) unsafe fn i4e604051c0f75d33(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i404eaadee41f2589(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = add64(x0, splat64(8u64));
		let t5 = lda_u64(t4, t2);
		let t6 = add64(x0, splat64(32u64));
		let t7 = iffdcbc508123358a(l, lid0, t2, t5, t6, x1);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `doc_of`.
pub(super) unsafe fn i4ec2a5941beb6057(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = id3009ad437822de7(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id3009ad437822de7(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = id3009ad437822de7(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = id3009ad437822de7(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = id9fd9d4294b96504(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `atoms_word`.
pub(super) unsafe fn i4f5823de81406350(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = add64(t4, splat64(x1 as u64));
	let t6 = add64(t2, t5);
	res = lda_u64(t6, live);
	return res;
}

/// `src_rank`.
pub(super) unsafe fn i4fb579c4fa2ca399(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!63u32);
	x3 = and_r(x2, t0);
	let t1 = splat(64u32);
	let t2 = add_r(x3, t1);
	let t3 = clt_r(t2, x1);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = add_r(x3, t1);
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
		t8 = and_r(t8, t9);
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = iad5db1410d14d40a(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = [Z; 8];
		let t15 = and_r(t8, t12);
		let t16 = bic_r(t8, t12);
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = [Z; 8];
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = add_r(x5, t14);
		x5 = bsl_r(t8, t19, x5);
		let t20 = and_r(t8, live);
		let t21 = splat(1u32);
		let t22 = add_r(x6, t21);
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `docs_module`.
pub(super) unsafe fn i4fc29d2e99919a6a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x1);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	res = lda_u64(t8, live);
	return res;
}

/// `replaced_one`.
pub(super) unsafe fn i4fec41deb6242951(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, x6: [uint32x4_t; 16], x7: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x8 = [[0u8; 112]; 32];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i7bdfe0ba808e2787(l, lid0, live, x2, x3);
	let t1 = splat(0i32 as u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r])));
	let t3 = and_r(live, t2);
	{
		let t4 = [Z; 8];
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = [Z; 8];
		let t6 = i6f2b3e0d80838e58(l, lid0, live, x2, x3, t5);
		let t7 = i2aa68c041d34e609(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = i52afc8b60d8b61cd(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = and_r(t15, t17);
			if !any(&t15) { break; }
			let t18 = ie5daeb82474b3ea7(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = and_r(t15, t18);
			{
				res = bsl_r(t19, t5, res);
				live = bic_r(live, t19);
			}
			let t20 = and_r(t15, live);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t23);
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = i52afc8b60d8b61cd(l, lid0, t20, t25);
			t15 = and_r(t15, live);
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i6f2b3e0d80838e58(l, lid0, live, x2, x3, t5);
				let t27 = i2aa68c041d34e609(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t31);
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = i52afc8b60d8b61cd(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = and_r(t34, t36);
					if !any(&t34) { break; }
					let t37 = ie5daeb82474b3ea7(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = and_r(t34, t37);
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = and_r(t39, t38);
						if any(&t40) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t41 = add_r(x7, x10);
								let t42 = splat64(arg0 as usize as u64);
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = i8dedf607697855fa(l, lid0, t38, t42, t43, x11, t44);
								i9e124a2980d8d3e6(l, lid0, t38, x6, t41, x12, t45);
								let t46 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t47 = add_r(x7, x10);
							let t48 = splat((-1i32) as u32);
							i9cf9a95a46b6e22b(l, lid0, t38, x6, t47, t48);
						}
						let t49 = x10;
						x10 = sub_r(x10, t38);
					}
					let t50 = and_r(t34, live);
					let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t53);
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = i52afc8b60d8b61cd(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = i5e026348d6f7ab1b(l, lid0, live, arg0, x1);
				loop {
					if !(x13 < x14) { break; }
					let t56 = splat64(arg0 as usize as u64);
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = id6b20a3ee2236617(l, lid0, live, t56, t57, t58);
					let t60 = and_r(live, t59);
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = and_r(t61, t60);
						if any(&t62) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t63 = add_r(x7, x10);
								let t64 = splat64(arg0 as usize as u64);
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = i8dedf607697855fa(l, lid0, t60, t64, t65, t66, t67);
								i9e124a2980d8d3e6(l, lid0, t60, x6, t63, x15, t68);
								let t69 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t70 = add_r(x7, x10);
							let t71 = splat((-1i32) as u32);
							i9cf9a95a46b6e22b(l, lid0, t60, x6, t70, t71);
						}
						let t72 = x10;
						x10 = sub_r(x10, t60);
					}
					let t73 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = and_r(t74, live);
			if any(&t75) {
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t76 = add_r(x7, x10);
					let t77 = splat(x16);
					let t78 = i6f2b3e0d80838e58(l, lid0, live, x2, x3, t77);
					i9e124a2980d8d3e6(l, lid0, live, x6, t76, x16, t78);
					let t79 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t80 = add_r(x7, x10);
				let t81 = splat(1i32 as u32);
				i9cf9a95a46b6e22b(l, lid0, live, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = add_r(x10, t82);
			res = bsl_r(live, t83, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `rr_sym_at`.
pub(super) unsafe fn i5103b4c9a40ad0c8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(16u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(t1, splat64(344u64));
	let t3 = lda_u32(t2, live);
	let t4 = add64(x0, splat64(16u64));
	let t5 = lda_u64(t4, live);
	let t6 = add64(t5, splat64(348u64));
	let t7 = lda_u32(t6, live);
	let t8 = add_r(t3, t7);
	let t9 = splat(7u32);
	let t10 = add_r(t8, t9);
	let t11 = splat(!7u32);
	let t12 = and_r(t10, t11);
	let t13 = splat(488u32);
	let t14 = add_r(t13, t12);
	let t15 = splat(8u32);
	let t16 = mul_r(t15, x1);
	let t17 = add_r(t14, t16);
	res = cat_w(lo(t17), [Z; 8]);
	return res;
}

/// `ord_place`.
pub(super) unsafe fn i5158928b52ebf1f3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
				let t37 = i8fa81179106755b5(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `names_of`.
pub(super) unsafe fn i52077174cc413ce0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	x2 = i5a83a96efe612c39(l, lid0, live, x0, x1);
	let t0 = i06523a4850bdb9dd(l, lid0, live, x0, x1);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = orr_r(t3, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r]));
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u8(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = bic_r(live, t12);
	let mut t14: [uint32x4_t; 8] = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = and_r(t13, t16);
		let mut t18: [uint32x4_t; 8] = t16;
		if any(&t17) {
			let t19 = i4e604051c0f75d33(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
	let t21 = words8(t8);
	stj_u8(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = i6cc27bb5b2914981(l, lid0, live, x0, x1, (x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r]));
	let t24 = words8(t8);
	stj_u8(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
pub(super) unsafe fn i522632a288ddf539(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_few_add`.
pub(super) unsafe fn i526fa23ed3659096(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: i64) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = add64(x0, splat64(16u64));
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = and_r(t0, t3);
		if !any(&t0) { break; }
		let t4 = add64(x0, splat64(1360u64));
		let t5 = add64(t4, splat64((x3 as u64).wrapping_mul(16u64)));
		let t6 = add64(t5, splat64(0u64.wrapping_mul(8u64)));
		let t7 = lda_u64(t6, t0);
		let t8 = eq64(t7, x1);
		let t9 = and_r(t8, t0);
		if any(&t9) {
			let t10 = add64(x0, splat64(1360u64));
			let t11 = add64(t10, splat64((x3 as u64).wrapping_mul(16u64)));
			let t12 = add64(t11, splat64(1u64.wrapping_mul(8u64)));
			let t13 = lda_u64(t12, t0);
			let t14 = add64(t13, splat64(x2 as u64));
			sta_u64(t12, t0, t14);
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t0, t15, res);
			live = bic_r(live, t0);
		}
		let t16 = and_r(t0, live);
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t18 = add64(x0, splat64(16u64));
		let t19 = lda_u64(t18, live);
		let t20 = eq64(t19, splat64(64u64));
		let t21 = and_r(t20, live);
		if any(&t21) {
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t22, res);
			return res;
		}
		let t23 = add64(x0, splat64(1360u64));
		let t24 = add64(x0, splat64(16u64));
		let t25 = lda_u64(t24, live);
		let t26 = mul64(t25, splat64(16u64));
		let t27 = add64(t23, t26);
		let t28 = add64(t27, splat64(0u64.wrapping_mul(8u64)));
		sta_u64(t28, live, x1);
		let t29 = add64(x0, splat64(1360u64));
		let t30 = add64(x0, splat64(16u64));
		let t31 = lda_u64(t30, live);
		let t32 = mul64(t31, splat64(16u64));
		let t33 = add64(t29, t32);
		let t34 = add64(t33, splat64(1u64.wrapping_mul(8u64)));
		let t35 = splat64(x2 as u64);
		sta_u64(t34, live, t35);
		let t36 = add64(x0, splat64(16u64));
		let t37 = lda_u64(t36, live);
		let t38 = t37;
		let t39 = add64(t37, splat64(1u64));
		sta_u64(t36, live, t39);
		let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t40, res);
		return res;
	}
	res
}

/// `probe_next`.
pub(super) unsafe fn i52afc8b60d8b61cd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
						let t33 = i68314f1d514d00fb(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = i68314f1d514d00fb(l, lid0, t15, t18, 0u64, t20, t22);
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
				let t54 = i1ba408776a89d226(l, lid0, t50, t51, x1, t53);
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
					let t78 = i5c5a1e2eddd15514(l, lid0, t67, t69, t72, t75, t76, x1);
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
				i4b70dd5d73480025(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `phase_sketch`.
pub(super) unsafe fn i52ed5215ad5b21a4(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x21] = [[Z; 8]; 9];
	let [mut x9, mut x10] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = add64(x2, splat64((383u32 & (!63u32)) as u64));
	let t1 = splat(84352u32);
	let t2 = mul_r(x3, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	x9 = add64(t0, cat_w(t3, [Z; 8]));
	let t4 = addrs_w(x9, splat(u32::MAX));
	let t5 = splat64(0u64);
	x10 = t5;
	let t6 = addrs_w(x10, splat(u32::MAX));
	let t7 = splat(4294967295u32);
	x11 = t7;
	let t8 = [Z; 8];
	x12 = t8;
	let t9 = iota(x0i);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
	let t11 = cne_r(t10, t7);
	if any(&t11) {
		let t12 = ld_u64(x0b as *const u8, t9, 40);
		let t13 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
		x10 = id3009ad437822de7(l, lid0, splat(u32::MAX), t12, t13);
		let t14 = addrs_w(x10, splat(u32::MAX));
		let t15 = add64(x10, splat64(336u64));
		let t16: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(336u64 as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		x13 = lo(t17);
		let t18 = splat(216u32);
		let t19 = add_r(x13, t18);
		x14 = i6772e0ee8726ad63(l, lid0, splat(u32::MAX), x10, t19, 1u32);
		let t20 = add_r(x13, t18);
		let t21 = i88926d2bace40b8c(l, lid0, splat(u32::MAX), x10, t20);
		let t22 = splat(8u32);
		let t23 = mul_r(t22, x3);
		let t24 = cgt_r(t21, t23);
		let mut t25: [uint32x4_t; 8] = t24;
		if any(&t24) {
			let t26 = mul_r(t22, x3);
			let t27 = add_r(x14, t26);
			let t28 = i88926d2bace40b8c(l, lid0, t24, x10, t27);
			let t29 = cgt_r(t28, t8);
			t25 = bsl_r(t24, t29, t25);
		}
		if any(&t25) {
			let t30 = mul_r(t22, x3);
			let t31 = add_r(x14, t30);
			x11 = i6772e0ee8726ad63(l, lid0, splat(u32::MAX), x10, t31, 1u32);
			let t32 = mul_r(t22, x3);
			let t33 = add_r(x14, t32);
			let t34 = i88926d2bace40b8c(l, lid0, splat(u32::MAX), x10, t33);
			x12 = add_r(x11, t34);
		}
	}
	let t35 = cne_r(x11, t7);
	if any(&t35) {
		i3ec9f4276114812a(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x15 = i4e4e6f6e3f5f1a18(l, lid0, splat(u32::MAX), x1);
	x16 = iaa2f8b4993a631b0(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t36 = iota(x4);
		let t37 = ceq_r(t36, t8);
		let t38 = and_r(live, t37);
		if any(&t38) {
			i0b832ba3c10f7279(l, lid0, t38, x9);
			let t39 = cne_r(x11, t7);
			let t40 = and_r(t38, t39);
			let mut t41: [uint32x4_t; 8] = t39;
			if any(&t40) {
				let t42 = ibaa0a4c2d83dc0a4(l, lid0, t40, x9, x10, x11, x12);
				let t43 = mvn_r(t42);
				t41 = bsl_r(t40, t43, t41);
			}
			let t44 = and_r(t41, t38);
			if any(&t44) {
				i0b832ba3c10f7279(l, lid0, t38, x9);
			}
			x17 = 0u32;
			x18 = if77a290e38ab83ec(l, lid0, t38, x1, x15);
			loop {
				let t45 = splat(x17);
				let t46 = clt_r(t45, x18);
				let t47 = and_r(t46, t38);
				if !any(&t47) { break; }
				let t48 = splat(x17);
				let t49 = i209277399621c1e0(l, lid0, t38, x1, x15, t48, x3);
				ibee76e45149dd9b1(l, lid0, t38, x9, t49, 1u64);
				let t50 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x19 = 0u32;
			x20 = if77a290e38ab83ec(l, lid0, t38, x1, x16);
			loop {
				let t51 = splat(x19);
				let t52 = clt_r(t51, x20);
				let t53 = and_r(t52, t38);
				if !any(&t53) { break; }
				let t54 = ix_on(t38, t9);
				let t55 = ld_u64(x0b as *const u8, t54, 40);
				let t56 = ix_on(t38, t9);
				let t57 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 40);
				let t58 = splat(x19);
				let t59 = splat(1u32);
				let t60 = i209277399621c1e0(l, lid0, t38, x1, x16, t58, t59);
				let t61: [uint32x4_t; 8] = lo(t60);
				let t62 = if2cc235908ee8de0(l, lid0, t38, t55, t57, t61, x3);
				i61922cc6fbf75b8f(l, lid0, t38, x9, t62, 1u64);
				let t63 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x21 = i7d1b8a9390a9489e(l, lid0, x9, t5, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t64 = iota(x4);
		let t65 = ceq_r(t64, t8);
		let t66 = and_r(live, t65);
		{
			let t67 = splat(8u32);
			let t68 = i92cca15f55f027e8(l, lid0, t66, arg5, 1u32, x21, t67);
			let t69 = bits(&t66);
			if t69 != 0 {
			    let j = 31 - t69.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t68)[j]);
			}
		}
	}
	if0b0801aa195c8a5(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t70 = i7d1b8a9390a9489e(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t71 = iota(x4);
		let t72 = ceq_r(t71, t8);
		let t73 = and_r(live, t72);
		{
			let t74 = splat(216u32);
			let t75 = add_r(x15, t74);
			let t76 = i6772e0ee8726ad63(l, lid0, t73, x1, t75, 1u32);
			let t77 = splat(8u32);
			let t78 = mul_r(t77, x3);
			let t79 = add_r(t76, t78);
			let t80 = splat(x22);
			ia2549c4e53cfee81(l, lid0, t73, x1, t79, t80, x21, 1u32);
		}
	}
}

/// `layer_index_on`.
pub(super) unsafe fn i537f2157eef6444c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(x2 as u64));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64(8i64 as u64));
	let t7 = add64(splat64(((x2 & (!7u32)) as i64) as u64), t6);
	x3 = lo(t7);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = add64(t9, splat64(36u64));
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		let t12 = splat(x4);
		let t13 = clt_r(t12, x5);
		t11 = and_r(t11, t13);
		if !any(&t11) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: [uint32x4_t; 8] = lo(x3);
		let t17 = add64(t15, cat_w(t16, [Z; 8]));
		x6 = add64(t17, splat64(x4.wrapping_mul(120u32) as u64));
		let t18 = addrs_w(x6, t11);
		let t19 = add64(x6, splat64(0u64));
		let t20: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(0u64 as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let t24 = add64(x6, splat64(4u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(4u64 as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = [Z; 8];
		let t28 = ceq_r(t26, t27);
		let t29 = and_r(t23, t28);
		let t30 = add64(x6, splat64(8u64));
		let t31: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(8u64 as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33 = ceq_r(t32, x1);
		let t34 = and_r(t29, t33);
		let t35 = and_r(t11, t34);
		{
			let t36 = splat(x4);
			res = bsl_r(t35, t36, res);
			live = bic_r(live, t35);
		}
		let t37 = and_r(t11, live);
		let t38 = x4;
		x4 = x4.wrapping_add(1u32);
		t11 = and_r(t11, live);
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_rank_put`.
pub(super) unsafe fn i53a5787ba5fb05bb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i3bf09c95d49d8a04(l, lid0, live, x1);
	let t0 = add64(x0, splat64(51536u64));
	let t1 = ia4e483e34d7499b3(l, lid0, live, x3);
	let t2 = i1ba9de602804e957(l, lid0, live, x3);
	let t3 = ib50306baa963eac6(l, lid0, live, t1, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t0, t6);
	let t8 = lda_u32(t7, live);
	let t9: [uint32x4_t; 8] = lo(x2);
	let t10 = add_r(t8, t9);
	sta_u32(t7, live, t10);
}

/// `k0_item`.
pub(super) unsafe fn i53cd1693f05764f3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32, x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i3aa3db96d2048988(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i8341069dd44d25e4(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i3aa3db96d2048988(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i17587a25461bf575(l, lid0, live, x7);
	let t7 = i59c243a4c5a3bb09(l, lid0, live, x9);
	let t8 = iead9292dbfbad927(l, lid0, live, x6, x9);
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
	let t22 = i2b30bb6bb5f1f5fe(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t23 = words8(live);
	for j in 0..32 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t24 = i4fc29d2e99919a6a(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
	let t42 = i59c243a4c5a3bb09(l, lid0, live, x9);
	let t43 = iead9292dbfbad927(l, lid0, live, x6, x9);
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

/// `desc_row`.
pub(super) unsafe fn i5407cb1b4c56695a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [[Z; 16]; 5];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words8(x1);
				let mut x1_j: u32 = t8[j];
				let t9 = words16(x3);
				let mut x3_j: *const u8 = ((t9[32 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8;
				let t10 = words16(x4);
				let mut x4_j: u64 = (t10[32 + j] as u64) << 32 | t10[j] as u64;
				let t11 = words16(x5);
				let mut x5_j: u64 = (t11[32 + j] as u64) << 32 | t11[j] as u64;
				let t12 = words16(x6);
				let mut x6_j: u64 = (t12[32 + j] as u64) << 32 | t12[j] as u64;
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u64).unwrap_or(0);
					if (((x3_j.wrapping_add((x6_j).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u64);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t13 = words16(x4);
				t13[j] = x4_j as u32;
				t13[32 + j] = (x4_j as u64 >> 32) as u32;
				x4 = regs16(t13);
				let mut t14 = words16(x5);
				t14[j] = x5_j as u32;
				t14[32 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs16(t14);
				let mut t15 = words16(x6);
				t15[j] = x6_j as u32;
				t15[32 + j] = (x6_j as u64 >> 32) as u32;
				x6 = regs16(t15);
			}
			break;
		}
		let t16 = lt64(x4, x5);
		t5 = and_r(t5, t16);
		if !any(&t5) { break; }
		let t17 = add64(x4, x5);
		let t18 = splat(2u32);
		let (mut t19xl, mut t19xh, mut t19yl, mut t19yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t19xl.as_mut_ptr().add(0), t17[0]); vst1q_u32(t19xh.as_mut_ptr().add(0), t17[8]); vst1q_u32(t19yl.as_mut_ptr().add(0), t18[0]); vst1q_u32(t19yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(4), t17[1]); vst1q_u32(t19xh.as_mut_ptr().add(4), t17[9]); vst1q_u32(t19yl.as_mut_ptr().add(4), t18[1]); vst1q_u32(t19yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(8), t17[2]); vst1q_u32(t19xh.as_mut_ptr().add(8), t17[10]); vst1q_u32(t19yl.as_mut_ptr().add(8), t18[2]); vst1q_u32(t19yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(12), t17[3]); vst1q_u32(t19xh.as_mut_ptr().add(12), t17[11]); vst1q_u32(t19yl.as_mut_ptr().add(12), t18[3]); vst1q_u32(t19yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(16), t17[4]); vst1q_u32(t19xh.as_mut_ptr().add(16), t17[12]); vst1q_u32(t19yl.as_mut_ptr().add(16), t18[4]); vst1q_u32(t19yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(20), t17[5]); vst1q_u32(t19xh.as_mut_ptr().add(20), t17[13]); vst1q_u32(t19yl.as_mut_ptr().add(20), t18[5]); vst1q_u32(t19yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(24), t17[6]); vst1q_u32(t19xh.as_mut_ptr().add(24), t17[14]); vst1q_u32(t19yl.as_mut_ptr().add(24), t18[6]); vst1q_u32(t19yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(28), t17[7]); vst1q_u32(t19xh.as_mut_ptr().add(28), t17[15]); vst1q_u32(t19yl.as_mut_ptr().add(28), t18[7]); vst1q_u32(t19yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t19xh[j] as u64) << 32 | t19xl[j] as u64) as u64).checked_div(((t19yh[j] as u64) << 32 | t19yl[j] as u64) as u64).unwrap_or(0) as u64; t19xl[j] = q as u32; t19xh[j] = (q >> 32) as u32; }
		let t20: [uint32x4_t; 8] = [vld1q_u32(t19xl.as_ptr().add(0)), vld1q_u32(t19xl.as_ptr().add(4)), vld1q_u32(t19xl.as_ptr().add(8)), vld1q_u32(t19xl.as_ptr().add(12)), vld1q_u32(t19xl.as_ptr().add(16)), vld1q_u32(t19xl.as_ptr().add(20)), vld1q_u32(t19xl.as_ptr().add(24)), vld1q_u32(t19xl.as_ptr().add(28))];
		let t21: [uint32x4_t; 8] = [vld1q_u32(t19xh.as_ptr().add(0)), vld1q_u32(t19xh.as_ptr().add(4)), vld1q_u32(t19xh.as_ptr().add(8)), vld1q_u32(t19xh.as_ptr().add(12)), vld1q_u32(t19xh.as_ptr().add(16)), vld1q_u32(t19xh.as_ptr().add(20)), vld1q_u32(t19xh.as_ptr().add(24)), vld1q_u32(t19xh.as_ptr().add(28))];
		x6 = cat_w(t20, t21);
		let t22 = mul64(x6, splat64(32u64));
		let t23 = add64(x3, t22);
		let t24 = lda_u32(t23, t5);
		let t25 = clt_r(t24, x1);
		let t26 = and_r(t5, t25);
		{
			let t27 = add64(x6, splat64(1u64));
			x4 = bsl_w(t26, t27, x4);
		}
		let t28 = bic_r(t5, t25);
		{
			x5 = bsl_w(t28, x6, x5);
		}
	}
	let t29 = lt64(x4, x2);
	let t30 = mul64(x4, splat64(32u64));
	let t31 = add64(x3, t30);
	let t32 = lda_u32(t31, live);
	let t33 = ceq_r(t32, x1);
	let t34 = and_r(t29, t33);
	let mut t35 = [Z; 16];
	let t36 = and_r(live, t34);
	let t37 = bic_r(live, t34);
	{
		let t38 = mul64(x4, splat64(32u64));
		let t39 = add64(x3, t38);
		t35 = bsl_w(t36, t39, t35);
	}
	{
		t35 = bsl_w(t37, t4, t35);
	}
	res = t35;
	return res;
}

/// `cache_open_open_items_inner`.
pub(super) unsafe fn i5422e05297e0350c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = id4f6306ebd746a06(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `atoms_of`.
pub(super) unsafe fn i543ae7f06b45c27e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [[u8; 16]; 32] {
	let [mut x1_0, mut x1_8] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = splat64(0u64);
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = add64(x0, splat64(40u64));
	x1_8 = lda_u64(t2, live);
	let mut t3 = [[0u8; 16]; 32];
	let t4 = words16(x1_0);
	let t5 = words16(x1_8);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t5[32 + j] as u64) << 32 | t5[j] as u64); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i54e549701f24facb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x28: u64 = 0;
	let mut x32: u64 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x85: u64 = 0;
	let mut x89: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x140: u64 = 0;
	let mut x144: u64 = 0;
	let mut x182: u64 = 0;
	let mut x186: u64 = 0;
	let mut x234: u64 = 0;
	let mut x238: u64 = 0;
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [[Z; 8]; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [[Z; 16]; 217];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	x5 = cat_w(lo(x4), [Z; 8]);
	let t2 = add64(x0, x3);
	x6 = lda_u32(t2, live);
	let t3 = add64(x3, splat64(4u64));
	let t4 = add64(x0, t3);
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), [Z; 8]);
	let t5 = add64(x3, splat64(24u64));
	let t6 = add64(x0, t5);
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x7);
	let t8 = splat(63u32);
	let t9 = and_r(t7, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = add64(x29, splat64(18446744073709551615u64));
	let t11 = ge64(x7, splat64(64u64));
	x31 = core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r]));
	x32 = 18446744073709551615u64;
	let t12 = splat(0i32 as u32);
	let t13 = cne_r(x31, t12);
	let mut t14 = [Z; 16];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t19 = cne_r(x33, t12);
	let t20 = and_r(t19, live);
	if any(&t20) {
		x34 = x8;
		x10 = x34;
	} else {
		let t21 = add64(x3, splat64(48u64));
		let t22 = add64(x0, t21);
		x35 = lda_u32(t22, live);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		x11 = add64(x38, x39);
		let t23 = splat(1u32);
		let t24 = ceq_r(x6, t23);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r]));
		let t25 = cne_r(x40, t12);
		let t26 = and_r(t25, live);
		if any(&t26) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, 6u64 as u32);
			let t27 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t27), [Z; 8]);
			x44 = shl64(x42, 3u64 as u32);
			x45 = add64(x11, x44);
			let t28 = add64(x0, x45);
			x46 = lda_u64(t28, live);
			let t29 = add64(x45, splat64(8u64));
			let t30 = add64(x0, t29);
			x47 = lda_u64(t30, live);
			let t31: [uint32x4_t; 8] = lo(x43);
			let t32 = and_r(t31, t8);
			let t33: [uint32x4_t; 8] = lo(t32);
			x48 = shrv64(x46, t33);
			x49 = shl64(x47, 1u64 as u32);
			x50 = sub64(splat64(63u64), x43);
			let t34: [uint32x4_t; 8] = lo(x50);
			let t35 = and_r(t34, t8);
			let t36: [uint32x4_t; 8] = lo(t35);
			x51 = shlv64(x49, t36);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = x55;
		} else {
			let t37 = splat(3u32);
			let t38 = ceq_r(x6, t37);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r]));
			let t39 = cne_r(x56, t12);
			let t40 = and_r(t39, live);
			if any(&t40) {
				let t41 = add64(x3, splat64(32u64));
				let t42 = add64(x0, t41);
				x57 = lda_u64(t42, live);
				let t43 = add64(x3, splat64(40u64));
				let t44 = add64(x0, t43);
				x14 = lda_u64(t44, live);
				x58 = sar64(x57, 16i64 as u32);
				let t45 = splat(65535u32);
				let t46 = and_r(lo(x57), t45);
				x59 = cat_w(lo(t46), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, 16u64 as u32);
				x15 = add64(x60, x62);
				let t47 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r]));
				x16 = mul64(x5, x7);
				let t48 = cne_r(x63, t12);
				let t49 = and_r(t48, live);
				if any(&t49) {
					x64 = 0u64;
					x65 = x64;
					x17 = splat64(x65);
				} else {
					x66 = shr64(x16, 6u64 as u32);
					let t50 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t50), [Z; 8]);
					x68 = shl64(x66, 3u64 as u32);
					x69 = add64(x11, x68);
					let t51 = add64(x0, x69);
					x70 = lda_u64(t51, live);
					let t52 = add64(x69, splat64(8u64));
					let t53 = add64(x0, t52);
					x71 = lda_u64(t53, live);
					let t54: [uint32x4_t; 8] = lo(x67);
					let t55 = and_r(t54, t8);
					let t56: [uint32x4_t; 8] = lo(t55);
					x72 = shrv64(x70, t56);
					x73 = shl64(x71, 1u64 as u32);
					x74 = sub64(splat64(63u64), x67);
					let t57: [uint32x4_t; 8] = lo(x74);
					let t58 = and_r(t57, t8);
					let t59: [uint32x4_t; 8] = lo(t58);
					x75 = shlv64(x73, t59);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = x78;
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = x82;
			} else {
				let t60 = splat(2u32);
				let t61 = ceq_r(x6, t60);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r]));
				let t62 = cne_r(x83, t12);
				let t63 = and_r(t62, live);
				if any(&t63) {
					let t64 = add64(x3, splat64(12u64));
					let t65 = add64(x0, t64);
					x84 = lda_u32(t65, live);
					x19 = cat_w(lo(x84), [Z; 8]);
					x85 = 1u64;
					let t66: [uint32x4_t; 8] = lo(x19);
					let t67 = and_r(t66, t8);
					let t68: [uint32x4_t; 8] = lo(t67);
					x86 = shlv64(splat64(x85), t68);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t69 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r]));
					x89 = 18446744073709551615u64;
					let t70 = cne_r(x88, t12);
					let mut t71 = [Z; 16];
					let t72 = and_r(live, t70);
					let t73 = bic_r(live, t70);
					{
						let t74 = splat64(x89);
						t71 = bsl_w(t72, t74, t71);
					}
					{
						t71 = bsl_w(t73, x87, t71);
					}
					x20 = t71;
					let t75 = add64(x3, splat64(16u64));
					let t76 = add64(x0, t75);
					x90 = lda_u32(t76, live);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t77 = add64(x3, splat64(56u64));
					let t78 = add64(x0, t77);
					x92 = lda_u32(t78, live);
					x93 = sx64(x92);
					x94 = add64(x3, splat64(56u64));
					x95 = and_r(x94, splat64(18446744073709551608u64));
					x96 = mul64(x93, splat64(8u64));
					x21 = add64(x95, x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					't79: loop {
						if !(1i32 != 0) { break; }
						't80: {
							x25 = sub64(x23, x22);
							let t81 = lt64(splat64(1u64), x25);
							x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t81[r]));
							let t82 = cne_r(x100, t12);
							let t83 = and_r(t82, live);
							if any(&t83) {
								x101 = shr64(x25, 1u64 as u32);
								x102 = add64(x22, x101);
								x103 = mul64(x102, x19);
								x104 = shr64(x103, 6u64 as u32);
								let t84 = and_r(lo(x103), t8);
								x105 = cat_w(lo(t84), [Z; 8]);
								x106 = shl64(x104, 3u64 as u32);
								x107 = add64(x21, x106);
								let t85 = add64(x0, x107);
								x108 = lda_u64(t85, live);
								let t86 = add64(x107, splat64(8u64));
								let t87 = add64(x0, t86);
								x109 = lda_u64(t87, live);
								let t88: [uint32x4_t; 8] = lo(x105);
								let t89 = and_r(t88, t8);
								let t90: [uint32x4_t; 8] = lo(t89);
								x110 = shrv64(x108, t90);
								x111 = shl64(x109, 1u64 as u32);
								x112 = sub64(splat64(63u64), x105);
								let t91: [uint32x4_t; 8] = lo(x112);
								let t92 = and_r(t91, t8);
								let t93: [uint32x4_t; 8] = lo(t92);
								x113 = shlv64(x111, t93);
								x114 = orr_r(x110, x113);
								x115 = and_r(x114, x20);
								let t94 = ge64(x5, x115);
								x116 = core::array::from_fn(|r| vshrq_n_u32::<31>(t94[r]));
								let t95 = cne_r(x116, t12);
								let mut t96 = [Z; 16];
								let t97 = and_r(live, t95);
								let t98 = bic_r(live, t95);
								{
									t96 = bsl_w(t97, x102, t96);
								}
								{
									t96 = bsl_w(t98, x22, t96);
								}
								x117 = t96;
								let t99 = cne_r(x116, t12);
								let mut t100 = [Z; 16];
								let t101 = and_r(live, t99);
								let t102 = bic_r(live, t99);
								{
									t100 = bsl_w(t101, x23, t100);
								}
								{
									t100 = bsl_w(t102, x102, t100);
								}
								x118 = t100;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't80;
							} else {
								x121 = x22;
								x24 = x121;
								break 't79;
							}
						}
					}
					x122 = mul64(x24, x7);
					x123 = shr64(x122, 6u64 as u32);
					let t103 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t103), [Z; 8]);
					x125 = shl64(x123, 3u64 as u32);
					x126 = add64(x11, x125);
					let t104 = add64(x0, x126);
					x127 = lda_u64(t104, live);
					let t105 = add64(x126, splat64(8u64));
					let t106 = add64(x0, t105);
					x128 = lda_u64(t106, live);
					let t107: [uint32x4_t; 8] = lo(x124);
					let t108 = and_r(t107, t8);
					let t109: [uint32x4_t; 8] = lo(t108);
					x129 = shrv64(x127, t109);
					x130 = shl64(x128, 1u64 as u32);
					x131 = sub64(splat64(63u64), x124);
					let t110: [uint32x4_t; 8] = lo(x131);
					let t111 = and_r(t110, t8);
					let t112: [uint32x4_t; 8] = lo(t111);
					x132 = shlv64(x130, t112);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = x136;
				} else {
					let t113 = splat(5u32);
					let t114 = ceq_r(x6, t113);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r]));
					let t115 = cne_r(x137, t12);
					let t116 = and_r(t115, live);
					if any(&t116) {
						let t117 = add64(x3, splat64(12u64));
						let t118 = add64(x0, t117);
						x138 = lda_u32(t118, live);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t119: [uint32x4_t; 8] = lo(x139);
						let t120 = and_r(t119, t8);
						let t121: [uint32x4_t; 8] = lo(t120);
						x141 = shlv64(splat64(x140), t121);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t122 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t122[r]));
						x144 = 18446744073709551615u64;
						let t123 = cne_r(x143, t12);
						let mut t124 = [Z; 16];
						let t125 = and_r(live, t123);
						let t126 = bic_r(live, t123);
						{
							let t127 = splat64(x144);
							t124 = bsl_w(t125, t127, t124);
						}
						{
							t124 = bsl_w(t126, x142, t124);
						}
						x145 = t124;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, 6u64 as u32);
						let t128 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t128), [Z; 8]);
						x149 = shl64(x147, 3u64 as u32);
						x150 = add64(x11, x149);
						let t129 = add64(x0, x150);
						x151 = lda_u64(t129, live);
						let t130 = add64(x150, splat64(8u64));
						let t131 = add64(x0, t130);
						x152 = lda_u64(t131, live);
						let t132: [uint32x4_t; 8] = lo(x148);
						let t133 = and_r(t132, t8);
						let t134: [uint32x4_t; 8] = lo(t133);
						x153 = shrv64(x151, t134);
						x154 = shl64(x152, 1u64 as u32);
						x155 = sub64(splat64(63u64), x148);
						let t135: [uint32x4_t; 8] = lo(x155);
						let t136 = and_r(t135, t8);
						let t137: [uint32x4_t; 8] = lo(t136);
						x156 = shlv64(x154, t137);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t138 = add64(x3, splat64(56u64));
						let t139 = add64(x0, t138);
						x159 = lda_u32(t139, live);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, 6u64 as u32);
						let t140 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t140), [Z; 8]);
						x168 = shl64(x166, 3u64 as u32);
						x169 = add64(x164, x168);
						let t141 = add64(x0, x169);
						x170 = lda_u64(t141, live);
						let t142 = add64(x169, splat64(8u64));
						let t143 = add64(x0, t142);
						x171 = lda_u64(t143, live);
						let t144: [uint32x4_t; 8] = lo(x167);
						let t145 = and_r(t144, t8);
						let t146: [uint32x4_t; 8] = lo(t145);
						x172 = shrv64(x170, t146);
						x173 = shl64(x171, 1u64 as u32);
						x174 = sub64(splat64(63u64), x167);
						let t147: [uint32x4_t; 8] = lo(x174);
						let t148 = and_r(t147, t8);
						let t149: [uint32x4_t; 8] = lo(t148);
						x175 = shlv64(x173, t149);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = x179;
					} else {
						let t150 = add64(x3, splat64(12u64));
						let t151 = add64(x0, t150);
						x180 = lda_u32(t151, live);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t152: [uint32x4_t; 8] = lo(x181);
						let t153 = and_r(t152, t8);
						let t154: [uint32x4_t; 8] = lo(t153);
						x183 = shlv64(splat64(x182), t154);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t155 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t155[r]));
						x186 = 18446744073709551615u64;
						let t156 = cne_r(x185, t12);
						let mut t157 = [Z; 16];
						let t158 = and_r(live, t156);
						let t159 = bic_r(live, t156);
						{
							let t160 = splat64(x186);
							t157 = bsl_w(t158, t160, t157);
						}
						{
							t157 = bsl_w(t159, x184, t157);
						}
						x187 = t157;
						let t161 = add64(x3, splat64(16u64));
						let t162 = add64(x0, t161);
						x188 = lda_u32(t162, live);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t163 = add64(x3, splat64(56u64));
						let t164 = add64(x0, t163);
						x190 = lda_u32(t164, live);
						x191 = sx64(x190);
						x192 = add64(x3, splat64(56u64));
						x193 = and_r(x192, splat64(18446744073709551608u64));
						x194 = mul64(x191, splat64(8u64));
						x195 = add64(x193, x194);
						x196 = mul64(x189, x7);
						x197 = add64(x196, splat64(63u64));
						x198 = shr64(x197, 6u64 as u32);
						x199 = add64(x198, splat64(1u64));
						x200 = shl64(x199, 6u64 as u32);
						x201 = shr64(x5, 7u64 as u32);
						x202 = mul64(x201, x7);
						x203 = shr64(x202, 6u64 as u32);
						let t165 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t165), [Z; 8]);
						x205 = shl64(x203, 3u64 as u32);
						x206 = add64(x195, x205);
						let t166 = add64(x0, x206);
						x207 = lda_u64(t166, live);
						let t167 = add64(x206, splat64(8u64));
						let t168 = add64(x0, t167);
						x208 = lda_u64(t168, live);
						let t169: [uint32x4_t; 8] = lo(x204);
						let t170 = and_r(t169, t8);
						let t171: [uint32x4_t; 8] = lo(t170);
						x209 = shrv64(x207, t171);
						x210 = shl64(x208, 1u64 as u32);
						x211 = sub64(splat64(63u64), x204);
						let t172: [uint32x4_t; 8] = lo(x211);
						let t173 = and_r(t172, t8);
						let t174: [uint32x4_t; 8] = lo(t173);
						x212 = shlv64(x210, t174);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, 6u64 as u32);
						let t175 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t175), [Z; 8]);
						x219 = shl64(x217, 3u64 as u32);
						x220 = add64(x195, x219);
						let t176 = add64(x0, x220);
						x221 = lda_u64(t176, live);
						let t177 = add64(x220, splat64(8u64));
						let t178 = add64(x0, t177);
						x222 = lda_u64(t178, live);
						let t179: [uint32x4_t; 8] = lo(x218);
						let t180 = and_r(t179, t8);
						let t181: [uint32x4_t; 8] = lo(t180);
						x223 = shrv64(x221, t181);
						x224 = shl64(x222, 1u64 as u32);
						x225 = sub64(splat64(63u64), x218);
						let t182: [uint32x4_t; 8] = lo(x225);
						let t183 = and_r(t182, t8);
						let t184: [uint32x4_t; 8] = lo(t183);
						x226 = shlv64(x224, t184);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t185 = splat(127u32);
						let t186 = and_r(lo(x228), t185);
						x229 = cat_w(lo(t186), [Z; 8]);
						x230 = shr64(x228, 7u64 as u32);
						let t187 = and_r(lo(x5), t185);
						x231 = cat_w(lo(t187), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t188: [uint32x4_t; 8] = lo(x229);
						let t189 = and_r(t188, t8);
						let t190: [uint32x4_t; 8] = lo(t189);
						x235 = shlv64(splat64(x234), t190);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t191 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t191[r]));
						x238 = 18446744073709551615u64;
						let t192 = cne_r(x237, t12);
						let mut t193 = [Z; 16];
						let t194 = and_r(live, t192);
						let t195 = bic_r(live, t192);
						{
							let t196 = splat64(x238);
							t193 = bsl_w(t194, t196, t193);
						}
						{
							t193 = bsl_w(t195, x236, t193);
						}
						x239 = t193;
						x240 = shr64(x233, 6u64 as u32);
						let t197 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t197), [Z; 8]);
						x242 = shl64(x240, 3u64 as u32);
						x243 = add64(x11, x242);
						let t198 = add64(x0, x243);
						x244 = lda_u64(t198, live);
						let t199 = add64(x243, splat64(8u64));
						let t200 = add64(x0, t199);
						x245 = lda_u64(t200, live);
						let t201: [uint32x4_t; 8] = lo(x241);
						let t202 = and_r(t201, t8);
						let t203: [uint32x4_t; 8] = lo(t202);
						x246 = shrv64(x244, t203);
						x247 = shl64(x245, 1u64 as u32);
						x248 = sub64(splat64(63u64), x241);
						let t204: [uint32x4_t; 8] = lo(x248);
						let t205 = and_r(t204, t8);
						let t206: [uint32x4_t; 8] = lo(t205);
						x249 = shlv64(x247, t206);
						x250 = orr_r(x246, x249);
						x251 = and_r(x250, x239);
						x252 = add64(x8, x214);
						x253 = add64(x252, x251);
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `merge_count_items_n`.
pub(super) unsafe fn i5553ae692de10d98(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x7_12, mut x6_36] = [[Z; 8]; 2];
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
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `merge_place_items_n`.
pub(super) unsafe fn i55599eeb4cb6640b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `k_arity`.
pub(super) unsafe fn i5572dcf4bf884464(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> [uint32x4_t; 8] {
	let mut x1 = [[0u8; 32]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
	let t1 = splat(3u32);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 32));
	let t4 = splat(6u32);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 32));
	let t6 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t6[j] as usize * 32));
	let t7 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t7[j] as usize * 32));
	let t8 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 32));
	let t9 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t9[j] as usize * 32));
	let t10 = splat(2u32);
	let t11 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t11[j] as usize * 32));
	let t12 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t12[j] as usize * 32));
	let t13 = ix_on(live, t2);
	res = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u8, t13, 32);
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i56099ada0ea07ba7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = ia14ed68f876b6214(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, 3u64 as u32);
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = and_r(t25, live);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i54e549701f24facb(l, lid0, live, x0, x44, x45);
		x47 = x46;
		x9 = x47;
	} else {
		let t27 = add64(x0, x4);
		x48 = lda_u32(t27, live);
		x10 = i2ff0ce83733b14a3(l, lid0, live, x0, x4, x5, x6);
		let t28 = splat(4u32);
		let t29 = ceq_r(x48, t28);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r]));
		let t30 = cne_r(x49, t24);
		let t31 = and_r(t30, live);
		if any(&t31) {
			let t32 = add64(x0, x10);
			x12 = lda_u32(t32, live);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t33 = add64(x4, splat64(4u64));
			let t34 = add64(x0, t33);
			x14 = lda_u32(t34, live);
			let t35 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r]));
			let t36 = cne_r(x50, t24);
			let t37 = and_r(t36, live);
			if any(&t37) {
				x51 = x13;
				x15 = x51;
			} else {
				let t38 = splat(18446744071562067968u64 as u32);
				let t39 = ceq_r(x14, t38);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r]));
				let t40 = cne_r(x52, t24);
				let t41 = and_r(t40, live);
				if any(&t41) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = add64(x4, x56);
					let t42 = add64(x0, x17);
					x57 = lda_u32(t42, live);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					't43: loop {
						if !(1i32 != 0) { break; }
						't44: {
							let t45 = clt_r(x18, x19);
							x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r]));
							let t46 = cne_r(x61, t24);
							let t47 = and_r(t46, live);
							if any(&t47) {
								x62 = sub_r(x19, x18);
								x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))));
								x64 = add_r(x18, x63);
								x65 = cat_w(lo(x64), [Z; 8]);
								x66 = shl64(x65, 3u64 as u32);
								x67 = add64(x17, x66);
								let t48 = add64(x67, splat64(8u64));
								let t49 = add64(x0, t48);
								x68 = lda_u32(t49, live);
								let t50 = cle_r(x68, x6);
								x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r]));
								x70 = add_r(x64, t21);
								let t51 = cne_r(x69, t24);
								let mut t52 = [Z; 8];
								let t53 = and_r(live, t51);
								let t54 = bic_r(live, t51);
								{
									t52 = bsl_r(t53, x70, t52);
								}
								{
									t52 = bsl_r(t54, x18, t52);
								}
								x71 = t52;
								let t55 = cne_r(x69, t24);
								let mut t56 = [Z; 8];
								let t57 = and_r(live, t55);
								let t58 = bic_r(live, t55);
								{
									t56 = bsl_r(t57, x19, t56);
								}
								{
									t56 = bsl_r(t58, x64, t56);
								}
								x72 = t56;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't44;
							} else {
								x75 = x18;
								x20 = x75;
								break 't43;
							}
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, 3u64 as u32);
					x78 = add64(x17, x77);
					let t59 = add64(x78, splat64(4u64));
					let t60 = add64(x0, t59);
					x79 = lda_u32(t60, live);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, 32u64 as u32);
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t61 = add64(x0, x10);
			x86 = lda_u64(t61, live);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `refused`.
pub(super) unsafe fn i560f8a67448c17b2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = lda_u32(t3, live);
	let t5 = [Z; 8];
	res = cne_r(t4, t5);
	return res;
}

/// `ix_less`.
pub(super) unsafe fn i5626d438853a3372(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 24);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	let t7 = cne_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = splat(8u32);
		let t15 = mul_r(t14, x1);
		let t16 = add_r(t13, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(t11, cat_w(t17, [Z; 8]));
		let t19 = lda_u64(t18, live);
		let t20: [uint32x4_t; 8] = lo(t19);
		let t21 = ix_on(live, t0);
		let t22 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t21, 24);
		x5 = and_r(t20, t22);
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 24);
		let t25 = ix_on(live, t0);
		let t26 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 24);
		let t27 = mul_r(t14, x2);
		let t28 = add_r(t26, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		let t30 = add64(t24, cat_w(t29, [Z; 8]));
		let t31 = lda_u64(t30, live);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = ix_on(live, t0);
		let t34 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 24);
		x6 = and_r(t32, t34);
		let t35 = cne_r(x5, x6);
		let t36 = and_r(live, t35);
		{
			let t37 = clt_r(x5, x6);
			res = bsl_r(t36, t37, res);
			live = bic_r(live, t36);
		}
		if any(&live) {
			let t38 = clt_r(x1, x2);
			res = bsl_r(live, t38, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `rr_sym_value`.
pub(super) unsafe fn i56edea5a3269b957(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t8 = i5103b4c9a40ad0c8(l, lid0, live, t7, x1);
	let t9 = add64(t8, splat64(4u64));
	let t10 = add64(t2, t9);
	res = lda_u32(t10, live);
	return res;
}

/// `order_rank_items_n`.
pub(super) unsafe fn i573eb63c6598fdfd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_120] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i918684c39de6c31a(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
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
		t8 = bsl_r(t10, x6_92, t8);
	}
	res = t8;
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i575e285c424e274f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x5 = [Z; 8];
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
		x4 = x2;
		loop {
			let mut t4 = splat(if x4 > 0u32 { u32::MAX } else { 0 });
			if (((x4) > (0u32))) {
				let t5 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64));
				let t6 = lda_u64(t5, t0);
				t4 = lt64s(x3, t6);
			}
			let t7 = and_r(t4, t0);
			if !any(&t7) { break; }
			let t8 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x4.wrapping_sub(1u32))) as u64));
			let t9 = lda_u64(t8, t0);
			let t10 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64));
			sta_u64(t10, t0, t9);
			let t11 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t12 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x4)) as u64));
		sta_u64(t12, t0, x3);
		let t13 = and_r(t0, live);
		let t14 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t15 = [Z; 8];
	x5 = t15;
	x6 = 0u32;
	let mut t16 = live;
	loop {
		let t17 = splat(x6);
		let t18 = clt_r(t17, x1);
		t16 = and_r(t16, t18);
		if !any(&t16) { break; }
		let t19 = ceq_r(x5, t15);
		let t20 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64));
		let t21 = lda_u64(t20, t16);
		let t22 = splat(1u32);
		let t23 = sub_r(x5, t22);
		let t24 = splat(8u32);
		let t25 = mul_r(t24, t23);
		let t26 = splat(336u32);
		let t27 = add_r(t26, t25);
		let t28: [uint32x4_t; 8] = lo(t27);
		let t29 = add64(x0, cat_w(t28, [Z; 8]));
		let t30 = lda_u64(t29, t16);
		let t31 = ne64(t21, t30);
		let t32 = orr_r(t19, t31);
		let t33 = and_r(t32, t16);
		if any(&t33) {
			let t34 = add64(x0, splat64(336u32.wrapping_add(8u32.wrapping_mul(x6)) as u64));
			let t35 = lda_u64(t34, t16);
			let t36 = x5;
			x5 = sub_r(x5, t16);
			let t37 = mul_r(t24, t36);
			let t38 = add_r(t26, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = add64(x0, cat_w(t39, [Z; 8]));
			sta_u64(t40, t16, t35);
		}
		let t41 = and_r(t16, live);
		let t42 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t43 = splat(8u32);
	let t44 = mul_r(t43, x5);
	let t45 = splat(16u32);
	let t46 = add_r(t45, t44);
	let t47 = add64(x0, splat64(320u64));
	let t48 = cat_w(lo(t46), [Z; 8]);
	sta_u64(t47, live, t48);
	let t49 = add64(x0, splat64(328u64));
	let t50 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t49, live, t50);
	res = x5;
	return res;
}

/// `ukl_max`.
pub(super) unsafe fn i578e66c9c8169abb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `consolidate_sketch_items_inner`.
pub(super) unsafe fn i58462f7f1e78c9f3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ib2eb5e49c160001b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `delta_sort_items`.
pub(super) unsafe fn i586c31f8b5cdc305(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = lda_u32(t1, live);
	let t3 = clt_r(t2, x2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_r(t5, x2, t4);
	}
	{
		let t7 = [Z; 8];
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `ord_of`.
pub(super) unsafe fn i5890ccb7c6fb5a2c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 32] {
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
	x4 = i3aa3db96d2048988(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = if51009644a07d42b(l, lid0, live, t3, t4);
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
	let t16 = i7956c3ff23419e78(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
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

/// `merge_sort_inner`.
pub(super) unsafe fn i58c2325a7009f1ea(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t10 = i8d9c649eff7b3de5(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i3aa3db96d2048988(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = if603fa5a2cbdef92(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i3aa3db96d2048988(l, lid0, live, t21, t22);
		let t23 = addrs_w(x12, live);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = i4fb579c4fa2ca399(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t25, x9);
		let t27 = splat(4u32);
		let t28 = mul_r(t27, t26);
		let t29 = add_r(x11_16, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x11_0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x9);
	}
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i5964340e1376aefe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = ife3cba1f1767934c(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `k0_pass_stmts_items_inner`.
pub(super) unsafe fn i59836a05341527fc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i5cbe1b3c71e4552f(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `sk_vput`.
pub(super) unsafe fn i59a95bed5648b12f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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

/// `k0_places`.
#[inline]
pub(super) unsafe fn i59c243a4c5a3bb09(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(400u32);
	res = add_r(t4, t3);
	return res;
}

/// `text_it`.
pub(super) unsafe fn i59eb00c77c54ba48(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 40]; 32] {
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

/// `consolidate_places_items_n`.
pub(super) unsafe fn i5a1ddf9966ee3227(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = ie56fccb7fd9ac568(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = iab5d927c3ba020ce(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = ib0396d47fde2d2b9(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = mul_r(t19, t20);
		let t22 = ibb1e9e852539f5e6(l, lid0, t14, t16, t21);
		let t23 = iab5d927c3ba020ce(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i854196951a5837b0(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = add_r(t28, t29);
		let t31 = mul_r(t25, t30);
		let t32: [uint32x4_t; 8];
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words8(t22);
			let t35 = words8(t31);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = ibb1e9e852539f5e6(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = ibb1e9e852539f5e6(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i5a83a96efe612c39(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i333ba78f21395e1e(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = and_r(t0, t1);
	return res;
}

