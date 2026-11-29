//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `replaced_one`.
#[inline(never)]
pub(super) unsafe fn i6f89de47d4247b4e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, x6: [uint32x4_t; 16], x7: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		x9 = i3eb043231fb7216a(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			// Lanes part: each its own rounds.
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = and_r(t15, t17);
			if !(any(&t15)) { break; }
			let t18 = i1677570950f7ca94(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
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
			x9 = i3eb043231fb7216a(l, lid0, t20, t25);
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
				x11 = i3eb043231fb7216a(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					// Lanes part: each its own rounds.
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = and_r(t34, t36);
					if !(any(&t34)) { break; }
					let t37 = i1677570950f7ca94(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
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
								let t45 = i31500248dace010b(l, lid0, t38, t42, t43, x11, t44);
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
					x11 = i3eb043231fb7216a(l, lid0, t50, t55);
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
					let t59 = ieb718425dbaaf159(l, lid0, live, t56, t57, t58);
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
								let t68 = i31500248dace010b(l, lid0, t60, t64, t65, t66, t67);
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

/// `consolidate_pscan_items_n`.
#[inline(never)]
pub(super) unsafe fn i7050a0de9ce7f28b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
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
	let t10 = i1a6450ccb336631b(l, lid0, live, (t6.as_ptr() as *const u8), 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `room_of_room_of_inner`.
#[inline(never)]
pub(super) unsafe fn i70aa2b1dd30a0610(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	let t17 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x16, splat(u32::MAX));
	let t22 = splat64(((arg0) as usize as u64));
	let t23 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x17, splat(u32::MAX));
	let t25 = splat64(((arg0) as usize as u64));
	let t26 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t25, t26);
	let t27 = addrs_w(x18, splat(u32::MAX));
	let t28 = splat64(0u64);
	x20 = t28;
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x21) < (8u32))) { break; }
		let t29 = ((((x21) as u64)).wrapping_mul(8u64)) as usize / 8;
		x19[t29] = t28;
		let t30 = x21;
		x21 = (x21).wrapping_add(1u32);
	}
	x22 = i3c6dc8bcdedbe1e6(l, lid0, splat(u32::MAX), x16);
	x23 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t31 = live;
	loop {
		// Lanes part: each its own rounds.
		let t32 = iota(x24);
		let t33 = clt_r(t32, x22);
		t31 = and_r(t31, t33);
		if !(any(&t31)) { break; }
		let t34 = if618bfd2adfeebd2(l, lid0, t31, x16, t32);
		let t35: [uint32x4_t; 8] = lo(t34);
		ic4802c20716ddabc(l, lid0, t31, x15, t35, &mut x19);
		let t36 = and_r(t31, live);
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t37 = live;
	loop {
		// Lanes part: each its own rounds.
		let t38 = iota(x25);
		let t39 = clt_r(t38, x23);
		t37 = and_r(t37, t39);
		if !(any(&t37)) { break; }
		let t40 = iacf08d2b2463a6c2(l, lid0, t37, arg0, x17, t38);
		let t41: [uint32x4_t; 8] = lo(t40);
		let t42 = add64(x20, cat_w(t41, [Z; 8]));
		x20 = bsl_w(t37, t42, x20);
		let t43 = and_r(t37, live);
		x25 = x25.wrapping_add(x10);
	}
	x20 = i8778ca5add1051d3(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x26) < (8u32))) { break; }
		let t44 = ((((x26) as u64)).wrapping_mul(8u64)) as usize / 8;
		x27 = i8778ca5add1051d3(l, lid0, 0u32, x19[t44], x9, x10, arg8);
		if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t45 = iota(x9);
			let t46 = ceq_r(t45, t0);
			let t47 = and_r(live, t46);
			{
				let t48 = add64(x27, x20);
				let t49 = add64(x18, splat64((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64)));
				let t50: [usize; 32] = core::array::from_fn(|j| t27[j].wrapping_add(((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64)) as u64 as usize));
				sta_u64(t49, t47, t48);
			}
		}
		let t51 = x26;
		x26 = (x26).wrapping_add(1u32);
	}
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

