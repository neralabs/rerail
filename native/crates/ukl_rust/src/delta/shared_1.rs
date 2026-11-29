//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_part`.
#[inline(never)]
pub(super) unsafe fn i008bec3754dedade(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 64);
	x2 = i37fe9192d745a96a(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 64);
	x3 = ic9090804ad4f297b(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		// Lanes part: each its own rounds.
		let t6 = clt_r(x2, x3);
		t5 = and_r(t5, t6);
		if !(any(&t5)) { break; }
		let t7 = add_r(x2, x3);
		x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1)));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 64);
		let t10 = [Z; 8];
		let t11 = i29bf871469ed5a6c(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = and_r(t5, t12);
		{
			let t14 = splat(1u32);
			let t15 = add_r(x5, t14);
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = bic_r(t5, t12);
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = and_r(live, t17);
	let mut t19: [uint32x4_t; 8] = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t20, 64);
		let t22 = [Z; 8];
		let t23 = i29bf871469ed5a6c(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = [Z; 8];
	let t26 = and_r(live, t19);
	let t27 = bic_r(live, t19);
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

/// `consolidate_pscan_inner`.
#[inline(never)]
pub(super) unsafe fn i00e45e817cf1770e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i6a028b45a56b99f1(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((1i32) != 0));
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t22 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(((arg0) as usize as u64));
	let t27 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t30 = ia870210322eed996(l, lid0, splat(u32::MAX), (t16.as_ptr() as *const u8), 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t22.as_ptr() as *const u8), 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t28, t29, t33);
	ib65a609eac2f1a1b(l, lid0, (t22.as_ptr() as *const u8), 0u32, x17, x9, x10, arg8, arg5);
	i24d8d2a330e005be(l, lid0, (t22.as_ptr() as *const u8), 0u32, (t34.as_ptr() as *const u8), 0u32, x9, x10, arg8_x7);
}

/// `delta_wide`.
#[inline(always)]
pub(super) unsafe fn i00ea10e7fafad117(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = arg5.wrapping_add(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize).wrapping_add(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64) as usize);
	return res;
}

/// `rr_sym_at`.
#[inline(never)]
pub(super) unsafe fn i02002c7a33a06b8c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64((*x0)[2], splat64(344u64));
	let t1 = lda_u32(t0, live);
	let t2 = add64((*x0)[2], splat64(348u64));
	let t3 = lda_u32(t2, live);
	let t4 = add_r(t1, t3);
	let t5 = splat(7u32);
	let t6 = add_r(t4, t5);
	let t7 = splat(!(7u32));
	let t8 = and_r(t6, t7);
	let t9 = splat(488u32);
	let t10 = add_r(t9, t8);
	let t11 = splat(8u32);
	let t12 = mul_r(t11, x1);
	let t13 = add_r(t10, t12);
	res = cat_w(lo(t13), [Z; 8]);
	return res;
}

/// `consolidate_places_items_inner`.
#[inline(never)]
pub(super) unsafe fn i0281352d8ca3cc2c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i634ca4ef0c061df7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `part_of`.
#[inline(never)]
pub(super) unsafe fn i02d40f6c9d289294(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(4u64));
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(((0i64) as u64));
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = mul_r(t15, x2);
		let t17 = add_r(t14, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(t12, cat_w(t18, [Z; 8]));
		let t20 = lda_u32(t19, t8);
		let t21 = i487454d9e1f883d4(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `bi_kept`.
#[inline(never)]
pub(super) unsafe fn i02e133f337202bc4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat(a0);
	let t2 = i17e22a8f5e1d9a31(l, lid0, live, t0, t1, x2);
	let t3 = and_r(live, t2);
	let mut t4: [uint32x4_t; 8] = t2;
	if any(&t3) {
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = splat(a1);
		let t7 = i17e22a8f5e1d9a31(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `k0_text`.
#[inline(always)]
pub(super) unsafe fn i039c6aea1a4f3fb1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i052f74b3d7a04755(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), [Z; 8]);
	return res;
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i03e3f4a7294fd5e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 56);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t14[r]));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = orr_r(t15, t17);
		let t19 = and_r(live, t18);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = [Z; 8];
			let t23 = and_r(t19, t21);
			let t24 = bic_r(t19, t21);
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = [Z; 8];
				let t28 = and_r(t24, t26);
				let t29 = bic_r(t24, t26);
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = [Z; 8];
					let t34 = and_r(t29, t32);
					let t35 = bic_r(t29, t32);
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
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				// Lanes part: each its own rounds.
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !(any(&t38)) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t48 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t49: [uint32x4_t; 8] = lo(t47);
				let t50 = add64(t46, cat_w(t49, [Z; 8]));
				let t51 = lda_u8(t50, t38);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t53 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t52);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t54 = and_r(t38, live);
				let t55 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = bic_r(live, t19);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i6f2a6b6b49b16ad8(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t64 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t65: [uint32x4_t; 8] = lo(t63);
				let t66 = add64(t62, cat_w(t65, [Z; 8]));
				x6 = lda_u8(t66, live);
				let t67 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r]));
				let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r]));
				let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r]));
				let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r]));
				let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r]));
				let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r]));
				let t74 = t73;
				't75: {
					let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z)));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i6f2a6b6b49b16ad8(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = bic_r(live, t76);
					}
					let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1))));
					if any(&t79) {
						let t80 = i6f2a6b6b49b16ad8(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = bic_r(live, t79);
					}
					let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i6f2a6b6b49b16ad8(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = bic_r(live, t81);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i6f2a6b6b49b16ad8(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i6f2a6b6b49b16ad8(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = bic_r(live, t87);
					}
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5))));
					if any(&t90) {
						let t91 = ia5233aac5df961ab(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = [Z; 8];
						let t95 = and_r(t90, t93);
						let t96 = bic_r(t90, t93);
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i6f2a6b6b49b16ad8(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = bic_r(live, t90);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t100 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t101 = i6f2a6b6b49b16ad8(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = bic_r(live, t98);
					}
				}
			}
		}
	}
	res
}

/// `atoms_word`.
#[inline(never)]
pub(super) unsafe fn i044d2751e96232d5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 16);
	let t5 = add64(t4, splat64(((x1) as u64)));
	let t6 = add64(t2, t5);
	res = lda_u64(t6, live);
	return res;
}

