//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `state_end`.
#[inline(never)]
pub(super) unsafe fn i5a9509c751126ca6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(((arg0) as usize as u64));
		let t2 = splat(x1);
		let t3 = if8422deec4cd9356(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(((t3.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(31);
		let t8 = words8(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `stats_of`.
#[inline(never)]
pub(super) unsafe fn i5b6da504ba9f24fe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 36]; 32] {
	let mut x2 = [[0u8; 36]; 32];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 32] = [[0u8; 36]; 32];
	if !any(&live) { return res; }
	let t0 = i21aa605487e56a14(l, lid0, live, x0);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t2[j] as usize * 36));
	let t3 = i336ea059f4954a88(l, lid0, live, x0);
	let t4 = words8(t1);
	stj_u32(live, t3, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t4[j] as usize * 36));
	let t5 = id9cd7abb8bfde04c(l, lid0, live, x0);
	let t6 = words8(t1);
	stj_u32(live, t5, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = words8(t1);
	stj_u32(live, x1, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t7[j] as usize * 36));
	let t8 = splat(6u32);
	let t9 = words8(t1);
	stj_u32(live, t8, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat(2u32);
	let t11 = words8(t1);
	stj_u32(live, t10, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t11[j] as usize * 36));
	x3 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x3) < (3u32))) { break; }
		let t12 = ix_on(live, t1);
		let t13 = ld_u32(((x2.as_mut_ptr() as *const u8)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t12, 36);
		let t14 = iee18d63e4ba89977(l, lid0, live, x0, t13);
		let t15 = splat(1024u32);
		let t16 = add_r(t14, t15);
		let t17 = splat(1u32);
		let t18 = sub_r(t16, t17);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-10)));
		let t20 = words8(t1);
		stj_u32(live, t19, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t20[j] as usize * 36));
		let t21 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i5bae7529bb81267d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 8]; 4]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = ((((x4) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t4: [uint32x4_t; 8] = lo((*x2)[t3]);
		let t5 = shl64(cat_w(t4, [Z; 8]), (((((16u32).wrapping_mul(x4)) as u64)) as u32));
		let t6 = orr_r(x3, t5);
		x3 = bsl_w(t0, t6, x3);
		let t7 = and_r(t0, live);
		let t8 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t9: [uint32x4_t; 8] = lo(x1);
	let t10 = shl64(cat_w(t9, [Z; 8]), ((40u64) as u32));
	let t11: [uint32x4_t; 8] = lo(x0);
	let t12 = eor_r(cat_w(t11, [Z; 8]), t10);
	x5 = mul64(t12, splat64(11400714819323198485u64));
	let t13 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t13);
	let t14 = shr64(x5, ((29u64) as u32));
	x5 = eor_r(x5, t14);
	let t15 = shr64(x5, ((32u64) as u32));
	res = lo(t15);
	return res;
}

/// `merge_ranks_inner`.
#[inline(never)]
pub(super) unsafe fn i5c301d07fee6320c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
			let t68 = ix_on(live, t46);
			let t69 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t68, 64);
			let t70 = add64(t69, splat64(20u64));
			let t71 = lda_u32(t70, live);
			let t72 = clt_r(x9, t71);
			let t73 = and_r(live, t72);
			if any(&t73) {
				i0fd75a901486d880(l, lid0, t73, (t40.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, (t67.as_ptr() as *const u8), 0u32, x12, x9);
			}
			let t74 = i8f5c2dc3a8947b95(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t75 = clt_r(x9, t74);
			let t76 = and_r(live, t75);
			if any(&t76) {
				let t77 = ix_on(t76, t46);
				let t78 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t77, 64);
				let t79 = ix_on(t76, t46);
				let t80 = ld_u32(((t49.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t79, 64);
				let t81 = ieea71350138890cb(l, lid0, t76, (t49.as_ptr() as *const u8), 0u32);
				let t82 = i8f5c2dc3a8947b95(l, lid0, t76, (t49.as_ptr() as *const u8), 0u32);
				let t83 = ic4bbcff312f5ae85(l, lid0, t76, (t81.as_ptr() as *const u8), 0u32, t82, x9);
				let t84 = splat(4u32);
				let t85 = mul_r(t84, t83);
				let t86 = add_r(t80, t85);
				let t87: [uint32x4_t; 8] = lo(t86);
				let t88 = add64(t78, cat_w(t87, [Z; 8]));
				sta_u32(t88, t76, x9);
			}
			let t89 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t90 = ix_on(live, t46);
			let t91 = ld_u32((t89.as_ptr() as *const u8) as *const u8, t90, 184);
			let t92 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t93 = mul_r(t91, t92);
			let t94 = clt_r(x9, t93);
			let t95 = and_r(live, t94);
			if any(&t95) {
				let t96 = ix_on(t95, t46);
				let t97 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t96, 40);
				let t98 = ix_on(t95, t46);
				let t99 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t98, 40);
				let t100 = i1f937ad230ade49f(l, lid0, t95, (t40.as_ptr() as *const u8), 0u32, x12);
				let t101 = i0e149bdfb55197f2(l, lid0, t95, (t67.as_ptr() as *const u8), 0u32, (t100.as_ptr() as *const u8), 0u32);
				let t102 = i59cad0beffe4ce0c(l, lid0, t95, (t40.as_ptr() as *const u8), 0u32);
				let t103 = ix_on(t95, t46);
				let t104 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t103, 184);
				let t105 = i700a268a2eaa4296(l, lid0, t95, (t49.as_ptr() as *const u8), 0u32);
				let t106 = mul_r(t104, t105);
				let t107 = i47f96667c9a515f7(l, lid0, t95, (t101.as_ptr() as *const u8), 0u32, t106, x9);
				let t108 = splat(4u32);
				let t109 = mul_r(t108, t107);
				let t110 = add_r(t99, t109);
				let t111: [uint32x4_t; 8] = lo(t110);
				let t112 = add64(t97, cat_w(t111, [Z; 8]));
				sta_u32(t112, t95, x9);
			}
		}
	}
}

/// `rr_lang_names`.
#[inline(always)]
pub(super) unsafe fn i5c34085571e1f6ec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	res = lda_u32(t0, live);
	return res;
}