/// `merge_count_inner`.
#[inline(never)]
pub(super) unsafe fn i713a7220b1c3d04a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i6a028b45a56b99f1(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((0i32) != 0));
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(((arg0) as usize as u64));
	let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x20) < (64u32))) { break; }
		let t26 = splat(64u32);
		let t27 = mul_r(x13, t26);
		let t28 = splat(x20);
		let t29 = add_r(t27, t28);
		let t30 = iota(x9);
		x21 = add_r(t29, t30);
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = and_r(t33, t31);
		let mut t35 = [Z; 8];
		let t36 = mvn_r(t34);
		{
			let t37 = splat(4u32);
			let t38 = mul_r(t37, x21);
			let t39 = add_r(x16_24, t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41 = add64(x16_0, cat_w(t40, [Z; 8]));
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(((0i32) as u32));
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(((0i32) as u32));
		let t45 = cne_r(x22, t44);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(t45);
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = (x18).wrapping_add(t49);
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r])));
		let mut t51 = [Z; 8];
		let t52 = mvn_r(t50);
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = (x19).wrapping_add(t54);
		x20 = (x20).wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = and_r(live, t56);
		{
			let t58 = splat(4u32);
			let t59 = mul_r(t58, x13);
			let t60 = add_r(x16_28, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x16_0, cat_w(t61, [Z; 8]));
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = mul_r(t58, x13);
			let t65 = add_r(x16_32, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(x16_0, cat_w(t66, [Z; 8]));
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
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

/// `src_place`.
#[inline(never)]
pub(super) unsafe fn i728d00b48ba91033(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		// Lanes part: each its own rounds.
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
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
				// Lanes part: each its own rounds.
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !(any(&t29)) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = i512e681fe0a7b4fa(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `sk_remove`.
#[inline(never)]
pub(super) unsafe fn i7554c79c63aa5c56(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: [uint32x4_t; 16] = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x4, mut x9, mut x11] = [[Z; 8]; 3];
	let [mut x3, mut x8] = [[Z; 16]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t1 = addrs_w(x0, live);
	let t2 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t3 = lt64(x2_w, t2);
	let mut t4 = [Z; 16];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		t4 = bsl_w(t5, x2_w, t4);
	}
	{
		let t7 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
		t4 = bsl_w(t6, t7, t4);
	}
	x2_w = t4;
	let t8 = eq64(x2_w, splat64(0u64));
	let t9 = and_r(t8, live);
	if any(&t9) {
		return;
	}
	x3 = i819cc91ca6ba0719(l, lid0, live, x1);
	x4 = icf173f8932790d5f(l, lid0, live, x3);
	x5 = if87e9d37db1b46a0(l, lid0, live, x3);
	let t10 = sub64(splat64(0u64), x2_w);
	i48fbc30fa6886ba1(l, lid0, live, x0, x3, t10);
	let t11 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t12 = sub64(t11, x2_w);
	sta_u64(x0, live, t12);
	let t13 = add64(x0, splat64(8u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((8u64) as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16 = eq64(t15, splat64(2u64));
	let t17 = and_r(t16, live);
	if any(&t17) {
		i4fff1d71304dc704(l, lid0, live, x0, x1, x2_w);
	} else {
		let t18 = add64(x0, splat64(8u64));
		let t19: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((8u64) as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(1u64));
		let t22 = and_r(t21, live);
		if any(&t22) {
			i1f9d178f2a174124(l, lid0, live, x0, x1, x2_w);
		} else {
			let t23 = add64(x0, splat64(8u64));
			let t24: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((8u64) as u64 as usize));
			let t25 = ldj_u64(|j| (t24[j] as *const u8) as *const u8);
			let t26 = eq64(t25, splat64(0u64));
			let t27 = and_r(t26, live);
			if any(&t27) {
				let t28 = idd81169435607958(l, lid0, live, x0, x1, x2_w);
				let t29 = ne64(t28, splat64(((0i64) as u64)));
				let t30 = and_r(t29, live);
				if any(&t30) {
					return;
				}
				x6 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x6) < (256u32))) { break; }
					let t31 = add64(x0, splat64(80u64));
					let t32: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
					let t33 = add64(t31, splat64(((x6) as u64)));
					let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((((x6) as u64)) as u64 as usize));
					let t35 = splat(((0u8) as u32));
					sta_u8(t33, live, t35);
					let t36 = x6;
					x6 = (x6).wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t37 = live;
				loop {
					// Lanes part: each its own rounds.
					let t38 = add64(x0, splat64(16u64));
					let t39: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((16u64) as u64 as usize));
					let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
					let t41 = lt64(splat64(((x7) as u64)), t40);
					t37 = and_r(t37, t41);
					if !(any(&t37)) { break; }
					let mut t42 = [Z; 8];
					let t43 = add64(x0, splat64(1360u64));
					let t44: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((1360u64) as u64 as usize));
					let t45 = add64(t43, splat64((((x7) as u64)).wrapping_mul(16u64)));
					let t46: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add(((((x7) as u64)).wrapping_mul(16u64)) as u64 as usize));
					let t47 = add64(t45, splat64((1u64).wrapping_mul(8u64)));
					let t48: [usize; 32] = core::array::from_fn(|j| t46[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
					let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
					let t50 = ge64s(splat64(((0i64) as u64)), t49);
					let t51 = and_r(t50, t37);
					if any(&t51) {
						t42 = orr_r(t42, t37);
					}
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t42[r]));
					if any(&t52) {
						let t53 = add64(x0, splat64(1360u64));
						let t54: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((1360u64) as u64 as usize));
						let t55 = add64(t53, splat64((((x7) as u64)).wrapping_mul(16u64)));
						let t56: [usize; 32] = core::array::from_fn(|j| t54[j].wrapping_add(((((x7) as u64)).wrapping_mul(16u64)) as u64 as usize));
						let t57 = add64(t55, splat64((0u64).wrapping_mul(8u64)));
						let t58: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
						let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
						x8 = i819cc91ca6ba0719(l, lid0, t37, t59);
						x9 = icf173f8932790d5f(l, lid0, t37, x8);
						x10 = if87e9d37db1b46a0(l, lid0, t37, x8);
						let t60 = add64(x0, splat64(80u64));
						let t61: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
						let t62: [uint32x4_t; 8] = lo(x9);
						let t63 = add64(t60, cat_w(t62, [Z; 8]));
						let t64 = lda_u8(t63, t37);
						let t65 = splat(x10);
						let t66 = cgt_r(t65, t64);
						let t67 = and_r(t66, t37);
						if any(&t67) {
							let t68 = add64(x0, splat64(80u64));
							let t69: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
							let t70: [uint32x4_t; 8] = lo(x9);
							let t71 = add64(t68, cat_w(t70, [Z; 8]));
							let t72 = splat(((((x10) as u8)) as u32));
							sta_u8(t71, t37, t72);
						}
					}
					let t73 = and_r(t37, live);
					let t74 = x7;
					x7 = (x7).wrapping_add(1u32);
				}
			} else {
				x11 = i2de9ff3b0177a601(l, lid0, live, x4, x5);
				let t75 = add64(x0, splat64(51536u64));
				let t76: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((51536u64) as u64 as usize));
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t79 = cat_w(t77, t78);
				let t80 = add64(t75, t79);
				let t81 = lda_u32(t80, live);
				let t82: [uint32x4_t; 8] = lo(x2_w);
				let t83 = cgt_r(t81, t82);
				let mut t84 = [Z; 8];
				let t85 = and_r(live, t83);
				let t86 = bic_r(live, t83);
				{
					let t87 = add64(x0, splat64(51536u64));
					let t88: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((51536u64) as u64 as usize));
					let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
					let t91 = cat_w(t89, t90);
					let t92 = add64(t87, t91);
					let t93 = lda_u32(t92, t85);
					let t94: [uint32x4_t; 8] = lo(x2_w);
					let t95 = sub_r(t93, t94);
					t84 = bsl_r(t85, t95, t84);
				}
				{
					let t96 = [Z; 8];
					t84 = bsl_r(t86, t96, t84);
				}
				let t97 = add64(x0, splat64(51536u64));
				let t98: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((51536u64) as u64 as usize));
				let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t101 = cat_w(t99, t100);
				let t102 = add64(t97, t101);
				sta_u32(t102, live, t84);
				let t103: u32;
				if ((x5) < (32u32)) {
					t103 = x5;
				} else {
					t103 = 32u32;
				}
				x12 = t103;
				let t104 = add64(x0, splat64(51536u64));
				let t105: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((51536u64) as u64 as usize));
				let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r]));
				let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r]));
				let t108 = cat_w(t106, t107);
				let t109 = add64(t104, t108);
				let t110 = lda_u32(t109, live);
				let t111 = [Z; 8];
				let t112 = ceq_r(t110, t111);
				let t113 = add64(x0, splat64(80u64));
				let t114: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
				let t115: [uint32x4_t; 8] = lo(x4);
				let t116 = add64(t113, cat_w(t115, [Z; 8]));
				let t117 = lda_u8(t116, live);
				let t118 = splat(x12);
				let t119 = cge_r(t118, t117);
				let t120 = and_r(t112, t119);
				let t121 = and_r(t120, live);
				if any(&t121) {
					let t122 = id5cafa0bdca3ec4a(l, lid0, live, x0, x4);
					let t123 = add64(x0, splat64(80u64));
					let t124: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
					let t125: [uint32x4_t; 8] = lo(x4);
					let t126 = add64(t123, cat_w(t125, [Z; 8]));
					sta_u8(t126, live, t122);
				}
			}
		}
	}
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

