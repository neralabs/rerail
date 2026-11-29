//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_open`.
#[inline(never)]
pub(super) unsafe fn icb113f1e5a3cbc44(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
	let mut x10: [[uint32x4_t; 8]; 16] = [[Z; 8]; 16];
	let mut x12 = [[0u8; 24]; 32];
	let mut x13 = [[0u8; 8]; 32];
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x14, mut x15, mut x16, mut x17_36] = [[Z; 8]; 8];
	let mut live = k;
	if !any(&live) { return; }
	x6 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	x7 = i8f5c2dc3a8947b95(l, lid0, live, x1b, x1i);
	x8 = i700a268a2eaa4296(l, lid0, live, x1b, x1i);
	x9 = sub_r(x7, x8);
	x11 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x11);
		let t1 = clt_r(t0, x6);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64((((32u32).wrapping_add(x11)) as u64)));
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
		let t15 = ((((x11) as u64)).wrapping_mul(4u64)) as usize / 4;
		x10[t15] = bsl_r(live, t10, x10[t15]);
		let t16 = x11;
		x11 = (x11).wrapping_add(1u32);
	}
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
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
	for j in 0..32 { if t28[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t29 = words8(t19);
	stj_u32(live, t18, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t29[j] as usize * 8));
	let t30 = words8(t19);
	stj_u32(live, t23, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t30[j] as usize * 8));
	let t31 = iota(x0i);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t32, 40);
	let t34 = add64(t33, splat64(48u64));
	let t35 = lda_u8(t34, live);
	x14 = i0c19827b7354471c(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t35, x8);
	let t36 = splat(6u32);
	let t37 = [Z; 8];
	x15 = i5697a6233616afa8(l, lid0, live, x2, arg5, 1u32, (x12.as_mut_ptr() as *const u8), 0u32, t36, t37, x7);
	let t38 = splat(2u32);
	x16 = i3a7ad2401083f005(l, lid0, live, x2, arg5, 1u32, (x13.as_mut_ptr() as *const u8), 0u32, t38, t37, x9);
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
		let t47 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t46, 40);
		let t48 = cne_r(t47, t39);
		let t49 = and_r(t48, live);
		if any(&t49) {
			let t50 = ix_on(live, t31);
			let t51 = ld_u64(x0b as *const u8, t50, 40);
			let t52 = ix_on(live, t31);
			let t53 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t52, 40);
			let t54 = if8422deec4cd9356(l, lid0, live, t51, t53);
			let t55 = ix_on(live, t19);
			x17_36 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(36) as *const u8, t55, 64);
			let t56 = ix_on(live, t31);
			let t57 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t56, 40);
			let t58 = ix_on(live, t31);
			let t59 = ld_u64(x0b as *const u8, t58, 40);
			let t60 = ix_on(live, t31);
			let t61 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t60, 40);
			let t62 = i335cdf2d5e145d93(l, lid0, live, t59, t61);
			let t63 = add64(t62, splat64(336u64));
			let t64 = lda_u64(t63, live);
			let t65: [uint32x4_t; 8] = lo(t64);
			i68d3929c0d4545d6(l, lid0, live, x2, x14, t57, t65, x17_36);
		}
		let t66 = ia870210322eed996(l, lid0, live, x0b, x0i);
		let t67 = ix_on(live, t19);
		let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
		let t69 = i4b44299efdebbdbf(l, lid0, live, x2, arg5, 1u32, x14, t68, ((1i32) != 0));
		let t70 = mvn_r(t69);
		let t71 = bic_r(live, t70);
		let mut t72: [uint32x4_t; 8] = t70;
		if any(&t71) {
			let t73 = i4b44299efdebbdbf(l, lid0, t71, x2, arg5, 1u32, x15, t37, ((0i32) != 0));
			let t74 = mvn_r(t73);
			t72 = bsl_r(t71, t74, t72);
		}
		let t75 = bic_r(live, t72);
		let mut t76: [uint32x4_t; 8] = t72;
		if any(&t75) {
			let t77 = i4b44299efdebbdbf(l, lid0, t75, x2, arg5, 1u32, x16, t37, ((0i32) != 0));
			let t78 = mvn_r(t77);
			t76 = bsl_r(t75, t78, t76);
		}
		let t79 = and_r(live, t76);
		{
			live = bic_r(live, t79);
		}
		if any(&live) {
			let t80 = i1534d545a4e03154(l, lid0, live, x2, arg5, 1u32, x14, x8);
			let t81 = mvn_r(t80);
			let t82 = bic_r(live, t81);
			let mut t83: [uint32x4_t; 8] = t81;
			if any(&t82) {
				let t84 = i1534d545a4e03154(l, lid0, t82, x2, arg5, 1u32, x16, x9);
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
					// Rounds of one condition: every lane goes on.
					if !(((x18) < (424u32))) { break; }
					let t99 = add64(x2, splat64(((x18) as u64)));
					sta_u32(t99, live, t37);
					x18 = (x18).wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x19) < (128u32))) { break; }
					let t100 = ix_on(live, t31);
					let t101 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t100, 40);
					let t102 = add64(t101, splat64(((x19) as u64)));
					let t103 = lda_u32(t102, live);
					let t104 = add64(x2, splat64((((424u32).wrapping_add(x19)) as u64)));
					sta_u32(t104, live, t103);
					x19 = (x19).wrapping_add(4u32);
				}
				let t105 = iota(x3i);
				let t106 = ix_on(live, t105);
				let t107 = ld_u32((x3b).wrapping_add((32u64) as usize) as *const u8, t106, 40);
				let t108 = cat_w(lo(t107), [Z; 8]);
				let t109 = i877373b799177294(l, lid0, live, arg5, x4, t108);
			}
		}
	}
}

