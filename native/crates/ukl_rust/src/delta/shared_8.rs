//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i68e4a083831a1a80(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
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
	x6 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = i2c1faffbd69db481(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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

/// `state_layers`.
#[inline(never)]
pub(super) unsafe fn i69470ab68bd773ee(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = splat(x1);
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x4, t0);
		let t2 = splat(if ((x3) < (65u32)) { u32::MAX } else { 0 });
		let t3 = and_r(t1, t2);
		if !(any(&t3)) { break; }
		let t4 = x3;
		x3 = (x3).wrapping_add(1u32);
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = if8422deec4cd9356(l, lid0, splat(u32::MAX), t5, x4);
		for j in 0..32 { { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), ((x2b).wrapping_add(((((t4) as u64)).wrapping_mul(64u64)) as usize) as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(4160)) as *mut u8, 64); } }
		let t7 = iota(x2i);
		x4 = ld_u32(((x2b).wrapping_add((((((x3).wrapping_sub(1u32)) as u64)).wrapping_mul(64u64)) as usize)).wrapping_add((40u64) as usize) as *const u8, t7, 4160);
	}
	res = x3;
	return res;
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn i6b54f6785999debc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = idb9d60b620bcb90c(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `merge_sketch_inner`.
#[inline(never)]
pub(super) unsafe fn i6b85d5e21c67eebc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	let t29 = ib8fc55fb9ed5af71(l, lid0, splat(u32::MAX), arg0, t27, t28, ((0i32) != 0));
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
	let t40 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t41 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t39, t40);
	ie4df052e24c40353(l, lid0, (t29.as_ptr() as *const u8), 0u32, x17, t41, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i6bbbc0db070e134c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i2f10dfb0c9cfc788(l, lid0, live, x0, x1, x2);
	let t1 = if8422deec4cd9356(l, lid0, live, x0, t0);
	res = i8472aaf2028e7d63(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `replaced_one`.
#[inline(never)]
pub(super) unsafe fn i6bed05573687f7ee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, x6: [uint32x4_t; 16], x7: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t0 = i1bcaf7f851e93a68(l, lid0, live, x2, x3);
	let t1 = splat(((0i32) as u32));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r])));
	let t3 = and_r(live, t2);
	{
		let t4 = [Z; 8];
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = [Z; 8];
		let t6 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
		let t7 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = i05924abd50d6772b(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			// Lanes part: each its own rounds.
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = and_r(t15, t17);
			if !(any(&t15)) { break; }
			let t18 = ie7a815c3d5ba00b4(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = and_r(t15, t18);
			{
				res = bsl_r(t19, t5, res);
				live = bic_r(live, t19);
			}
			let t20 = and_r(t15, live);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t23);
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = i05924abd50d6772b(l, lid0, t20, t25);
			t15 = and_r(t15, live);
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
				let t27 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t31);
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = i05924abd50d6772b(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					// Lanes part: each its own rounds.
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = and_r(t34, t36);
					if !(any(&t34)) { break; }
					let t37 = ie7a815c3d5ba00b4(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = and_r(t34, t37);
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = and_r(t39, t38);
						if any(&t40) {
							x12 = 0u32;
							loop {
								// Rounds of one condition: every lane goes on.
								if !(((x12) < (x4))) { break; }
								let t41 = add_r(x7, x10);
								let t42 = splat64(((arg0) as usize as u64));
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = ib4f1bfca9c455cc6(l, lid0, t38, t42, t43, x11, t44);
								id90aa6635912d5e6(l, lid0, t38, x6, t41, x12, t45);
								let t46 = x12;
								x12 = (x12).wrapping_add(1u32);
							}
							let t47 = add_r(x7, x10);
							let t48 = splat(((-1i32) as u32));
							i8354c0011105e940(l, lid0, t38, x6, t47, t48);
						}
						let t49 = x10;
						x10 = sub_r(x10, t38);
					}
					let t50 = and_r(t34, live);
					let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t53);
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = i05924abd50d6772b(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = if4695f1dfdeae7e0(l, lid0, live, arg0, x1);
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x13) < (x14))) { break; }
					let t56 = splat64(((arg0) as usize as u64));
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = i1df80f2dc40b8e31(l, lid0, live, t56, t57, t58);
					let t60 = and_r(live, t59);
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = and_r(t61, t60);
						if any(&t62) {
							x15 = 0u32;
							loop {
								// Rounds of one condition: every lane goes on.
								if !(((x15) < (x4))) { break; }
								let t63 = add_r(x7, x10);
								let t64 = splat64(((arg0) as usize as u64));
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = ib4f1bfca9c455cc6(l, lid0, t60, t64, t65, t66, t67);
								id90aa6635912d5e6(l, lid0, t60, x6, t63, x15, t68);
								let t69 = x15;
								x15 = (x15).wrapping_add(1u32);
							}
							let t70 = add_r(x7, x10);
							let t71 = splat(((-1i32) as u32));
							i8354c0011105e940(l, lid0, t60, x6, t70, t71);
						}
						let t72 = x10;
						x10 = sub_r(x10, t60);
					}
					let t73 = x13;
					x13 = (x13).wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = and_r(t74, live);
			if any(&t75) {
				x16 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x16) < (x4))) { break; }
					let t76 = add_r(x7, x10);
					let t77 = splat(x16);
					let t78 = i660936b70cfa89db(l, lid0, live, x2, x3, t77);
					id90aa6635912d5e6(l, lid0, live, x6, t76, x16, t78);
					let t79 = x16;
					x16 = (x16).wrapping_add(1u32);
				}
				let t80 = add_r(x7, x10);
				let t81 = splat(((1i32) as u32));
				i8354c0011105e940(l, lid0, live, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = add_r(x10, t82);
			res = bsl_r(live, t83, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `replaced_one`.
#[inline(never)]
pub(super) unsafe fn i6c10bb2506b2ee2d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, x6: [uint32x4_t; 16], x7: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t0 = i1bcaf7f851e93a68(l, lid0, live, x2, x3);
	let t1 = splat(((0i32) as u32));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r])));
	let t3 = and_r(live, t2);
	{
		let t4 = [Z; 8];
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = [Z; 8];
		let t6 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
		let t7 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = i05924abd50d6772b(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			// Lanes part: each its own rounds.
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = and_r(t15, t17);
			if !(any(&t15)) { break; }
			let t18 = ie7a815c3d5ba00b4(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = and_r(t15, t18);
			{
				res = bsl_r(t19, t5, res);
				live = bic_r(live, t19);
			}
			let t20 = and_r(t15, live);
			let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
			let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t23);
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = i05924abd50d6772b(l, lid0, t20, t25);
			t15 = and_r(t15, live);
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i660936b70cfa89db(l, lid0, live, x2, x3, t5);
				let t27 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t31);
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = i05924abd50d6772b(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					// Lanes part: each its own rounds.
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = and_r(t34, t36);
					if !(any(&t34)) { break; }
					let t37 = ie7a815c3d5ba00b4(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = and_r(t34, t37);
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = and_r(t38, t39);
						if any(&t40) {
							x12 = 0u32;
							loop {
								// Rounds of one condition: every lane goes on.
								if !(((x12) < (x4))) { break; }
								let t41 = add_r(x7, x10);
								let t42 = splat64(((arg0) as usize as u64));
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = ib4f1bfca9c455cc6(l, lid0, t40, t42, t43, x11, t44);
								id90aa6635912d5e6(l, lid0, t40, x6, t41, x12, t45);
								let t46 = x12;
								x12 = (x12).wrapping_add(1u32);
							}
							let t47 = add_r(x7, x10);
							let t48 = splat(((-1i32) as u32));
							i8354c0011105e940(l, lid0, t40, x6, t47, t48);
						}
						let t49 = x10;
						x10 = sub_r(x10, t38);
					}
					let t50 = and_r(t34, live);
					let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112)));
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112)));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t53);
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = i05924abd50d6772b(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = if4695f1dfdeae7e0(l, lid0, live, arg0, x1);
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x13) < (x14))) { break; }
					let t56 = splat64(((arg0) as usize as u64));
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = i1df80f2dc40b8e31(l, lid0, live, t56, t57, t58);
					let t60 = and_r(live, t59);
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = and_r(t60, t61);
						if any(&t62) {
							x15 = 0u32;
							loop {
								// Rounds of one condition: every lane goes on.
								if !(((x15) < (x4))) { break; }
								let t63 = add_r(x7, x10);
								let t64 = splat64(((arg0) as usize as u64));
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = ib4f1bfca9c455cc6(l, lid0, t62, t64, t65, t66, t67);
								id90aa6635912d5e6(l, lid0, t62, x6, t63, x15, t68);
								let t69 = x15;
								x15 = (x15).wrapping_add(1u32);
							}
							let t70 = add_r(x7, x10);
							let t71 = splat(((-1i32) as u32));
							i8354c0011105e940(l, lid0, t62, x6, t70, t71);
						}
						let t72 = x10;
						x10 = sub_r(x10, t60);
					}
					let t73 = x13;
					x13 = (x13).wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = and_r(live, t74);
			{
				x16 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x16) < (x4))) { break; }
					let t76 = add_r(x7, x10);
					let t77 = splat(x16);
					let t78 = i660936b70cfa89db(l, lid0, t75, x2, x3, t77);
					id90aa6635912d5e6(l, lid0, t75, x6, t76, x16, t78);
					let t79 = x16;
					x16 = (x16).wrapping_add(1u32);
				}
				let t80 = add_r(x7, x10);
				let t81 = splat(((1i32) as u32));
				i8354c0011105e940(l, lid0, t75, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = add_r(x10, t82);
			res = bsl_r(live, t83, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `clif_f16_view`.
#[inline(always)]
pub(super) unsafe fn i6c6c446851864115(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	res = (*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	return res;
}

/// `merge_segments_items_n`.
#[inline(never)]
pub(super) unsafe fn i6c7e4a3a36182b56(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	res = x6_36;
	return res;
}

/// `ukl_atomic_max`.
#[inline(always)]
pub(super) unsafe fn i6c8027679f02557e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_max((t1[j] as u32), Relaxed) as u32; } }
	return res;
}