/// `intern_hash_items_n`.
#[inline(always)]
pub(super) unsafe fn i04a633ee02081c79(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	res = ic4ba0ba44d1f314f(l, lid0, live, t2);
	return res;
}

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn i04d8728aa9d62f35(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
	let t3 = i35994010f9e71581(l, lid0, live, x1, x2, x3);
	let t4 = splat(1u32);
	let t5 = sub_r(x4, t4);
	x6 = and_r(t3, t5);
	let mut t6 = live;
	loop {
		// Lanes part: each its own rounds.
		let t7 = splat(if true { u32::MAX } else { 0 });
		t6 = and_r(t6, t7);
		if !(any(&t6)) { break; }
		let t8 = splat(4u32);
		let t9 = mul_r(t8, x6);
		let t10 = add_r(x5, t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = add64(x0, cat_w(t11, [Z; 8]));
		x7 = lda_u32(t12, t6);
		let t13 = ceq_r(x7, t0);
		let t14 = and_r(t13, t6);
		if any(&t14) {
			let t15 = splat(4294967295u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		let t16 = and_r(t6, live);
		if any(&t16) {
			let t17 = ibcffac509b54cdae(l, lid0, t6, x0, x7, x1, x2, x3);
			let t18 = and_r(t17, t6);
			if any(&t18) {
				res = bsl_r(t6, x7, res);
				live = bic_r(live, t6);
			}
		}
		let t19 = and_r(t6, live);
		let t20 = add_r(x6, t4);
		let t21 = sub_r(x4, t4);
		x6 = and_r(t20, t21);
		t6 = and_r(t6, live);
	}
	res
}

/// `rr_kind`.
#[inline(always)]
pub(super) unsafe fn i0517f1dee7f62eee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6d7e42dec22524fa(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = and_r(t0, t1);
	return res;
}

/// `rr_sym_text`.
#[inline(never)]
pub(super) unsafe fn i052f74b3d7a04755(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 200);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64(((x0b) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = ibf22aa903e7bac76(l, lid0, live, t7, x1);
	let t9 = add64(t2, t8);
	res = lda_u32(t9, live);
	return res;
}

/// `phase_ixmarks`.
#[inline(never)]
pub(super) unsafe fn i0571454c590014e1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [[Z; 8]; 8];
	let mut x9 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	x7 = i722b67144445c4a8(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i2d7a9816beac3e5e(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = and_r(live, t7);
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x4);
		let t14 = add_r(x3, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t11, cat_w(t15, [Z; 8]));
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t9);
		let t18 = ld_u64(x1b as *const u8, t17, 40);
		let t19 = ix_on(live, t9);
		let t20 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t19, 40);
		let t21 = splat(8u32);
		let t22 = mul_r(t21, x8);
		let t23 = add_r(t20, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(t18, cat_w(t24, [Z; 8]));
		x9 = lda_u64(t25, live);
		let t26 = splat(32u32);
		let t27 = add_r(x7, t26);
		let t28 = i1983d2922802057f(l, lid0, live, x0, t27, 4u32);
		let t29: [uint32x4_t; 8] = lo(x9);
		let t30 = ix_on(live, t0);
		let t31 = ld_u32((x2b).wrapping_add((196u64) as usize) as *const u8, t30, 200);
		let t32 = splat(1u32);
		let t33 = sub_r(t31, t32);
		let t34 = and_r(t29, t33);
		let t35 = mul_r(t12, t34);
		let t36 = add_r(t28, t35);
		let t37: [uint32x4_t; 8] = lo(t36);
		let t38 = add64(x0, cat_w(t37, [Z; 8]));
		x10 = lda_u32(t38, live);
		let t39 = shr64(x9, ((32u64) as u32));
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = splat(!(1u32));
		x11 = and_r(t40, t41);
		x12 = x6;
		let mut t42 = live;
		let mut t43 = [Z; 8];
		loop {
			// Lanes part: each its own rounds.
			let t44 = cgt_r(x12, x10);
			let t45 = add_r(x12, t21);
			let t46 = cgt_r(t45, x6);
			let t47 = and_r(t44, t46);
			t42 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t42[r], t43[r]), t47[r]));
			if !(any(&t42)) { break; }
			let mut t48 = [Z; 8];
			let t49 = ix_on(t42, t9);
			let t50 = ld_u64(x1b as *const u8, t49, 40);
			let t51 = ix_on(t42, t0);
			let t52 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t51, 200);
			let t53 = mul_r(x5, t52);
			let t54 = add_r(t53, x12);
			let t55 = sub_r(t54, t32);
			let t56 = mul_r(t12, t55);
			let t57 = add_r(x3, t56);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = add64(t50, cat_w(t58, [Z; 8]));
			x13 = lda_u32(t59, t42);
			let t60 = ix_on(t42, t9);
			let t61 = ld_u64(x1b as *const u8, t60, 40);
			let t62 = ix_on(t42, t9);
			let t63 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t62, 40);
			let t64 = mul_r(t21, x13);
			let t65 = add_r(t63, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(t61, cat_w(t66, [Z; 8]));
			let t68 = lda_u64(t67, t42);
			let t69 = shr64(t68, ((32u64) as u32));
			let t70: [uint32x4_t; 8] = lo(t69);
			let t71 = splat(!(1u32));
			let t72 = and_r(t70, t71);
			let t73 = cne_r(t72, x11);
			let t74 = and_r(t42, t73);
			if any(&t74) {
				t48 = orr_r(t48, t74);
			}
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]), t48[r]));
			if any(&t75) {
				let t76 = ix_on(t75, t0);
				let t77 = ld_u32((x2b).wrapping_add((184u64) as usize) as *const u8, t76, 200);
				let t78 = ix_on(t75, t0);
				let t79 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t78, 200);
				let mut t80x = [0u32; 32];
				let mut t80y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t80x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t80y.as_mut_ptr().add(4 * r), t79[r]); }
				for j in 0..32 { t80x[j] = (t80x[j] as u32).checked_rem(t80y[j] as u32).unwrap_or(0) as u32; }
				let t81: [uint32x4_t; 8] = [vld1q_u32(t80x.as_ptr().add(0)), vld1q_u32(t80x.as_ptr().add(4)), vld1q_u32(t80x.as_ptr().add(8)), vld1q_u32(t80x.as_ptr().add(12)), vld1q_u32(t80x.as_ptr().add(16)), vld1q_u32(t80x.as_ptr().add(20)), vld1q_u32(t80x.as_ptr().add(24)), vld1q_u32(t80x.as_ptr().add(28))];
				let t82 = ix_on(t75, t0);
				let t83 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t82, 200);
				let mut t84x = [0u32; 32];
				let mut t84y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t84x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t84y.as_mut_ptr().add(4 * r), t83[r]); }
				for j in 0..32 { t84x[j] = (t84x[j] as u32).checked_rem(t84y[j] as u32).unwrap_or(0) as u32; }
				let t85: [uint32x4_t; 8] = [vld1q_u32(t84x.as_ptr().add(0)), vld1q_u32(t84x.as_ptr().add(4)), vld1q_u32(t84x.as_ptr().add(8)), vld1q_u32(t84x.as_ptr().add(12)), vld1q_u32(t84x.as_ptr().add(16)), vld1q_u32(t84x.as_ptr().add(20)), vld1q_u32(t84x.as_ptr().add(24)), vld1q_u32(t84x.as_ptr().add(28))];
				let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
				let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
				let t88 = cat_w(lo(t86), lo(t87));
				let t89 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t88);
				let t90 = cat_w(lo(t89), hi(t89));
				let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r]));
				let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r]));
				let t93 = cat_w(t91, t92);
				let t94 = add64(t90, t93);
				let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
				let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
				let t97 = cat_w(lo(t95), lo(t96));
				let t98 = add64(splat64((((x2b).wrapping_add((4u64) as usize)) as usize as u64)), t97);
				let t99 = cat_w(lo(t98), hi(t98));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r]));
				let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r]));
				let t102 = cat_w(t100, t101);
				let t103 = add64(t99, t102);
				let t104 = lda_u32(t103, t75);
				let t105 = id2eeee0fca0c589a(l, lid0, t75, x0, t77, t81, t85, t94, t104);
				let t106 = and_r(t75, t105);
				{
					let t107 = splat(48u32);
					let t108 = add_r(x7, t107);
					let t109 = i1983d2922802057f(l, lid0, t106, x0, t108, 4u32);
					let t110 = mul_r(t12, x6);
					let t111 = add_r(t109, t110);
					let t112: [uint32x4_t; 8] = lo(t111);
					let t113 = add64(x0, cat_w(t112, [Z; 8]));
					let t114 = lda_u32(t113, t106);
					let t115 = orr_r(t114, t32);
					sta_u32(t113, t106, t115);
				}
				t43 = orr_r(t43, t75);
			}
			let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]));
			let t117 = x12;
			x12 = add_r(x12, t116);
		}
	}
}

