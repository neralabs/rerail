//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_lang_name`.
pub(super) unsafe fn i818e22e34af1cf2a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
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

/// `r64`.
#[inline]
pub(super) unsafe fn i81b42a042f551a86(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(63u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(!63u32);
	res = and_r(t1, t2);
	return res;
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn i8341069dd44d25e4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = i3aa3db96d2048988(l, lid0, live, t0, t1);
	return res;
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i8355e0f6722b35fe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = eor_r(t0, t1);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i837c839740c3ed02(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		let t10 = i1ba408776a89d226(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `ix_of`.
pub(super) unsafe fn i854196951a5837b0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let mut x2 = [[0u8; 200]; 32];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = iab5d927c3ba020ce(l, lid0, live, x0b, x0i);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i4e4e6f6e3f5f1a18(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words8(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = if77a290e38ab83ec(l, lid0, live, x1, t6);
	let t8 = words8(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = add_r(t10, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x1, cat_w(t13, [Z; 8]));
	let t15 = lda_u32(t14, live);
	let t16 = words8(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words8(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	loop {
		let t19 = ix_on(live, t3);
		let t20 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t19, 200);
		let t21 = ix_on(live, t3);
		let t22 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t21, 200);
		let t23 = clt_r(t20, t22);
		let t24 = and_r(t23, live);
		if !any(&t24) { break; }
		let t25 = ix_on(live, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = mul_r(t26, t27);
		let t29 = words8(t3);
		stj_u32(live, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `src_written`.
pub(super) unsafe fn i858d8907d8ca3f36(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x2 = 0u32;
	loop {
		let t0 = iota(x0i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
		let t3 = add64(t2, splat64(24u64));
		let t4 = lda_u32(t3, live);
		let t5 = splat(x2);
		let t6 = clt_r(t5, t4);
		let t7 = and_r(t6, live);
		if !any(&t7) { break; }
		let t8 = and_r(live, x1);
		let mut t9: [uint32x4_t; 8] = x1;
		if any(&t8) {
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 40);
			let t12 = i39211362f589586c(l, lid0, t8, t11, x2);
			let t13 = splat(8u32);
			let t14 = ceq_r(t12, t13);
			t9 = bsl_r(t8, t14, t9);
		}
		x1 = t9;
		let t15 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t16 = iota(x0i);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 40);
	let t19 = add64(t18, splat64(12u64));
	let t20 = lda_u32(t19, live);
	let t21 = [Z; 8];
	let t22 = ceq_r(t20, t21);
	let t23 = and_r(x1, t22);
	let t24 = ix_on(live, t16);
	let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 40);
	let t26 = add64(t25, splat64(8u64));
	let t27 = lda_u32(t26, live);
	let t28 = ceq_r(t27, t21);
	let t29 = and_r(t23, t28);
	let t30 = and_r(live, t29);
	let mut t31: [uint32x4_t; 8] = t29;
	if any(&t30) {
		let t32 = i37147ea1b8c0618a(l, lid0, t30, x0b, x0i);
		let t33 = splat(16u32);
		let t34 = cle_r(t32, t33);
		t31 = bsl_r(t30, t34, t31);
	}
	res = t31;
	return res;
}

/// `merge_passes_items_n`.
pub(super) unsafe fn i866f42f5c3e17c3c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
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

/// `order_seal_inner`.
pub(super) unsafe fn i86f5475302bf6691(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9, mut x10_100, mut x10_112] = [[Z; 8]; 4];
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
		let t11 = iota(0u32);
		let t12 = ix_on(live, t11);
		x10_100 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(100) as *const u8, t12, 128);
		let t13 = ix_on(live, t11);
		x10_112 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(112) as *const u8, t13, 128);
		let t14 = splat64(arg0 as usize as u64);
		let t15 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = i3aa3db96d2048988(l, lid0, live, t14, t15);
		let t16 = addrs_w(x11, live);
		let t17 = splat(384u32);
		let t18 = sub_r(x10_112, t17);
		let t19 = add64(x11, splat64(352u64));
		let t20: [usize; 32] = core::array::from_fn(|j| t16[j].wrapping_add(352u64 as u64 as usize));
		let t21 = cat_w(lo(t18), [Z; 8]);
		sta_u64(t19, live, t21);
		i8e42206bed4a0f81(l, lid0, live, x11, x10_100);
	}
}

/// `src_item`.
pub(super) unsafe fn i8748bb9d779c85cd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, mut x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [[Z; 8]; 16];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 40);
	let t5 = if51009644a07d42b(l, lid0, live, t2, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = ix_on(live, t6);
	x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
	let t9 = ix_on(live, t6);
	x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
	let t10 = ix_on(live, t6);
	x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
	let t11 = ix_on(live, t6);
	x4_16 = ld_u64((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
	let t12 = addrs_w(x4_16, live);
	let t13 = ix_on(live, t6);
	x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
	let t14 = ix_on(live, t6);
	x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
	let t15 = ix_on(live, t6);
	x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
	let t16 = ix_on(live, t6);
	x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
	let t17 = ix_on(live, t6);
	x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
	let t18 = ix_on(live, t6);
	x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
	let t19 = ix_on(live, t6);
	x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
	let t20 = ix_on(live, t6);
	x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
	let t21 = ix_on(live, t6);
	x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
	let t22 = ix_on(live, t6);
	x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
	x5 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = and_r(t23, t24);
		if !any(&t23) { break; }
		x6 = sub_r(x4_36, x4_32);
		let mut t25 = [[0u8; 64]; 32];
		let t26 = words8(x4_0);
		let t27 = words8(x4_4);
		let t28 = words8(x4_8);
		let t29 = words8(x4_12);
		let t30 = words16(x4_16);
		let t31 = words8(x4_24);
		let t32 = words8(x4_28);
		let t33 = words8(x4_32);
		let t34 = words8(x4_36);
		let t35 = words8(x4_40);
		let t36 = words8(x4_44);
		let t37 = words8(x4_48);
		let t38 = words8(x4_52);
		let t39 = words8(x4_56);
		let t40 = words8(x4_60);
		for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t26[j]); (t25[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t30[32 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t34[j]); (t25[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t35[j]); (t25[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t36[j]); (t25[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t37[j]); (t25[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t38[j]); (t25[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t39[j]); (t25[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t40[j]); }
		x7 = ie83f27ef10b31955(l, lid0, t23, t25.as_ptr() as *const u8, 0u32);
		let t41 = add_r(x6, x7);
		let t42 = clt_r(x1, t41);
		let t43 = ix_on(t23, t0);
		let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 40);
		let t45 = splat(x5.wrapping_add(1u32));
		let t46 = ceq_r(t45, t44);
		let t47 = orr_r(t42, t46);
		let t48 = and_r(t23, t47);
		if any(&t48) {
			let t49 = cge_r(x1, x6);
			(*x3) = bsl_r(t48, t49, *x3);
			let mut t50 = [Z; 8];
			let t51 = and_r(t48, *x3);
			let t52 = bic_r(t48, *x3);
			if any(&t51) {
				let t53 = i1078e0cef239de12(l, lid0, t51, x4_16);
				let t54 = add_r(t53, x1);
				let t55 = sub_r(t54, x6);
				let t56 = splat(1u32);
				let t57 = i24ece5afc9166e0f(l, lid0, t51, x4_16, t55, t56);
				let t58: [uint32x4_t; 8] = lo(t57);
				t50 = bsl_r(t51, t58, t50);
			}
			{
				let t59 = add_r(x4_32, x1);
				t50 = bsl_r(t52, t59, t50);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t48, t50, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let mut t60 = [[0u8; 64]; 32];
			let t61 = words8(x4_0);
			let t62 = words8(x4_4);
			let t63 = words8(x4_8);
			let t64 = words8(x4_12);
			let t65 = words16(x4_16);
			let t66 = words8(x4_24);
			let t67 = words8(x4_28);
			let t68 = words8(x4_32);
			let t69 = words8(x4_36);
			let t70 = words8(x4_40);
			let t71 = words8(x4_44);
			let t72 = words8(x4_48);
			let t73 = words8(x4_52);
			let t74 = words8(x4_56);
			let t75 = words8(x4_60);
			for j in 0..32 { (t60[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t61[j]); (t60[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t62[j]); (t60[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t63[j]); (t60[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t64[j]); (t60[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t65[32 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8); (t60[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t66[j]); (t60[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t67[j]); (t60[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t68[j]); (t60[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t69[j]); (t60[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t70[j]); (t60[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t71[j]); (t60[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t72[j]); (t60[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t73[j]); (t60[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t74[j]); (t60[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t75[j]); }
			let t76 = words8(t48);
			for j in 0..32 { if t76[j] != 0 { res[j] = (((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = bic_r(live, t48);
		}
		let t77 = and_r(t23, live);
		if any(&t77) {
			let t78 = add_r(x6, x7);
			x1 = sub_r(x1, t78);
			let t79 = ix_on(t77, t0);
			let t80 = ld_u64(x0b as *const u8, t79, 40);
			let t81 = if51009644a07d42b(l, lid0, t77, t80, x4_40);
			let t82 = ix_on(t77, t6);
			x4_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t82, 64);
			let t83 = ix_on(t77, t6);
			x4_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t83, 64);
			let t84 = ix_on(t77, t6);
			x4_8 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(8) as *const u8, t84, 64);
			let t85 = ix_on(t77, t6);
			x4_12 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(12) as *const u8, t85, 64);
			let t86 = ix_on(t77, t6);
			x4_16 = ld_u64((t81.as_ptr() as *const u8).wrapping_add(16) as *const u8, t86, 64);
			let t87 = addrs_w(x4_16, t77);
			let t88 = ix_on(t77, t6);
			x4_24 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(24) as *const u8, t88, 64);
			let t89 = ix_on(t77, t6);
			x4_28 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(28) as *const u8, t89, 64);
			let t90 = ix_on(t77, t6);
			x4_32 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(32) as *const u8, t90, 64);
			let t91 = ix_on(t77, t6);
			x4_36 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(36) as *const u8, t91, 64);
			let t92 = ix_on(t77, t6);
			x4_40 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(40) as *const u8, t92, 64);
			let t93 = ix_on(t77, t6);
			x4_44 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(44) as *const u8, t93, 64);
			let t94 = ix_on(t77, t6);
			x4_48 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(48) as *const u8, t94, 64);
			let t95 = ix_on(t77, t6);
			x4_52 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(52) as *const u8, t95, 64);
			let t96 = ix_on(t77, t6);
			x4_56 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(56) as *const u8, t96, 64);
			let t97 = ix_on(t77, t6);
			x4_60 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(60) as *const u8, t97, 64);
		}
		let t98 = and_r(t23, live);
		let t99 = x5;
		x5 = x5.wrapping_add(1u32);
		t23 = and_r(t23, live);
	}
	res
}

/// `sk_label_slot`.
pub(super) unsafe fn i880402cd137ea4d1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = lda_u64(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = splat(1u32);
	x2 = sub_r(t2, t3);
	let t4 = i3bf09c95d49d8a04(l, lid0, live, x1);
	let t5: [uint32x4_t; 8] = lo(t4);
	x3 = and_r(t5, x2);
	loop {
		let t6 = add64(x0, splat64(18768u64));
		let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t9 = cat_w(t7, t8);
		let t10 = add64(t6, t9);
		let t11 = add64(t10, splat64(0u64.wrapping_mul(8u64)));
		let t12 = lda_u64(t11, live);
		let t13 = ne64(t12, splat64((-1i64) as u64));
		let t14 = add64(x0, splat64(18768u64));
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t17 = cat_w(t15, t16);
		let t18 = add64(t14, t17);
		let t19 = add64(t18, splat64(0u64.wrapping_mul(8u64)));
		let t20 = lda_u64(t19, live);
		let t21 = ne64(t20, x1);
		let t22 = and_r(t13, t21);
		let t23 = and_r(t22, live);
		if !any(&t23) { break; }
		let t24 = add_r(x3, t3);
		x3 = and_r(t24, x2);
	}
	res = x3;
	return res;
}

/// `due_to_merge`.
pub(super) unsafe fn i880979151cf7c5e4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x5 = [Z; 8];
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = x2;
	x4 = splat64(1u64);
	x5 = x1;
	let mut t0 = live;
	let mut t1 = [Z; 8];
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x5, t2);
		t0 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r]));
		if !any(&t0) { break; }
		x6 = i3aa3db96d2048988(l, lid0, t0, x0, x5);
		let t4 = addrs_w(x6, t0);
		let t5 = add64(x6, splat64(360u64));
		let t6: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(360u64 as u64 as usize));
		let t7 = ldj_u32(|j| (t6[j] as *const u8) as *const u8);
		let t8 = add64(x6, splat64(364u64));
		let t9: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add(364u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: [uint32x4_t; 8] = lo(t7);
		let t12: [uint32x4_t; 8] = lo(t10);
		x7 = add64(cat_w(t11, [Z; 8]), cat_w(t12, [Z; 8]));
		let t13 = mul64(splat64(2u64), x3);
		let t14 = ge64(x7, t13);
		let t15 = and_r(t0, t14);
		if any(&t15) {
			t1 = orr_r(t1, t15);
		}
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
		if any(&t16) {
			x3 = add64(x3, x7);
			let t17 = add64(x4, splat64(1u64));
			let t18 = x4;
			x4 = bsl_w(t16, t17, x4);
			let t19 = if51009644a07d42b(l, lid0, t16, x0, x5);
			let t20 = iota(0u32);
			let t21 = ix_on(t16, t20);
			x5 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t21, 64);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
	}
	res = x4;
	return res;
}

/// `atoms_span`.
#[inline]
pub(super) unsafe fn i8874ab52f845d036(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1 as u64);
	res = (x3 & (!(x2.wrapping_sub(1u32) as u64))).wrapping_add(((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64) as u64);
	return res;
}

/// `span_len`.
pub(super) unsafe fn i88926d2bace40b8c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `clif_f16_column`.
pub(super) unsafe fn i88b8f65aea6959eb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = i1ce79e881f28d068(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32)));
	let t5 = sub_r(t3, t4);
	let t6 = splat(1024u32);
	x5 = idbca84e620c455c9(l, lid0, live, t5, t6);
	let t7 = i1ce79e881f28d068(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = mul_r(x5, t7);
	res = add_r(x4, t8);
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i89e99d3cea14ab12(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [[Z; 8]; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = 0u64;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	x6 = shr64(x4, 32u64 as u32);
	x7 = lo(x6);
	let t0 = splat(18446744072069020081u64 as u32);
	x8 = mul_r(x7, t0);
	x9 = eor_r(x5, x8);
	x10 = core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32))));
	x11 = eor_r(x9, x10);
	let t1 = splat(18446744071661406827u64 as u32);
	x12 = mul_r(x11, t1);
	x13 = core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32))));
	x14 = eor_r(x12, x13);
	let t2 = splat(18446744072681074229u64 as u32);
	x15 = mul_r(x14, t2);
	x16 = core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32))));
	x17 = eor_r(x15, x16);
	let t3 = splat(668265263u32);
	x18 = mul_r(x17, t3);
	x19 = core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32))));
	x20 = eor_r(x18, x19);
	x21 = cat_w(lo(x17), [Z; 8]);
	x22 = cat_w(lo(x20), [Z; 8]);
	x23 = shl64(x22, 32u64 as u32);
	x24 = orr_r(x23, x21);
	res = x24;
	return res;
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn i8a2481b07f3e6ebc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i25e316a0af2f77f5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `src_place_pass`.
pub(super) unsafe fn i8a70c7b332b09ca8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i6a38ceace40a3b1f(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = id5fcfd5716d0cda2(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x7);
	let t4 = add_r(x8, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x3, cat_w(t5, [Z; 8]));
	let t7 = lda_u32(t6, live);
	let t8 = add64(x1, splat64(x2 as u64));
	let t9 = lda_u32(t8, live);
	let t10 = ied7df2d9c43006f8(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i8b06bf4eea5a41e0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t20 = and_r(live, t19);
	if any(&t20) {
		x34 = x8;
		x10 = bsl_w(t20, x34, x10);
	}
	let t21 = bic_r(live, t19);
	if any(&t21) {
		let t22 = add64(x3, splat64(48u64));
		let t23 = add64(x0, t22);
		x35 = lda_u32(t23, t21);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		x11 = add64(x38, x39);
		let t24 = splat(1u32);
		let t25 = ceq_r(x6, t24);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t25[r]));
		let t26 = cne_r(x40, t12);
		let t27 = and_r(t21, t26);
		if any(&t27) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, 6u64 as u32);
			let t28 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t28), [Z; 8]);
			x44 = shl64(x42, 3u64 as u32);
			x45 = add64(x11, x44);
			let t29 = add64(x0, x45);
			x46 = lda_u64(t29, t27);
			let t30 = add64(x45, splat64(8u64));
			let t31 = add64(x0, t30);
			x47 = lda_u64(t31, t27);
			let t32: [uint32x4_t; 8] = lo(x43);
			let t33 = and_r(t32, t8);
			let t34: [uint32x4_t; 8] = lo(t33);
			x48 = shrv64(x46, t34);
			x49 = shl64(x47, 1u64 as u32);
			x50 = sub64(splat64(63u64), x43);
			let t35: [uint32x4_t; 8] = lo(x50);
			let t36 = and_r(t35, t8);
			let t37: [uint32x4_t; 8] = lo(t36);
			x51 = shlv64(x49, t37);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = bsl_w(t27, x55, x12);
		}
		let t38 = bic_r(t21, t26);
		if any(&t38) {
			let t39 = splat(3u32);
			let t40 = ceq_r(x6, t39);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
			let t41 = cne_r(x56, t12);
			let t42 = and_r(t38, t41);
			if any(&t42) {
				let t43 = add64(x3, splat64(32u64));
				let t44 = add64(x0, t43);
				x57 = lda_u64(t44, t42);
				let t45 = add64(x3, splat64(40u64));
				let t46 = add64(x0, t45);
				x14 = lda_u64(t46, t42);
				x58 = sar64(x57, 16i64 as u32);
				let t47 = splat(65535u32);
				let t48 = and_r(lo(x57), t47);
				x59 = cat_w(lo(t48), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, 16u64 as u32);
				x15 = add64(x60, x62);
				let t49 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t49[r]));
				x16 = mul64(x5, x7);
				let t50 = cne_r(x63, t12);
				let t51 = and_r(t42, t50);
				{
					x64 = 0u64;
					x65 = x64;
					let t52 = splat64(x65);
					x17 = bsl_w(t51, t52, x17);
				}
				let t53 = bic_r(t42, t50);
				{
					x66 = shr64(x16, 6u64 as u32);
					let t54 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t54), [Z; 8]);
					x68 = shl64(x66, 3u64 as u32);
					x69 = add64(x11, x68);
					let t55 = add64(x0, x69);
					x70 = lda_u64(t55, t53);
					let t56 = add64(x69, splat64(8u64));
					let t57 = add64(x0, t56);
					x71 = lda_u64(t57, t53);
					let t58: [uint32x4_t; 8] = lo(x67);
					let t59 = and_r(t58, t8);
					let t60: [uint32x4_t; 8] = lo(t59);
					x72 = shrv64(x70, t60);
					x73 = shl64(x71, 1u64 as u32);
					x74 = sub64(splat64(63u64), x67);
					let t61: [uint32x4_t; 8] = lo(x74);
					let t62 = and_r(t61, t8);
					let t63: [uint32x4_t; 8] = lo(t62);
					x75 = shlv64(x73, t63);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = bsl_w(t53, x78, x17);
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = bsl_w(t42, x82, x13);
			}
			let t64 = bic_r(t38, t41);
			if any(&t64) {
				let t65 = splat(2u32);
				let t66 = ceq_r(x6, t65);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t66[r]));
				let t67 = cne_r(x83, t12);
				let t68 = and_r(t64, t67);
				if any(&t68) {
					let t69 = add64(x3, splat64(12u64));
					let t70 = add64(x0, t69);
					x84 = lda_u32(t70, t68);
					x19 = cat_w(lo(x84), [Z; 8]);
					x85 = 1u64;
					let t71: [uint32x4_t; 8] = lo(x19);
					let t72 = and_r(t71, t8);
					let t73: [uint32x4_t; 8] = lo(t72);
					x86 = shlv64(splat64(x85), t73);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t74 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t74[r]));
					x89 = 18446744073709551615u64;
					let t75 = cne_r(x88, t12);
					let mut t76 = [Z; 16];
					let t77 = and_r(t68, t75);
					let t78 = bic_r(t68, t75);
					{
						let t79 = splat64(x89);
						t76 = bsl_w(t77, t79, t76);
					}
					{
						t76 = bsl_w(t78, x87, t76);
					}
					x20 = t76;
					let t80 = add64(x3, splat64(16u64));
					let t81 = add64(x0, t80);
					x90 = lda_u32(t81, t68);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t82 = add64(x3, splat64(56u64));
					let t83 = add64(x0, t82);
					x92 = lda_u32(t83, t68);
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
					let mut t84 = t68;
					let mut t85 = [Z; 8];
					loop {
						let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t84 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t84[r], t85[r]), t86[r]));
						if !any(&t84) { break; }
						let mut t87 = [Z; 8];
						x25 = sub64(x23, x22);
						let t88 = lt64(splat64(1u64), x25);
						x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t88[r]));
						let t89 = cne_r(x100, t12);
						let t90 = and_r(t84, t89);
						if any(&t90) {
							x101 = shr64(x25, 1u64 as u32);
							x102 = add64(x22, x101);
							x103 = mul64(x102, x19);
							x104 = shr64(x103, 6u64 as u32);
							let t91 = and_r(lo(x103), t8);
							x105 = cat_w(lo(t91), [Z; 8]);
							x106 = shl64(x104, 3u64 as u32);
							x107 = add64(x21, x106);
							let t92 = add64(x0, x107);
							x108 = lda_u64(t92, t90);
							let t93 = add64(x107, splat64(8u64));
							let t94 = add64(x0, t93);
							x109 = lda_u64(t94, t90);
							let t95: [uint32x4_t; 8] = lo(x105);
							let t96 = and_r(t95, t8);
							let t97: [uint32x4_t; 8] = lo(t96);
							x110 = shrv64(x108, t97);
							x111 = shl64(x109, 1u64 as u32);
							x112 = sub64(splat64(63u64), x105);
							let t98: [uint32x4_t; 8] = lo(x112);
							let t99 = and_r(t98, t8);
							let t100: [uint32x4_t; 8] = lo(t99);
							x113 = shlv64(x111, t100);
							x114 = orr_r(x110, x113);
							x115 = and_r(x114, x20);
							let t101 = ge64(x5, x115);
							x116 = core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r]));
							let t102 = cne_r(x116, t12);
							let mut t103 = [Z; 16];
							let t104 = and_r(t90, t102);
							let t105 = bic_r(t90, t102);
							{
								t103 = bsl_w(t104, x102, t103);
							}
							{
								t103 = bsl_w(t105, x22, t103);
							}
							x117 = t103;
							let t106 = cne_r(x116, t12);
							let mut t107 = [Z; 16];
							let t108 = and_r(t90, t106);
							let t109 = bic_r(t90, t106);
							{
								t107 = bsl_w(t108, x23, t107);
							}
							{
								t107 = bsl_w(t109, x102, t107);
							}
							x118 = t107;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t90, x119, x22);
							x23 = bsl_w(t90, x120, x23);
							t87 = orr_r(t87, t90);
						}
						let t110 = bic_r(t84, t89);
						if any(&t110) {
							x121 = x22;
							x24 = bsl_w(t110, x121, x24);
							t85 = orr_r(t85, t110);
						}
					}
					x122 = mul64(x24, x7);
					x123 = shr64(x122, 6u64 as u32);
					let t111 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t111), [Z; 8]);
					x125 = shl64(x123, 3u64 as u32);
					x126 = add64(x11, x125);
					let t112 = add64(x0, x126);
					x127 = lda_u64(t112, t68);
					let t113 = add64(x126, splat64(8u64));
					let t114 = add64(x0, t113);
					x128 = lda_u64(t114, t68);
					let t115: [uint32x4_t; 8] = lo(x124);
					let t116 = and_r(t115, t8);
					let t117: [uint32x4_t; 8] = lo(t116);
					x129 = shrv64(x127, t117);
					x130 = shl64(x128, 1u64 as u32);
					x131 = sub64(splat64(63u64), x124);
					let t118: [uint32x4_t; 8] = lo(x131);
					let t119 = and_r(t118, t8);
					let t120: [uint32x4_t; 8] = lo(t119);
					x132 = shlv64(x130, t120);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = bsl_w(t68, x136, x18);
				}
				let t121 = bic_r(t64, t67);
				if any(&t121) {
					let t122 = splat(5u32);
					let t123 = ceq_r(x6, t122);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t123[r]));
					let t124 = cne_r(x137, t12);
					let t125 = and_r(t121, t124);
					{
						let t126 = add64(x3, splat64(12u64));
						let t127 = add64(x0, t126);
						x138 = lda_u32(t127, t125);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t128: [uint32x4_t; 8] = lo(x139);
						let t129 = and_r(t128, t8);
						let t130: [uint32x4_t; 8] = lo(t129);
						x141 = shlv64(splat64(x140), t130);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t131 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t131[r]));
						x144 = 18446744073709551615u64;
						let t132 = cne_r(x143, t12);
						let mut t133 = [Z; 16];
						let t134 = and_r(t125, t132);
						let t135 = bic_r(t125, t132);
						{
							let t136 = splat64(x144);
							t133 = bsl_w(t134, t136, t133);
						}
						{
							t133 = bsl_w(t135, x142, t133);
						}
						x145 = t133;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, 6u64 as u32);
						let t137 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t137), [Z; 8]);
						x149 = shl64(x147, 3u64 as u32);
						x150 = add64(x11, x149);
						let t138 = add64(x0, x150);
						x151 = lda_u64(t138, t125);
						let t139 = add64(x150, splat64(8u64));
						let t140 = add64(x0, t139);
						x152 = lda_u64(t140, t125);
						let t141: [uint32x4_t; 8] = lo(x148);
						let t142 = and_r(t141, t8);
						let t143: [uint32x4_t; 8] = lo(t142);
						x153 = shrv64(x151, t143);
						x154 = shl64(x152, 1u64 as u32);
						x155 = sub64(splat64(63u64), x148);
						let t144: [uint32x4_t; 8] = lo(x155);
						let t145 = and_r(t144, t8);
						let t146: [uint32x4_t; 8] = lo(t145);
						x156 = shlv64(x154, t146);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t147 = add64(x3, splat64(56u64));
						let t148 = add64(x0, t147);
						x159 = lda_u32(t148, t125);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, 6u64 as u32);
						let t149 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t149), [Z; 8]);
						x168 = shl64(x166, 3u64 as u32);
						x169 = add64(x164, x168);
						let t150 = add64(x0, x169);
						x170 = lda_u64(t150, t125);
						let t151 = add64(x169, splat64(8u64));
						let t152 = add64(x0, t151);
						x171 = lda_u64(t152, t125);
						let t153: [uint32x4_t; 8] = lo(x167);
						let t154 = and_r(t153, t8);
						let t155: [uint32x4_t; 8] = lo(t154);
						x172 = shrv64(x170, t155);
						x173 = shl64(x171, 1u64 as u32);
						x174 = sub64(splat64(63u64), x167);
						let t156: [uint32x4_t; 8] = lo(x174);
						let t157 = and_r(t156, t8);
						let t158: [uint32x4_t; 8] = lo(t157);
						x175 = shlv64(x173, t158);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = bsl_w(t125, x179, x26);
					}
					let t159 = bic_r(t121, t124);
					{
						let t160 = add64(x3, splat64(12u64));
						let t161 = add64(x0, t160);
						x180 = lda_u32(t161, t159);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t162: [uint32x4_t; 8] = lo(x181);
						let t163 = and_r(t162, t8);
						let t164: [uint32x4_t; 8] = lo(t163);
						x183 = shlv64(splat64(x182), t164);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t165 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t165[r]));
						x186 = 18446744073709551615u64;
						let t166 = cne_r(x185, t12);
						let mut t167 = [Z; 16];
						let t168 = and_r(t159, t166);
						let t169 = bic_r(t159, t166);
						{
							let t170 = splat64(x186);
							t167 = bsl_w(t168, t170, t167);
						}
						{
							t167 = bsl_w(t169, x184, t167);
						}
						x187 = t167;
						let t171 = add64(x3, splat64(16u64));
						let t172 = add64(x0, t171);
						x188 = lda_u32(t172, t159);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t173 = add64(x3, splat64(56u64));
						let t174 = add64(x0, t173);
						x190 = lda_u32(t174, t159);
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
						let t175 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t175), [Z; 8]);
						x205 = shl64(x203, 3u64 as u32);
						x206 = add64(x195, x205);
						let t176 = add64(x0, x206);
						x207 = lda_u64(t176, t159);
						let t177 = add64(x206, splat64(8u64));
						let t178 = add64(x0, t177);
						x208 = lda_u64(t178, t159);
						let t179: [uint32x4_t; 8] = lo(x204);
						let t180 = and_r(t179, t8);
						let t181: [uint32x4_t; 8] = lo(t180);
						x209 = shrv64(x207, t181);
						x210 = shl64(x208, 1u64 as u32);
						x211 = sub64(splat64(63u64), x204);
						let t182: [uint32x4_t; 8] = lo(x211);
						let t183 = and_r(t182, t8);
						let t184: [uint32x4_t; 8] = lo(t183);
						x212 = shlv64(x210, t184);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, 6u64 as u32);
						let t185 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t185), [Z; 8]);
						x219 = shl64(x217, 3u64 as u32);
						x220 = add64(x195, x219);
						let t186 = add64(x0, x220);
						x221 = lda_u64(t186, t159);
						let t187 = add64(x220, splat64(8u64));
						let t188 = add64(x0, t187);
						x222 = lda_u64(t188, t159);
						let t189: [uint32x4_t; 8] = lo(x218);
						let t190 = and_r(t189, t8);
						let t191: [uint32x4_t; 8] = lo(t190);
						x223 = shrv64(x221, t191);
						x224 = shl64(x222, 1u64 as u32);
						x225 = sub64(splat64(63u64), x218);
						let t192: [uint32x4_t; 8] = lo(x225);
						let t193 = and_r(t192, t8);
						let t194: [uint32x4_t; 8] = lo(t193);
						x226 = shlv64(x224, t194);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t195 = splat(127u32);
						let t196 = and_r(lo(x228), t195);
						x229 = cat_w(lo(t196), [Z; 8]);
						x230 = shr64(x228, 7u64 as u32);
						let t197 = and_r(lo(x5), t195);
						x231 = cat_w(lo(t197), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t198: [uint32x4_t; 8] = lo(x229);
						let t199 = and_r(t198, t8);
						let t200: [uint32x4_t; 8] = lo(t199);
						x235 = shlv64(splat64(x234), t200);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t201 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t201[r]));
						x238 = 18446744073709551615u64;
						let t202 = cne_r(x237, t12);
						let mut t203 = [Z; 16];
						let t204 = and_r(t159, t202);
						let t205 = bic_r(t159, t202);
						{
							let t206 = splat64(x238);
							t203 = bsl_w(t204, t206, t203);
						}
						{
							t203 = bsl_w(t205, x236, t203);
						}
						x239 = t203;
						x240 = shr64(x233, 6u64 as u32);
						let t207 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t207), [Z; 8]);
						x242 = shl64(x240, 3u64 as u32);
						x243 = add64(x11, x242);
						let t208 = add64(x0, x243);
						x244 = lda_u64(t208, t159);
						let t209 = add64(x243, splat64(8u64));
						let t210 = add64(x0, t209);
						x245 = lda_u64(t210, t159);
						let t211: [uint32x4_t; 8] = lo(x241);
						let t212 = and_r(t211, t8);
						let t213: [uint32x4_t; 8] = lo(t212);
						x246 = shrv64(x244, t213);
						x247 = shl64(x245, 1u64 as u32);
						x248 = sub64(splat64(63u64), x241);
						let t214: [uint32x4_t; 8] = lo(x248);
						let t215 = and_r(t214, t8);
						let t216: [uint32x4_t; 8] = lo(t215);
						x249 = shlv64(x247, t216);
						x250 = orr_r(x246, x249);
						x251 = and_r(x250, x239);
						x252 = add64(x8, x214);
						x253 = add64(x252, x251);
						x254 = x253;
						x26 = bsl_w(t159, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t121, x255, x18);
				}
				x256 = x18;
				x13 = bsl_w(t64, x256, x13);
			}
			x257 = x13;
			x12 = bsl_w(t38, x257, x12);
		}
		x258 = x12;
		x10 = bsl_w(t21, x258, x10);
	}
	res = x10;
	return res;
}

