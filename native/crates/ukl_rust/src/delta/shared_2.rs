//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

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

/// `k0_docs`.
#[inline(never)]
pub(super) unsafe fn i0bb623d4d79eb659(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = lda_u64(x1, live);
	let t1: [uint32x4_t; 8] = lo(t0);
	let t2 = splat64(((arg0) as usize as u64));
	res = i335cdf2d5e145d93(l, lid0, live, t2, t1);
	return res;
}

/// `claim`.
#[inline(never)]
pub(super) unsafe fn i0c719edf2f668735(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add(((((60u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = add_r(x5, x3);
		let t3 = splat(1u32);
		let t4 = sub_r(t2, t3);
		let t5 = sub_r(x3, t3);
		let t6 = mvn_r(t5);
		x6 = and_r(t4, t6);
		let t7: [uint32x4_t; 8] = lo(x6);
		let t8: [uint32x4_t; 8] = lo(x2);
		let t9 = add64(cat_w(t7, [Z; 8]), cat_w(t8, [Z; 8]));
		let t10 = splat64(((arg5) as usize as u64));
		let t11 = i00c949f16db3b92a(l, lid0, t0, t10, x1, t9);
		let t12 = mvn_r(t11);
		let t13 = and_r(t0, t12);
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = bic_r(live, t13);
		}
		let t15 = and_r(t0, live);
		if any(&t15) {
			let t16 = add_r(x6, x2);
			let t17 = splat64(((x4) as usize as u64));
			x7 = if57ad32f328e3f88(l, lid0, t15, t17, x5, t16);
			let t18 = ceq_r(x7, x5);
			let t19 = and_r(t15, t18);
			{
				res = bsl_r(t19, x6, res);
				live = bic_r(live, t19);
			}
			let t20 = and_r(t15, live);
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `k0_pass_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i0cea8e51a2ca576a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = ic53715c28793cc79(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = ic53715c28793cc79(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = ic53715c28793cc79(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = ic53715c28793cc79(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_fences_items_n`.
#[inline(never)]
pub(super) unsafe fn i0d37ddf2caeb1f9b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_96, mut x6_120] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ica7389230d298e3d(l, lid0, live, arg0, t0, t1);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_96 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(96) as *const u8, t4, 128);
	let t5 = ix_on(live, t3);
	let t6 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(120) as *const u8, t5, 128);
	x6_120 = tst_r(t6, t6);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t7, t8);
	let t9 = addrs_w(x7, live);
	let mut t10 = [Z; 8];
	let t11 = and_r(live, x6_120);
	let t12 = bic_r(live, x6_120);
	{
		let t13 = [Z; 8];
		t10 = bsl_r(t11, t13, t10);
	}
	{
		t10 = bsl_r(t12, x6_96, t10);
	}
	res = t10;
	return res;
}

/// `src_get`.
#[inline(never)]
pub(super) unsafe fn i0d7e08ef7e60d8b1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t5, 40);
		let t7 = i660936b70cfa89db(l, lid0, t4, t6, x1, x2);
		res = bsl_w(t4, t7, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t8 = ie9f323edd34dc90e(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = [Z; 16];
		let t10 = and_r(live, x4);
		let t11 = bic_r(live, x4);
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t14, 40);
			let t16 = i011cb8bff17e8537(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = ifd15e5b3859e8699(l, lid0, t11, (t8.as_ptr() as *const u8), 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i0dcb86beb88d3dd7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(56u64));
	let t1 = lda_u64(t0, live);
	i54d201653c56da02(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i541d022b206bafb5(l, lid0, live, t2, x1, x2);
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

/// `phase_pstarts`.
#[inline(never)]
pub(super) unsafe fn i0e42d76a8e05f81d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = bic_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = ib281a25c2f3bd954(l, lid0, t2, x0b, x0i, x1b, x1i, x2);
		let t5 = splat(1u32);
		let t6 = sub_r(x2, t5);
		let t7 = ib281a25c2f3bd954(l, lid0, t2, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t4, t7);
		t3 = bsl_r(t2, t8, t3);
	}
	let mut t9 = [Z; 8];
	let t10 = and_r(live, t3);
	let t11 = bic_r(live, t3);
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32((x1b).wrapping_add((52u64) as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19 = mul_r(t18, x2);
	let t20 = add_r(t17, t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = add64(t15, cat_w(t21, [Z; 8]));
	sta_u32(t22, live, t9);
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

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i0f2685abc2e04998(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t12 = splat(((0i32) as u32));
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
			x42 = shr64(x41, ((6u64) as u32));
			let t27 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t27), [Z; 8]);
			x44 = shl64(x42, ((3u64) as u32));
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
			x49 = shl64(x47, ((1u64) as u32));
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
				x58 = sar64(x57, ((16i64) as u32));
				let t45 = splat(65535u32);
				let t46 = and_r(lo(x57), t45);
				x59 = cat_w(lo(t46), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, ((16u64) as u32));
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
					x66 = shr64(x16, ((6u64) as u32));
					let t50 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t50), [Z; 8]);
					x68 = shl64(x66, ((3u64) as u32));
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
					x73 = shl64(x71, ((1u64) as u32));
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
					let mut t79 = live;
					let mut t80 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t81 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t79 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t79[r], t80[r]), t81[r]));
						if !(any(&t79)) { break; }
						let mut t82 = [Z; 8];
						let t83 = sub64(x23, x22);
						x25 = bsl_w(t79, t83, x25);
						let t84 = lt64(splat64(1u64), x25);
						x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t84[r]));
						let t85 = cne_r(x100, t12);
						let t86 = and_r(t85, t79);
						if any(&t86) {
							let t87 = shr64(x25, ((1u64) as u32));
							x101 = bsl_w(t79, t87, x101);
							let t88 = add64(x22, x101);
							x102 = bsl_w(t79, t88, x102);
							let t89 = mul64(x102, x19);
							x103 = bsl_w(t79, t89, x103);
							let t90 = shr64(x103, ((6u64) as u32));
							x104 = bsl_w(t79, t90, x104);
							let t91 = and_r(lo(x103), t8);
							let t92 = cat_w(lo(t91), [Z; 8]);
							x105 = bsl_w(t79, t92, x105);
							let t93 = shl64(x104, ((3u64) as u32));
							x106 = bsl_w(t79, t93, x106);
							let t94 = add64(x21, x106);
							x107 = bsl_w(t79, t94, x107);
							let t95 = add64(x0, x107);
							let t96 = lda_u64(t95, t79);
							x108 = bsl_w(t79, t96, x108);
							let t97 = add64(x107, splat64(8u64));
							let t98 = add64(x0, t97);
							let t99 = lda_u64(t98, t79);
							x109 = bsl_w(t79, t99, x109);
							let t100: [uint32x4_t; 8] = lo(x105);
							let t101 = and_r(t100, t8);
							let t102: [uint32x4_t; 8] = lo(t101);
							let t103 = shrv64(x108, t102);
							x110 = bsl_w(t79, t103, x110);
							let t104 = shl64(x109, ((1u64) as u32));
							x111 = bsl_w(t79, t104, x111);
							let t105 = sub64(splat64(63u64), x105);
							x112 = bsl_w(t79, t105, x112);
							let t106: [uint32x4_t; 8] = lo(x112);
							let t107 = and_r(t106, t8);
							let t108: [uint32x4_t; 8] = lo(t107);
							let t109 = shlv64(x111, t108);
							x113 = bsl_w(t79, t109, x113);
							let t110 = orr_r(x110, x113);
							x114 = bsl_w(t79, t110, x114);
							let t111 = and_r(x114, x20);
							x115 = bsl_w(t79, t111, x115);
							let t112 = ge64(x5, x115);
							let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t112[r]));
							x116 = bsl_r(t79, t113, x116);
							let t114 = cne_r(x116, t12);
							let mut t115 = [Z; 16];
							let t116 = and_r(t79, t114);
							let t117 = bic_r(t79, t114);
							{
								t115 = bsl_w(t116, x102, t115);
							}
							{
								t115 = bsl_w(t117, x22, t115);
							}
							x117 = bsl_w(t79, t115, x117);
							let t118 = cne_r(x116, t12);
							let mut t119 = [Z; 16];
							let t120 = and_r(t79, t118);
							let t121 = bic_r(t79, t118);
							{
								t119 = bsl_w(t120, x23, t119);
							}
							{
								t119 = bsl_w(t121, x102, t119);
							}
							x118 = bsl_w(t79, t119, x118);
							x119 = bsl_w(t79, x117, x119);
							x120 = bsl_w(t79, x118, x120);
							x22 = bsl_w(t79, x119, x22);
							x23 = bsl_w(t79, x120, x23);
							t82 = orr_r(t82, t79);
						} else {
							x121 = bsl_w(t79, x22, x121);
							x24 = bsl_w(t79, x121, x24);
							t80 = orr_r(t80, t79);
						}
					}
					x122 = mul64(x24, x7);
					x123 = shr64(x122, ((6u64) as u32));
					let t122 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t122), [Z; 8]);
					x125 = shl64(x123, ((3u64) as u32));
					x126 = add64(x11, x125);
					let t123 = add64(x0, x126);
					x127 = lda_u64(t123, live);
					let t124 = add64(x126, splat64(8u64));
					let t125 = add64(x0, t124);
					x128 = lda_u64(t125, live);
					let t126: [uint32x4_t; 8] = lo(x124);
					let t127 = and_r(t126, t8);
					let t128: [uint32x4_t; 8] = lo(t127);
					x129 = shrv64(x127, t128);
					x130 = shl64(x128, ((1u64) as u32));
					x131 = sub64(splat64(63u64), x124);
					let t129: [uint32x4_t; 8] = lo(x131);
					let t130 = and_r(t129, t8);
					let t131: [uint32x4_t; 8] = lo(t130);
					x132 = shlv64(x130, t131);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = x136;
				} else {
					let t132 = splat(5u32);
					let t133 = ceq_r(x6, t132);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t133[r]));
					let t134 = cne_r(x137, t12);
					let t135 = and_r(t134, live);
					if any(&t135) {
						let t136 = add64(x3, splat64(12u64));
						let t137 = add64(x0, t136);
						x138 = lda_u32(t137, live);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t138: [uint32x4_t; 8] = lo(x139);
						let t139 = and_r(t138, t8);
						let t140: [uint32x4_t; 8] = lo(t139);
						x141 = shlv64(splat64(x140), t140);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t141 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t141[r]));
						x144 = 18446744073709551615u64;
						let t142 = cne_r(x143, t12);
						let mut t143 = [Z; 16];
						let t144 = and_r(live, t142);
						let t145 = bic_r(live, t142);
						{
							let t146 = splat64(x144);
							t143 = bsl_w(t144, t146, t143);
						}
						{
							t143 = bsl_w(t145, x142, t143);
						}
						x145 = t143;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, ((6u64) as u32));
						let t147 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t147), [Z; 8]);
						x149 = shl64(x147, ((3u64) as u32));
						x150 = add64(x11, x149);
						let t148 = add64(x0, x150);
						x151 = lda_u64(t148, live);
						let t149 = add64(x150, splat64(8u64));
						let t150 = add64(x0, t149);
						x152 = lda_u64(t150, live);
						let t151: [uint32x4_t; 8] = lo(x148);
						let t152 = and_r(t151, t8);
						let t153: [uint32x4_t; 8] = lo(t152);
						x153 = shrv64(x151, t153);
						x154 = shl64(x152, ((1u64) as u32));
						x155 = sub64(splat64(63u64), x148);
						let t154: [uint32x4_t; 8] = lo(x155);
						let t155 = and_r(t154, t8);
						let t156: [uint32x4_t; 8] = lo(t155);
						x156 = shlv64(x154, t156);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t157 = add64(x3, splat64(56u64));
						let t158 = add64(x0, t157);
						x159 = lda_u32(t158, live);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, ((6u64) as u32));
						let t159 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t159), [Z; 8]);
						x168 = shl64(x166, ((3u64) as u32));
						x169 = add64(x164, x168);
						let t160 = add64(x0, x169);
						x170 = lda_u64(t160, live);
						let t161 = add64(x169, splat64(8u64));
						let t162 = add64(x0, t161);
						x171 = lda_u64(t162, live);
						let t163: [uint32x4_t; 8] = lo(x167);
						let t164 = and_r(t163, t8);
						let t165: [uint32x4_t; 8] = lo(t164);
						x172 = shrv64(x170, t165);
						x173 = shl64(x171, ((1u64) as u32));
						x174 = sub64(splat64(63u64), x167);
						let t166: [uint32x4_t; 8] = lo(x174);
						let t167 = and_r(t166, t8);
						let t168: [uint32x4_t; 8] = lo(t167);
						x175 = shlv64(x173, t168);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = x179;
					} else {
						let t169 = add64(x3, splat64(12u64));
						let t170 = add64(x0, t169);
						x180 = lda_u32(t170, live);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t171: [uint32x4_t; 8] = lo(x181);
						let t172 = and_r(t171, t8);
						let t173: [uint32x4_t; 8] = lo(t172);
						x183 = shlv64(splat64(x182), t173);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t174 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t174[r]));
						x186 = 18446744073709551615u64;
						let t175 = cne_r(x185, t12);
						let mut t176 = [Z; 16];
						let t177 = and_r(live, t175);
						let t178 = bic_r(live, t175);
						{
							let t179 = splat64(x186);
							t176 = bsl_w(t177, t179, t176);
						}
						{
							t176 = bsl_w(t178, x184, t176);
						}
						x187 = t176;
						let t180 = add64(x3, splat64(16u64));
						let t181 = add64(x0, t180);
						x188 = lda_u32(t181, live);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t182 = add64(x3, splat64(56u64));
						let t183 = add64(x0, t182);
						x190 = lda_u32(t183, live);
						x191 = sx64(x190);
						x192 = add64(x3, splat64(56u64));
						x193 = and_r(x192, splat64(18446744073709551608u64));
						x194 = mul64(x191, splat64(8u64));
						x195 = add64(x193, x194);
						x196 = mul64(x189, x7);
						x197 = add64(x196, splat64(63u64));
						x198 = shr64(x197, ((6u64) as u32));
						x199 = add64(x198, splat64(1u64));
						x200 = shl64(x199, ((6u64) as u32));
						x201 = shr64(x5, ((7u64) as u32));
						x202 = mul64(x201, x7);
						x203 = shr64(x202, ((6u64) as u32));
						let t184 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t184), [Z; 8]);
						x205 = shl64(x203, ((3u64) as u32));
						x206 = add64(x195, x205);
						let t185 = add64(x0, x206);
						x207 = lda_u64(t185, live);
						let t186 = add64(x206, splat64(8u64));
						let t187 = add64(x0, t186);
						x208 = lda_u64(t187, live);
						let t188: [uint32x4_t; 8] = lo(x204);
						let t189 = and_r(t188, t8);
						let t190: [uint32x4_t; 8] = lo(t189);
						x209 = shrv64(x207, t190);
						x210 = shl64(x208, ((1u64) as u32));
						x211 = sub64(splat64(63u64), x204);
						let t191: [uint32x4_t; 8] = lo(x211);
						let t192 = and_r(t191, t8);
						let t193: [uint32x4_t; 8] = lo(t192);
						x212 = shlv64(x210, t193);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, ((6u64) as u32));
						let t194 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t194), [Z; 8]);
						x219 = shl64(x217, ((3u64) as u32));
						x220 = add64(x195, x219);
						let t195 = add64(x0, x220);
						x221 = lda_u64(t195, live);
						let t196 = add64(x220, splat64(8u64));
						let t197 = add64(x0, t196);
						x222 = lda_u64(t197, live);
						let t198: [uint32x4_t; 8] = lo(x218);
						let t199 = and_r(t198, t8);
						let t200: [uint32x4_t; 8] = lo(t199);
						x223 = shrv64(x221, t200);
						x224 = shl64(x222, ((1u64) as u32));
						x225 = sub64(splat64(63u64), x218);
						let t201: [uint32x4_t; 8] = lo(x225);
						let t202 = and_r(t201, t8);
						let t203: [uint32x4_t; 8] = lo(t202);
						x226 = shlv64(x224, t203);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t204 = splat(127u32);
						let t205 = and_r(lo(x228), t204);
						x229 = cat_w(lo(t205), [Z; 8]);
						x230 = shr64(x228, ((7u64) as u32));
						let t206 = and_r(lo(x5), t204);
						x231 = cat_w(lo(t206), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t207: [uint32x4_t; 8] = lo(x229);
						let t208 = and_r(t207, t8);
						let t209: [uint32x4_t; 8] = lo(t208);
						x235 = shlv64(splat64(x234), t209);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t210 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t210[r]));
						x238 = 18446744073709551615u64;
						let t211 = cne_r(x237, t12);
						let mut t212 = [Z; 16];
						let t213 = and_r(live, t211);
						let t214 = bic_r(live, t211);
						{
							let t215 = splat64(x238);
							t212 = bsl_w(t213, t215, t212);
						}
						{
							t212 = bsl_w(t214, x236, t212);
						}
						x239 = t212;
						x240 = shr64(x233, ((6u64) as u32));
						let t216 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t216), [Z; 8]);
						x242 = shl64(x240, ((3u64) as u32));
						x243 = add64(x11, x242);
						let t217 = add64(x0, x243);
						x244 = lda_u64(t217, live);
						let t218 = add64(x243, splat64(8u64));
						let t219 = add64(x0, t218);
						x245 = lda_u64(t219, live);
						let t220: [uint32x4_t; 8] = lo(x241);
						let t221 = and_r(t220, t8);
						let t222: [uint32x4_t; 8] = lo(t221);
						x246 = shrv64(x244, t222);
						x247 = shl64(x245, ((1u64) as u32));
						x248 = sub64(splat64(63u64), x241);
						let t223: [uint32x4_t; 8] = lo(x248);
						let t224 = and_r(t223, t8);
						let t225: [uint32x4_t; 8] = lo(t224);
						x249 = shlv64(x247, t225);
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