/// `side_b`.
#[inline(never)]
pub(super) unsafe fn i0572970afe3f5df6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (((arg2.wrapping_add(16u64 as usize) as *const u64).read_unaligned()) as u32);
	x1_4 = (((arg2.wrapping_add(24u64 as usize) as *const u64).read_unaligned()) as u32);
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `consolidate_segments_inner`.
#[inline(never)]
pub(super) unsafe fn i0589f57104d73555(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((1i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		i29ad02feeea48eaa(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
	}
}

/// `text_same`.
#[inline(never)]
pub(super) unsafe fn i0648f85f2d14b33b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ib53200c6c133f469(l, lid0, live, x0b, x0i);
	let t1 = ib53200c6c133f469(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = and_r(t2, t3);
		if !(any(&t2)) { break; }
		let t4 = iota(0u32);
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40)));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40)));
		let t7 = cat_w(lo(t5), lo(t6));
		let t8 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t7);
		let t9 = cat_w(lo(t8), hi(t8));
		x4 = ide5ef9266187a733(l, lid0, t2, t9);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x5 = ide5ef9266187a733(l, lid0, t2, t14);
		let t15 = cne_r(x4, x5);
		let t16 = and_r(t2, t15);
		{
			let t17 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t16, t17, res);
			live = bic_r(live, t16);
		}
		let t18 = and_r(t2, live);
		if any(&t18) {
			let t19 = splat(((0i32) as u32));
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t19[r])));
			let t21 = and_r(t18, t20);
			{
				let t22 = splat(((-1i32) as u32));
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

/// `replace_rows_replace_items_n`.
#[inline(always)]
pub(super) unsafe fn i064c35ef319d2115(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_open_items_inner`.
#[inline(never)]
pub(super) unsafe fn i06849e08ed2809b0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = id73eaf83dc76e5ab(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_leaf`.
#[inline(never)]
pub(super) unsafe fn i06a04c27b6371172(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i2fbcb23ccdec153b(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = add64(x0, splat64(8u64));
		let t5 = lda_u64(t4, t2);
		let t6 = add64(x0, splat64(32u64));
		let t7 = i70cef796b79cf454(l, lid0, t2, t5, t6, x1);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `k0_start`.
#[inline(never)]
pub(super) unsafe fn i06a91349470a5fc5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = add64(x0, splat64((((352u32).wrapping_add((4u32).wrapping_mul(x4))) as u64)));
		let t5 = lda_u32(t4, t2);
		t1 = bsl_r(t2, t5, t1);
	}
	if any(&t3) {
		let t6 = i3ca098e3b64bf091(l, lid0, t3, x1);
		let t7 = splat(8u32);
		let t8 = mul_r(t7, x3);
		let t9 = splat(x4);
		let t10 = add_r(t8, t9);
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t10);
		let t13 = add_r(t6, t12);
		let t14: [uint32x4_t; 8] = lo(t13);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = lda_u32(t15, t3);
		t1 = bsl_r(t3, t16, t1);
	}
	res = t1;
	return res;
}

/// `merge_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn i072e2acf4626863c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ibe6ccaea00db1686(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `work_of`.
#[inline(never)]
pub(super) unsafe fn i07cae3d296f5f096(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [[Z; 8]; 14];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = splat(552u32);
	let t1 = i496d2f7bebc13b53(l, lid0, live, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	x2_0 = add64(x0, cat_w(t2, [Z; 8]));
	let t3 = addrs_w(x2_0, live);
	x2_8 = x1;
	let t4 = splat(64u32);
	let t5 = add_r(x1, t4);
	let t6 = splat(1u32);
	let t7 = sub_r(t5, t6);
	x2_12 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6)));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat(4u32);
	let t9 = mul_r(t8, x1);
	let t10 = add_r(x3, t9);
	x3 = i496d2f7bebc13b53(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = mul_r(t8, x1);
	let t12 = add_r(x3, t11);
	x3 = i496d2f7bebc13b53(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = mul_r(t8, x1);
	let t14 = add_r(x3, t13);
	x3 = i496d2f7bebc13b53(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = add_r(x2_12, t6);
	let t16 = mul_r(t8, t15);
	let t17 = add_r(x3, t16);
	x3 = i496d2f7bebc13b53(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = add_r(x2_12, t6);
	let t19 = mul_r(t8, t18);
	let t20 = add_r(x3, t19);
	x3 = i496d2f7bebc13b53(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = mul_r(t8, x1);
	let t22 = add_r(x3, t21);
	x3 = i496d2f7bebc13b53(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = mul_r(t8, x1);
	let t24 = add_r(x3, t23);
	x3 = i496d2f7bebc13b53(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = mul_r(t8, x1);
	let t26 = add_r(x3, t25);
	x3 = i496d2f7bebc13b53(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = add_r(x1, t6);
	let t28 = mul_r(t8, t27);
	let t29 = add_r(x3, t28);
	x3 = i496d2f7bebc13b53(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = mul_r(t8, x1);
	let t31 = add_r(x3, t30);
	x3 = i496d2f7bebc13b53(l, lid0, live, t31);
	x2_56 = x3;
	let mut t32 = [[0u8; 64]; 32];
	let t33 = words16(x2_0);
	let t34 = words8(x2_8);
	let t35 = words8(x2_12);
	let t36 = words8(x2_16);
	let t37 = words8(x2_20);
	let t38 = words8(x2_24);
	let t39 = words8(x2_28);
	let t40 = words8(x2_32);
	let t41 = words8(x2_36);
	let t42 = words8(x2_40);
	let t43 = words8(x2_44);
	let t44 = words8(x2_48);
	let t45 = words8(x2_52);
	let t46 = words8(x2_56);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t33[32 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8)); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t46[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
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

/// `replace_rows_replace_inner`.
#[inline(never)]
pub(super) unsafe fn i08c57e2ea0bb3b3a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x16: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [[Z; 8]; 8];
	let [mut x17, mut x18] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x16 = ((x15_0) as u32);
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x17, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x18, splat(u32::MAX));
	x19 = i2a3b7ca4d8c93477(l, lid0, splat(u32::MAX), x17);
	x20 = t0;
	x21 = x9;
	let mut t22 = live;
	loop {
		// Lanes part: each its own rounds.
		let t23 = iota(x21);
		let t24 = clt_r(t23, x19);
		t22 = and_r(t22, t24);
		if !(any(&t22)) { break; }
		let t25 = splat64(0u64);
		let t26 = i6f89de47d4247b4e(l, lid0, t22, arg0, x16, x17, t23, x15_8, x15_12, t25, t0);
		let t27 = add_r(x20, t26);
		x20 = bsl_r(t22, t27, x20);
		let t28 = and_r(t22, live);
		x21 = x21.wrapping_add(x10);
	}
	let t29 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t29);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t30 = iota(x9);
		let t31 = ceq_r(t30, t0);
		let t32 = and_r(live, t31);
		{
			let t33 = i76a21a2a9df590a9(l, lid0, t32, x18, x20);
			let t34 = bits(&t32);
			if t34 != 0 {
			    let j = 31 - t34.leading_zeros() as usize;
			    (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t33)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x23 = t0;
	x24 = 0u32;
	let mut t35 = live;
	loop {
		// Lanes part: each its own rounds.
		let t36 = splat(x24);
		let t37 = clt_r(t36, x19);
		t35 = and_r(t35, t37);
		if !(any(&t35)) { break; }
		x25 = x9.wrapping_add(x24);
		let t38 = iota(x25);
		let t39 = clt_r(t38, x19);
		let mut t40 = [Z; 8];
		let t41 = and_r(t35, t39);
		let t42 = bic_r(t35, t39);
		if any(&t41) {
			let t43 = splat64(0u64);
			let t44 = i6f89de47d4247b4e(l, lid0, t41, arg0, x16, x17, t38, x15_8, x15_12, t43, t0);
			t40 = bsl_r(t41, t44, t40);
		}
		{
			t40 = bsl_r(t42, t0, t40);
		}
		x26 = t40;
		let t45 = i43b6a1ad53b56a4d(l, lid0, t35, x26, x9, x10, arg8);
		let t46 = iota(0u32);
		let t47 = ix_on(t35, t46);
		x27_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t47, 8);
		let t48 = ix_on(t35, t46);
		x27_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t48, 8);
		let t49 = cne_r(x26, t0);
		let t50 = splat(if ((x22) != (4294967295u32)) { u32::MAX } else { 0 });
		let t51 = and_r(t49, t50);
		let t52 = and_r(t35, t51);
		if any(&t52) {
			let t53 = splat(x22);
			let t54 = add_r(t53, x23);
			let t55 = add_r(t54, x27_0);
			let t56 = ia9c238c1a5898f81(l, lid0, t52, arg0, x16, x17, t38, x15_8, x15_12, x18, t55);
		}
		x23 = add_r(x23, x27_4);
		let t57 = and_r(t35, live);
		x24 = (x24).wrapping_add(x10);
	}
}

/// `consolidate_ranges_items_inner`.
#[inline(never)]
pub(super) unsafe fn i0901b24e6aae8f71(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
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
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = iefd9c105874205b7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `docs_of_docs_of_inner`.
#[inline(never)]
pub(super) unsafe fn i09560dbf7e161b46(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	let t22 = splat64(((arg0) as usize as u64));
	let t23 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x18, splat(u32::MAX));
	x19 = ((x15_0) as u32);
	x20 = t0;
	x21 = i2a3b7ca4d8c93477(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t25 = splat64(0u64);
	x23 = t25;
	x24 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t26 = splat(x24);
		let t27 = clt_r(t26, x21);
		if !(any(&t27)) { break; }
		x25 = x9.wrapping_add(x24);
		let t28 = iota(x25);
		let t29 = clt_r(t28, x21);
		let mut t30: [uint32x4_t; 8] = t29;
		if any(&t29) {
			let t31 = i1bcaf7f851e93a68(l, lid0, t29, x16, t28);
			let t32 = splat(((0i32) as u32));
			let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t32[r])));
			t30 = bsl_r(t29, t33, t30);
		}
		x29 = t30;
		x30 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		if any(&x29) {
			let t34 = i800df17d43518ebf(l, lid0, x29, arg0, x19, x16, t28, x15_12, (x26.as_mut_ptr() as *const u8), 0u32);
			x30 = bsl_r(x29, t34, x30);
			let t35 = i800df17d43518ebf(l, lid0, x29, arg0, x19, x16, t28, x15_16, (x27.as_mut_ptr() as *const u8), 0u32);
			let t36 = and_r(t35, x30);
			x30 = bsl_r(x29, t36, x30);
			let t37 = i800df17d43518ebf(l, lid0, x29, arg0, x19, x16, t28, x15_20, (x28.as_mut_ptr() as *const u8), 0u32);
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
		let t42 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t39, x9, x10, arg8);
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
		x32 = i8778ca5add1051d3(l, lid0, 1u32, t46, x9, x10, arg8);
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
			let t56 = ld_u64(((x28.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t55, 24);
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
		let t62 = i8778ca5add1051d3(l, lid0, 0u32, t53, x9, x10, arg8);
		x23 = add64(x23, t62);
		if any(&x30) {
			x33 = add_r(x20, x31_0);
			let t63 = words8(x30);
			for j in 0..32 { if t63[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t64 = splat(x15_8);
			let t65 = i660936b70cfa89db(l, lid0, x30, x16, t28, t64);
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
			let t80 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t79, 24);
			let t81 = words8(t43);
			stj_u64(x30, t80, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t81[j] as usize * 64));
			let t82 = ix_on(x30, t43);
			let t83 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t82, 24);
			let t84 = words8(t43);
			stj_u64(x30, t83, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t84[j] as usize * 64));
			let t85 = ix_on(x30, t43);
			let t86 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t85, 24);
			let t87 = words8(t43);
			stj_u64(x30, t86, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t87[j] as usize * 64));
			let t88 = ix_on(x30, t43);
			let t89 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t88, 24);
			let t90 = words8(t43);
			stj_u64(x30, t89, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t90[j] as usize * 64));
			x35 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x35) < (8u32))) { break; }
				let t91 = ix_on(x30, t43);
				let t92 = ld_u64(((x34.as_mut_ptr() as *const u8)).wrapping_add(((((x35) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t91, 64);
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
				x35 = (x35).wrapping_add(1u32);
			}
			let t103 = splat(3u32);
			let t104 = mul_r(t103, x33);
			let t105 = ix_on(x30, t43);
			let t106 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t105, 24);
			let t107: [uint32x4_t; 8] = lo(t106);
			let t108 = shl64(cat_w(t107, [Z; 8]), ((32u64) as u32));
			let t109 = ix_on(x30, t43);
			let t110 = ld_u64(((x26.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t109, 24);
			let t111 = orr_r(t108, t110);
			i570362f56da570fd(l, lid0, x30, x18, t104, t111);
			let t112 = mul_r(t103, x33);
			let t113 = splat(1u32);
			let t114 = add_r(t112, t113);
			let t115 = ix_on(x30, t43);
			let t116 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t115, 24);
			let t117: [uint32x4_t; 8] = lo(t116);
			let t118 = shl64(cat_w(t117, [Z; 8]), ((32u64) as u32));
			let t119 = ix_on(x30, t43);
			let t120 = ld_u64(((x27.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t119, 24);
			let t121 = orr_r(t118, t120);
			i570362f56da570fd(l, lid0, x30, x18, t114, t121);
			let t122 = mul_r(t103, x33);
			let t123 = splat(2u32);
			let t124 = add_r(t122, t123);
			let t125 = ix_on(x30, t43);
			let t126 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t125, 24);
			let t127: [uint32x4_t; 8] = lo(t126);
			let t128 = shl64(cat_w(t127, [Z; 8]), ((32u64) as u32));
			let t129 = orr_r(t128, splat64(320u64));
			i570362f56da570fd(l, lid0, x30, x18, t124, t129);
		}
		x20 = add_r(x20, x31_4);
		x24 = (x24).wrapping_add(x10);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t130 = iota(x9);
		let t131 = cne_r(t130, t0);
		let t132 = and_r(live, t131);
		{
			live = bic_r(live, t132);
		}
		if any(&live) {
			let t133 = ne64(x22, splat64(9223372036854775807u64));
			let t134 = add64(x17, splat64(336u64));
			let t135: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((336u64) as u64 as usize));
			let t136 = ldj_u64(|j| (t135[j] as *const u8) as *const u8);
			let t137 = eq64(t136, splat64(((((9223372036854775808u64) as i64)) as u64)));
			let t138 = and_r(t133, t137);
			let t139 = and_r(live, t138);
			{
				let t140: [uint32x4_t; 8] = lo(x22);
				let t141 = splat(x15_8);
				let t142 = i660936b70cfa89db(l, lid0, t139, x16, t140, t141);
				let t143 = add64(x17, splat64(336u64));
				let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((336u64) as u64 as usize));
				sta_u64(t143, t139, t142);
			}
			ic1b8cb801d310eeb(l, lid0, live, x17, x20);
			let t145 = add64(x17, splat64(344u64));
			let t146: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((344u64) as u64 as usize));
			sta_u64(t145, live, x23);
			let t147 = splat(3u32);
			let t148 = mul_r(t147, x20);
			let t149 = icfad14f70f956f27(l, lid0, live, x18, t148);
		}
	}
}

