//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i2c1faffbd69db481(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 32);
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
				let t42 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !(any(&t38)) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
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
			let t57 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i6f2a6b6b49b16ad8(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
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
						let t91 = i8496cafe75f9d9c3(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `umax`.
#[inline(never)]
pub(super) unsafe fn i2c2ad28c3ac66fa3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = cgt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `change_rows_change_items_n`.
#[inline(always)]
pub(super) unsafe fn i2c3a5325d44b9233(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ix_ordered`.
#[inline(never)]
pub(super) unsafe fn i2d7a9816beac3e5e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i722b67144445c4a8(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = add_r(t0, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	let t5 = lda_u32(t4, live);
	let t6 = [Z; 8];
	res = cne_r(t5, t6);
	return res;
}

/// `sk_cell`.
#[inline(never)]
pub(super) unsafe fn i2de9ff3b0177a601(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(32u32);
	let t1 = mul_r(x0, t0);
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = add_r(t1, t3);
	let t5 = splat(1u32);
	res = sub_r(t4, t5);
	return res;
}

/// `ukl_ld_window`.
#[inline(never)]
pub(super) unsafe fn i2e0e4e6c9f86c73e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = add64(x0, x1);
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = add64(x0, x1);
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = add64(x0, x1);
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = add64(x0, x1);
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), [Z; 8]);
		return res;
	}
	let t7 = add64(x0, x1);
	let t8 = add64(x0, x1);
	let t9 = splat(7u32);
	let t10 = and_r(lo(t8), t9);
	let t11: [uint32x4_t; 8] = lo(t10);
	x3 = sub64(t7, cat_w(t11, [Z; 8]));
	let t12 = addrs_w(x3, live);
	let t13 = add64(x0, x1);
	let t14 = and_r(lo(t13), t9);
	let t15 = splat(8u32);
	x4 = mul_r(t14, t15);
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = [Z; 8];
	let t19 = cne_r(x4, t18);
	let t20 = splat((x2).wrapping_mul(8u32));
	let t21 = add_r(x4, t20);
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = and_r(t19, t23);
	let mut t25 = [Z; 16];
	let t26 = and_r(live, t24);
	let t27 = bic_r(live, t24);
	{
		let t28 = add64(x3, splat64((1u64).wrapping_mul(8u64)));
		let t29: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = sub_r(t22, x4);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = orr_r(x5, t33);
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `ukl_tg_reduce64`.
#[inline(never)]
pub(super) unsafe fn i2e2d793b10bad174(l: &Launch, lid0: u32, x0: u32, mut x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8_x4: *const u8) -> [uint32x4_t; 16] {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	x5 = (x2 & 31u32);
	x6 = (x2 >> 5);
	x7 = (x3).checked_div(32u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		let t0 = ic927169779220621(l, lid0, x1, x8);
		x1 = ie71897ca453534d2(l, lid0, x0, x1, t0);
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t1 = iota(x5);
		let t2 = [Z; 8];
		let t3 = ceq_r(t1, t2);
		let t4 = and_r(live, t3);
		{
			let t5: [uint32x4_t; 8] = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add(((((2u32).wrapping_mul(x6)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t5)[j]);
			}
			let t7 = shr64(x1, ((32u64) as u32));
			let t8: [uint32x4_t; 8] = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((((((2u32).wrapping_mul(x6)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t8)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x9 = splat64(((((((arg8_x4.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x4.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))));
	x10 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x10) < (x7))) { break; }
		let t10: u64 = ((((((arg8_x4.wrapping_add((((((2u32).wrapping_mul(x10)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x4.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
		let t11 = splat64(t10);
		x9 = i7b7c85acc02c2f8d(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = (x10).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `consolidate_stats_inner`.
#[inline(never)]
pub(super) unsafe fn i2e71b581e6e1c835(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t35 = i9225d9aea2f3d601(l, lid0, splat(u32::MAX), (t16.as_ptr() as *const u8), 0u32);
	let t36 = i5b6da504ba9f24fe(l, lid0, splat(u32::MAX), x17, t35);
	i35b977ba5a088548(l, lid0, x17, (t34.as_ptr() as *const u8), 0u32, (t36.as_ptr() as *const u8), 0u32, x13, x9, x10, arg8_x7);
}

/// `cache_sizes`.
#[inline(never)]
pub(super) unsafe fn i2ea74c3d9427f759(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	res = i3e558069f4f5f7f3(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `state_owner`.
#[inline(never)]
pub(super) unsafe fn i2f10dfb0c9cfc788(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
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
		let t3 = if8422deec4cd9356(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t8, t0);
		if any(&t9) {
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t0, t10);
			let t13 = bic_r(t0, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t0, t11, res);
			live = bic_r(live, t0);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		return res;
	}
	res
}

/// `delta_sort_from`.
#[inline(never)]
pub(super) unsafe fn i2f55bcabb67d7702(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		t7 = bsl_r(t8, x3, t7);
	}
	{
		t7 = bsl_r(t9, x2, t7);
	}
	res = t7;
	return res;
}

/// `phase_ixmarks`.
#[inline(never)]
pub(super) unsafe fn i2f7c799406637bc1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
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
				let t105 = ibc0c92aa82f79696(l, lid0, t75, x0, t77, t81, t85, t94, t104);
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

/// `consolidate_stats_items_n`.
#[inline(never)]
pub(super) unsafe fn i2f8458dfa60b24d4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t16 = i9225d9aea2f3d601(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t17 = i5b6da504ba9f24fe(l, lid0, t14, x8, t16);
		let t18: [uint32x4_t; 8];
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(36));
				let t23 = iaa1c5ac16ab33bdf(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i6e6b453e20e54496(l, lid0, t14, (t17.as_ptr() as *const u8), 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `rr_extra`.
#[inline(always)]
pub(super) unsafe fn i2fbcb23ccdec153b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4e95620788e18839(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	res = cne_r(t2, t3);
	return res;
}

/// `merge_ranks_items_n`.
#[inline(never)]
pub(super) unsafe fn i304b9f6f8ca5b381(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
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
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = add64(t17, splat64(20u64));
		let t19 = lda_u32(t18, t14);
		let t20 = i8f5c2dc3a8947b95(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t21 = i2c2ad28c3ac66fa3(l, lid0, t14, t19, t20);
		let t22 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t26 = mul_r(t24, t25);
		let t27: [uint32x4_t; 8];
		let t28 = bits(&t14);
		if t28.count_ones() <= 2 {
			let t29 = words8(t21);
			let t30 = words8(t26);
			let mut t31 = [0u32; 32];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = splat(t29[j]);
				let t34 = splat(t30[j]);
				let t35 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t33, t34);
				t31[j] = vgetq_lane_u32::<0>(t35[0]);
			}
			t27 = regs8(t31);
		} else {
			t27 = i2c2ad28c3ac66fa3(l, lid0, t14, t21, t26);
		}
		t12 = bsl_r(t14, t27, t12);
	}
	res = t12;
	return res;
}

/// `layer_part`.
#[inline(never)]
pub(super) unsafe fn i3056c6ef8c8113d6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
		let t11 = i4eb437be4f5090a7(l, lid0, t5, t9, x5, t10);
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
		let t23 = i4eb437be4f5090a7(l, lid0, t18, t21, x2, t22);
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

/// `sk_remove`.
#[inline(never)]
pub(super) unsafe fn i31109209d37b6156(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: u64) {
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
					let t122 = if91d9224c05a077a(l, lid0, live, x0, x4);
					let t123 = add64(x0, splat64(80u64));
					let t124: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((80u64) as u64 as usize));
					let t125: [uint32x4_t; 8] = lo(x4);
					let t126 = add64(t123, cat_w(t125, [Z; 8]));
					let t127 = splat(((t122) as u32));
					sta_u8(t126, live, t127);
				}
			}
		}
	}
}

/// `clif_f16_end_stated`.
#[inline(always)]
pub(super) unsafe fn i315d5ceef27a5508(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ie0b151389bea2a32(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i6e3fb49af8f703a8(l, lid0, live, x0, &mut (*x1), x2);
	res = add_r(t0, t1);
	return res;
}

/// `k_arity`.
#[inline(never)]
pub(super) unsafe fn i31b1213b5ff1af03(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> [uint32x4_t; 8] {
	let mut x1 = [[0u8; 32]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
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
	res = ld_u32(((x1.as_mut_ptr() as *const u8)).wrapping_add(((((x0) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t13, 32);
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
pub(super) unsafe fn i32125ed8fef2fe2f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
pub(super) unsafe fn i332228072c1af934(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i96013961d338e66c(l, lid0, live, x0, x1, x2);
	res = i4739ec65ac1b3af8(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `blk`.
#[inline(always)]
pub(super) unsafe fn i335cdf2d5e145d93(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i347afbd61010218f(l, lid0, live, x0, x1);
	let t1 = add64(t0, splat64(16u64));
	res = lda_u64(t1, live);
	return res;
}

/// `parts_rel`.
#[inline(always)]
pub(super) unsafe fn i336ea059f4954a88(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(344u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `ord_a0`.
#[inline(never)]
pub(super) unsafe fn i3473e545efdb0029(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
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
		let t11 = ld_u32((x0b).wrapping_add((104u64) as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32((x0b).wrapping_add((116u64) as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `desc_row`.
#[inline(never)]
pub(super) unsafe fn i347afbd61010218f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [[Z; 16]; 5];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = add64(x0, splat64(8u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		// Rounds of one condition: every lane goes on.
		let t5 = lt64(x4, x5);
		let t6 = and_r(t5, live);
		if !(any(&t6)) { break; }
		let t7 = add64(x4, x5);
		let t8 = splat(2u32);
		let (mut t9xl, mut t9xh, mut t9yl, mut t9yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t9xl.as_mut_ptr().add(0), t7[0]); vst1q_u32(t9xh.as_mut_ptr().add(0), t7[8]); vst1q_u32(t9yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t9yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(4), t7[1]); vst1q_u32(t9xh.as_mut_ptr().add(4), t7[9]); vst1q_u32(t9yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t9yh.as_mut_ptr().add(4), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(8), t7[2]); vst1q_u32(t9xh.as_mut_ptr().add(8), t7[10]); vst1q_u32(t9yl.as_mut_ptr().add(8), t8[2]); vst1q_u32(t9yh.as_mut_ptr().add(8), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(12), t7[3]); vst1q_u32(t9xh.as_mut_ptr().add(12), t7[11]); vst1q_u32(t9yl.as_mut_ptr().add(12), t8[3]); vst1q_u32(t9yh.as_mut_ptr().add(12), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(16), t7[4]); vst1q_u32(t9xh.as_mut_ptr().add(16), t7[12]); vst1q_u32(t9yl.as_mut_ptr().add(16), t8[4]); vst1q_u32(t9yh.as_mut_ptr().add(16), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(20), t7[5]); vst1q_u32(t9xh.as_mut_ptr().add(20), t7[13]); vst1q_u32(t9yl.as_mut_ptr().add(20), t8[5]); vst1q_u32(t9yh.as_mut_ptr().add(20), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(24), t7[6]); vst1q_u32(t9xh.as_mut_ptr().add(24), t7[14]); vst1q_u32(t9yl.as_mut_ptr().add(24), t8[6]); vst1q_u32(t9yh.as_mut_ptr().add(24), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(28), t7[7]); vst1q_u32(t9xh.as_mut_ptr().add(28), t7[15]); vst1q_u32(t9yl.as_mut_ptr().add(28), t8[7]); vst1q_u32(t9yh.as_mut_ptr().add(28), Z);
		for j in 0..32 { let q = (((t9xh[j] as u64) << 32 | t9xl[j] as u64) as u64).checked_div(((t9yh[j] as u64) << 32 | t9yl[j] as u64) as u64).unwrap_or(0) as u64; t9xl[j] = q as u32; t9xh[j] = (q >> 32) as u32; }
		let t10: [uint32x4_t; 8] = [vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4)), vld1q_u32(t9xl.as_ptr().add(8)), vld1q_u32(t9xl.as_ptr().add(12)), vld1q_u32(t9xl.as_ptr().add(16)), vld1q_u32(t9xl.as_ptr().add(20)), vld1q_u32(t9xl.as_ptr().add(24)), vld1q_u32(t9xl.as_ptr().add(28))];
		let t11: [uint32x4_t; 8] = [vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4)), vld1q_u32(t9xh.as_ptr().add(8)), vld1q_u32(t9xh.as_ptr().add(12)), vld1q_u32(t9xh.as_ptr().add(16)), vld1q_u32(t9xh.as_ptr().add(20)), vld1q_u32(t9xh.as_ptr().add(24)), vld1q_u32(t9xh.as_ptr().add(28))];
		x6 = cat_w(t10, t11);
		let t12 = mul64(x6, splat64(32u64));
		let t13 = add64(x3, t12);
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = and_r(t15, live);
		if any(&t16) {
			x4 = add64(x6, splat64(1u64));
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = mul64(x4, splat64(32u64));
	let t19 = add64(x3, t18);
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = and_r(t17, t21);
	let mut t23 = [Z; 16];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		let t26 = mul64(x4, splat64(32u64));
		let t27 = add64(x3, t26);
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i35994010f9e71581(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x4);
		let t1 = clt_r(t0, x1);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = add64(x2, splat64((((x4) as u64)).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, live);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = shl64(cat_w(t5, [Z; 8]), (((((16u32).wrapping_mul(x4)) as u64)) as u32));
		x3 = orr_r(x3, t6);
		let t7 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t8: [uint32x4_t; 8] = lo(x1);
	let t9 = shl64(cat_w(t8, [Z; 8]), ((40u64) as u32));
	let t10: [uint32x4_t; 8] = lo(x0);
	let t11 = eor_r(cat_w(t10, [Z; 8]), t9);
	x5 = mul64(t11, splat64(11400714819323198485u64));
	let t12 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t12);
	let t13 = shr64(x5, ((29u64) as u32));
	x5 = eor_r(x5, t13);
	let t14 = shr64(x5, ((32u64) as u32));
	res = lo(t14);
	return res;
}

/// `blob_find`.
#[inline(never)]
pub(super) unsafe fn i35b90bb2b2e62e53(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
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
	x5 = ib358d8040809e9c7(l, lid0, live, t7);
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
			let t17 = i4ac94ae4f513be3b(l, lid0, t12, t14, t15, x5, t16);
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
			let t28 = i4ac94ae4f513be3b(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = iota(x3i);
			let t31 = words8(t30);
			stj_u32(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64(((arg0) as usize as u64));
			let t33 = splat(x1);
			let t34 = splat(5u32);
			let t35 = i4ac94ae4f513be3b(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words8(t30);
			stj_u64(t24, t35, |j| ((x3b).wrapping_add((8u64) as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64(((arg0) as usize as u64));
			let t38 = splat(x1);
			let t39 = splat(6u32);
			let t40 = i4ac94ae4f513be3b(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words8(t30);
			stj_u64(t24, t40, |j| ((x3b).wrapping_add((16u64) as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = bic_r(live, t24);
		}
		let t43 = and_r(t8, live);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t46);
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = ib358d8040809e9c7(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t50 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = bic_r(live, live);
	}
	res
}

/// `phase_stats`.
#[inline(never)]
pub(super) unsafe fn i35b977ba5a088548(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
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
		x16 = i81ed1dea64fea392(l, lid0, t26, x0, t29, x15, x9);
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
	x13 = i2e2d793b10bad174(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i2e2d793b10bad174(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t40 = [Z; 8];
		let t41 = cne_r(t25, t40);
		let t42 = and_r(live, t41);
		{
			live = bic_r(live, t42);
		}
		if any(&live) {
			let t43 = iota(x1i);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x1b as *const u8, t44, 40);
			let t46 = ix_on(live, t43);
			let t47 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t46, 40);
			let t48 = splat(16u32);
			let t49 = mul_r(t48, x3);
			let t50 = add_r(t47, t49);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = add64(t45, cat_w(t51, [Z; 8]));
			sta_u64(t52, live, x13);
			let t53 = ix_on(live, t43);
			let t54 = ld_u64(x1b as *const u8, t53, 40);
			let t55 = ix_on(live, t43);
			let t56 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t55, 40);
			let t57 = mul_r(t48, x3);
			let t58 = add_r(t56, t57);
			let t59 = splat(8u32);
			let t60 = add_r(t58, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(t54, cat_w(t61, [Z; 8]));
			sta_u64(t62, live, x14);
		}
	}
}

/// `clif_f16_parent_step`.
#[inline(never)]
pub(super) unsafe fn i36353e2330ddaa7d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = sub_r(x2, t4);
		x4 = i2bdece6ee0a799c1(l, lid0, live, x0, x1, x3);
		let t5 = and_r(lo(x4), t4);
		let t6 = eq64(cat_w(t5, [Z; 8]), splat64(0u64));
		let t7 = and_r(live, t6);
		{
			let t8 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t7, t8, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t9 = shr64(x4, ((2u64) as u32));
			x5 = lo(t9);
			let t10 = sub_r(x5, t4);
			let t11 = cge_r(t10, x2);
			let t12 = and_r(live, t11);
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = bic_r(live, t12);
			}
			if any(&live) {
				x6 = sub_r(x2, x5);
				let t14 = splat(2u32);
				let t15 = and_r(lo(x4), t14);
				let t16 = ne64(cat_w(t15, [Z; 8]), splat64(0u64));
				let t17 = and_r(live, t16);
				{
					let t18 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t17, t18, res);
					live = bic_r(live, t17);
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = and_r(live, t19);
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = bic_r(live, t20);
					}
					if any(&live) {
						let t22: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t23 = splat((t22) as u32);
						let t24 = splat(((t22) >> 32) as u32);
						let t25 = orr_r(t23, x6);
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `own_live`.
#[inline(never)]
pub(super) unsafe fn i36aa0656d6eb15f5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = i103d25ef749016b8(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = i6521578ba54439a8(l, lid0, t0, x0, x6);
		let t3 = id672da3831c92995(l, lid0, t0, (t2.as_ptr() as *const u8), 0u32, x5, x4);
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

/// `sk_decode_cleared`.
#[inline(never)]
pub(super) unsafe fn i36ab3d30e35c5ebf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x4 = id3b9531b952dcf11(l, lid0, live, x0, x1, x2, x3, ((1i32) != 0));
	let t0 = mvn_r(x4);
	let t1 = and_r(t0, live);
	if any(&t1) {
		i0ae8706c63335b20(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `intern_scan_items_n`.
#[inline(always)]
pub(super) unsafe fn i372386069404e716(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i37494a638a34d22b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i5aff97561a4d5c72(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 4160);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 4160);
		let t10 = splat(5u32);
		let t11 = i4eb437be4f5090a7(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 4160);
		let t15 = splat(3u32);
		let t16 = i4eb437be4f5090a7(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			// Lanes part: each its own rounds.
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !(any(&t17)) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 4160);
			i54d201653c56da02(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 4160);
			let t24 = splat(1u32);
			let t25 = i4eb437be4f5090a7(l, lid0, t17, t23, x8, t24);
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
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 4160);
			let t37 = splat(1u32);
			let t38 = i4eb437be4f5090a7(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_start`.
#[inline(always)]
pub(super) unsafe fn i37fe9192d745a96a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	res = lda_u32(t0, live);
	return res;
}

/// `digest_before`.
#[inline(never)]
pub(super) unsafe fn i386a19db01338b27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = i8f5c2dc3a8947b95(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = and_r(live, t0);
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8 = add_r(x3, t7);
		let t9 = splat(1u32);
		let t10 = sub_r(t8, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6)));
		let t12 = splat(8u32);
		let t13 = mul_r(t12, t11);
		let t14 = add_r(t6, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t4, cat_w(t15, [Z; 8]));
		let t17 = lda_u64(t16, t1);
		res = bsl_w(t1, t17, res);
		live = bic_r(live, t1);
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t21, 40);
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6)));
		let t24 = splat(8u32);
		let t25 = mul_r(t24, t23);
		let t26 = add_r(t22, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t20, cat_w(t27, [Z; 8]));
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t32, 40);
		let t34 = mul_r(t24, x2);
		let t35 = add_r(t33, t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37 = add64(t31, cat_w(t36, [Z; 8]));
		let t38 = lda_u64(t37, live);
		let t39 = add64(t29, t38);
		res = bsl_w(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_seal_inner`.
#[inline(never)]
pub(super) unsafe fn i38d32f983f1f286a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((0i32) != 0));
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
		let t21 = i1a6450ccb336631b(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t22 = mvn_r(t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			i4b28e1ec67e4c135(l, lid0, t23, (t10.as_ptr() as *const u8), 0u32, x12);
		}
		let t24 = splat64(0u64);
		iec32ba20d202fa3e(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x12, t24);
	}
}

/// `sk_bucket`.
#[inline(always)]
pub(super) unsafe fn i38d9e425a9a89bac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = shr64(x0, ((8u64) as u32));
	let t1 = splat(255u32);
	res = and_r(lo(t0), t1);
	return res;
}

/// `k0_total`.
#[inline(never)]
pub(super) unsafe fn i394eac75ede6698c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(400u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	res = lda_u32(t5, live);
	return res;
}

/// `ukl_atomic_max`.
#[inline(always)]
pub(super) unsafe fn i39c513c2370af15b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5_x0: *const u8, x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z));
	let t1 = vmaxvq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(vmaxq_u32(t0[0], t0[1]), t0[2]), t0[3]), t0[4]), t0[5]), t0[6]), t0[7]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `clif_rel_key_mix`.
#[inline(never)]
pub(super) unsafe fn i3a185f5d84a3618b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = eor_r(x5, x6);
	x8 = mul64(x7, splat64(11400714819323198485u64));
	x9 = shr64(x8, ((29u64) as u32));
	x10 = eor_r(x8, x9);
	res = x10;
	return res;
}

/// `cands_of`.
#[inline(never)]
pub(super) unsafe fn i3a27f8f2f7e794a1(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [[u8; 24]; 32] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20, mut x5_40] = [[Z; 8]; 5];
	let mut x5_16 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i5a9509c751126ca6(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i5a9509c751126ca6(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = splat(a1);
	x4 = [Z; 8];
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x3, t0);
		let t2 = splat(a0);
		let t3 = cne_r(x3, t2);
		let t4 = and_r(t1, t3);
		if !(any(&t4)) { break; }
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = if8422deec4cd9356(l, lid0, splat(u32::MAX), t5, x3);
		let t7 = iota(0u32);
		x5_16 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 64);
		let t8 = addrs_w(x5_16, splat(u32::MAX));
		x5_40 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t9 = ic9090804ad4f297b(l, lid0, splat(u32::MAX), x5_16);
		let t10 = i37fe9192d745a96a(l, lid0, splat(u32::MAX), x5_16);
		let t11 = sub_r(t9, t10);
		x4 = add_r(x4, t11);
		x3 = x5_40;
	}
	let t12 = splat(a0);
	let t13 = cne_r(x3, t12);
	x2_20 = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if ((a0) == (4294967295u32)) { u32::MAX } else { 0 }), t13[r]));
	let mut t14 = [Z; 8];
	let t15 = mvn_r(x2_20);
	{
		let t16: u32;
		if ((x2_8) > (x2_12)) {
			t16 = x2_8;
		} else {
			t16 = x2_12;
		}
		let t17 = splat(t16);
		t14 = bsl_r(x2_20, t17, t14);
	}
	{
		let t18 = splat((x2_12).wrapping_sub(x2_8));
		let t19 = add_r(t18, x4);
		t14 = bsl_r(t15, t19, t14);
	}
	x2_16 = t14;
	let mut t20 = [[0u8; 24]; 32];
	let t21 = words8(x2_16);
	let t22 = words8(x2_20);
	for j in 0..32 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t20[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(20) as *mut bool).write_unaligned((t22[j] != 0)); (t20[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t20[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..32 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn i3a7ad2401083f005(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t45 = iota(x3i);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(t45[r]));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(t45[r]));
		let t48 = cat_w(t46, t47);
		let t49 = add64(splat64(((x3b) as usize as u64)), t48);
		let t50 = cat_w(lo(t49), hi(t49));
		i9a96693cefb47d7c(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = add_r(x8, t51);
		let t53 = add_r(x8, t4);
		let t54 = mul_r(x4, t2);
		let t55 = add_r(t53, t54);
		ie67d6ae9156e5323(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `due_to_merge`.
#[inline(never)]
pub(super) unsafe fn i3ad43e02cbfd80dc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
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
	res = x4;
	return res;
}

/// `clif_f16_side`.
#[inline(never)]
pub(super) unsafe fn i3b03f44e20957b99(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = (44u32).wrapping_add((4u32).wrapping_mul(x2));
	x4 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = (60u32).wrapping_add((4u32).wrapping_mul(x2));
	x5 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t1);
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = splat(4u32);
	let t3 = mul_r(x6, t2);
	let t4 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = mul_r(x6, t2);
	let t6 = add_r(t5, t2);
	let t7 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = add_r(t8, t9);
	x9 = core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t11 = mul_r(x6, t2);
	let t12 = sub_r(x9, t11);
	x10 = ic66877c3eb8a5d9c(l, lid0, live, t2, t12);
	let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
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
		let t25 = ic66877c3eb8a5d9c(l, lid0, t19, t24, x8);
		let t26 = id8bec8fd8f07f0b1(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t27: [uint32x4_t; 8] = lo(t26);
		t17 = bsl_r(t19, t27, t17);
	}
	x12 = t17;
	let t28 = splat(2u32);
	let t29 = mul_r(t28, x11);
	let t30 = add_r(x7, t29);
	let t31 = ic66877c3eb8a5d9c(l, lid0, live, t30, x8);
	let t32 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, t31, 2u32);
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
		// Lanes part: each its own rounds.
		let t36 = clt_r(x19, x13);
		t35 = and_r(t35, t36);
		if !(any(&t35)) { break; }
		let t37 = add_r(x14, x19);
		let t38 = ic66877c3eb8a5d9c(l, lid0, t35, t37, x8);
		x20 = id8bec8fd8f07f0b1(l, lid0, t35, x0, &mut (*x1), x4, t38, 8u32);
		let t39 = orr_r(x20, splat64(x16));
		let t40 = and_r(x17, splat64(!(x16)));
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
		let t58 = i83e4c1146d101f9d(l, lid0, t35, t50);
		let t59 = add_r(x18, t58);
		x18 = bsl_r(t35, t59, x18);
		let t60 = and_r(t35, live);
		x19 = add_r(x19, t48);
	}
	x12 = x18;
	let t61 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 16u32);
	let t62: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t61[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t63 = splat(15u32);
	x24 = and_r(t62, t63);
	let t64 = splat(1u32);
	let t65 = sub_r(x10, t64);
	let t66 = mul_r(t28, t65);
	let t67 = add_r(x7, t66);
	let t68 = ic66877c3eb8a5d9c(l, lid0, live, t67, x8);
	let t69 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, t68, 2u32);
	x25 = lo(t69);
	let t70 = add_r(x14, x25);
	let t71 = mul_r(x12, x24);
	let t72 = add_r(t70, t71);
	x26 = ic66877c3eb8a5d9c(l, lid0, live, t72, x8);
	let t73 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t74 = i782cd39214e5e9d5(l, lid0, live, x24);
	res = and_r(t73, t74);
	return res;
}

/// `parts_len`.
#[inline(always)]
pub(super) unsafe fn i3c6dc8bcdedbe1e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `doc_of`.
#[inline(never)]
pub(super) unsafe fn i3c8649032e68d658(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 32] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = if7427150a26a82ee(l, lid0, live, t0, t1);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = if7427150a26a82ee(l, lid0, live, t3, t4);
	let t6 = splat64(((arg0) as usize as u64));
	let t7 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = if7427150a26a82ee(l, lid0, live, t6, t7);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((arg1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = if7427150a26a82ee(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = iefe777c103654daa(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `k0_places`.
#[inline(always)]
pub(super) unsafe fn i3ca098e3b64bf091(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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

/// `cache_index_one`.
#[inline(never)]
pub(super) unsafe fn i3cdb25f3f3ce213e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x5: [[uint32x4_t; 8]; 4] = [[Z; 8]; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i957dd3e86c77cd55(l, lid0, live, x0);
	x3 = i8d3a53570ff4dfc9(l, lid0, live, x0);
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x4 = lda_u32(t3, live);
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t4 = i8150f7a37d234bd7(l, lid0, live, x0, x1, x6);
		let t5 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		x5[t5] = bsl_r(live, t4, x5[t5]);
		let t6 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t7: [uint32x4_t; 8] = lo(x1);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	let t9 = lda_u32(t8, live);
	let t10 = i5bae7529bb81267d(l, lid0, live, t9, x4, &mut x5);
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
				let mut x0_j: *const u8 = (((t16[32 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				let t17 = words8(x2);
				let mut x2_j: u32 = t17[j];
				let t18 = words8(x3);
				let mut x3_j: u32 = t18[j];
				let t19 = words8(x7);
				let mut x7_j: u32 = t19[j];
				loop {
					if !((((x0_j.wrapping_add((((x3_j).wrapping_add((4u32).wrapping_mul(x7_j))) as u64) as usize) as *const u32).read_unaligned()) != (0u32))) { break; }
					x7_j = (((x7_j).wrapping_add(1u32)) & ((x2_j).wrapping_sub(1u32)));
				}
				let mut t20 = words8(x7);
				t20[j] = x7_j as u32;
				x7 = regs8(t20);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t21 = mul_r(t0, x7);
		let t22 = add_r(x3, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		let t25 = lda_u32(t24, t13);
		let t26 = [Z; 8];
		let t27 = cne_r(t25, t26);
		t13 = and_r(t13, t27);
		if !(any(&t13)) { break; }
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

/// `rr_next`.
#[inline(never)]
pub(super) unsafe fn i3d52022d1a64dcbf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(32u64));
	x3 = i332228072c1af934(l, lid0, live, t1, t2, x2);
	let t3 = add64(x0, splat64(8u64));
	let t4 = lda_u64(t3, live);
	let t5 = add64(x0, splat64(32u64));
	let t6 = i332228072c1af934(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `probe_open`.
#[inline(never)]
pub(super) unsafe fn i3e0804ad04199876(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut x7 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i6521578ba54439a8(l, lid0, live, t1, x1);
	let t3 = add64(x0, splat64(8u64));
	let t4: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	let t5 = words16(t3);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), (((t5[32 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = add64(x0, splat64(84u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((84u64) as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t10, 64);
	let t12 = add64(x0, splat64(88u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((88u64) as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t14, 64);
	let t16 = add64(x0, splat64(104u64));
	let t17: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t18, 64);
	let t20 = add64(x0, splat64(108u64));
	let t21: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((108u64) as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = add64(x0, splat64(96u64));
	let t23: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = and_r(live, t29);
	{
		live = bic_r(live, t30);
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(((t2.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t31, 64);
		let t33 = add64(t32, splat64(0u64));
		let t34 = lda_u8(t33, live);
		let t35 = add64(x0, splat64(92u64));
		let t36: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = and_r(live, t38);
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				// Lanes part: each its own rounds.
				let t43 = clt_r(x3, x4);
				t42 = and_r(t42, t43);
				if !(any(&t42)) { break; }
				let t44 = add_r(x3, x4);
				x5 = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1)));
				let t45 = add64(x0, splat64(92u64));
				let t46: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = i54e62b1a024ac89f(l, lid0, t42, (t2.as_ptr() as *const u8), 0u32, x5, t47);
				let t49 = add64(x0, splat64(72u64));
				let t50: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((72u64) as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = and_r(t42, t52);
				{
					let t54 = splat(1u32);
					let t55 = add_r(x5, t54);
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = bic_r(t42, t52);
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = add64(x0, splat64(96u64));
			let t58: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
			let t59 = [Z; 8];
			sta_u32(t57, t39, t59);
			let t60 = add64(x0, splat64(104u64));
			let t61: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
			sta_u32(t60, t39, x3);
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t62 = add64(x0, splat64(92u64));
			let t63: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = ib7bbebdcc82f8fe6(l, lid0, live, (t2.as_ptr() as *const u8), 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = and_r(live, t66);
			{
				live = bic_r(live, t67);
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = add64(x0, splat64(72u64));
				let t73: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((72u64) as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i3a185f5d84a3618b(l, lid0, live, t71, 0u64, t75, t74);
				x7 = ic15f29c3462690ea(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = add64(x0, splat64(96u64));
				let t78: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = add64(x0, splat64(100u64));
				let t81: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((100u64) as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, ((32u64) as u32));
				let t83: [uint32x4_t; 8] = lo(t82);
				let t84 = add64(x0, splat64(104u64));
				let t85: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = add64(x0, splat64(104u64));
				let t87: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: [uint32x4_t; 8] = lo(x7);
				let t90 = add_r(t88, t89);
				let t91 = add64(x0, splat64(108u64));
				let t92: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((108u64) as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `drop_parts_drop_inner`.
#[inline(never)]
pub(super) unsafe fn i3e366ff4ebb09976(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [[0u8; 4160]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [[Z; 8]; 8];
	let [mut x16, mut x17] = [[Z; 16]; 2];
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
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x19 = i69470ab68bd773ee(l, lid0, arg0, ((x15_0) as u32), (x18.as_mut_ptr() as *const u8), 0u32);
	x20 = i3c6dc8bcdedbe1e6(l, lid0, splat(u32::MAX), x16);
	x21 = t0;
	x22 = x9;
	let mut t22 = live;
	loop {
		// Lanes part: each its own rounds.
		let t23 = iota(x22);
		let t24 = clt_r(t23, x20);
		t22 = and_r(t22, t24);
		if !(any(&t22)) { break; }
		let t25 = if618bfd2adfeebd2(l, lid0, t22, x16, t23);
		let t26 = splat64(0u64);
		let t27 = i8a29bf39c0cda12b(l, lid0, t22, (x18.as_mut_ptr() as *const u8), 0u32, x19, t25, t26, t0, 0i32);
		let t28 = add_r(x21, t27);
		x21 = bsl_r(t22, t28, x21);
		let t29 = and_r(t22, live);
		x22 = x22.wrapping_add(x10);
	}
	let t30 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t30);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t31 = iota(x9);
		let t32 = ceq_r(t31, t0);
		let t33 = and_r(live, t32);
		{
			let t34 = i76a21a2a9df590a9(l, lid0, t33, x17, x21);
			let t35 = bits(&t33);
			if t35 != 0 {
			    let j = 31 - t35.leading_zeros() as usize;
			    (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t34)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t0;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t36 = splat(x25);
		let t37 = clt_r(t36, x20);
		if !(any(&t37)) { break; }
		x26 = x9.wrapping_add(x25);
		let t38 = iota(x26);
		let t39 = clt_r(t38, x20);
		let mut t40 = [Z; 8];
		let t41 = mvn_r(t39);
		if any(&t39) {
			let t42 = if618bfd2adfeebd2(l, lid0, t39, x16, t38);
			let t43 = splat64(0u64);
			let t44 = i8a29bf39c0cda12b(l, lid0, t39, (x18.as_mut_ptr() as *const u8), 0u32, x19, t42, t43, t0, 0i32);
			t40 = bsl_r(t39, t44, t40);
		}
		{
			t40 = bsl_r(t41, t0, t40);
		}
		x27 = t40;
		let t45 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t46 = iota(0u32);
		x28_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t46, 8);
		x28_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t46, 8);
		let t47 = cne_r(x27, t0);
		if any(&t47) {
			let t48 = if618bfd2adfeebd2(l, lid0, t47, x16, t38);
			let t49 = splat(x23);
			let t50 = add_r(t49, x24);
			let t51 = add_r(t50, x28_0);
			let t52 = i8a29bf39c0cda12b(l, lid0, t47, (x18.as_mut_ptr() as *const u8), 0u32, x19, t48, x17, t51, ((x15_8) as i32));
		}
		x24 = add_r(x24, x28_4);
		x25 = (x25).wrapping_add(x10);
	}
}

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn i3e558069f4f5f7f3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
		let t4 = i76cba35325795282(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = sub_r(x4, t5);
		x6 = and_r(t4, t6);
		let mut t7 = live;
		loop {
			// Lanes part: each its own rounds.
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = and_r(t7, t8);
			if !(any(&t7)) { break; }
			let t9 = splat(4u32);
			let t10 = mul_r(t9, x6);
			let t11 = add_r(x5, t10);
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = add64(x0, cat_w(t12, [Z; 8]));
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = and_r(t7, t14);
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = bic_r(live, t15);
			}
			let t17 = and_r(t7, live);
			if any(&t17) {
				let t18 = i47985443d136476e(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = and_r(t17, t18);
				{
					res = bsl_r(t19, x7, res);
					live = bic_r(live, t19);
				}
			}
			let t20 = and_r(t7, live);
			let t21 = add_r(x6, t5);
			let t22 = sub_r(x4, t5);
			x6 = and_r(t21, t22);
			t7 = and_r(t7, live);
		}
	}
	res
}

/// `consolidate_segments_items_n`.
#[inline(never)]
pub(super) unsafe fn i3ea8f8bd35ca686b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	res = x6_36;
	return res;
}

/// `phase_parts`.
#[inline(never)]
pub(super) unsafe fn i3eb2be7b33640ab2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) {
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
	let t9 = i4c5f3b911d72ee6a(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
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
		i51ede3910fea50c2(l, lid0, live, x3, t23, x4, x7, t25);
		let t26 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
}

/// `ix_place_pass`.
#[inline(never)]
pub(super) unsafe fn i3ecb84f9659182c1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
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
	let t10 = i3ef353d3a5136028(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `ukl_stc_u64`.
#[inline(never)]
pub(super) unsafe fn i3ee85fc081a2b821(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = [Z; 8];
	let t4 = ceq_r(t2, t3);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((1i32) != 0) { u32::MAX } else { 0 }), t4[r]));
	let t6 = and_r(live, t5);
	{
		let t7 = add64(x0, x1);
		sta_u64(t7, t6, x2);
	}
	let t8 = bic_r(live, t5);
	{
		i7ef8f07abe801c6f(l, lid0, t8, x0, x1, x2, 64u32);
	}
}

