//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_ixopen`.
pub(super) unsafe fn i18aa142c8b894293(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b as *const u8, t2, 200);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !any(&t0) { break; }
		let mut t6 = [Z; 8];
		let t7 = splat(x3);
		x4 = ibec3ddd9b3b20463(l, lid0, t0, x0, x1b, x1i, t7);
		let t8 = ix_on(t0, t1);
		x5 = ld_u32(x1b.wrapping_add(4u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 200);
		let t9 = [Z; 8];
		let t10 = add_r(x4, t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = add64(x0, cat_w(t11, [Z; 8]));
		sta_u32(t12, t0, x5);
		x6 = 0u32;
		loop {
			let t13 = splat(x6);
			let t14 = clt_r(t13, x5);
			let t15 = and_r(t14, t0);
			if !any(&t15) { break; }
			let t16 = ix_on(t0, t1);
			let t17 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 200);
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(65535)));
			let t19: [uint32x4_t; 8] = lo(x4);
			let t20 = add64(x0, cat_w(t19, [Z; 8]));
			let t21 = add64(t20, splat64(8u64));
			let t22 = add64(t21, splat64(2u32.wrapping_mul(x6) as u64));
			sta_u16(t22, t0, t18);
			let t23 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t24 = splat(1u32);
		let t25 = ceq_r(x5, t24);
		let t26 = ix_on(t0, t1);
		let t27 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t26, 200);
		let t28 = splat(32u32);
		let t29 = add_r(t27, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = lda_u32(t31, t0);
		let t33 = ceq_r(t32, t24);
		let t34 = and_r(t25, t33);
		let t35 = ix_on(t0, t1);
		let t36 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t35, 200);
		let t37: [uint32x4_t; 8] = lo(t36);
		let t38 = add64(x0, cat_w(t37, [Z; 8]));
		let t39 = add64(t38, splat64(16u64));
		let t40 = lda_u16(t39, t0);
		let t41 = ix_on(t0, t1);
		let t42 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t41, 200);
		let t43 = ceq_r(t40, t42);
		let t44 = and_r(t34, t43);
		let t45 = and_r(t44, t0);
		if any(&t45) {
			let t46 = splat(4u32);
			let t47 = add_r(x4, t46);
			let t48: [uint32x4_t; 8] = lo(t47);
			let t49 = add64(x0, cat_w(t48, [Z; 8]));
			sta_u32(t49, t0, t24);
			t6 = orr_r(t6, t0);
		}
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r]));
		if any(&t50) {
			let t51 = ix_on(t0, t1);
			let t52 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t51, 200);
			let t53 = add_r(t52, t24);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, t53);
			let t56 = splat(8u32);
			x7 = i92cca15f55f027e8(l, lid0, t0, arg5, 1u32, t55, t56);
			let t57 = ix_on(t0, t1);
			let t58 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t57, 200);
			let t59 = cgt_r(t58, t24);
			let mut t60 = [Z; 8];
			let t61 = and_r(t0, t59);
			let t62 = bic_r(t0, t59);
			if any(&t61) {
				let t63 = ix_on(t61, t1);
				let t64 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t63, 200);
				t60 = bsl_r(t61, t64, t60);
			}
			{
				t60 = bsl_r(t62, t24, t60);
			}
			let t65 = mul_r(t56, t60);
			x8 = i92cca15f55f027e8(l, lid0, t0, arg5, 1u32, t65, t56);
			let t66 = splat(4294967295u32);
			let t67 = ceq_r(x7, t66);
			let t68 = ceq_r(x8, t66);
			let t69 = orr_r(t67, t68);
			let t70 = and_r(t0, t69);
			{
				live = bic_r(live, t70);
			}
			let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r]));
			if any(&t71) {
				let t72 = ix_on(t71, t1);
				let t73 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t72, 200);
				let t74 = sub_r(t73, t24);
				let t75 = splat(24u32);
				let t76 = add_r(x4, t75);
				let t77: [uint32x4_t; 8] = lo(t76);
				let t78 = add64(x0, cat_w(t77, [Z; 8]));
				let t79 = cat_w(lo(t74), [Z; 8]);
				sta_u64(t78, t71, t79);
				let t80 = add_r(x4, t28);
				let t81 = ix_on(t71, t1);
				let t82 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t81, 200);
				let t83 = add_r(t82, t24);
				ia2549c4e53cfee81(l, lid0, t71, x0, t80, x7, t83, 4u32);
				let t84 = splat(40u32);
				let t85 = add_r(x4, t84);
				let t86 = ix_on(t71, t1);
				let t87 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t86, 200);
				ia2549c4e53cfee81(l, lid0, t71, x0, t85, x8, t87, 4u32);
				let t88 = splat(48u32);
				let t89 = add_r(x4, t88);
				let t90 = ix_on(t71, t1);
				let t91 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t90, 200);
				let t92 = mul_r(t54, t91);
				let t93 = add_r(x8, t92);
				let t94 = ix_on(t71, t1);
				let t95 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t94, 200);
				ia2549c4e53cfee81(l, lid0, t71, x0, t89, t93, t95, 4u32);
			}
		}
		let t96 = and_r(t0, live);
		let t97 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i190b117db48276b6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(live, t0);
	{
		let t2 = splat(x1);
		let t3 = i79e7e9b4de7e095e(l, lid0, t1, x0, t2);
	}
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn i194ab0d987a8a6a5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = id3009ad437822de7(l, lid0, live, t0, t1);
	return res;
}

/// `merge_sketch_items_n`.
pub(super) unsafe fn i19dbf6113774fb51(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = ia595ffd59c75bb53(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs8(t18);
		} else {
			t16 = i37147ea1b8c0618a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t16, t12);
	}
	res = t12;
	return res;
}