/// `cache_sizes`.
#[inline(never)]
pub(super) unsafe fn i09729d12633900ed(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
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
	let t10 = add64(splat64((((x2.as_mut_ptr() as *const u8)) as usize as u64)), t9);
	let t11 = cat_w(lo(t10), hi(t10));
	res = i578a72d0272711d8(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i0a9f6ba1479cd19e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x3, mut x4, mut x5] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 88u32, 1u32);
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
				let t11 = splat64(((t8[32 + j] as u64) << 32 | t8[j] as u64));
				let t12 = i20bffeb4f84fc5fd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i8d115fcb7cad6494(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i8d115fcb7cad6494(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = idda34571213891e4(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = [Z; 8];
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = and_r(t18, t20);
		t15 = and_r(t15, t21);
		if !(any(&t15)) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			// Lanes part: each its own rounds.
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = and_r(t22, t24);
			if !(any(&t22)) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = add64(x3, x4);
			let t30 = add64(t28, t29);
			let t31 = lda_u8(t30, t22);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t33 = splat(255u32);
			let t34 = and_r(t32, t33);
			let t35 = cne_r(t31, t34);
			let t36 = orr_r(t25, t35);
			let t37 = and_r(t22, t36);
			{
				let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t22, live);
			let t40 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t41 = add64(x4, splat64(1u64));
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = and_r(t22, live);
		}
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t43 = [Z; 8];
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = and_r(t44, t45);
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i0ae56069120d990b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [uint32x4_t; 16] {
    let a0: u32 = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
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
		// Lanes part: each its own rounds.
		let t3 = icf1f1509d6a8377f(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = and_r(t4, t6);
		t2 = and_r(t2, t7);
		if !(any(&t2)) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			// Lanes part: each its own rounds.
			let t9 = splat(x7);
			let t10 = clt_r(t9, x5);
			t8 = and_r(t8, t10);
			if !(any(&t8)) { break; }
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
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
				let t25 = ia858903c87028707(l, lid0, t24, x1, x2);
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t26 = and_r(t8, live);
			let t27 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t28 = x6;
			x6 = sub_r(x6, t26);
		}
	}
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t30 = cne_r(t29, t1);
	let t31 = and_r(live, t30);
	{
		let t32 = ia858903c87028707(l, lid0, t31, x1, x2);
		x1 = bsl_w(t31, t32, x1);
	}
	let t33 = cat_w(lo(x6), [Z; 8]);
	res = ia858903c87028707(l, lid0, live, x1, t33);
	return res;
}

/// `sk_clear`.
#[inline(never)]
pub(super) unsafe fn i0ae8706c63335b20(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	sta_u64(x0, live, t0);
	let t1 = add64(x0, splat64(8u64));
	sta_u64(t1, live, t0);
	let t2 = add64(x0, splat64(16u64));
	sta_u64(t2, live, t0);
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (256u32))) { break; }
		let t3 = add64(x0, splat64(80u64));
		let t4 = add64(t3, splat64(((x1) as u64)));
		let t5 = splat(((0u8) as u32));
		sta_u8(t4, live, t5);
		let t6 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (256u32))) { break; }
		let t7 = add64(x0, splat64(336u64));
		let t8 = add64(t7, splat64((((x2) as u64)).wrapping_mul(4u64)));
		let t9 = splat(((0i32) as u32));
		sta_u32(t8, live, t9);
		let t10 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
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