/// `state_has`.
#[inline(always)]
pub(super) unsafe fn i0f442304e67dd2b4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: u32, x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i87646a3b86105015(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `merge_rowsout_inner`.
#[inline(never)]
pub(super) unsafe fn i0f8ae34371a0b011(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((0i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = add64(arg1_w, splat64((2u64).wrapping_mul(4u64)));
			let t56: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let t57 = ldj_u32(|j| (t56[j] as *const u8) as *const u8);
			let t58 = splat64(((arg0) as usize as u64));
			let t59 = if7427150a26a82ee(l, lid0, live, t58, t57);
			let t60 = ix_on(live, t46);
			let t61 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t60, 40);
			let t62 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t63 = ix_on(live, t46);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 184);
			let t65 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t66 = mul_r(t64, t65);
			let t67 = i543239df0bdaf391(l, lid0, live, t59, t61, t66);
			let t68 = i8f5c2dc3a8947b95(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t69 = clt_r(x9, t68);
			let t70 = and_r(live, t69);
			if any(&t70) {
				i02aaa506e32ac5fe(l, lid0, t70, (t40.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, x9);
				i0e42d76a8e05f81d(l, lid0, t70, (t40.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, x9);
			}
			let t71 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t72 = ix_on(live, t46);
			let t73 = ld_u32((t71.as_ptr() as *const u8) as *const u8, t72, 184);
			let t74 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t75 = mul_r(t73, t74);
			let t76 = clt_r(x9, t75);
			let t77 = and_r(live, t76);
			if any(&t77) {
				let t78 = i1f937ad230ade49f(l, lid0, t77, (t40.as_ptr() as *const u8), 0u32, x12);
				ib33f5482c646c10c(l, lid0, t77, x12, (t67.as_ptr() as *const u8), 0u32, (t78.as_ptr() as *const u8), 0u32, x9);
			}
		}
	}
}

/// `phase_parts`.
#[inline(never)]
pub(super) unsafe fn i0fd75a901486d880(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) {
	let mut x6 = [[0u8; 48]; 32];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [[Z; 8]; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ia34314b151ecaf64(l, lid0, live, x1b, x1i, x4);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x5_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = ix_on(live, t1);
	x5_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 24);
	let t4 = ix_on(live, t1);
	x5_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x5_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ix_on(live, t1);
	x5_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 24);
	let t7 = ix_on(live, t1);
	x5_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 24);
	let t8 = words8(live);
	for j in 0..32 { if t8[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t9 = i888135a2398bf175(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t10 = words8(t1);
	stj_u64(live, t9, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
	let t11 = i386a19db01338b27(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t12 = i386a19db01338b27(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t13 = sub64(t11, t12);
	let t14 = words8(t1);
	stj_u64(live, t13, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t14[j] as usize * 48));
	let t15 = cat_w(lo(x5_12), [Z; 8]);
	let t16 = words8(t1);
	stj_u64(live, t15, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t16[j] as usize * 48));
	let t17 = cat_w(lo(x5_16), [Z; 8]);
	let t18 = words8(t1);
	stj_u64(live, t17, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t18[j] as usize * 48));
	let t19 = cat_w(lo(x5_8), [Z; 8]);
	let t20 = words8(t1);
	stj_u64(live, t19, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 48));
	let t21 = cat_w(lo(x5_20), [Z; 8]);
	let t22 = words8(t1);
	stj_u64(live, t21, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t22[j] as usize * 48));
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (6u32))) { break; }
		let t23 = i336ea059f4954a88(l, lid0, live, x3);
		let t24 = ix_on(live, t1);
		let t25 = ld_u64(((x6.as_mut_ptr() as *const u8)).wrapping_add(((((x7) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t24, 48);
		iaec0528b6f648116(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
}

/// `own_live`.
#[inline(never)]
pub(super) unsafe fn i10496c7cbfc92811(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = ibb7c9e66e942aa36(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = i6521578ba54439a8(l, lid0, t0, x0, x6);
		let t3 = ib1975a4e28b669af(l, lid0, t0, (t2.as_ptr() as *const u8), 0u32, x5, x4);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t8, 64);
		}
		let t9 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t10 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_t_ld`.
#[inline(never)]
pub(super) unsafe fn i107bf8d4a6a77064(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1: [uint32x4_t; 8] = lo(x2);
	let t2 = add64(cat_w(t0, [Z; 8]), cat_w(t1, [Z; 8]));
	x4 = i2e0e4e6c9f86c73e(l, lid0, live, x0, t2, x3);
	let t3: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = ia309bdc976f74080(l, lid0, live, (8u32).wrapping_mul(x3));
		t3 = and_r(x4, splat64(t4));
	}
	res = t3;
	return res;
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn i10aa12d03c3afb1b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((((0usize as *const u8)) as usize as u64));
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
	let t5: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = add64(x0, splat64(32u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((32u64) as u64 as usize));
	x2_8 = ieeaa495cb2751c60(l, lid0, live, t6, t7, x1);
	let t9 = add64(x0, splat64(8u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = add64(x0, splat64(32u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((32u64) as u64 as usize));
	x2_12 = ie953d231643409a4(l, lid0, live, t11, t12, x1);
	x2_16 = ((0i32) != 0);
	let mut t14 = [[0u8; 24]; 32];
	let t15 = words16(x2_0);
	let t16 = words8(x2_8);
	let t17 = words8(x2_12);
	for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8)); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `order_open_inner`.
#[inline(never)]
pub(super) unsafe fn i111d663eb0688a71(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 128]; 32];
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x12: u32 = 0;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = i3d60db828b02a516(l, lid0, live, arg0, arg1_w, arg2_w);
			let t41 = words8(live);
			for j in 0..32 { if t41[j] != 0 { core::ptr::copy(((t40.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 128); } }
			let t42 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t43: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
			let t45 = splat64(((arg0) as usize as u64));
			x11 = if7427150a26a82ee(l, lid0, live, t45, t44);
			let t46 = addrs_w(x11, live);
			let t47 = iota(0u32);
			let t48 = ix_on(live, t47);
			let t49 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *const u8, t48, 128);
			let t50 = ix_on(live, t47);
			let t51 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t50, 128);
			let t52 = splat(4u32);
			let t53 = mul_r(t52, t51);
			let t54 = add_r(t49, t53);
			let t55 = i161a2983fb23b35a(l, lid0, live, x11);
			let t56 = add_r(t54, t55);
			let t57 = cat_w(lo(t56), [Z; 8]);
			let t58 = i00c949f16db3b92a(l, lid0, live, arg5_w, 1u32, t57);
			let t59 = mvn_r(t58);
			let t60 = and_r(live, t59);
			{
				live = bic_r(live, t60);
			}
			if any(&live) {
				i67b4a3493b17f59b(l, lid0, live, x11);
				let t61 = i3d60db828b02a516(l, lid0, live, arg0, arg1_w, arg2_w);
				let t62 = words8(live);
				for j in 0..32 { if t62[j] != 0 { core::ptr::copy(((t61.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 128); } }
				let t63 = ix_on(live, t47);
				let t64 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *const u8, t63, 128);
				let t65 = ix_on(live, t47);
				let t66 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t65, 128);
				let t67: [uint32x4_t; 8] = lo(t66);
				let t68 = add64(x11, cat_w(t67, [Z; 8]));
				sta_u32(t68, live, t64);
				let t69 = ix_on(live, t47);
				let t70 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *const u8, t69, 128);
				let t71 = ix_on(live, t47);
				let t72 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t71, 128);
				let t73 = add_r(t72, t52);
				let t74: [uint32x4_t; 8] = lo(t73);
				let t75 = add64(x11, cat_w(t74, [Z; 8]));
				sta_u32(t75, live, t70);
				x12 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x12) < (4u32))) { break; }
					let t76 = ix_on(live, t47);
					let t77 = ld_u32((((x10.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x12) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t76, 128);
					let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t77[r], vdupq_n_u32(65535)));
					let t79 = ix_on(live, t47);
					let t80 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t79, 128);
					let t81: [uint32x4_t; 8] = lo(t80);
					let t82 = add64(x11, cat_w(t81, [Z; 8]));
					let t83 = add64(t82, splat64(8u64));
					let t84 = add64(t83, splat64((((2u32).wrapping_mul(x12)) as u64)));
					sta_u16(t84, live, t78);
					let t85 = x12;
					x12 = (x12).wrapping_add(1u32);
				}
				let t86 = ix_on(live, t47);
				let t87 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t86, 128);
				let t88 = ix_on(live, t47);
				let t89 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t88, 128);
				let t90 = splat(24u32);
				let t91 = add_r(t89, t90);
				let t92: [uint32x4_t; 8] = lo(t91);
				let t93 = add64(x11, cat_w(t92, [Z; 8]));
				sta_u32(t93, live, t87);
				let t94 = ix_on(live, t47);
				let t95 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t94, 128);
				let t96 = ix_on(live, t47);
				let t97 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t96, 128);
				let t98 = splat(28u32);
				let t99 = add_r(t97, t98);
				let t100: [uint32x4_t; 8] = lo(t99);
				let t101 = add64(x11, cat_w(t100, [Z; 8]));
				sta_u32(t101, live, t95);
				let t102 = ix_on(live, t47);
				let t103 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t102, 128);
				ifb4a740fdafe1cce(l, lid0, live, x11, t103);
			}
		}
	}
}

/// `k0_docs`.
#[inline(never)]
pub(super) unsafe fn i1430872f3bdc90eb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = lda_u64(x1, live);
	let t1: [uint32x4_t; 8] = lo(t0);
	let t2 = splat64(((arg0) as usize as u64));
	res = if7427150a26a82ee(l, lid0, live, t2, t1);
	return res;
}

/// `k0_pass_stmts_inner`.
#[inline(never)]
pub(super) unsafe fn i14aee19434a9f983(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg0) as usize as u64));
	let t28 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x15, splat(u32::MAX));
	let t30 = splat64(((arg2) as usize as u64));
	x16 = i0bb623d4d79eb659(l, lid0, splat(u32::MAX), arg0, t30);
	let t31 = addrs_w(x16, splat(u32::MAX));
	let t32 = splat64(((arg0) as usize as u64));
	let t33 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t32, t33);
	let t34 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	x19 = i394eac75ede6698c(l, lid0, splat(u32::MAX), x15, x18);
	let t35 = i3ca098e3b64bf091(l, lid0, splat(u32::MAX), x18);
	let t36 = cgt_r(x19, t0);
	let mut t37 = [Z; 8];
	let t38 = mvn_r(t36);
	{
		t37 = bsl_r(t36, x19, t37);
	}
	{
		let t39 = splat(1u32);
		t37 = bsl_r(t38, t39, t37);
	}
	let t40 = splat(40u32);
	let t41 = mul_r(t40, t37);
	let t42 = add_r(t35, t41);
	let t43 = splat64(((arg5) as usize as u64));
	let t44 = cat_w(lo(t42), [Z; 8]);
	let t45 = i707615113b2c9f41(l, lid0, splat(u32::MAX), t43, 2u32, t44);
	if !(t45) {
		return;
	}
	x20 = t0;
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t46 = splat(x21);
		let t47 = clt_r(t46, x13);
		if !(any(&t47)) { break; }
		let t48 = add64(x15, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x21))) as u64)));
		let t49: [usize; 32] = core::array::from_fn(|j| t29[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x21))) as u64)) as u64 as usize));
		let t50 = ldj_u32(|j| (t49[j] as *const u8) as *const u8);
		x20 = add_r(x20, t50);
		let t51 = x21;
		x21 = (x21).wrapping_add(1u32);
	}
	let t52 = icdd31180e52d8fa3(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x23 = i98000ec6418ffc60(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x24 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t53 = splat(x24);
		let t54 = clt_r(t53, x23);
		if !(any(&t54)) { break; }
		x25 = x9.wrapping_add(x24);
		let t55 = iota(x25);
		let t56 = clt_r(t55, x23);
		let mut t57: [uint32x4_t; 8] = t56;
		if any(&t56) {
			let t58 = iota(0u32);
			let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t58[r], vdupq_n_u32(168)));
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t58[r], vdupq_n_u32(168)));
			let t61 = cat_w(lo(t59), lo(t60));
			let t62 = add64(splat64((((t52.as_ptr() as *const u8)) as usize as u64)), t61);
			let t63 = cat_w(lo(t62), hi(t62));
			let t64 = ifdf6f5c18983262b(l, lid0, t56, t63, t55);
			t57 = bsl_r(t56, t64, t57);
		}
		x26 = t57;
		let mut t65 = [Z; 8];
		let t66 = mvn_r(x26);
		{
			let t67 = splat(1u32);
			t65 = bsl_r(x26, t67, t65);
		}
		{
			t65 = bsl_r(t66, t0, t65);
		}
		let t68 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), t65, x9, x10, arg8);
		let t69 = iota(0u32);
		x27_0 = ld_u32((t68.as_ptr() as *const u8) as *const u8, t69, 8);
		x27_4 = ld_u32((t68.as_ptr() as *const u8).wrapping_add(4) as *const u8, t69, 8);
		{
			let t70 = i3ca098e3b64bf091(l, lid0, x26, x18);
			let t71 = i394eac75ede6698c(l, lid0, x26, x15, x18);
			let t72 = splat(32u32);
			let t73 = mul_r(t72, t71);
			let t74 = add_r(t70, t73);
			let t75 = add_r(x20, x27_0);
			let t76 = splat(2u32);
			let t77 = mul_r(t76, t75);
			let t78 = add_r(t77, t0);
			let t79 = splat(4u32);
			let t80 = mul_r(t79, t78);
			let t81 = add_r(t74, t80);
			let t82: [uint32x4_t; 8] = lo(t81);
			let t83 = add64(x15, cat_w(t82, [Z; 8]));
			sta_u32(t83, x26, x13);
			let t84 = i3ca098e3b64bf091(l, lid0, x26, x18);
			let t85 = i394eac75ede6698c(l, lid0, x26, x15, x18);
			let t86 = mul_r(t72, t85);
			let t87 = add_r(t84, t86);
			let t88 = add_r(x20, x27_0);
			let t89 = mul_r(t76, t88);
			let t90 = splat(1u32);
			let t91 = add_r(t89, t90);
			let t92 = mul_r(t79, t91);
			let t93 = add_r(t87, t92);
			let t94: [uint32x4_t; 8] = lo(t93);
			let t95 = add64(x15, cat_w(t94, [Z; 8]));
			sta_u32(t95, x26, t55);
		}
		x20 = add_r(x20, x27_4);
		x24 = (x24).wrapping_add(x10);
	}
}

/// `cache_open_open_items_n`.
#[inline(always)]
pub(super) unsafe fn i14fa43374e97afce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[inline(never)]
pub(super) unsafe fn i151243135d8fd7aa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x4, mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [[Z; 8]; 9];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x1);
	x4 = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x5 = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = [Z; 8];
		x9 = i774826ea536c5459(l, lid0, live, x0, x4, &mut x8);
		x7_0 = sub_r(x9, x0);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 32];
		let t2 = words8(x7_0);
		let t3 = words8(x7_4);
		for j in 0..32 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..32 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x10 = i95a17e88e8279b5e(l, lid0, live, x0, x4);
	let t4 = splat(31u32);
	let t5 = ceq_r(x4, t4);
	let t6 = and_r(live, t5);
	{
		let t7 = words8(x5);
		stj_u32(t6, x10, |j| (arg8 as *mut u32).add(t7[j] as usize) as *mut u8);
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	if ((x6) <= (32u32)) {
		let t8 = splat(x6);
		let t9 = clt_r(x4, t8);
		let mut t10 = [Z; 8];
		let t11 = and_r(live, t9);
		let t12 = bic_r(live, t9);
		if any(&t11) {
			let t13 = ix_on(t11, x4);
			let t14 = arg8 as *const u32;
			let mut t15 = [Z; 8];
			let t16 = words8(t13);
			t15 = ldj_u32(|j| t14.add(t16[j] as usize) as *const u8);
			t10 = bsl_r(t11, t15, t10);
		}
		{
			let t17 = [Z; 8];
			t10 = bsl_r(t12, t17, t10);
		}
		x11 = t10;
		x12 = i95a17e88e8279b5e(l, lid0, live, x11, x4);
		let t18 = sub_r(x12, x11);
		let t19 = i8f398e0b44c7a106(l, lid0, live, t18, x5);
		let t20 = add_r(t19, x10);
		x7_0 = sub_r(t20, x0);
		x7_4 = i8f398e0b44c7a106(l, lid0, live, x12, t4);
	} else {
		let t21 = [Z; 8];
		let t22 = ceq_r(t0, t21);
		let t23 = and_r(live, t22);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x14) < (x6))) { break; }
				x15 = (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t23) { (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = (x13).wrapping_add(x15);
				let t24 = x14;
				x14 = (x14).wrapping_add(1u32);
			}
			if any(&t23) { (arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i5fd0095a33e0e8fd(l, lid0, live);
		let t25 = ix_on(live, x5);
		let t26 = arg8 as *const u32;
		let mut t27 = [Z; 8];
		let t28 = words8(t25);
		t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
		let t29 = add_r(t27, x10);
		x7_0 = sub_r(t29, x0);
		x7_4 = splat((arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	let mut t30 = [[0u8; 8]; 32];
	let t31 = words8(x7_0);
	let t32 = words8(x7_4);
	for j in 0..32 { (t30[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t31[j]); (t30[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t32[j]); }
	for j in 0..32 { { res[j] = (((t30.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `text_in`.
#[inline(never)]
pub(super) unsafe fn i1556cbaea1f1b6d9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [[Z; 8]; 2];
	let mut x3_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x3_0 = splat64((((0usize as *const u8)) as usize as u64));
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
	x3_16 = ((0i32) != 0);
	let mut t3 = [[0u8; 24]; 32];
	let t4 = words16(x3_0);
	let t5 = words8(x3_8);
	let t6 = words8(x3_12);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8)); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t6[j]); (t3[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t3[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t3[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t3[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rr_number`.
#[inline(never)]
pub(super) unsafe fn i15dd7f3f1bb8c2aa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i93348e91ec15e7a7(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	{
		let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = bic_r(live, t9);
	}
	if any(&live) {
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = add64(splat64(((x0b) as usize as u64)), t13);
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = ibf2760d840ca6527(l, lid0, live, t15, x1);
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
		let t26 = splat(((45i32) as u32));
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
		let t36 = splat(((43i32) as u32));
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
			let t44 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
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
				// Lanes part: each its own rounds.
				let t51 = clt_r(x4, x3_12);
				t50 = and_r(t50, t51);
				if !(any(&t50)) { break; }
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
					let t68 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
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
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t77, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t81 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(live, t81, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `cache_index_room`.
#[inline(never)]
pub(super) unsafe fn i161a2983fb23b35a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t1 = splat(2u32);
	x1 = mul_r(t1, t0);
	let t2 = ic0f0cd35414bbaff(l, lid0, live, x0);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(16u32);
		let t7 = cgt_r(x1, t6);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x1, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t8);
		let t13 = splat(32u32);
		let t14 = add_r(t13, t12);
		t3 = bsl_r(t4, t14, t3);
	}
	{
		let t15 = [Z; 8];
		t3 = bsl_r(t5, t15, t3);
	}
	res = t3;
	return res;
}

/// `semi_row`.
#[inline(never)]
pub(super) unsafe fn i1691fc4576bb4136(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg2: *const u8, x2: bool, x3: [uint32x4_t; 8], x4: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t0 = ib9306cf2fa62a21e(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i0572970afe3f5df6(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (((arg2.wrapping_add(48u64 as usize) as *const u32).read_unaligned()) != (0u32));
	let t2 = splat64(((arg0) as usize as u64));
	let t3 = splat(x5_0);
	x8 = iad0c74fbb21d76f3(l, lid0, live, t2, t3, x3);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat(x5_4);
	x9 = iad0c74fbb21d76f3(l, lid0, live, t4, t5, x3);
	let t6 = mvn_r(x9);
	let t7 = and_r(x8, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let mut t10 = splat(if !(x2) { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(((arg0) as usize as u64));
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
			let t14 = i196bcfb8995b5b01(l, lid0, t8, t11, t12, x3, t13);
			let t15 = i0f442304e67dd2b4(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r]));
			let t17 = splat(((((x7) as i32)) as u32));
			t10 = cne_r(t16, t17);
		}
		let mut t18 = [Z; 8];
		let t19 = and_r(t8, t10);
		let t20 = bic_r(t8, t10);
		{
			let t21 = splat(((-1i32) as u32));
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(((0i32) as u32));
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
			(*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let mut t27 = splat(if !(x2) { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(((arg0) as usize as u64));
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
				let t31 = i196bcfb8995b5b01(l, lid0, t25, t28, t29, x3, t30);
				let t32 = i0f442304e67dd2b4(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), t31);
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r]));
				let t34 = splat(((((x7) as i32)) as u32));
				t27 = cne_r(t33, t34);
			}
			let mut t35 = [Z; 8];
			let t36 = and_r(t25, t27);
			let t37 = bic_r(t25, t27);
			{
				let t38 = splat(((1i32) as u32));
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(((0i32) as u32));
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = bic_r(live, t25);
		}
		if any(&live) {
			let t40 = mvn_r(x8);
			let t41 = splat(if !(x2) { u32::MAX } else { 0 });
			let t42 = orr_r(t40, t41);
			let t43 = and_r(live, t42);
			{
				let t44 = splat(((0i32) as u32));
				res = bsl_r(t43, t44, res);
				live = bic_r(live, t43);
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t46 = splat64(((arg0) as usize as u64));
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
				x10 = i196bcfb8995b5b01(l, lid0, live, t46, t47, x3, t48);
				x11 = i0f442304e67dd2b4(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), x10);
				x12 = i0f442304e67dd2b4(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), x10);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r]));
				let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r]));
				let t51 = ceq_r(t49, t50);
				let t52 = and_r(live, t51);
				{
					let t53 = splat(((0i32) as u32));
					res = bsl_r(t52, t53, res);
					live = bic_r(live, t52);
				}
				if any(&live) {
					let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r]));
					let t55 = splat(((((x7) as i32)) as u32));
					let t56 = cne_r(t54, t55);
					let mut t57 = [Z; 8];
					let t58 = and_r(live, t56);
					let t59 = bic_r(live, t56);
					{
						let t60 = splat(((1i32) as u32));
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat(((-1i32) as u32));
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

/// `merge_ranges_items_n`.
#[inline(never)]
pub(super) unsafe fn i1758dbc7acce0078(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((0i32) != 0));
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t7, 40);
	let t9 = i07cae3d296f5f096(l, lid0, live, t5, t8);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	let t13 = i1a6450ccb336631b(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = [Z; 8];
		t14 = bsl_r(t15, t17, t14);
	}
	if any(&t16) {
		let t18 = i9225d9aea2f3d601(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t19 = splat(8u32);
		let t20 = add_r(t18, t19);
		let t21 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t22 = ix_on(t16, t6);
		let t23 = ld_u32((t21.as_ptr() as *const u8) as *const u8, t22, 184);
		let t24 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t25 = mul_r(t23, t24);
		let t26: [uint32x4_t; 8];
		let t27 = bits(&t16);
		if t27.count_ones() <= 2 {
			let t28 = words8(t20);
			let t29 = words8(t25);
			let mut t30 = [0u32; 32];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = splat(t28[j]);
				let t33 = splat(t29[j]);
				let t34 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t32, t33);
				t30[j] = vgetq_lane_u32::<0>(t34[0]);
			}
			t26 = regs8(t30);
		} else {
			t26 = i2c2ad28c3ac66fa3(l, lid0, t16, t20, t25);
		}
		t14 = bsl_r(t16, t26, t14);
	}
	res = t14;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