/// `delta_group_scan`.
pub(super) unsafe fn i1a20f13f265e9e14(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [[Z; 8]; 4];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x6 = t0;
	x7 = 0u32;
	loop {
		let t1 = splat(x7);
		let t2 = clt_r(t1, x2);
		if !any(&t2) { break; }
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
		let t12 = if3c3d359972b271b(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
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
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `phase_open`.
pub(super) unsafe fn i1a4eb139973b3b21(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
	let mut x10: [[uint32x4_t; 8]; 16] = [[Z; 8]; 16];
	let mut x12 = [[0u8; 24]; 32];
	let mut x13 = [[0u8; 8]; 32];
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x14, mut x15, mut x16, mut x17_36] = [[Z; 8]; 8];
	let mut live = k;
	if !any(&live) { return; }
	x6 = i37147ea1b8c0618a(l, lid0, live, x0b, x0i);
	x7 = ie56fccb7fd9ac568(l, lid0, live, x1b, x1i);
	x8 = ib0396d47fde2d2b9(l, lid0, live, x1b, x1i);
	x9 = sub_r(x7, x8);
	x11 = 0u32;
	loop {
		let t0 = splat(x11);
		let t1 = clt_r(t0, x6);
		let t2 = and_r(t1, live);
		if !any(&t2) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64(32u32.wrapping_add(x11) as u64));
		let t7 = lda_u8(t6, live);
		let t8 = splat(1u32);
		let t9 = ceq_r(t7, t8);
		let mut t10 = [Z; 8];
		let t11 = and_r(live, t9);
		let t12 = bic_r(live, t9);
		{
			let t13 = splat(8u32);
			t10 = bsl_r(t11, t13, t10);
		}
		{
			let t14 = splat(65540u32);
			t10 = bsl_r(t12, t14, t10);
		}
		let t15 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		x10[t15] = bsl_r(live, t10, x10[t15]);
		let t16 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t18 = splat(65540u32);
	let t19 = iota(0u32);
	let t20 = words8(t19);
	stj_u32(live, t18, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t20[j] as usize * 24));
	let t21 = splat(8u32);
	let t22 = words8(t19);
	stj_u32(live, t21, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t22[j] as usize * 24));
	let t23 = splat(4u32);
	let t24 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t24[j] as usize * 24));
	let t25 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t25[j] as usize * 24));
	let t26 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 24));
	let t27 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t27[j] as usize * 24));
	let t28 = words8(live);
	for j in 0..32 { if t28[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t29 = words8(t19);
	stj_u32(live, t18, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t29[j] as usize * 8));
	let t30 = words8(t19);
	stj_u32(live, t23, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t30[j] as usize * 8));
	let t31 = iota(x0i);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t32, 40);
	let t34 = add64(t33, splat64(48u64));
	let t35 = lda_u8(t34, live);
	x14 = icd86c6f922380002(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t35, x8);
	let t36 = splat(6u32);
	let t37 = [Z; 8];
	x15 = icf3c648912ed998b(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 0u32, t36, t37, x7);
	let t38 = splat(2u32);
	x16 = i654d9d53dd8e7042(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 0u32, t38, t37, x9);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x14, t39);
	let t41 = ceq_r(x15, t39);
	let t42 = orr_r(t40, t41);
	let t43 = ceq_r(x16, t39);
	let t44 = orr_r(t42, t43);
	let t45 = and_r(live, t44);
	{
		live = bic_r(live, t45);
	}
	if any(&live) {
		let t46 = ix_on(live, t31);
		let t47 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t46, 40);
		let t48 = cne_r(t47, t39);
		let t49 = and_r(t48, live);
		if any(&t49) {
			let t50 = ix_on(live, t31);
			let t51 = ld_u64(x0b as *const u8, t50, 40);
			let t52 = ix_on(live, t31);
			let t53 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t52, 40);
			let t54 = i0b071a6115a4409a(l, lid0, live, t51, t53);
			let t55 = ix_on(live, t19);
			x17_36 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(36) as *const u8, t55, 64);
			let t56 = ix_on(live, t31);
			let t57 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 40);
			let t58 = ix_on(live, t31);
			let t59 = ld_u64(x0b as *const u8, t58, 40);
			let t60 = ix_on(live, t31);
			let t61 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t60, 40);
			let t62 = id3009ad437822de7(l, lid0, live, t59, t61);
			let t63 = add64(t62, splat64(336u64));
			let t64 = lda_u64(t63, live);
			let t65: [uint32x4_t; 8] = lo(t64);
			i0a85c9b90226e509(l, lid0, live, x2, x14, t57, t65, x17_36);
		}
		let t66 = iab5d927c3ba020ce(l, lid0, live, x0b, x0i);
		let t67 = ix_on(live, t19);
		let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
		let t69 = i93a724a8078c3112(l, lid0, live, x2, arg5, 1u32, x14, t68, 1i32 != 0);
		let t70 = mvn_r(t69);
		let t71 = bic_r(live, t70);
		let mut t72: [uint32x4_t; 8] = t70;
		if any(&t71) {
			let t73 = i93a724a8078c3112(l, lid0, t71, x2, arg5, 1u32, x15, t37, 0i32 != 0);
			let t74 = mvn_r(t73);
			t72 = bsl_r(t71, t74, t72);
		}
		let t75 = bic_r(live, t72);
		let mut t76: [uint32x4_t; 8] = t72;
		if any(&t75) {
			let t77 = i93a724a8078c3112(l, lid0, t75, x2, arg5, 1u32, x16, t37, 0i32 != 0);
			let t78 = mvn_r(t77);
			t76 = bsl_r(t75, t78, t76);
		}
		let t79 = and_r(live, t76);
		{
			live = bic_r(live, t79);
		}
		if any(&live) {
			let t80 = i938854903502705d(l, lid0, live, x2, arg5, 1u32, x14, x8);
			let t81 = mvn_r(t80);
			let t82 = bic_r(live, t81);
			let mut t83: [uint32x4_t; 8] = t81;
			if any(&t82) {
				let t84 = i938854903502705d(l, lid0, t82, x2, arg5, 1u32, x16, x9);
				let t85 = mvn_r(t84);
				t83 = bsl_r(t82, t85, t83);
			}
			let t86 = and_r(live, t83);
			{
				live = bic_r(live, t86);
			}
			if any(&live) {
				let t87 = add64(x2, splat64(320u64));
				let t88 = splat64(232u64);
				sta_u64(t87, live, t88);
				let t89 = add64(x2, splat64(328u64));
				let t90 = splat(811155788u32);
				sta_u32(t89, live, t90);
				let t91 = add64(x2, splat64(332u64));
				let t92 = splat(1u32);
				sta_u32(t91, live, t92);
				let t93 = add64(x2, splat64(336u64));
				let t94 = cat_w(lo(x14), [Z; 8]);
				sta_u64(t93, live, t94);
				let t95 = add64(x2, splat64(344u64));
				let t96 = cat_w(lo(x15), [Z; 8]);
				sta_u64(t95, live, t96);
				let t97 = add64(x2, splat64(352u64));
				let t98 = cat_w(lo(x16), [Z; 8]);
				sta_u64(t97, live, t98);
				x18 = 360u32;
				loop {
					if !(x18 < 424u32) { break; }
					let t99 = add64(x2, splat64(x18 as u64));
					sta_u32(t99, live, t37);
					x18 = x18.wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					if !(x19 < 128u32) { break; }
					let t100 = ix_on(live, t31);
					let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
					let t102 = add64(t101, splat64(x19 as u64));
					let t103 = lda_u32(t102, live);
					let t104 = add64(x2, splat64(424u32.wrapping_add(x19) as u64));
					sta_u32(t104, live, t103);
					x19 = x19.wrapping_add(4u32);
				}
				let t105 = iota(x3i);
				let t106 = ix_on(live, t105);
				let t107 = ld_u32(x3b.wrapping_add(32u64 as usize) as *const u8, t106, 40);
				let t108 = cat_w(lo(t107), [Z; 8]);
				let t109 = i2391b22ff4aeb2f9(l, lid0, live, arg5, x4, t108);
			}
		}
	}
}