/// `sk_unzigzag`.
#[inline(always)]
pub(super) unsafe fn i0b52df5d6d80b4e2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = shr64(x0, ((1u64) as u32));
	let t1 = splat(1u32);
	let t2 = and_r(lo(x0), t1);
	let t3 = sub64(splat64(0u64), cat_w(t2, [Z; 8]));
	res = eor_r(t0, t3);
	return res;
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn i0c19827b7354471c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: &mut [[uint32x4_t; 8]; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = add_r(x4, t0);
	let t2 = splat(776u32);
	let t3 = mul_r(t1, t2);
	let t4 = splat(256u32);
	x7 = add_r(t4, t3);
	let t5 = splat(64u32);
	x8 = i97468fdabc6304b3(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, t6, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = and_r(t10, live);
			if !(any(&t11)) { break; }
			let t12 = splat(x9);
			let t13 = add_r(x8, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = (x9).wrapping_add(8u32);
		}
		let t17 = [Z; 8];
		let t18 = add_r(x8, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = add_r(x8, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = [Z; 8];
		let t27 = and_r(live, t25);
		let t28 = bic_r(live, t25);
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535)));
		let t30: [uint32x4_t; 8] = lo(x8);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = add64(t31, splat64(16u64));
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = [Z; 8];
		let t35 = and_r(live, t33);
		let t36 = bic_r(live, t33);
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = add_r(x8, t37);
		let t39: [uint32x4_t; 8] = lo(t38);
		let t40 = add64(x0, cat_w(t39, [Z; 8]));
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = add_r(x8, t41);
		let t43 = add_r(x8, t4);
		let t44 = i826d5347f511e7c5(l, lid0, live, x6);
		i8f69ab107e58b32d(l, lid0, live, x0, t42, t43, &mut (*x3), x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t45 = splat(72u32);
		let t46 = add_r(x8, t45);
		let t47 = add_r(x8, t4);
		let t48 = mul_r(x4, t2);
		let t49 = add_r(t47, t48);
		ie67d6ae9156e5323(l, lid0, live, x0, t46, t49, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_segments_items_n`.
#[inline(never)]
pub(super) unsafe fn i0cc2aa53abe8e62d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	res = x6_36;
	return res;
}

/// `consolidate_sketch_items_n`.
#[inline(never)]
pub(super) unsafe fn i0d23156e3f0d3365(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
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
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40));
				let t21 = i1b542b302d69b857(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = i9225d9aea2f3d601(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `xctx`.
#[inline(never)]
pub(super) unsafe fn i0e149bdfb55197f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 24]; 32] {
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
	x2_8 = ld_u32((x0b).wrapping_add((20u64) as usize) as *const u8, t3, 40);
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	x2_12 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t5, 200);
	let t6 = ix_on(live, t4);
	let t7 = ld_u32((x1b).wrapping_add((196u64) as usize) as *const u8, t6, 200);
	let t8 = splat(1u32);
	x2_16 = sub_r(t7, t8);
	let mut t9 = [[0u8; 24]; 32];
	let t10 = words16(x2_0);
	let t11 = words8(x2_8);
	let t12 = words8(x2_12);
	let t13 = words8(x2_16);
	for j in 0..32 { (t9[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t10[32 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8)); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `k0_pass_scan_inner`.
#[inline(never)]
pub(super) unsafe fn i0e47272c1082d1c1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [[uint32x4_t; 16]; 25] = [[Z; 16]; 25];
	let mut x28 = [[0u8; 136]; 32];
	let mut x29: [[uint32x4_t; 8]; 8] = [[Z; 8]; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [[Z; 8]; 12];
	let [mut x15, mut x16, mut x17, mut x20, mut x23] = [[Z; 16]; 5];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i260a9cb7e7e91b08(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(((arg0) as usize as u64));
	let t21 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	x19 = i394eac75ede6698c(l, lid0, splat(u32::MAX), x15, x18);
	x20 = splat64(9223372036854775807u64);
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t23 = splat(x21);
		let t24 = clt_r(t23, x19);
		if !(any(&t24)) { break; }
		x22 = x9.wrapping_add(x21);
		let t25 = iota(x22);
		let t26 = clt_r(t25, x19);
		let mut t27: [uint32x4_t; 8] = t26;
		if any(&t26) {
			let t28 = i3ca098e3b64bf091(l, lid0, t26, x18);
			let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
			let t30 = add_r(t28, t29);
			let t31: [uint32x4_t; 8] = lo(t30);
			let t32 = add64(x15, cat_w(t31, [Z; 8]));
			let t33 = lda_u32(t32, t26);
			let t34 = splat(4294967295u32);
			let t35 = ceq_r(t33, t34);
			t27 = bsl_r(t26, t35, t27);
		}
		let mut t36 = [Z; 16];
		let t37 = mvn_r(t27);
		{
			let t38 = cat_w(lo(t25), [Z; 8]);
			t36 = bsl_w(t27, t38, t36);
		}
		{
			let t39 = splat64(9223372036854775807u64);
			t36 = bsl_w(t37, t39, t36);
		}
		x23 = t36;
		x23 = i8778ca5add1051d3(l, lid0, 1u32, x23, x9, x10, arg8);
		let t40 = lt64(x23, x20);
		let mut t41 = [Z; 16];
		let t42 = mvn_r(t40);
		{
			t41 = bsl_w(t40, x23, t41);
		}
		{
			t41 = bsl_w(t42, x20, t41);
		}
		x20 = t41;
		x21 = (x21).wrapping_add(x10);
	}
	let t43 = ne64(x20, splat64(9223372036854775807u64));
	if any(&t43) {
		let t44 = iota(x9);
		let t45 = cne_r(t44, t0);
		let t46 = and_r(t43, t45);
		{
			live = bic_r(live, t46);
		}
		let t47 = and_r(t43, live);
		if any(&t47) {
			x26 = splat(4294967295u32);
			let t48: [uint32x4_t; 8] = lo(x20);
			x27 = ie66399ef54c1d1d0(l, lid0, t47, arg0, arg1, arg2, t48, &mut x24, &mut x25);
			let t49 = words8(t47);
			for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
			let t50 = words8(t47);
			for j in 0..32 { if t50[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t51 = iota(0u32);
			let t52 = words8(t51);
			stj_u32(t47, t0, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 136));
			let t53 = words8(t47);
			for j in 0..32 { if t53[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
			let t54 = words8(t51);
			stj_u32(t47, t0, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t54[j] as usize * 136));
			let t55 = words8(t47);
			for j in 0..32 { if t55[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
			let t56 = splat64(0u64);
			let t57 = words8(t51);
			stj_u64(t47, t56, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t57[j] as usize * 136));
			let t58 = splat(if ((0i32) != 0) { 1 } else { 0 });
			let t59 = words8(t51);
			stj_u8(t47, t58, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t59[j] as usize * 136));
			let t60 = splat(((0i32) as u32));
			let t61 = words8(t51);
			stj_u32(t47, t60, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t61[j] as usize * 136));
			let t62 = (x28.as_mut_ptr() as *const u8);
			let t63 = idc2e38a3c2c69854(l, lid0, t47, &mut x24, t62, 0u32, x27, &mut x26);
			let t64 = add64(x15, splat64(328u64));
			let t65: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((328u64) as u64 as usize));
			sta_u32(t64, t47, t63);
			let t66 = add64(x15, splat64(320u64));
			let t67: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((320u64) as u64 as usize));
			let t68 = cat_w(lo(x26), [Z; 8]);
			sta_u64(t66, t47, t68);
			let t69 = add64(x15, splat64(332u64));
			let t70: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((332u64) as u64 as usize));
			sta_u32(t69, t47, x25);
			let t71 = add64(x15, splat64(344u64));
			let t72: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((344u64) as u64 as usize));
			sta_u64(t71, t47, x24[21]);
			live = bic_r(live, t47);
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x30) < (8u32))) { break; }
			let t73 = ((((x30) as u64)).wrapping_mul(4u64)) as usize / 4;
			x29[t73] = bsl_r(live, t0, x29[t73]);
			let t74 = x30;
			x30 = (x30).wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t75 = splat(x31);
			let t76 = clt_r(t75, x19);
			let t77 = and_r(t76, live);
			if !(any(&t77)) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x33) < (8u32))) { break; }
				let t78 = iota(x32);
				let t79 = clt_r(t78, x19);
				let mut t80 = [Z; 8];
				let t81 = and_r(live, t79);
				let t82 = bic_r(live, t79);
				if any(&t81) {
					let t83 = i3ca098e3b64bf091(l, lid0, t81, x18);
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t85 = add_r(t83, t84);
					let t86: [uint32x4_t; 8] = lo(t85);
					let t87 = add64(x15, cat_w(t86, [Z; 8]));
					let t88 = lda_u32(t87, t81);
					t80 = bsl_r(t81, t88, t80);
				}
				{
					t80 = bsl_r(t82, t0, t80);
				}
				x34 = t80;
				let t89 = i43b6a1ad53b56a4d(l, lid0, live, x34, x9, x10, arg8);
				let t90 = iota(0u32);
				let t91 = ix_on(live, t90);
				x35_0 = ld_u32((t89.as_ptr() as *const u8) as *const u8, t91, 8);
				let t92 = ix_on(live, t90);
				x35_4 = ld_u32((t89.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
				let t93 = clt_r(t78, x19);
				let t94 = and_r(live, t93);
				{
					let t95 = ((((x33) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t96 = add_r(x29[t95], x35_0);
					let t97 = i3ca098e3b64bf091(l, lid0, t94, x18);
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t99 = add_r(t97, t98);
					let t100: [uint32x4_t; 8] = lo(t99);
					let t101 = add64(x15, cat_w(t100, [Z; 8]));
					sta_u32(t101, t94, t96);
				}
				let t102 = ((((x33) as u64)).wrapping_mul(4u64)) as usize / 4;
				let t103 = add_r(x29[t102], x35_4);
				x29[t102] = bsl_r(live, t103, x29[t102]);
				let t104 = x33;
				x33 = (x33).wrapping_add(1u32);
			}
			x31 = (x31).wrapping_add(x10);
		}
		let t105 = iota(x9);
		let t106 = ceq_r(t105, t0);
		let t107 = and_r(live, t106);
		{
			x36 = t0;
			x37 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x37) < (8u32))) { break; }
				let t108 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
				let t109 = ceq_r(x29[t108], t0);
				let mut t110 = [Z; 8];
				let t111 = and_r(t107, t109);
				let t112 = bic_r(t107, t109);
				{
					t110 = bsl_r(t111, t0, t110);
				}
				if any(&t112) {
					let t113: u32 = (arg1.wrapping_add(((((4u32).wrapping_add(x37)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					let t114 = splat64(((arg0) as usize as u64));
					let t115 = splat(t113);
					let t116 = i335cdf2d5e145d93(l, lid0, t112, t114, t115);
					let t117 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t118 = i453bbed9668886f2(l, lid0, t112, t116, x29[t117]);
					t110 = bsl_r(t112, t118, t110);
				}
				x38 = bsl_r(t107, t110, x38);
				let t119 = bits(&t107);
				if t119 != 0 {
				    let j = 31 - t119.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((((x37) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x38)[j]);
				}
				let t120 = splat(4294967295u32);
				let t121 = ceq_r(x38, t120);
				let mut t122 = [Z; 8];
				let t123 = and_r(t107, t121);
				let t124 = bic_r(t107, t121);
				{
					t122 = bsl_r(t123, t120, t122);
				}
				{
					let t125 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					let t126 = add_r(x38, x29[t125]);
					t122 = bsl_r(t124, t126, t122);
				}
				let t127 = add64(x15, splat64((((352u32).wrapping_add((4u32).wrapping_mul(x37))) as u64)));
				let t128: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(((((352u32).wrapping_add((4u32).wrapping_mul(x37))) as u64)) as u64 as usize));
				sta_u32(t127, t107, t122);
				let t129 = ceq_r(x38, t120);
				let mut t130 = [Z; 8];
				let t131 = and_r(t107, t129);
				let t132 = bic_r(t107, t129);
				{
					t130 = bsl_r(t131, t0, t130);
				}
				{
					let t133 = ((((x37) as u64)).wrapping_mul(4u64)) as usize / 4;
					t130 = bsl_r(t132, x29[t133], t130);
				}
				x36 = add_r(x36, t130);
				let t134 = x37;
				x37 = (x37).wrapping_add(1u32);
			}
			let t135 = add64(x15, splat64(336u64));
			let t136: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((336u64) as u64 as usize));
			let t137 = cat_w(lo(x36), [Z; 8]);
			sta_u64(t135, t107, t137);
		}
		i5fd0095a33e0e8fd(l, lid0, live);
		x39 = x9;
		let mut t138 = live;
		loop {
			// Lanes part: each its own rounds.
			let t139 = iota(x39);
			let t140 = clt_r(t139, x19);
			t138 = and_r(t138, t140);
			if !(any(&t138)) { break; }
			x40 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x40) < (8u32))) { break; }
				let t141: [uint32x4_t; 8];
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142 = i3ca098e3b64bf091(l, lid0, t138, x18);
					let t143: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
					let t144 = add_r(t142, t143);
					let t145: [uint32x4_t; 8] = lo(t144);
					let t146 = add64(x15, cat_w(t145, [Z; 8]));
					let t147 = lda_u32(t146, t138);
					let t148 = splat((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = add_r(t148, t147);
				}
				let t149 = i3ca098e3b64bf091(l, lid0, t138, x18);
				let t150: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32))));
				let t151 = add_r(t149, t150);
				let t152: [uint32x4_t; 8] = lo(t151);
				let t153 = add64(x15, cat_w(t152, [Z; 8]));
				sta_u32(t153, t138, t141);
				let t154 = x40;
				x40 = (x40).wrapping_add(1u32);
			}
			let t155 = and_r(t138, live);
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `phase_seal`.
#[inline(never)]
pub(super) unsafe fn i0eb4801678fe63be(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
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
	let t24 = and_r(live, t23);
	{
		live = bic_r(live, t24);
	}
	if any(&live) {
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
			let t44 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t43, 40);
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
					let t55 = splat64((((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8)) as usize as u64));
					let t56 = splat(t51[j]);
					let t57 = splat64(((t52[32 + j] as u64) << 32 | t52[j] as u64));
					let t58 = i3ad43e02cbfd80dc(l, lid0, splat(u32::MAX), t55, t56, t57);
					t53[j] = vgetq_lane_u32::<0>(t58[0]);
					t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
				}
				t48 = regs16(t53);
			} else {
				t48 = i3ad43e02cbfd80dc(l, lid0, t38, t42, t44, t47);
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
}

/// `blob_find`.
#[inline(never)]
pub(super) unsafe fn i0eedbc321921dccd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3: &mut [[uint32x4_t; 8]; 6]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ((0u64).wrapping_mul(8u64)) as usize / 8;
	let t1 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = ic44e0ed7c7fc9fb6(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		// Lanes part: each its own rounds.
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = and_r(t8, t10);
		if !(any(&t8)) { break; }
		let mut t11 = [Z; 8];
		x6 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			// Lanes part: each its own rounds.
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x7) < (4u32)) { u32::MAX } else { 0 }), x6[r]));
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14 = splat64(((arg0) as usize as u64));
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = ifdb1bc6e33d37b9e(l, lid0, t12, t14, t15, x5, t16);
			let t18 = ((((x7) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = and_r(t12, live);
			let t21 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t22 = mvn_r(x6);
		let t23 = and_r(t8, t22);
		if any(&t23) {
			t11 = orr_r(t11, t23);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r]));
		if any(&t24) {
			let t25 = splat64(((arg0) as usize as u64));
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = ifdb1bc6e33d37b9e(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			(*x3)[0] = bsl_r(t24, t29, (*x3)[0]);
			let t30 = splat64(((arg0) as usize as u64));
			let t31 = splat(x1);
			let t32 = splat(5u32);
			let t33 = ifdb1bc6e33d37b9e(l, lid0, t24, t30, t31, x5, t32);
			(*((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16])) = bsl_w(t24, t33, (*((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16])));
			let t34 = splat64(((arg0) as usize as u64));
			let t35 = splat(x1);
			let t36 = splat(6u32);
			let t37 = ifdb1bc6e33d37b9e(l, lid0, t24, t34, t35, x5, t36);
			(*((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16])) = bsl_w(t24, t37, (*((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16])));
			let t38 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t24, t38, res);
			live = bic_r(live, t24);
		}
		let t39 = and_r(t8, live);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t42 = cat_w(lo(t40), lo(t41));
		let t43 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t42);
		let t44 = cat_w(lo(t43), hi(t43));
		let t45 = ic44e0ed7c7fc9fb6(l, lid0, t39, t44);
		x5 = bsl_r(t39, t45, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t46 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `atoms_span`.
#[inline(always)]
pub(super) unsafe fn i0f08257cb9130a5f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32, x2: u32) -> u64 {
    let a0: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = (a0).wrapping_add(((x1) as u64));
	res = (((x3) & (!((((x2).wrapping_sub(1u32)) as u64))))).wrapping_add(((((((a1.wrapping_add(x3 as usize) as *const i32).read_unaligned()) as i64)).wrapping_mul(((x2) as i64))) as u64));
	return res;
}