/// `state_owner`.
#[inline(never)]
pub(super) unsafe fn i5c6ebbf52ebf878a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t3 = i6521578ba54439a8(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t0, t8);
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t9, t10);
			let t13 = bic_r(t9, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = bic_r(live, t9);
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
		live = bic_r(live, live);
	}
	res
}

/// `k0_relation`.
#[inline(never)]
pub(super) unsafe fn i5c84745ac56dd044(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i76c547392e2e63f0(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t10 = splat(3u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
			t9 = and_r(t9, live);
			if any(&t9) {
				let t11 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t9 = and_r(t9, t11);
			}
			if !(any(&t9)) { break; }
		}
	}
	if any(&live) {
		let t12 = i039c6aea1a4f3fb1(l, lid0, live, x0b, x0i, x4);
		(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_passes_inner`.
#[inline(never)]
pub(super) unsafe fn i5de78ca39b842f94(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	let [mut x7, mut x8, mut x9, mut x11_16, mut x11_20] = [[Z; 8]; 5];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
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
			let t50 = ix_on(live, t46);
			x11_0 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t50, 64);
			let t51 = addrs_w(x11_0, live);
			let t52 = ix_on(live, t46);
			x11_16 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(16) as *const u8, t52, 64);
			let t53 = ix_on(live, t46);
			x11_20 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(20) as *const u8, t53, 64);
			let t54 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t55: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
			let t57 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t57, t56);
			let t58 = addrs_w(x12, live);
			let t59 = ix_on(live, t46);
			let t60 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t59, 40);
			iaf8a29b6eb9016c9(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t60, x9);
		}
	}
}

/// `clif_f16_column`.
#[inline(never)]
pub(super) unsafe fn i5e6d587efb31dd87(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = i1764ee3f651ceb98(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t5 = sub_r(t3, t4);
	let t6 = splat(1024u32);
	x5 = ic66877c3eb8a5d9c(l, lid0, live, t5, t6);
	let t7 = i1764ee3f651ceb98(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = mul_r(x5, t7);
	res = add_r(x4, t8);
	return res;
}

/// `cand_key`.
#[inline(never)]
pub(super) unsafe fn i5eb7a63ec04b7690(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x6 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t1, 24);
	let t3 = clt_r(x4, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	if any(&t5) {
		let t7: [uint32x4_t; 8];
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words8(x4);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat(t9[j]);
				let t13 = iac27543c6cb74c3c(l, lid0, splat(u32::MAX), arg0, (x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(24)), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t7 = regs8(t10);
		} else {
			t7 = i50e1df2c3c3b523b(l, lid0, t5, arg0, x1b, x1i, x4);
		}
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t14 = splat(4294967295u32);
		t4 = bsl_r(t6, t14, t4);
	}
	x6 = t4;
	let t15 = splat(4294967295u32);
	let t16 = ceq_r(x6, t15);
	let mut t17 = [Z; 8];
	let t18 = and_r(live, t16);
	let t19 = bic_r(live, t16);
	{
		let t20 = splat(((0i32) as u32));
		t17 = bsl_r(t18, t20, t17);
	}
	if any(&t19) {
		let t21 = i9ba3557aea38f67d(l, lid0, t19, arg0, x2, x3, x6, &mut (*x5));
		t17 = bsl_r(t19, t21, t17);
	}
	res = t17;
	return res;
}

/// `k0_pass_stmts_items_n`.
#[inline(never)]
pub(super) unsafe fn i5ec3defc1d2155c9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	let t3 = splat64(((x2) as usize as u64));
	x7 = i0bb623d4d79eb659(l, lid0, live, arg0, t3);
	let t4 = addrs_w(x7, live);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t7 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	x10 = [Z; 8];
	x11 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t8 = splat(x11);
		let t9 = clt_r(t8, x9);
		let t10 = and_r(t9, live);
		if !(any(&t10)) { break; }
		let t11 = add64(x6, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x11))) as u64)));
		let t12: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x11))) as u64)) as u64 as usize));
		let t13 = ldj_u32(|j| (t12[j] as *const u8) as *const u8);
		x10 = add_r(x10, t13);
		let t14 = x11;
		x11 = (x11).wrapping_add(1u32);
	}
	let t15 = splat(4u32);
	let t16 = mul_r(t15, x9);
	let t17 = splat(400u32);
	let t18 = add_r(t17, t16);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(x6, cat_w(t19, [Z; 8]));
	sta_u32(t20, live, x10);
	res = x9;
	return res;
}

/// `sk_page_add`.
#[inline(never)]
pub(super) unsafe fn i5f12cfc23a61b623(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) -> bool {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = iaaaebcf6db95ecd5(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = ((0i32) != 0);
		return res;
	}
	let t3 = add64(x0, splat64(2384u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), [Z; 8]);
	let t9 = eq64(x4, splat64(0u64));
	let t10 = and_r(t9, live);
	if any(&t10) {
		let t11 = add64(x0, splat64(32u64));
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = add64(t12, splat64(1u64));
		sta_u64(t11, live, t14);
	}
	let t15 = add64(x0, splat64(40u64));
	let t16 = lda_u64(t15, live);
	let t17 = mul64(splat64(2u64), x4);
	let t18 = mul64(t17, splat64(x2));
	let t19 = add64(t18, splat64((x2).wrapping_mul(x2)));
	let t20 = add64(t16, t19);
	sta_u64(t15, live, t20);
	let t21 = add64(x0, splat64(2384u64));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t24 = cat_w(t22, t23);
	let t25 = add64(t21, t24);
	let t26 = lda_u32(t25, live);
	let t27 = splat(((x2) as u32));
	let t28 = add_r(t26, t27);
	sta_u32(t25, live, t28);
	res = ((1i32) != 0);
	return res;
}

/// `consolidate_sketch_items_inner`.
#[inline(never)]
pub(super) unsafe fn i5f2d79fb785edd49(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i598a89da2fe8bdf3(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i598a89da2fe8bdf3(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i598a89da2fe8bdf3(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i598a89da2fe8bdf3(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `clif_f16_first_child`.
#[inline(never)]
pub(super) unsafe fn i5f5e8a4df9b9638a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = iec1effbfcc6bf521(l, lid0, live, x0, &mut (*x1), x2);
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

/// `semi_change_semi_items_inner`.
#[inline(never)]
pub(super) unsafe fn i5fa58bfd4863e339(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i208a905d179fe71c(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i208a905d179fe71c(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t40 = i208a905d179fe71c(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i208a905d179fe71c(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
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

/// `consolidate_segments_items_n`.
#[inline(never)]
pub(super) unsafe fn i5fcf0c53db787fa0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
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
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	res = x6_36;
	return res;
}

/// `ukl_tg_barrier`.
#[inline(always)]
pub(super) unsafe fn i5fd0095a33e0e8fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `rr_counted`.
#[inline(never)]
pub(super) unsafe fn i6089c86cbfa644a9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4a2477cdc88417b6(l, lid0, live, &mut (*x0), x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = i0517f1dee7f62eee(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `consolidate_sort_items_n`.
#[inline(never)]
pub(super) unsafe fn i61270e4e9c52be2b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
	res = ia36614d9a366b542(l, lid0, live, (t2.as_ptr() as *const u8), 0u32, (t9.as_ptr() as *const u8), 0u32, x5);
	return res;
}

/// `layer_part`.
#[inline(never)]
pub(super) unsafe fn i615185afd7811ae2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 4160);
	x2 = i37fe9192d745a96a(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 4160);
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
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 4160);
		let t10 = [Z; 8];
		let t11 = i541d022b206bafb5(l, lid0, t5, t9, x5, t10);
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
		let t21 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t20, 4160);
		let t22 = [Z; 8];
		let t23 = i541d022b206bafb5(l, lid0, t18, t21, x2, t22);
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

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn i63b2efd026121198(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: &mut [[uint32x4_t; 8]; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	x8 = i0c719edf2f668735(l, lid0, live, arg5, x2, x7, t5);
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

/// `consolidate_passes_more`.
#[inline(never)]
pub(super) unsafe fn i63e0bb97f7185c7b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
	res = i1841cd4003c69111(l, lid0, live, x7_0, t14, x6_36);
	return res;
}

/// `shape_ix_key`.
#[inline(never)]
pub(super) unsafe fn i63e3ce03507d6cb5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = and_r(t1, t3);
		if !(any(&t1)) { break; }
		let t4 = add64(x0, splat64(((((x3).wrapping_add(8u32)).wrapping_add(x5)) as u64)));
		let t5 = lda_u8(t4, t1);
		let t6 = add64(x2, splat64((((x5) as u64)).wrapping_mul(4u64)));
		sta_u32(t6, t1, t5);
		let t7 = and_r(t1, live);
		let t8 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `intern_scan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i63f58c68fb775069(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i372386069404e716(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i372386069404e716(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t40 = i372386069404e716(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i372386069404e716(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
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

/// `sk_varint`.
#[inline(never)]
pub(super) unsafe fn i648db8eb62e8b880(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut x1 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if ((x2) < (64u32)) { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		x3 = iec0402a1514b7152(l, lid0, t1, x0b, x0i);
		let t3 = splat(127u32);
		let t4 = and_r(x3, t3);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = shl64(cat_w(t5, [Z; 8]), ((((x2) as u64)) as u32));
		x1 = orr_r(x1, t6);
		let t7 = splat(128u32);
		let t8 = and_r(x3, t7);
		let t9 = [Z; 8];
		let t10 = ceq_r(t8, t9);
		let t11 = and_r(t10, t1);
		if any(&t11) {
			res = bsl_w(t1, x1, res);
			live = bic_r(live, t1);
		}
		let t12 = and_r(t1, live);
		x2 = (x2).wrapping_add(7u32);
		t1 = and_r(t1, live);
	}
	if any(&live) {
		let t13 = splat(if ((0i32) != 0) { 1 } else { 0 });
		let t14 = iota(x0i);
		let t15 = words8(t14);
		stj_u8(live, t13, |j| ((x0b).wrapping_add((16u64) as usize) as *mut u8).add(t15[j] as usize * 24));
		res = bsl_w(live, t0, res);
		return res;
	}
	res
}

/// `phase_ranges`.
#[inline(never)]
pub(super) unsafe fn i64e426ca231596f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [[Z; 16]; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = [Z; 8];
	x4 = t0;
	x5 = x3;
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words8(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = words8(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = words8(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(((x5_j) >= (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(12u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned()))) { break; }
					x6_j = (x6_j).wrapping_add((((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(12u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned()).wrapping_mul(((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(24u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = (x5_j).wrapping_sub(((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(12u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = (x4_j).wrapping_add(1u32);
				}
				let mut t8 = words8(x4);
				t8[j] = x4_j as u32;
				x4 = regs8(t8);
				let mut t9 = words8(x5);
				t9[j] = x5_j as u32;
				x5 = regs8(t9);
				let mut t10 = words8(x6);
				t10[j] = x6_j as u32;
				x6 = regs8(t10);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t11 = iota(x2i);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = add64(splat64((((x2b).wrapping_add((12u64) as usize)) as usize as u64)), t14);
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t19 = cat_w(t17, t18);
		let t20 = add64(t16, t19);
		let t21 = lda_u32(t20, t1);
		let t22 = cge_r(x5, t21);
		t1 = and_r(t1, t22);
		if !(any(&t1)) { break; }
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = add64(splat64((((x2b).wrapping_add((12u64) as usize)) as usize as u64)), t25);
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t30 = cat_w(t28, t29);
		let t31 = add64(t27, t30);
		let t32 = lda_u32(t31, t1);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t35);
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t40 = cat_w(t38, t39);
		let t41 = add64(t37, t40);
		let t42 = lda_u32(t41, t1);
		let t43 = mul_r(t32, t42);
		let t44 = add_r(x6, t43);
		x6 = bsl_r(t1, t44, x6);
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = add64(splat64((((x2b).wrapping_add((12u64) as usize)) as usize as u64)), t47);
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t52 = cat_w(t50, t51);
		let t53 = add64(t49, t52);
		let t54 = lda_u32(t53, t1);
		let t55 = sub_r(x5, t54);
		x5 = bsl_r(t1, t55, x5);
		let t56 = x4;
		x4 = sub_r(x4, t1);
	}
	let t57 = iota(x2i);
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t60);
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
	let t65 = cat_w(t63, t64);
	let t66 = add64(t62, t65);
	let t67 = lda_u32(t66, live);
	let t68 = mul_r(x5, t67);
	x6 = add_r(x6, t68);
	x7 = splat64(((9223372036854775807i64) as u64));
	x8 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = bits(&t69);
		if t70.count_ones() <= 2 {
			let mut t71 = t70;
			while t71 != 0 {
				let j = t71.trailing_zeros() as usize;
				t71 &= t71 - 1;
				let t72 = words8(x4);
				let mut x4_j: u32 = t72[j];
				let t73 = words8(x6);
				let mut x6_j: u32 = t73[j];
				let t74 = words16(x7);
				let mut x7_j: i64 = (((t74[32 + j] as u64) << 32 | t74[j] as u64) as i64);
				let t75 = words16(x8);
				let mut x8_j: i64 = (((t75[32 + j] as u64) << 32 | t75[j] as u64) as i64);
				let mut x9_j: u32 = x9;
				let t76 = words16(x10);
				let mut x10_j: i64 = (((t76[32 + j] as u64) << 32 | t76[j] as u64) as i64);
				let t77 = words16(x11);
				let mut x11_j: i64 = (((t77[32 + j] as u64) << 32 | t77[j] as u64) as i64);
				loop {
					if !(((x9_j) < (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(24u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned()))) { break; }
					x10_j = (((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(16u64) as *const u32).read_unaligned()).wrapping_add((16u32).wrapping_mul((x6_j).wrapping_add(x9_j)))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = (((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(16u64) as *const u32).read_unaligned()).wrapping_add((16u32).wrapping_mul((x6_j).wrapping_add(x9_j)))).wrapping_add(8u32)) as u64) as usize) as *const i64).read_unaligned();
					let t78: i64;
					if ((x10_j) < (x7_j)) {
						t78 = x10_j;
					} else {
						t78 = x7_j;
					}
					x7_j = t78;
					let t79: i64;
					if ((x11_j) > (x8_j)) {
						t79 = x11_j;
					} else {
						t79 = x8_j;
					}
					x8_j = t79;
					let t80 = x9_j;
					x9_j = (x9_j).wrapping_add(1u32);
				}
				let mut t81 = words16(x7);
				t81[j] = x7_j as u32;
				t81[32 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs16(t81);
				let mut t82 = words16(x8);
				t82[j] = x8_j as u32;
				t82[32 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs16(t82);
				let mut t83 = words16(x10);
				t83[j] = x10_j as u32;
				t83[32 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs16(t83);
				let mut t84 = words16(x11);
				t84[j] = x11_j as u32;
				t84[32 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs16(t84);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t87);
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t92 = cat_w(t90, t91);
		let t93 = add64(t89, t92);
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96 = clt_r(t95, t94);
		t69 = and_r(t69, t96);
		if !(any(&t69)) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 40);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t100, 40);
		let t102 = splat(x9);
		let t103 = add_r(x6, t102);
		let t104 = splat(16u32);
		let t105 = mul_r(t104, t103);
		let t106 = add_r(t101, t105);
		let t107: [uint32x4_t; 8] = lo(t106);
		let t108 = add64(t99, cat_w(t107, [Z; 8]));
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 40);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t111, 40);
		let t113 = splat(x9);
		let t114 = add_r(x6, t113);
		let t115 = mul_r(t104, t114);
		let t116 = add_r(t112, t115);
		let t117 = splat(8u32);
		let t118 = add_r(t116, t117);
		let t119: [uint32x4_t; 8] = lo(t118);
		let t120 = add64(t110, cat_w(t119, [Z; 8]));
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = [Z; 16];
		let t123 = and_r(t69, t121);
		let t124 = bic_r(t69, t121);
		{
			t122 = bsl_w(t123, x10, t122);
		}
		{
			t122 = bsl_w(t124, x7, t122);
		}
		x7 = bsl_w(t69, t122, x7);
		let t125 = lt64s(x8, x11);
		let mut t126 = [Z; 16];
		let t127 = and_r(t69, t125);
		let t128 = bic_r(t69, t125);
		{
			t126 = bsl_w(t127, x11, t126);
		}
		{
			t126 = bsl_w(t128, x8, t126);
		}
		x8 = bsl_w(t69, t126, x8);
		let t129 = and_r(t69, live);
		let t130 = x9;
		x9 = (x9).wrapping_add(1u32);
	}
	let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
	let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = add64(splat64(((x2b) as usize as u64)), t133);
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
	let t138 = cat_w(t136, t137);
	let t139 = add64(t135, t138);
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142 = add_r(t140, t141);
	x12 = i1983d2922802057f(l, lid0, live, x0, t142, 8u32);
	let t143 = splat(16u32);
	let t144 = mul_r(t143, x5);
	let t145 = add_r(x12, t144);
	let t146: [uint32x4_t; 8] = lo(t145);
	let t147 = add64(x0, cat_w(t146, [Z; 8]));
	sta_u64(t147, live, x7);
	let t148 = mul_r(t143, x5);
	let t149 = add_r(x12, t148);
	let t150 = splat(8u32);
	let t151 = add_r(t149, t150);
	let t152: [uint32x4_t; 8] = lo(t151);
	let t153 = add64(x0, cat_w(t152, [Z; 8]));
	sta_u64(t153, live, x8);
}

/// `layer_of`.
#[inline(never)]
pub(super) unsafe fn i6521578ba54439a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [[Z; 8]; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [[Z; 16]; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	x2 = if7427150a26a82ee(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = add64(x2, splat64(336u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((336u64) as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = add64(x2, t3);
	let t4 = addrs_w(x3_0, live);
	let t5 = add64(x2, splat64(344u64));
	let t6: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((344u64) as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = add64(x2, t7);
	let t8 = addrs_w(x3_8, live);
	let t9 = add64(x2, splat64(352u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((352u64) as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = add64(x2, t11);
	let t12 = addrs_w(x3_16, live);
	x3_32 = i37fe9192d745a96a(l, lid0, live, x3_0);
	x3_36 = ic9090804ad4f297b(l, lid0, live, x3_0);
	let t13 = add64(x3_0, splat64(4u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((4u64) as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = and_r(t15, t16);
	let t18 = [Z; 8];
	let t19 = cne_r(t17, t18);
	let mut t20 = [Z; 8];
	let t21 = and_r(live, t19);
	let t22 = bic_r(live, t19);
	{
		let t23 = add64(x3_0, splat64(208u64));
		let t24: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((208u64) as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = add64(x2, splat64(424u64));
	let t28: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((424u64) as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = add64(x2, splat64(428u64));
	let t30: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((428u64) as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = add64(x2, splat64(424u64));
	let t32: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((424u64) as u64 as usize));
	let t33 = add64(t31, splat64(48u64));
	let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((48u64) as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i8d90988cbf443f8a(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 32];
	let t38 = words16(x3_0);
	let t39 = words16(x3_8);
	let t40 = words16(x3_16);
	let t41 = words16(x3_24);
	let t42 = words8(x3_32);
	let t43 = words8(x3_36);
	let t44 = words8(x3_40);
	let t45 = words8(x3_44);
	let t46 = words8(x3_48);
	let t47 = words16(x3_56);
	for j in 0..32 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t38[32 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t40[32 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned((((t41[32 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned((((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8)); }
	for j in 0..32 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `runs_get`.
#[inline(never)]
pub(super) unsafe fn i660936b70cfa89db(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x2);
	let t2 = splat(472u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = add_r(t6, x2);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x0, cat_w(t8, [Z; 8]));
	let t10 = lda_u8(t9, live);
	let t11 = [Z; 8];
	let t12 = cne_r(t10, t11);
	let mut t13 = [Z; 16];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		let t16 = mul_r(t0, x1);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(x3, cat_w(t17, [Z; 8]));
		let t19 = add64(x0, t18);
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = mul_r(t21, x1);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x3, cat_w(t23, [Z; 8]));
		let t25 = add64(x0, t24);
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `phase_place`.
#[inline(never)]
pub(super) unsafe fn i660c04d3797f4d77(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [[Z; 8]; 12];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32((x1b).wrapping_add((28u64) as usize) as *const u8, t0, 64);
	let t3 = splat(4u32);
	let t4 = mul_r(t3, x3);
	let t5 = add_r(t2, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(t1, cat_w(t6, [Z; 8]));
	x7 = lda_u32(t7, splat(u32::MAX));
	let t8 = ld_u64(x1b as *const u8, t0, 64);
	let t9 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t0, 64);
	let t10 = mul_r(t3, x3);
	let t11 = add_r(t9, t10);
	let t12: [uint32x4_t; 8] = lo(t11);
	let t13 = add64(t8, cat_w(t12, [Z; 8]));
	x8 = lda_u32(t13, splat(u32::MAX));
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (64u32))) { break; }
		let t14 = splat(64u32);
		let t15 = mul_r(x3, t14);
		let t16 = splat(x9);
		let t17 = add_r(t15, t16);
		let t18 = iota(x4);
		x10 = add_r(t17, t18);
		let t19 = iota(x0i);
		let t20 = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t19, 40);
		let t21 = clt_r(x10, t20);
		let t22 = iota(x4.wrapping_add(x9));
		let t23 = clt_r(t22, t14);
		let t24 = and_r(t23, t21);
		let mut t25 = [Z; 8];
		let t26 = mvn_r(t24);
		if any(&t24) {
			let t27 = ix_on(t24, t0);
			let t28 = ld_u64(x1b as *const u8, t27, 64);
			let t29 = ix_on(t24, t0);
			let t30 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t29, 64);
			let t31 = mul_r(t3, x10);
			let t32 = add_r(t30, t31);
			let t33: [uint32x4_t; 8] = lo(t32);
			let t34 = add64(t28, cat_w(t33, [Z; 8]));
			let t35 = lda_u32(t34, t24);
			t25 = bsl_r(t24, t35, t25);
		}
		{
			let t36 = splat(((0i32) as u32));
			t25 = bsl_r(t26, t36, t25);
		}
		x11 = t25;
		let t37 = splat(((0i32) as u32));
		let t38 = cne_r(x11, t37);
		let mut t39 = [Z; 8];
		let t40 = mvn_r(t38);
		{
			let t41 = splat(1u32);
			t39 = bsl_r(t38, t41, t39);
		}
		{
			let t42 = [Z; 8];
			t39 = bsl_r(t40, t42, t39);
		}
		let t43 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), t39, x4, x5, arg8);
		let t44 = iota(0u32);
		x12_0 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t44, 8);
		x12_4 = ld_u32((t43.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
		let mut t46 = [Z; 8];
		let t47 = mvn_r(t45);
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			let t49 = [Z; 8];
			t46 = bsl_r(t47, t49, t46);
		}
		let t50 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), t46, x4, x5, arg8);
		x13_0 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t44, 8);
		x13_4 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t44, 8);
		let t51 = cne_r(x11, t37);
		if any(&t51) {
			x14 = add_r(x7, x12_0);
			x15 = add_r(x8, x13_0);
			let t52 = ix_on(t51, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 64);
			let t54 = ix_on(t51, t0);
			let t55 = ld_u64(x1b as *const u8, t54, 64);
			let t56 = ix_on(t51, t0);
			let t57 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t56, 64);
			let t58 = ix_on(t51, t0);
			let t59 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t58, 64);
			let t60 = splat(12u32);
			let t61 = i2f55bcabb67d7702(l, lid0, t51, t55, t60, t57, t59);
			let t62 = mul_r(t3, x10);
			let t63 = add_r(t61, t62);
			let t64: [uint32x4_t; 8] = lo(t63);
			let t65 = add64(t53, cat_w(t64, [Z; 8]));
			x16 = lda_u32(t65, t51);
			let t66 = ix_on(t51, t0);
			let t67 = ld_u64(x1b as *const u8, t66, 64);
			let t68 = ix_on(t51, t0);
			let t69 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t68, 64);
			let t70 = mul_r(t3, x14);
			let t71 = add_r(t69, t70);
			let t72: [uint32x4_t; 8] = lo(t71);
			let t73 = add64(t67, cat_w(t72, [Z; 8]));
			sta_u32(t73, t51, x16);
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
			let mut t75 = [Z; 8];
			let t76 = and_r(t51, t74);
			let t77 = bic_r(t51, t74);
			{
				let t78 = splat(1u32);
				t75 = bsl_r(t76, t78, t75);
			}
			{
				let t79 = splat(4294967295u32);
				t75 = bsl_r(t77, t79, t75);
			}
			let t80 = ix_on(t51, t0);
			let t81 = ld_u64(x1b as *const u8, t80, 64);
			let t82 = ix_on(t51, t0);
			let t83 = ld_u32((x1b).wrapping_add((40u64) as usize) as *const u8, t82, 64);
			let t84 = mul_r(t3, x14);
			let t85 = add_r(t83, t84);
			let t86: [uint32x4_t; 8] = lo(t85);
			let t87 = add64(t81, cat_w(t86, [Z; 8]));
			sta_u32(t87, t51, t75);
			let t88 = ix_on(t51, t0);
			let t89 = ld_u64(x1b as *const u8, t88, 64);
			let t90 = ix_on(t51, t0);
			let t91 = ld_u32((x1b).wrapping_add((48u64) as usize) as *const u8, t90, 64);
			let t92 = mul_r(t3, x14);
			let t93 = add_r(t91, t92);
			let t94: [uint32x4_t; 8] = lo(t93);
			let t95 = add64(t89, cat_w(t94, [Z; 8]));
			sta_u32(t95, t51, x15);
			let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t37[r])));
			let t97 = and_r(t51, t96);
			if any(&t97) {
				x17 = 0u32;
				x18 = i9225d9aea2f3d601(l, lid0, t97, x0b, x0i);
				let mut t98 = t97;
				loop {
					// Lanes part: each its own rounds.
					let t99 = splat(x17);
					let t100 = clt_r(t99, x18);
					t98 = and_r(t98, t100);
					if !(any(&t98)) { break; }
					let t101 = i21aa605487e56a14(l, lid0, t98, x2);
					let t102 = splat(x17);
					let t103 = ic48c5e11a7c1426e(l, lid0, t98, x0b, x0i, x16, t102);
					iaec0528b6f648116(l, lid0, t98, x2, t101, x15, x17, t103);
					let t104 = and_r(t98, live);
					let t105 = x17;
					x17 = (x17).wrapping_add(1u32);
				}
			}
		}
		x7 = add_r(x7, x12_4);
		x8 = add_r(x8, x13_4);
		x9 = (x9).wrapping_add(x5);
	}
}

/// `doc_of`.
#[inline(never)]
pub(super) unsafe fn i6610e3cb9986b1e4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [[u8; 168]; 32] {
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
	let t4 = i335cdf2d5e145d93(l, lid0, live, t3, t2);
	let t5 = add64(x1, splat64((1u64).wrapping_mul(4u64)));
	let t6 = lda_u32(t5, live);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = i335cdf2d5e145d93(l, lid0, live, t7, t6);
	let t9 = add64(x1, splat64((3u64).wrapping_mul(4u64)));
	let t10 = lda_u32(t9, live);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = i335cdf2d5e145d93(l, lid0, live, t11, t10);
	let t13 = add64(x1, splat64((4u64).wrapping_mul(4u64)));
	let t14 = lda_u32(t13, live);
	let t15 = splat64(((arg0) as usize as u64));
	let t16 = i335cdf2d5e145d93(l, lid0, live, t15, t14);
	let t17 = iefe777c103654daa(l, lid0, live, t4, x3_0, t8, x3_16, t12, t16);
	for j in 0..32 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `cache_commit_commit_inner`.
#[inline(never)]
pub(super) unsafe fn i665679ecce1e2065(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x10 = [Z; 16];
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
			let t40 = add64(arg1_w, splat64((0u64).wrapping_mul(4u64)));
			let t41: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((0u64).wrapping_mul(4u64)) as u64 as usize));
			let t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
			let t43 = splat64(((arg0) as usize as u64));
			x10 = if7427150a26a82ee(l, lid0, live, t43, t42);
			let t44 = addrs_w(x10, live);
			let t45 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
			let t46 = add64(x10, splat64(328u64));
			let t47: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((328u64) as u64 as usize));
			sta_u64(t46, live, t45);
			let t48 = add64(x10, splat64(336u64));
			let t49: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((336u64) as u64 as usize));
			let t50 = splat64(0u64);
			sta_u64(t48, live, t50);
		}
	}
}

/// `merge_place_inner`.
#[inline(never)]
pub(super) unsafe fn i6665d597694788b4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t29 = ib41b5a78b74d4aef(l, lid0, splat(u32::MAX), arg0, t27, t28, ((0i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	i660c04d3797f4d77(l, lid0, (t29.as_ptr() as *const u8), 0u32, (t35.as_ptr() as *const u8), 0u32, x17, x13, x9, x10, arg8);
}

/// `consolidate_sort_inner`.
#[inline(never)]
pub(super) unsafe fn i668c1698e7fa00c8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	let [mut x7, mut x8, mut x9, mut x11_16] = [[Z; 8]; 4];
	let [mut x12, mut x11_0] = [[Z; 16]; 2];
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
			let t50 = ix_on(live, t46);
			x11_0 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t50, 64);
			let t51 = addrs_w(x11_0, live);
			let t52 = ix_on(live, t46);
			x11_16 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(16) as *const u8, t52, 64);
			let t53 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t54: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t55 = ldj_u32(|j| (t54[j] as *const u8) as *const u8);
			let t56 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t56, t55);
			let t57 = addrs_w(x12, live);
			let t58 = ix_on(live, t46);
			let t59 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t58, 40);
			let t60 = iae34e549879ab026(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, t59, x9);
			let t61 = splat(4u32);
			let t62 = mul_r(t61, t60);
			let t63 = add_r(x11_16, t62);
			let t64: [uint32x4_t; 8] = lo(t63);
			let t65 = add64(x11_0, cat_w(t64, [Z; 8]));
			sta_u32(t65, live, x9);
		}
	}
}

/// `merge_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i66999b9e38899462(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x7_12, mut x6_36] = [[Z; 8]; 2];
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
	let t9 = ix_on(live, t3);
	x7_12 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(12) as *const u8, t9, 64);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `phase_ixoffs`.
#[inline(never)]
pub(super) unsafe fn i66cdf4765abefeca(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 8]; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((196u64) as usize) as *const u8, t1, 200);
	let t3 = splat(1u32);
	let t4 = add_r(t2, t3);
	let mut t5x = [0u32; 32];
	let mut t5y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t5x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t5y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..32 { t5x[j] = (t5x[j] as u32).checked_div(t5y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t5x.as_ptr().add(0)), vld1q_u32(t5x.as_ptr().add(4)), vld1q_u32(t5x.as_ptr().add(8)), vld1q_u32(t5x.as_ptr().add(12)), vld1q_u32(t5x.as_ptr().add(16)), vld1q_u32(t5x.as_ptr().add(20)), vld1q_u32(t5x.as_ptr().add(24)), vld1q_u32(t5x.as_ptr().add(28))];
	let t6 = ix_on(live, t0);
	let t7 = ld_u32((x2b).wrapping_add((196u64) as usize) as *const u8, t6, 200);
	let t8 = add_r(t7, t3);
	let mut t9x = [0u32; 32];
	let mut t9y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t8[r]); }
	for j in 0..32 { t9x[j] = (t9x[j] as u32).checked_rem(t9y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4)), vld1q_u32(t9x.as_ptr().add(8)), vld1q_u32(t9x.as_ptr().add(12)), vld1q_u32(t9x.as_ptr().add(16)), vld1q_u32(t9x.as_ptr().add(20)), vld1q_u32(t9x.as_ptr().add(24)), vld1q_u32(t9x.as_ptr().add(28))];
	x7 = i722b67144445c4a8(l, lid0, live, x0, x2b, x2i, x5);
	let t10 = i2d7a9816beac3e5e(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = and_r(live, t10);
	{
		live = bic_r(live, t11);
	}
	if any(&live) {
		x8 = [Z; 8];
		let t12 = ix_on(live, t0);
		x9 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t12, 200);
		let mut t13 = live;
		loop {
			let t14 = bits(&t13);
			if t14.count_ones() <= 2 {
				let mut t15 = t14;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = words8(x3);
					let mut x3_j: u32 = t16[j];
					let t17 = words8(x5);
					let mut x5_j: u32 = t17[j];
					let t18 = words8(x6);
					let mut x6_j: u32 = t18[j];
					let t19 = words8(x8);
					let mut x8_j: u32 = t19[j];
					let t20 = words8(x9);
					let mut x9_j: u32 = t20[j];
					let t21 = words8(x10);
					let mut x10_j: u32 = t21[j];
					let t22 = words8(x11);
					let mut x11_j: u32 = t22[j];
					loop {
						if !(((x8_j) < (x9_j))) { break; }
						x10_j = ((x8_j).wrapping_add(x9_j)).checked_div(2u32).unwrap_or(0);
						x11_j = (((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((x3_j).wrapping_add((4u32).wrapping_mul(((x5_j).wrapping_mul((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(188u64) as *const u32).read_unaligned())).wrapping_add(x10_j)))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(196u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = (x10_j).wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t23 = words8(x8);
					t23[j] = x8_j as u32;
					x8 = regs8(t23);
					let mut t24 = words8(x9);
					t24[j] = x9_j as u32;
					x9 = regs8(t24);
					let mut t25 = words8(x10);
					t25[j] = x10_j as u32;
					x10 = regs8(t25);
					let mut t26 = words8(x11);
					t26[j] = x11_j as u32;
					x11 = regs8(t26);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t27 = clt_r(x8, x9);
			t13 = and_r(t13, t27);
			if !(any(&t13)) { break; }
			let t28 = add_r(x8, x9);
			x10 = core::array::from_fn(|r| vshlq_u32(t28[r], vdupq_n_s32(-1)));
			let t29 = iota(x1i);
			let t30 = ix_on(t13, t29);
			let t31 = ld_u64(x1b as *const u8, t30, 40);
			let t32 = ix_on(t13, t0);
			let t33 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t32, 200);
			let t34 = mul_r(x5, t33);
			let t35 = add_r(t34, x10);
			let t36 = splat(4u32);
			let t37 = mul_r(t36, t35);
			let t38 = add_r(x3, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = add64(t31, cat_w(t39, [Z; 8]));
			x11 = lda_u32(t40, t13);
			let t41 = ix_on(t13, t29);
			let t42 = ld_u64(x1b as *const u8, t41, 40);
			let t43 = ix_on(t13, t29);
			let t44 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t43, 40);
			let t45 = splat(8u32);
			let t46 = mul_r(t45, x11);
			let t47 = add_r(t44, t46);
			let t48: [uint32x4_t; 8] = lo(t47);
			let t49 = add64(t42, cat_w(t48, [Z; 8]));
			let t50 = lda_u64(t49, t13);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = ix_on(t13, t0);
			let t53 = ld_u32((x2b).wrapping_add((196u64) as usize) as *const u8, t52, 200);
			let t54 = sub_r(t53, t3);
			let t55 = and_r(t51, t54);
			let t56 = clt_r(t55, x6);
			let t57 = and_r(t13, t56);
			{
				let t58 = add_r(x10, t3);
				x8 = bsl_r(t57, t58, x8);
			}
			let t59 = bic_r(t13, t56);
			{
				x9 = bsl_r(t59, x10, x9);
			}
		}
		let t60 = splat(32u32);
		let t61 = add_r(x7, t60);
		let t62 = i1983d2922802057f(l, lid0, live, x0, t61, 4u32);
		let t63 = splat(4u32);
		let t64 = mul_r(t63, x6);
		let t65 = add_r(t62, t64);
		let t66: [uint32x4_t; 8] = lo(t65);
		let t67 = add64(x0, cat_w(t66, [Z; 8]));
		sta_u32(t67, live, x8);
	}
}

/// `cache_reindex`.
#[inline(never)]
pub(super) unsafe fn i67b4a3493b17f59b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ic0f0cd35414bbaff(l, lid0, live, x0);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t3 = i957dd3e86c77cd55(l, lid0, live, x0);
		let t4 = splat(2u32);
		x1 = mul_r(t4, t3);
		let t5 = add64(x0, splat64(352u64));
		let t6 = lda_u64(t5, live);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = splat(384u32);
		x2 = add_r(t8, t7);
		let t9 = splat(16u32);
		let t10 = cgt_r(x1, t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		{
			t11 = bsl_r(t12, x1, t11);
		}
		{
			t11 = bsl_r(t13, t9, t11);
		}
		x1 = t11;
		let t14: [uint32x4_t; 8] = lo(x2);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = [Z; 8];
		sta_u32(t15, live, t16);
		let t17 = splat(4u32);
		let t18 = add_r(x2, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		let t21 = splat(5u32);
		sta_u32(t20, live, t21);
		x3 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x3) < (4u32))) { break; }
			let t22: [uint32x4_t; 8] = lo(x2);
			let t23 = add64(x0, cat_w(t22, [Z; 8]));
			let t24 = add64(t23, splat64(8u64));
			let t25 = add64(t24, splat64((((2u32).wrapping_mul(x3)) as u64)));
			let t26 = splat(((0u16) as u32));
			sta_u16(t25, live, t26);
			let t27 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t28 = splat(24u32);
		let t29 = add_r(x2, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x1);
		let t32 = splat(28u32);
		let t33 = add_r(x2, t32);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u32(t35, live, t16);
		x4 = 0u32;
		let mut t36 = live;
		loop {
			// Lanes part: each its own rounds.
			let t37 = splat(x4);
			let t38 = clt_r(t37, x1);
			t36 = and_r(t36, t38);
			if !(any(&t36)) { break; }
			let t39 = splat(32u32);
			let t40 = add_r(x2, t39);
			let t41 = splat((4u32).wrapping_mul(x4));
			let t42 = add_r(t40, t41);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x0, cat_w(t43, [Z; 8]));
			sta_u32(t44, t36, t16);
			let t45 = and_r(t36, live);
			let t46 = x4;
			x4 = (x4).wrapping_add(1u32);
		}
		let t47 = splat(32u32);
		let t48 = add_r(x2, t47);
		let t49 = mul_r(t17, x1);
		let t50 = add_r(t48, t49);
		let t51 = sub_r(t50, t8);
		let t52 = add64(x0, splat64(352u64));
		let t53 = cat_w(lo(t51), [Z; 8]);
		sta_u64(t52, live, t53);
		let t54 = add64(x0, splat64(360u64));
		let t55 = cat_w(lo(x2), [Z; 8]);
		sta_u64(t54, live, t55);
		let t56 = add64(x0, splat64(368u64));
		let t57 = splat64(0u64);
		sta_u64(t56, live, t57);
		x5 = t8;
		let mut t58 = live;
		loop {
			// Lanes part: each its own rounds.
			let t59 = clt_r(x5, x2);
			t58 = and_r(t58, t59);
			if !(any(&t58)) { break; }
			let t60 = add_r(x5, t17);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			let t63 = lda_u32(t62, t58);
			let t64 = cle_r(t63, t17);
			let t65: [uint32x4_t; 8] = lo(x5);
			let t66 = add64(x0, cat_w(t65, [Z; 8]));
			let t67 = lda_u32(t66, t58);
			let t68 = splat(4294967295u32);
			let t69 = cne_r(t67, t68);
			let t70 = and_r(t64, t69);
			let t71 = and_r(t58, t70);
			{
				i3cdb25f3f3ce213e(l, lid0, t71, x0, x5);
			}
			let t72 = and_r(t58, live);
			x5 = ib3908c25c50cfd4b(l, lid0, t72, x0, x5);
		}
	}
}

/// `semi_flipped`.
#[inline(never)]
pub(super) unsafe fn i6863d5ff813f5ba2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat64(((arg0) as usize as u64));
	let t3 = splat(x6);
	let t4 = iad0c74fbb21d76f3(l, lid0, live, t2, t3, x4);
	let t5 = mvn_r(t4);
	let t6 = bic_r(live, t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = splat64(((arg0) as usize as u64));
		let t9 = splat(x7);
		let t10 = iad0c74fbb21d76f3(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = and_r(live, t7);
	{
		let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		let t13 = splat64(((arg0) as usize as u64));
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = i196bcfb8995b5b01(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t17 = i0f442304e67dd2b4(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t18 = mvn_r(t17);
		let t19 = and_r(live, t18);
		let mut t20: [uint32x4_t; 8] = t18;
		if any(&t19) {
			let t21 = i87646a3b86105015(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = bic_r(live, live);
	}
	res
}

/// `names_of`.
#[inline(never)]
pub(super) unsafe fn i68a2c71d2c5b3d90(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	x2 = i93348e91ec15e7a7(l, lid0, live, x0, x1);
	let t0 = i10aa12d03c3afb1b(l, lid0, live, x0, x1);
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
	let t22 = i9cf99b077f32a36c(l, lid0, live, x0, x1, ((x3.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r]));
	let t24 = words8(t8);
	stj_u8(live, t23, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `rel_continue_far`.
#[inline(never)]
pub(super) unsafe fn i68d3929c0d4545d6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	sta_u32(t3, live, x4);
	let t4 = splat(208u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	sta_u32(t7, live, x2);
	let t8 = splat(144u32);
	let t9 = add_r(x1, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(x0, cat_w(t10, [Z; 8]));
	let t12 = cat_w(lo(x3), [Z; 8]);
	sta_u64(t11, live, t12);
	let t13 = splat(4u32);
	let t14 = add_r(x1, t13);
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = add64(x0, cat_w(t15, [Z; 8]));
	let t17 = lda_u32(t16, live);
	let t18 = splat(82u32);
	let t19 = orr_r(t17, t18);
	sta_u32(t16, live, t19);
}