/// `merge_xpasses_more`.
#[inline(never)]
pub(super) unsafe fn icd1ad1738d40bd19(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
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
	let t12 = and_r(t11, live);
	if any(&t12) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i8f5c2dc3a8947b95(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let t16 = splat(24u32);
	x9 = i1841cd4003c69111(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = ia870210322eed996(l, lid0, live, (t0.as_ptr() as *const u8), 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i700a268a2eaa4296(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let t23 = mul_r(t21, t22);
	let t24 = splat(32u32);
	x10 = i1841cd4003c69111(l, lid0, live, t18, t24, t23);
	res = orr_r(x9, x10);
	return res;
}

/// `k0_doc`.
#[inline(never)]
pub(super) unsafe fn icdd31180e52d8fa3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = i335cdf2d5e145d93(l, lid0, live, t11, t10);
	let t13 = mul_r(t0, x3);
	let t14 = splat(4u32);
	let t15 = add_r(t13, t14);
	let t16 = mul_r(t0, t15);
	let t17 = add_r(t5, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x1, cat_w(t18, [Z; 8]));
	let t20 = lda_u64(t19, live);
	let t21 = mul_r(t0, x3);
	let t22 = splat(2u32);
	let t23 = add_r(t21, t22);
	let t24 = mul_r(t0, t23);
	let t25 = add_r(t5, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(x1, cat_w(t26, [Z; 8]));
	let t28 = lda_u64(t27, live);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = i335cdf2d5e145d93(l, lid0, live, t30, t29);
	let t32 = mul_r(t0, x3);
	let t33 = splat(6u32);
	let t34 = add_r(t32, t33);
	let t35 = mul_r(t0, t34);
	let t36 = add_r(t5, t35);
	let t37: [uint32x4_t; 8] = lo(t36);
	let t38 = add64(x1, cat_w(t37, [Z; 8]));
	let t39 = lda_u64(t38, live);
	let t40 = mul_r(t0, x3);
	let t41 = splat(3u32);
	let t42 = add_r(t40, t41);
	let t43 = mul_r(t0, t42);
	let t44 = add_r(t5, t43);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46 = add64(x1, cat_w(t45, [Z; 8]));
	let t47 = lda_u64(t46, live);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat64(((arg0) as usize as u64));
	let t50 = i335cdf2d5e145d93(l, lid0, live, t49, t48);
	let t51 = iefe777c103654daa(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_rowsout_inner`.
#[inline(never)]
pub(super) unsafe fn ice2034a33afd4ea4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			i571d2f52b5c0385d(l, lid0, t34, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
			if62a1c9e4de1f72d(l, lid0, t34, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
		}
		let t35 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = mul_r(t37, t38);
		let t40 = clt_r(x9, t39);
		let t41 = and_r(live, t40);
		if any(&t41) {
			let t42 = i1f937ad230ade49f(l, lid0, t41, (t10.as_ptr() as *const u8), 0u32, x12);
			i6e2e13906b1565ac(l, lid0, t41, x12, (t31.as_ptr() as *const u8), 0u32, (t42.as_ptr() as *const u8), 0u32, x9);
		}
	}
}

/// `semi_row`.
#[inline(never)]
pub(super) unsafe fn ice875158efe0195e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg2: *const u8, x2: bool, x3: [uint32x4_t; 8], x4: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
	x8 = i22c230e4ab4b950c(l, lid0, live, t2, t3, x3);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat(x5_4);
	x9 = i22c230e4ab4b950c(l, lid0, live, t4, t5, x3);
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
			let t14 = i4ac94ae4f513be3b(l, lid0, t8, t11, t12, x3, t13);
			let t15 = ic23667914f2358ea(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), t14);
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
				let t31 = i4ac94ae4f513be3b(l, lid0, t25, t28, t29, x3, t30);
				let t32 = ic23667914f2358ea(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), t31);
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
				x10 = i4ac94ae4f513be3b(l, lid0, live, t46, t47, x3, t48);
				x11 = ic23667914f2358ea(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), x10);
				x12 = ic23667914f2358ea(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), x10);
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

/// `merge_seal_items_n`.
#[inline(always)]
pub(super) unsafe fn icec580bc440f8f86(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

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

/// `merge_places_items_inner`.
#[inline(never)]
pub(super) unsafe fn icfa3e1b335c2aa2b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i904b047ac611557b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `consolidate_seal_inner`.
#[inline(never)]
pub(super) unsafe fn icfd718a7a2103775(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t21 = i1a6450ccb336631b(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t22 = mvn_r(t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			i4b28e1ec67e4c135(l, lid0, t23, (t10.as_ptr() as *const u8), 0u32, x12);
		}
		let t24 = splat64(((arg0) as usize as u64));
		let t25 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t26 = if7427150a26a82ee(l, lid0, live, t24, t25);
		i0eb4801678fe63be(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x12, t26);
	}
}

/// `consolidate_sort_items_inner`.
#[inline(never)]
pub(super) unsafe fn id027e0331bc5638e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i4dc29a5f74f93367(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_pass_stmts_inner`.
#[inline(never)]
pub(super) unsafe fn id08c491a60f343ed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t23 = i3ca098e3b64bf091(l, lid0, splat(u32::MAX), x18);
	let t24 = cgt_r(x19, t0);
	let mut t25 = [Z; 8];
	let t26 = mvn_r(t24);
	{
		t25 = bsl_r(t24, x19, t25);
	}
	{
		let t27 = splat(1u32);
		t25 = bsl_r(t26, t27, t25);
	}
	let t28 = splat(40u32);
	let t29 = mul_r(t28, t25);
	let t30 = add_r(t23, t29);
	let t31 = cat_w(lo(t30), [Z; 8]);
	let t32 = i47f73af11e5c728b(l, lid0, splat(u32::MAX), arg5, 2u32, t31);
	if !(t32) {
		return;
	}
	x20 = t0;
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t33 = splat(x21);
		let t34 = clt_r(t33, x13);
		if !(any(&t34)) { break; }
		let t35 = add64(x15, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x21))) as u64)));
		let t36: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x21))) as u64)) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		x20 = add_r(x20, t37);
		let t38 = x21;
		x21 = (x21).wrapping_add(1u32);
	}
	let t39 = icdd31180e52d8fa3(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x23 = i98000ec6418ffc60(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x24 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t40 = splat(x24);
		let t41 = clt_r(t40, x23);
		if !(any(&t41)) { break; }
		x25 = x9.wrapping_add(x24);
		let t42 = iota(x25);
		let t43 = clt_r(t42, x23);
		let mut t44: [uint32x4_t; 8] = t43;
		if any(&t43) {
			let t45 = iota(0u32);
			let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(168)));
			let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(168)));
			let t48 = cat_w(lo(t46), lo(t47));
			let t49 = add64(splat64((((t39.as_ptr() as *const u8)) as usize as u64)), t48);
			let t50 = cat_w(lo(t49), hi(t49));
			let t51 = ifdf6f5c18983262b(l, lid0, t43, t50, t42);
			t44 = bsl_r(t43, t51, t44);
		}
		x26 = t44;
		let mut t52 = [Z; 8];
		let t53 = mvn_r(x26);
		{
			let t54 = splat(1u32);
			t52 = bsl_r(x26, t54, t52);
		}
		{
			t52 = bsl_r(t53, t0, t52);
		}
		let t55 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t52, x9, x10, arg8);
		let t56 = iota(0u32);
		x27_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x27_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		{
			let t57 = i3ca098e3b64bf091(l, lid0, x26, x18);
			let t58 = i394eac75ede6698c(l, lid0, x26, x15, x18);
			let t59 = splat(32u32);
			let t60 = mul_r(t59, t58);
			let t61 = add_r(t57, t60);
			let t62 = add_r(x20, x27_0);
			let t63 = splat(2u32);
			let t64 = mul_r(t63, t62);
			let t65 = add_r(t64, t0);
			let t66 = splat(4u32);
			let t67 = mul_r(t66, t65);
			let t68 = add_r(t61, t67);
			let t69: [uint32x4_t; 8] = lo(t68);
			let t70 = add64(x15, cat_w(t69, [Z; 8]));
			sta_u32(t70, x26, x13);
			let t71 = i3ca098e3b64bf091(l, lid0, x26, x18);
			let t72 = i394eac75ede6698c(l, lid0, x26, x15, x18);
			let t73 = mul_r(t59, t72);
			let t74 = add_r(t71, t73);
			let t75 = add_r(x20, x27_0);
			let t76 = mul_r(t63, t75);
			let t77 = splat(1u32);
			let t78 = add_r(t76, t77);
			let t79 = mul_r(t66, t78);
			let t80 = add_r(t74, t79);
			let t81: [uint32x4_t; 8] = lo(t80);
			let t82 = add64(x15, cat_w(t81, [Z; 8]));
			sta_u32(t82, x26, t42);
		}
		x20 = add_r(x20, x27_4);
		x24 = (x24).wrapping_add(x10);
	}
}