/// `layer_get`.
pub(super) unsafe fn i1ba408776a89d226(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(56u64));
	let t1 = lda_u64(t0, live);
	ib92b121bf453a12e(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i24ece5afc9166e0f(l, lid0, live, t2, x1, x2);
	return res;
}

/// `sk_rho`.
pub(super) unsafe fn i1ba9de602804e957(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> u32 {
	let mut x2: u32 = 0;
	let mut x1 = [Z; 16];
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = orr_r(t0, splat64(128u64));
	x2 = 0u32;
	loop {
		let t1 = and_r(x1, splat64(9223372036854775808u64));
		let t2 = eq64(t1, splat64(0u64));
		let t3 = and_r(t2, live);
		if !any(&t3) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `consolidate_count_inner`.
pub(super) unsafe fn i1bc29e05a3c53dc1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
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
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(arg0 as usize as u64);
	let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = id3009ad437822de7(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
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
			let t43 = splat(0i32 as u32);
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(0i32 as u32);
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
		let t49 = ie19aa9177d8b4751(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = x18.wrapping_add(t49);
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
		let t54 = ie19aa9177d8b4751(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = x19.wrapping_add(t54);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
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

/// `docs_of_docs_of_items_n`.
#[inline]
pub(super) unsafe fn i1be100a12c925e85(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i1ce79e881f28d068(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = ib133475e4fc69744(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `consolidate_digests_items_inner`.
pub(super) unsafe fn i1d0a7de6b2a7a0ff(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i8d2ff15f0d52b70f(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `item_digest`.
pub(super) unsafe fn i1d19e0e03f38c63f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i37147ea1b8c0618a(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = i8b71e643293adeae(l, lid0, t0, x0b, x0i, x1, t3);
		let t5 = splat64(0u64);
		let t6 = iac6e7531e691d6ee(l, lid0, t0, t5, 0u64, x2, t4);
		x2 = bsl_w(t0, t6, x2);
		let t7 = and_r(t0, live);
		let t8 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t9 = splat64(0u64);
	let t10 = splat64(24301u64);
	res = iac6e7531e691d6ee(l, lid0, live, t9, 0u64, x2, t10);
	return res;
}

/// `rr_number`.
pub(super) unsafe fn i1d55093ed2d2d3bb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(x0b as usize as u64), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i5a83a96efe612c39(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = bic_r(live, t9);
	}
	if any(&live) {
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = add64(splat64(x0b as usize as u64), t13);
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = i06523a4850bdb9dd(l, lid0, live, t15, x1);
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
		let t26 = splat(45i32 as u32);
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
		let t36 = splat(43i32 as u32);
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
			let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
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
				let t51 = clt_r(x4, x3_12);
				t50 = and_r(t50, t51);
				if !any(&t50) { break; }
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
					let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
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
				(*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t77, (*(core::ptr::addr_of_mut!(*x2) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t81 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t81, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `k0_item`.
pub(super) unsafe fn i1d5591cf99f847c1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: [uint32x4_t; 8], x4: &mut [[uint32x4_t; 16]; 25], x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = id3009ad437822de7(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i194ab0d987a8a6a5(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i17587a25461bf575(l, lid0, live, x7);
	let t7 = i59c243a4c5a3bb09(l, lid0, live, x9);
	let t8 = iead9292dbfbad927(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = mul_r(t9, t8);
	let t11 = add_r(t7, t10);
	let t12 = splat(2u32);
	let t13 = mul_r(t12, x3);
	let t14 = [Z; 8];
	let t15 = add_r(t13, t14);
	let t16 = splat(4u32);
	let t17 = mul_r(t16, t15);
	let t18 = add_r(t11, t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(x6, cat_w(t19, [Z; 8]));
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t22 = i2b30bb6bb5f1f5fe(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t23 = iota(0u32);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t24, 168);
	(*x4)[0] = bsl_w(live, t25, (*x4)[0]);
	let t26 = ix_on(live, t23);
	let t27 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t26, 168);
	(*x4)[1] = bsl_w(live, t27, (*x4)[1]);
	let t28 = ix_on(live, t23);
	let t29 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 168);
	(*x4)[2] = bsl_w(live, t29, (*x4)[2]);
	let t30 = ix_on(live, t23);
	let t31 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(24) as *const u8, t30, 168);
	(*x4)[3] = bsl_w(live, t31, (*x4)[3]);
	let t32 = ix_on(live, t23);
	let t33 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(32) as *const u8, t32, 168);
	(*x4)[4] = bsl_w(live, t33, (*x4)[4]);
	let t34 = ix_on(live, t23);
	let t35 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(40) as *const u8, t34, 168);
	(*x4)[5] = bsl_w(live, t35, (*x4)[5]);
	let t36 = ix_on(live, t23);
	let t37 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(48) as *const u8, t36, 168);
	(*x4)[6] = bsl_w(live, t37, (*x4)[6]);
	let t38 = ix_on(live, t23);
	let t39 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(56) as *const u8, t38, 168);
	(*x4)[7] = bsl_w(live, t39, (*x4)[7]);
	let t40 = ix_on(live, t23);
	let t41 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(64) as *const u8, t40, 168);
	(*x4)[8] = bsl_w(live, t41, (*x4)[8]);
	let t42 = ix_on(live, t23);
	let t43 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(72) as *const u8, t42, 168);
	(*x4)[9] = bsl_w(live, t43, (*x4)[9]);
	let t44 = ix_on(live, t23);
	let t45 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(80) as *const u8, t44, 168);
	(*x4)[10] = bsl_w(live, t45, (*x4)[10]);
	let t46 = ix_on(live, t23);
	let t47 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(88) as *const u8, t46, 168);
	(*x4)[11] = bsl_w(live, t47, (*x4)[11]);
	let t48 = ix_on(live, t23);
	let t49 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(96) as *const u8, t48, 168);
	(*x4)[12] = bsl_w(live, t49, (*x4)[12]);
	let t50 = ix_on(live, t23);
	let t51 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(104) as *const u8, t50, 168);
	(*x4)[13] = bsl_w(live, t51, (*x4)[13]);
	let t52 = ix_on(live, t23);
	let t53 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(112) as *const u8, t52, 168);
	(*x4)[14] = bsl_w(live, t53, (*x4)[14]);
	let t54 = ix_on(live, t23);
	let t55 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(120) as *const u8, t54, 168);
	(*x4)[15] = bsl_w(live, t55, (*x4)[15]);
	let t56 = ix_on(live, t23);
	let t57 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(128) as *const u8, t56, 168);
	(*x4)[16] = bsl_w(live, t57, (*x4)[16]);
	let t58 = ix_on(live, t23);
	let t59 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(136) as *const u8, t58, 168);
	(*x4)[17] = bsl_w(live, t59, (*x4)[17]);
	let t60 = ix_on(live, t23);
	let t61 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(144) as *const u8, t60, 168);
	(*x4)[18] = bsl_w(live, t61, (*x4)[18]);
	let t62 = ix_on(live, t23);
	let t63 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(152) as *const u8, t62, 168);
	(*x4)[19] = bsl_w(live, t63, (*x4)[19]);
	let t64 = ix_on(live, t23);
	let t65 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(160) as *const u8, t64, 168);
	(*x4)[20] = bsl_w(live, t65, (*x4)[20]);
	let t66 = i4fc29d2e99919a6a(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [[uint32x4_t; 8]; 1]))[0]);
	(*x4)[21] = bsl_w(live, t66, (*x4)[21]);
	let t67 = add64(x6, splat64(384u64));
	let t68: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t69 = ldj_u32(|j| (t68[j] as *const u8) as *const u8);
	let t70 = cat_w(lo(t69), [Z; 8]);
	(*x4)[22] = bsl_w(live, t70, (*x4)[22]);
	let t71 = add64(x6, splat64(388u64));
	let t72: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t73 = ldj_u32(|j| (t72[j] as *const u8) as *const u8);
	let t74 = cat_w(lo(t73), [Z; 8]);
	(*x4)[23] = bsl_w(live, t74, (*x4)[23]);
	let t75 = add64(x6, splat64(392u64));
	let t76: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = cat_w(lo(t77), [Z; 8]);
	(*x4)[24] = bsl_w(live, t78, (*x4)[24]);
	let t79 = i59c243a4c5a3bb09(l, lid0, live, x9);
	let t80 = iead9292dbfbad927(l, lid0, live, x6, x9);
	let t81 = mul_r(t9, t80);
	let t82 = add_r(t79, t81);
	let t83 = mul_r(t12, x3);
	let t84 = splat(1u32);
	let t85 = add_r(t83, t84);
	let t86 = mul_r(t16, t85);
	let t87 = add_r(t82, t86);
	let t88: [uint32x4_t; 8] = lo(t87);
	let t89 = add64(x6, cat_w(t88, [Z; 8]));
	res = lda_u32(t89, live);
	return res;
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn i1d8641d95e0ed4d1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		x4 = idb31b86ab5e4d384(l, lid0, live, x0, x1, x3);
		let t5 = and_r(lo(x4), t4);
		let t6 = eq64(cat_w(t5, [Z; 8]), splat64(0u64));
		let t7 = and_r(live, t6);
		{
			let t8 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t7, t8, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t9 = shr64(x4, 2u64 as u32);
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
						let t22: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t23 = splat(t22 as u32);
						let t24 = splat((t22 >> 32) as u32);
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

/// `ukl_stc_window`.
pub(super) unsafe fn i1d9c2e922cd5a70c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16], x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = add64(x0, x1);
	let t2 = splat(7u32);
	let t3 = and_r(lo(t1), t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	x4 = sub64(t0, cat_w(t4, [Z; 8]));
	let t5 = addrs_w(x4, live);
	let t6 = add64(x0, x1);
	let t7 = and_r(lo(t6), t2);
	let t8 = splat(8u32);
	x5 = mul_r(t7, t8);
	x6 = icf6c2ef9342757d1(l, lid0, live, x3);
	x2 = and_r(x2, splat64(x6));
	let t9 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(x5);
	let t11 = shlv64(splat64(x6), t10);
	let t12 = mvn_r(t11);
	let t13 = and_r(t9, t12);
	let t14: [uint32x4_t; 8] = lo(x5);
	let t15 = shlv64(x2, t14);
	let t16 = orr_r(t13, t15);
	sta_u64(x4, live, t16);
	let t17 = [Z; 8];
	let t18 = cne_r(x5, t17);
	let t19 = splat(x3);
	let t20 = add_r(x5, t19);
	let t21 = splat(64u32);
	let t22 = cgt_r(t20, t21);
	let t23 = and_r(t18, t22);
	let t24 = and_r(live, t23);
	{
		x7 = sub_r(t21, x5);
		let t25 = add64(x4, splat64(1u64.wrapping_mul(8u64)));
		let t26: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t27 = ldj_u64(|j| (t26[j] as *const u8) as *const u8);
		let t28: [uint32x4_t; 8] = lo(x7);
		let t29 = shrv64(splat64(x6), t28);
		let t30 = mvn_r(t29);
		let t31 = and_r(t27, t30);
		let t32: [uint32x4_t; 8] = lo(x7);
		let t33 = shrv64(x2, t32);
		let t34 = orr_r(t31, t33);
		let t35 = add64(x4, splat64(1u64.wrapping_mul(8u64)));
		let t36: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t35, t24, t34);
	}
}

