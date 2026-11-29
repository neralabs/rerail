//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_segments_inner`.
#[inline(never)]
pub(super) unsafe fn i1d39d1345b2061f5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((1i32) != 0));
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
			i35e9333c92df70f2(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, x9);
		}
	}
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn i1df80f2dc40b8e31(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = i6521578ba54439a8(l, lid0, live, x0, x3);
		x4 = ia5c74719052128a9(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = i6521578ba54439a8(l, lid0, t5, x0, x5);
			let t8 = i3ccc428766c0a165(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
			let t9 = and_r(t5, t8);
			{
				let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = bic_r(live, t9);
			}
			let t11 = and_r(t5, live);
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32(((t7.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t13, 64);
			}
			let t14 = and_r(t5, live);
			t5 = and_r(t5, live);
		}
		if any(&live) {
			let t15 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `k0_pass_scan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i1e04f2765a81c954(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = iabf8a19d797feadd(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = iabf8a19d797feadd(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = iabf8a19d797feadd(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = iabf8a19d797feadd(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i1e66e9afe86b634c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x5 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, (1u32).wrapping_add(x2), t0);
	x6 = i782cd39214e5e9d5(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = and_r(x3, t1);
	let t3 = mul_r(t2, x4);
	let t4 = i885df60e8180445f(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = and_r(t4, x6);
	let t5 = eq64(x7, x6);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	if any(&t7) {
		let t9: [uint32x4_t; 16];
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words16(x0);
			let t12 = words16(x1);
			let t13 = words8(x3);
			let mut t14 = [0u32; 64];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64((((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8)) as usize as u64));
				let t17 = splat64((((((t12[32 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8)) as usize as u64));
				let t18 = splat(t13[j]);
				let t19 = i513f896305560747(l, lid0, splat(u32::MAX), t16, t17, (x2).wrapping_add(1u32), t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t19[8]);
			}
			t9 = regs16(t14);
		} else {
			t9 = i513f896305560747(l, lid0, t7, x0, x1, (x2).wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `rr_child`.
#[inline(never)]
pub(super) unsafe fn i1e7126c0c8de1a5e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = idf6e021c1225d93c(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = id9880f17ee619070(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = and_r(t0, t5);
		{
			res = bsl_r(t6, x3, res);
			live = bic_r(live, t6);
		}
		let t7 = and_r(t0, live);
		x3 = i887486117567ae7f(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `ord_a1`.
#[inline(never)]
pub(super) unsafe fn i1e8991396e1139c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((92u64) as usize) as *const u8, t1, 128);
	let t3 = i9955f07181bb42fb(l, lid0, live, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32)));
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32((x0b).wrapping_add((116u64) as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32((x0b).wrapping_add((104u64) as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `cache_commit_commit_items_inner`.
#[inline(never)]
pub(super) unsafe fn i1f6254bdded7dd09(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i08c36dd80146bed0(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i08c36dd80146bed0(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = i08c36dd80146bed0(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i08c36dd80146bed0(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `text_hex`.
#[inline(never)]
pub(super) unsafe fn i1f7d6104ba746771(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: [uint32x4_t; 8] = lo(x1);
	let t2 = add64(x0, cat_w(t1, [Z; 8]));
	let t3 = lda_u8(t2, live);
	let t4 = splat(((43i32) as u32));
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
			// Lanes part: each its own rounds.
			let t13 = clt_r(x1, x2);
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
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

/// `ix_of`.
#[inline(never)]
pub(super) unsafe fn i1f937ad230ade49f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60, mut x2_64, mut x2_68, mut x2_72, mut x2_76, mut x2_80, mut x2_84, mut x2_88, mut x2_92, mut x2_96, mut x2_100, mut x2_104, mut x2_108, mut x2_112, mut x2_116, mut x2_120, mut x2_124, mut x2_128, mut x2_132, mut x2_136, mut x2_140, mut x2_144, mut x2_148, mut x2_152, mut x2_156, mut x2_160, mut x2_164, mut x2_168, mut x2_172, mut x2_176, mut x2_180, mut x2_184, mut x2_188, mut x2_192, mut x2_196] = [[Z; 8]; 50];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = i59cad0beffe4ce0c(l, lid0, live, x0b, x0i);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 184);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 184);
	let t4 = ix_on(live, t1);
	x2_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 184);
	let t5 = ix_on(live, t1);
	x2_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 184);
	let t6 = ix_on(live, t1);
	x2_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 184);
	let t7 = ix_on(live, t1);
	x2_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 184);
	let t8 = ix_on(live, t1);
	x2_24 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(24) as *const u8, t8, 184);
	let t9 = ix_on(live, t1);
	x2_28 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(28) as *const u8, t9, 184);
	let t10 = ix_on(live, t1);
	x2_32 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(32) as *const u8, t10, 184);
	let t11 = ix_on(live, t1);
	x2_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t11, 184);
	let t12 = ix_on(live, t1);
	x2_40 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40) as *const u8, t12, 184);
	let t13 = ix_on(live, t1);
	x2_44 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44) as *const u8, t13, 184);
	let t14 = ix_on(live, t1);
	x2_48 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48) as *const u8, t14, 184);
	let t15 = ix_on(live, t1);
	x2_52 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52) as *const u8, t15, 184);
	let t16 = ix_on(live, t1);
	x2_56 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56) as *const u8, t16, 184);
	let t17 = ix_on(live, t1);
	x2_60 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(60) as *const u8, t17, 184);
	let t18 = ix_on(live, t1);
	x2_64 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(64) as *const u8, t18, 184);
	let t19 = ix_on(live, t1);
	x2_68 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(68) as *const u8, t19, 184);
	let t20 = ix_on(live, t1);
	x2_72 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(72) as *const u8, t20, 184);
	let t21 = ix_on(live, t1);
	x2_76 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(76) as *const u8, t21, 184);
	let t22 = ix_on(live, t1);
	x2_80 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(80) as *const u8, t22, 184);
	let t23 = ix_on(live, t1);
	x2_84 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(84) as *const u8, t23, 184);
	let t24 = ix_on(live, t1);
	x2_88 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(88) as *const u8, t24, 184);
	let t25 = ix_on(live, t1);
	x2_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t25, 184);
	let t26 = ix_on(live, t1);
	x2_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t26, 184);
	let t27 = ix_on(live, t1);
	x2_100 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(100) as *const u8, t27, 184);
	let t28 = ix_on(live, t1);
	x2_104 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(104) as *const u8, t28, 184);
	let t29 = ix_on(live, t1);
	x2_108 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(108) as *const u8, t29, 184);
	let t30 = ix_on(live, t1);
	x2_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t30, 184);
	let t31 = ix_on(live, t1);
	x2_116 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(116) as *const u8, t31, 184);
	let t32 = ix_on(live, t1);
	x2_120 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t32, 184);
	let t33 = ix_on(live, t1);
	x2_124 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(124) as *const u8, t33, 184);
	let t34 = ix_on(live, t1);
	x2_128 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(128) as *const u8, t34, 184);
	let t35 = ix_on(live, t1);
	x2_132 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(132) as *const u8, t35, 184);
	let t36 = ix_on(live, t1);
	x2_136 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(136) as *const u8, t36, 184);
	let t37 = ix_on(live, t1);
	x2_140 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(140) as *const u8, t37, 184);
	let t38 = ix_on(live, t1);
	x2_144 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(144) as *const u8, t38, 184);
	let t39 = ix_on(live, t1);
	x2_148 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(148) as *const u8, t39, 184);
	let t40 = ix_on(live, t1);
	x2_152 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(152) as *const u8, t40, 184);
	let t41 = ix_on(live, t1);
	x2_156 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(156) as *const u8, t41, 184);
	let t42 = ix_on(live, t1);
	x2_160 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(160) as *const u8, t42, 184);
	let t43 = ix_on(live, t1);
	x2_164 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(164) as *const u8, t43, 184);
	let t44 = ix_on(live, t1);
	x2_168 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(168) as *const u8, t44, 184);
	let t45 = ix_on(live, t1);
	x2_172 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(172) as *const u8, t45, 184);
	let t46 = ix_on(live, t1);
	x2_176 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(176) as *const u8, t46, 184);
	let t47 = ix_on(live, t1);
	x2_180 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(180) as *const u8, t47, 184);
	x2_184 = i21aa605487e56a14(l, lid0, live, x1);
	x2_188 = iee18d63e4ba89977(l, lid0, live, x1, x2_184);
	let t48 = splat(8u32);
	let t49 = add_r(x2_184, t48);
	let t50: [uint32x4_t; 8] = lo(t49);
	let t51 = add64(x1, cat_w(t50, [Z; 8]));
	x2_192 = lda_u32(t51, live);
	x2_196 = splat(1u32);
	let mut t52 = live;
	loop {
		// Lanes part: each its own rounds.
		let t53 = clt_r(x2_196, x2_188);
		t52 = and_r(t52, t53);
		if !(any(&t52)) { break; }
		let t54 = splat(2u32);
		let t55 = mul_r(x2_196, t54);
		x2_196 = bsl_r(t52, t55, x2_196);
	}
	let mut t56 = [[0u8; 200]; 32];
	let t57 = words8(x2_0);
	let t58 = words8(x2_4);
	let t59 = words8(x2_8);
	let t60 = words8(x2_12);
	let t61 = words8(x2_16);
	let t62 = words8(x2_20);
	let t63 = words8(x2_24);
	let t64 = words8(x2_28);
	let t65 = words8(x2_32);
	let t66 = words8(x2_36);
	let t67 = words8(x2_40);
	let t68 = words8(x2_44);
	let t69 = words8(x2_48);
	let t70 = words8(x2_52);
	let t71 = words8(x2_56);
	let t72 = words8(x2_60);
	let t73 = words8(x2_64);
	let t74 = words8(x2_68);
	let t75 = words8(x2_72);
	let t76 = words8(x2_76);
	let t77 = words8(x2_80);
	let t78 = words8(x2_84);
	let t79 = words8(x2_88);
	let t80 = words8(x2_92);
	let t81 = words8(x2_96);
	let t82 = words8(x2_100);
	let t83 = words8(x2_104);
	let t84 = words8(x2_108);
	let t85 = words8(x2_112);
	let t86 = words8(x2_116);
	let t87 = words8(x2_120);
	let t88 = words8(x2_124);
	let t89 = words8(x2_128);
	let t90 = words8(x2_132);
	let t91 = words8(x2_136);
	let t92 = words8(x2_140);
	let t93 = words8(x2_144);
	let t94 = words8(x2_148);
	let t95 = words8(x2_152);
	let t96 = words8(x2_156);
	let t97 = words8(x2_160);
	let t98 = words8(x2_164);
	let t99 = words8(x2_168);
	let t100 = words8(x2_172);
	let t101 = words8(x2_176);
	let t102 = words8(x2_180);
	let t103 = words8(x2_184);
	let t104 = words8(x2_188);
	let t105 = words8(x2_192);
	let t106 = words8(x2_196);
	for j in 0..32 { (t56[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t57[j]); (t56[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t58[j]); (t56[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t59[j]); (t56[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t60[j]); (t56[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t61[j]); (t56[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t62[j]); (t56[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t63[j]); (t56[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t64[j]); (t56[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t65[j]); (t56[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t66[j]); (t56[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t67[j]); (t56[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t68[j]); (t56[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t69[j]); (t56[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t70[j]); (t56[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t71[j]); (t56[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t72[j]); (t56[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(t73[j]); (t56[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(t74[j]); (t56[j].as_mut_ptr().add(72) as *mut u32).write_unaligned(t75[j]); (t56[j].as_mut_ptr().add(76) as *mut u32).write_unaligned(t76[j]); (t56[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(t77[j]); (t56[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(t78[j]); (t56[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(t79[j]); (t56[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(t80[j]); (t56[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(t81[j]); (t56[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(t82[j]); (t56[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(t83[j]); (t56[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(t84[j]); (t56[j].as_mut_ptr().add(112) as *mut u32).write_unaligned(t85[j]); (t56[j].as_mut_ptr().add(116) as *mut u32).write_unaligned(t86[j]); (t56[j].as_mut_ptr().add(120) as *mut u32).write_unaligned(t87[j]); (t56[j].as_mut_ptr().add(124) as *mut u32).write_unaligned(t88[j]); (t56[j].as_mut_ptr().add(128) as *mut u32).write_unaligned(t89[j]); (t56[j].as_mut_ptr().add(132) as *mut u32).write_unaligned(t90[j]); (t56[j].as_mut_ptr().add(136) as *mut u32).write_unaligned(t91[j]); (t56[j].as_mut_ptr().add(140) as *mut u32).write_unaligned(t92[j]); (t56[j].as_mut_ptr().add(144) as *mut u32).write_unaligned(t93[j]); (t56[j].as_mut_ptr().add(148) as *mut u32).write_unaligned(t94[j]); (t56[j].as_mut_ptr().add(152) as *mut u32).write_unaligned(t95[j]); (t56[j].as_mut_ptr().add(156) as *mut u32).write_unaligned(t96[j]); (t56[j].as_mut_ptr().add(160) as *mut u32).write_unaligned(t97[j]); (t56[j].as_mut_ptr().add(164) as *mut u32).write_unaligned(t98[j]); (t56[j].as_mut_ptr().add(168) as *mut u32).write_unaligned(t99[j]); (t56[j].as_mut_ptr().add(172) as *mut u32).write_unaligned(t100[j]); (t56[j].as_mut_ptr().add(176) as *mut u32).write_unaligned(t101[j]); (t56[j].as_mut_ptr().add(180) as *mut u32).write_unaligned(t102[j]); (t56[j].as_mut_ptr().add(184) as *mut u32).write_unaligned(t103[j]); (t56[j].as_mut_ptr().add(188) as *mut u32).write_unaligned(t104[j]); (t56[j].as_mut_ptr().add(192) as *mut u32).write_unaligned(t105[j]); (t56[j].as_mut_ptr().add(196) as *mut u32).write_unaligned(t106[j]); }
	for j in 0..32 { { res[j] = (((t56.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `sk_page_remove`.
#[inline(never)]
pub(super) unsafe fn i1f9d178f2a174124(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = iaaaebcf6db95ecd5(l, lid0, live, x0, x1);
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

/// `ukl_tg_reduce64`.
#[inline(never)]
pub(super) unsafe fn i1fba102d1e29b74c(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8_x4: *const u8) -> [uint32x4_t; 16] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = iota(x2);
	x5 = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x6 = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x7 = (x3).checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		let t1 = ic927169779220621(l, lid0, x1, x8);
		x1 = ie71897ca453534d2(l, lid0, x0, x1, t1);
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	let t2 = [Z; 8];
	let t3 = ceq_r(x5, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x1);
		let t5 = splat(2u32);
		let t6 = mul_r(t5, x6);
		let t7 = words8(t6);
		stj_u32(t3, t4, |j| (arg8_x4 as *mut u32).add(t7[j] as usize) as *mut u8);
		let t8 = shr64(x1, ((32u64) as u32));
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10 = mul_r(t5, x6);
		let t11 = splat(1u32);
		let t12 = add_r(t10, t11);
		let t13 = words8(t12);
		stj_u32(t3, t9, |j| (arg8_x4 as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x9 = splat64(((((((arg8_x4.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x4.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))));
	x10 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x10) < (x7))) { break; }
		let t14: u64 = ((((((arg8_x4.wrapping_add((((((2u32).wrapping_mul(x10)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x4.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
		let t15 = splat64(t14);
		x9 = i7b7c85acc02c2f8d(l, lid0, x0, x9, t15);
		let t16 = x10;
		x10 = (x10).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i1fc32c184b033fbb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 4160);
	i54d201653c56da02(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 4160);
	res = i541d022b206bafb5(l, lid0, live, t4, x1, x2);
	return res;
}

/// `clif_rows_len`.
#[inline(never)]
pub(super) unsafe fn i1fcb4fc3c4652dbc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = add64(x0, splat64(x2));
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `merge_xpasses_items_n`.
#[inline(never)]
pub(super) unsafe fn i20861abbe526db76(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t18 = ix_on(t16, t6);
		let t19 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t18, 64);
		let t20 = i8f5c2dc3a8947b95(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t21 = splat(24u32);
		let t22 = ief2a7f47b6ddd250(l, lid0, t16, t19, t21, t20);
		let t23 = ix_on(t16, t6);
		let t24 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t23, 64);
		let t25 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t26 = ix_on(t16, t6);
		let t27 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t26, 184);
		let t28 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t29 = mul_r(t27, t28);
		let t30 = splat(32u32);
		let t31 = ief2a7f47b6ddd250(l, lid0, t16, t24, t30, t29);
		let t32 = add_r(t22, t31);
		t14 = bsl_r(t16, t32, t14);
	}
	res = t14;
	return res;
}

/// `semi_change_semi_items_n`.
#[inline(always)]
pub(super) unsafe fn i208a905d179fe71c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atoms_end`.
#[inline(never)]
pub(super) unsafe fn i20bffeb4f84fc5fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i0f08257cb9130a5f(l, lid0, live, x0, 64u32, 8u32);
	let t1 = mul64(splat64(8u64), x1);
	let t2 = add64(splat64(t0), t1);
	let t3 = cat_w(live, live);
	let t4 = and_r(t2, t3);
	let t5 = add64(splat64(((a0) as usize as u64)), t4);
	res = lda_u64(t5, live);
	return res;
}

/// `due_to_merge`.
#[inline(never)]
pub(super) unsafe fn i219d514c88e18084(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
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
		// Lanes part: each its own rounds.
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x5, t2);
		t0 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r]));
		if !(any(&t0)) { break; }
		x6 = if7427150a26a82ee(l, lid0, t0, x0, x5);
		let t4 = addrs_w(x6, t0);
		let t5 = add64(x6, splat64(360u64));
		let t6: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((360u64) as u64 as usize));
		let t7 = ldj_u32(|j| (t6[j] as *const u8) as *const u8);
		let t8 = add64(x6, splat64(364u64));
		let t9: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((364u64) as u64 as usize));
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
			let t19 = i6521578ba54439a8(l, lid0, t16, x0, x5);
			let t20 = iota(0u32);
			let t21 = ix_on(t16, t20);
			x5 = ld_u32(((t19.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t21, 64);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r]));
	}
	if any(&live) {
		res = bsl_w(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `rows_rel`.
#[inline(always)]
pub(super) unsafe fn i21aa605487e56a14(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `consolidate_stats_inner`.
#[inline(never)]
pub(super) unsafe fn i2202423eef604728(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib8fc55fb9ed5af71(l, lid0, splat(u32::MAX), arg0, t27, t28, ((1i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	let t39 = splat64(((arg0) as usize as u64));
	let t40 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t41 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t39, t40);
	let t42 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t43 = ia870210322eed996(l, lid0, splat(u32::MAX), (t29.as_ptr() as *const u8), 0u32);
	let t44 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t33, 184);
	let t45 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t35.as_ptr() as *const u8), 0u32);
	let t46 = mul_r(t44, t45);
	let t47 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t41, t42, t46);
	let t48 = i9225d9aea2f3d601(l, lid0, splat(u32::MAX), (t29.as_ptr() as *const u8), 0u32);
	let t49 = i5b6da504ba9f24fe(l, lid0, splat(u32::MAX), x17, t48);
	i254fcb9a3dea4baf(l, lid0, x17, (t47.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, x13, x9, x10, arg8_x7);
}

/// `order_passes_inner`.
#[inline(never)]
pub(super) unsafe fn i22101befda8d5db1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			x11 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t45 = addrs_w(x11, live);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t47, 128);
			let t49 = i3473e545efdb0029(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t50 = i1e8991396e1139c2(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t51 = ix_on(live, t46);
			let t52 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t51, 128);
			i774dbd4e1a9496fd(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, x11, t48, x11, t49, t50, t52, x9);
		}
	}
}