/// `order_open_inner`.
#[inline(never)]
pub(super) unsafe fn id09aad6079582121(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 128]; 32];
	let mut x8: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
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
		let t10 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
		let t11 = words8(live);
		for j in 0..32 { if t11[j] != 0 { core::ptr::copy(((t10.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 128); } }
		let t12 = splat64(((arg0) as usize as u64));
		let t13 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t12, t13);
		let t14 = addrs_w(x11, live);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *const u8, t16, 128);
		let t18 = ix_on(live, t15);
		let t19 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t18, 128);
		let t20 = splat(4u32);
		let t21 = mul_r(t20, t19);
		let t22 = add_r(t17, t21);
		let t23 = i161a2983fb23b35a(l, lid0, live, x11);
		let t24 = add_r(t22, t23);
		let t25 = cat_w(lo(t24), [Z; 8]);
		let t26 = i877373b799177294(l, lid0, live, arg5, 1u32, t25);
		let t27 = mvn_r(t26);
		let t28 = and_r(live, t27);
		{
			live = bic_r(live, t28);
		}
		if any(&live) {
			i67b4a3493b17f59b(l, lid0, live, x11);
			let t29 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
			let t30 = words8(live);
			for j in 0..32 { if t30[j] != 0 { core::ptr::copy(((t29.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 128); } }
			let t31 = ix_on(live, t15);
			let t32 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *const u8, t31, 128);
			let t33 = ix_on(live, t15);
			let t34 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t33, 128);
			let t35: [uint32x4_t; 8] = lo(t34);
			let t36 = add64(x11, cat_w(t35, [Z; 8]));
			sta_u32(t36, live, t32);
			let t37 = ix_on(live, t15);
			let t38 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *const u8, t37, 128);
			let t39 = ix_on(live, t15);
			let t40 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t39, 128);
			let t41 = add_r(t40, t20);
			let t42: [uint32x4_t; 8] = lo(t41);
			let t43 = add64(x11, cat_w(t42, [Z; 8]));
			sta_u32(t43, live, t38);
			x12 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x12) < (4u32))) { break; }
				let t44 = ix_on(live, t15);
				let t45 = ld_u32((((x10.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x12) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t44, 128);
				let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(65535)));
				let t47 = ix_on(live, t15);
				let t48 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t47, 128);
				let t49: [uint32x4_t; 8] = lo(t48);
				let t50 = add64(x11, cat_w(t49, [Z; 8]));
				let t51 = add64(t50, splat64(8u64));
				let t52 = add64(t51, splat64((((2u32).wrapping_mul(x12)) as u64)));
				sta_u16(t52, live, t46);
				let t53 = x12;
				x12 = (x12).wrapping_add(1u32);
			}
			let t54 = ix_on(live, t15);
			let t55 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t54, 128);
			let t56 = ix_on(live, t15);
			let t57 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t56, 128);
			let t58 = splat(24u32);
			let t59 = add_r(t57, t58);
			let t60: [uint32x4_t; 8] = lo(t59);
			let t61 = add64(x11, cat_w(t60, [Z; 8]));
			sta_u32(t61, live, t55);
			let t62 = ix_on(live, t15);
			let t63 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t62, 128);
			let t64 = ix_on(live, t15);
			let t65 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t64, 128);
			let t66 = splat(28u32);
			let t67 = add_r(t65, t66);
			let t68: [uint32x4_t; 8] = lo(t67);
			let t69 = add64(x11, cat_w(t68, [Z; 8]));
			sta_u32(t69, live, t63);
			let t70 = ix_on(live, t15);
			let t71 = ld_u32(((x10.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t70, 128);
			ifb4a740fdafe1cce(l, lid0, live, x11, t71);
		}
	}
}