/// `order_passes_items_inner`.
pub(super) unsafe fn i1daf6c1e2329b8e2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ie220999b638a3a8b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rr_string`.
pub(super) unsafe fn i1db7d810e33f4299(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [[Z; 8]; 4];
	let [mut x3_0, mut x4_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i76e60c8dc53ad20f(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i5a83a96efe612c39(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = sub_r(x3_12, x3_8);
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = orr_r(t8, t11);
	let t13: [uint32x4_t; 8] = lo(x3_8);
	let t14 = add64(x3_0, cat_w(t13, [Z; 8]));
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = orr_r(t12, t17);
	let t19 = splat(1u32);
	let t20 = sub_r(x3_12, t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = add64(x3_0, cat_w(t21, [Z; 8]));
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = orr_r(t18, t24);
	let t26 = and_r(live, t25);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = bic_r(live, t26);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = [Z; 8];
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = add_r(x3_8, t19);
		x4_12 = sub_r(x3_12, t19);
		x4_16 = 1i32 != 0;
		let t31 = iota(x2i);
		let t32 = words8(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words8(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words8(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words8(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(x4_17 as u32);
		let t38 = words8(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words8(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words8(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 32];
		let t44 = words16(x4_0);
		let t45 = words8(x4_8);
		let t46 = words8(x4_12);
		for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[32 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = ib0de14a1d33581d2(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t47, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_ranks_begin`.