/// `by_pos`.
pub(super) unsafe fn i8b3988a1942fcd8b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 128);
	let t3 = add_r(t2, x1);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
	let t6 = add_r(t5, x2);
	res = i8fa81179106755b5(l, lid0, live, x0b, x0i, t3, t6);
	return res;
}

/// `src_get`.
pub(super) unsafe fn i8b71e643293adeae(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i6f2b3e0d80838e58(l, lid0, t4, t6, x1, x2);
		res = bsl_w(t4, t7, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t8 = i8748bb9d779c85cd(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = [Z; 16];
		let t10 = and_r(live, x4);
		let t11 = bic_r(live, x4);
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t14, 40);
			let t16 = i2e3aab8968491d91(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = i0d8f27951cfc1642(l, lid0, t11, t8.as_ptr() as *const u8, 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i8b8bfa7d0845cf66(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t26 = and_r(live, t25);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i8b06bf4eea5a41e0(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = bic_r(live, t25);
	if any(&t27) {
		let t28 = add64(x0, x4);
		x48 = lda_u32(t28, t27);
		x10 = i2ff0ce83733b14a3(l, lid0, t27, x0, x4, x5, x6);
		let t29 = splat(4u32);
		let t30 = ceq_r(x48, t29);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r]));
		let t31 = cne_r(x49, t24);
		let t32 = and_r(t27, t31);
		if any(&t32) {
			let t33 = add64(x0, x10);
			x12 = lda_u32(t33, t32);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t34 = add64(x4, splat64(4u64));
			let t35 = add64(x0, t34);
			x14 = lda_u32(t35, t32);
			let t36 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t36[r]));
			let t37 = cne_r(x50, t24);
			let t38 = and_r(t32, t37);
			if any(&t38) {
				x51 = x13;
				x15 = bsl_w(t38, x51, x15);
			}
			let t39 = bic_r(t32, t37);
			if any(&t39) {
				let t40 = splat(18446744071562067968u64 as u32);
				let t41 = ceq_r(x14, t40);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r]));
				let t42 = cne_r(x52, t24);
				let t43 = and_r(t39, t42);
				if any(&t43) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = bsl_w(t43, x54, x16);
				}
				let t44 = bic_r(t39, t42);
				if any(&t44) {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = add64(x4, x56);
					let t45 = add64(x0, x17);
					x57 = lda_u32(t45, t44);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					let mut t46 = t44;
					let mut t47 = [Z; 8];
					loop {
						let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t46 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t46[r], t47[r]), t48[r]));
						if !any(&t46) { break; }
						let mut t49 = [Z; 8];
						let t50 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r]));
						let t51 = cne_r(x61, t24);
						let t52 = and_r(t46, t51);
						if any(&t52) {
							x62 = sub_r(x19, x18);
							x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))));
							x64 = add_r(x18, x63);
							x65 = cat_w(lo(x64), [Z; 8]);
							x66 = shl64(x65, 3u64 as u32);
							x67 = add64(x17, x66);
							let t53 = add64(x67, splat64(8u64));
							let t54 = add64(x0, t53);
							x68 = lda_u32(t54, t52);
							let t55 = cle_r(x68, x6);
							x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t55[r]));
							x70 = add_r(x64, t21);
							let t56 = cne_r(x69, t24);
							let mut t57 = [Z; 8];
							let t58 = and_r(t52, t56);
							let t59 = bic_r(t52, t56);
							{
								t57 = bsl_r(t58, x70, t57);
							}
							{
								t57 = bsl_r(t59, x18, t57);
							}
							x71 = t57;
							let t60 = cne_r(x69, t24);
							let mut t61 = [Z; 8];
							let t62 = and_r(t52, t60);
							let t63 = bic_r(t52, t60);
							{
								t61 = bsl_r(t62, x19, t61);
							}
							{
								t61 = bsl_r(t63, x64, t61);
							}
							x72 = t61;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t52, x73, x18);
							x19 = bsl_r(t52, x74, x19);
							t49 = orr_r(t49, t52);
						}
						let t64 = bic_r(t46, t51);
						if any(&t64) {
							x75 = x18;
							x20 = bsl_r(t64, x75, x20);
							t47 = orr_r(t47, t64);
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, 3u64 as u32);
					x78 = add64(x17, x77);
					let t65 = add64(x78, splat64(4u64));
					let t66 = add64(x0, t65);
					x79 = lda_u32(t66, t44);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, 32u64 as u32);
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = bsl_w(t44, x83, x16);
				}
				x84 = x16;
				x15 = bsl_w(t39, x84, x15);
			}
			x85 = x15;
			x11 = bsl_w(t32, x85, x11);
		}
		let t67 = bic_r(t27, t31);
		if any(&t67) {
			let t68 = add64(x0, x10);
			x86 = lda_u64(t68, t67);
			x87 = x86;
			x11 = bsl_w(t67, x87, x11);
		}
		x88 = x11;
		x9 = bsl_w(t27, x88, x9);
	}
	res = x9;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn i8c4512e14c811b93(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x4, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i8874ab52f845d036(l, lid0, live, x0, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = [Z; 16];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = sub64(x1, splat64(1u64));
		let t6: [uint32x4_t; 16];
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[32 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i7e7903407f1c4641(l, lid0, splat(u32::MAX), x0, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i7e7903407f1c4641(l, lid0, t3, x0, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i7e7903407f1c4641(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = i16f7d3ff32201b3a(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = [Z; 8];
		let t16 = cne_r(t14, t15);
		let t17 = splat(4294967295u32);
		let t18 = cne_r(x8, t17);
		let t19 = and_r(t16, t18);
		t13 = and_r(t13, t19);
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t20 = t13;
		loop {
			let t21 = splat(x9);
			let t22 = clt_r(t21, x8);
			t20 = and_r(t20, t22);
			if !any(&t20) { break; }
			let t23 = ge64(x4, x5);
			let t24 = add64(splat64(x3), x4);
			let t25 = cat_w(t20, t20);
			let t26 = and_r(t24, t25);
			let t27 = add64(splat64(a1 as usize as u64), t26);
			let t28 = lda_u8(t27, t20);
			let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32))));
			let t30 = splat(255u32);
			let t31 = and_r(t29, t30);
			let t32 = cne_r(t28, t31);
			let t33 = orr_r(t23, t32);
			let t34 = and_r(t20, t33);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = bic_r(live, t34);
			}
			let t36 = and_r(t20, live);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = add64(x4, splat64(1u64));
			let t39 = x4;
			x4 = bsl_w(t36, t38, x4);
			t20 = and_r(t20, live);
		}
		t13 = and_r(t13, live);
	}
	if any(&live) {
		let t40 = [Z; 8];
		let t41 = ceq_r(x8, t40);
		let t42 = eq64(x4, x5);
		let t43 = and_r(t41, t42);
		res = bsl_r(live, t43, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_find`.
pub(super) unsafe fn i8c9ea2d01bbb3867(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = ie69b0dc669609778(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = iabc9d291156ba946(l, lid0, live, x0);
	let t3 = i3d43abe672737eb5(l, lid0, live, x1, x2, x3);
	let t4 = splat(1u32);
	let t5 = sub_r(x4, t4);
	x6 = and_r(t3, t5);
	't6: loop {
		if !true { break; }
		let t7 = splat(4u32);
		let t8 = mul_r(t7, x6);
		let t9 = add_r(x5, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		x7 = lda_u32(t11, live);
		let t12 = ceq_r(x7, t0);
		let t13 = and_r(t12, live);
		if any(&t13) {
			res = splat(4294967295u32);
			return res;
		}
		let t14 = ic09dd231b961a85e(l, lid0, live, x0, x7, x1, x2, x3);
		let t15 = and_r(t14, live);
		if any(&t15) {
			res = x7;
			return res;
		}
		let t16 = add_r(x6, t4);
		let t17 = sub_r(x4, t4);
		x6 = and_r(t16, t17);
	}
	res
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn i8d2ff15f0d52b70f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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

/// `merge_xpasses_more`.
pub(super) unsafe fn i8d382bc7c714ad09(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i964d78b74afbd34f(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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
	let t12 = and_r(t11, live);
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = ie56fccb7fd9ac568(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = i5ce88742d7990184(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = iab5d927c3ba020ce(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = ib0396d47fde2d2b9(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = mul_r(t21, t22);
	let t24 = splat(32u32);
	x10 = i5ce88742d7990184(l, lid0, live, t18, t24, t23);
	res = orr_r(x9, x10);
	return res;
}

/// `src_of`.
pub(super) unsafe fn i8d9c649eff7b3de5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [[Z; 8]; 2];
	let [mut x4_8, mut x4_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = i3aa3db96d2048988(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = add64(x4_8, splat64(344u64));
		let t4: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = ifa3eab0b62a7b586(l, lid0, live, x4_8);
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
	let t13 = i3aa3db96d2048988(l, lid0, live, t11, t12);
	x4_16 = add64(t13, splat64(424u64));
	let t14 = addrs_w(x4_16, live);
	x4_36 = [Z; 8];
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = if51009644a07d42b(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = sub_r(t19, t21);
		let t23 = ie83f27ef10b31955(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = add_r(t22, t23);
		x4_36 = add_r(x4_36, t24);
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

/// `ukl_stc_u32`.
pub(super) unsafe fn i8de11a3731a0650b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = splat(3u32);
	let t4 = and_r(t2, t3);
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[r]));
	let t8 = and_r(live, t7);
	{
		let t9: [uint32x4_t; 8] = lo(x2);
		let t10 = add64(x0, x1);
		sta_u32(t10, t8, t9);
	}
	let t11 = bic_r(live, t7);
	{
		i1d9c2e922cd5a70c(l, lid0, t11, x0, x1, x2, 32u32);
	}
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i8dedf607697855fa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = ieff43c33fdf05b36(l, lid0, live, x0, x1, x2);
	let t1 = if51009644a07d42b(l, lid0, live, x0, t0);
	res = i9b2dadaa0b5c03e6(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn i8e42206bed4a0f81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x5: [[uint32x4_t; 8]; 4] = [[Z; 8]; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	x2 = ie69b0dc669609778(l, lid0, live, x0);
	x3 = iabc9d291156ba946(l, lid0, live, x0);
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x4 = lda_u32(t3, live);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t4 = ic19a212d43423c5f(l, lid0, live, x0, x1, x6);
		let t5 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		x5[t5] = bsl_r(live, t4, x5[t5]);
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t7: [uint32x4_t; 8] = lo(x1);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	let t9 = lda_u32(t8, live);
	let t10 = ia1c18f029e3ae7b3(l, lid0, live, t9, x4, &mut x5);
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

/// `replace_rows_replace_items_n`.
#[inline]
pub(super) unsafe fn i8e7fe2974c3147a1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_pscan`.
pub(super) unsafe fn i8f2a724ff48d2cd5(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [[Z; 8]; 5];
	let mut live = splat(u32::MAX);
	x6 = ie56fccb7fd9ac568(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = [Z; 8];
	x7 = t0;
	x8 = 0u32;
	loop {
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !any(&t2) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t10, 64);
			let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t13 = add_r(t11, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(t9, cat_w(t14, [Z; 8]));
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = if3c3d359972b271b(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = and_r(t19, t20);
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
				let t27 = add_r(x7, x11_0);
				let t28 = splat(4u32);
				let t29 = mul_r(t28, t27);
				let t30 = add_r(t26, t29);
				let t31: [uint32x4_t; 8] = lo(t30);
				let t32 = add64(t24, cat_w(t31, [Z; 8]));
				sta_u32(t32, t21, t3);
			}
			let t33 = add_r(x7, x11_0);
			let t34 = add_r(t33, x10);
			let t35 = splat(1u32);
			let t36 = sub_r(t34, t35);
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 64);
			let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t43 = add_r(t41, t42);
			let t44: [uint32x4_t; 8] = lo(t43);
			let t45 = add64(t39, cat_w(t44, [Z; 8]));
			sta_u32(t45, t19, t36);
		}
		x7 = add_r(x7, x11_4);
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		let t46 = iota(x2);
		let t47 = cne_r(t46, t0);
		let t48 = and_r(live, t47);
		{
			live = bic_r(live, t48);
		}
		if any(&live) {
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = ix_on(live, t49);
			let t53 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t52, 64);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, x7);
			let t56 = add_r(t53, t55);
			let t57: [uint32x4_t; 8] = lo(t56);
			let t58 = add64(t51, cat_w(t57, [Z; 8]));
			sta_u32(t58, live, x6);
			let t59 = ix_on(live, t49);
			let t60 = ld_u64(x0b as *const u8, t59, 64);
			let t61 = add64(t60, splat64(20u64));
			sta_u32(t61, live, x7);
			let t62 = i73c98f8400ee4390(l, lid0, live, x1);
			let t63 = i938854903502705d(l, lid0, live, x1, arg5, 1u32, t62, x7);
		}
	}
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i8f2b249b5b92c015(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i458ea745e9da6033(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i2ec1f4d2e0dc22da(l, lid0, live, x0, &mut (*x1), x2);
	res = add_r(t0, t1);
	return res;
}

/// `intern_hash_items_n`.
#[inline]
pub(super) unsafe fn i8f8e3181703f287f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = id3009ad437822de7(l, lid0, live, t0, t1);
	res = i6519470a6d5c511b(l, lid0, live, t2);
	return res;
}

/// `by_cols`.
pub(super) unsafe fn i8fa81179106755b5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t2, 128);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u32(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t6, 128);
		x4 = i6647f3e844f1f1f6(l, lid0, t0, x0b, x0i, x1, t7);
		let t8 = ix_on(t0, t1);
		let t9 = ld_u32(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 128);
		x5 = i6647f3e844f1f1f6(l, lid0, t0, x0b, x0i, x2, t9);
		let t10 = ne64(x4, x5);
		let t11 = and_r(t0, t10);
		{
			let t12 = lt64s(x4, x5);
			res = bsl_r(t11, t12, res);
			live = bic_r(live, t11);
		}
		let t13 = and_r(t0, live);
		let t14 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t15 = clt_r(x1, x2);
		res = bsl_r(live, t15, res);
		live = bic_r(live, live);
	}
	res
}

