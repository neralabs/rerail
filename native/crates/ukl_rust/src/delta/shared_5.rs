//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_number`.
pub(super) unsafe fn i40e441495d08937f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>) -> R<2> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z2; 5];
	let [mut x6, mut x7, mut x3_0] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = id0fda6ac88ec5cb5(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t12: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = splat64(x0b as usize as u64) + t13;
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = id16265330270b2d0(l, lid0, live, t15, x1);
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
		let t23: R<2> = lo(x4);
		let t24 = x3_0 + cat_w(t23, Z2);
		let t25 = lda_u8(t24, live);
		let t26 = splat(45i32 as u32);
		let t27 = ceq_r(t25, t26);
		x5 = t22 & t27;
		let t28 = clt_r(x4, x3_12);
		let t29: R<2> = lo(x4);
		let t30 = x3_0 + cat_w(t29, Z2);
		let t31 = lda_u8(t30, live);
		let t32 = ceq_r(t31, t26);
		let t33: R<2> = lo(x4);
		let t34 = x3_0 + cat_w(t33, Z2);
		let t35 = lda_u8(t34, live);
		let t36 = splat(43i32 as u32);
		let t37 = ceq_r(t35, t36);
		let t38 = t32 | t37;
		let t39 = t28 & t38;
		let t40 = live & t39;
		{
			let t41 = x4;
			x4 = x4 - t40;
		}
		let t42 = ceq_r(x4, x3_12);
		let t43 = live & t42;
		{
			let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t45 = Z4;
			let t46 = live & x5;
			let t47 = live & !x5;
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
				let t51 = clt_r(x4, x3_12);
				t50 = t50 & t51;
				if !any(&t50) { break; }
				let t52: R<2> = lo(x4);
				let t53 = x3_0 + cat_w(t52, Z2);
				let t54 = lda_u8(t53, t50);
				let t55 = splat(48u32);
				x8 = t54 - t55;
				let t56 = splat(9u32);
				let t57 = cgt_r(x8, t56);
				let t58: R<2> = lo(x8);
				let t59 = x7 - cat_w(t58, Z2);
				let t60 = splat(10u32);
				let (mut t61xl, mut t61xh, mut t61yl, mut t61yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t61xl.as_mut_ptr().add(0), t59[0]); vst1q_u32(t61xh.as_mut_ptr().add(0), t59[2]); vst1q_u32(t61yl.as_mut_ptr().add(0), t60[0]); vst1q_u32(t61yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(4), t59[1]); vst1q_u32(t61xh.as_mut_ptr().add(4), t59[3]); vst1q_u32(t61yl.as_mut_ptr().add(4), t60[1]); vst1q_u32(t61yh.as_mut_ptr().add(4), Z);
				for j in 0..8 { let q = (((t61xh[j] as u64) << 32 | t61xl[j] as u64) as u64).checked_div(((t61yh[j] as u64) << 32 | t61yl[j] as u64) as u64).unwrap_or(0) as u64; t61xl[j] = q as u32; t61xh[j] = (q >> 32) as u32; }
				let t62: R<2> = R([vld1q_u32(t61xl.as_ptr().add(0)), vld1q_u32(t61xl.as_ptr().add(4))]);
				let t63: R<2> = R([vld1q_u32(t61xh.as_ptr().add(0)), vld1q_u32(t61xh.as_ptr().add(4))]);
				let t64 = cat_w(t62, t63);
				let t65 = lt64(t64, x6);
				let t66 = t57 | t65;
				let t67 = t50 & t66;
				{
					let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t67, t68, res);
					live = live & !t67;
				}
				let t69 = t50 & live;
				if any(&t69) {
					let t70 = x6 * splat64(10u64);
					let t71: R<2> = lo(x8);
					let t72 = t70 + cat_w(t71, Z2);
					x6 = bsl_w(t69, t72, x6);
				}
				let t73 = t50 & live;
				let t74 = splat(1u32);
				let t75 = x4 + t74;
				let t76 = x4;
				x4 = t75;
				t50 = t50 & live;
			}
			if any(&live) {
				let mut t77 = Z4;
				let t78 = live & x5;
				let t79 = live & !x5;
				{
					let t80 = splat64(0u64) - x6;
					t77 = bsl_w(t78, t80, t77);
				}
				{
					t77 = bsl_w(t79, x6, t77);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t77, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
				let t81 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t81, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ukl_ld_window`.
pub(super) unsafe fn i40f0a2e2ea178c11(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn i410701fcefa6d95a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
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
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i302237a936e4d3b5(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i302237a936e4d3b5(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn i410f8a29bf843915(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4c1727501ae4e403(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `own_live`.
pub(super) unsafe fn i41812ae1a625c9ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = ia1b4f62cfb3aca7c(l, lid0, live, x3b, x3i, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = i35b4a58f6f30de0d(l, lid0, t0, x0, x6);
		let t3 = ide852d724afa2979(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `one_chunk`.
pub(super) unsafe fn i423a09ceaa830246(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn i42aeb882111e2647(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(40u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z2;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = x20 + t19;
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = ic47ae1d56dc436fa(l, lid0, arg0, x16, x17, x13);
	x23 = i127fad33761c9f91(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24 = clt_r(t22, t23);
		let mut t25: R<2> = t24;
		if any(&t24) {
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i1aac09003a117931(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = regs2(t28);
			} else {
				t26 = i13e1e18efaed6f01(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = bsl_r(t24, t26, t25);
		}
		x26 = t25;
		let mut t31 = Z2;
		let t32 = !x26;
		{
			let t33 = splat(1u32);
			t31 = bsl_r(x26, t33, t31);
		}
		{
			t31 = bsl_r(t32, t18, t31);
		}
		let t34 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<2>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = ia4ac07dfdbc72a06(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = regs2(t44);
			} else {
				let t47 = i1bb0b02f9dad0f9f(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(32u32);
			let t49 = t48 * t42;
			let t50 = t36 + t49;
			let t51 = x20 + x27_0;
			let t52 = splat(2u32);
			let t53 = t52 * t51;
			let t54 = t53 + t18;
			let t55 = splat(4u32);
			let t56 = t55 * t54;
			let t57 = t50 + t56;
			let t58 = splat(x13);
			let t59 = words2(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<2>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				let t65 = ia4ac07dfdbc72a06(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<2>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = regs2(t68);
			} else {
				let t71 = i1bb0b02f9dad0f9f(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72 = t48 * t66;
			let t73 = t60 + t72;
			let t74 = x20 + x27_0;
			let t75 = t52 * t74;
			let t76 = splat(1u32);
			let t77 = t75 + t76;
			let t78 = t55 * t77;
			let t79 = t73 + t78;
			let t80 = words2(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `phase_pscan`.
pub(super) unsafe fn i4391ffba9863b561(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11_0, mut x11_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x6 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	let t0 = Z2;
	x7 = t0;
	x8 = 0u32;
	loop {
		if !(x8 < x6) { break; }
		x9 = x2.wrapping_add(x8);
		let t1 = iota(x9);
		let t2 = splat(x6);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let t6: R<2>;
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(4 * r))));
			} else {
				let mut t8 = Z2;
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t12 = ix_on(t3, t11);
					t8 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x10 = t4;
		let t13 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t14 = iota(0u32);
		x11_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x11_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 7) < ((x6) as u64) {
			let t15 = cne_r(x10, t0);
			{
				let t16 = x7 + x11_0;
				let t17 = splat(4u32);
				let t18 = t17 * t16;
				let t19 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
				let t20 = t19 + t18;
				let t21 = words2(t20);
				stj_u32(t15, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t21[j] as usize * 1));
			}
			let t22 = x7 + x11_0;
			let t23 = t22 + x10;
			let t24 = splat(1u32);
			let t25 = t23 - t24;
			let t26: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t27 = words2(t26);
			stjf_u32(t25, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
		} else {
			let t28 = splat(x6);
			let t29 = clt_r(t1, t28);
			let t30 = live & t29;
			{
				let t31 = cne_r(x10, t0);
				let t32 = t30 & t31;
				{
					let t33 = x7 + x11_0;
					let t34 = splat(4u32);
					let t35 = t34 * t33;
					let t36 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
					let t37 = t36 + t35;
					let t38 = words2(t37);
					stj_u32(t32, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
				}
				let t39 = x7 + x11_0;
				let t40 = t39 + x10;
				let t41 = splat(1u32);
				let t42 = t40 - t41;
				let t43: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t44 = words2(t43);
				stj_u32(t30, t42, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t44[j] as usize * 1));
			}
		}
		x7 = x7 + x11_4;
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t45 = iota(x2);
		let t46 = cne_r(t45, t0);
		let t47 = live & t46;
		{
			live = live & !t47;
		}
		if any(&live) {
			let t48 = splat(4u32);
			let t49 = t48 * x7;
			let t50 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
			let t51 = t50 + t49;
			let t52 = splat(x6);
			let t53 = words2(t51);
			stj_u32(live, t52, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t53[j] as usize * 1));
			let t54 = bits(&live);
			if t54 != 0 {
			    let j = 31 - t54.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20usize) as *mut u32).write_unaligned(words2(x7)[j]);
			}
			let t55: R<2>;
			let t56 = bits(&live);
			let mut t57 = [0u32; 8];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = i9d514009506246fc(l, lid0, splat(u32::MAX), x1);
				t57[j] = t59;
			}
			t55 = regs2(t57);
			let t60 = i8774b4ff6bf19442(l, lid0, live, x1, arg5, 1u32, t55, x7);
		}
	}
}

/// `sk_rho`.
pub(super) unsafe fn i43d0fbee369d1fce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z2;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words4(x1);
				let mut x1_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let t5 = words2(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x1);
				t7[j] = x1_j as u32;
				t7[8 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs4(t7);
				let mut t8 = words2(x2);
				t8[j] = x2_j as u32;
				x2 = regs2(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = t1 & t10;
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = x2 - t1;
	}
	let t12 = splat(1u32);
	res = x2 + t12;
	return res;
}

/// `layer_index_on`.
pub(super) unsafe fn i44bfea0578488668(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(x2 as u64);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64(8i64 as u64);
	let t7 = splat64(((x2 & (!7u32)) as i64) as u64) + t6;
	x3 = lo(t7);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = t9 + splat64(36u64);
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		let t12 = splat(x4);
		let t13 = clt_r(t12, x5);
		t11 = t11 & t13;
		if !any(&t11) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: R<2> = lo(x3);
		let t17 = t15 + cat_w(t16, Z2);
		x6 = t17 + splat64(x4.wrapping_mul(120u32) as u64);
		let t18 = addrs_w(x6, t11);
		let t19 = x6 + splat64(0u64);
		let t20: [usize; 8] = core::array::from_fn(|j| t18[j].wrapping_add(0u64 as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let t24 = x6 + splat64(4u64);
		let t25: [usize; 8] = core::array::from_fn(|j| t18[j].wrapping_add(4u64 as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = Z2;
		let t28 = ceq_r(t26, t27);
		let t29 = t23 & t28;
		let t30 = x6 + splat64(8u64);
		let t31: [usize; 8] = core::array::from_fn(|j| t18[j].wrapping_add(8u64 as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33 = ceq_r(t32, x1);
		let t34 = t29 & t33;
		let t35 = t11 & t34;
		{
			let t36 = splat(x4);
			res = bsl_r(t35, t36, res);
			live = live & !t35;
		}
		let t37 = t11 & live;
		let t38 = x4;
		x4 = x4.wrapping_add(1u32);
		t11 = t11 & live;
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = live & !live;
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i44c231b308580042(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i53c6808f93654530(l, lid0, t1, x0, t2);
	}
}

/// `span_set`.
pub(super) unsafe fn i44cba45c1a449cc7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x1 & (!x4.wrapping_sub(1u32))) as i64;
	let t0: i32;
	if ((x3) == (0u32)) {
		t0 = 0i32;
	} else {
		t0 = (x2 as i64).wrapping_sub(x5).checked_div(x4 as i64).unwrap_or(0) as i32;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut i32).write_unaligned(t0);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x3);
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn i44f59914bd08a90a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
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
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i3beb80533c0f0d14(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i3beb80533c0f0d14(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i45359ba2581b44fa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25] = [Z2; 19];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x7 = lda_u32(t1, live);
	x8 = x7;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x11 = x8 * t2;
	let t3 = splat(x10);
	x12 = t3 + x11;
	x13 = x5;
	let t4 = splat(120u32);
	x14 = x13 * t4;
	x15 = x12 + x14;
	let t5 = splat(40u32);
	let t6 = x15 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x16 = lda_u32(t8, live);
	x17 = x16;
	x18 = x15 + t5;
	let t9 = splat(18446744073709551612u64 as u32);
	x19 = x18 & t9;
	let t10 = splat(4u32);
	x20 = x17 * t10;
	x21 = x19 + x20;
	x22 = x6;
	x23 = x22 * t10;
	x24 = x21 + x23;
	let t11: R<2> = lo(x24);
	let t12 = x0 + cat_w(t11, Z2);
	x25 = lda_u32(t12, live);
	res = x25;
	return res;
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn i45687c8a530cd5f2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn i45693f05a5128d5e(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `src_cmp`.
pub(super) unsafe fn i45ce5108cd8cfa11(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i20fd5c7dce12d036(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < x4 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		x5 = (a0.wrapping_add((48u32.wrapping_add(x3) as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = iba934343987b9fb9(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = iba934343987b9fb9(l, lid0, t0, x0, x2, t3);
		let t4 = ne64(x6, x7);
		let t5 = t0 & t4;
		{
			let t6 = lt64s(x6, x7);
			let mut t7 = Z2;
			let t8 = t5 & t6;
			let t9 = t5 & !t6;
			{
				let t10 = splat((-1i32) as u32);
				t7 = bsl_r(t8, t10, t7);
			}
			{
				let t11 = splat(1i32 as u32);
				t7 = bsl_r(t9, t11, t7);
			}
			res = bsl_r(t5, t7, res);
			live = live & !t5;
		}
		let t12 = t0 & live;
		let t13 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(0i32 as u32);
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn i463b84cd25713efb(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i12a5dd149003b287(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0, x1);
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn i468361ff44cede0e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = i6b0591fa7b8f6120(l, lid0, live, x0, x2b, x2i, x4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = splat64(0u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32(x2b.wrapping_add(184u64 as usize) as *const u8, t10, 200);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t12, 200);
		let mut t14x = [0u32; 8];
		let mut t14y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), t13[r]); }
		for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
		let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
		let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t18 = cat_w(lo(t16), lo(t17));
		let t19 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t18;
		let t20 = cat_w(lo(t19), hi(t19));
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t22: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t23 = cat_w(t21, t22);
		let t24 = t20 + t23;
		let t25: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t26: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t27 = cat_w(lo(t25), lo(t26));
		let t28 = splat64(x2b.wrapping_add(4u64 as usize) as usize as u64) + t27;
		let t29 = cat_w(lo(t28), hi(t28));
		let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t32 = cat_w(t30, t31);
		let t33 = t29 + t32;
		let t34 = lda_u32(t33, t8);
		let t35: R<4>;
		let t36 = bits(&t8);
		if t36.count_ones() <= 2 {
			let t37 = words2(t11);
			let t38 = words2(t15);
			let t39 = words4(t24);
			let t40 = words2(t34);
			let mut t41 = [0u32; 16];
			let mut t42 = t36;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i7b7e133595d20b08(l, lid0, x0, t37[j], t38[j], ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				t41[j] = vgetq_lane_u32::<0>(t43[0]);
				t41[8 + j] = vgetq_lane_u32::<0>(t43[2]);
			}
			t35 = regs4(t41);
		} else {
			t35 = ic09d11408d72c496(l, lid0, t8, x0, t11, t15, t24, t34);
		}
		t6 = bsl_w(t8, t35, t6);
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 40);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 40);
	let t49: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
	let t50 = t48 + t49;
	let t51: R<2> = lo(t50);
	let t52 = t46 + cat_w(t51, Z2);
	sta_u64(t52, live, t6);
}

/// `ord_rank`.
pub(super) unsafe fn i46ae2be9bd83fe91(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = splat(x1);
	let t5 = clt_r(t3, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = x3 + t2;
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(x1);
		t6 = bsl_r(t8, t10, t6);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12 = clt_r(x6, x4);
		t11 = t11 & t12;
		if !any(&t11) { break; }
		let t13 = cne_r(x6, t0);
		let t14 = t11 & t13;
		let mut t15: R<2> = t13;
		if any(&t14) {
			let t16 = i38baaf1a958036ef(l, lid0, t14, x0, x6, x2);
			t15 = bsl_r(t14, t16, t15);
		}
		let mut t17 = Z2;
		let t18 = t11 & t15;
		let t19 = t11 & !t15;
		{
			let t20 = splat(1u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = Z2;
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = x5 + t17;
		x5 = bsl_r(t11, t22, x5);
		let t23 = t11 & live;
		let t24 = splat(1u32);
		let t25 = x6 + t24;
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `row_blob`.
pub(super) unsafe fn i47ba0f2193a79bd4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<2>, x4: u32, x5: &mut [R<2>; 3]) -> R<2> {
	let mut x6: [R<4>; 4] = [Z4; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat(x4.wrapping_add(x7));
		let t1 = ib6cb864c58723b56(l, lid0, live, x2, x3, t0);
		let t2 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t2] = bsl_w(live, t1, x6[t2]);
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = i329044a40e85405f(l, lid0, live, arg0, x1, &mut x6, &mut (*x5));
	return res;
}

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn i47ee47e1a735a2b7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn i488ccdf68f33ad5e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r])));
	let t6 = live & t5;
	{
		let t7 = cat_w(t6, t6);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10 = live & !t5;
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = words4(x1);
			let t13 = words4(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i4eeba803173490f2(l, lid0, splat(u32::MAX), x0, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			ia6dfdb76760e17b9(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i48e67b186993ebd1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn i493936ae7ed33754(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i4c1727501ae4e403(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = ic7a7950f2e7b8bd6(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		let t24 = splat(t23);
		let t25 = clt_r(t0, t24);
		let t26 = live & t25;
		if any(&t26) {
			i99c3a52c84c0089f(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
			ica8d8189e2f77cdb(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x10);
		}
		let t27 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t28 = ix_on(live, t16);
		let t29 = ld_u32((t27.as_ptr() as *const u8) as *const u8, t28, 184);
		let t30 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t31 = splat(t30);
		let t32 = t29 * t31;
		let t33 = clt_r(t0, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = i226ea8f45de36e2d(l, lid0, t34, t11.as_ptr(), x13);
			let t36 = bits(&t34);
			if t36.count_ones() <= 2 {
				let mut t37 = t36;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t39: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i5655f69a682d4ceb(l, lid0, x13, t38, t39, x10.wrapping_add(j as u32));
				}
			} else {
				i468361ff44cede0e(l, lid0, t34, x13, t22.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `runs_diff`.
#[inline]
pub(super) unsafe fn i4a0bf9b1f8d6fa07(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x2);
}

/// `ukl_sg_min`.
#[inline]
pub(super) unsafe fn i4a382eaf33a9c0b3(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i9587f3e8e66a8949(l, lid0, live, x0);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i4a404739023fb32e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	icb5db07f631dced2(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = iafb2cfadabd7f763(l, lid0, live, t4, x1, x2);
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn i4ab4556fcb100261(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z4;
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<4>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			let t14 = vld2q_u32((t11 as *const u32).add(8));
			t12 = R([t13.0, t14.0, t13.1, t14.1]);
		} else {
			let t15 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x14 = t12;
		let t16 = x14 * x14;
		let t17 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), uint32x4x2_t(t16[0], t16[2]));
			vst2q_u32((t17 as *mut u32).add(8), uint32x4x2_t(t16[1], t16[3]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `atom_is`.
pub(super) unsafe fn i4abd0f1cd393db9f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i34e4134dbb25b0cc(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = cne_r(t16, t0);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x8, t18);
		let t20 = t17 & t19;
		t15 = t15 & t20;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23 = clt_r(t22, x8);
			t21 = t21 & t23;
			if !any(&t21) { break; }
			let t24 = cge_r(x4, x5);
			let t25 = splat(x3);
			let t26 = t25 + x4;
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t24 | t32;
			let t34 = t21 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t21 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = x4 - t36;
			t21 = t21 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t39 = ceq_r(x8, t0);
		let t40 = ceq_r(x4, x5);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `room_of_room_of_inner`.
pub(super) unsafe fn i4abeb2e818257624(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<2>; 8] = [Z2; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = 0u32;
	x21 = 0u32;
	loop {
		if !(x21 < 8u32) { break; }
		let t15 = (x21 as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = Z2;
		x19[t15] = t16;
		let t17 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = i2f8ba3661375c634(l, lid0, x16);
	x23 = x9;
	loop {
		let t18 = iota(x23);
		let t19 = splat(x22);
		let t20 = clt_r(t18, t19);
		if !all(&t20) { break; }
		let t21 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x16, x23);
		let t22: R<2> = lo(t21);
		let t23 = splat(u32::MAX);
		ia9e6a71d72176419(l, lid0, t23, x15, t22, &mut x19);
		x23 = x23.wrapping_add(x10);
	}
	let mut t24 = live;
	loop {
		let t25 = iota(x23);
		let t26 = splat(x22);
		let t27 = clt_r(t25, t26);
		t24 = t24 & t27;
		if !any(&t24) { break; }
		let t28: R<4>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic7474d6b40a5db1b(l, lid0, x16, x23.wrapping_add(j as u32));
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t28 = regs4(t30);
		} else {
			t28 = i5b44927bd5e820af(l, lid0, t24, x16, x23);
		}
		let t34: R<2> = lo(t28);
		ia9e6a71d72176419(l, lid0, t24, x15, t34, &mut x19);
		let t35 = t24 & live;
		x23 = x23.wrapping_add(x10);
	}
	x20 = (x17.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	x24 = 0u32;
	loop {
		if !(x24 < 8u32) { break; }
		let t36 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x25 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x19[t36], x9, x10, arg8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t37 = iota(x9);
			let t38 = Z2;
			let t39 = ceq_r(t37, t38);
			let t40 = live & t39;
			{
				if any(&t40) { (x18.wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x24)) as u64) as usize) as *mut u64).write_unaligned((x25 as u64).wrapping_add(x20 as u64)); }
			}
		}
		let t41 = x24;
		x24 = x24.wrapping_add(1u32);
	}
}

/// `cache_find`.
pub(super) unsafe fn i4aeee474343c4bce(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: *const u8) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = id5f3bfe3600ac355(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = t0 & t1;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x6;
		let t6 = splat(x5);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x7, t9);
		let t11 = t2 & t10;
		{
			let t12 = splat(4294967295u32);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t2 & live;
		if any(&t13) {
			let t14: R<2>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = words2(x7);
				let t17 = words2(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib7152969f18dc84c(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = regs2(t18);
			} else {
				t14 = i3a66735e65fecdee(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21 = t13 & t14;
			{
				res = bsl_r(t21, x7, res);
				live = live & !t21;
			}
		}
		let t22 = t2 & live;
		let t23 = splat(1u32);
		let t24 = x6 + t23;
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = t24 & t25;
		t2 = t2 & live;
	}
	res
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i4b09f1674e15d1ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 2])))))));
	return res;
}

/// `merge_passes_inner`.
pub(super) unsafe fn i4b30025595293812(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_0: *const u8 = core::ptr::null();
	let mut x12_16: u32 = 0;
	let mut x12_20: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i4c1727501ae4e403(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12_0 = (t13.as_ptr() as *const *const u8).read_unaligned();
		x12_16 = (t13.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x12_20 = (t13.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		ieae073aaac9c3b04(l, lid0, live, t11.as_ptr(), x12_0, 12u32, x12_0, x12_16, x12_20, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), x10);
	}
}

/// `atoms_find`.
pub(super) unsafe fn i4b62cc365a9eee01(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u64) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	x7 = x2.wrapping_shr(32u64 as u32) as u32;
	x8 = (x2 as u32) & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x9 = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u32).read_unaligned();
		if ((x9) == (0u32)) {
			let t3 = splat(4294967295u32);
			res = bsl_r(t1, t3, res);
			live = live & !t1;
		}
		let t4 = t1 & live;
		if any(&t4) {
			x10 = x9.wrapping_sub(1u32);
			let mut t5: bool = (a0.wrapping_add((x6.wrapping_add(8u32.wrapping_mul(x8)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x7;
			if t5 {
				t5 = x10 >= x3;
			}
			let mut t6: bool = t5;
			if t6 {
				t6 = x10 < x4;
			}
			let mut t7 = splat(if t6 { u32::MAX } else { 0 });
			if (t6) {
				let t8: R<2>;
				let t9 = bits(&t4);
				if t9.count_ones() <= 2 {
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, x10.wrapping_sub(x3), x1);
						t10[j] = vgetq_lane_u32::<0>(t12[0]);
					}
					t8 = regs2(t10);
				} else {
					t8 = i2bde88909a74ba64(l, lid0, t4, x0, x10.wrapping_sub(x3), x1);
				}
				t7 = t8;
			}
			let t13 = t4 & t7;
			{
				let t14 = splat(x10);
				res = bsl_r(t13, t14, res);
				live = live & !t13;
			}
		}
		let t15 = t1 & live;
		x8 = x8.wrapping_add(1u32) & x5;
		t1 = t1 & live;
	}
	res
}

/// `cache_commit_commit_inner`.
pub(super) unsafe fn i4bae9d91ad1389cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ia633b00d1c38c00e(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x11.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `consolidate_seal_items_inner`.
pub(super) unsafe fn i4bc015fe106e84da(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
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
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i45687c8a530cd5f2(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i45687c8a530cd5f2(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `src_of`.
pub(super) unsafe fn i4c1727501ae4e403(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 40] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_16 = x4_8.wrapping_add(344usize);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t0 = [0u8; 40];
		(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
		(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
		(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
		(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
		(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	x4_16 = t1.wrapping_add(424usize);
	x4_36 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t2 = if60d0cd9fb8d3eb0(l, lid0, live, arg0, x6);
		let t3 = i8546fc99ad1db293(l, lid0, live, t2.as_ptr());
		x4_36 = x4_36.wrapping_add((t2.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub((t2.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_add(t3));
		x6 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t5 = [0u8; 40];
	(t5.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
	(t5.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
	(t5.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
	(t5.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
	(t5.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
	(t5.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
	(t5.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
	res = (t5.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i4c4ae921d2e5a9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_term`.
pub(super) unsafe fn i4cba1046224d8076(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = id0fda6ac88ec5cb5(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		let t9 = ix_on(t8, t0);
		let t10 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t9, 200);
		let t11: R<4>;
		let t12 = bits(&t8);
		if t12.count_ones() <= 2 {
			let t13 = words2(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = id5bdcfecad002ffa(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t11 = regs4(t14);
		} else {
			t11 = i0507a62c8f65f5b6(l, lid0, t8, x0b, x0i, x2);
		}
		let t18 = bits(&t8);
		if t18.count_ones() <= 2 {
			let t19 = words4(t10);
			let t20 = words2(x2);
			let t21 = words4(t11);
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 3u32, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64, ((t20[j] as usize).wrapping_mul(1) as u64) as i64, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64, 0i64, 0i64, 0i64);
			}
		} else {
			let t23 = cat_w(lo(x2), Z2);
			let t24 = splat64(0i64 as u64);
			ifba7792ff4535f2b(l, lid0, t8, x1b, x1i, 3u32, t10, t23, t11, 0i64, t24, t24);
		}
	}
	let t25 = live & !t7;
	if any(&t25) {
		let t26 = splat(46u32);
		let t27 = ceq_r(x4, t26);
		let t28 = t25 & t27;
		if any(&t28) {
			let t29: R<2>;
			let t30 = bits(&t28);
			if t30.count_ones() <= 2 {
				let t31 = words2(x2);
				let mut t32 = [0u32; 8];
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i3cedd136a561a54a(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t31[j]);
					t32[j] = t34;
				}
				t29 = regs2(t32);
			} else {
				t29 = i0ac4c53e50909020(l, lid0, t28, x0b, x0i, x2);
			}
			let t35 = Z2;
			let t36 = ceq_r(t29, t35);
			let t37 = t28 & t36;
			if any(&t37) {
				let mut t38 = t37;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t38, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					res = bsl_r(t38, t35, res);
					live = live & !t38;
					t38 = t38 & live;
					if any(&t38) {
						let t39 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t38 = t38 & t39;
					}
					if !any(&t38) { break; }
				}
			}
			let t40 = t28 & live;
			if any(&t40) {
				let t41 = ix_on(t40, t0);
				let t42 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t41, 200);
				let t43: R<2>;
				let t44 = bits(&t40);
				if t44.count_ones() <= 2 {
					let t45 = words2(x2);
					let mut t46 = [0u32; 8];
					let mut t47 = t44;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = i3cedd136a561a54a(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t45[j]);
						t46[j] = t48;
					}
					t43 = regs2(t46);
				} else {
					t43 = i0ac4c53e50909020(l, lid0, t40, x0b, x0i, x2);
				}
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = words4(t42);
					let t51 = words2(x2);
					let t52 = words2(t43);
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 4u32, ((t50[8 + j] as u64) << 32 | t50[j] as u64) as i64, ((t51[j] as usize).wrapping_mul(1) as u64) as i64, ((t52[j] as usize).wrapping_mul(1) as u64) as i64, 0i64, 0i64, 0i64);
					}
				} else {
					let t54 = cat_w(lo(x2), Z2);
					let t55 = cat_w(lo(t43), Z2);
					let t56 = splat64(0i64 as u64);
					ifba7792ff4535f2b(l, lid0, t40, x1b, x1i, 4u32, t42, t54, t55, 0i64, t56, t56);
				}
			}
		}
		let t57 = t25 & !t27;
		if any(&t57) {
			let t58 = splat(44u32);
			let t59 = ceq_r(x4, t58);
			let t60 = t57 & t59;
			if any(&t60) {
				let t61 = i40e441495d08937f(l, lid0, t60, x0b, x0i, x2, &mut x5);
				let t62 = !t61;
				let t63 = t60 & t62;
				if any(&t63) {
					let mut t64 = t63;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t64, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t65 = splat(1u32);
						res = bsl_r(t64, t65, res);
						live = live & !t64;
						t64 = t64 & live;
						if any(&t64) {
							let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t64 = t64 & t66;
						}
						if !any(&t64) { break; }
					}
				}
				let t67 = t60 & live;
				if any(&t67) {
					let t68 = ix_on(t67, t0);
					let t69 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t68, 200);
					let t70 = bits(&t67);
					if t70.count_ones() <= 2 {
						let t71 = words4(t69);
						let t72 = words2(x2);
						let t73 = words4(x5);
						let mut t74 = t70;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 5u32, ((t71[8 + j] as u64) << 32 | t71[j] as u64) as i64, ((t72[j] as usize).wrapping_mul(1) as u64) as i64, ((t73[8 + j] as u64) << 32 | t73[j] as u64) as i64, 0i64, 0i64, 0i64);
						}
					} else {
						let t75 = cat_w(lo(x2), Z2);
						let t76 = splat64(0i64 as u64);
						ifba7792ff4535f2b(l, lid0, t67, x1b, x1i, 5u32, t69, t75, x5, 0i64, t76, t76);
					}
				}
			}
			let t77 = t57 & !t59;
			if any(&t77) {
				let t78 = splat(43u32);
				let t79 = ceq_r(x4, t78);
				let t80 = t77 & t79;
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t81, 200);
					let t83 = bits(&t80);
					if t83.count_ones() <= 2 {
						let t84 = words4(t82);
						let t85 = words2(x2);
						let mut t86 = t83;
						while t86 != 0 {
							let j = t86.trailing_zeros() as usize;
							t86 &= t86 - 1;
							i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 6u32, ((t84[8 + j] as u64) << 32 | t84[j] as u64) as i64, ((t85[j] as usize).wrapping_mul(1) as u64) as i64, 0i64, 0i64, 0i64, 0i64);
						}
					} else {
						let t87 = cat_w(lo(x2), Z2);
						let t88 = splat64(0i64 as u64);
						ifba7792ff4535f2b(l, lid0, t80, x1b, x1i, 6u32, t82, t87, t88, 0i64, t88, t88);
					}
				}
				let t89 = t77 & !t79;
				if any(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t90, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t91 = splat(2u32);
						res = bsl_r(t90, t91, res);
						live = live & !t90;
						t90 = t90 & live;
						if any(&t90) {
							let t92 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t90 = t90 & t92;
						}
						if !any(&t90) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t93 = splat(4294967295u32);
		res = bsl_r(live, t93, res);
		live = live & !live;
	}
	res
}