/// `k0_item`.
#[inline(never)]
pub(super) unsafe fn i6d40704abe345f83(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: &mut [[uint32x4_t; 16]; 25], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x1, splat64((2u64).wrapping_mul(4u64)));
	let t1 = lda_u32(t0, live);
	let t2 = splat64(((arg0) as usize as u64));
	x6 = i335cdf2d5e145d93(l, lid0, live, t2, t1);
	let t3 = addrs_w(x6, live);
	x7 = i0bb623d4d79eb659(l, lid0, live, arg0, x2);
	let t4 = addrs_w(x7, live);
	let t5 = add64(x1, splat64((13u64).wrapping_mul(4u64)));
	let t6 = lda_u32(t5, live);
	let t7 = splat64(((arg0) as usize as u64));
	x8 = i335cdf2d5e145d93(l, lid0, live, t7, t6);
	let t8 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	let t9 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t10 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t11 = splat(32u32);
	let t12 = mul_r(t11, t10);
	let t13 = add_r(t9, t12);
	let t14 = splat(2u32);
	let t15 = mul_r(t14, x3);
	let t16 = [Z; 8];
	let t17 = add_r(t15, t16);
	let t18 = splat(4u32);
	let t19 = mul_r(t18, t17);
	let t20 = add_r(t13, t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = add64(x6, cat_w(t21, [Z; 8]));
	let t23 = lda_u32(t22, live);
	(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t23, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t24 = if776546995c2e081(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t25 = iota(0u32);
	let t26 = ix_on(live, t25);
	let t27 = ld_u64((t24.as_ptr() as *const u8) as *const u8, t26, 168);
	(*x4)[0] = bsl_w(live, t27, (*x4)[0]);
	let t28 = ix_on(live, t25);
	let t29 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(8) as *const u8, t28, 168);
	(*x4)[1] = bsl_w(live, t29, (*x4)[1]);
	let t30 = ix_on(live, t25);
	let t31 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(16) as *const u8, t30, 168);
	(*x4)[2] = bsl_w(live, t31, (*x4)[2]);
	let t32 = ix_on(live, t25);
	let t33 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(24) as *const u8, t32, 168);
	(*x4)[3] = bsl_w(live, t33, (*x4)[3]);
	let t34 = ix_on(live, t25);
	let t35 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(32) as *const u8, t34, 168);
	(*x4)[4] = bsl_w(live, t35, (*x4)[4]);
	let t36 = ix_on(live, t25);
	let t37 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(40) as *const u8, t36, 168);
	(*x4)[5] = bsl_w(live, t37, (*x4)[5]);
	let t38 = ix_on(live, t25);
	let t39 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(48) as *const u8, t38, 168);
	(*x4)[6] = bsl_w(live, t39, (*x4)[6]);
	let t40 = ix_on(live, t25);
	let t41 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(56) as *const u8, t40, 168);
	(*x4)[7] = bsl_w(live, t41, (*x4)[7]);
	let t42 = ix_on(live, t25);
	let t43 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(64) as *const u8, t42, 168);
	(*x4)[8] = bsl_w(live, t43, (*x4)[8]);
	let t44 = ix_on(live, t25);
	let t45 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(72) as *const u8, t44, 168);
	(*x4)[9] = bsl_w(live, t45, (*x4)[9]);
	let t46 = ix_on(live, t25);
	let t47 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(80) as *const u8, t46, 168);
	(*x4)[10] = bsl_w(live, t47, (*x4)[10]);
	let t48 = ix_on(live, t25);
	let t49 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(88) as *const u8, t48, 168);
	(*x4)[11] = bsl_w(live, t49, (*x4)[11]);
	let t50 = ix_on(live, t25);
	let t51 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(96) as *const u8, t50, 168);
	(*x4)[12] = bsl_w(live, t51, (*x4)[12]);
	let t52 = ix_on(live, t25);
	let t53 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(104) as *const u8, t52, 168);
	(*x4)[13] = bsl_w(live, t53, (*x4)[13]);
	let t54 = ix_on(live, t25);
	let t55 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(112) as *const u8, t54, 168);
	(*x4)[14] = bsl_w(live, t55, (*x4)[14]);
	let t56 = ix_on(live, t25);
	let t57 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(120) as *const u8, t56, 168);
	(*x4)[15] = bsl_w(live, t57, (*x4)[15]);
	let t58 = ix_on(live, t25);
	let t59 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(128) as *const u8, t58, 168);
	(*x4)[16] = bsl_w(live, t59, (*x4)[16]);
	let t60 = ix_on(live, t25);
	let t61 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(136) as *const u8, t60, 168);
	(*x4)[17] = bsl_w(live, t61, (*x4)[17]);
	let t62 = ix_on(live, t25);
	let t63 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(144) as *const u8, t62, 168);
	(*x4)[18] = bsl_w(live, t63, (*x4)[18]);
	let t64 = ix_on(live, t25);
	let t65 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(152) as *const u8, t64, 168);
	(*x4)[19] = bsl_w(live, t65, (*x4)[19]);
	let t66 = ix_on(live, t25);
	let t67 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(160) as *const u8, t66, 168);
	(*x4)[20] = bsl_w(live, t67, (*x4)[20]);
	let t68 = ie796b11575408d11(l, lid0, live, x7, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	(*x4)[21] = bsl_w(live, t68, (*x4)[21]);
	let t69 = add64(x6, splat64(384u64));
	let t70: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((384u64) as u64 as usize));
	let t71 = ldj_u32(|j| (t70[j] as *const u8) as *const u8);
	let t72 = cat_w(lo(t71), [Z; 8]);
	(*x4)[22] = bsl_w(live, t72, (*x4)[22]);
	let t73 = add64(x6, splat64(388u64));
	let t74: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((388u64) as u64 as usize));
	let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
	let t76 = cat_w(lo(t75), [Z; 8]);
	(*x4)[23] = bsl_w(live, t76, (*x4)[23]);
	let t77 = add64(x6, splat64(392u64));
	let t78: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((392u64) as u64 as usize));
	let t79 = ldj_u32(|j| (t78[j] as *const u8) as *const u8);
	let t80 = cat_w(lo(t79), [Z; 8]);
	(*x4)[24] = bsl_w(live, t80, (*x4)[24]);
	let t81 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t82 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t83 = mul_r(t11, t82);
	let t84 = add_r(t81, t83);
	let t85 = mul_r(t14, x3);
	let t86 = splat(1u32);
	let t87 = add_r(t85, t86);
	let t88 = mul_r(t18, t87);
	let t89 = add_r(t84, t88);
	let t90: [uint32x4_t; 8] = lo(t89);
	let t91 = add64(x6, cat_w(t90, [Z; 8]));
	res = lda_u32(t91, live);
	return res;
}