pub(super) unsafe fn i1e1c18e6c6bcae73(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		let t0 = add64(x0, splat64(51536u64));
		let t1 = add64(t0, splat64((x1 as u64).wrapping_mul(4u64)));
		let t2 = [Z; 8];
		sta_u32(t1, live, t2);
		let t3 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i1e74a478dc854853(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = if30d67b226376580(l, lid0, live, x0, x1, x2);
	let t1 = if51009644a07d42b(l, lid0, live, x0, t0);
	res = i63d433cc4eac0e79(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `phase_ranges`.
pub(super) unsafe fn i1e7806a7109bae46(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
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
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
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
		let t11 = iota(x2i);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = add64(splat64(x2b.wrapping_add(12u64 as usize) as usize as u64), t14);
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t19 = cat_w(t17, t18);
		let t20 = add64(t16, t19);
		let t21 = lda_u32(t20, t1);
		let t22 = cge_r(x5, t21);
		t1 = and_r(t1, t22);
		if !any(&t1) { break; }
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = add64(splat64(x2b.wrapping_add(12u64 as usize) as usize as u64), t25);
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t30 = cat_w(t28, t29);
		let t31 = add64(t27, t30);
		let t32 = lda_u32(t31, t1);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t35);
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
		let t48 = add64(splat64(x2b.wrapping_add(12u64 as usize) as usize as u64), t47);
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
	let t61 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t60);
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
	let t65 = cat_w(t63, t64);
	let t66 = add64(t62, t65);
	let t67 = lda_u32(t66, live);
	let t68 = mul_r(x5, t67);
	x6 = add_r(x6, t68);
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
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
				let mut x7_j: i64 = ((t74[32 + j] as u64) << 32 | t74[j] as u64) as i64;
				let t75 = words16(x8);
				let mut x8_j: i64 = ((t75[32 + j] as u64) << 32 | t75[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t76 = words16(x10);
				let mut x10_j: i64 = ((t76[32 + j] as u64) << 32 | t76[j] as u64) as i64;
				let t77 = words16(x11);
				let mut x11_j: i64 = ((t77[32 + j] as u64) << 32 | t77[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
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
					x9_j = x9_j.wrapping_add(1u32);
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
		let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t87);
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t92 = cat_w(t90, t91);
		let t93 = add64(t89, t92);
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96 = clt_r(t95, t94);
		t69 = and_r(t69, t96);
		if !any(&t69) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 40);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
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
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 40);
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
		x9 = x9.wrapping_add(1u32);
	}
	let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
	let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = add64(splat64(x2b as usize as u64), t133);
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
	let t138 = cat_w(t136, t137);
	let t139 = add64(t135, t138);
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142 = add_r(t140, t141);
	x12 = i6772e0ee8726ad63(l, lid0, live, x0, t142, 8u32);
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

/// `semi_key`.
pub(super) unsafe fn i1ea0ee35c340f8df(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = 1i32 != 0;
	let t1 = i73c725b4b9d339a1(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = and_r(live, t1);
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i73c725b4b9d339a1(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = [Z; 8];
		let t7 = and_r(live, t5);
		let t8 = bic_r(live, t5);
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = bic_r(live, live);
	}
	res
}

/// `rows_init`.
pub(super) unsafe fn i1eb7a56182d5a2fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: &mut [[uint32x4_t; 8]; 16], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = and_r((*x3)[t3], t4);
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = add_r(x2, t6);
		let t8 = [Z; 8];
		let t9 = add_r(t7, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*x3)[t12], t13);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = add_r(x2, t20);
		let t22 = splat(4u32);
		let t23 = add_r(t21, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(x0, cat_w(t24, [Z; 8]));
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = add_r(x1, t27);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = add64(x0, cat_w(t29, [Z; 8]));
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = add_r(x1, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(x0, cat_w(t34, [Z; 8]));
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = add_r(x1, t36);
	ia2549c4e53cfee81(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `row_is`.
pub(super) unsafe fn i1f1abb2ef6df4a76(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x4 = 0u32;
	x5 = i37147ea1b8c0618a(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = and_r(t0, t2);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = i0d8f27951cfc1642(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i8b71e643293adeae(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8 = and_r(t0, t7);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = bic_r(live, t8);
		}
		let t10 = and_r(t0, live);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i1f1f51dc612740e1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ibfcc4d2f3eaba7c2(l, lid0, live, x0, x1, x2);
	res = i45f565faf3672ad2(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `merge_pscan_items_inner`.
pub(super) unsafe fn i205b84ffcec80c4d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i0fa8121eb741566b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rel_own`.
#[inline]
pub(super) unsafe fn i209277399621c1e0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = i3de61d6a9bb5afa4(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `named_blocks_named_blocks_inner`.
pub(super) unsafe fn i20a0e24293781121(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [[Z; 8]; 13];
	let [mut x16, mut x17] = [[Z; 16]; 2];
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
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i3aa3db96d2048988(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x18 = x15_0 as u32;
	x19 = t0;
	x20 = t0;
	x21 = 0u32;
	x22 = i5e026348d6f7ab1b(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..32 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t22 = iota(0u32);
		let t23 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 12));
		let t24 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t24[j] as usize * 12));
		let t25 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 12));
		x25 = t0;
		let t26 = iota(x23);
		let t27 = splat(x22);
		let t28 = clt_r(t26, t27);
		let mut t29: [uint32x4_t; 8] = t28;
		if any(&t28) {
			let t30 = splat64(arg0 as usize as u64);
			let t31 = splat(x18);
			let t32 = ic766acad52c9249a(l, lid0, t28, t30, t31, t26);
			t29 = bsl_r(t28, t32, t29);
		}
		x26 = t29;
		if any(&x26) {
			let mut t33 = [0u8; 40];
			(t33.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t33.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t33.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t33.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t33.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t33.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t33.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t33.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t33.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t34 = i910774aefa2a42a3(l, lid0, x26, arg0, t33.as_ptr(), t26, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = bsl_r(x26, t34, x25);
		}
		let t35 = splat(1u32);
		let t36 = and_r(x25, t35);
		let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))));
		let t38 = and_r(t37, t35);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32))));
		let t41 = and_r(t40, t35);
		x27 = add_r(t39, t41);
		let t42 = splat(3u32);
		let t43 = and_r(x25, t42);
		let t44 = cne_r(t43, t42);
		x28 = and_r(x26, t44);
		let t45 = if3c3d359972b271b(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t22, 8);
		x29_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(x28);
		{
			t46 = bsl_r(x28, t35, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t48 = if3c3d359972b271b(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x30_0 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t22, 8);
		x30_4 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		x31 = 0u32;
		x32 = t0;
		loop {
			if !(x31 < 3u32) { break; }
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((x31 & 31) as i32))));
			let t50 = and_r(t49, t35);
			let t51 = cne_r(t50, t0);
			if any(&t51) {
				let t52 = add_r(x19, x29_0);
				let t53 = x32;
				x32 = sub_r(x32, t51);
				let t54 = add_r(t52, t53);
				let t55 = ix_on(t51, t22);
				let t56 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t55, 12);
				let t57 = cat_w(lo(t56), [Z; 8]);
				i05a361ffd1de3e45(l, lid0, t51, x16, t54, t57);
			}
			let t58 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t59 = add_r(x20, x30_0);
			let t60 = splat64(arg0 as usize as u64);
			let t61 = splat(x18);
			let t62 = splat(x15_20);
			let t63 = i2e3aab8968491d91(l, lid0, x28, t60, t61, t26, t62);
			i05a361ffd1de3e45(l, lid0, x28, x17, t59, t63);
		}
		x19 = add_r(x19, x29_4);
		x20 = add_r(x20, x30_4);
		x21 = x21.wrapping_add(x10);
	}
	i9d37f44b9858e842(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		let t64 = iota(x9);
		let t65 = cne_r(t64, t0);
		let t66 = and_r(live, t65);
		{
			live = bic_r(live, t66);
		}
		if any(&live) {
			let t67 = ie83c87d5f73a3933(l, lid0, live, x16, x19);
			let t68 = ie83c87d5f73a3933(l, lid0, live, x17, x20);
		}
	}
}

/// `layer_kills`.
pub(super) unsafe fn i20b27c32a16b7371(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = id40ccba59a3915ab(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = i1078e0cef239de12(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i24ece5afc9166e0f(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i24ece5afc9166e0f(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !any(&t17) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			i274c481408e68746(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i24ece5afc9166e0f(l, lid0, t17, t23, x8, t24);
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
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i24ece5afc9166e0f(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_next`.
pub(super) unsafe fn i21023db6043adcdf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x2 = lda_u32(t3, live);
	let t4 = splat(28u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	x3 = lda_u32(t7, live);
	let t8 = splat(32u32);
	let t9 = add_r(x1, t8);
	let t10 = splat(4u32);
	let t11 = mul_r(t10, x2);
	let t12 = splat(7u32);
	let t13 = add_r(t11, t12);
	let t14 = splat(!7u32);
	let t15 = and_r(t13, t14);
	let t16 = add_r(t9, t15);
	let t17 = splat(8u32);
	let t18 = mul_r(t17, x3);
	res = add_r(t16, t18);
	return res;
}

/// `text_len`.
pub(super) unsafe fn i22cdd596ffa09e7e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = [Z; 8];
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = if4df3b10355e4e81(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = and_r(t5, t7);
		t3 = and_r(t3, t8);
		if !any(&t3) { break; }
		let t9 = add_r(x4, x3);
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `merge_pscan_inner`.
pub(super) unsafe fn i22d85bc58bf518a4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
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
	let t16 = i964d78b74afbd34f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = id3009ad437822de7(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = if603fa5a2cbdef92(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = id3009ad437822de7(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = id3009ad437822de7(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = iab5d927c3ba020ce(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = ib0396d47fde2d2b9(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = if446697f461d4b94(l, lid0, splat(u32::MAX), t28, t29, t33);
	i8f2a724ff48d2cd5(l, lid0, t22.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	ib92441d69bd926be(l, lid0, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i2325e05cfa4047cc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i00149b313a90e6ca(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `merge_rowsout_items_inner`.
pub(super) unsafe fn i23327d9311705112(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ied9e93a19c28e202(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `reach`.
pub(super) unsafe fn i2391b22ff4aeb2f9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = and_r(live, t0);
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = bic_r(live, t1);
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = [Z; 8];
		let t5 = and_r(live, t3);
		let t6 = bic_r(live, t3);
		{
			let t7 = splat(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: [uint32x4_t; 8] = lo(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = i7b32a62d965d1f0f(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_put`.
pub(super) unsafe fn i240b7065c10228f7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = and_r(t7, t6);
	let t9 = and_r(live, t8);
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			let t11 = i5572dcf4bf884464(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = and_r(t10, t13);
			if !any(&t10) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 136);
			let t18 = add64(x2, splat64((x3 as u64).wrapping_mul(8u64)));
			let t19 = lda_u64(t18, t10);
			i9e124a2980d8d3e6(l, lid0, t10, t15, t17, x3, t19);
			let t20 = and_r(t10, live);
			let t21 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t22 = ix_on(t9, t0);
		let t23 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t22, 136);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t24, 136);
		let t26 = ix_on(t9, t0);
		let t27 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t26, 136);
		i9cf9a95a46b6e22b(l, lid0, t9, t23, t25, t27);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = t29;
		let t31 = splat(1u32);
		let t32 = add_r(t29, t31);
		let t33 = words8(t0);
		stj_u32(t9, t32, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t33[j] as usize * 136));
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t34, 136);
	let t36 = t35;
	let t37 = splat(1u32);
	let t38 = add_r(t35, t37);
	let t39 = words8(t0);
	stj_u32(live, t38, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t39[j] as usize * 136));
}

/// `rr_sym_at`.
pub(super) unsafe fn i2443bb40ad9ace9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t7 = splat(!7u32);
	let t8 = and_r(t6, t7);
	let t9 = splat(488u32);
	let t10 = add_r(t9, t8);
	let t11 = splat(8u32);
	let t12 = mul_r(t11, x1);
	let t13 = add_r(t10, t12);
	res = cat_w(lo(t13), [Z; 8]);
	return res;
}

/// `k0_term`.
pub(super) unsafe fn i24b1100de01962dd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i68e6939da381c09b(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		loop {
			let t3 = words8(t2);
			for j in 0..32 { if t3[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t4 = iota(0u32);
			let t5 = words8(t4);
			stj_u64(t2, (*x0)[21], |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 24));
			let t6 = cat_w(lo(x2), [Z; 8]);
			let t7 = words8(t4);
			stj_u64(t2, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 24));
			let t8 = ic0967718bb04cf66(l, lid0, t2, &mut (*x0), x2);
			let t9 = words8(t4);
			stj_u64(t2, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t9[j] as usize * 24));
			let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(24)));
			let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(24)));
			let t12 = cat_w(lo(t10), lo(t11));
			let t13 = add64(splat64((x6.as_mut_ptr() as *const u8) as usize as u64), t12);
			let t14 = cat_w(lo(t13), hi(t13));
			i240b7065c10228f7(l, lid0, t2, x1b, x1i, 3u32, t14);
			if !(0i32 != 0) { break; }
		}
	}
	let t15 = bic_r(live, t1);
	if any(&t15) {
		let t16 = splat(46u32);
		let t17 = ceq_r(x4, t16);
		let t18 = and_r(t15, t17);
		if any(&t18) {
			let t19 = ie7e159e3d6d1440a(l, lid0, t18, &mut (*x0), x2);
			let t20 = [Z; 8];
			let t21 = ceq_r(t19, t20);
			let t22 = and_r(t18, t21);
			if any(&t22) {
				let mut t23 = t22;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t23, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t23, t20, res);
					live = bic_r(live, t23);
					t23 = and_r(t23, live);
					if any(&t23) {
						let t24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t23 = and_r(t23, t24);
					}
					if !any(&t23) { break; }
				}
			}
			let t25 = and_r(t18, live);
			if any(&t25) {
				loop {
					let t26 = words8(t25);
					for j in 0..32 { if t26[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t27 = iota(0u32);
					let t28 = words8(t27);
					stj_u64(t25, (*x0)[21], |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t28[j] as usize * 24));
					let t29 = cat_w(lo(x2), [Z; 8]);
					let t30 = words8(t27);
					stj_u64(t25, t29, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t30[j] as usize * 24));
					let t31 = ie7e159e3d6d1440a(l, lid0, t25, &mut (*x0), x2);
					let t32 = cat_w(lo(t31), [Z; 8]);
					let t33 = words8(t27);
					stj_u64(t25, t32, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t33[j] as usize * 24));
					let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t27[r], vdupq_n_u32(24)));
					let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t27[r], vdupq_n_u32(24)));
					let t36 = cat_w(lo(t34), lo(t35));
					let t37 = add64(splat64((x7.as_mut_ptr() as *const u8) as usize as u64), t36);
					let t38 = cat_w(lo(t37), hi(t37));
					i240b7065c10228f7(l, lid0, t25, x1b, x1i, 4u32, t38);
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t39 = bic_r(t15, t17);
		if any(&t39) {
			let t40 = splat(44u32);
			let t41 = ceq_r(x4, t40);
			let t42 = and_r(t39, t41);
			if any(&t42) {
				let t43 = i914e9eaac224753b(l, lid0, t42, &mut (*x0), x2, &mut x5);
				let t44 = mvn_r(t43);
				let t45 = and_r(t42, t44);
				if any(&t45) {
					let mut t46 = t45;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t46, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t47 = splat(1u32);
						res = bsl_r(t46, t47, res);
						live = bic_r(live, t46);
						t46 = and_r(t46, live);
						if any(&t46) {
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t46 = and_r(t46, t48);
						}
						if !any(&t46) { break; }
					}
				}
				let t49 = and_r(t42, live);
				if any(&t49) {
					loop {
						let t50 = words8(t49);
						for j in 0..32 { if t50[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t51 = iota(0u32);
						let t52 = words8(t51);
						stj_u64(t49, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 24));
						let t53 = cat_w(lo(x2), [Z; 8]);
						let t54 = words8(t51);
						stj_u64(t49, t53, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t54[j] as usize * 24));
						let t55 = words8(t51);
						stj_u64(t49, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t55[j] as usize * 24));
						let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t51[r], vdupq_n_u32(24)));
						let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t51[r], vdupq_n_u32(24)));
						let t58 = cat_w(lo(t56), lo(t57));
						let t59 = add64(splat64((x8.as_mut_ptr() as *const u8) as usize as u64), t58);
						let t60 = cat_w(lo(t59), hi(t59));
						i240b7065c10228f7(l, lid0, t49, x1b, x1i, 5u32, t60);
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t61 = bic_r(t39, t41);
			if any(&t61) {
				let t62 = splat(43u32);
				let t63 = ceq_r(x4, t62);
				let t64 = and_r(t61, t63);
				if any(&t64) {
					loop {
						let t65 = words8(t64);
						for j in 0..32 { if t65[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t66 = iota(0u32);
						let t67 = words8(t66);
						stj_u64(t64, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t67[j] as usize * 16));
						let t68 = cat_w(lo(x2), [Z; 8]);
						let t69 = words8(t66);
						stj_u64(t64, t68, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t69[j] as usize * 16));
						let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t66[r]));
						let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t66[r]));
						let t72 = cat_w(t70, t71);
						let t73 = add64(splat64((x9.as_mut_ptr() as *const u8) as usize as u64), t72);
						let t74 = cat_w(lo(t73), hi(t73));
						i240b7065c10228f7(l, lid0, t64, x1b, x1i, 6u32, t74);
						if !(0i32 != 0) { break; }
					}
				}
				let t75 = bic_r(t61, t63);
				if any(&t75) {
					let mut t76 = t75;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t76, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t77 = splat(2u32);
						res = bsl_r(t76, t77, res);
						live = bic_r(live, t76);
						t76 = and_r(t76, live);
						if any(&t76) {
							let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t76 = and_r(t76, t78);
						}
						if !any(&t76) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t79 = splat(4294967295u32);
		res = bsl_r(live, t79, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i24ece5afc9166e0f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i6c4b24d61d9b5840(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `ord_a0`.
pub(super) unsafe fn i24fca516fd738b9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i3fd62be77bda75f4(l, lid0, live, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32)));
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i253ec0d9542faa85(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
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
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words8(x4);
					t16[j] = x4_j as u32;
					x4 = regs8(t16);
				}
				break;
			}
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21 = cne_r(t19, t20);
			let t22 = and_r(t17, t21);
			t10 = and_r(t10, t22);
			if !any(&t10) { break; }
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
		let t31 = splat64(a1 as usize as u64);
		let t32 = i46b576eda9621f87(l, lid0, t30, t31, x2, t0, 4u32);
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
		let t36 = splat64(a1 as usize as u64);
		x6 = i44c78a2b52efb36c(l, lid0, live, t36, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
			let t51 = splat(92i32 as u32);
			let t52 = ceq_r(t50, t51);
			let t53 = and_r(t48, t52);
			let t54 = add_r(x5, t45);
			let t55 = ix_on(live, t54);
			let t56 = ld_u8(a1 as *const u8, t55, 1);
			let t57 = splat(117i32 as u32);
			let t58 = ceq_r(t56, t57);
			let t59 = and_r(t53, t58);
			let t60 = and_r(live, t59);
			if any(&t60) {
				let t61 = splat(2u32);
				let t62 = add_r(x5, t61);
				x7 = i46b576eda9621f87(l, lid0, t60, t36, t62, t0, 4u32);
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
							let t76 = i44c78a2b52efb36c(l, lid0, splat(u32::MAX), t36, t74, t75);
							t72[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t68 = regs8(t72);
					} else {
						t68 = i44c78a2b52efb36c(l, lid0, t66, t36, t67, x7);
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
					(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t81, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t82 = sub_r(x6, t40);
					let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t82[r], vdupq_n_s32((10u32 & 31) as i32)));
					let t84 = splat(65536u32);
					let t85 = add_r(t84, t83);
					let t86 = sub_r(x8, t42);
					let t87 = add_r(t85, t86);
					res = bsl_r(t81, t87, res);
					live = bic_r(live, t81);
				}
			}
			if any(&live) {
				let t88 = ib44fb10c6030d74e(l, lid0, live, x6);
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

/// `k0_pass_count_items_n`.
pub(super) unsafe fn i255277e0789ba802(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = id3009ad437822de7(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i194ab0d987a8a6a5(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = id3009ad437822de7(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i17587a25461bf575(l, lid0, live, x7);
	res = iead9292dbfbad927(l, lid0, live, x6, x9);
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
pub(super) unsafe fn i257d207bfa38f315(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = words8(x0);
	let t1 = splat(x1 & 31u32);
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some((j ^ t2[j] as usize) & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs8(t3);
	return res;
}

/// `merge_sort_items_n`.
pub(super) unsafe fn i25e316a0af2f77f5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
	res = if3a2125d3980dbcb(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn i26fdd32d1b28d816(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = shr64(x0, 1u64 as u32);
	let t1 = splat(1u32);
	let t2 = and_r(lo(x0), t1);
	let t3 = sub64(splat64(0u64), cat_w(t2, [Z; 8]));
	res = eor_r(t0, t3);
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i274c481408e68746(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = i79e7e9b4de7e095e(l, lid0, live, x0, t2);
	}
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i27737839abb40460(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i458ea745e9da6033(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idbca84e620c455c9(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	return res;
}