/// `drop_parts_drop_items_inner`.
pub(super) unsafe fn i4cc38a2d39f65263(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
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
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i47ee47e1a735a2b7(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i47ee47e1a735a2b7(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `bi_kept`.
pub(super) unsafe fn i4ccf18149bba71f4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i31276e3c89038f92(l, lid0, live, arg0, a0, x2);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3 = i31276e3c89038f92(l, lid0, t1, arg0, a1, x2);
		t2 = bsl_r(t1, t3, t2);
	}
	res = t2;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4cdfbbebd37ec974(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = i8b0e142c3b13ecea(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = ib7152969f18dc84c(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `text_ascii`.
pub(super) unsafe fn i4d6d972c4caa7c28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i27dadecff22edf84(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `ukl_stc_window`.
pub(super) unsafe fn i4eeba803173490f2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `phase_digests`.
pub(super) unsafe fn i4f4acd993995d77b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	x7 = i09079509f58307b1(l, lid0, splat(u32::MAX), x1);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t1 = iota(x4.wrapping_add(x9));
		let t2 = splat(64u32);
		let t3 = clt_r(t1, t2);
		let t4 = iota(x10);
		let t5 = splat(x7);
		let t6 = clt_r(t4, t5);
		x11 = t3 & t6;
		x12 = t0;
		if any(&x11) {
			let t7: R<2>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(a1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
				let t8 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a1) as usize) * 1);
				t7 = R(core::array::from_fn(|r| vld1q_u32((t8 as *const u32).add(4 * r))));
			} else {
				let mut t9 = Z2;
				if ((x10.wrapping_mul(4u32).wrapping_add(a1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
					let t10 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a1) as usize) * 1);
					let t11 = (4u32 as usize) * 1;
					t9 = ldj_u32(|j| t10.add(j * t11) as *const u8);
				} else {
					let t12: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(a1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t13 = ix_on(x11, t12);
					t9 = ld_u32(a0 as *const u8, t13, 1);
				}
				t7 = t9;
			}
			let t14 = ic5ee6322d4b491b5(l, lid0, x11, x0, t7);
			x12 = bsl_w(x11, t14, x12);
			let t15: R<2>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add(a2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
				let t16 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a2) as usize) * 1);
				t15 = R(core::array::from_fn(|r| vld1q_u32((t16 as *const u32).add(4 * r))));
			} else {
				let mut t17 = Z2;
				if ((x10.wrapping_mul(4u32).wrapping_add(a2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&x11) {
					let t18 = (a0 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(a2) as usize) * 1);
					let t19 = (4u32 as usize) * 1;
					t17 = ldj_u32(|j| t18.add(j * t19) as *const u8);
				} else {
					let t20: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(a2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t21 = ix_on(x11, t20);
					t17 = ld_u32(a0 as *const u8, t21, 1);
				}
				t15 = t17;
			}
			let t22 = splat(1u32);
			let t23 = ceq_r(t15, t22);
			let mut t24 = Z4;
			let t25 = x11 & t23;
			let t26 = x11 & !t23;
			{
				t24 = bsl_w(t25, x12, t24);
			}
			{
				let t27 = splat64(0u64) - x12;
				t24 = bsl_w(t26, t27, t24);
			}
			x12 = bsl_w(x11, t24, x12);
		}
		let t28 = i24f7515e5b43807d(l, lid0, x12, x4, x5, arg8_x6);
		let t29 = iota(0u32);
		x13_0 = ld_u64((t28.as_ptr() as *const u8) as *const u8, t29, 16);
		x13_8 = ld_u64((t28.as_ptr() as *const u8).wrapping_add(8) as *const u8, t29, 16);
		if any(&x11) {
			let t30 = x8 + x13_0;
			let t31 = iota(x2i);
			let t32 = ix_on(x11, t31);
			let t33 = ld_u64(x2b as *const u8, t32, 40);
			let t34 = ix_on(x11, t31);
			let t35 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t34, 40);
			let t36: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t37 = t35 + t36;
			let t38: R<2> = lo(t37);
			let t39 = t33 + cat_w(t38, Z2);
			sta_u64(t39, x11, t30);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t40 = iota(x4);
		let t41 = Z2;
		let t42 = ceq_r(t40, t41);
		let t43 = live & t42;
		if any(&t43) {
			let t44 = iota(x2i);
			let t45 = ix_on(t43, t44);
			let t46 = ld_u64(x2b as *const u8, t45, 40);
			let t47 = ix_on(t43, t44);
			let t48 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
			let t49 = splat(8u32.wrapping_mul(x3));
			let t50 = t48 + t49;
			let t51: R<2> = lo(t50);
			let t52 = t46 + cat_w(t51, Z2);
			sta_u64(t52, t43, x8);
		}
	}
}