/// `consolidate_open_inner`.
#[inline(never)]
pub(super) unsafe fn i6d760fbe1b51d698(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	i7243ecff7e6dfd01(l, lid0, (t35.as_ptr() as *const u8), 0u32, x9, x10, arg8);
	let t39 = iota(x9);
	let t40 = cne_r(t39, t0);
	let t41 = mvn_r(t40);
	let mut t42: [uint32x4_t; 8] = t40;
	if any(&t41) {
		let t43 = i1a6450ccb336631b(l, lid0, t41, (t35.as_ptr() as *const u8), 0u32);
		t42 = bsl_r(t41, t43, t42);
	}
	{
		live = bic_r(live, t42);
	}
	if any(&live) {
		let t44 = splat64(((arg0) as usize as u64));
		let t45 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t46 = i335cdf2d5e145d93(l, lid0, live, t44, t45);
		let t47 = ix_on(live, t33);
		let t48 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
		let t49 = ia870210322eed996(l, lid0, live, (t29.as_ptr() as *const u8), 0u32);
		let t50 = ix_on(live, t33);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i700a268a2eaa4296(l, lid0, live, (t35.as_ptr() as *const u8), 0u32);
		let t53 = mul_r(t51, t52);
		let t54 = i543239df0bdaf391(l, lid0, live, t46, t48, t53);
		i892f787e3b40d840(l, lid0, live, (t29.as_ptr() as *const u8), 0u32, (t35.as_ptr() as *const u8), 0u32, x17, (t54.as_ptr() as *const u8), 0u32, 3u32, arg5);
		let t55 = splat64(((arg5) as usize as u64));
		let t56 = i1a84ecdfbff114bd(l, lid0, live, t55);
		let t57 = mvn_r(t56);
		let t58 = and_r(t57, live);
		if any(&t58) {
			let t59 = ieaf7b6b0948fa158(l, lid0, live, (t29.as_ptr() as *const u8), 0u32, x17);
			i4ee7fd571732c05d(l, lid0, live, x17, (t59.as_ptr() as *const u8), 0u32, arg5);
		}
	}
}

/// `rr_entry`.
#[inline(never)]
pub(super) unsafe fn i6d7e42dec22524fa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = iad81d0833781dc49(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(336u32);
	let t5 = add_r(t4, t3);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64((*x0)[3], cat_w(t6, [Z; 8]));
	res = lda_u32(t7, live);
	return res;
}

/// `sk_vput`.
#[inline(never)]
pub(super) unsafe fn i6db058e1c7ba1d1b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = ge64(x2, splat64(128u64));
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = orr_r(x2, splat64(128u64));
		let t3: [uint32x4_t; 8] = lo(t2);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255)));
		let t5 = x1;
		x1 = sub_r(x1, t0);
		let t6: [uint32x4_t; 8] = lo(t5);
		let t7 = add64(x0, cat_w(t6, [Z; 8]));
		sta_u8(t7, t0, t4);
		let t8 = and_r(t0, live);
		let t9 = shr64(x2, ((7u64) as u32));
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

/// `clif_f16_length`.
#[inline(always)]
pub(super) unsafe fn i6e3fb49af8f703a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i7333baa1428770ba(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `stat_items`.
#[inline(never)]
pub(super) unsafe fn i6e6b453e20e54496(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t1, 36);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t3, 36);
	let t5 = mul_r(t2, t4);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *const u8, t6, 36);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *const u8, t8, 36);
	let t10 = mul_r(t7, t9);
	let t11 = add_r(t5, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *const u8, t12, 36);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *const u8, t14, 36);
	let t16 = mul_r(t13, t15);
	res = add_r(t11, t16);
	return res;
}

/// `kill_less`.
#[inline(never)]
pub(super) unsafe fn i6ea70dedc8a0a76c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x1);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t12, 16);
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
		let t24 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t23, 16);
		let t25 = mul_r(t5, x1);
		let t26 = add_r(t24, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t22, cat_w(t27, [Z; 8]));
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t31, 16);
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

/// `delta_touch`.
#[inline(always)]
pub(super) unsafe fn i6ec9e45baf2c6f17(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = i4495698c5e742f9c(l, lid0, live, x0, t2);
	}
}

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn i6f2a6b6b49b16ad8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = and_r(live, t5);
		if any(&t6) {
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
			let t8 = splat(192u32);
			let t9 = orr_r(t8, t7);
			let t10 = splat(63u32);
			let t11 = and_r(x0, t10);
			let t12 = orr_r(t0, t11);
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32(((8u32) & 31) as i32)));
			let t14 = orr_r(t9, t13);
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = and_r(live, t17);
			if any(&t18) {
				let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t20 = splat(224u32);
				let t21 = orr_r(t20, t19);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t23 = splat(63u32);
				let t24 = and_r(t22, t23);
				let t25 = orr_r(t0, t24);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t27 = orr_r(t21, t26);
				let t28 = and_r(x0, t23);
				let t29 = orr_r(t0, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t31 = orr_r(t27, t30);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = bic_r(live, t18);
			}
			if any(&live) {
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
				let t34 = splat(240u32);
				let t35 = orr_r(t34, t33);
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t37 = splat(63u32);
				let t38 = and_r(t36, t37);
				let t39 = orr_r(t0, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t41 = orr_r(t35, t40);
				let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t43 = and_r(t42, t37);
				let t44 = orr_r(t0, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t46 = orr_r(t41, t45);
				let t47 = and_r(x0, t37);
				let t48 = orr_r(t0, t47);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32(((24u32) & 31) as i32)));
				let t50 = orr_r(t46, t49);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `merge_count_inner`.
#[inline(never)]
pub(super) unsafe fn i6f732854f691e786(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [[Z; 8]; 8];
	let [mut x17, mut x16_0] = [[Z; 16]; 2];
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
	let t29 = ib8fc55fb9ed5af71(l, lid0, splat(u32::MAX), arg0, t27, t28, ((0i32) != 0));
	let t30 = iota(0u32);
	x15_36 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(36) as *const u8, t30, 40);
	let t31 = splat64(((arg0) as usize as u64));
	let t32 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t33 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t31, t32);
	let t34 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t33, x15_36);
	x16_0 = ld_u64((t34.as_ptr() as *const u8) as *const u8, t30, 64);
	let t35 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(24) as *const u8, t30, 64);
	x16_28 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(28) as *const u8, t30, 64);
	x16_32 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(32) as *const u8, t30, 64);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x20) < (64u32))) { break; }
		let t39 = splat(64u32);
		let t40 = mul_r(x13, t39);
		let t41 = splat(x20);
		let t42 = add_r(t40, t41);
		let t43 = iota(x9);
		x21 = add_r(t42, t43);
		let t44 = clt_r(x21, x15_36);
		let t45 = iota(x9.wrapping_add(x20));
		let t46 = clt_r(t45, t39);
		let t47 = and_r(t46, t44);
		let mut t48 = [Z; 8];
		let t49 = mvn_r(t47);
		{
			let t50 = splat(4u32);
			let t51 = mul_r(t50, x21);
			let t52 = add_r(x16_24, t51);
			let t53: [uint32x4_t; 8] = lo(t52);
			let t54 = add64(x16_0, cat_w(t53, [Z; 8]));
			let t55 = lda_u32(t54, t47);
			t48 = bsl_r(t47, t55, t48);
		}
		{
			let t56 = splat(((0i32) as u32));
			t48 = bsl_r(t49, t56, t48);
		}
		x22 = t48;
		let t57 = splat(((0i32) as u32));
		let t58 = cne_r(x22, t57);
		let mut t59 = [Z; 8];
		let t60 = mvn_r(t58);
		{
			let t61 = splat(1u32);
			t59 = bsl_r(t58, t61, t59);
		}
		{
			t59 = bsl_r(t60, t0, t59);
		}
		let t62 = if51a790d983f2876(l, lid0, splat(u32::MAX), t59, x9, x10, arg8);
		x18 = (x18).wrapping_add(t62);
		let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t57[r])));
		let mut t64 = [Z; 8];
		let t65 = mvn_r(t63);
		{
			let t66 = splat(1u32);
			t64 = bsl_r(t63, t66, t64);
		}
		{
			t64 = bsl_r(t65, t0, t64);
		}
		let t67 = if51a790d983f2876(l, lid0, splat(u32::MAX), t64, x9, x10, arg8);
		x19 = (x19).wrapping_add(t67);
		x20 = (x20).wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t68 = splat(4u32);
		let t69 = mul_r(t68, x13);
		let t70 = add_r(x16_28, t69);
		let t71: [uint32x4_t; 8] = lo(t70);
		let t72 = add64(x16_0, cat_w(t71, [Z; 8]));
		let t73 = splat(x18);
		staf_u32(t72, t73);
		let t74 = mul_r(t68, x13);
		let t75 = add_r(x16_32, t74);
		let t76: [uint32x4_t; 8] = lo(t75);
		let t77 = add64(x16_0, cat_w(t76, [Z; 8]));
		let t78 = splat(x19);
		staf_u32(t77, t78);
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t79 = iota(x9);
		let t80 = ceq_r(t79, t0);
		let t81 = and_r(live, t80);
		{
			let t82 = splat(4u32);
			let t83 = mul_r(t82, x13);
			let t84 = add_r(x16_28, t83);
			let t85: [uint32x4_t; 8] = lo(t84);
			let t86 = add64(x16_0, cat_w(t85, [Z; 8]));
			let t87 = splat(x18);
			sta_u32(t86, t81, t87);
			let t88 = mul_r(t82, x13);
			let t89 = add_r(x16_32, t88);
			let t90: [uint32x4_t; 8] = lo(t89);
			let t91 = add64(x16_0, cat_w(t90, [Z; 8]));
			let t92 = splat(x19);
			sta_u32(t91, t81, t92);
		}
	}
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