/// `side_b`.
pub(super) unsafe fn i900574f307650291(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8) -> [u8; 8] {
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

/// `merge_passes_more`.
pub(super) unsafe fn i9018dbf9caa48633(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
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
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = i5ce88742d7990184(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i9071cb062d255d5f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `sk_sign`.
pub(super) unsafe fn i9092aa9702d85240(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = and_r(lo(x0), t0);
	let t2 = eq64(cat_w(t1, [Z; 8]), splat64(0u64));
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(1i32 as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat((-1i32) as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn i90af2b5fdd1267d1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26 = [[0u8; 24]; 32];
	let mut x27 = [[0u8; 24]; 32];
	let mut x28 = [[0u8; 24]; 32];
	let mut x34 = [[0u8; 64]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x35: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x29, mut x30, mut x33, mut x31_0, mut x31_4] = [[Z; 8]; 9];
	let [mut x16, mut x17, mut x18, mut x22, mut x23, mut x32] = [[Z; 16]; 6];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = id3009ad437822de7(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = id3009ad437822de7(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x18, splat(u32::MAX));
	x19 = x15_0 as u32;
	x20 = t0;
	x21 = ifa3eab0b62a7b586(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t25 = splat64(0u64);
	x23 = t25;
	x24 = 0u32;
	loop {
		let t26 = splat(x24);
		let t27 = clt_r(t26, x21);
		if !any(&t27) { break; }
		x25 = x9.wrapping_add(x24);
		let t28 = iota(x25);
		let t29 = clt_r(t28, x21);
		let mut t30: [uint32x4_t; 8] = t29;
		if any(&t29) {
			let t31 = i7bdfe0ba808e2787(l, lid0, t29, x16, t28);
			let t32 = splat(0i32 as u32);
			let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t32[r])));
			t30 = bsl_r(t29, t33, t30);
		}
		x29 = t30;
		x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x29) {
			let t34 = id571fa25592a09bb(l, lid0, x29, arg0, x19, x16, t28, x15_12, x26.as_mut_ptr() as *const u8, 0u32);
			x30 = bsl_r(x29, t34, x30);
			let t35 = id571fa25592a09bb(l, lid0, x29, arg0, x19, x16, t28, x15_16, x27.as_mut_ptr() as *const u8, 0u32);
			let t36 = and_r(t35, x30);
			x30 = bsl_r(x29, t36, x30);
			let t37 = id571fa25592a09bb(l, lid0, x29, arg0, x19, x16, t28, x15_20, x28.as_mut_ptr() as *const u8, 0u32);
			let t38 = and_r(t37, x30);
			x30 = bsl_r(x29, t38, x30);
		}
		let mut t39 = [Z; 8];
		let t40 = mvn_r(x30);
		{
			let t41 = splat(1u32);
			t39 = bsl_r(x30, t41, t39);
		}
		{
			t39 = bsl_r(t40, t0, t39);
		}
		let t42 = if3c3d359972b271b(l, lid0, splat(u32::MAX), t39, x9, x10, arg8);
		let t43 = iota(0u32);
		x31_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t43, 8);
		x31_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t43, 8);
		let t44 = mvn_r(x30);
		let t45 = and_r(x29, t44);
		let mut t46 = [Z; 16];
		let t47 = mvn_r(t45);
		{
			let t48 = cat_w(lo(t28), [Z; 8]);
			t46 = bsl_w(t45, t48, t46);
		}
		{
			let t49 = splat64(9223372036854775807u64);
			t46 = bsl_w(t47, t49, t46);
		}
		x32 = i63385846c05ae678(l, lid0, 1u32, t46, x9, x10, arg8);
		let t50 = lt64(x32, x22);
		let mut t51 = [Z; 16];
		let t52 = mvn_r(t50);
		{
			t51 = bsl_w(t50, x32, t51);
		}
		{
			t51 = bsl_w(t52, x22, t51);
		}
		x22 = t51;
		let mut t53 = [Z; 16];
		let t54 = mvn_r(x30);
		if any(&x30) {
			let t55 = ix_on(x30, t43);
			let t56 = ld_u64((x28.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t55, 24);
			let t57 = splat(8u32);
			let (mut t58xl, mut t58xh, mut t58yl, mut t58yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
			vst1q_u32(t58xl.as_mut_ptr().add(0), t56[0]); vst1q_u32(t58xh.as_mut_ptr().add(0), t56[8]); vst1q_u32(t58yl.as_mut_ptr().add(0), t57[0]); vst1q_u32(t58yh.as_mut_ptr().add(0), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(4), t56[1]); vst1q_u32(t58xh.as_mut_ptr().add(4), t56[9]); vst1q_u32(t58yl.as_mut_ptr().add(4), t57[1]); vst1q_u32(t58yh.as_mut_ptr().add(4), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(8), t56[2]); vst1q_u32(t58xh.as_mut_ptr().add(8), t56[10]); vst1q_u32(t58yl.as_mut_ptr().add(8), t57[2]); vst1q_u32(t58yh.as_mut_ptr().add(8), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(12), t56[3]); vst1q_u32(t58xh.as_mut_ptr().add(12), t56[11]); vst1q_u32(t58yl.as_mut_ptr().add(12), t57[3]); vst1q_u32(t58yh.as_mut_ptr().add(12), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(16), t56[4]); vst1q_u32(t58xh.as_mut_ptr().add(16), t56[12]); vst1q_u32(t58yl.as_mut_ptr().add(16), t57[4]); vst1q_u32(t58yh.as_mut_ptr().add(16), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(20), t56[5]); vst1q_u32(t58xh.as_mut_ptr().add(20), t56[13]); vst1q_u32(t58yl.as_mut_ptr().add(20), t57[5]); vst1q_u32(t58yh.as_mut_ptr().add(20), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(24), t56[6]); vst1q_u32(t58xh.as_mut_ptr().add(24), t56[14]); vst1q_u32(t58yl.as_mut_ptr().add(24), t57[6]); vst1q_u32(t58yh.as_mut_ptr().add(24), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(28), t56[7]); vst1q_u32(t58xh.as_mut_ptr().add(28), t56[15]); vst1q_u32(t58yl.as_mut_ptr().add(28), t57[7]); vst1q_u32(t58yh.as_mut_ptr().add(28), Z);
			for j in 0..32 { let q = (((t58xh[j] as u64) << 32 | t58xl[j] as u64) as u64).checked_div(((t58yh[j] as u64) << 32 | t58yl[j] as u64) as u64).unwrap_or(0) as u64; t58xl[j] = q as u32; t58xh[j] = (q >> 32) as u32; }
			let t59: [uint32x4_t; 8] = [vld1q_u32(t58xl.as_ptr().add(0)), vld1q_u32(t58xl.as_ptr().add(4)), vld1q_u32(t58xl.as_ptr().add(8)), vld1q_u32(t58xl.as_ptr().add(12)), vld1q_u32(t58xl.as_ptr().add(16)), vld1q_u32(t58xl.as_ptr().add(20)), vld1q_u32(t58xl.as_ptr().add(24)), vld1q_u32(t58xl.as_ptr().add(28))];
			let t60: [uint32x4_t; 8] = [vld1q_u32(t58xh.as_ptr().add(0)), vld1q_u32(t58xh.as_ptr().add(4)), vld1q_u32(t58xh.as_ptr().add(8)), vld1q_u32(t58xh.as_ptr().add(12)), vld1q_u32(t58xh.as_ptr().add(16)), vld1q_u32(t58xh.as_ptr().add(20)), vld1q_u32(t58xh.as_ptr().add(24)), vld1q_u32(t58xh.as_ptr().add(28))];
			let t61 = cat_w(t59, t60);
			t53 = bsl_w(x30, t61, t53);
		}
		{
			t53 = bsl_w(t54, t25, t53);
		}
		let t62 = i63385846c05ae678(l, lid0, 0u32, t53, x9, x10, arg8);
		x23 = add64(x23, t62);
		if any(&x30) {
			x33 = add_r(x20, x31_0);
			let t63 = words8(x30);
			for j in 0..32 { if t63[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t64 = splat(x15_8);
			let t65 = i6f2b3e0d80838e58(l, lid0, x30, x16, t28, t64);
			let t66 = words8(t43);
			stj_u64(x30, t65, |j| ((x34.as_mut_ptr() as *const u8) as *mut u8).add(t66[j] as usize * 64));
			let t67 = ix_on(x30, t43);
			let t68 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t67, 24);
			let t69 = cat_w(lo(t68), [Z; 8]);
			let t70 = words8(t43);
			stj_u64(x30, t69, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t70[j] as usize * 64));
			let t71 = ix_on(x30, t43);
			let t72 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t71, 24);
			let t73 = cat_w(lo(t72), [Z; 8]);
			let t74 = words8(t43);
			stj_u64(x30, t73, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t74[j] as usize * 64));
			let t75 = ix_on(x30, t43);
			let t76 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t75, 24);
			let t77 = cat_w(lo(t76), [Z; 8]);
			let t78 = words8(t43);
			stj_u64(x30, t77, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t78[j] as usize * 64));
			let t79 = ix_on(x30, t43);
			let t80 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t79, 24);
			let t81 = words8(t43);
			stj_u64(x30, t80, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t81[j] as usize * 64));
			let t82 = ix_on(x30, t43);
			let t83 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t82, 24);
			let t84 = words8(t43);
			stj_u64(x30, t83, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t84[j] as usize * 64));
			let t85 = ix_on(x30, t43);
			let t86 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t85, 24);
			let t87 = words8(t43);
			stj_u64(x30, t86, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t87[j] as usize * 64));
			let t88 = ix_on(x30, t43);
			let t89 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t88, 24);
			let t90 = words8(t43);
			stj_u64(x30, t89, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t90[j] as usize * 64));
			x35 = 0u32;
			loop {
				if !(x35 < 8u32) { break; }
				let t91 = ix_on(x30, t43);
				let t92 = ld_u64((x34.as_mut_ptr() as *const u8).wrapping_add((x35 as u64).wrapping_mul(8u64) as usize) as *const u8, t91, 64);
				let t93 = splat(8u32);
				let t94 = mul_r(t93, x33);
				let t95 = splat(x35);
				let t96 = add_r(t94, t95);
				let t97 = mul_r(t93, t96);
				let t98 = splat(352u32);
				let t99 = add_r(t98, t97);
				let t100: [uint32x4_t; 8] = lo(t99);
				let t101 = add64(x17, cat_w(t100, [Z; 8]));
				sta_u64(t101, x30, t92);
				let t102 = x35;
				x35 = x35.wrapping_add(1u32);
			}
			let t103 = splat(3u32);
			let t104 = mul_r(t103, x33);
			let t105 = ix_on(x30, t43);
			let t106 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t105, 24);
			let t107: [uint32x4_t; 8] = lo(t106);
			let t108 = shl64(cat_w(t107, [Z; 8]), 32u64 as u32);
			let t109 = ix_on(x30, t43);
			let t110 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t109, 24);
			let t111 = orr_r(t108, t110);
			i05a361ffd1de3e45(l, lid0, x30, x18, t104, t111);
			let t112 = mul_r(t103, x33);
			let t113 = splat(1u32);
			let t114 = add_r(t112, t113);
			let t115 = ix_on(x30, t43);
			let t116 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t115, 24);
			let t117: [uint32x4_t; 8] = lo(t116);
			let t118 = shl64(cat_w(t117, [Z; 8]), 32u64 as u32);
			let t119 = ix_on(x30, t43);
			let t120 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t119, 24);
			let t121 = orr_r(t118, t120);
			i05a361ffd1de3e45(l, lid0, x30, x18, t114, t121);
			let t122 = mul_r(t103, x33);
			let t123 = splat(2u32);
			let t124 = add_r(t122, t123);
			let t125 = ix_on(x30, t43);
			let t126 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t125, 24);
			let t127: [uint32x4_t; 8] = lo(t126);
			let t128 = shl64(cat_w(t127, [Z; 8]), 32u64 as u32);
			let t129 = orr_r(t128, splat64(320u64));
			i05a361ffd1de3e45(l, lid0, x30, x18, t124, t129);
		}
		x20 = add_r(x20, x31_4);
		x24 = x24.wrapping_add(x10);
	}
	i9d37f44b9858e842(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		let t130 = iota(x9);
		let t131 = cne_r(t130, t0);
		let t132 = and_r(live, t131);
		{
			live = bic_r(live, t132);
		}
		if any(&live) {
			let t133 = ne64(x22, splat64(9223372036854775807u64));
			let t134 = add64(x17, splat64(336u64));
			let t135: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
			let t136 = ldj_u64(|j| (t135[j] as *const u8) as *const u8);
			let t137 = eq64(t136, splat64((9223372036854775808u64 as i64) as u64));
			let t138 = and_r(t133, t137);
			let t139 = and_r(live, t138);
			{
				let t140: [uint32x4_t; 8] = lo(x22);
				let t141 = splat(x15_8);
				let t142 = i6f2b3e0d80838e58(l, lid0, t139, x16, t140, t141);
				let t143 = add64(x17, splat64(336u64));
				let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
				sta_u64(t143, t139, t142);
			}
			i28a2ce65e3a05fca(l, lid0, live, x17, x20);
			let t145 = add64(x17, splat64(344u64));
			let t146: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t145, live, x23);
			let t147 = splat(3u32);
			let t148 = mul_r(t147, x20);
			let t149 = i575e285c424e274f(l, lid0, live, x18, t148);
		}
	}
}