/// `ukl_tg_reduce64`.
#[inline(never)]
pub(super) unsafe fn i22254226292b0afd(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8) -> [uint32x4_t; 16] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0 = iota(x2);
	x5 = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x6 = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x7 = (x3).checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		let t1 = ic927169779220621(l, lid0, x1, x8);
		x1 = ie71897ca453534d2(l, lid0, x0, x1, t1);
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	let t2 = [Z; 8];
	let t3 = ceq_r(x5, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x1);
		let t5 = splat(2u32);
		let t6 = mul_r(t5, x6);
		let t7 = words8(t6);
		stj_u32(t3, t4, |j| (arg8 as *mut u32).add(t7[j] as usize) as *mut u8);
		let t8 = shr64(x1, ((32u64) as u32));
		let t9: [uint32x4_t; 8] = lo(t8);
		let t10 = mul_r(t5, x6);
		let t11 = splat(1u32);
		let t12 = add_r(t10, t11);
		let t13 = words8(t12);
		stj_u32(t3, t9, |j| (arg8 as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x9 = splat64(((((((arg8.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))));
	x10 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x10) < (x7))) { break; }
		let t14: u64 = ((((((arg8.wrapping_add((((((2u32).wrapping_mul(x10)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
		let t15 = splat64(t14);
		x9 = i7b7c85acc02c2f8d(l, lid0, x0, x9, t15);
		let t16 = x10;
		x10 = (x10).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `parts_seal`.
#[inline(never)]
pub(super) unsafe fn i23aa696f2bdfa23e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		// Lanes part: each its own rounds.
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
		x3 = lda_u64(t3, t0);
		x4 = splat(x2);
		let mut t4 = t0;
		loop {
			// Lanes part: each its own rounds.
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
			if !(any(&t4)) { break; }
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
		x2 = (x2).wrapping_add(1u32);
	}
	let t38 = [Z; 8];
	x5 = t38;
	x6 = 0u32;
	let mut t39 = live;
	loop {
		// Lanes part: each its own rounds.
		let t40 = splat(x6);
		let t41 = clt_r(t40, x1);
		t39 = and_r(t39, t41);
		if !(any(&t39)) { break; }
		let t42 = ceq_r(x5, t38);
		let t43 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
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
			let t57 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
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
		x6 = (x6).wrapping_add(1u32);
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

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i24022a8e87342935(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x2.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x4, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i0f08257cb9130a5f(l, lid0, live, x0, 88u32, 1u32);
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
				let t12 = i20bffeb4f84fc5fd(l, lid0, splat(u32::MAX), x0, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i20bffeb4f84fc5fd(l, lid0, t3, x0, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i20bffeb4f84fc5fd(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		// Lanes part: each its own rounds.
		let t14 = icf1f1509d6a8377f(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = [Z; 8];
		let t16 = cne_r(t14, t15);
		let t17 = splat(4294967295u32);
		let t18 = cne_r(x8, t17);
		let t19 = and_r(t16, t18);
		t13 = and_r(t13, t19);
		if !(any(&t13)) { break; }
		x9 = 0u32;
		let mut t20 = t13;
		loop {
			// Lanes part: each its own rounds.
			let t21 = splat(x9);
			let t22 = clt_r(t21, x8);
			t20 = and_r(t20, t22);
			if !(any(&t20)) { break; }
			let t23 = ge64(x4, x5);
			let t24 = add64(splat64(x3), x4);
			let t25 = cat_w(t20, t20);
			let t26 = and_r(t24, t25);
			let t27 = add64(splat64(((a1) as usize as u64)), t26);
			let t28 = lda_u8(t27, t20);
			let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t30 = splat(255u32);
			let t31 = and_r(t29, t30);
			let t32 = cne_r(t28, t31);
			let t33 = orr_r(t23, t32);
			let t34 = and_r(t20, t33);
			{
				let t35 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = bic_r(live, t34);
			}
			let t36 = and_r(t20, live);
			let t37 = x9;
			x9 = (x9).wrapping_add(1u32);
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

/// `sk_add`.
#[inline(never)]
pub(super) unsafe fn i243947473c052255(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x7] = [[Z; 8]; 2];
	let [mut x3, mut x9] = [[Z; 16]; 2];
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i819cc91ca6ba0719(l, lid0, live, x1);
	x4 = icf173f8932790d5f(l, lid0, live, x3);
	x5 = if87e9d37db1b46a0(l, lid0, live, x3);
	let t0 = add64(x0, splat64(80u64));
	let t1: [uint32x4_t; 8] = lo(x4);
	let t2 = add64(t0, cat_w(t1, [Z; 8]));
	let t3 = lda_u8(t2, live);
	let t4 = splat(x5);
	let t5 = cgt_r(t4, t3);
	let t6 = and_r(t5, live);
	if any(&t6) {
		let t7 = add64(x0, splat64(80u64));
		let t8: [uint32x4_t; 8] = lo(x4);
		let t9 = add64(t7, cat_w(t8, [Z; 8]));
		let t10 = splat(((((x5) as u8)) as u32));
		sta_u8(t9, live, t10);
	}
	let t11 = add64(x0, splat64(8u64));
	let t12 = lda_u64(t11, live);
	let t13 = eq64(t12, splat64(3u64));
	let t14 = and_r(t13, live);
	if any(&t14) {
		let t15 = add64(x0, splat64(51536u64));
		let t16 = i2de9ff3b0177a601(l, lid0, live, x4, x5);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t16[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t16[r]));
		let t19 = cat_w(t17, t18);
		let t20 = add64(t15, t19);
		let t21 = lda_u32(t20, live);
		let t22 = splat(((x2) as u32));
		let t23 = add_r(t21, t22);
		sta_u32(t20, live, t23);
	}
	let t24 = splat64(((((x2) as i64)) as u64));
	i48fbc30fa6886ba1(l, lid0, live, x0, x3, t24);
	let t25 = addrs_w(x0, live);
	let t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27 = add64(t26, splat64(x2));
	sta_u64(x0, live, t27);
	let t28 = add64(x0, splat64(8u64));
	let t29: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((8u64) as u64 as usize));
	let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
	let t31 = eq64(t30, splat64(2u64));
	let t32 = and_r(t31, live);
	if any(&t32) {
		let t33 = ie0a46ac87e9a4b7b(l, lid0, live, x0, x1, x2);
		if t33 {
			return;
		}
		i98021750544c2fd9(l, lid0, live, x0);
		x6 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t34 = add64(x0, splat64(48u64));
			let t35: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((48u64) as u64 as usize));
			let t36 = ldj_u64(|j| (t35[j] as *const u8) as *const u8);
			let t37 = lt64(splat64(((x6) as u64)), t36);
			let t38 = and_r(t37, live);
			if !(any(&t38)) { break; }
			let t39 = add64(x0, splat64(18768u64));
			let t40: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((18768u64) as u64 as usize));
			let t41 = add64(t39, splat64((((x6) as u64)).wrapping_mul(16u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t40[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t43 = add64(t41, splat64((0u64).wrapping_mul(8u64)));
			let t44: [usize; 32] = core::array::from_fn(|j| t42[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
			let t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
			let t46 = ne64(t45, splat64(((-1i64) as u64)));
			let t47 = add64(x0, splat64(18768u64));
			let t48: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((18768u64) as u64 as usize));
			let t49 = add64(t47, splat64((((x6) as u64)).wrapping_mul(16u64)));
			let t50: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t51 = add64(t49, splat64((1u64).wrapping_mul(8u64)));
			let t52: [usize; 32] = core::array::from_fn(|j| t50[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
			let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
			let t54 = lt64s(splat64(((0i64) as u64)), t53);
			let t55 = and_r(t46, t54);
			let t56 = and_r(t55, live);
			if any(&t56) {
				let t57 = add64(x0, splat64(18768u64));
				let t58: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((18768u64) as u64 as usize));
				let t59 = add64(t57, splat64((((x6) as u64)).wrapping_mul(16u64)));
				let t60: [usize; 32] = core::array::from_fn(|j| t58[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t61 = add64(t59, splat64((0u64).wrapping_mul(8u64)));
				let t62: [usize; 32] = core::array::from_fn(|j| t60[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
				let t63 = ldj_u64(|j| (t62[j] as *const u8) as *const u8);
				let t64 = add64(x0, splat64(18768u64));
				let t65: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((18768u64) as u64 as usize));
				let t66 = add64(t64, splat64((((x6) as u64)).wrapping_mul(16u64)));
				let t67: [usize; 32] = core::array::from_fn(|j| t65[j].wrapping_add(((((x6) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t68 = add64(t66, splat64((1u64).wrapping_mul(8u64)));
				let t69: [usize; 32] = core::array::from_fn(|j| t67[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
				let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
				i8c54232eb05d9dc9(l, lid0, live, x0, t63, t70);
			}
			let t71 = x6;
			x6 = (x6).wrapping_add(1u32);
		}
		let t72 = splat64(x2);
		i8c54232eb05d9dc9(l, lid0, live, x0, x1, t72);
		iddb294e798da60a6(l, lid0, live, x0);
	} else {
		let t73 = add64(x0, splat64(8u64));
		let t74: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((8u64) as u64 as usize));
		let t75 = ldj_u64(|j| (t74[j] as *const u8) as *const u8);
		let t76 = eq64(t75, splat64(1u64));
		let t77 = and_r(t76, live);
		if any(&t77) {
			let t78 = i5f12cfc23a61b623(l, lid0, live, x0, x1, x2);
			if t78 {
				return;
			}
			let t79 = i7f54ce1435ba8d27(l, lid0, live, x1);
			let t80 = add64(x0, splat64(32u64));
			let t81: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((32u64) as u64 as usize));
			let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
			let t83 = lt64(t82, splat64(1024u64));
			x7 = and_r(t79, t83);
			let t84 = and_r(x7, live);
			if any(&t84) {
				ibf92febd3aae6df2(l, lid0, live, x0);
			} else {
				i98021750544c2fd9(l, lid0, live, x0);
			}
			x8 = 0u32;
			let mut t85 = live;
			loop {
				// Lanes part: each its own rounds.
				let t86 = splat(if ((x8) < (4096u32)) { u32::MAX } else { 0 });
				t85 = and_r(t85, t86);
				if !(any(&t85)) { break; }
				let mut t87 = [Z; 8];
				let t88 = add64(x0, splat64(2384u64));
				let t89: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((2384u64) as u64 as usize));
				let t90 = add64(t88, splat64((((x8) as u64)).wrapping_mul(4u64)));
				let t91: [usize; 32] = core::array::from_fn(|j| t89[j].wrapping_add(((((x8) as u64)).wrapping_mul(4u64)) as u64 as usize));
				let t92 = ldj_u32(|j| (t91[j] as *const u8) as *const u8);
				x9 = cat_w(lo(t92), [Z; 8]);
				let t93 = eq64(x9, splat64(0u64));
				let t94 = and_r(t93, t85);
				if any(&t94) {
					t87 = orr_r(t87, t85);
				}
				let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t85[r], live[r]), t87[r]));
				if any(&t95) {
					let t96 = and_r(x7, t85);
					if any(&t96) {
						let t97 = add64(x0, splat64(24u64));
						let t98: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((24u64) as u64 as usize));
						let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
						let t100 = add64(t99, splat64(((((x8) as i64)) as u64)));
						i7eaaba2fde60dbe7(l, lid0, t85, x0, t100, x9);
					} else {
						let t101 = add64(x0, splat64(24u64));
						let t102: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((24u64) as u64 as usize));
						let t103 = ldj_u64(|j| (t102[j] as *const u8) as *const u8);
						let t104 = add64(t103, splat64(((((x8) as i64)) as u64)));
						i8c54232eb05d9dc9(l, lid0, t85, x0, t104, x9);
					}
				}
				let t105 = and_r(t85, live);
				let t106 = x8;
				x8 = (x8).wrapping_add(1u32);
			}
			let t107 = and_r(x7, live);
			if any(&t107) {
				let t108 = ie0a46ac87e9a4b7b(l, lid0, live, x0, x1, x2);
			} else {
				let t109 = splat64(x2);
				i8c54232eb05d9dc9(l, lid0, live, x0, x1, t109);
				iddb294e798da60a6(l, lid0, live, x0);
			}
		} else {
			let t110 = add64(x0, splat64(8u64));
			let t111: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add((8u64) as u64 as usize));
			let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
			let t113 = eq64(t112, splat64(0u64));
			let t114 = and_r(t113, live);
			if any(&t114) {
				let t115 = iec7a7d7252a587f1(l, lid0, live, x0, x1, ((x2) as i64));
				let t116 = mvn_r(t115);
				let t117 = and_r(t116, live);
				if any(&t117) {
					ife30d074291cb953(l, lid0, live, x0, x1, x2);
				}
			}
		}
	}
}

/// `consolidate_segments_items_inner`.
#[inline(never)]
pub(super) unsafe fn i244e0069c2123fe3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i5fcf0c53db787fa0(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i5fcf0c53db787fa0(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i5fcf0c53db787fa0(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i5fcf0c53db787fa0(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `phase_stats`.
#[inline(never)]
pub(super) unsafe fn i254fcb9a3dea4baf(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [[Z; 8]; 6];
	let [mut x13, mut x14, mut x16] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = iota(x2i);
		let t1 = ld_u32(((x2b).wrapping_add((12u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t2 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t3 = mul_r(t1, t2);
		let t4 = cge_r(x8, t3);
		if !(any(&t4)) { break; }
		let t5 = ld_u32(((x2b).wrapping_add((12u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t6 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t0, 36);
		let t7 = mul_r(t5, t6);
		x8 = sub_r(x8, t7);
		let t8 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let t9 = iota(x2i);
	let t10 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t9, 36);
	let mut t11x = [0u32; 32];
	let mut t11y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..32 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x9 = [vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4)), vld1q_u32(t11x.as_ptr().add(8)), vld1q_u32(t11x.as_ptr().add(12)), vld1q_u32(t11x.as_ptr().add(16)), vld1q_u32(t11x.as_ptr().add(20)), vld1q_u32(t11x.as_ptr().add(24)), vld1q_u32(t11x.as_ptr().add(28))];
	let t12 = ld_u32(((x2b).wrapping_add((24u64) as usize)).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t9, 36);
	let mut t13x = [0u32; 32];
	let mut t13y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
	x10 = [vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))];
	let t14 = ld_u32((x2b).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t9, 36);
	x11 = iee18d63e4ba89977(l, lid0, splat(u32::MAX), x0, t14);
	let t15 = splat(1u32);
	let t16 = add_r(x10, t15);
	let t17 = splat(1024u32);
	let t18 = mul_r(t16, t17);
	let t19 = clt_r(t18, x11);
	let mut t20 = [Z; 8];
	let t21 = mvn_r(t19);
	{
		let t22 = add_r(x10, t15);
		let t23 = mul_r(t22, t17);
		t20 = bsl_r(t19, t23, t20);
	}
	{
		t20 = bsl_r(t21, x11, t20);
	}
	x12 = t20;
	x13 = splat64(((9223372036854775807i64) as u64));
	x14 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
	let t24 = mul_r(x10, t17);
	let t25 = iota(x4);
	x15 = add_r(t24, t25);
	let mut t26 = live;
	loop {
		// Lanes part: each its own rounds.
		let t27 = clt_r(x15, x12);
		t26 = and_r(t26, t27);
		if !(any(&t26)) { break; }
		let t28 = ix_on(t26, t9);
		let t29 = ld_u32((x2b).wrapping_add(((((x7) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t28, 36);
		x16 = i069f9b512b1f611d(l, lid0, t26, x0, t29, x15, x9);
		let t30 = lt64s(x16, x13);
		let mut t31 = [Z; 16];
		let t32 = and_r(t26, t30);
		let t33 = bic_r(t26, t30);
		{
			t31 = bsl_w(t32, x16, t31);
		}
		{
			t31 = bsl_w(t33, x13, t31);
		}
		x13 = bsl_w(t26, t31, x13);
		let t34 = lt64s(x14, x16);
		let mut t35 = [Z; 16];
		let t36 = and_r(t26, t34);
		let t37 = bic_r(t26, t34);
		{
			t35 = bsl_w(t36, x16, t35);
		}
		{
			t35 = bsl_w(t37, x14, t35);
		}
		x14 = bsl_w(t26, t35, x14);
		let t38 = and_r(t26, live);
		let t39 = splat(x5);
		x15 = add_r(x15, t39);
	}
	x13 = i1fba102d1e29b74c(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i1fba102d1e29b74c(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if false {
		let t40 = iota(x1i);
		let t41 = ld_u64(x1b as *const u8, t40, 40);
		let t42 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t40, 40);
		let t43 = splat(16u32);
		let t44 = mul_r(t43, x3);
		let t45 = add_r(t42, t44);
		let t46: [uint32x4_t; 8] = lo(t45);
		let t47 = add64(t41, cat_w(t46, [Z; 8]));
		staf_u64(t47, x13);
		let t48 = ld_u64(x1b as *const u8, t40, 40);
		let t49 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t40, 40);
		let t50 = mul_r(t43, x3);
		let t51 = add_r(t49, t50);
		let t52 = splat(8u32);
		let t53 = add_r(t51, t52);
		let t54: [uint32x4_t; 8] = lo(t53);
		let t55 = add64(t48, cat_w(t54, [Z; 8]));
		staf_u64(t55, x14);
	} else if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t56 = [Z; 8];
		let t57 = cne_r(t25, t56);
		let t58 = and_r(live, t57);
		{
			live = bic_r(live, t58);
		}
		if any(&live) {
			let t59 = iota(x1i);
			let t60 = ix_on(live, t59);
			let t61 = ld_u64(x1b as *const u8, t60, 40);
			let t62 = ix_on(live, t59);
			let t63 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t62, 40);
			let t64 = splat(16u32);
			let t65 = mul_r(t64, x3);
			let t66 = add_r(t63, t65);
			let t67: [uint32x4_t; 8] = lo(t66);
			let t68 = add64(t61, cat_w(t67, [Z; 8]));
			sta_u64(t68, live, x13);
			let t69 = ix_on(live, t59);
			let t70 = ld_u64(x1b as *const u8, t69, 40);
			let t71 = ix_on(live, t59);
			let t72 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t71, 40);
			let t73 = mul_r(t64, x3);
			let t74 = add_r(t72, t73);
			let t75 = splat(8u32);
			let t76 = add_r(t74, t75);
			let t77: [uint32x4_t; 8] = lo(t76);
			let t78 = add64(t70, cat_w(t77, [Z; 8]));
			sta_u64(t78, live, x14);
		}
	}
}

/// `order_rank_items_inner`.
#[inline(never)]
pub(super) unsafe fn i256101936a265ccc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i0264c8c01363146b(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i0264c8c01363146b(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i0264c8c01363146b(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i0264c8c01363146b(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `atoms_span`.
#[inline(never)]
pub(super) unsafe fn i259c5b2d5cdd4e9a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 16);
	x3 = add64(t2, splat64(((x1) as u64)));
	let t3 = and_r(x3, splat64(!((((x2).wrapping_sub(1u32)) as u64))));
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 16);
	let t6 = add64(t5, x3);
	let t7 = lda_u32(t6, live);
	let t8 = sx64(t7);
	let t9 = mul64(t8, splat64(((((x2) as i64)) as u64)));
	res = add64(t3, t9);
	return res;
}

/// `merge_digests_items_n`.
#[inline(never)]
pub(super) unsafe fn i266a54157fe0d3ad(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((0i32) != 0));
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_36 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36) as *const u8, t4, 40);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t7 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t8 = i07cae3d296f5f096(l, lid0, live, t7, x6_36);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = i1a6450ccb336631b(l, lid0, live, (t8.as_ptr() as *const u8), 0u32);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		let t16 = [Z; 8];
		t13 = bsl_r(t14, t16, t13);
	}
	if any(&t15) {
		let t17 = i8f5c2dc3a8947b95(l, lid0, t15, (t8.as_ptr() as *const u8), 0u32);
		let t18 = splat(64u32);
		let t19 = add_r(t17, t18);
		let t20 = splat(1u32);
		let t21 = sub_r(t19, t20);
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t21[r], vdupq_n_s32(-6)));
		t13 = bsl_r(t15, t22, t13);
	}
	res = t13;
	return res;
}

/// `refuse`.
#[inline(always)]
pub(super) unsafe fn i271033618fbe2cdf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = [Z; 8];
	let t5 = splat(x1);
	let t6 = ie0d74a39cec436d4(l, lid0, live, t3, t4, t5);
}

/// `order_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn i27c9e286896222f0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_112, mut x6_120] = [[Z; 8]; 3];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ica7389230d298e3d(l, lid0, live, arg0, t0, t1);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_92 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(92) as *const u8, t4, 128);
	let t5 = ix_on(live, t3);
	x6_112 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(112) as *const u8, t5, 128);
	let t6 = ix_on(live, t3);
	let t7 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(120) as *const u8, t6, 128);
	x6_120 = tst_r(t7, t7);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x7, live);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, x6_120);
	let t13 = bic_r(live, x6_120);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15: [uint32x4_t; 8];
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words16(x7);
			let t18 = words8(x6_112);
			let t19 = words8(x6_92);
			let mut t20 = [0u32; 32];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = splat64((((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8)) as usize as u64));
				let t23 = splat(t18[j]);
				let t24 = splat(t19[j]);
				let t25 = ief2a7f47b6ddd250(l, lid0, splat(u32::MAX), t22, t23, t24);
				t20[j] = vgetq_lane_u32::<0>(t25[0]);
			}
			t15 = regs8(t20);
		} else {
			t15 = ief2a7f47b6ddd250(l, lid0, t13, x7, x6_112, x6_92);
		}
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `ix_place_pass`.
#[inline(never)]
pub(super) unsafe fn i2860ca4a605641d4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7576c41317915b29(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x7);
	let t4 = add_r(x8, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x3, cat_w(t5, [Z; 8]));
	let t7 = lda_u32(t6, live);
	let t8 = add64(x1, splat64(((x2) as u64)));
	let t9 = lda_u32(t8, live);
	let t10 = i91ea3e29f8da40af(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `clif_rel_get`.
#[inline(never)]
pub(super) unsafe fn i28d4ae83c05f4777(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [[Z; 8]; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [[Z; 16]; 17];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = [Z; 8];
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = add64(x0, splat64((x5).wrapping_add(144u64)));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r]));
	let t4 = splat(((0i32) as u32));
	let t5 = cne_r(x15, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		let mut t7 = live;
		let mut t8 = [Z; 8];
		loop {
			// Lanes part: each its own rounds.
			let t9 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			t7 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r]));
			if !(any(&t7)) { break; }
			let mut t10 = [Z; 8];
			let t11 = add64(x10, splat64(8u64));
			let t12 = add64(x0, t11);
			x17 = lda_u32(t12, t7);
			let t13 = add64(x10, splat64(144u64));
			let t14 = add64(x0, t13);
			let t15 = lda_u64(t14, t7);
			x13 = bsl_w(t7, t15, x13);
			let t16 = clt_r(x6, x17);
			x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r]));
			let t17 = ne64(x13, splat64(0u64));
			x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t17[r]));
			let t18 = and_r(x18, x19);
			x20 = core::array::from_fn(|r| vandq_u32(t18[r], vdupq_n_u32(255)));
			let t19 = cne_r(x20, t4);
			let t20 = and_r(t19, t7);
			if any(&t20) {
				let t21 = add64(x10, splat64(4u64));
				let t22 = add64(x0, t21);
				let t23 = lda_u32(t22, t7);
				x21 = bsl_r(t7, t23, x21);
				let t24 = splat(64u32);
				let t25 = and_r(x21, t24);
				x22 = bsl_r(t7, t25, x22);
				let t26 = cne_r(x22, t0);
				let mut t27 = [Z; 16];
				let t28 = and_r(t7, t26);
				let t29 = bic_r(t7, t26);
				{
					let t30 = splat64(x8);
					t27 = bsl_w(t28, t30, t27);
				}
				{
					t27 = bsl_w(t29, x10, t27);
				}
				x23 = bsl_w(t7, t27, x23);
				let t31 = add64(x23, x13);
				x24 = bsl_w(t7, t31, x24);
				let t32 = add64(x10, splat64(152u64));
				let t33 = add64(x0, t32);
				let t34 = lda_u64(t33, t7);
				x25 = bsl_w(t7, t34, x25);
				let t35 = add64(x10, splat64(160u64));
				let t36 = add64(x0, t35);
				let t37 = lda_u32(t36, t7);
				x26 = bsl_r(t7, t37, x26);
				let t38 = ne64(x25, splat64(0u64));
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r]));
				x27 = bsl_r(t7, t39, x27);
				let t40 = clt_r(x6, x26);
				let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
				x28 = bsl_r(t7, t41, x28);
				let t42 = and_r(x27, x28);
				let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t42[r], vdupq_n_u32(255)));
				x29 = bsl_r(t7, t43, x29);
				let t44 = add64(x10, x25);
				x30 = bsl_w(t7, t44, x30);
				let t45 = cne_r(x29, t4);
				let mut t46 = [Z; 16];
				let t47 = and_r(t7, t45);
				let t48 = bic_r(t7, t45);
				{
					t46 = bsl_w(t47, x30, t46);
				}
				{
					t46 = bsl_w(t48, x24, t46);
				}
				x31 = bsl_w(t7, t46, x31);
				x32 = bsl_w(t7, x31, x32);
				x10 = bsl_w(t7, x32, x10);
				t10 = orr_r(t10, t7);
			} else {
				x33 = bsl_w(t7, x10, x33);
				x34 = bsl_r(t7, x17, x34);
				x11 = bsl_w(t7, x33, x11);
				x12 = bsl_r(t7, x34, x12);
				t8 = orr_r(t8, t7);
			}
		}
		x35 = sub_r(x6, x12);
		x36 = add64(x11, splat64(40u64));
		x37 = idb9d60b620bcb90c(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t49 = add64(x0, splat64((x5).wrapping_add(8u64)));
		x39 = lda_u32(t49, live);
		x40 = sub_r(x6, x39);
		x41 = (x5).wrapping_add(40u64);
		let t50 = splat64(x41);
		x42 = idb9d60b620bcb90c(l, lid0, live, x0, t50, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `consolidate_sort_items_inner`.
#[inline(never)]
pub(super) unsafe fn i28f7421a8706f4cd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i61270e4e9c52be2b(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i61270e4e9c52be2b(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i61270e4e9c52be2b(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i61270e4e9c52be2b(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `sk_decode_cleared`.
#[inline(never)]
pub(super) unsafe fn i29458a7eb7d2f591(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x4 = if00e7c0889ee5f01(l, lid0, live, x0, x1, x2, x3, ((1i32) != 0));
	let t0 = mvn_r(x4);
	let t1 = and_r(t0, live);
	if any(&t1) {
		i0ae8706c63335b20(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `live_row`.
#[inline(never)]
pub(super) unsafe fn i2980b51c9be9fa72(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = i6521578ba54439a8(l, lid0, t0, t5, x3);
		x5 = i90df1006cd6043b5(l, lid0, t0, x0b, x0i, (t6.as_ptr() as *const u8), 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = and_r(t0, t7);
		let mut t9: [uint32x4_t; 8] = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 40);
			let t12 = icbc704b6673d45ff(l, lid0, t8, t11, x1, x5);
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
			x3 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t16, 64);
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

