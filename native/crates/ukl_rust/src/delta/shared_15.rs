//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_sym_value`.
#[inline(never)]
pub(super) unsafe fn icf04bbb3d932b561(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	let t9 = add64(t8, splat64(4u64));
	let t10 = add64(t2, t9);
	res = lda_u32(t10, live);
	return res;
}

/// `delta_instance`.
#[inline(never)]
pub(super) unsafe fn icf065a5c001492ad(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: *const u8, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> u32 {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x4 = [Z; 16];
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i415a98285a3d2ec4(l, lid0, splat(u32::MAX), x0, x1);
	x4 = add64(t0, splat64((3u64).wrapping_mul(4u64)));
	let t1 = addrs_w(x4, splat(u32::MAX));
	let t2 = add64(x4, splat64((((a0) as u64)).wrapping_mul(4u64)));
	let t3: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(((((a0) as u64)).wrapping_mul(4u64)) as u64 as usize));
	let t4 = ldj_u32(|j| (t3[j] as *const u8) as *const u8);
	let t5 = cge_r(x2, t4);
	if any(&t5) {
		res = 4294967295u32;
		return res;
	}
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t6 = add64(x4, splat64(((((x5).wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		let t7: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add((((((x5).wrapping_add(1u32)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t8 = ldj_u32(|j| (t7[j] as *const u8) as *const u8);
		let t9 = cle_r(t8, x2);
		if !(any(&t9)) { break; }
		let t10 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	let t11 = add64(x4, splat64((((x5) as u64)).wrapping_mul(4u64)));
	let t12: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(((((x5) as u64)).wrapping_mul(4u64)) as u64 as usize));
	let t13 = ldj_u32(|j| (t12[j] as *const u8) as *const u8);
	(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = t13;
	res = x5;
	return res;
}

/// `sk_reg`.
#[inline(always)]
pub(super) unsafe fn icf173f8932790d5f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = shr64(x0, ((56u64) as u32));
	res = lo(t0);
	return res;
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn icf1f1509d6a8377f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16u64 as usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
	let t2 = and_r(live, t1);
	{
		let t3 = [Z; 8];
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t5 = splat(1u32);
		let t6 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !(a2) { u32::MAX } else { 0 }), t9[r]));
		let t11 = and_r(live, t10);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t11, t13);
			let t16 = bic_r(t11, t13);
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = [Z; 8];
				let t20 = and_r(t16, t18);
				let t21 = bic_r(t16, t18);
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = [Z; 8];
					let t26 = and_r(t21, t24);
					let t27 = bic_r(t21, t24);
					{
						let t28 = splat(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				// Lanes part: each its own rounds.
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
				let t34 = and_r(t32, t33);
				t30 = and_r(t30, t34);
				if !(any(&t30)) { break; }
				let t35 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t36 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t40 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t39);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t41 = and_r(t30, live);
				let t42 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = bic_r(live, t11);
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
			let t44 = and_r(live, t43);
			if any(&t44) {
				let t45 = i6f2a6b6b49b16ad8(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = bic_r(live, t44);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t47 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r]));
				let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r]));
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r]));
				let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r]));
				let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r]));
				let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r]));
				let t56 = t55;
				't57: {
					let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z)));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i6f2a6b6b49b16ad8(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = bic_r(live, t58);
					}
					let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1))));
					if any(&t61) {
						let t62 = i6f2a6b6b49b16ad8(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = bic_r(live, t61);
					}
					let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i6f2a6b6b49b16ad8(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = bic_r(live, t63);
					}
					let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i6f2a6b6b49b16ad8(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = bic_r(live, t66);
					}
					let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i6f2a6b6b49b16ad8(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = bic_r(live, t69);
					}
					let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5))));
					if any(&t72) {
						let t73 = idd8dc3748e12ce7d(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = [Z; 8];
						let t77 = and_r(t72, t75);
						let t78 = bic_r(t72, t75);
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = i6f2a6b6b49b16ad8(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = bic_r(live, t72);
					}
					let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t82 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t83 = i6f2a6b6b49b16ad8(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = bic_r(live, t80);
					}
				}
			}
		}
	}
	res
}

/// `parts_seal`.
#[inline(never)]
pub(super) unsafe fn icfad14f70f956f27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		// Lanes part: each its own rounds.
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
		x3 = lda_u64(t3, t0);
		x4 = x2;
		loop {
			// Rounds of one condition: every lane goes on.
			let mut t4 = splat(if ((x4) > (0u32)) { u32::MAX } else { 0 });
			if (((x4) > (0u32))) {
				let t5 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul((x4).wrapping_sub(1u32)))) as u64)));
				let t6 = lda_u64(t5, t0);
				t4 = lt64s(x3, t6);
			}
			let t7 = and_r(t4, t0);
			if !(any(&t7)) { break; }
			let t8 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul((x4).wrapping_sub(1u32)))) as u64)));
			let t9 = lda_u64(t8, t0);
			let t10 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x4))) as u64)));
			sta_u64(t10, t0, t9);
			let t11 = x4;
			x4 = (x4).wrapping_sub(1u32);
		}
		let t12 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x4))) as u64)));
		sta_u64(t12, t0, x3);
		let t13 = and_r(t0, live);
		let t14 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	let t15 = [Z; 8];
	x5 = t15;
	x6 = 0u32;
	let mut t16 = live;
	loop {
		// Lanes part: each its own rounds.
		let t17 = splat(x6);
		let t18 = clt_r(t17, x1);
		t16 = and_r(t16, t18);
		if !(any(&t16)) { break; }
		let t19 = ceq_r(x5, t15);
		let t20 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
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
			let t34 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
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
		x6 = (x6).wrapping_add(1u32);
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

/// `consolidate_xpasses_items_inner`.
#[inline(never)]
pub(super) unsafe fn id1d78b4016800e48(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = ibac18389dd6b7c14(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = ibac18389dd6b7c14(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = ibac18389dd6b7c14(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = ibac18389dd6b7c14(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `change_rows_change_inner`.
#[inline(never)]
pub(super) unsafe fn id1e5544da68b443e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [[Z; 8]; 2];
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
	let t28 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t29 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t27, t28);
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = splat64(0u64);
	i370ca0b5ea7edfff(l, lid0, arg0, arg2, ((0i32) != 0), t29, t32, t33, x9, x10, arg8, arg8_x7);
}

/// `consolidate_xpasses_more`.
#[inline(never)]
pub(super) unsafe fn id22b456c4f5015bd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((1i32) != 0));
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
	let t14 = and_r(t13, live);
	if any(&t14) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	let t15 = ix_on(live, t6);
	let t16 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t15, 64);
	let t17 = i8f5c2dc3a8947b95(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let t18 = splat(24u32);
	x9 = i1841cd4003c69111(l, lid0, live, t16, t18, t17);
	let t19 = ix_on(live, t6);
	let t20 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t19, 64);
	let t21 = ia870210322eed996(l, lid0, live, (t2.as_ptr() as *const u8), 0u32);
	let t22 = ix_on(live, t6);
	let t23 = ld_u32((t21.as_ptr() as *const u8) as *const u8, t22, 184);
	let t24 = i700a268a2eaa4296(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let t25 = mul_r(t23, t24);
	let t26 = splat(32u32);
	x10 = i1841cd4003c69111(l, lid0, live, t20, t26, t25);
	res = orr_r(x9, x10);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
pub(super) unsafe fn id39cca0e7166dc82(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i7333baa1428770ba(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
pub(super) unsafe fn id495752ca59917b2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = iec1effbfcc6bf521(l, lid0, live, x0, &mut (*x1), x2);
	res = i76a9ceec66b9474e(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `sk_register`.
#[inline(never)]
pub(super) unsafe fn id5cafa0bdca3ec4a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x2) > (0u32)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = add64(x0, splat64(51536u64));
		let t3 = splat(32u32);
		let t4 = mul_r(x1, t3);
		let t5 = splat(x2);
		let t6 = add_r(t4, t5);
		let t7 = splat(1u32);
		let t8 = sub_r(t6, t7);
		let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t8[r]));
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t8[r]));
		let t11 = cat_w(t9, t10);
		let t12 = add64(t2, t11);
		let t13 = lda_u32(t12, t0);
		let t14 = [Z; 8];
		let t15 = cgt_r(t13, t14);
		let t16 = and_r(t15, t0);
		if any(&t16) {
			let t17 = splat(((((x2) as u8)) as u32));
			res = bsl_r(t0, t17, res);
			live = bic_r(live, t0);
		}
		let t18 = and_r(t0, live);
		let t19 = x2;
		x2 = (x2).wrapping_sub(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t20 = splat(((0u8) as u32));
		res = bsl_r(live, t20, res);
		return res;
	}
	res
}