pub(super) unsafe fn i1764ee3f651ceb98(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = (20u32).wrapping_add((4u32).wrapping_mul(x2));
	res = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `merge_digests_items_inner`.
#[inline(never)]
pub(super) unsafe fn i17b89d050ec97bad(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i266a54157fe0d3ad(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i266a54157fe0d3ad(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i266a54157fe0d3ad(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i266a54157fe0d3ad(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_width`.
#[inline(always)]
pub(super) unsafe fn i17bbadc2c6bf636e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i93ea146c657b2597(l, lid0, live, x0, x1, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `consolidate_ranks_items_inner`.
#[inline(never)]
pub(super) unsafe fn i18259ac997ea246e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = iefd2d3f32f1b8c34(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = iefd2d3f32f1b8c34(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = iefd2d3f32f1b8c34(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = iefd2d3f32f1b8c34(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_sort_again`.
#[inline(never)]
pub(super) unsafe fn i1841cd4003c69111(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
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

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i196bcfb8995b5b01(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i4f121740ae25353c(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = iddf99353942c08dd(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i1981fef19e15b130(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
	x3 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t2, 24);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = idda34571213891e4(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !(any(&t4)) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !(any(&t10)) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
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
				let t27 = ia858903c87028707(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = ia858903c87028707(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = ia858903c87028707(l, lid0, live, x1, t35);
	return res;
}

/// `span_at`.
#[inline(never)]
pub(super) unsafe fn i1983d2922802057f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(!((x2).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(x1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64(((((x2) as i64)) as u64)));
	let t7: [uint32x4_t; 8] = lo(t1);
	let t8 = add64(cat_w(t7, [Z; 8]), t6);
	res = lo(t8);
	return res;
}

/// `refused`.
#[inline(never)]
pub(super) unsafe fn i1a6450ccb336631b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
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

/// `delta_stopped`.
#[inline(never)]
pub(super) unsafe fn i1a84ecdfbff114bd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64((90u64).wrapping_mul(4u64)));
	let t1 = lda_u32(t0, live);
	let t2 = [Z; 8];
	let t3 = cne_r(t1, t2);
	let t4 = add64(x0, splat64((91u64).wrapping_mul(4u64)));
	let t5 = lda_u32(t4, live);
	let t6 = cne_r(t5, t2);
	res = orr_r(t3, t6);
	return res;
}

/// `src_arity`.
#[inline(always)]
pub(super) unsafe fn i1b542b302d69b857(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_sign`.
#[inline(never)]
pub(super) unsafe fn i1bcaf7f851e93a68(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