/// `runs_claim`.
pub(super) unsafe fn i4f68bfb41868674e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i1e5b5188ef48fa5e(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i53c6808f93654530(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn i4f8255c95bf38ab1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t7: R<2>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = regs2(t9);
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i5dc72bf57abba578(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ia65343ff4ace0611(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ia65343ff4ace0611(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i4ffaa5eee5fc2c74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4 = words2(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `clif_rows_at`.
pub(super) unsafe fn i5017dbf7737d8b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i20806e5a1a1214f9(l, lid0, live, t4, x4, t5);
	x9 = id08793eb1f8b5ee0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `phase_freeze`.
#[inline]
pub(super) unsafe fn i5079dec3c3119117(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ib9507f17ac7b4be4(l, lid0, live, x1);
	let t1 = id9d23cc5afbd9b0a(l, lid0, live, x0);
	i5593c94f1575f9de(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = i9d514009506246fc(l, lid0, live, x1);
	i5593c94f1575f9de(l, lid0, live, x1, t2, 0u32, 0u32);
	let t3 = ieae8c45a690e4b58(l, lid0, live, x1);
	i5593c94f1575f9de(l, lid0, live, x1, t3, 0u32, 0u32);
}

/// `ukl_max`.
#[inline]
pub(super) unsafe fn i510e486e7e244b00(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn i51754b9c7593d87a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 4160];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z2; 5];
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = iab34c4bd506d667e(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z2;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = if8b6d4dfd3af0a70(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = x21 + t20;
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24 = clt_r(t22, t23);
		t21 = t21 & t24;
		if !any(&t21) { break; }
		let t25: R<4>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = regs4(t27);
		} else {
			t25 = i5b44927bd5e820af(l, lid0, t21, x16, x22);
		}
		let t31 = if8b6d4dfd3af0a70(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32 = x21 + t31;
		x21 = bsl_r(t21, t32, x21);
		let t33 = t21 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36 = ceq_r(t35, t15);
		let t37 = live & t36;
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = ifdd8b38b53c3bef1(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t39)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43 = clt_r(t41, t42);
		let mut t44 = Z2;
		let t45 = !t43;
		if any(&t43) {
			let t46: R<4>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = regs4(t48);
			} else {
				t46 = i5b44927bd5e820af(l, lid0, t43, x16, x26);
			}
			let t52 = if8b6d4dfd3af0a70(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = bsl_r(t43, t52, t44);
		}
		{
			t44 = bsl_r(t45, t15, t44);
		}
		x27 = t44;
		let t53 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55 = cne_r(x27, t15);
		if any(&t55) {
			let t56: R<4>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = regs4(t58);
			} else {
				t56 = i5b44927bd5e820af(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63 = t62 + x24;
			let t64 = t63 + x28_0;
			let t65 = if8b6d4dfd3af0a70(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `consolidate_stats_items_n`.
pub(super) unsafe fn i51a343f89b887ee3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4c1727501ae4e403(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
		let t6 = ie2154e8c23f0b53a(l, lid0, live, x8, t5);
		t4 = i3985493897ff55d0(l, lid0, live, t6.as_ptr());
	}
	res = t4;
	return res;
}