/// `shape_ix_key`.
#[inline(never)]
pub(super) unsafe fn id6c2bbc0cacd21a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = (64u32).wrapping_add((x1).wrapping_mul(16u32));
	let t0 = add64(x0, splat64((((x3).wrapping_add(4u32)) as u64)));
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		let t3 = and_r(t2, live);
		if !(any(&t3)) { break; }
		let t4 = add64(x0, splat64(((((x3).wrapping_add(8u32)).wrapping_add(x5)) as u64)));
		let t5 = lda_u8(t4, live);
		let t6 = add64(x2, splat64((((x5) as u64)).wrapping_mul(4u64)));
		sta_u32(t6, live, t5);
		let t7 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn id73a9f013be4168e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x10 = [Z; 8];
	let [mut x7, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i725dada1710a1346(l, lid0, live, x0, 0u32);
	let t0 = i725dada1710a1346(l, lid0, live, x0, 32u32);
	x4 = (x3).wrapping_add(t0);
	x5 = i725dada1710a1346(l, lid0, live, x0, 48u32);
	x6 = i0f08257cb9130a5f(l, lid0, live, x0, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, splat64(x5));
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		let t3 = mul64(splat64(8u64), x8);
		let t4 = add64(splat64(x6), t3);
		let t5 = cat_w(t1, t1);
		let t6 = and_r(t4, t5);
		let t7 = add64(splat64(((a0) as usize as u64)), t6);
		x9 = lda_u64(t7, t1);
		let t8 = eq64(x9, splat64(0u64));
		let t9 = and_r(t1, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t1, live);
		if any(&t11) {
			let t12: [uint32x4_t; 8] = lo(x9);
			let t13 = splat(1u32);
			x10 = sub_r(t12, t13);
			let t14 = and_r(x9, splat64(18446744069414584320u64));
			let t15 = eq64(t14, x7);
			let t16: [uint32x4_t; 8] = lo(x10);
			let t17 = ge64(cat_w(t16, [Z; 8]), splat64(x3));
			let t18 = and_r(t15, t17);
			let t19: [uint32x4_t; 8] = lo(x10);
			let t20 = lt64(cat_w(t19, [Z; 8]), splat64(x4));
			let t21 = and_r(t18, t20);
			let t22 = and_r(t11, t21);
			let mut t23: [uint32x4_t; 8] = t21;
			if any(&t22) {
				let t24: [uint32x4_t; 8] = lo(x10);
				let t25 = sub64(cat_w(t24, [Z; 8]), splat64(x3));
				let t26 = i24022a8e87342935(l, lid0, t22, x0, t25, x1);
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = and_r(t11, t23);
			{
				res = bsl_r(t27, x10, res);
				live = bic_r(live, t27);
			}
		}
		let t28 = and_r(t1, live);
		let t29 = add64(x8, splat64(1u64));
		x8 = and_r(t29, splat64(x5));
		t1 = and_r(t1, live);
	}
	res
}