/// `rr_next`.
pub(super) unsafe fn i90b4a5babc74de4c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = i7834e10f93c4d2b3(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = i7834e10f93c4d2b3(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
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

/// `named_row`.
pub(super) unsafe fn i910774aefa2a42a3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [[0u8; 12]; 32];
	let mut x7: [[uint32x4_t; 16]; 4] = [[Z; 16]; 4];
	let mut x9: [[uint32x4_t; 8]; 6] = [[Z; 8]; 6];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
	let t1 = splat(a0);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 12));
	let t4 = splat(a1);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 12));
	let t6 = splat(a2);
	let t7 = words8(t2);
	stj_u32(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 12));
	x5 = [Z; 8];
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t8 = ix_on(live, t2);
			let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 12);
			let t10 = splat(x8);
			let t11 = add_r(t9, t10);
			let t12 = splat64(arg0 as usize as u64);
			let t13 = splat(a3 as u32);
			let t14 = i2e3aab8968491d91(l, lid0, live, t12, t13, x2, t11);
			let t15 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t15] = bsl_w(live, t14, x7[t15]);
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = a4 as u32;
		let t18 = i7472e2d34b728c1c(l, lid0, live, arg0, t17, &mut x7, &mut x9);
		let t19 = and_r(live, t18);
		{
			let t20 = splat(1u32.wrapping_shl(x6 as u32));
			let t21 = orr_r(x5, t20);
			x5 = bsl_r(t19, t21, x5);
			let t22 = iota(x3i);
			let t23 = words8(t22);
			stj_u32(t19, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t23[j] as usize * 12));
		}
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_number`.
pub(super) unsafe fn i914e9eaac224753b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i68e6939da381c09b(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i47c4344b049cea92(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11 = clt_r(x4, x3_12);
		let t12: [uint32x4_t; 8] = lo(x4);
		let t13 = add64(x3_0, cat_w(t12, [Z; 8]));
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16 = ceq_r(t14, t15);
		x5 = and_r(t11, t16);
		let t17 = clt_r(x4, x3_12);
		let t18: [uint32x4_t; 8] = lo(x4);
		let t19 = add64(x3_0, cat_w(t18, [Z; 8]));
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: [uint32x4_t; 8] = lo(x4);
		let t23 = add64(x3_0, cat_w(t22, [Z; 8]));
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26 = ceq_r(t24, t25);
		let t27 = orr_r(t21, t26);
		let t28 = and_r(t17, t27);
		let t29 = and_r(live, t28);
		{
			let t30 = x4;
			x4 = sub_r(x4, t29);
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = and_r(live, t31);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = bic_r(live, t32);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = [Z; 16];
			let t35 = and_r(live, x5);
			let t36 = bic_r(live, x5);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = bsl_w(t35, t37, t34);
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = bsl_w(t36, t38, t34);
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40 = clt_r(x4, x3_12);
				t39 = and_r(t39, t40);
				if !any(&t39) { break; }
				let t41: [uint32x4_t; 8] = lo(x4);
				let t42 = add64(x3_0, cat_w(t41, [Z; 8]));
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = sub_r(t43, t44);
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: [uint32x4_t; 8] = lo(x8);
				let t48 = sub64(x7, cat_w(t47, [Z; 8]));
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[8]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(4), t48[1]); vst1q_u32(t50xh.as_mut_ptr().add(4), t48[9]); vst1q_u32(t50yl.as_mut_ptr().add(4), t49[1]); vst1q_u32(t50yh.as_mut_ptr().add(4), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(8), t48[2]); vst1q_u32(t50xh.as_mut_ptr().add(8), t48[10]); vst1q_u32(t50yl.as_mut_ptr().add(8), t49[2]); vst1q_u32(t50yh.as_mut_ptr().add(8), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(12), t48[3]); vst1q_u32(t50xh.as_mut_ptr().add(12), t48[11]); vst1q_u32(t50yl.as_mut_ptr().add(12), t49[3]); vst1q_u32(t50yh.as_mut_ptr().add(12), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(16), t48[4]); vst1q_u32(t50xh.as_mut_ptr().add(16), t48[12]); vst1q_u32(t50yl.as_mut_ptr().add(16), t49[4]); vst1q_u32(t50yh.as_mut_ptr().add(16), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(20), t48[5]); vst1q_u32(t50xh.as_mut_ptr().add(20), t48[13]); vst1q_u32(t50yl.as_mut_ptr().add(20), t49[5]); vst1q_u32(t50yh.as_mut_ptr().add(20), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(24), t48[6]); vst1q_u32(t50xh.as_mut_ptr().add(24), t48[14]); vst1q_u32(t50yl.as_mut_ptr().add(24), t49[6]); vst1q_u32(t50yh.as_mut_ptr().add(24), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(28), t48[7]); vst1q_u32(t50xh.as_mut_ptr().add(28), t48[15]); vst1q_u32(t50yl.as_mut_ptr().add(28), t49[7]); vst1q_u32(t50yh.as_mut_ptr().add(28), Z);
				for j in 0..32 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: [uint32x4_t; 8] = [vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4)), vld1q_u32(t50xl.as_ptr().add(8)), vld1q_u32(t50xl.as_ptr().add(12)), vld1q_u32(t50xl.as_ptr().add(16)), vld1q_u32(t50xl.as_ptr().add(20)), vld1q_u32(t50xl.as_ptr().add(24)), vld1q_u32(t50xl.as_ptr().add(28))];
				let t52: [uint32x4_t; 8] = [vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4)), vld1q_u32(t50xh.as_ptr().add(8)), vld1q_u32(t50xh.as_ptr().add(12)), vld1q_u32(t50xh.as_ptr().add(16)), vld1q_u32(t50xh.as_ptr().add(20)), vld1q_u32(t50xh.as_ptr().add(24)), vld1q_u32(t50xh.as_ptr().add(28))];
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = orr_r(t46, t54);
				let t56 = and_r(t39, t55);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = bic_r(live, t56);
				}
				let t58 = and_r(t39, live);
				if any(&t58) {
					let t59 = mul64(x6, splat64(10u64));
					let t60: [uint32x4_t; 8] = lo(x8);
					let t61 = add64(t59, cat_w(t60, [Z; 8]));
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = and_r(t39, live);
				let t63 = splat(1u32);
				let t64 = add_r(x4, t63);
				let t65 = x4;
				x4 = t64;
				t39 = and_r(t39, live);
			}
			if any(&live) {
				let mut t66 = [Z; 16];
				let t67 = and_r(live, x5);
				let t68 = bic_r(live, x5);
				{
					let t69 = sub64(splat64(0u64), x6);
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `ord_of`.
pub(super) unsafe fn i918684c39de6c31a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 32] {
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
	x4 = id3009ad437822de7(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i0b071a6115a4409a(l, lid0, live, t3, t4);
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
	let t16 = i3002c0f474a1d46f(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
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

/// `k0_text`.
#[inline]
pub(super) unsafe fn i91ae04d7c2069ed5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = id04f458bfe6d6a03(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), [Z; 8]);
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i91c8488295204861(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
	let t1 = i0df7a8b996293ad9(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = if3baf779d656b2d7(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = if3d55957e08392f8(l, lid0, live, x0, x1, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = and_r(live, t5);
	{
		res = bsl_r(t6, x3, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t7 = i76d95dca4fb6437a(l, lid0, live, x0, x1, 0u32, x2);
		x5 = lo(t7);
		let t8 = sub_r(x3, x4);
		let t9 = if3d55957e08392f8(l, lid0, live, x0, x1, 80u32);
		let t10 = mul_r(t8, t9);
		let t11 = add_r(x4, t10);
		let t12 = add_r(t11, x5);
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