/// `reach`.
#[inline(never)]
pub(super) unsafe fn i707615113b2c9f41(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64((((x1) as u64)).wrapping_mul(4u64)));
	let t1 = lda_u32(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = ge64(cat_w(t2, [Z; 8]), x2);
	let t4 = and_r(t3, live);
	if any(&t4) {
		res = ((1i32) != 0);
		return res;
	}
	let t5 = add64(x0, splat64(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64)));
	let t6 = lt64(splat64(4294967295u64), x2);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	{
		let t10 = splat(4294967295u32);
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11: [uint32x4_t; 8] = lo(x2);
		t7 = bsl_r(t9, t11, t7);
	}
	let t12 = i6c8027679f02557e(l, lid0, live, t5, t7);
	let t13 = add64(x0, splat64((91u64).wrapping_mul(4u64)));
	let t14 = splat(1u32);
	sta_u32(t13, live, t14);
	res = ((0i32) != 0);
	return res;
}

/// `clif_f16_first_child`.
#[inline(never)]
pub(super) unsafe fn i70cef796b79cf454(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i96013961d338e66c(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = add_r(x2, t1);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `consolidate_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i7143b085d189b1ba(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i9508b914c2796b4a(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i9508b914c2796b4a(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i9508b914c2796b4a(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i9508b914c2796b4a(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `merge_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn i71e201c7a26d8303(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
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
	let t9 = ix_on(live, t3);
	x7_0 = ld_u64((t8.as_ptr() as *const u8) as *const u8, t9, 64);
	let t10 = addrs_w(x7_0, live);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t11, t12);
	let t13 = addrs_w(x8, live);
	let t14 = splat(12u32);
	res = ief2a7f47b6ddd250(l, lid0, live, x7_0, t14, x6_36);
	return res;
}

/// `intern_scan_inner`.
#[inline(never)]
pub(super) unsafe fn i71f3463aa4b82183(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x42, mut x43, mut x45, mut x46, mut x47, mut x56, mut x57, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [[Z; 8]; 29];
	let [mut x17, mut x22, mut x23, mut x24, mut x25, mut x30, mut x39, mut x40, mut x41, mut x44, mut x51, mut x52, mut x53, mut x54, mut x55] = [[Z; 16]; 15];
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
	let t29 = i6610e3cb9986b1e4(l, lid0, splat(u32::MAX), arg0, t27, t28);
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = ia2e021fc18694ff3(l, lid0, splat(u32::MAX), t32);
	let t34 = splat64(((arg0) as usize as u64));
	let t35 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t34, t35);
	let t36 = addrs_w(x17, splat(u32::MAX));
	let t37 = iota(0u32);
	let t38 = ld_u64(((t29.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t37, 168);
	x18 = i5c34085571e1f6ec(l, lid0, splat(u32::MAX), t38);
	let t39 = ld_u64(((t29.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t37, 168);
	let t40 = splat(1u32);
	let t41 = sub_r(x18, t40);
	let t42 = i42c2ba695c96a8c0(l, lid0, splat(u32::MAX), t39, t41);
	let t43 = i1981fef19e15b130(l, lid0, splat(u32::MAX), (t42.as_ptr() as *const u8), 0u32);
	let t44 = iee55da66956f179f(l, lid0, splat(u32::MAX), (t33.as_ptr() as *const u8), 0u32, (t42.as_ptr() as *const u8), 0u32, t43);
	let t45 = splat(4294967295u32);
	let t46 = ceq_r(t44, t45);
	let mut t47 = [Z; 8];
	let t48 = mvn_r(t46);
	{
		t47 = bsl_r(t46, x18, t47);
	}
	{
		t47 = bsl_r(t48, t0, t47);
	}
	x20 = t47;
	let t49 = splat(2u32);
	let t50 = add_r(x20, t49);
	let t51 = ic4ba0ba44d1f314f(l, lid0, splat(u32::MAX), x17);
	let t52 = mul_r(t49, t51);
	x21 = add_r(t50, t52);
	x22 = i044d2751e96232d5(l, lid0, splat(u32::MAX), (t33.as_ptr() as *const u8), 0u32, 0u32);
	x23 = i044d2751e96232d5(l, lid0, splat(u32::MAX), (t33.as_ptr() as *const u8), 0u32, 16u32);
	x24 = i044d2751e96232d5(l, lid0, splat(u32::MAX), (t33.as_ptr() as *const u8), 0u32, 24u32);
	let t53 = i044d2751e96232d5(l, lid0, splat(u32::MAX), (t33.as_ptr() as *const u8), 0u32, 48u32);
	let t54 = add64(t53, splat64(1u64));
	let t55 = splat(4u32);
	let (mut t56xl, mut t56xh, mut t56yl, mut t56yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	vst1q_u32(t56xl.as_mut_ptr().add(0), t54[0]); vst1q_u32(t56xh.as_mut_ptr().add(0), t54[8]); vst1q_u32(t56yl.as_mut_ptr().add(0), t55[0]); vst1q_u32(t56yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t56xl.as_mut_ptr().add(4), t54[1]); vst1q_u32(t56xh.as_mut_ptr().add(4), t54[9]); vst1q_u32(t56yl.as_mut_ptr().add(4), t55[1]); vst1q_u32(t56yh.as_mut_ptr().add(4), Z);
	vst1q_u32(t56xl.as_mut_ptr().add(8), t54[2]); vst1q_u32(t56xh.as_mut_ptr().add(8), t54[10]); vst1q_u32(t56yl.as_mut_ptr().add(8), t55[2]); vst1q_u32(t56yh.as_mut_ptr().add(8), Z);
	vst1q_u32(t56xl.as_mut_ptr().add(12), t54[3]); vst1q_u32(t56xh.as_mut_ptr().add(12), t54[11]); vst1q_u32(t56yl.as_mut_ptr().add(12), t55[3]); vst1q_u32(t56yh.as_mut_ptr().add(12), Z);
	vst1q_u32(t56xl.as_mut_ptr().add(16), t54[4]); vst1q_u32(t56xh.as_mut_ptr().add(16), t54[12]); vst1q_u32(t56yl.as_mut_ptr().add(16), t55[4]); vst1q_u32(t56yh.as_mut_ptr().add(16), Z);
	vst1q_u32(t56xl.as_mut_ptr().add(20), t54[5]); vst1q_u32(t56xh.as_mut_ptr().add(20), t54[13]); vst1q_u32(t56yl.as_mut_ptr().add(20), t55[5]); vst1q_u32(t56yh.as_mut_ptr().add(20), Z);
	vst1q_u32(t56xl.as_mut_ptr().add(24), t54[6]); vst1q_u32(t56xh.as_mut_ptr().add(24), t54[14]); vst1q_u32(t56yl.as_mut_ptr().add(24), t55[6]); vst1q_u32(t56yh.as_mut_ptr().add(24), Z);
	vst1q_u32(t56xl.as_mut_ptr().add(28), t54[7]); vst1q_u32(t56xh.as_mut_ptr().add(28), t54[15]); vst1q_u32(t56yl.as_mut_ptr().add(28), t55[7]); vst1q_u32(t56yh.as_mut_ptr().add(28), Z);
	for j in 0..32 { let q = (((t56xh[j] as u64) << 32 | t56xl[j] as u64) as u64).checked_div(((t56yh[j] as u64) << 32 | t56yl[j] as u64) as u64).unwrap_or(0) as u64; t56xl[j] = q as u32; t56xh[j] = (q >> 32) as u32; }
	let t57: [uint32x4_t; 8] = [vld1q_u32(t56xl.as_ptr().add(0)), vld1q_u32(t56xl.as_ptr().add(4)), vld1q_u32(t56xl.as_ptr().add(8)), vld1q_u32(t56xl.as_ptr().add(12)), vld1q_u32(t56xl.as_ptr().add(16)), vld1q_u32(t56xl.as_ptr().add(20)), vld1q_u32(t56xl.as_ptr().add(24)), vld1q_u32(t56xl.as_ptr().add(28))];
	let t58: [uint32x4_t; 8] = [vld1q_u32(t56xh.as_ptr().add(0)), vld1q_u32(t56xh.as_ptr().add(4)), vld1q_u32(t56xh.as_ptr().add(8)), vld1q_u32(t56xh.as_ptr().add(12)), vld1q_u32(t56xh.as_ptr().add(16)), vld1q_u32(t56xh.as_ptr().add(20)), vld1q_u32(t56xh.as_ptr().add(24)), vld1q_u32(t56xh.as_ptr().add(28))];
	let t59 = cat_w(t57, t58);
	x25 = mul64(t59, splat64(3u64));
	x26 = arg8_x7.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t60 = live;
	loop {
		// Lanes part: each its own rounds.
		let t61 = splat(x27);
		let t62 = clt_r(t61, x21);
		t60 = and_r(t60, t62);
		if !(any(&t60)) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		x29_25 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		x29_28 = t45;
		let t63 = iota(x28);
		let t64 = clt_r(t63, x21);
		let t65 = and_r(t60, t64);
		if any(&t65) {
			let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(168)));
			let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(168)));
			let t68 = cat_w(lo(t66), lo(t67));
			let t69 = add64(splat64((((t29.as_ptr() as *const u8)) as usize as u64)), t68);
			let t70 = cat_w(lo(t69), hi(t69));
			let t71 = idbc4e48a69336eac(l, lid0, t65, t70, x17, x20, t63);
			let t72 = ix_on(t65, t37);
			let t73 = ld_u32((t71.as_ptr() as *const u8) as *const u8, t72, 32);
			x29_0 = bsl_r(t65, t73, x29_0);
			let t74 = ix_on(t65, t37);
			let t75 = ld_u32((t71.as_ptr() as *const u8).wrapping_add(4) as *const u8, t74, 32);
			x29_4 = bsl_r(t65, t75, x29_4);
			let t76 = ix_on(t65, t37);
			let t77 = ld_u32((t71.as_ptr() as *const u8).wrapping_add(8) as *const u8, t76, 32);
			x29_8 = bsl_r(t65, t77, x29_8);
			let t78 = ix_on(t65, t37);
			let t79 = ld_u32((t71.as_ptr() as *const u8).wrapping_add(12) as *const u8, t78, 32);
			x29_12 = bsl_r(t65, t79, x29_12);
			let t80 = ix_on(t65, t37);
			let t81 = ld_u32((t71.as_ptr() as *const u8).wrapping_add(16) as *const u8, t80, 32);
			x29_16 = bsl_r(t65, t81, x29_16);
			let t82 = ix_on(t65, t37);
			let t83 = ld_u32((t71.as_ptr() as *const u8).wrapping_add(20) as *const u8, t82, 32);
			x29_20 = bsl_r(t65, t83, x29_20);
			let t84 = ix_on(t65, t37);
			let t85 = ld_u8((t71.as_ptr() as *const u8).wrapping_add(24) as *const u8, t84, 32);
			let t86 = tst_r(t85, t85);
			x29_24 = bsl_r(t65, t86, x29_24);
			let t87 = ix_on(t65, t37);
			let t88 = ld_u8((t71.as_ptr() as *const u8).wrapping_add(25) as *const u8, t87, 32);
			let t89 = tst_r(t88, t88);
			x29_25 = bsl_r(t65, t89, x29_25);
			let t90 = ix_on(t65, t37);
			let t91 = ld_u16((t71.as_ptr() as *const u8).wrapping_add(26) as *const u8, t90, 32);
			x29_26 = bsl_r(t65, t91, x29_26);
			let t92 = ix_on(t65, t37);
			let t93 = ld_u32((t71.as_ptr() as *const u8).wrapping_add(28) as *const u8, t92, 32);
			x29_28 = bsl_r(t65, t93, x29_28);
		}
		let mut t94 = [Z; 16];
		let t95 = and_r(t60, x29_24);
		let t96 = bic_r(t60, x29_24);
		if any(&t95) {
			let mut t97 = [[0u8; 32]; 32];
			let t98 = words8(x29_0);
			let t99 = words8(x29_4);
			let t100 = words8(x29_8);
			let t101 = words8(x29_12);
			let t102 = words8(x29_16);
			let t103 = words8(x29_20);
			let t104 = words8(x29_24);
			let t105 = words8(x29_25);
			let t106 = words8(x29_26);
			let t107 = words8(x29_28);
			for j in 0..32 { (t97[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t98[j]); (t97[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t99[j]); (t97[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t100[j]); (t97[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t101[j]); (t97[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t102[j]); (t97[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t103[j]); (t97[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t104[j] != 0)); (t97[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t105[j] != 0)); (t97[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t106[j]) as u16)); (t97[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t107[j]); }
			let t108: [uint32x4_t; 16];
			let t109 = bits(&t95);
			if t109.count_ones() <= 2 {
				let mut t110 = [0u32; 64];
				let mut t111 = t109;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112: *const u8 = ((t97.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32));
					let t113 = i0ae56069120d990b(l, lid0, splat(u32::MAX), t112);
					t110[j] = vgetq_lane_u32::<0>(t113[0]);
					t110[32 + j] = vgetq_lane_u32::<0>(t113[8]);
				}
				t108 = regs16(t110);
			} else {
				t108 = if5babe05cda9774a(l, lid0, t95, (t97.as_ptr() as *const u8), 0u32);
			}
			t94 = bsl_w(t95, t108, t94);
		}
		{
			let t114 = splat64(0u64);
			t94 = bsl_w(t96, t114, t94);
		}
		x30 = t94;
		let mut t115 = [Z; 8];
		let t116 = and_r(t60, x29_24);
		let t117 = bic_r(t60, x29_24);
		if any(&t116) {
			let mut t118 = [[0u8; 32]; 32];
			let t119 = words8(x29_0);
			let t120 = words8(x29_4);
			let t121 = words8(x29_8);
			let t122 = words8(x29_12);
			let t123 = words8(x29_16);
			let t124 = words8(x29_20);
			let t125 = words8(x29_24);
			let t126 = words8(x29_25);
			let t127 = words8(x29_26);
			let t128 = words8(x29_28);
			for j in 0..32 { (t118[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t119[j]); (t118[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t120[j]); (t118[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t121[j]); (t118[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t122[j]); (t118[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t123[j]); (t118[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t124[j]); (t118[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t125[j] != 0)); (t118[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t126[j] != 0)); (t118[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t127[j]) as u16)); (t118[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t128[j]); }
			let t129: [uint32x4_t; 8];
			let t130 = bits(&t116);
			if t130.count_ones() <= 2 {
				let t131 = words16(x30);
				let mut t132 = [0u32; 32];
				let mut t133 = t130;
				while t133 != 0 {
					let j = t133.trailing_zeros() as usize;
					t133 &= t133 - 1;
					let t134: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16));
					let t135: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32));
					let t136 = splat64(((t131[32 + j] as u64) << 32 | t131[j] as u64));
					let t137 = id73a9f013be4168e(l, lid0, splat(u32::MAX), t134, t135, t136);
					t132[j] = vgetq_lane_u32::<0>(t137[0]);
				}
				t129 = regs8(t132);
			} else {
				t129 = i9217b549b893b8f7(l, lid0, t116, (t33.as_ptr() as *const u8), 0u32, (t118.as_ptr() as *const u8), 0u32, x30);
			}
			t115 = bsl_r(t116, t129, t115);
		}
		{
			t115 = bsl_r(t117, t45, t115);
		}
		x31 = t115;
		let t138 = and_r(x29_24, x29_25);
		let t139 = ceq_r(x31, t45);
		x32 = and_r(t138, t139);
		let mut t140 = [Z; 8];
		let t141 = and_r(t60, x32);
		let t142 = bic_r(t60, x32);
		{
			t140 = bsl_r(t141, t63, t140);
		}
		{
			t140 = bsl_r(t142, t45, t140);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t143 = (arg8_x7 as *mut u32).add((x9.wrapping_mul(2u32)) as usize);
			let t144 = (2u32) as usize;
			stj_u32(t60, t140, |j| t143.add(j * t144) as *mut u8);
		} else {
			let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t146 = words8(t145);
			stj_u32(t60, t140, |j| (arg8_x7 as *mut u32).add(t146[j] as usize) as *mut u8);
		}
		let t147: [uint32x4_t; 8] = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t148 = (arg8_x7 as *mut u32).add((x9.wrapping_mul(2u32).wrapping_add(1u32)) as usize);
			let t149 = (2u32) as usize;
			stj_u32(t60, t147, |j| t148.add(j * t149) as *mut u8);
		} else {
			let t150: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t151 = words8(t150);
			stj_u32(t60, t147, |j| (arg8_x7 as *mut u32).add(t151[j] as usize) as *mut u8);
		}
		i5fd0095a33e0e8fd(l, lid0, t60);
		x33 = t45;
		x34 = 0u32;
		let mut t152 = t60;
		loop {
			// Lanes part: each its own rounds.
			let t153 = iota(x9);
			let t154 = splat(x34);
			let t155 = cgt_r(t153, t154);
			let t156 = and_r(x32, t155);
			let t157 = ceq_r(x33, t45);
			let t158 = and_r(t156, t157);
			t152 = and_r(t152, t158);
			if !(any(&t152)) { break; }
			let mut t159 = splat(if (((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32)) { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t160: [uint32x4_t; 8] = lo(x30);
				let t161 = splat((arg8_x7.wrapping_add((((((2u32).wrapping_mul(x34)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t159 = ceq_r(t161, t160);
			}
			let t162 = and_r(t152, t159);
			let mut t163: [uint32x4_t; 8] = t159;
			if any(&t162) {
				let t164: u32 = (arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(168)));
				let t166: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(168)));
				let t167 = cat_w(lo(t165), lo(t166));
				let t168 = add64(splat64((((t29.as_ptr() as *const u8)) as usize as u64)), t167);
				let t169 = cat_w(lo(t168), hi(t168));
				let t170 = splat(t164);
				let t171 = idbc4e48a69336eac(l, lid0, t162, t169, x17, x20, t170);
				let mut t172 = [[0u8; 32]; 32];
				let t173 = words8(x29_0);
				let t174 = words8(x29_4);
				let t175 = words8(x29_8);
				let t176 = words8(x29_12);
				let t177 = words8(x29_16);
				let t178 = words8(x29_20);
				let t179 = words8(x29_24);
				let t180 = words8(x29_25);
				let t181 = words8(x29_26);
				let t182 = words8(x29_28);
				for j in 0..32 { (t172[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t173[j]); (t172[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t174[j]); (t172[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t175[j]); (t172[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t176[j]); (t172[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t177[j]); (t172[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t178[j]); (t172[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t179[j] != 0)); (t172[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t180[j] != 0)); (t172[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t181[j]) as u16)); (t172[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t182[j]); }
				let t183 = i0648f85f2d14b33b(l, lid0, t162, (t171.as_ptr() as *const u8), 0u32, (t172.as_ptr() as *const u8), 0u32);
				t163 = bsl_r(t162, t183, t163);
			}
			let t184 = and_r(t152, t163);
			{
				let t185 = splat(x34);
				x33 = bsl_r(t184, t185, x33);
			}
			let t186 = and_r(t152, live);
			let t187 = x34;
			x34 = (x34).wrapping_add(1u32);
		}
		let t188 = ceq_r(x33, t45);
		x35 = and_r(x32, t188);
		let mut t189 = [Z; 8];
		let t190 = and_r(t60, x35);
		let t191 = bic_r(t60, x35);
		if any(&t190) {
			let mut t192 = [[0u8; 32]; 32];
			let t193 = words8(x29_0);
			let t194 = words8(x29_4);
			let t195 = words8(x29_8);
			let t196 = words8(x29_12);
			let t197 = words8(x29_16);
			let t198 = words8(x29_20);
			let t199 = words8(x29_24);
			let t200 = words8(x29_25);
			let t201 = words8(x29_26);
			let t202 = words8(x29_28);
			for j in 0..32 { (t192[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t193[j]); (t192[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t194[j]); (t192[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t195[j]); (t192[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t196[j]); (t192[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t197[j]); (t192[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t198[j]); (t192[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t199[j] != 0)); (t192[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t200[j] != 0)); (t192[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t201[j]) as u16)); (t192[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t202[j]); }
			let t203: [uint32x4_t; 8];
			let t204 = bits(&t190);
			if t204.count_ones() <= 2 {
				let mut t205 = [0u32; 32];
				let mut t206 = t204;
				while t206 != 0 {
					let j = t206.trailing_zeros() as usize;
					t206 &= t206 - 1;
					let t207: *const u8 = ((t192.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32));
					let t208 = idf99990de21a945e(l, lid0, splat(u32::MAX), t207);
					t205[j] = vgetq_lane_u32::<0>(t208[0]);
				}
				t203 = regs8(t205);
			} else {
				t203 = iea80ac9899539f25(l, lid0, t190, (t192.as_ptr() as *const u8), 0u32);
			}
			t189 = bsl_r(t190, t203, t189);
		}
		{
			t189 = bsl_r(t191, t0, t189);
		}
		x36 = t189;
		let mut t209 = [Z; 8];
		let t210 = and_r(t60, x35);
		let t211 = bic_r(t60, x35);
		{
			t209 = bsl_r(t210, t40, t209);
		}
		{
			t209 = bsl_r(t211, t0, t209);
		}
		let t212 = i151243135d8fd7aa(l, lid0, t60, t209, x9, x10, arg8);
		let t213 = ix_on(t60, t37);
		x37_0 = ld_u32((t212.as_ptr() as *const u8) as *const u8, t213, 8);
		let t214 = i151243135d8fd7aa(l, lid0, t60, x36, x9, x10, arg8);
		let t215 = ix_on(t60, t37);
		x38_0 = ld_u32((t214.as_ptr() as *const u8) as *const u8, t215, 8);
		x39 = i044d2751e96232d5(l, lid0, t60, (t33.as_ptr() as *const u8), 0u32, 32u32);
		x40 = i044d2751e96232d5(l, lid0, t60, (t33.as_ptr() as *const u8), 0u32, 40u32);
		x41 = i044d2751e96232d5(l, lid0, t60, (t33.as_ptr() as *const u8), 0u32, 56u32);
		let t216: [uint32x4_t; 8] = lo(x37_0);
		let t217 = add64(x39, cat_w(t216, [Z; 8]));
		let t218 = lt64(t217, x23);
		let t219 = and_r(x35, t218);
		let t220: [uint32x4_t; 8] = lo(x38_0);
		let t221 = add64(x40, cat_w(t220, [Z; 8]));
		let t222: [uint32x4_t; 8] = lo(x36);
		let t223 = add64(t221, cat_w(t222, [Z; 8]));
		let t224 = ge64(x24, t223);
		let t225 = and_r(t219, t224);
		let t226: [uint32x4_t; 8] = lo(x37_0);
		let t227 = add64(x41, cat_w(t226, [Z; 8]));
		let t228 = lt64(t227, x25);
		x42 = and_r(t225, t228);
		x43 = t45;
		let t229 = and_r(t60, x42);
		if any(&t229) {
			let t230 = i259c5b2d5cdd4e9a(l, lid0, t229, (t33.as_ptr() as *const u8), 0u32, 88u32, 1u32);
			let t231 = add64(t230, x40);
			let t232: [uint32x4_t; 8] = lo(x38_0);
			x44 = add64(t231, cat_w(t232, [Z; 8]));
			x45 = x29_8;
			let mut t233 = t229;
			loop {
				// Lanes part: each its own rounds.
				let mut t234 = [[0u8; 32]; 32];
				let t235 = words8(x29_0);
				let t236 = words8(x29_4);
				let t237 = words8(x29_8);
				let t238 = words8(x29_12);
				let t239 = words8(x29_16);
				let t240 = words8(x29_20);
				let t241 = words8(x29_24);
				let t242 = words8(x29_25);
				let t243 = words8(x29_26);
				let t244 = words8(x29_28);
				for j in 0..32 { (t234[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t235[j]); (t234[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t236[j]); (t234[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t237[j]); (t234[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t238[j]); (t234[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t239[j]); (t234[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t240[j]); (t234[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t241[j] != 0)); (t234[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t242[j] != 0)); (t234[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t243[j]) as u16)); (t234[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t244[j]); }
				let t245 = (t234.as_ptr() as *const u8);
				let t246 = i2c1faffbd69db481(l, lid0, t233, t245, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t233, t246, x47);
				let t247 = cne_r(t246, t0);
				let t248 = cne_r(x47, t45);
				let t249 = and_r(t247, t248);
				t233 = and_r(t233, t249);
				if !(any(&t233)) { break; }
				x48 = 0u32;
				let mut t250 = t233;
				loop {
					// Lanes part: each its own rounds.
					let t251 = splat(x48);
					let t252 = clt_r(t251, x47);
					t250 = and_r(t250, t252);
					if !(any(&t250)) { break; }
					let t253: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x48)) & 31) as i32))));
					let t254: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t253[r], vdupq_n_u32(255)));
					let t255 = ix_on(t250, t37);
					let t256 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t255, 16);
					let t257 = add64(x44, splat64(1u64));
					let t258 = x44;
					x44 = bsl_w(t250, t257, x44);
					let t259 = add64(t256, t258);
					sta_u8(t259, t250, t254);
					let t260 = and_r(t250, live);
					let t261 = x48;
					x48 = (x48).wrapping_add(1u32);
				}
			}
			let t262: [uint32x4_t; 8] = lo(x38_0);
			let t263 = add64(x40, cat_w(t262, [Z; 8]));
			let t264: [uint32x4_t; 8] = lo(x36);
			let t265 = add64(t263, cat_w(t264, [Z; 8]));
			let t266 = ix_on(t229, t37);
			let t267 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t266, 16);
			let t268 = i259c5b2d5cdd4e9a(l, lid0, t229, (t33.as_ptr() as *const u8), 0u32, 64u32, 8u32);
			let t269: [uint32x4_t; 8] = lo(x37_0);
			let t270 = add64(x39, cat_w(t269, [Z; 8]));
			let t271 = mul64(splat64(8u64), t270);
			let t272 = add64(t268, t271);
			let t273 = add64(t267, t272);
			sta_u64(t273, t229, t265);
			let t274 = ix_on(t229, t37);
			let t275 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t274, 16);
			let t276 = i259c5b2d5cdd4e9a(l, lid0, t229, (t33.as_ptr() as *const u8), 0u32, 72u32, 8u32);
			let t277: [uint32x4_t; 8] = lo(x37_0);
			let t278 = add64(x39, cat_w(t277, [Z; 8]));
			let t279 = mul64(splat64(8u64), t278);
			let t280 = add64(t276, t279);
			let t281 = add64(t275, t280);
			sta_u64(t281, t229, x30);
			let t282 = add64(x22, x39);
			let t283: [uint32x4_t; 8] = lo(x37_0);
			let t284 = add64(t282, cat_w(t283, [Z; 8]));
			let t285: [uint32x4_t; 8] = lo(t284);
			x43 = bsl_r(t229, t285, x43);
		}
		let t286 = (x26 as *mut u32).add((x9) as usize);
		if all(&t60) {
			vst1q_u32(t286.add(0), x43[0]);
			vst1q_u32(t286.add(4), x43[1]);
			vst1q_u32(t286.add(8), x43[2]);
			vst1q_u32(t286.add(12), x43[3]);
			vst1q_u32(t286.add(16), x43[4]);
			vst1q_u32(t286.add(20), x43[5]);
			vst1q_u32(t286.add(24), x43[6]);
			vst1q_u32(t286.add(28), x43[7]);
		} else {
			stj_u32(t60, x43, |j| t286.add(j) as *mut u8);
		}
		let mut t287 = [Z; 8];
		let t288 = and_r(t60, x42);
		let t289 = bic_r(t60, x42);
		{
			t287 = bsl_r(t288, t40, t287);
		}
		{
			t287 = bsl_r(t289, t0, t287);
		}
		x49 = if51a790d983f2876(l, lid0, t60, t287, x9, x10, arg8);
		let mut t290 = [Z; 8];
		let t291 = and_r(t60, x42);
		let t292 = bic_r(t60, x42);
		{
			t290 = bsl_r(t291, x36, t290);
		}
		{
			t290 = bsl_r(t292, t0, t290);
		}
		x50 = if51a790d983f2876(l, lid0, t60, t290, x9, x10, arg8);
		ib94e29d335e87dd6(l, lid0, t60);
		let t293 = iota(x9);
		let t294 = ceq_r(t293, t0);
		let t295 = splat(if ((x49) > (0u32)) { u32::MAX } else { 0 });
		let t296 = and_r(t294, t295);
		let t297 = and_r(t60, t296);
		if any(&t297) {
			x51 = i259c5b2d5cdd4e9a(l, lid0, t297, (t33.as_ptr() as *const u8), 0u32, 80u32, 8u32);
			x52 = i044d2751e96232d5(l, lid0, t297, (t33.as_ptr() as *const u8), 0u32, 48u32);
			x53 = x39;
			let mut t298 = t297;
			loop {
				// Lanes part: each its own rounds.
				let t299 = add64(x39, splat64(((x49) as u64)));
				let t300 = lt64(x53, t299);
				t298 = and_r(t298, t300);
				if !(any(&t298)) { break; }
				let t301 = ix_on(t298, t37);
				let t302 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t301, 16);
				let t303 = i259c5b2d5cdd4e9a(l, lid0, t298, (t33.as_ptr() as *const u8), 0u32, 72u32, 8u32);
				let t304 = mul64(splat64(8u64), x53);
				let t305 = add64(t303, t304);
				let t306 = add64(t302, t305);
				x54 = lda_u64(t306, t298);
				x55 = and_r(x54, x52);
				loop {
					// Rounds of one condition: every lane goes on.
					let t307 = ix_on(t298, t37);
					let t308 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t307, 16);
					let t309 = mul64(splat64(8u64), x55);
					let t310 = add64(x51, t309);
					let t311 = add64(t308, t310);
					let t312 = lda_u64(t311, t298);
					let t313 = ne64(t312, splat64(0u64));
					let t314 = and_r(t313, t298);
					if !(any(&t314)) { break; }
					let t315 = add64(x55, splat64(1u64));
					x55 = and_r(t315, x52);
				}
				let t316 = and_r(x54, splat64(18446744069414584320u64));
				let t317 = add64(x22, x53);
				let t318 = add64(t317, splat64(1u64));
				let t319 = orr_r(t316, t318);
				let t320 = ix_on(t298, t37);
				let t321 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t320, 16);
				let t322 = mul64(splat64(8u64), x55);
				let t323 = add64(x51, t322);
				let t324 = add64(t321, t323);
				sta_u64(t324, t298, t319);
				let t325 = and_r(t298, live);
				let t326 = add64(x53, splat64(1u64));
				let t327 = x53;
				x53 = bsl_w(t325, t326, x53);
			}
			let t328 = add64(x41, splat64(((x49) as u64)));
			let t329 = ix_on(t297, t37);
			let t330 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t329, 16);
			let t331 = ix_on(t297, t37);
			let t332 = ld_u64(((t33.as_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t331, 16);
			let t333 = add64(t332, splat64(56u64));
			let t334 = add64(t330, t333);
			sta_u64(t334, t297, t328);
			let t335 = add64(x40, splat64(((x50) as u64)));
			let t336 = ix_on(t297, t37);
			let t337 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t336, 16);
			let t338 = ix_on(t297, t37);
			let t339 = ld_u64(((t33.as_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t338, 16);
			let t340 = add64(t339, splat64(40u64));
			let t341 = add64(t337, t340);
			sta_u64(t341, t297, t335);
			let t342 = add64(x39, splat64(((x49) as u64)));
			let t343 = ix_on(t297, t37);
			let t344 = ld_u64((t33.as_ptr() as *const u8) as *const u8, t343, 16);
			let t345 = ix_on(t297, t37);
			let t346 = ld_u64(((t33.as_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t345, 16);
			let t347 = add64(t346, splat64(32u64));
			let t348 = add64(t344, t347);
			sta_u64(t348, t297, t342);
		}
		ib94e29d335e87dd6(l, lid0, t60);
		let t349 = cne_r(x29_28, t45);
		let t350 = and_r(x29_24, t349);
		let t351 = and_r(t60, t350);
		if any(&t351) {
			x56 = x31;
			let t352 = mvn_r(x29_25);
			let t353 = ceq_r(x31, t45);
			let t354 = and_r(t352, t353);
			let t355 = and_r(t351, t354);
			if any(&t355) {
				let mut t356 = [[0u8; 32]; 32];
				let t357 = words8(x29_0);
				let t358 = words8(x29_4);
				let t359 = words8(x29_8);
				let t360 = words8(x29_12);
				let t361 = words8(x29_16);
				let t362 = words8(x29_20);
				let t363 = words8(x29_24);
				let t364 = words8(x29_25);
				let t365 = words8(x29_26);
				let t366 = words8(x29_28);
				for j in 0..32 { (t356[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t357[j]); (t356[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t358[j]); (t356[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t359[j]); (t356[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t360[j]); (t356[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t361[j]); (t356[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t362[j]); (t356[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t363[j] != 0)); (t356[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t364[j] != 0)); (t356[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t365[j]) as u16)); (t356[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t366[j]); }
				x57 = i9217b549b893b8f7(l, lid0, t355, (t33.as_ptr() as *const u8), 0u32, (t356.as_ptr() as *const u8), 0u32, x30);
				let t367 = cne_r(x57, t45);
				let t368 = add64(x22, x39);
				let t369: [uint32x4_t; 8] = lo(x37_0);
				let t370 = add64(t368, cat_w(t369, [Z; 8]));
				let t371: [uint32x4_t; 8] = lo(x57);
				let t372 = lt64(cat_w(t371, [Z; 8]), t370);
				let t373 = and_r(t367, t372);
				let mut t374 = [Z; 8];
				let t375 = and_r(t355, t373);
				let t376 = bic_r(t355, t373);
				{
					t374 = bsl_r(t375, x57, t374);
				}
				{
					t374 = bsl_r(t376, t0, t374);
				}
				x56 = bsl_r(t355, t374, x56);
			}
			let t377 = bic_r(t351, t354);
			if any(&t377) {
				let t378 = and_r(t377, x35);
				{
					x56 = bsl_r(t378, x43, x56);
				}
				let t379 = bic_r(t377, x35);
				if any(&t379) {
					let t380 = and_r(t379, x32);
					if any(&t380) {
						let t381 = ix_on(t380, x33);
						let t382 = x26 as *const u32;
						let mut t383 = [Z; 8];
						let t384 = words8(t381);
						t383 = ldj_u32(|j| t382.add(t384[j] as usize) as *const u8);
						x56 = bsl_r(t380, t383, x56);
					}
				}
			}
			let t385: [uint32x4_t; 8] = lo(x29_28);
			let t386 = add64(x17, cat_w(t385, [Z; 8]));
			sta_u32(t386, t351, x56);
		}
		i5fd0095a33e0e8fd(l, lid0, t60);
		let t387 = and_r(t60, live);
		x27 = (x27).wrapping_add(x10);
	}
}

/// `ix_entry`.
#[inline(never)]
pub(super) unsafe fn i722b67144445c4a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((184u64) as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4 = add_r(t2, t3);
	let t5 = i1983d2922802057f(l, lid0, live, x0, t4, 8u32);
	let t6 = splat(120u32);
	let t7 = mul_r(x2, t6);
	res = add_r(t5, t7);
	return res;
}

/// `phase_scan`.
#[inline(never)]
pub(super) unsafe fn i7243ecff7e6dfd01(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let t0 = iota(x0i);
	let t1 = ld_u64(x0b as *const u8, t0, 64);
	let t2 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t0, 64);
	let t3 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t0, 64);
	x4 = ifc615e159f0789dc(l, lid0, t1, t2, t3, x1, x2, arg8);
	let t4 = ld_u64(x0b as *const u8, t0, 64);
	let t5 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t0, 64);
	let t6 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t0, 64);
	x5 = ifc615e159f0789dc(l, lid0, t4, t5, t6, x1, x2, arg8);
	if false {
		let t7 = ld_u64(x0b as *const u8, t0, 64);
		let t8 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t0, 64);
		let t9 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t0, 64);
		let t10 = splat(4u32);
		let t11 = mul_r(t10, t9);
		let t12 = add_r(t8, t11);
		let t13: [uint32x4_t; 8] = lo(t12);
		let t14 = add64(t7, cat_w(t13, [Z; 8]));
		staf_u32(t14, x4);
		let t15 = ld_u64(x0b as *const u8, t0, 64);
		let t16 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t0, 64);
		let t17 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t0, 64);
		let t18 = mul_r(t10, t17);
		let t19 = add_r(t16, t18);
		let t20: [uint32x4_t; 8] = lo(t19);
		let t21 = add64(t15, cat_w(t20, [Z; 8]));
		staf_u32(t21, x5);
		let t22 = ld_u64(x0b as *const u8, t0, 64);
		let t23 = add64(t22, splat64(0u64));
		staf_u32(t23, x4);
		let t24 = ld_u64(x0b as *const u8, t0, 64);
		let t25 = add64(t24, splat64(4u64));
		staf_u32(t25, x5);
		let t26 = ld_u64(x0b as *const u8, t0, 64);
		let t27 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t0, 64);
		let t28 = mul_r(t10, x4);
		let t29 = add_r(t27, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(t26, cat_w(t30, [Z; 8]));
		staf_u32(t31, x5);
	} else if (((x1) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t32 = iota(x1);
		let t33 = [Z; 8];
		let t34 = cne_r(t32, t33);
		let t35 = and_r(live, t34);
		{
			live = bic_r(live, t35);
		}
		if any(&live) {
			let t36 = ix_on(live, t0);
			let t37 = ld_u64(x0b as *const u8, t36, 64);
			let t38 = ix_on(live, t0);
			let t39 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t38, 64);
			let t40 = ix_on(live, t0);
			let t41 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t40, 64);
			let t42 = splat(4u32);
			let t43 = mul_r(t42, t41);
			let t44 = add_r(t39, t43);
			let t45: [uint32x4_t; 8] = lo(t44);
			let t46 = add64(t37, cat_w(t45, [Z; 8]));
			sta_u32(t46, live, x4);
			let t47 = ix_on(live, t0);
			let t48 = ld_u64(x0b as *const u8, t47, 64);
			let t49 = ix_on(live, t0);
			let t50 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t49, 64);
			let t51 = ix_on(live, t0);
			let t52 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t51, 64);
			let t53 = mul_r(t42, t52);
			let t54 = add_r(t50, t53);
			let t55: [uint32x4_t; 8] = lo(t54);
			let t56 = add64(t48, cat_w(t55, [Z; 8]));
			sta_u32(t56, live, x5);
			let t57 = ix_on(live, t0);
			let t58 = ld_u64(x0b as *const u8, t57, 64);
			let t59 = add64(t58, splat64(0u64));
			sta_u32(t59, live, x4);
			let t60 = ix_on(live, t0);
			let t61 = ld_u64(x0b as *const u8, t60, 64);
			let t62 = add64(t61, splat64(4u64));
			sta_u32(t62, live, x5);
			let t63 = ix_on(live, t0);
			let t64 = ld_u64(x0b as *const u8, t63, 64);
			let t65 = ix_on(live, t0);
			let t66 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t65, 64);
			let t67 = mul_r(t42, x4);
			let t68 = add_r(t66, t67);
			let t69: [uint32x4_t; 8] = lo(t68);
			let t70 = add64(t64, cat_w(t69, [Z; 8]));
			sta_u32(t70, live, x5);
		}
	}
}

/// `atoms_word`.
#[inline(always)]
pub(super) unsafe fn i725dada1710a1346(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u32) -> u64 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8u64 as usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1).wrapping_add(((x1) as u64)) as usize) as *const u64).read_unaligned();
	return res;
}

/// `shape_ix_kind`.
#[inline(always)]
pub(super) unsafe fn i72c701777e822c4c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64((((64u32).wrapping_add((x1).wrapping_mul(16u32))) as u64)));
	res = lda_u32(t0, live);
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7333baa1428770ba(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = i32125ed8fef2fe2f(l, lid0, live, x0, &mut (*x1), x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = (1u32).wrapping_add(x2);
	x5 = i5e6d587efb31dd87(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = i782cd39214e5e9d5(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = and_r(x3, t2);
	let t4 = mul_r(t3, x4);
	let t5 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = and_r(t5, x6);
	let t6 = eq64(x7, x6);
	let mut t7 = [Z; 16];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = (x2).wrapping_add(1u32);
		let t11 = i3b03f44e20957b99(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `merge_pscan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i734bca64d916ef69(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = idec76807df80ee84(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = idec76807df80ee84(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = idec76807df80ee84(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = idec76807df80ee84(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