/// `clif_f16_parent`.
#[inline(never)]
pub(super) unsafe fn i75957736ece9f6bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i36353e2330ddaa7d(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = and_r(x3, splat64((1u64).wrapping_shl((32u64) as u32)));
		let t2 = ne64(t1, splat64(0u64));
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3: [uint32x4_t; 8] = lo(x3);
		let t4 = i36353e2330ddaa7d(l, lid0, t0, x0, x1, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `merge_open_inner`.
#[inline(never)]
pub(super) unsafe fn i75b170a31c30b7c4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i6a028b45a56b99f1(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((0i32) != 0));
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
	id6e395da864ccb39(l, lid0, (t22.as_ptr() as *const u8), 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = mvn_r(t27);
	let mut t29: [uint32x4_t; 8] = t27;
	if any(&t28) {
		let t30 = i1a6450ccb336631b(l, lid0, t28, (t22.as_ptr() as *const u8), 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = bic_r(live, t29);
	}
	if any(&live) {
		let t31 = splat64(((arg0) as usize as u64));
		let t32 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i335cdf2d5e145d93(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t34, 40);
		let t36 = ia870210322eed996(l, lid0, live, (t16.as_ptr() as *const u8), 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = i700a268a2eaa4296(l, lid0, live, (t22.as_ptr() as *const u8), 0u32);
		let t40 = mul_r(t38, t39);
		let t41 = i543239df0bdaf391(l, lid0, live, t33, t35, t40);
		icb113f1e5a3cbc44(l, lid0, live, (t16.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, x17, (t41.as_ptr() as *const u8), 0u32, 2u32, arg5);
		let t42 = i1cf5822ae9a62d6d(l, lid0, live, arg5);
		if !(t42) {
			let t43 = ieaf7b6b0948fa158(l, lid0, live, (t16.as_ptr() as *const u8), 0u32, x17);
			icab46e1ececd0ed9(l, lid0, live, x17, (t43.as_ptr() as *const u8), 0u32, arg5);
		}
	}
}

/// `src_cmp`.
#[inline(never)]
pub(super) unsafe fn i7622a8d91855634f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64((((48u32).wrapping_add(x3)) as u64)));
		x5 = lda_u8(t6, t0);
		x6 = i487454d9e1f883d4(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i487454d9e1f883d4(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = and_r(t0, t7);
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = [Z; 8];
			let t11 = and_r(t8, t9);
			let t12 = bic_r(t8, t9);
			{
				let t13 = splat(((-1i32) as u32));
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(((1i32) as u32));
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = bic_r(live, t8);
		}
		let t15 = and_r(t0, live);
		let t16 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t17 = splat(((0i32) as u32));
		res = bsl_r(live, t17, res);
		live = bic_r(live, live);
	}
	res
}

/// `delta_group_scan`.
#[inline(never)]
pub(super) unsafe fn i766ea6f109a590d2(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [[Z; 8]; 4];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x6 = t0;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x7);
		let t2 = clt_r(t1, x2);
		if !(any(&t2)) { break; }
		x8 = x3.wrapping_add(x7);
		let t3 = iota(x8);
		let t4 = clt_r(t3, x2);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		{
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t8 = add_r(x1, t7);
			let t9: [uint32x4_t; 8] = lo(t8);
			let t10 = add64(x0, cat_w(t9, [Z; 8]));
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x9 = t5;
		let t12 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t13 = iota(0u32);
		x10_0 = ld_u32((t12.as_ptr() as *const u8) as *const u8, t13, 8);
		x10_4 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(4) as *const u8, t13, 8);
		let t14 = clt_r(t3, x2);
		{
			let t15 = add_r(x6, x10_0);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t17 = add_r(x1, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			let t19 = add64(x0, cat_w(t18, [Z; 8]));
			sta_u32(t19, t14, t15);
		}
		x6 = add_r(x6, x10_4);
		x7 = (x7).wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline(always)]
pub(super) unsafe fn i76a1e572c1f74cd6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i260a9cb7e7e91b08(l, lid0, live, arg0, x2);
	res = ifa3c062e7d5a68c9(l, lid0, live, t0);
	return res;
}

/// `runs_claim`.
#[inline(never)]
pub(super) unsafe fn i76a21a2a9df590a9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(336u64));
	x3 = i80271ceade114d9a(l, lid0, live, t1, x1);
	let t2 = add_r(x3, x1);
	let t3 = cgt_r(t2, x2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add64(x0, splat64(340u64));
		let t6 = add_r(x3, x1);
		let t7 = cgt_r(x3, x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = sub_r(t6, t8);
		let t12 = i80271ceade114d9a(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_t_hop`.
#[inline(never)]
pub(super) unsafe fn i76a9ceec66b9474e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = iea075fc73dd7856a(l, lid0, live, t0, t2);
	let t4 = (((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	let t5 = ic66877c3eb8a5d9c(l, lid0, live, t3, (*((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 8) as *mut [uint32x4_t; 8])));
	let t6 = add_r(x2, t1);
	res = iea075fc73dd7856a(l, lid0, live, t5, t6);
	return res;
}

/// `rr_child`.
#[inline(never)]
pub(super) unsafe fn i76c547392e2e63f0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i5475825ebef91c59(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = if965f251d04f4e67(l, lid0, t0, x0, x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = and_r(t0, t5);
		{
			res = bsl_r(t6, x3, res);
			live = bic_r(live, t6);
		}
		let t7 = and_r(t0, live);
		x3 = i3d52022d1a64dcbf(l, lid0, t7, x0, x1, x3);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i76cba35325795282(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words16(x2);
				let mut x2_j: *const u8 = (((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8);
				let t5 = words16(x3);
				let mut x3_j: u64 = ((t5[32 + j] as u64) << 32 | t5[j] as u64);
				let mut x4_j: u32 = x4;
				loop {
					if !(((x4_j) < (x1_j))) { break; }
					x3_j = ((x3_j) | (((((x2_j.wrapping_add((((x4_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl(((((16u32).wrapping_mul(x4_j)) as u64)) as u32)));
					let t6 = x4_j;
					x4_j = (x4_j).wrapping_add(1u32);
				}
				let mut t7 = words16(x3);
				t7[j] = x3_j as u32;
				t7[32 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs16(t7);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t0 = and_r(t0, t9);
		if !(any(&t0)) { break; }
		let t10 = add64(x2, splat64((((x4) as u64)).wrapping_mul(4u64)));
		let t11 = lda_u32(t10, t0);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13 = shl64(cat_w(t12, [Z; 8]), (((((16u32).wrapping_mul(x4)) as u64)) as u32));
		let t14 = orr_r(x3, t13);
		x3 = bsl_w(t0, t14, x3);
		let t15 = and_r(t0, live);
		let t16 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t17: [uint32x4_t; 8] = lo(x1);
	let t18 = shl64(cat_w(t17, [Z; 8]), ((40u64) as u32));
	let t19: [uint32x4_t; 8] = lo(x0);
	let t20 = eor_r(cat_w(t19, [Z; 8]), t18);
	x5 = mul64(t20, splat64(11400714819323198485u64));
	let t21 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t21);
	let t22 = shr64(x5, ((29u64) as u32));
	x5 = eor_r(x5, t22);
	let t23 = shr64(x5, ((32u64) as u32));
	res = lo(t23);
	return res;
}

/// `order_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn i773c5774fe52c941(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ide9c9363c1b90fd5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `ukl_sg_inclusive_sum_total`.
#[inline(never)]
pub(super) unsafe fn i774826ea536c5459(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i95a17e88e8279b5e(l, lid0, live, x0, x1);
	let t0 = splat(31u32);
	let t1 = i8f398e0b44c7a106(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	res = x3;
	return res;
}

/// `clif_t_mask`.
#[inline(never)]
pub(super) unsafe fn i782cd39214e5e9d5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = [Z; 16];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = splat64(!(0u64));
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = mul_r(x0, t0);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = sub64(t8, splat64(1u64));
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `runs_set`.
#[inline(never)]
pub(super) unsafe fn i7849c5cca2f2af3c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64((((472u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
	x4 = lda_u64(t0, live);
	let t1 = add64(x0, splat64((((376u32).wrapping_add(x2)) as u64)));
	let t2 = lda_u8(t1, live);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	let t5 = and_r(t4, live);
	if any(&t5) {
		let t6 = splat(8u32);
		let t7 = mul_r(t6, x1);
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x4, cat_w(t8, [Z; 8]));
		let t10 = add64(x0, t9);
		sta_u64(t10, live, x3);
	} else {
		let t11: [uint32x4_t; 8] = lo(x3);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x1);
		let t14: [uint32x4_t; 8] = lo(t13);
		let t15 = add64(x4, cat_w(t14, [Z; 8]));
		let t16 = add64(x0, t15);
		sta_u32(t16, live, t11);
	}
}

/// `sk_group_emit`.
#[inline(never)]
pub(super) unsafe fn i785da03a82cb4a9a(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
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
	let t4 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t3);
	x7 = splat((2u32).wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = [Z; 8];
	let t8 = ceq_r(t6, t7);
	let t9 = and_r(t5, t8);
	{
		let t10 = add64(x1, splat64(((x2) as u64)));
		let t11 = splat(((1u8) as u32));
		sta_u8(t10, t9, t11);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255)));
		let t13 = add64(x1, splat64((((x2).wrapping_add(1u32)) as u64)));
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15 = splat((x2).wrapping_add(2u32));
		let t16 = i429dce74af194ebf(l, lid0, t9, x1, t15, t14);
	}
	let t17 = ne64(x1, splat64(0u64));
	if any(&t17) {
		x8 = x3;
		loop {
			// Full rounds: every lane goes on.
			let t18 = iota(x8);
			let t19 = splat(256u32);
			let t20 = clt_r(t18, t19);
			if !all(&t20) { break; }
			let t21 = add64(x0, splat64(80u64));
			let t22: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((80u64) as u64 as usize));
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
			// Lanes part: each its own rounds.
			let t32 = iota(x8);
			let t33 = splat(256u32);
			let t34 = clt_r(t32, t33);
			t31 = and_r(t31, t34);
			if !(any(&t31)) { break; }
			let t35 = add64(x0, splat64(80u64));
			let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((80u64) as u64 as usize));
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
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (256u32))) { break; }
		x10 = x3.wrapping_add(x9);
		let t47 = iota(x10);
		let t48 = clt_r(t47, t46);
		let mut t49 = [Z; 16];
		let t50 = mvn_r(t48);
		if any(&t48) {
			let t51 = add64(x0, splat64(336u64));
			let t52: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((336u64) as u64 as usize));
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
					let t64 = splat64((((((t61[32 + j] as u64) << 32 | t61[j] as u64) as i64)) as u64));
					let t65 = if57ece7d7605de02(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[32 + j] = vgetq_lane_u32::<0>(t65[8]);
				}
				t59 = regs16(t62);
			} else {
				t59 = if57ece7d7605de02(l, lid0, t48, t58);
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
					let t75 = splat64(((t72[32 + j] as u64) << 32 | t72[j] as u64));
					let t76 = ief83681099059989(l, lid0, splat(u32::MAX), t75);
					t73[j] = vgetq_lane_u32::<0>(t76[0]);
				}
				t70 = regs8(t73);
			} else {
				t70 = ief83681099059989(l, lid0, t67, x11);
			}
			t68 = bsl_r(t67, t70, t68);
		}
		{
			t68 = bsl_r(t69, t7, t68);
		}
		let t77 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t68, x3, x4, arg8);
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
			let t85 = i6db058e1c7ba1d1b(l, lid0, t81, x1, t84, x11);
		}
		x7 = add_r(x7, x12_4);
		x9 = (x9).wrapping_add(x4);
	}
	let t86 = ceq_r(x6, t7);
	if any(&t86) {
		let t87 = add64(x0, splat64(16u64));
		let t88: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((16u64) as u64 as usize));
		let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
		x13 = lo(t89);
		let t90 = cat_w(lo(x13), [Z; 8]);
		x14 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t90);
		x15 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t91 = splat(x15);
			let t92 = clt_r(t91, x13);
			if !(any(&t92)) { break; }
			let t93 = add64(x0, splat64(1360u64));
			let t94: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
			let t95 = add64(t93, splat64((((x15) as u64)).wrapping_mul(16u64)));
			let t96: [usize; 32] = core::array::from_fn(|j| t94[j].wrapping_add(((((x15) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t97 = add64(t95, splat64((0u64).wrapping_mul(8u64)));
			let t98: [usize; 32] = core::array::from_fn(|j| t96[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = if57ece7d7605de02(l, lid0, splat(u32::MAX), t99);
			let t101 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t100);
			let t102 = add64(x0, splat64(1360u64));
			let t103: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
			let t104 = add64(t102, splat64((((x15) as u64)).wrapping_mul(16u64)));
			let t105: [usize; 32] = core::array::from_fn(|j| t103[j].wrapping_add(((((x15) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t106 = add64(t104, splat64((1u64).wrapping_mul(8u64)));
			let t107: [usize; 32] = core::array::from_fn(|j| t105[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
			let t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
			let t109 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t108);
			x14 = (x14).wrapping_add((t101).wrapping_add(t109));
			let t110 = x15;
			x15 = (x15).wrapping_add(1u32);
		}
		let t111 = ne64(x1, splat64(0u64));
		let t112 = ceq_r(t6, t7);
		let t113 = and_r(t111, t112);
		{
			let t114 = splat(x2);
			let t115 = add_r(t114, x7);
			let t116 = cat_w(lo(x13), [Z; 8]);
			x16 = i429dce74af194ebf(l, lid0, t113, x1, t115, t116);
			x17 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t117 = splat(x17);
				let t118 = clt_r(t117, x13);
				let t119 = and_r(t118, t113);
				if !(any(&t119)) { break; }
				let t120 = add64(x0, splat64(1360u64));
				let t121: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
				let t122 = add64(t120, splat64((((x17) as u64)).wrapping_mul(16u64)));
				let t123: [usize; 32] = core::array::from_fn(|j| t121[j].wrapping_add(((((x17) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t124 = add64(t122, splat64((0u64).wrapping_mul(8u64)));
				let t125: [usize; 32] = core::array::from_fn(|j| t123[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
				let t126 = ldj_u64(|j| (t125[j] as *const u8) as *const u8);
				let t127 = if57ece7d7605de02(l, lid0, t113, t126);
				let t128 = i429dce74af194ebf(l, lid0, t113, x1, x16, t127);
				let t129 = add64(x0, splat64(1360u64));
				let t130: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
				let t131 = add64(t129, splat64((((x17) as u64)).wrapping_mul(16u64)));
				let t132: [usize; 32] = core::array::from_fn(|j| t130[j].wrapping_add(((((x17) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t133 = add64(t131, splat64((1u64).wrapping_mul(8u64)));
				let t134: [usize; 32] = core::array::from_fn(|j| t132[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
				let t135 = ldj_u64(|j| (t134[j] as *const u8) as *const u8);
				x16 = i429dce74af194ebf(l, lid0, t113, x1, t128, t135);
				let t136 = x17;
				x17 = (x17).wrapping_add(1u32);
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
		let t141: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((48u64) as u64 as usize));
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
					let mut x0_j: *const u8 = (((t146[32 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8);
					let t147 = words8(x18);
					let mut x18_j: u32 = t147[j];
					let t148 = words8(x19);
					let mut x19_j: u32 = t148[j];
					let mut x20_j: u32 = (x20).wrapping_add(j as u32);
					loop {
						if !(((x20_j) < (x18_j))) { break; }
						let mut t149: bool = (((x0_j.wrapping_add(18768u64 as usize).wrapping_add((((x20_j) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) != (-1i64));
						if t149 {
							t149 = (((x0_j.wrapping_add(18768u64 as usize).wrapping_add((((x20_j) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64));
						}
						let t150: u32;
						if t149 {
							t150 = 1u32;
						} else {
							t150 = 0u32;
						}
						x19_j = (x19_j).wrapping_add(t150);
						x20_j = (x20_j).wrapping_add(x4);
					}
					let mut t151 = words8(x19);
					t151[j] = x19_j as u32;
					x19 = regs8(t151);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t152 = iota(x20);
			let t153 = clt_r(t152, x18);
			t143 = and_r(t143, t153);
			if !(any(&t143)) { break; }
			let t154 = add64(x0, splat64(18768u64));
			let t155: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t156: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t157: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t158 = cat_w(t156, t157);
			let t159 = add64(t154, t158);
			let t160 = add64(t159, splat64((0u64).wrapping_mul(8u64)));
			let t161 = lda_u64(t160, t143);
			let t162 = ne64(t161, splat64(((-1i64) as u64)));
			let t163 = add64(x0, splat64(18768u64));
			let t164: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t166: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t167 = cat_w(t165, t166);
			let t168 = add64(t163, t167);
			let t169 = add64(t168, splat64((1u64).wrapping_mul(8u64)));
			let t170 = lda_u64(t169, t143);
			let t171 = lt64s(splat64(((0i64) as u64)), t170);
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
		let t179 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t179);
		let t180 = ne64(x1, splat64(0u64));
		let t181 = ceq_r(t6, t7);
		let t182 = and_r(t180, t181);
		{
			let t183 = splat(x2);
			let t184 = add_r(t183, x7);
			let t185 = cat_w(lo(x19), [Z; 8]);
			let t186 = i6db058e1c7ba1d1b(l, lid0, t182, x1, t184, t185);
		}
		let t187 = cat_w(lo(x19), [Z; 8]);
		let t188 = ief83681099059989(l, lid0, splat(u32::MAX), t187);
		x7 = add_r(x7, t188);
		x21 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t189 = splat(x21);
			let t190 = clt_r(t189, x18);
			if !(any(&t190)) { break; }
			x22 = x3.wrapping_add(x21);
			let t191 = iota(x22);
			let t192 = clt_r(t191, x18);
			let t193 = add64(x0, splat64(18768u64));
			let t194: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t195: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t196: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t197 = cat_w(t195, t196);
			let t198 = add64(t193, t197);
			let t199 = add64(t198, splat64((0u64).wrapping_mul(8u64)));
			let t200 = lda_u64(t199, splat(u32::MAX));
			let t201 = ne64(t200, splat64(((-1i64) as u64)));
			let t202 = and_r(t192, t201);
			let t203 = add64(x0, splat64(18768u64));
			let t204: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t205: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t207 = cat_w(t205, t206);
			let t208 = add64(t203, t207);
			let t209 = add64(t208, splat64((1u64).wrapping_mul(8u64)));
			let t210 = lda_u64(t209, splat(u32::MAX));
			let t211 = lt64s(splat64(((0i64) as u64)), t210);
			x23 = and_r(t202, t211);
			let mut t212 = [Z; 8];
			let t213 = mvn_r(x23);
			if any(&x23) {
				let t214 = add64(x0, splat64(18768u64));
				let t215: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t216: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t217: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t218 = cat_w(t216, t217);
				let t219 = add64(t214, t218);
				let t220 = add64(t219, splat64((0u64).wrapping_mul(8u64)));
				let t221 = lda_u64(t220, x23);
				let t222 = ief83681099059989(l, lid0, x23, t221);
				let t223 = add64(x0, splat64(18768u64));
				let t224: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t227 = cat_w(t225, t226);
				let t228 = add64(t223, t227);
				let t229 = add64(t228, splat64((1u64).wrapping_mul(8u64)));
				let t230 = lda_u64(t229, x23);
				let t231 = ief83681099059989(l, lid0, x23, t230);
				let t232 = add_r(t222, t231);
				t212 = bsl_r(x23, t232, t212);
			}
			{
				t212 = bsl_r(t213, t7, t212);
			}
			let t233 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t212, x3, x4, arg8);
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
				let t241: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t243: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t244 = cat_w(t242, t243);
				let t245 = add64(t240, t244);
				let t246 = add64(t245, splat64((0u64).wrapping_mul(8u64)));
				let t247 = lda_u64(t246, t236);
				let t248 = i6db058e1c7ba1d1b(l, lid0, t236, x1, t239, t247);
				let t249 = add64(x0, splat64(18768u64));
				let t250: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t253 = cat_w(t251, t252);
				let t254 = add64(t249, t253);
				let t255 = add64(t254, splat64((1u64).wrapping_mul(8u64)));
				let t256 = lda_u64(t255, t236);
				let t257 = i6db058e1c7ba1d1b(l, lid0, t236, x1, t248, t256);
			}
			x7 = add_r(x7, x24_4);
			x21 = (x21).wrapping_add(x4);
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
		let t262: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((2384u64) as u64 as usize));
		t259 = bsl_w(x25, t261, t259);
	}
	{
		let t263 = add64(x0, splat64(51536u64));
		let t264: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((51536u64) as u64 as usize));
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
				let mut x26_j: *const u8 = (((t273[32 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8);
				let t274 = words8(x27);
				let mut x27_j: u32 = t274[j];
				let t275 = words8(x28);
				let mut x28_j: u32 = t275[j];
				let mut x29_j: u32 = (x29).wrapping_add(j as u32);
				loop {
					if !(((x29_j) < (x27_j))) { break; }
					let t276: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t276 = 1u32;
					} else {
						t276 = 0u32;
					}
					x28_j = (x28_j).wrapping_add(t276);
					x29_j = (x29_j).wrapping_add(x4);
				}
				let mut t277 = words8(x28);
				t277[j] = x28_j as u32;
				x28 = regs8(t277);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t278 = iota(x29);
		let t279 = clt_r(t278, x27);
		t270 = and_r(t270, t279);
		if !(any(&t270)) { break; }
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
	let t291 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t291);
	let t292 = ne64(x1, splat64(0u64));
	let t293 = ceq_r(t6, t7);
	let t294 = and_r(t292, t293);
	{
		let t295 = splat(x2);
		let t296 = add_r(t295, x7);
		let t297 = cat_w(lo(x28), [Z; 8]);
		x30 = i6db058e1c7ba1d1b(l, lid0, t294, x1, t296, t297);
		let t298 = and_r(x25, t294);
		if any(&t298) {
			let t299 = add64(x0, splat64(24u64));
			let t300: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((24u64) as u64 as usize));
			let t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302 = if57ece7d7605de02(l, lid0, t294, t301);
			let t303 = i429dce74af194ebf(l, lid0, t294, x1, x30, t302);
		}
	}
	let t304 = cat_w(lo(x28), [Z; 8]);
	let t305 = ief83681099059989(l, lid0, splat(u32::MAX), t304);
	let mut t306 = [Z; 8];
	let t307 = mvn_r(x25);
	if any(&x25) {
		let t308 = add64(x0, splat64(24u64));
		let t309: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((24u64) as u64 as usize));
		let t310 = ldj_u64(|j| (t309[j] as *const u8) as *const u8);
		let t311 = if57ece7d7605de02(l, lid0, x25, t310);
		let t312: [uint32x4_t; 8];
		let t313 = bits(&x25);
		if t313.count_ones() <= 2 {
			let t314 = words16(t311);
			let mut t315 = [0u32; 32];
			let mut t316 = t313;
			while t316 != 0 {
				let j = t316.trailing_zeros() as usize;
				t316 &= t316 - 1;
				let t317 = splat64(((t314[32 + j] as u64) << 32 | t314[j] as u64));
				let t318 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t317);
				t315[j] = t318;
			}
			t312 = regs8(t315);
		} else {
			let t319 = ia41c074faecf0fb3(l, lid0, x25, t311);
			t312 = splat(t319);
		}
		t306 = bsl_r(x25, t312, t306);
	}
	{
		t306 = bsl_r(t307, t7, t306);
	}
	let t320 = add_r(t305, t306);
	x7 = add_r(x7, t320);
	res = i680200230c354f2a(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `kept_of`.
#[inline(never)]
pub(super) unsafe fn i787af585f82d2054(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: *const u8, x7: [uint32x4_t; 8], x8: [uint32x4_t; 16], x9: [uint32x4_t; 8], x10: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i934bee8f0ae348a1(l, lid0, live, arg0, a0, x2, x4);
	x12 = [Z; 8];
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = ic44e0ed7c7fc9fb6(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		// Lanes part: each its own rounds.
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = and_r(t7, t9);
		if !(any(&t7)) { break; }
		let mut t10 = [Z; 8];
		let t11 = i02e133f337202bc4(l, lid0, t7, arg0, x1, x13);
		let t12 = mvn_r(t11);
		let t13 = and_r(t7, t12);
		if any(&t13) {
			t10 = orr_r(t10, t13);
		}
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r]));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x14) < (x3))) { break; }
					let t15 = add_r(x7, x12);
					let t16 = splat64(((arg0) as usize as u64));
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i85b6292dc5ead95c(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(((x6) as usize as u64));
					i7849c5cca2f2af3c(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t22 = add_r(x7, x12);
				let t23 = splat64(((x6) as usize as u64));
				i8354c0011105e940(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = and_r(t24, t26);
			let t28 = and_r(t14, t27);
			{
				let t29 = add_r(x9, x12);
				i570362f56da570fd(l, lid0, t28, x8, t29, x4);
			}
			let t30 = x12;
			x12 = sub_r(x12, t14);
		}
		let t31 = and_r(t7, live);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t34);
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = ic44e0ed7c7fc9fb6(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `consolidate_ranges_inner`.
#[inline(never)]
pub(super) unsafe fn i78cd46033c169fae(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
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
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = i9225d9aea2f3d601(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t33 = splat(8u32);
		let t34 = add_r(t32, t33);
		let t35 = clt_r(x9, t34);
		let t36 = and_r(live, t35);
		if any(&t36) {
			let t37 = i9225d9aea2f3d601(l, lid0, t36, (t10.as_ptr() as *const u8), 0u32);
			let t38 = i5b6da504ba9f24fe(l, lid0, t36, x12, t37);
			i64e426ca231596f2(l, lid0, t36, x12, (t31.as_ptr() as *const u8), 0u32, (t38.as_ptr() as *const u8), 0u32, x9);
		}
		let t39 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t43 = mul_r(t41, t42);
		let t44 = clt_r(x9, t43);
		let t45 = and_r(live, t44);
		if any(&t45) {
			let t46 = i1f937ad230ade49f(l, lid0, t45, (t10.as_ptr() as *const u8), 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t51, 40);
			let t53 = i2f55bcabb67d7702(l, lid0, t45, t48, t1, t50, t52);
			i0571454c590014e1(l, lid0, t45, x12, (t31.as_ptr() as *const u8), 0u32, (t46.as_ptr() as *const u8), 0u32, t53, x9);
		}
	}
}

/// `intern_hash_inner`.
#[inline(never)]
pub(super) unsafe fn i796963cf479e9767(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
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
	let t1 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = i3c8649032e68d658(l, lid0, live, arg0, arg1, arg2);
		let t12 = splat64(((arg0) as usize as u64));
		let t13 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if7427150a26a82ee(l, lid0, live, t12, t13);
		let t15 = ia2e021fc18694ff3(l, lid0, live, t14);
		let t16 = iota(0u32);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168)));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168)));
		let t19 = cat_w(lo(t17), lo(t18));
		let t20 = add64(splat64((((t11.as_ptr() as *const u8)) as usize as u64)), t19);
		let t21 = cat_w(lo(t20), hi(t20));
		let t22 = ide70a49d076b9e43(l, lid0, live, t21, x9);
		x13 = t0;
		x14 = t0;
		let t23 = ix_on(live, t16);
		let t24 = ld_u8(((t22.as_ptr() as *const u8)).wrapping_add((48u64) as usize) as *const u8, t23, 56);
		let t25 = tst_r(t24, t24);
		let t26 = and_r(live, t25);
		if any(&t26) {
			let t27 = i7cb00418a8788a6d(l, lid0, t26, (t22.as_ptr() as *const u8), 0u32);
			let t28 = iae7982b2505b1af1(l, lid0, t26, (t15.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, t27);
			x13 = bsl_r(t26, t28, x13);
			let t29 = splat(4294967295u32);
			let t30 = ceq_r(x13, t29);
			let t31 = and_r(t26, t30);
			if any(&t31) {
				let t32 = ix_on(t31, t16);
				let t33 = ld_u8(((t22.as_ptr() as *const u8)).wrapping_add((49u64) as usize) as *const u8, t32, 56);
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
		let t40 = ld_u8(((t22.as_ptr() as *const u8)).wrapping_add((50u64) as usize) as *const u8, t39, 56);
		let t41 = tst_r(t40, t40);
		let t42 = and_r(live, t41);
		if any(&t42) {
			let t43 = i7cb00418a8788a6d(l, lid0, t42, ((t22.as_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
			let t44 = iae7982b2505b1af1(l, lid0, t42, (t15.as_ptr() as *const u8), 0u32, ((t22.as_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32, t43);
			x14 = bsl_r(t42, t44, x14);
			let t45 = splat(4294967295u32);
			let t46 = ceq_r(x14, t45);
			let t47 = and_r(t42, t46);
			{
				x14 = bsl_r(t47, t45, x14);
			}
		}
		let t48 = splat64(((arg0) as usize as u64));
		let t49 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if7427150a26a82ee(l, lid0, live, t48, t49);
		let t50 = addrs_w(x15, live);
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168)));
		let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168)));
		let t53 = cat_w(lo(t51), lo(t52));
		let t54 = add64(splat64((((t11.as_ptr() as *const u8)) as usize as u64)), t53);
		let t55 = cat_w(lo(t54), hi(t54));
		x16 = ibf22aa903e7bac76(l, lid0, live, t55, x9);
		let t56 = add64(x15, x16);
		sta_u32(t56, live, x13);
		let t57 = add64(x16, splat64(4u64));
		let t58 = add64(x15, t57);
		sta_u32(t58, live, x14);
	}
}

/// `ukl_sg_inclusive_sum_ref`.
#[inline(never)]
pub(super) unsafe fn i7a473c1352933413(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (32u32))) { break; }
		x3 = ie1c7fb03cd3b9ffd(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = and_r(live, t1);
		{
			let t3 = add_r(x0, x3);
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = (x2).wrapping_shl((1u32) as u32);
	}
	res = x0;
	return res;
}

/// `ord_place`.
#[inline(never)]
pub(super) unsafe fn i7a6e632aed4bf73c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		// Lanes part: each its own rounds.
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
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
				// Lanes part: each its own rounds.
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !(any(&t29)) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = i9fb14788fbdc0b24(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `ukl_stc_u32`.
#[inline(never)]
pub(super) unsafe fn i7aa9f0eb2019a485(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = splat(3u32);
	let t4 = and_r(t2, t3);
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((1i32) != 0) { u32::MAX } else { 0 }), t6[r]));
	let t8 = and_r(live, t7);
	{
		let t9: [uint32x4_t; 8] = lo(x2);
		let t10 = add64(x0, x1);
		sta_u32(t10, t8, t9);
	}
	let t11 = bic_r(live, t7);
	{
		i7ef8f07abe801c6f(l, lid0, t11, x0, x1, x2, 32u32);
	}
}

/// `consolidate_xpasses_inner`.
#[inline(never)]
pub(super) unsafe fn i7b081f87e3a43849(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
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
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t35 = splat(24u32);
		x14 = ief2a7f47b6ddd250(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = and_r(live, t36);
		if any(&t37) {
			let t38 = ieea71350138890cb(l, lid0, t37, (t17.as_ptr() as *const u8), 0u32);
			let t39 = ix_on(t37, t14);
			let t40 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on(t37, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t37, t14);
			let t44 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t43, 64);
			let t45 = ix_on(t37, t14);
			let t46 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t45, 64);
			let t47 = i8f5c2dc3a8947b95(l, lid0, t37, (t17.as_ptr() as *const u8), 0u32);
			i5409ea1fad2bcd55(l, lid0, t37, (t38.as_ptr() as *const u8), 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = bic_r(live, t36);
		if any(&t48) {
			let t49 = i1f937ad230ade49f(l, lid0, t48, (t10.as_ptr() as *const u8), 0u32, x12);
			let t50 = i0e149bdfb55197f2(l, lid0, t48, (t31.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32);
			let t51 = ix_on(t48, t14);
			let t52 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t14);
			let t54 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on(t48, t14);
			let t56 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t55, 40);
			let t57 = ix_on(t48, t14);
			let t58 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t57, 40);
			let t59 = i59cad0beffe4ce0c(l, lid0, t48, (t10.as_ptr() as *const u8), 0u32);
			let t60 = ix_on(t48, t14);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = i700a268a2eaa4296(l, lid0, t48, (t17.as_ptr() as *const u8), 0u32);
			let t63 = mul_r(t61, t62);
			let t64 = sub_r(x9, x14);
			i3ecb84f9659182c1(l, lid0, t48, (t50.as_ptr() as *const u8), 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `ukl_reduce64`.
#[inline(never)]
pub(super) unsafe fn i7b7c85acc02c2f8d(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		res = add64(x1, x2);
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: u64;
	if ((x0) == (1u32)) {
		let mut t1 = [Z; 16];
		let t2 = mvn_r(x3);
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		let t3 = words16(t1);
		t0 = { let j = 0usize; ((t3[32 + j] as u64) << 32 | t3[j] as u64) };
	} else {
		let mut t4 = [Z; 16];
		let t5 = mvn_r(x3);
		{
			t4 = bsl_w(x3, x2, t4);
		}
		{
			t4 = bsl_w(t5, x1, t4);
		}
		let t6 = words16(t4);
		t0 = { let j = 0usize; ((t6[32 + j] as u64) << 32 | t6[j] as u64) };
	}
	res = splat64(t0);
	return res;
}

/// `merge_passes_inner`.
#[inline(never)]
pub(super) unsafe fn i7c14c4395d808508(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [[Z; 8]; 4];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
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
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((0i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x11_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64(((arg0) as usize as u64));
		let t23 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t25, 40);
		i8e465b846854d116(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i7cb00418a8788a6d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
	x3 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t2, 56);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = i03e3f4a7294fd5e6(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn i7de19a53f870d677(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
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
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = ia4bc271e0c6c3979(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = if6b523615fde3407(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	x2_16 = ((0i32) != 0);
	let mut t5 = [[0u8; 24]; 32];
	let t6 = words16(x2_0);
	let t7 = words8(x2_8);
	let t8 = words8(x2_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8)); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_stated`.
#[inline(always)]
pub(super) unsafe fn i7e279af59b2055ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ie7d4cedbfdaccd81(l, lid0, live, x0, x1, x2);
	let t1 = i9f2e45cf719ae955(l, lid0, live, x0, x1, x2);
	res = add_r(t0, t1);
	return res;
}

/// `consolidate_count_inner`.
#[inline(never)]
pub(super) unsafe fn i7e96e6b7903cecfe(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(((arg0) as usize as u64));
	let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x20) < (64u32))) { break; }
		let t26 = splat(64u32);
		let t27 = mul_r(x13, t26);
		let t28 = splat(x20);
		let t29 = add_r(t27, t28);
		let t30 = iota(x9);
		x21 = add_r(t29, t30);
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = and_r(t33, t31);
		let mut t35 = [Z; 8];
		let t36 = mvn_r(t34);
		{
			let t37 = splat(4u32);
			let t38 = mul_r(t37, x21);
			let t39 = add_r(x16_24, t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41 = add64(x16_0, cat_w(t40, [Z; 8]));
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(((0i32) as u32));
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(((0i32) as u32));
		let t45 = cne_r(x22, t44);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(t45);
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = (x18).wrapping_add(t49);
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r])));
		let mut t51 = [Z; 8];
		let t52 = mvn_r(t50);
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = (x19).wrapping_add(t54);
		x20 = (x20).wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = and_r(live, t56);
		{
			let t58 = splat(4u32);
			let t59 = mul_r(t58, x13);
			let t60 = add_r(x16_28, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x16_0, cat_w(t61, [Z; 8]));
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = mul_r(t58, x13);
			let t65 = add_r(x16_32, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(x16_0, cat_w(t66, [Z; 8]));
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i7eaa9147392598ad(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i54d201653c56da02(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i29bf871469ed5a6c(l, lid0, live, t4, x1, x2);
	return res;
}