/// `probe_next`.
#[inline(never)]
pub(super) unsafe fn id09c552fb8163599(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let mut t2 = [Z; 8];
		let mut t3 = t0;
		loop {
			// Lanes part: each its own rounds.
			let t4 = add64(x0, splat64(104u64));
			let t5 = lda_u32(t4, t3);
			let t6 = add64(x0, splat64(108u64));
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = and_r(t3, t8);
			if !(any(&t3)) { break; }
			let mut t9 = [Z; 8];
			let t10 = add64(x0, splat64(96u64));
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t3, t13);
			let t16 = bic_r(t3, t13);
			if any(&t15) {
				let t17 = add64(x0, splat64(8u64));
				let t18 = lda_u64(t17, t15);
				let t19 = add64(x0, splat64(100u64));
				let t20 = lda_u32(t19, t15);
				let t21 = add64(x0, splat64(104u64));
				let t22 = lda_u32(t21, t15);
				let t23: [uint32x4_t; 8];
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words16(t18);
					let t26 = words8(t20);
					let t27 = words8(t22);
					let mut t28 = [0u32; 32];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((((t25[32 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8)) as usize as u64));
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = ide8276048e29f591(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = ide8276048e29f591(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = add64(x0, splat64(104u64));
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = add64(x0, splat64(104u64));
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = add_r(t37, t12);
			sta_u32(t36, t3, t39);
			let t40 = add64(x0, splat64(8u64));
			let t41 = add64(t40, splat64(32u64));
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = add64(x0, splat64(8u64));
			let t45 = add64(t44, splat64(36u64));
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = orr_r(t43, t47);
			let t49 = and_r(t3, t48);
			if any(&t49) {
				t9 = orr_r(t9, t49);
			}
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r]));
			if any(&t50) {
				let t51 = add64(x0, splat64(8u64));
				let t52 = add64(x0, splat64(92u64));
				let t53 = lda_u32(t52, t50);
				let t54 = i609caf6cff9e0261(l, lid0, t50, t51, x1, t53);
				let t55 = add64(x0, splat64(72u64));
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = and_r(t50, t57);
				if any(&t58) {
					let t59 = add64(x0, splat64(96u64));
					let t60 = lda_u32(t59, t58);
					let t61 = [Z; 8];
					let t62 = ceq_r(t60, t61);
					let t63 = and_r(t58, t62);
					{
						let t64 = add64(x0, splat64(108u64));
						let t65 = lda_u32(t64, t63);
						let t66 = add64(x0, splat64(104u64));
						sta_u32(t66, t63, t65);
					}
					t9 = orr_r(t9, t58);
				}
				let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r]));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = add64(x0, splat64(80u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((80u64) as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = add64(x0, splat64(84u64));
					let t74: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((84u64) as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = add64(x0, splat64(8u64));
					let t77: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((8u64) as u64 as usize));
					let t78 = i36aa0656d6eb15f5(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = and_r(t67, t78);
					{
						res = bsl_r(t79, x1, res);
						live = bic_r(live, t79);
					}
				}
			}
			t3 = and_r(t3, live);
		}
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
		if any(&t80) {
			let t81 = add64(x0, splat64(88u64));
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = and_r(t80, t84);
			{
				res = bsl_r(t85, t83, res);
				live = bic_r(live, t85);
			}
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r]));
			if any(&t86) {
				let t87 = add64(x0, splat64(88u64));
				let t88 = lda_u32(t87, t86);
				i56e3238fecf6bda1(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `sk_ranks_made`.
#[inline(never)]
pub(super) unsafe fn id24d18b079c6d29a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (256u32))) { break; }
		let t0 = splat(x1);
		let t1 = if91d9224c05a077a(l, lid0, live, x0, t0);
		let t2 = add64(x0, splat64(80u64));
		let t3 = add64(t2, splat64(((x1) as u64)));
		let t4 = splat(((t1) as u32));
		sta_u8(t3, live, t4);
		let t5 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t6 = add64(x0, splat64(8u64));
	let t7 = splat64(3u64);
	sta_u64(t6, live, t7);
	let t8 = add64(x0, splat64(16u64));
	let t9 = splat64(18446744073709551615u64);
	sta_u64(t8, live, t9);
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn id38939754e396169(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 128);
	if06e3cdc13152cc3(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 128);
	res = i4eb437be4f5090a7(l, lid0, live, t4, x1, x2);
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