/// `merge_open_items_n`.
#[inline(always)]
pub(super) unsafe fn id73eaf83dc76e5ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
pub(super) unsafe fn id8bec8fd8f07f0b1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i107bf8d4a6a77064(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `consolidate_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn id8e02b845ca1925f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((1i32) != 0));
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

/// `runs_set`.
#[inline(never)]
pub(super) unsafe fn id90aa6635912d5e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 16]) {
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64((((472u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
	x4 = lda_u64(t0, live);
	let t1 = add64(x0, splat64((((376u32).wrapping_add(x2)) as u64)));
	let t2 = lda_u8(t1, live);
	let t3 = [Z; 8];
	let t4 = cne_r(t2, t3);
	let t5 = and_r(live, t4);
	{
		let t6 = splat(8u32);
		let t7 = mul_r(t6, x1);
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x4, cat_w(t8, [Z; 8]));
		let t10 = add64(x0, t9);
		sta_u64(t10, t5, x3);
	}
	let t11 = bic_r(live, t4);
	{
		let t12: [uint32x4_t; 8] = lo(x3);
		let t13 = splat(4u32);
		let t14 = mul_r(t13, x1);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(x4, cat_w(t15, [Z; 8]));
		let t17 = add64(x0, t16);
		sta_u32(t17, t11, t12);
	}
}

/// `rr_field`.
#[inline(always)]
pub(super) unsafe fn id9880f17ee619070(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6d7e42dec22524fa(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!(2147483648u32));
	let t2 = and_r(t0, t1);
	res = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	return res;
}

/// `gone_rel`.
#[inline(always)]
pub(super) unsafe fn id9cd7abb8bfde04c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(352u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `k0_pass_stmts_items_inner`.
#[inline(never)]
pub(super) unsafe fn idb1d7f8d285269c2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i5ec3defc1d2155c9(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i5ec3defc1d2155c9(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i5ec3defc1d2155c9(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i5ec3defc1d2155c9(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn idb9d60b620bcb90c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x4, splat64(8u64));
	let t2 = add64(x0, t1);
	x7 = lda_u32(t2, live);
	x8 = ie3ebcf7546d715cd(l, lid0, live, x0, x4, x6);
	x9 = i42b30cd954848b5f(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `scan_item`.
#[inline(never)]
pub(super) unsafe fn idbc4e48a69336eac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], mut x3: [uint32x4_t; 8]) -> [[u8; 32]; 32] {
	let mut x11 = [[0u8; 56]; 32];
	let mut x4_26: u16 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [[Z; 8]; 15];
	let mut live = k;
	let mut res: [[u8; 32]; 32] = [[0u8; 32]; 32];
	if !any(&live) { return res; }
	x4_24 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	x4_25 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1 = clt_r(x3, x2);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let t3 = add64(x0, splat64(24u64));
		let t4 = lda_u64(t3, t2);
		let t5 = i42c2ba695c96a8c0(l, lid0, t2, t4, x3);
		let t6 = iota(0u32);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		x4_0 = bsl_r(t2, t8, x4_0);
		let t9 = ix_on(t2, t6);
		let t10 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t9, 24);
		x4_4 = bsl_r(t2, t10, x4_4);
		let t11 = ix_on(t2, t6);
		let t12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t11, 24);
		x4_8 = bsl_r(t2, t12, x4_8);
		let t13 = ix_on(t2, t6);
		let t14 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t13, 24);
		x4_12 = bsl_r(t2, t14, x4_12);
		let t15 = ix_on(t2, t6);
		let t16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 24);
		x4_16 = bsl_r(t2, t16, x4_16);
		let t17 = ix_on(t2, t6);
		let t18 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t17, 24);
		x4_20 = bsl_r(t2, t18, x4_20);
		let mut t19 = [[0u8; 32]; 32];
		let t20 = words8(x4_0);
		let t21 = words8(x4_4);
		let t22 = words8(x4_8);
		let t23 = words8(x4_12);
		let t24 = words8(x4_16);
		let t25 = words8(x4_20);
		let t26 = words8(x4_24);
		let t27 = words8(x4_25);
		let t28 = words8(x4_28);
		for j in 0..32 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t26[j] != 0)); (t19[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t27[j] != 0)); (t19[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t28[j]); }
		let t29 = words8(t2);
		for j in 0..32 { if t29[j] != 0 { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = bic_r(live, t2);
	}
	if any(&live) {
		x3 = sub_r(x3, x2);
		let t30 = add64(x1, splat64(344u64));
		x5 = lda_u32(t30, live);
		let t31 = add64(x1, splat64(348u64));
		x6 = lda_u32(t31, live);
		let t32 = [Z; 8];
		let t33 = ceq_r(x3, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			let t35 = splat(488u32);
			let t36 = add_r(t35, x5);
			let t37 = i1556cbaea1f1b6d9(l, lid0, t34, x1, t35, t36);
			let t38 = iota(0u32);
			let t39 = ix_on(t34, t38);
			let t40 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t39, 24);
			x4_0 = bsl_r(t34, t40, x4_0);
			let t41 = ix_on(t34, t38);
			let t42 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 24);
			x4_4 = bsl_r(t34, t42, x4_4);
			let t43 = ix_on(t34, t38);
			let t44 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(8) as *const u8, t43, 24);
			x4_8 = bsl_r(t34, t44, x4_8);
			let t45 = ix_on(t34, t38);
			let t46 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(12) as *const u8, t45, 24);
			x4_12 = bsl_r(t34, t46, x4_12);
			let t47 = ix_on(t34, t38);
			let t48 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(16) as *const u8, t47, 24);
			x4_16 = bsl_r(t34, t48, x4_16);
			let t49 = ix_on(t34, t38);
			let t50 = ld_u32((t37.as_ptr() as *const u8).wrapping_add(20) as *const u8, t49, 24);
			x4_20 = bsl_r(t34, t50, x4_20);
			let t51 = splat(336u32);
			x4_28 = bsl_r(t34, t51, x4_28);
			let mut t52 = [[0u8; 32]; 32];
			let t53 = words8(x4_0);
			let t54 = words8(x4_4);
			let t55 = words8(x4_8);
			let t56 = words8(x4_12);
			let t57 = words8(x4_16);
			let t58 = words8(x4_20);
			let t59 = words8(x4_24);
			let t60 = words8(x4_25);
			let t61 = words8(x4_28);
			for j in 0..32 { (t52[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t53[j]); (t52[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t54[j]); (t52[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t55[j]); (t52[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t56[j]); (t52[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t57[j]); (t52[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t58[j]); (t52[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t59[j] != 0)); (t52[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t60[j] != 0)); (t52[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t52[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t61[j]); }
			let t62 = words8(t34);
			for j in 0..32 { if t62[j] != 0 { res[j] = (((t52.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = bic_r(live, t34);
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64 = ceq_r(x3, t63);
			let t65 = and_r(live, t64);
			if any(&t65) {
				let t66 = splat(488u32);
				let t67 = add_r(t66, x5);
				let t68 = add_r(t66, x5);
				let t69 = add_r(t68, x6);
				let t70 = i1556cbaea1f1b6d9(l, lid0, t65, x1, t67, t69);
				let t71 = iota(0u32);
				let t72 = ix_on(t65, t71);
				let t73 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t72, 24);
				x4_0 = bsl_r(t65, t73, x4_0);
				let t74 = ix_on(t65, t71);
				let t75 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(4) as *const u8, t74, 24);
				x4_4 = bsl_r(t65, t75, x4_4);
				let t76 = ix_on(t65, t71);
				let t77 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(8) as *const u8, t76, 24);
				x4_8 = bsl_r(t65, t77, x4_8);
				let t78 = ix_on(t65, t71);
				let t79 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(12) as *const u8, t78, 24);
				x4_12 = bsl_r(t65, t79, x4_12);
				let t80 = ix_on(t65, t71);
				let t81 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(16) as *const u8, t80, 24);
				x4_16 = bsl_r(t65, t81, x4_16);
				let t82 = ix_on(t65, t71);
				let t83 = ld_u32((t70.as_ptr() as *const u8).wrapping_add(20) as *const u8, t82, 24);
				x4_20 = bsl_r(t65, t83, x4_20);
				let t84 = splat(340u32);
				x4_28 = bsl_r(t65, t84, x4_28);
				let mut t85 = [[0u8; 32]; 32];
				let t86 = words8(x4_0);
				let t87 = words8(x4_4);
				let t88 = words8(x4_8);
				let t89 = words8(x4_12);
				let t90 = words8(x4_16);
				let t91 = words8(x4_20);
				let t92 = words8(x4_24);
				let t93 = words8(x4_25);
				let t94 = words8(x4_28);
				for j in 0..32 { (t85[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t86[j]); (t85[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t87[j]); (t85[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t88[j]); (t85[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t89[j]); (t85[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t90[j]); (t85[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t91[j]); (t85[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t92[j] != 0)); (t85[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t93[j] != 0)); (t85[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t85[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
				let t95 = words8(t65);
				for j in 0..32 { if t95[j] != 0 { res[j] = (((t85.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = bic_r(live, t65);
			}
			if any(&live) {
				let t96 = splat(2u32);
				let t97 = sub_r(x3, t96);
				x7 = core::array::from_fn(|r| vshlq_u32(t97[r], vdupq_n_s32(-1)));
				let t98 = ibf22aa903e7bac76(l, lid0, live, x0, x7);
				x8 = lo(t98);
				let t99 = sub_r(x3, t96);
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t99[r], vdupq_n_u32(1u32)));
				let t101 = splat(4u32);
				let t102 = mul_r(t101, t100);
				let t103 = add_r(x8, t102);
				let t104: [uint32x4_t; 8] = lo(t103);
				let t105 = add64(x1, cat_w(t104, [Z; 8]));
				x9 = lda_u32(t105, live);
				let t106 = sub_r(x3, t96);
				let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t106[r], vdupq_n_u32(1u32)));
				x10 = ceq_r(t107, t63);
				let mut t108 = [Z; 8];
				let t109 = and_r(live, x10);
				let t110 = bic_r(live, x10);
				{
					t108 = bsl_r(t109, t101, t108);
				}
				{
					t108 = bsl_r(t110, t32, t108);
				}
				x4_28 = add_r(x8, t108);
				let mut t111 = [Z; 8];
				let t112 = and_r(live, x10);
				let t113 = bic_r(live, x10);
				{
					let t114 = ceq_r(x9, t0);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r]));
					t111 = bsl_r(t112, t115, t111);
				}
				{
					let t116 = ceq_r(x9, t0);
					let t117 = splat(4294967294u32);
					let t118 = ceq_r(x9, t117);
					let t119 = orr_r(t116, t118);
					let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t119[r]));
					t111 = bsl_r(t113, t120, t111);
				}
				x4_24 = tst_r(t111, t111);
				let t121 = mvn_r(x4_24);
				let t122 = and_r(live, t121);
				if any(&t122) {
					let t123 = i1556cbaea1f1b6d9(l, lid0, t122, x1, t32, t32);
					let t124 = iota(0u32);
					let t125 = ix_on(t122, t124);
					let t126 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t125, 24);
					x4_0 = bsl_r(t122, t126, x4_0);
					let t127 = ix_on(t122, t124);
					let t128 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t127, 24);
					x4_4 = bsl_r(t122, t128, x4_4);
					let t129 = ix_on(t122, t124);
					let t130 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(8) as *const u8, t129, 24);
					x4_8 = bsl_r(t122, t130, x4_8);
					let t131 = ix_on(t122, t124);
					let t132 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(12) as *const u8, t131, 24);
					x4_12 = bsl_r(t122, t132, x4_12);
					let t133 = ix_on(t122, t124);
					let t134 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(16) as *const u8, t133, 24);
					x4_16 = bsl_r(t122, t134, x4_16);
					let t135 = ix_on(t122, t124);
					let t136 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(20) as *const u8, t135, 24);
					x4_20 = bsl_r(t122, t136, x4_20);
					let mut t137 = [[0u8; 32]; 32];
					let t138 = words8(x4_0);
					let t139 = words8(x4_4);
					let t140 = words8(x4_8);
					let t141 = words8(x4_12);
					let t142 = words8(x4_16);
					let t143 = words8(x4_20);
					let t144 = words8(x4_24);
					let t145 = words8(x4_25);
					let t146 = words8(x4_28);
					for j in 0..32 { (t137[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t138[j]); (t137[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t139[j]); (t137[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t140[j]); (t137[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t141[j]); (t137[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t142[j]); (t137[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t143[j]); (t137[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t144[j] != 0)); (t137[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t145[j] != 0)); (t137[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t137[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t146[j]); }
					let t147 = words8(t122);
					for j in 0..32 { if t147[j] != 0 { res[j] = (((t137.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, t122);
				}
				if any(&live) {
					let t148 = i68a2c71d2c5b3d90(l, lid0, live, x0, x7);
					let t149 = words8(live);
					for j in 0..32 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t150 = [Z; 8];
					let t151 = and_r(live, x10);
					let t152 = bic_r(live, x10);
					if any(&t151) {
						let t153 = iota(0u32);
						let t154 = ix_on(t151, t153);
						let t155 = ld_u8(((x11.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *const u8, t154, 56);
						t150 = bsl_r(t151, t155, t150);
					}
					if any(&t152) {
						let t156 = iota(0u32);
						let t157 = ix_on(t152, t156);
						let t158 = ld_u8(((x11.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *const u8, t157, 56);
						t150 = bsl_r(t152, t158, t150);
					}
					x4_24 = tst_r(t150, t150);
					let t159 = ceq_r(x9, t0);
					x4_25 = orr_r(x10, t159);
					let mut t160 = [Z; 16];
					let t161 = and_r(live, x10);
					let t162 = bic_r(live, x10);
					{
						let t163 = iota(0u32);
						let t164: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t163[r], vdupq_n_u32(56)));
						let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t163[r], vdupq_n_u32(56)));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = add64(splat64(((((x11.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t166);
						let t168 = cat_w(lo(t167), hi(t167));
						t160 = bsl_w(t161, t168, t160);
					}
					{
						let t169 = iota(0u32);
						let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t169[r], vdupq_n_u32(56)));
						let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t169[r], vdupq_n_u32(56)));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = add64(splat64((((x11.as_mut_ptr() as *const u8)) as usize as u64)), t172);
						let t174 = cat_w(lo(t173), hi(t173));
						t160 = bsl_w(t162, t174, t160);
					}
					x4_0 = lda_u32(t160, live);
					let t175 = add64(t160, splat64(4u64));
					x4_4 = lda_u32(t175, live);
					let t176 = add64(t160, splat64(8u64));
					x4_8 = lda_u32(t176, live);
					let t177 = add64(t160, splat64(12u64));
					x4_12 = lda_u32(t177, live);
					let t178 = add64(t160, splat64(16u64));
					x4_16 = lda_u32(t178, live);
					let t179 = add64(t160, splat64(20u64));
					x4_20 = lda_u32(t179, live);
					let mut t180 = [[0u8; 32]; 32];
					let t181 = words8(x4_0);
					let t182 = words8(x4_4);
					let t183 = words8(x4_8);
					let t184 = words8(x4_12);
					let t185 = words8(x4_16);
					let t186 = words8(x4_20);
					let t187 = words8(x4_24);
					let t188 = words8(x4_25);
					let t189 = words8(x4_28);
					for j in 0..32 { (t180[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t181[j]); (t180[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t182[j]); (t180[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t183[j]); (t180[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t184[j]); (t180[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t185[j]); (t180[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t186[j]); (t180[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t187[j] != 0)); (t180[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t188[j] != 0)); (t180[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t180[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
					let t190 = words8(live);
					for j in 0..32 { if t190[j] != 0 { res[j] = (((t180.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `k0_pass_docs_items_n`.
#[inline(always)]
pub(super) unsafe fn idbfbc112e9e5503d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat64(((x2) as usize as u64));
	let t1 = i0bb623d4d79eb659(l, lid0, live, arg0, t0);
	res = ifa3c062e7d5a68c9(l, lid0, live, t1);
	return res;
}

/// `k0_walk`.
#[inline(never)]
pub(super) unsafe fn idc2e38a3c2c69854(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x4: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [[Z; 8]; 15];
	let [mut x8, mut x14] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i0517f1dee7f62eee(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t4, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t5 = splat(4u32);
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
			t4 = and_r(t4, live);
			if any(&t4) {
				let t6 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t4 = and_r(t4, t6);
			}
			if !(any(&t4)) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = [Z; 8];
		x6 = t8;
		x7 = idf6e021c1225d93c(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			// Lanes part: each its own rounds.
			let t10 = cne_r(x7, t7);
			t9 = and_r(t9, t10);
			if !(any(&t9)) { break; }
			let t11 = id9880f17ee619070(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13 = ceq_r(t11, t12);
			let t14 = and_r(t9, t13);
			{
				let t15 = ceq_r(x6, t8);
				let mut t16 = [Z; 8];
				let t17 = and_r(t14, t15);
				let t18 = bic_r(t14, t15);
				{
					t16 = bsl_r(t17, x7, t16);
				}
				{
					t16 = bsl_r(t18, x5, t16);
				}
				x5 = bsl_r(t14, t16, x5);
				let t19 = x6;
				x6 = sub_r(x6, t14);
			}
			let t20 = and_r(t9, live);
			x7 = i887486117567ae7f(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22 = cne_r(x6, t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t24, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t25 = splat(5u32);
				res = bsl_r(t24, t25, res);
				live = bic_r(live, t24);
				t24 = and_r(t24, live);
				if any(&t24) {
					let t26 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t24 = and_r(t24, t26);
				}
				if !(any(&t24)) { break; }
			}
		}
		if any(&live) {
			let t27 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28 = cne_r(t27, t7);
			let t29 = and_r(live, t28);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, x5, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t31 = splat(6u32);
					res = bsl_r(t30, t31, res);
					live = bic_r(live, t30);
					t30 = and_r(t30, live);
					if any(&t30) {
						let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t30 = and_r(t30, t32);
					}
					if !(any(&t30)) { break; }
				}
			}
			if any(&live) {
				let t33 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34 = cne_r(t33, t7);
				let t35 = and_r(live, t34);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t36, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t37 = splat(7u32);
						res = bsl_r(t36, t37, res);
						live = bic_r(live, t36);
						t36 = and_r(t36, live);
						if any(&t36) {
							let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t36 = and_r(t36, t38);
						}
						if !(any(&t36)) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = i9605653f572ce159(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40 = cne_r(x9, t7);
						let t41 = and_r(t39, t40);
						{
							res = bsl_r(t41, x9, res);
							live = bic_r(live, t41);
						}
						t39 = and_r(t39, live);
						if any(&t39) {
							let t42 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t39 = and_r(t39, t42);
						}
						if !(any(&t39)) { break; }
					}
					if any(&live) {
						loop {
							let t43 = words8(live);
							for j in 0..32 { if t43[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t44 = iota(0u32);
							let t45 = words8(t44);
							stj_u64(live, (*x0)[21], |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 24));
							let t46 = cat_w(lo(x2), [Z; 8]);
							let t47 = words8(t44);
							stj_u64(live, t46, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t47[j] as usize * 24));
							let t48 = words8(t44);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t48[j] as usize * 24));
							let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t44[r], vdupq_n_u32(24)));
							let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t44[r], vdupq_n_u32(24)));
							let t51 = cat_w(lo(t49), lo(t50));
							let t52 = add64(splat64((((x10.as_mut_ptr() as *const u8)) as usize as u64)), t51);
							let t53 = cat_w(lo(t52), hi(t52));
							ib4accc27c4548351(l, lid0, live, x1b, x1i, 0u32, t53);
							if !(((0i32) != 0)) { break; }
						}
						x11 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x5, 30u32);
						let t54 = cne_r(x11, t7);
						let t55 = and_r(live, t54);
						if any(&t55) {
							let mut t56 = t55;
							loop {
								let t57 = splat64(((((-1i32) as i64)) as u64));
								x12 = i9bea13e838ca8449(l, lid0, t56, &mut (*x0), x1b, x1i, x2, t57, x11, &mut (*x3));
								let t58 = cne_r(x12, t7);
								let t59 = and_r(t56, t58);
								{
									res = bsl_r(t59, x12, res);
									live = bic_r(live, t59);
								}
								t56 = and_r(t56, live);
								if any(&t56) {
									let t60 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
									t56 = and_r(t56, t60);
								}
								if !(any(&t56)) { break; }
							}
						}
						if any(&live) {
							x13 = i1e7126c0c8de1a5e(l, lid0, live, &mut (*x0), x2, 27u32);
							let t61 = ceq_r(x13, t7);
							let t62 = and_r(live, t61);
							{
								res = bsl_r(t62, t7, res);
								live = bic_r(live, t62);
							}
							if any(&live) {
								let t63 = i0517f1dee7f62eee(l, lid0, live, &mut (*x0), x13);
								let t64 = splat(23u32);
								let t65 = cne_r(t63, t64);
								let t66 = and_r(live, t65);
								if any(&t66) {
									let mut t67 = t66;
									loop {
										(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t67, x13, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t68 = splat(8u32);
										res = bsl_r(t67, t68, res);
										live = bic_r(live, t67);
										t67 = and_r(t67, live);
										if any(&t67) {
											let t69 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
											t67 = and_r(t67, t69);
										}
										if !(any(&t67)) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(((0i64) as u64));
									x15 = idf6e021c1225d93c(l, lid0, live, &mut (*x0), x13);
									let mut t70 = live;
									loop {
										// Lanes part: each its own rounds.
										let t71 = cne_r(x15, t7);
										t70 = and_r(t70, t71);
										if !(any(&t70)) { break; }
										let mut t72 = [Z; 8];
										let t73 = i6089c86cbfa644a9(l, lid0, t70, &mut (*x0), x15);
										let t74 = mvn_r(t73);
										let t75 = and_r(t70, t74);
										if any(&t75) {
											t72 = orr_r(t72, t75);
										}
										let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t72[r]));
										if any(&t76) {
											x16 = i0517f1dee7f62eee(l, lid0, t76, &mut (*x0), x15);
											let t77 = splat(25u32);
											let t78 = ceq_r(x16, t77);
											let t79 = and_r(t76, t78);
											if any(&t79) {
												let mut t80 = t79;
												loop {
													let t81 = (*x0)[22];
													x17 = i8cbacf1fa71bbdec(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x14, t81, x15, &mut (*x3));
													let t82 = cne_r(x17, t7);
													let t83 = and_r(t80, t82);
													{
														res = bsl_r(t83, x17, res);
														live = bic_r(live, t83);
													}
													t80 = and_r(t80, live);
													if any(&t80) {
														let t84 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
														t80 = and_r(t80, t84);
													}
													if !(any(&t80)) { break; }
												}
											}
											let t85 = bic_r(t76, t78);
											if any(&t85) {
												let t86 = splat(26u32);
												let t87 = ceq_r(x16, t86);
												let t88 = and_r(t85, t87);
												if any(&t88) {
													x18 = i1e7126c0c8de1a5e(l, lid0, t88, &mut (*x0), x15, 33u32);
													let t89 = ceq_r(x18, t7);
													let t90 = and_r(t88, t89);
													if any(&t90) {
														let mut t91 = t90;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t91, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t92 = splat(9u32);
															res = bsl_r(t91, t92, res);
															live = bic_r(live, t91);
															t91 = and_r(t91, live);
															if any(&t91) {
																let t93 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t91 = and_r(t91, t93);
															}
															if !(any(&t91)) { break; }
														}
													}
													let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t88[r], live[r]), t72[r]));
													if any(&t94) {
														let t95 = i0517f1dee7f62eee(l, lid0, t94, &mut (*x0), x18);
														let t96 = cne_r(t95, t77);
														let t97 = and_r(t94, t96);
														if any(&t97) {
															let mut t98 = t97;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, x18, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t99 = splat(10u32);
																res = bsl_r(t98, t99, res);
																live = bic_r(live, t98);
																t98 = and_r(t98, live);
																if any(&t98) {
																	let t100 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t98 = and_r(t98, t100);
																}
																if !(any(&t98)) { break; }
															}
														}
														let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t72[r]));
														if any(&t101) {
															let mut t102 = t101;
															loop {
																let t103 = (*x0)[23];
																x19 = i8cbacf1fa71bbdec(l, lid0, t102, &mut (*x0), x1b, x1i, x2, x14, t103, x18, &mut (*x3));
																let t104 = cne_r(x19, t7);
																let t105 = and_r(t102, t104);
																{
																	res = bsl_r(t105, x19, res);
																	live = bic_r(live, t105);
																}
																t102 = and_r(t102, live);
																if any(&t102) {
																	let t106 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t102 = and_r(t102, t106);
																}
																if !(any(&t102)) { break; }
															}
														}
													}
												}
												let t107 = bic_r(t85, t87);
												if any(&t107) {
													let t108 = splat(27u32);
													let t109 = ceq_r(x16, t108);
													let t110 = and_r(t107, t109);
													if any(&t110) {
														x20 = i1e7126c0c8de1a5e(l, lid0, t110, &mut (*x0), x15, 35u32);
														let t111 = ceq_r(x20, t7);
														let t112 = and_r(t110, t111);
														if any(&t112) {
															let mut t113 = t112;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t114 = splat(11u32);
																res = bsl_r(t113, t114, res);
																live = bic_r(live, t113);
																t113 = and_r(t113, live);
																if any(&t113) {
																	let t115 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t113 = and_r(t113, t115);
																}
																if !(any(&t113)) { break; }
															}
														}
														let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t110[r], live[r]), t72[r]));
														if any(&t116) {
															loop {
																let t117 = words8(t116);
																for j in 0..32 { if t117[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t118 = iota(0u32);
																let t119 = words8(t118);
																stj_u64(t116, (*x0)[21], |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t119[j] as usize * 48));
																let t120 = cat_w(lo(x2), [Z; 8]);
																let t121 = words8(t118);
																stj_u64(t116, t120, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t121[j] as usize * 48));
																let t122 = words8(t118);
																stj_u64(t116, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t122[j] as usize * 48));
																let t123 = splat64(((((-1i32) as i64)) as u64));
																let t124 = words8(t118);
																stj_u64(t116, t123, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t124[j] as usize * 48));
																let t125 = words8(t118);
																stj_u64(t116, (*x0)[24], |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t125[j] as usize * 48));
																let t126 = ifdf99fc770e05264(l, lid0, t116, &mut (*x0), x20);
																let t127 = words8(t118);
																stj_u64(t116, t126, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t127[j] as usize * 48));
																let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t118[r], vdupq_n_u32(48)));
																let t129: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t118[r], vdupq_n_u32(48)));
																let t130 = cat_w(lo(t128), lo(t129));
																let t131 = add64(splat64((((x21.as_mut_ptr() as *const u8)) as usize as u64)), t130);
																let t132 = cat_w(lo(t131), hi(t131));
																ib4accc27c4548351(l, lid0, t116, x1b, x1i, 1u32, t132);
																if !(((0i32) != 0)) { break; }
															}
															x22 = 0u32;
															let mut t133 = t116;
															loop {
																// Lanes part: each its own rounds.
																let t134 = splat(if ((x22) < (2u32)) { u32::MAX } else { 0 });
																t133 = and_r(t133, t134);
																if !(any(&t133)) { break; }
																let t135: u32;
																if ((x22) == (0u32)) {
																	t135 = 34u32;
																} else {
																	t135 = 36u32;
																}
																x23 = i1e7126c0c8de1a5e(l, lid0, t133, &mut (*x0), x15, t135);
																let t136 = ceq_r(x23, t7);
																let t137 = and_r(t133, t136);
																if any(&t137) {
																	let mut t138 = t137;
																	loop {
																		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t138, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t139 = splat(12u32);
																		res = bsl_r(t138, t139, res);
																		live = bic_r(live, t138);
																		t138 = and_r(t138, live);
																		if any(&t138) {
																			let t140 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t138 = and_r(t138, t140);
																		}
																		if !(any(&t138)) { break; }
																	}
																}
																let t141 = and_r(t133, live);
																if any(&t141) {
																	loop {
																		let t142 = words8(t141);
																		for j in 0..32 { if t142[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t143 = iota(0u32);
																		let t144 = words8(t143);
																		stj_u64(t141, (*x0)[21], |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t144[j] as usize * 48));
																		let t145 = cat_w(lo(x2), [Z; 8]);
																		let t146 = words8(t143);
																		stj_u64(t141, t145, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t146[j] as usize * 48));
																		let t147 = words8(t143);
																		stj_u64(t141, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t147[j] as usize * 48));
																		let t148 = splat64(((((-1i32) as i64)) as u64));
																		let t149 = words8(t143);
																		stj_u64(t141, t148, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t149[j] as usize * 48));
																		let t150 = splat64(((((x22) as i64)) as u64));
																		let t151 = words8(t143);
																		stj_u64(t141, t150, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t151[j] as usize * 48));
																		let t152 = cat_w(lo(x23), [Z; 8]);
																		let t153 = words8(t143);
																		stj_u64(t141, t152, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t153[j] as usize * 48));
																		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t143[r], vdupq_n_u32(48)));
																		let t155: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t143[r], vdupq_n_u32(48)));
																		let t156 = cat_w(lo(t154), lo(t155));
																		let t157 = add64(splat64((((x24.as_mut_ptr() as *const u8)) as usize as u64)), t156);
																		let t158 = cat_w(lo(t157), hi(t157));
																		ib4accc27c4548351(l, lid0, t141, x1b, x1i, 2u32, t158);
																		if !(((0i32) != 0)) { break; }
																	}
																	let mut t159 = t141;
																	loop {
																		x25 = i92f9918e1d5b3e41(l, lid0, t159, &mut (*x0), x1b, x1i, x23, &mut (*x3));
																		let t160 = cne_r(x25, t7);
																		let t161 = and_r(t159, t160);
																		{
																			res = bsl_r(t161, x25, res);
																			live = bic_r(live, t161);
																		}
																		t159 = and_r(t159, live);
																		if any(&t159) {
																			let t162 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t159 = and_r(t159, t162);
																		}
																		if !(any(&t159)) { break; }
																	}
																}
																let t163 = and_r(t133, live);
																let t164 = x22;
																x22 = (x22).wrapping_add(1u32);
																t133 = and_r(t133, live);
															}
														}
													}
													let t165 = bic_r(t107, t109);
													if any(&t165) {
														let mut t166 = t165;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t166, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t167 = splat(13u32);
															res = bsl_r(t166, t167, res);
															live = bic_r(live, t166);
															t166 = and_r(t166, live);
															if any(&t166) {
																let t168 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t166 = and_r(t166, t168);
															}
															if !(any(&t166)) { break; }
														}
													}
												}
											}
											let t169: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t76[r], live[r]), t72[r]));
											if any(&t169) {
												let t170 = add64(x14, splat64(((1i64) as u64)));
												let t171 = x14;
												x14 = bsl_w(t169, t170, x14);
											}
										}
										let t172 = and_r(t70, live);
										let t173 = i887486117567ae7f(l, lid0, t172, &mut (*x0), x13, x15);
										x15 = bsl_r(t172, t173, x15);
										t70 = and_r(t70, live);
									}
									if any(&live) {
										res = bsl_r(live, t7, res);
										live = bic_r(live, live);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `sk_few_remove`.
#[inline(never)]
pub(super) unsafe fn idd81169435607958(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = add64(x0, splat64(16u64));
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(((x3) as u64)), t2);
		t0 = and_r(t0, t3);
		if !(any(&t0)) { break; }
		let mut t4 = [Z; 8];
		let t5 = add64(x0, splat64(1360u64));
		let t6 = add64(t5, splat64((((x3) as u64)).wrapping_mul(16u64)));
		let t7 = add64(t6, splat64((0u64).wrapping_mul(8u64)));
		let t8 = lda_u64(t7, t0);
		let t9 = ne64(t8, x1);
		let t10 = and_r(t9, t0);
		if any(&t10) {
			t4 = orr_r(t4, t0);
		}
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r]));
		if any(&t11) {
			let t12 = add64(x0, splat64(1360u64));
			let t13 = add64(t12, splat64((((x3) as u64)).wrapping_mul(16u64)));
			let t14 = add64(t13, splat64((1u64).wrapping_mul(8u64)));
			let t15 = lda_u64(t14, t0);
			let t16 = ge64s(splat64(((0i64) as u64)), t15);
			let t17 = and_r(t16, t0);
			if any(&t17) {
				let t18 = splat64(((((-1i32) as i64)) as u64));
				res = bsl_w(t0, t18, res);
				live = bic_r(live, t0);
			}
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r]));
			if any(&t19) {
				let t20 = add64(x0, splat64(1360u64));
				let t21 = add64(t20, splat64((((x3) as u64)).wrapping_mul(16u64)));
				let t22 = add64(t21, splat64((1u64).wrapping_mul(8u64)));
				let t23 = lda_u64(t22, t0);
				let t24 = sub64(t23, x2);
				let t25 = lt64s(splat64(((0i64) as u64)), t24);
				let mut t26 = [Z; 16];
				let t27 = and_r(t0, t25);
				let t28 = bic_r(t0, t25);
				{
					let t29 = add64(x0, splat64(1360u64));
					let t30 = add64(t29, splat64((((x3) as u64)).wrapping_mul(16u64)));
					let t31 = add64(t30, splat64((1u64).wrapping_mul(8u64)));
					let t32 = lda_u64(t31, t27);
					let t33 = sub64(t32, x2);
					t26 = bsl_w(t27, t33, t26);
				}
				{
					let t34 = splat64(((0i64) as u64));
					t26 = bsl_w(t28, t34, t26);
				}
				let t35 = add64(x0, splat64(1360u64));
				let t36 = add64(t35, splat64((((x3) as u64)).wrapping_mul(16u64)));
				let t37 = add64(t36, splat64((1u64).wrapping_mul(8u64)));
				sta_u64(t37, t0, t26);
				let t38 = add64(x0, splat64(1360u64));
				let t39 = add64(t38, splat64((((x3) as u64)).wrapping_mul(16u64)));
				let t40 = add64(t39, splat64((1u64).wrapping_mul(8u64)));
				let t41 = lda_u64(t40, t0);
				res = bsl_w(t0, t41, res);
				live = bic_r(live, t0);
			}
		}
		let t42 = and_r(t0, live);
		let t43 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t44 = splat64(((((-1i32) as i64)) as u64));
		res = bsl_w(live, t44, res);
		return res;
	}
	res
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn idd8dc3748e12ce7d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(((123i32) as u32));
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(t1, t5);
	let t7 = and_r(live, t6);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = add_r(x2, t8);
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words8(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = ((x4_j) < (a0));
						if t14 {
							t14 = (((((a1.wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t14) { break; }
						let t15 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t16 = words8(x4);
					t16[j] = x4_j as u32;
					x4 = regs8(t16);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(((125i32) as u32));
			let t21 = cne_r(t19, t20);
			let t22 = and_r(t17, t21);
			t10 = and_r(t10, t22);
			if !(any(&t10)) { break; }
			let t23 = and_r(t10, live);
			let t24 = x4;
			x4 = sub_r(x4, t23);
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = [Z; 8];
		let t27 = and_r(t7, t25);
		let t28 = bic_r(t7, t25);
		{
			let t29 = add_r(x4, t8);
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = bic_r(live, t6);
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31 = splat64(((a1) as usize as u64));
		let t32 = i41956e23d237f1ef(l, lid0, t30, t31, x2, t0, 4u32);
		x5 = bsl_r(t30, t32, x5);
		x4 = bsl_r(t30, t32, x4);
		let t33 = splat(4294967295u32);
		let t34 = ceq_r(x4, t33);
		let t35 = and_r(t30, t34);
		{
			res = bsl_r(t35, t33, res);
			live = bic_r(live, t35);
		}
	}
	if any(&live) {
		let t36 = splat64(((a1) as usize as u64));
		x6 = i1f7d6104ba746771(l, lid0, live, t36, x3, x4);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t37 = splat(4294967295u32);
		let t38 = ceq_r(x6, t37);
		let t39 = and_r(live, t38);
		{
			res = bsl_r(t39, t37, res);
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = splat(55296u32);
			let t41 = cge_r(x6, t40);
			let t42 = splat(56320u32);
			let t43 = clt_r(x6, t42);
			let t44 = and_r(t41, t43);
			let t45 = splat(1u32);
			let t46 = add_r(x5, t45);
			let t47 = clt_r(t46, t0);
			let t48 = and_r(t44, t47);
			let t49 = ix_on(live, x5);
			let t50 = ld_u8(a1 as *const u8, t49, 1);
			let t51 = splat(((92i32) as u32));
			let t52 = ceq_r(t50, t51);
			let t53 = and_r(t48, t52);
			let t54 = add_r(x5, t45);
			let t55 = ix_on(live, t54);
			let t56 = ld_u8(a1 as *const u8, t55, 1);
			let t57 = splat(((117i32) as u32));
			let t58 = ceq_r(t56, t57);
			let t59 = and_r(t53, t58);
			let t60 = and_r(live, t59);
			if any(&t60) {
				let t61 = splat(2u32);
				let t62 = add_r(x5, t61);
				x7 = i41956e23d237f1ef(l, lid0, t60, t36, t62, t0, 4u32);
				let t63 = ceq_r(x7, t37);
				let mut t64 = [Z; 8];
				let t65 = and_r(t60, t63);
				let t66 = bic_r(t60, t63);
				{
					t64 = bsl_r(t65, t37, t64);
				}
				if any(&t66) {
					let t67 = add_r(x5, t61);
					let t68: [uint32x4_t; 8];
					let t69 = bits(&t66);
					if t69.count_ones() <= 2 {
						let t70 = words8(t67);
						let t71 = words8(x7);
						let mut t72 = [0u32; 32];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = splat(t70[j]);
							let t75 = splat(t71[j]);
							let t76 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t36, t74, t75);
							t72[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t68 = regs8(t72);
					} else {
						t68 = i1f7d6104ba746771(l, lid0, t66, t36, t67, x7);
					}
					t64 = bsl_r(t66, t68, t64);
				}
				x8 = t64;
				let t77 = cge_r(x8, t42);
				let t78 = splat(57344u32);
				let t79 = clt_r(x8, t78);
				let t80 = and_r(t77, t79);
				let t81 = and_r(t60, t80);
				if any(&t81) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t81, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t82 = sub_r(x6, t40);
					let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t82[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t84 = splat(65536u32);
					let t85 = add_r(t84, t83);
					let t86 = sub_r(x8, t42);
					let t87 = add_r(t85, t86);
					res = bsl_r(t81, t87, res);
					live = bic_r(live, t81);
				}
			}
			if any(&live) {
				let t88 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t89 = [Z; 8];
				let t90 = and_r(live, t88);
				let t91 = bic_r(live, t88);
				{
					t89 = bsl_r(t90, x6, t89);
				}
				{
					t89 = bsl_r(t91, t37, t89);
				}
				res = bsl_r(live, t89, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn idda34571213891e4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 24);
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
				let t42 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !(any(&t38)) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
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
			let t57 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i6f2a6b6b49b16ad8(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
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
						let t91 = ic8dae6b2e1e4866f(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `sk_ranks_made`.
#[inline(never)]
pub(super) unsafe fn iddb294e798da60a6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (256u32))) { break; }
		let t0 = splat(x1);
		let t1 = id5cafa0bdca3ec4a(l, lid0, live, x0, t0);
		let t2 = add64(x0, splat64(80u64));
		let t3 = add64(t2, splat64(((x1) as u64)));
		sta_u8(t3, live, t1);
		let t4 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t5 = add64(x0, splat64(8u64));
	let t6 = splat64(3u64);
	sta_u64(t5, live, t6);
	let t7 = add64(x0, splat64(16u64));
	let t8 = splat64(18446744073709551615u64);
	sta_u64(t7, live, t8);
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn iddf99353942c08dd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i6ec9e45baf2c6f17(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i541d022b206bafb5(l, lid0, live, t4, x1, x2);
	return res;
}

/// `doc_of`.
#[inline(never)]
pub(super) unsafe fn ide43612b30f791c4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [[u8; 168]; 32] {
	let [mut x3_0, mut x3_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	x3_0 = lda_u64(x2, live);
	let t0 = add64(x2, splat64(16u64));
	x3_16 = lda_u64(t0, live);
	let t1 = add64(x1, splat64((0u64).wrapping_mul(4u64)));
	let t2 = lda_u32(t1, live);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = if7427150a26a82ee(l, lid0, live, t3, t2);
	let t5 = add64(x1, splat64((1u64).wrapping_mul(4u64)));
	let t6 = lda_u32(t5, live);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = if7427150a26a82ee(l, lid0, live, t7, t6);
	let t9 = add64(x1, splat64((3u64).wrapping_mul(4u64)));
	let t10 = lda_u32(t9, live);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = if7427150a26a82ee(l, lid0, live, t11, t10);
	let t13 = add64(x1, splat64((4u64).wrapping_mul(4u64)));
	let t14 = lda_u32(t13, live);
	let t15 = splat64(((arg0) as usize as u64));
	let t16 = if7427150a26a82ee(l, lid0, live, t15, t14);
	let t17 = iefe777c103654daa(l, lid0, live, t4, x3_0, t8, x3_16, t12, t16);
	for j in 0..32 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `text_byte`.
#[inline(never)]
pub(super) unsafe fn ide5ef9266187a733(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(36u64));
	let t1 = lda_u32(t0, live);
	let t2 = add64(x0, splat64(32u64));
	let t3 = lda_u32(t2, live);
	let t4 = ceq_r(t1, t3);
	let t5 = and_r(live, t4);
	if any(&t5) {
		let t6 = add64(x0, splat64(24u64));
		let t7 = add64(x0, splat64(28u64));
		let t8 = i420e63f6aa4114ac(l, lid0, t5, x0, t6, t7);
		let t9 = add64(x0, splat64(32u64));
		sta_u32(t9, t5, t8);
		let t10 = add64(x0, splat64(36u64));
		let t11 = [Z; 8];
		sta_u32(t10, t5, t11);
		let t12 = add64(x0, splat64(32u64));
		let t13 = lda_u32(t12, t5);
		let t14 = ceq_r(t13, t11);
		let t15 = and_r(t5, t14);
		{
			let t16 = splat(((-1i32) as u32));
			res = bsl_r(t15, t16, res);
			live = bic_r(live, t15);
		}
		let t17 = and_r(t5, live);
		if any(&t17) {
			let t18 = add64(x0, splat64(32u64));
			let t19 = lda_u32(t18, t17);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(t19, t20);
			let t22 = and_r(t17, t21);
			{
				let t23 = splat(((-2i32) as u32));
				res = bsl_r(t22, t23, res);
				live = bic_r(live, t22);
			}
		}
	}
	if any(&live) {
		let t24 = add64(x0, splat64(28u64));
		let t25 = lda_u32(t24, live);
		let t26 = add64(x0, splat64(36u64));
		let t27 = lda_u32(t26, live);
		let t28 = t27;
		let t29 = splat(1u32);
		let t30 = add_r(t27, t29);
		sta_u32(t26, live, t30);
		let t31 = splat(8u32);
		let t32 = mul_r(t31, t28);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t32[r], vdupq_n_u32(31))))));
		let t34 = splat(255u32);
		let t35 = and_r(t33, t34);
		res = bsl_r(live, t35, res);
		live = bic_r(live, live);
	}
	res
}

/// `names_of`.
#[inline(never)]
pub(super) unsafe fn ide70a49d076b9e43(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	x2 = i93348e91ec15e7a7(l, lid0, live, x0, x1);
	let t0 = ibf2760d840ca6527(l, lid0, live, x0, x1);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = orr_r(t3, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r]));
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u8(live, t7, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((49u64) as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8(((x3.as_mut_ptr() as *const u8)).wrapping_add((49u64) as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = bic_r(live, t12);
	let mut t14: [uint32x4_t; 8] = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = and_r(t13, t16);
		let mut t18: [uint32x4_t; 8] = t16;
		if any(&t17) {
			let t19 = i06a04c27b6371172(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
	let t21 = words8(t8);
	stj_u8(live, t20, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = i935eaaf066f0bf12(l, lid0, live, x0, x1, ((x3.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r]));
	let t24 = words8(t8);
	stj_u8(live, t23, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `clif_rel_group_row`.
#[inline(never)]
pub(super) unsafe fn ide8276048e29f591(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x16, mut x25] = [[Z; 8]; 5];
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [[Z; 16]; 14];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = 0u64;
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x0, splat64((x4).wrapping_add(112u64)));
	x7 = lda_u32(t1, live);
	x8 = sx64(x7);
	x9 = (x4).wrapping_add(112u64);
	x10 = ((x9) & (18446744073709551608u64));
	x11 = mul64(x8, splat64(8u64));
	x12 = add64(splat64(x10), x11);
	x13 = cat_w(lo(x5), [Z; 8]);
	x14 = mul64(x13, splat64(120u64));
	x15 = add64(x12, x14);
	let t2 = add64(x15, splat64(40u64));
	let t3 = add64(x0, t2);
	x16 = lda_u32(t3, live);
	x17 = sx64(x16);
	x18 = add64(x15, splat64(40u64));
	x19 = and_r(x18, splat64(18446744073709551612u64));
	x20 = mul64(x17, splat64(4u64));
	x21 = add64(x19, x20);
	x22 = cat_w(lo(x6), [Z; 8]);
	x23 = mul64(x22, splat64(4u64));
	x24 = add64(x21, x23);
	let t4 = add64(x0, x24);
	x25 = lda_u32(t4, live);
	res = x25;
	return res;
}

/// `merge_pscan_items_n`.
#[inline(never)]
pub(super) unsafe fn idec76807df80ee84(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	{
		let t17 = splat(1u32);
		t13 = bsl_r(t15, t17, t13);
	}
	res = t13;
	return res;
}

/// `cache_open_open_inner`.
#[inline(never)]
pub(super) unsafe fn idf3cf34e7657863a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	let [mut x7, mut x8, mut x9, mut x12] = [[Z; 8]; 4];
	let [mut x10, mut x11] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t4 = [Z; 8];
	x7 = t4;
	let t5 = iota(gid0);
	let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t5[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t6, &mut x7);
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x8, t7);
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = splat(a0);
		let t10 = mul_r(x8, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t10[r]));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t10[r]));
		let t13 = cat_w(t11, t12);
		arg1_w = add64(arg1_w, t13);
		let t14 = addrs_w(arg1_w, live);
		let t15 = splat(a1);
		let t16 = mul_r(x8, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		arg2_w = add64(arg2_w, cat_w(t17, [Z; 8]));
		let t18 = addrs_w(arg2_w, live);
		let t19 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t20 = mul_r(x8, t19);
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t20[r]));
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t20[r]));
		let t23 = cat_w(t21, t22);
		arg4_w = add64(arg4_w, t23);
		let t24 = addrs_w(arg4_w, live);
		let t25 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t26 = mul_r(x8, t25);
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t26[r]));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t26[r]));
		let t29 = cat_w(t27, t28);
		arg5_w = add64(arg5_w, t29);
		let t30 = addrs_w(arg5_w, live);
		let t31 = splat(32u32);
		let t32 = mul_r(x7, t31);
		x9 = sub_r(t5, t32);
		let t33 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t34: [usize; 32] = core::array::from_fn(|j| t24[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t35 = ldj_u32(|j| (t34[j] as *const u8) as *const u8);
		let t36 = cge_r(x9, t35);
		let t37 = bic_r(live, t36);
		let mut t38: [uint32x4_t; 8] = t36;
		if any(&t37) {
			let t39 = i1a84ecdfbff114bd(l, lid0, t37, arg5_w);
			t38 = bsl_r(t37, t39, t38);
		}
		let t40 = and_r(live, t38);
		{
			live = bic_r(live, t40);
		}
		if any(&live) {
			let t41 = add64(arg1_w, splat64((0u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(((0u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			x10 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t45 = addrs_w(x10, live);
			x11 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
			let t46 = add64(x10, splat64(336u64));
			let t47: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((336u64) as u64 as usize));
			let t48 = ldj_u64(|j| (t47[j] as *const u8) as *const u8);
			let t49 = eq64(t48, splat64(0u64));
			let t50 = add64(x10, splat64(328u64));
			let t51: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((328u64) as u64 as usize));
			let t52 = ldj_u64(|j| (t51[j] as *const u8) as *const u8);
			let t53 = eq64(t52, x11);
			x12 = and_r(t49, t53);
			let t54 = add64(x10, splat64(320u64));
			let t55: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((320u64) as u64 as usize));
			let t56 = splat64(64u64);
			sta_u64(t54, live, t56);
			let mut t57 = [Z; 8];
			let t58 = and_r(live, x12);
			let t59 = bic_r(live, x12);
			{
				let t60 = splat(1u32);
				t57 = bsl_r(t58, t60, t57);
			}
			{
				t57 = bsl_r(t59, t4, t57);
			}
			let t61 = add64(x10, splat64(344u64));
			let t62: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((344u64) as u64 as usize));
			let t63 = cat_w(lo(t57), [Z; 8]);
			sta_u64(t61, live, t63);
			let t64 = mvn_r(x12);
			let t65 = and_r(live, t64);
			{
				let t66 = add64(x10, splat64(352u64));
				let t67: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((352u64) as u64 as usize));
				let t68 = splat64(0u64);
				sta_u64(t66, t65, t68);
				let t69 = add64(x10, splat64(360u64));
				let t70: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((360u64) as u64 as usize));
				sta_u64(t69, t65, t68);
				let t71 = add64(x10, splat64(368u64));
				let t72: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((368u64) as u64 as usize));
				sta_u64(t71, t65, t68);
				let t73 = add64(x10, splat64(376u64));
				let t74: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((376u64) as u64 as usize));
				sta_u64(t73, t65, t68);
				let t75 = add64(x10, splat64(328u64));
				let t76: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((328u64) as u64 as usize));
				sta_u64(t75, t65, t68);
			}
			let t77 = add64(x10, splat64(336u64));
			let t78: [usize; 32] = core::array::from_fn(|j| t45[j].wrapping_add((336u64) as u64 as usize));
			let t79 = splat64(1u64);
			sta_u64(t77, live, t79);
		}
	}
}

/// `rr_first`.
#[inline(always)]
pub(super) unsafe fn idf6e021c1225d93c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = i5f5e8a4df9b9638a(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	return res;
}

/// `text_len`.
#[inline(never)]
pub(super) unsafe fn idf99990de21a945e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = [Z; 8];
	x4 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = icf1f1509d6a8377f(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = and_r(t3, t5);
		t1 = and_r(t1, t6);
		if !(any(&t1)) { break; }
		let t7 = add_r(x4, x3);
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