/// `sk_decode_in`.
#[inline(never)]
pub(super) unsafe fn id3b9531b952dcf11(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: bool) -> [uint32x4_t; 8] {
	let mut x5 = [[0u8; 24]; 32];
	let mut x16 = [[0u8; 24]; 32];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u64 = 0;
	let mut x17: u64 = 0;
	let mut x19: u64 = 0;
	let mut x22: u64 = 0;
	let mut x6 = [Z; 8];
	let [mut x9, mut x12, mut x14, mut x15, mut x18, mut x20, mut x21, mut x23] = [[Z; 16]; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u64(live, x1, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words8(t1);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t3[j] as usize * 24));
	let t4 = words8(t1);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t4[j] as usize * 24));
	let t5 = splat(if ((1i32) != 0) { 1 } else { 0 });
	let t6 = words8(t1);
	stj_u8(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t6[j] as usize * 24));
	let t7 = iec0402a1514b7152(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	let t8 = splat(1u32);
	let t9 = cne_r(t7, t8);
	let t10 = and_r(t9, live);
	if any(&t10) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	x6 = iec0402a1514b7152(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	i0ae8706c63335b20(l, lid0, live, x0);
	let t11 = ie8a067fcd916e5eb(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	sta_u64(x0, live, t11);
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (256u32))) { break; }
		let t12 = iec0402a1514b7152(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
		let t13 = add64(x0, splat64(80u64));
		let t14 = add64(t13, splat64(((x7) as u64)));
		sta_u8(t14, live, t12);
		let t15 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (256u32))) { break; }
		let t16 = ie8a067fcd916e5eb(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
		let t17 = i0b52df5d6d80b4e2(l, lid0, live, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(x0, splat64(336u64));
		let t20 = add64(t19, splat64((((x8) as u64)).wrapping_mul(4u64)));
		sta_u32(t20, live, t18);
		let t21 = x8;
		x8 = (x8).wrapping_add(1u32);
	}
	x9 = ie8a067fcd916e5eb(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
	let t22 = ix_on(live, t1);
	let t23 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t22, 24);
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t23[r]));
	let t25 = and_r(t24, live);
	if any(&t25) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	let t26 = [Z; 8];
	let t27 = ceq_r(x6, t26);
	let t28 = and_r(t27, live);
	if any(&t28) {
		let t29 = lt64(splat64(64u64), x9);
		let t30 = and_r(t29, live);
		if any(&t30) {
			res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			return res;
		}
		x10 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t31 = lt64(splat64(((x10) as u64)), x9);
			let t32 = and_r(t31, live);
			if !(any(&t32)) { break; }
			let t33 = ie8a067fcd916e5eb(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t34 = i0b52df5d6d80b4e2(l, lid0, live, t33);
			let t35 = add64(x0, splat64(1360u64));
			let t36 = add64(t35, splat64((((x10) as u64)).wrapping_mul(16u64)));
			let t37 = add64(t36, splat64((0u64).wrapping_mul(8u64)));
			sta_u64(t37, live, t34);
			let t38 = ie8a067fcd916e5eb(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t39 = add64(x0, splat64(1360u64));
			let t40 = add64(t39, splat64((((x10) as u64)).wrapping_mul(16u64)));
			let t41 = add64(t40, splat64((1u64).wrapping_mul(8u64)));
			sta_u64(t41, live, t38);
			let t42 = add64(x0, splat64(16u64));
			let t43 = splat64((((x10).wrapping_add(1u32)) as u64));
			sta_u64(t42, live, t43);
			let t44 = x10;
			x10 = (x10).wrapping_add(1u32);
		}
	} else {
		let t45 = ceq_r(x6, t8);
		let t46 = and_r(t45, live);
		if any(&t46) {
			let t47 = ie8a067fcd916e5eb(l, lid0, live, (x5.as_mut_ptr() as *const u8), 0u32);
			let t48 = i0b52df5d6d80b4e2(l, lid0, live, t47);
			let t49 = add64(x0, splat64(24u64));
			sta_u64(t49, live, t48);
			if !(x4) {
				x11 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x11) < (4096u32))) { break; }
					let t50 = add64(x0, splat64(2384u64));
					let t51 = add64(t50, splat64((((x11) as u64)).wrapping_mul(4u64)));
					sta_u32(t51, live, t26);
					let t52 = x11;
					x11 = (x11).wrapping_add(1u32);
				}
			}
			let t53 = add64(x0, splat64(40u64));
			let t54 = splat64(0u64);
			sta_u64(t53, live, t54);
			let t55 = add64(x0, splat64(32u64));
			sta_u64(t55, live, t54);
			x12 = t54;
			x13 = 0u64;
			let mut t56 = live;
			loop {
				// Lanes part: each its own rounds.
				let t57 = lt64(splat64(x13), x9);
				t56 = and_r(t56, t57);
				if !(any(&t56)) { break; }
				x14 = ie8a067fcd916e5eb(l, lid0, t56, (x5.as_mut_ptr() as *const u8), 0u32);
				x12 = add64(x12, x14);
				let t58 = eq64(x14, splat64(0u64));
				let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x13) > (0u64)) { u32::MAX } else { 0 }), t58[r]));
				let t60 = ge64(x12, splat64(4096u64));
				let t61 = orr_r(t59, t60);
				let t62 = and_r(t61, t56);
				if any(&t62) {
					let t63 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t56, t63, res);
					live = bic_r(live, t56);
				}
				let t64 = and_r(t56, live);
				if any(&t64) {
					x15 = ie8a067fcd916e5eb(l, lid0, t56, (x5.as_mut_ptr() as *const u8), 0u32);
					let t65: [uint32x4_t; 8] = lo(x15);
					let t66 = add64(x0, splat64(2384u64));
					let t67 = mul64(x12, splat64(4u64));
					let t68 = add64(t66, t67);
					sta_u32(t68, t56, t65);
					let t69 = add64(x0, splat64(32u64));
					let t70 = lda_u64(t69, t56);
					let t71 = t70;
					let t72 = add64(t70, splat64(1u64));
					sta_u64(t69, t56, t72);
					let t73 = add64(x0, splat64(40u64));
					let t74 = lda_u64(t73, t56);
					let t75 = mul64(x15, x15);
					let t76 = add64(t74, t75);
					sta_u64(t73, t56, t76);
				}
				let t77 = and_r(t56, live);
				let t78 = x13;
				x13 = (x13).wrapping_add(1u64);
				t56 = and_r(t56, live);
			}
			if any(&live) {
				let t79 = add64(x0, splat64(8u64));
				let t80 = splat64(1u64);
				sta_u64(t79, live, t80);
				let t81 = add64(x0, splat64(16u64));
				let t82 = splat64(18446744073709551615u64);
				sta_u64(t81, live, t82);
			}
		} else {
			let t83 = splat(2u32);
			let t84 = ceq_r(x6, t83);
			let t85 = and_r(t84, live);
			if any(&t85) {
				let t86 = words8(live);
				for j in 0..32 { if t86[j] != 0 { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t87 = live;
				loop {
					// Lanes part: each its own rounds.
					let t88 = lt64(splat64(x17), x9);
					t87 = and_r(t87, t88);
					if !(any(&t87)) { break; }
					x18 = ie8a067fcd916e5eb(l, lid0, t87, (x5.as_mut_ptr() as *const u8), 0u32);
					let t89 = ie8a067fcd916e5eb(l, lid0, t87, (x5.as_mut_ptr() as *const u8), 0u32);
					let t90 = i7f54ce1435ba8d27(l, lid0, t87, x18);
					let t91 = mvn_r(t90);
					let t92 = and_r(t91, t87);
					if any(&t92) {
						let t93 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						res = bsl_r(t87, t93, res);
						live = bic_r(live, t87);
					}
					let t94 = and_r(t87, live);
					let t95 = x17;
					x17 = (x17).wrapping_add(1u64);
					t87 = and_r(t87, live);
				}
				if any(&live) {
					let t96 = lt64(splat64(1024u64), x9);
					let t97 = ix_on(live, t1);
					let t98 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t97, 24);
					let t99: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t98[r]));
					let t100 = orr_r(t96, t99);
					let t101 = and_r(t100, live);
					if any(&t101) {
						let t102 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						res = bsl_r(live, t102, res);
						return res;
					}
					ibf92febd3aae6df2(l, lid0, live, x0);
					x19 = 0u64;
					loop {
						// Rounds of one condition: every lane goes on.
						let t103 = lt64(splat64(x19), x9);
						let t104 = and_r(t103, live);
						if !(any(&t104)) { break; }
						x20 = ie8a067fcd916e5eb(l, lid0, live, (x16.as_mut_ptr() as *const u8), 0u32);
						let t105 = ie8a067fcd916e5eb(l, lid0, live, (x16.as_mut_ptr() as *const u8), 0u32);
						i7eaaba2fde60dbe7(l, lid0, live, x0, x20, t105);
						let t106 = x19;
						x19 = (x19).wrapping_add(1u64);
					}
				}
			} else {
				let t107 = splat(3u32);
				let t108 = ceq_r(x6, t107);
				let t109 = and_r(t108, live);
				if any(&t109) {
					if !(x4) {
						i98021750544c2fd9(l, lid0, live, x0);
					}
					x21 = splat64(0u64);
					x22 = 0u64;
					let mut t110 = live;
					loop {
						// Lanes part: each its own rounds.
						let t111 = lt64(splat64(x22), x9);
						t110 = and_r(t110, t111);
						if !(any(&t110)) { break; }
						x23 = ie8a067fcd916e5eb(l, lid0, t110, (x5.as_mut_ptr() as *const u8), 0u32);
						x21 = add64(x21, x23);
						let t112 = eq64(x23, splat64(0u64));
						let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x22) > (0u64)) { u32::MAX } else { 0 }), t112[r]));
						let t114 = ge64(x21, splat64(8192u64));
						let t115 = orr_r(t113, t114);
						let t116 = and_r(t115, t110);
						if any(&t116) {
							let t117 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							res = bsl_r(t110, t117, res);
							live = bic_r(live, t110);
						}
						let t118 = and_r(t110, live);
						if any(&t118) {
							let t119 = ie8a067fcd916e5eb(l, lid0, t110, (x5.as_mut_ptr() as *const u8), 0u32);
							let t120: [uint32x4_t; 8] = lo(t119);
							let t121 = add64(x0, splat64(51536u64));
							let t122 = mul64(x21, splat64(4u64));
							let t123 = add64(t121, t122);
							sta_u32(t123, t110, t120);
						}
						let t124 = and_r(t110, live);
						let t125 = x22;
						x22 = (x22).wrapping_add(1u64);
						t110 = and_r(t110, live);
					}
					if any(&live) {
						let t126 = add64(x0, splat64(8u64));
						let t127 = splat64(3u64);
						sta_u64(t126, live, t127);
						let t128 = add64(x0, splat64(16u64));
						let t129 = splat64(18446744073709551615u64);
						sta_u64(t128, live, t129);
					}
				} else {
					let t130 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(live, t130, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t131 = ix_on(live, t1);
		let t132 = ld_u8(((x5.as_mut_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t131, 24);
		let t133 = ix_on(live, t1);
		let t134 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t133, 24);
		let t135 = ceq_r(t134, x3);
		let t136 = tst_r(t132, t132);
		let t137 = and_r(t136, t135);
		res = bsl_r(live, t137, res);
		return res;
	}
	res
}

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn id3fea57fd1465787(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	x9 = i54f647d33e7c55bc(l, lid0, live, x0, x8, x7, x5);
	res = x9;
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

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn id6691f50f3c4da7c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		x4 = ieec962272e514981(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = i6521578ba54439a8(l, lid0, t5, x0, x5);
			let t8 = i7c69af41fb5e0fff(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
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

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn id672da3831c92995(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i3056c6ef8c8113d6(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 64);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i4eb437be4f5090a7(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 64);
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
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 64);
			i54d201653c56da02(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 64);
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
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 64);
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

/// `src_cmp`.
#[inline(never)]
pub(super) unsafe fn id6e20259df636abd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		x6 = ied49d28601f98cf4(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = ied49d28601f98cf4(l, lid0, t0, x0b, x0i, x2, x5);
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

/// `phase_scan`.
#[inline(never)]
pub(super) unsafe fn id6e395da864ccb39(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let t0 = iota(x0i);
	let t1 = ld_u64(x0b as *const u8, t0, 64);
	let t2 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t0, 64);
	let t3 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t0, 64);
	x4 = i766ea6f109a590d2(l, lid0, t1, t2, t3, x1, x2, arg8);
	let t4 = ld_u64(x0b as *const u8, t0, 64);
	let t5 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t0, 64);
	let t6 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t0, 64);
	x5 = i766ea6f109a590d2(l, lid0, t4, t5, t6, x1, x2, arg8);
	if (((x1) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t7 = iota(x1);
		let t8 = [Z; 8];
		let t9 = cne_r(t7, t8);
		let t10 = and_r(live, t9);
		{
			live = bic_r(live, t10);
		}
		if any(&live) {
			let t11 = ix_on(live, t0);
			let t12 = ld_u64(x0b as *const u8, t11, 64);
			let t13 = ix_on(live, t0);
			let t14 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t13, 64);
			let t15 = ix_on(live, t0);
			let t16 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t15, 64);
			let t17 = splat(4u32);
			let t18 = mul_r(t17, t16);
			let t19 = add_r(t14, t18);
			let t20: [uint32x4_t; 8] = lo(t19);
			let t21 = add64(t12, cat_w(t20, [Z; 8]));
			sta_u32(t21, live, x4);
			let t22 = ix_on(live, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 64);
			let t24 = ix_on(live, t0);
			let t25 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t24, 64);
			let t26 = ix_on(live, t0);
			let t27 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t26, 64);
			let t28 = mul_r(t17, t27);
			let t29 = add_r(t25, t28);
			let t30: [uint32x4_t; 8] = lo(t29);
			let t31 = add64(t23, cat_w(t30, [Z; 8]));
			sta_u32(t31, live, x5);
			let t32 = ix_on(live, t0);
			let t33 = ld_u64(x0b as *const u8, t32, 64);
			let t34 = add64(t33, splat64(0u64));
			sta_u32(t34, live, x4);
			let t35 = ix_on(live, t0);
			let t36 = ld_u64(x0b as *const u8, t35, 64);
			let t37 = add64(t36, splat64(4u64));
			sta_u32(t37, live, x5);
			let t38 = ix_on(live, t0);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(live, t0);
			let t41 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t40, 64);
			let t42 = mul_r(t17, x4);
			let t43 = add_r(t41, t42);
			let t44: [uint32x4_t; 8] = lo(t43);
			let t45 = add64(t39, cat_w(t44, [Z; 8]));
			sta_u32(t45, live, x5);
		}
	}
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

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn id7e0665712525224(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = iaecfcebbf4ca5aef(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `order_open_items_inner`.
#[inline(never)]
pub(super) unsafe fn id8a99af46d043d85(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ib0bc910d45ac4de0(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_f16_ld`.
#[inline(always)]
pub(super) unsafe fn id8bec8fd8f07f0b1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i107bf8d4a6a77064(l, lid0, live, x0, x2, x3, x4);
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

/// `consolidate_ranks_items_n`.
#[inline(never)]
pub(super) unsafe fn ida7d2b080f7e5a9f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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

/// `order_passes_inner`.
#[inline(never)]
pub(super) unsafe fn idb3b228f50f789f1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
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
		let t10 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t15, 128);
		let t17 = i3473e545efdb0029(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t18 = i1e8991396e1139c2(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t19, 128);
		if10bfc0771a9670b(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, x11, t16, x11, t17, t18, t20, x9);
	}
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

/// `merge_ranges_items_inner`.
#[inline(never)]
pub(super) unsafe fn idc2209744b9c2b87(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = if40335f89e1fd717(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

