//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `src_item`.
pub(super) unsafe fn i5d421be9d06bc6e1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 64]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z2; 16];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = i4f33b62979af996e(l, lid0, live, t0, t1);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x4_0 = ld_u32((t2.as_ptr() as *const u8) as *const u8, t4, 64);
	let t5 = ix_on(live, t3);
	x4_4 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(4) as *const u8, t5, 64);
	let t6 = ix_on(live, t3);
	x4_8 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 64);
	let t7 = ix_on(live, t3);
	x4_12 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = ix_on(live, t3);
	x4_16 = ld_u64((t2.as_ptr() as *const u8).wrapping_add(16) as *const u8, t8, 64);
	let t9 = addrs_w(x4_16, live);
	let t10 = ix_on(live, t3);
	x4_24 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(24) as *const u8, t10, 64);
	let t11 = ix_on(live, t3);
	x4_28 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(28) as *const u8, t11, 64);
	let t12 = ix_on(live, t3);
	x4_32 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32) as *const u8, t12, 64);
	let t13 = ix_on(live, t3);
	x4_36 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36) as *const u8, t13, 64);
	let t14 = ix_on(live, t3);
	x4_40 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40) as *const u8, t14, 64);
	let t15 = ix_on(live, t3);
	x4_44 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(44) as *const u8, t15, 64);
	let t16 = ix_on(live, t3);
	x4_48 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(48) as *const u8, t16, 64);
	let t17 = ix_on(live, t3);
	x4_52 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(52) as *const u8, t17, 64);
	let t18 = ix_on(live, t3);
	x4_56 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(56) as *const u8, t18, 64);
	let t19 = ix_on(live, t3);
	x4_60 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(60) as *const u8, t19, 64);
	x5 = 0u32;
	let mut t20 = live;
	loop {
		let t21 = splat(if true { u32::MAX } else { 0 });
		t20 = t20 & t21;
		if !any(&t20) { break; }
		x6 = x4_36 - x4_32;
		let mut t22 = [[0u8; 64]; 8];
		let t23 = words2(x4_0);
		let t24 = words2(x4_4);
		let t25 = words2(x4_8);
		let t26 = words2(x4_12);
		let t27 = words4(x4_16);
		let t28 = words2(x4_24);
		let t29 = words2(x4_28);
		let t30 = words2(x4_32);
		let t31 = words2(x4_36);
		let t32 = words2(x4_40);
		let t33 = words2(x4_44);
		let t34 = words2(x4_48);
		let t35 = words2(x4_52);
		let t36 = words2(x4_56);
		let t37 = words2(x4_60);
		for j in 0..8 { (t22[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t23[j]); (t22[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t24[j]); (t22[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t25[j]); (t22[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t26[j]); (t22[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8); (t22[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t28[j]); (t22[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t29[j]); (t22[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t30[j]); (t22[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t31[j]); (t22[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t32[j]); (t22[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t33[j]); (t22[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t34[j]); (t22[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t35[j]); (t22[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t36[j]); (t22[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t37[j]); }
		let t38: R<2>;
		let t39 = bits(&t20);
		if t39.count_ones() <= 2 {
			let mut t40 = [0u32; 8];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t43 = i06218dd8127fbf70(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
			}
			t38 = regs2(t40);
		} else {
			t38 = icead6929ba76b776(l, lid0, t20, t22.as_ptr() as *const u8, 0u32);
		}
		x7 = t38;
		let t44 = x6 + x7;
		let t45 = clt_r(x1, t44);
		let t46 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t47 = t45 | t46;
		let t48 = t20 & t47;
		if any(&t48) {
			let t49 = cge_r(x1, x6);
			(*x3) = bsl_r(t48, t49, *x3);
			let mut t50 = Z2;
			let t51 = t48 & (*x3);
			let t52 = t48 & !(*x3);
			if any(&t51) {
				let t53: R<2>;
				let t54 = bits(&t51);
				if t54.count_ones() <= 2 {
					let t55 = words4(x4_16);
					let mut t56 = [0u32; 8];
					let mut t57 = t54;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = splat64((((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8) as usize as u64);
						let t59 = ied1a1717c6a5b3c8(l, lid0, splat(u32::MAX), t58);
						t56[j] = vgetq_lane_u32::<0>(t59[0]);
					}
					t53 = regs2(t56);
				} else {
					t53 = ied1a1717c6a5b3c8(l, lid0, t51, x4_16);
				}
				let t60 = t53 + x1;
				let t61 = t60 - x6;
				let t62: R<4>;
				let t63 = bits(&t51);
				if t63.count_ones() <= 2 {
					let t64 = words4(x4_16);
					let t65 = words2(t61);
					let mut t66 = [0u32; 16];
					let mut t67 = t63;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = splat64((((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8) as usize as u64);
						let t69 = splat(t65[j]);
						let t70 = splat(1u32);
						let t71 = ifae7371b4c1011fc(l, lid0, splat(u32::MAX), t68, t69, t70);
						t66[j] = vgetq_lane_u32::<0>(t71[0]);
						t66[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t62 = regs4(t66);
				} else {
					let t72 = splat(1u32);
					t62 = ifae7371b4c1011fc(l, lid0, t51, x4_16, t61, t72);
				}
				let t73: R<2> = lo(t62);
				t50 = bsl_r(t51, t73, t50);
			}
			{
				let t74 = x4_32 + x1;
				t50 = bsl_r(t52, t74, t50);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t48, t50, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let mut t75 = [[0u8; 64]; 8];
			let t76 = words2(x4_0);
			let t77 = words2(x4_4);
			let t78 = words2(x4_8);
			let t79 = words2(x4_12);
			let t80 = words4(x4_16);
			let t81 = words2(x4_24);
			let t82 = words2(x4_28);
			let t83 = words2(x4_32);
			let t84 = words2(x4_36);
			let t85 = words2(x4_40);
			let t86 = words2(x4_44);
			let t87 = words2(x4_48);
			let t88 = words2(x4_52);
			let t89 = words2(x4_56);
			let t90 = words2(x4_60);
			for j in 0..8 { (t75[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t76[j]); (t75[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t77[j]); (t75[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t78[j]); (t75[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t79[j]); (t75[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8); (t75[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t81[j]); (t75[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t82[j]); (t75[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t83[j]); (t75[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t84[j]); (t75[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t85[j]); (t75[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t86[j]); (t75[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t87[j]); (t75[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t88[j]); (t75[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t89[j]); (t75[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t90[j]); }
			let t91 = words2(t48);
			for j in 0..8 { if t91[j] != 0 { res[j] = (((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = live & !t48;
		}
		let t92 = t20 & live;
		if any(&t92) {
			let t93 = x6 + x7;
			x1 = x1 - t93;
			let t94 = i4f33b62979af996e(l, lid0, t92, t0, x4_40);
			let t95 = ix_on(t92, t3);
			x4_0 = ld_u32((t94.as_ptr() as *const u8) as *const u8, t95, 64);
			let t96 = ix_on(t92, t3);
			x4_4 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8, t96, 64);
			let t97 = ix_on(t92, t3);
			x4_8 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8, t97, 64);
			let t98 = ix_on(t92, t3);
			x4_12 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8, t98, 64);
			let t99 = ix_on(t92, t3);
			x4_16 = ld_u64((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8, t99, 64);
			let t100 = addrs_w(x4_16, t92);
			let t101 = ix_on(t92, t3);
			x4_24 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(24) as *const u8, t101, 64);
			let t102 = ix_on(t92, t3);
			x4_28 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(28) as *const u8, t102, 64);
			let t103 = ix_on(t92, t3);
			x4_32 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(32) as *const u8, t103, 64);
			let t104 = ix_on(t92, t3);
			x4_36 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(36) as *const u8, t104, 64);
			let t105 = ix_on(t92, t3);
			x4_40 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(40) as *const u8, t105, 64);
			let t106 = ix_on(t92, t3);
			x4_44 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(44) as *const u8, t106, 64);
			let t107 = ix_on(t92, t3);
			x4_48 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(48) as *const u8, t107, 64);
			let t108 = ix_on(t92, t3);
			x4_52 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(52) as *const u8, t108, 64);
			let t109 = ix_on(t92, t3);
			x4_56 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(56) as *const u8, t109, 64);
			let t110 = ix_on(t92, t3);
			x4_60 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(60) as *const u8, t110, 64);
		}
		let t111 = t20 & live;
		let t112 = x5;
		x5 = x5.wrapping_add(1u32);
		t20 = t20 & live;
	}
	res
}

/// `ukl_max`.
pub(super) unsafe fn i5e81ecd502428075(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i5efa6e2defe81bd8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
	let mut x10 = Z2;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 32u32);
	x4 = x3 + t0;
	x5 = i94742e32ad37e98d(l, lid0, live, x0b, x0i, 48u32);
	x6 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = x2 & splat64(18446744069414584320u64);
	x8 = x2 & x5;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = splat64(8u64) * x8;
		let t7 = x6 + t6;
		let t8 = t5 + t7;
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = t1 & t9;
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t1 & live;
		if any(&t12) {
			let t13: R<2> = lo(x9);
			let t14 = splat(1u32);
			x10 = t13 - t14;
			let t15 = x9 & splat64(18446744069414584320u64);
			let t16 = eq64(t15, x7);
			let t17: R<2> = lo(x10);
			let t18 = ge64(cat_w(t17, Z2), x3);
			let t19 = t16 & t18;
			let t20: R<2> = lo(x10);
			let t21 = lt64(cat_w(t20, Z2), x4);
			let t22 = t19 & t21;
			let t23 = t12 & t22;
			let mut t24: R<2> = t22;
			if any(&t23) {
				let t25: R<2> = lo(x10);
				let t26 = cat_w(t25, Z2) - x3;
				let t27: R<2>;
				let t28 = bits(&t23);
				if t28.count_ones() <= 2 {
					let t29 = words4(t26);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = splat64((t29[8 + j] as u64) << 32 | t29[j] as u64);
						let t33 = i22ac91309745e595(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t32, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(24)));
						t30[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t27 = regs2(t30);
				} else {
					t27 = i1a2b37149a16bf53(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				}
				t24 = bsl_r(t23, t27, t24);
			}
			let t34 = t12 & t24;
			{
				res = bsl_r(t34, x10, res);
				live = live & !t34;
			}
		}
		let t35 = t1 & live;
		let t36 = x8 + splat64(1u64);
		x8 = t36 & x5;
		t1 = t1 & live;
	}
	res
}

/// `kill_place`.
pub(super) unsafe fn i5f12d7f180d90b8f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37: R<2>;
				let t38 = bits(&t29);
				if t38.count_ones() <= 2 {
					let t39 = words2(t36);
					let t40 = words2(x9);
					let mut t41 = [0u32; 8];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = splat(t39[j]);
						let t44 = splat(t40[j]);
						let t45 = i7cd053637021cafb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t43, t44);
						t41[j] = vgetq_lane_u32::<0>(t45[0]);
					}
					t37 = regs2(t41);
				} else {
					t37 = i242d02716d9b09dc(l, lid0, t29, x0b, x0i, t36, x9);
				}
				let t46 = t29 & t37;
				{
					let t47 = splat(1u32);
					let t48 = x15 + t47;
					x13 = bsl_r(t46, t48, x13);
				}
				let t49 = t29 & !t37;
				{
					x14 = bsl_r(t49, x15, x14);
				}
			}
			let t50 = x13 - x12;
			let t51 = x10 + t50;
			x10 = bsl_r(t22, t51, x10);
		}
		let t52 = t17 & live;
		let t53 = x12 + x4;
		x12 = bsl_r(t52, t53, x12);
	}
	res = x10;
	return res;
}

/// `keys_of`.
pub(super) unsafe fn i5f252080db498e0f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [[u8; 184]; 8] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [[0u8; 184]; 8];
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = i20fd5c7dce12d036(l, lid0, live, x0);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		if !(x4 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t3 = ix_on(live, t1);
		let t4 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t3, 184);
		let t5: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t6: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t7 = cat_w(lo(t5), lo(t6));
		let t8 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t7;
		let t9 = cat_w(lo(t8), hi(t8));
		let t10: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t4[r])));
		let t11: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t4[r])));
		let t12 = cat_w(t10, t11);
		let t13 = t9 + t12;
		let t14 = splat64(a0 as usize as u64);
		x5 = ieb7c7d5648b11926(l, lid0, live, t14, x4, t13);
		let t15 = splat(x2);
		x6 = ceq_r(x5, t15);
		x7 = 0u32;
		let mut t16 = live;
		loop {
			let t17 = splat(x7);
			let t18 = clt_r(t17, x5);
			let t19 = t18 & x6;
			t16 = t16 & t19;
			if !any(&t16) { break; }
			let t20 = ix_on(t16, t1);
			let t21 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t20, 184);
			let t22: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t23: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t24 = cat_w(lo(t22), lo(t23));
			let t25 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t24;
			let t26 = cat_w(lo(t25), hi(t25));
			let t27: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t21[r])));
			let t28: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t21[r])));
			let t29 = cat_w(t27, t28);
			let t30 = t26 + t29;
			let t31 = t30 + splat64((x7 as u64).wrapping_mul(4u64));
			let t32 = lda_u32(t31, t16);
			let t33 = splat(x7);
			let t34 = ceq_r(t32, t33);
			x6 = bsl_r(t16, t34, x6);
			let t35 = t16 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x3 = x3 | x6;
		let t37 = ix_on(live, t1);
		let t38 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = t38;
		let t40 = splat(1u32);
		let t41 = t38 + t40;
		let t42 = words2(t1);
		stj_u32(live, t41, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t42[j] as usize * 184));
		let t43: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t44: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t45 = cat_w(lo(t43), lo(t44));
		let t46 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t45;
		let t47 = cat_w(lo(t46), hi(t46));
		let t48: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t39[r])));
		let t49: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t39[r])));
		let t50 = cat_w(t48, t49);
		let t51 = t47 + t50;
		sta_u32(t51, live, x5);
		let t52 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t53 = !x3;
	let t54: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 <= 8u32 { u32::MAX } else { 0 }), t53[r])));
	let t55 = live & t54;
	if any(&t55) {
		x8 = 0u32;
		loop {
			if !(x8 < x2) { break; }
			let t56 = ix_on(t55, t1);
			let t57 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t56, 184);
			let t58: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t59: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t60 = cat_w(lo(t58), lo(t59));
			let t61 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t60;
			let t62 = cat_w(lo(t61), hi(t61));
			let t63: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t57[r])));
			let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t57[r])));
			let t65 = cat_w(t63, t64);
			let t66 = t62 + t65;
			let t67 = t66 + splat64((x8 as u64).wrapping_mul(4u64));
			let t68 = splat(x8);
			sta_u32(t67, t55, t68);
			let t69 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t70 = ix_on(t55, t1);
		let t71 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t70, 184);
		let t72 = t71;
		let t73 = splat(1u32);
		let t74 = t71 + t73;
		let t75 = words2(t1);
		stj_u32(t55, t74, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t75[j] as usize * 184));
		let t76: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t77: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t78 = cat_w(lo(t76), lo(t77));
		let t79 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t78;
		let t80 = cat_w(lo(t79), hi(t79));
		let t81: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t72[r])));
		let t82: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t72[r])));
		let t83 = cat_w(t81, t82);
		let t84 = t80 + t83;
		let t85 = splat(x2);
		sta_u32(t84, t55, t85);
	}
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `kept_of`.
pub(super) unsafe fn i5f833f4ca81956b5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: R<4>, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i29449ef87ecca910(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z2;
	let t1 = iota(0u32);
	let t2: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i936ffd945dca802c(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = t7 & t9;
		if !any(&t7) { break; }
		let mut t10 = Z2;
		let t11 = i9d1e4ce3520e6850(l, lid0, t7, arg0, x1, x13);
		let t12 = !t11;
		let t13 = t7 & t12;
		if any(&t13) {
			t10 = t10 | t13;
		}
		let t14: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = x7 + x12;
					let t16 = splat64(arg0 as usize as u64);
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i244df549aa371225(l, lid0, t14, t16, t17, x13, t18);
					let t20 = bits(&t14);
					if t20.count_ones() <= 2 {
						let t21 = words2(t15);
						let t22 = words4(t19);
						let mut t23 = t20;
						while t23 != 0 {
							let j = t23.trailing_zeros() as usize;
							t23 &= t23 - 1;
							let t24 = splat64(x6 as usize as u64);
							let t25 = splat(t21[j]);
							let t26 = splat64((((t22[8 + j] as u64) << 32 | t22[j] as u64) as i64) as u64);
							i38db9bbbc7b2a317(l, lid0, splat(u32::MAX), t24, t25, x14, t26);
						}
					} else {
						let t27 = splat64(x6 as usize as u64);
						i38db9bbbc7b2a317(l, lid0, t14, t27, t15, x14, t19);
					}
					let t28 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t29 = x7 + x12;
				let t30 = bits(&t14);
				if t30.count_ones() <= 2 {
					let t31 = words2(t29);
					let t32 = words2(x5);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = splat64(x6 as usize as u64);
						let t35 = splat(t31[j]);
						let t36 = splat((t32[j] as i32) as u32);
						ieb155301f9059575(l, lid0, splat(u32::MAX), t34, t35, t36);
					}
				} else {
					let t37 = splat64(x6 as usize as u64);
					ieb155301f9059575(l, lid0, t14, t37, t29, x5);
				}
			}
			let t38 = ne64(x8, splat64(0u64));
			let t39 = splat(x10);
			let t40 = ceq_r(x5, t39);
			let t41 = t38 & t40;
			let t42 = t14 & t41;
			{
				let t43 = x9 + x12;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let t45 = words4(x8);
					let t46 = words2(t43);
					let t47 = words4(x4);
					let mut t48 = t44;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = splat64((((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8) as usize as u64);
						let t50 = splat(t46[j]);
						let t51 = splat64((((t47[8 + j] as u64) << 32 | t47[j] as u64) as i64) as u64);
						i616b75bd3178b45a(l, lid0, splat(u32::MAX), t49, t50, t51);
					}
				} else {
					i616b75bd3178b45a(l, lid0, t42, x8, t43, x4);
				}
			}
			let t52 = x12;
			x12 = x12 - t14;
		}
		let t53 = t7 & live;
		let t54: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
		let t55: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
		let t56 = cat_w(lo(t54), lo(t55));
		let t57 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t56;
		let t58 = cat_w(lo(t57), hi(t57));
		let t59 = i936ffd945dca802c(l, lid0, t53, t58);
		x13 = bsl_r(t53, t59, x13);
	}
	res = x12;
	return res;
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i6043c0ce46caf38a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ix_entry`.
pub(super) unsafe fn i6055575a4875edd9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(112u32);
	let t4 = t2 + t3;
	let t5 = i1c43e472eaa43ec5(l, lid0, live, x0, t4, 8u32);
	let t6 = splat(120u32);
	let t7 = x2 * t6;
	res = t5 + t7;
	return res;
}

/// `kill_place_pass`.
pub(super) unsafe fn i609fe9a618d58a8c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i7b686d80dd133358(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7da03fe01ac64df7(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x3 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = i5f12d7f180d90b8f(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x3 + cat_w(t13, Z2);
	sta_u32(t14, live, t7);
}

/// `sk_label_add`.
pub(super) unsafe fn i60c437e6c65d26b1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u64) -> bool {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = x0 + splat64(56u64);
	let t4 = lda_u64(t3, live);
	let t5 = ge64(t4, splat64(1024u64));
	let t6 = live & t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = x0 + splat64(18768u64);
		let t9: R<2>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words4(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = splat64((((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8) as usize as u64);
				let t16 = splat64((((t12[8 + j] as u64) << 32 | t12[j] as u64) as i64) as u64);
				let t17 = i1faac4a8ce5bb07b(l, lid0, splat(u32::MAX), t15, t16);
				t13[j] = vgetq_lane_u32::<0>(t17[0]);
			}
			t9 = regs2(t13);
		} else {
			t9 = i1faac4a8ce5bb07b(l, lid0, t6, x0, x1);
		}
		let t18: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t9[r])));
		let t19: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t9[r])));
		let t20 = cat_w(t18, t19);
		let t21 = t8 + t20;
		let t22 = t21 + splat64(0u64.wrapping_mul(8u64));
		let t23 = lda_u64(t22, t6);
		let t24 = eq64(t23, splat64((-1i64) as u64));
		t7 = bsl_r(t6, t24, t7);
	}
	let t25 = t7 & live;
	if any(&t25) {
		res = 0i32 != 0;
		return res;
	}
	i99020293e0aa35fd(l, lid0, live, x0);
	x3 = i1faac4a8ce5bb07b(l, lid0, live, x0, x1);
	let t26 = x0 + splat64(18768u64);
	let t27: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t28: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t29 = cat_w(t27, t28);
	let t30 = t26 + t29;
	let t31 = t30 + splat64(0u64.wrapping_mul(8u64));
	let t32 = lda_u64(t31, live);
	let t33 = eq64(t32, splat64((-1i64) as u64));
	let t34 = t33 & live;
	if any(&t34) {
		let t35 = x0 + splat64(18768u64);
		let t36: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t37: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t38 = cat_w(t36, t37);
		let t39 = t35 + t38;
		let t40 = t39 + splat64(0u64.wrapping_mul(8u64));
		sta_u64(t40, live, x1);
		let t41 = x0 + splat64(18768u64);
		let t42: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t43: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t44 = cat_w(t42, t43);
		let t45 = t41 + t44;
		let t46 = t45 + splat64(1u64.wrapping_mul(8u64));
		let t47 = splat64(0i64 as u64);
		sta_u64(t46, live, t47);
		let t48 = x0 + splat64(56u64);
		let t49 = lda_u64(t48, live);
		let t50 = t49;
		let t51 = t49 + splat64(1u64);
		sta_u64(t48, live, t51);
	} else {
		let t52 = x0 + splat64(18768u64);
		let t53: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
		let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
		let t55 = cat_w(t53, t54);
		let t56 = t52 + t55;
		let t57 = t56 + splat64(1u64.wrapping_mul(8u64));
		let t58 = lda_u64(t57, live);
		let t59 = eq64(t58, splat64(0i64 as u64));
		let t60 = t59 & live;
		if any(&t60) {
			let t61 = x0 + splat64(72u64);
			let t62 = lda_u64(t61, live);
			let t63 = t62;
			let t64 = t62 - splat64(1u64);
			sta_u64(t61, live, t64);
		}
	}
	let t65 = x0 + splat64(18768u64);
	let t66: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t67: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t68 = cat_w(t66, t67);
	let t69 = t65 + t68;
	let t70 = t69 + splat64(1u64.wrapping_mul(8u64));
	x4 = lda_u64(t70, live);
	let t71 = x0 + splat64(64u64);
	let t72 = lda_u64(t71, live);
	let t73 = splat64(2u64) * x4;
	let t74 = t73 * splat64(x2);
	let t75 = t74 + splat64(x2.wrapping_mul(x2));
	let t76 = t72 + t75;
	sta_u64(t71, live, t76);
	let t77 = x0 + splat64(18768u64);
	let t78: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t79: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t80 = cat_w(t78, t79);
	let t81 = t77 + t80;
	let t82 = t81 + splat64(1u64.wrapping_mul(8u64));
	let t83 = lda_u64(t82, live);
	let t84 = t83 + splat64((x2 as i64) as u64);
	sta_u64(t82, live, t84);
	res = 1i32 != 0;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i60f7206232aa964b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i664deaf38b72b8fe(l, lid0, live, x0);
	let t0 = Z2;
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = splat64((((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8) as usize as u64);
				let t10 = idaceecb81b4f4f0d(l, lid0, splat(u32::MAX), t9);
				t7[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = regs2(t7);
		} else {
			t4 = idaceecb81b4f4f0d(l, lid0, live, x0);
		}
		x5 = t4;
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = words2(x1);
			let t14 = words2(x2);
			let t15 = words4(x3);
			let mut t16 = [0u32; 8];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = splat(t13[j]);
				let t19 = splat(t14[j]);
				let t20 = splat64((((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = i22de05caadc2fc73(l, lid0, splat(u32::MAX), t18, t19, t20);
				t16[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t11 = regs2(t16);
		} else {
			t11 = i22de05caadc2fc73(l, lid0, live, x1, x2, x3);
		}
		let t22 = splat(1u32);
		let t23 = x4 - t22;
		x6 = t11 & t23;
		let mut t24 = live;
		loop {
			let t25 = splat(if true { u32::MAX } else { 0 });
			t24 = t24 & t25;
			if !any(&t24) { break; }
			let t26 = splat(4u32);
			let t27 = t26 * x6;
			let t28 = x5 + t27;
			let t29: R<2> = lo(t28);
			let t30 = x0 + cat_w(t29, Z2);
			x7 = lda_u32(t30, t24);
			let t31 = ceq_r(x7, t0);
			let t32 = t24 & t31;
			{
				let t33 = splat(4294967295u32);
				res = bsl_r(t32, t33, res);
				live = live & !t32;
			}
			let t34 = t24 & live;
			if any(&t34) {
				let t35: R<2>;
				let t36 = bits(&t34);
				if t36.count_ones() <= 2 {
					let t37 = words4(x0);
					let t38 = words2(x7);
					let t39 = words2(x1);
					let t40 = words2(x2);
					let t41 = words4(x3);
					let mut t42 = [0u32; 8];
					let mut t43 = t36;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = splat64((((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8) as usize as u64);
						let t45 = splat(t38[j]);
						let t46 = splat(t39[j]);
						let t47 = splat(t40[j]);
						let t48 = splat64((((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8) as usize as u64);
						let t49 = ic1f7197c677b08d5(l, lid0, splat(u32::MAX), t44, t45, t46, t47, t48);
						t42[j] = vgetq_lane_u32::<0>(t49[0]);
					}
					t35 = regs2(t42);
				} else {
					t35 = ic1f7197c677b08d5(l, lid0, t34, x0, x7, x1, x2, x3);
				}
				let t50 = t34 & t35;
				{
					res = bsl_r(t50, x7, res);
					live = live & !t50;
				}
			}
			let t51 = t24 & live;
			let t52 = x6 + t22;
			let t53 = x4 - t22;
			x6 = t52 & t53;
			t24 = t24 & live;
		}
	}
	res
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i616b75bd3178b45a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	sta_u64(t5, live, x2);
}

/// `consolidate_passes_inner`.
pub(super) unsafe fn i6304788d3506a86f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [Z2; 4];
	let [mut x12, mut x11_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = ix_on(live, t18);
		x11_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t22, 64);
		let t23 = addrs_w(x11_0, live);
		let t24 = ix_on(live, t18);
		x11_16 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(16) as *const u8, t24, 64);
		let t25 = ix_on(live, t18);
		x11_20 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(20) as *const u8, t25, 64);
		let t26 = splat64(arg0 as usize as u64);
		let t27 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t26, t27);
		let t28 = addrs_w(x12, live);
		let t29 = ix_on(live, t18);
		let t30 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t29, 40);
		ida6a0cf25c1313bc(l, lid0, live, t14.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t30, x9);
	}
}

/// `consolidate_passes_items_n`.
pub(super) unsafe fn i6354cffdf825ff52(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6_36 = Z2;
	let [mut x8, mut x7_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = i027129817c8647d9(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `rel_claim_rows`.
pub(super) unsafe fn i63954f021d009aab(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = x3 + t0;
	let t1 = splat(8u32);
	let t2 = x5 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x6 = lda_u32(t4, live);
	let t5 = splat(20u32);
	let t6 = x5 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x7 = lda_u32(t8, live);
	let t9 = splat(24u32);
	let t10 = x5 + t9;
	x8 = i1c43e472eaa43ec5(l, lid0, live, x0, t10, 8u32);
	let t11 = splat(12u32);
	let t12 = x5 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x0 + cat_w(t13, Z2);
	x9 = lda_u32(t14, live);
	let mut t15 = live;
	loop {
		let t16: R<4>;
		let t17 = bits(&t15);
		if t17.count_ones() <= 2 {
			let t18 = words2(x9);
			let t19 = words2(x6);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = splat(t18[j]);
				let t23 = splat(t19[j]);
				let t24 = ic32376666e416898(l, lid0, splat(u32::MAX), t22, t23);
				t20[j] = vgetq_lane_u32::<0>(t24[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t16 = regs4(t20);
		} else {
			t16 = ic32376666e416898(l, lid0, t15, x9, x6);
		}
		let t25: R<2> = lo(x4);
		let t26 = lt64(t16, cat_w(t25, Z2));
		t15 = t15 & t26;
		if !any(&t15) { break; }
		let t27: R<4>;
		let t28 = bits(&t15);
		if t28.count_ones() <= 2 {
			let t29 = words2(x9);
			let t30 = words2(x6);
			let mut t31 = [0u32; 16];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = splat(t29[j]);
				let t34 = splat(t30[j]);
				let t35 = i7854d5b16008f027(l, lid0, splat(u32::MAX), t33, t34);
				t31[j] = vgetq_lane_u32::<0>(t35[0]);
				t31[8 + j] = vgetq_lane_u32::<0>(t35[2]);
			}
			t27 = regs4(t31);
		} else {
			t27 = i7854d5b16008f027(l, lid0, t15, x9, x6);
		}
		x10 = lo(t27);
		x11 = 0u32;
		let mut t36 = t15;
		loop {
			let t37 = splat(x11);
			let t38 = clt_r(t37, x7);
			t36 = t36 & t38;
			if !any(&t36) { break; }
			let t39 = splat(x11.wrapping_mul(776u32));
			x12 = x8 + t39;
			let t40 = Z2;
			let t41 = x12 + t40;
			let t42: R<2> = lo(t41);
			let t43 = x0 + cat_w(t42, Z2);
			let t44 = lda_u32(t43, t36);
			x13 = x10 * t44;
			let t45 = splat(16384u32);
			let t46 = cge_r(x13, t45);
			let mut t47 = Z2;
			let t48 = t36 & t46;
			let t49 = t36 & !t46;
			{
				t47 = bsl_r(t48, t45, t47);
			}
			{
				let t50 = splat(64u32);
				t47 = bsl_r(t49, t50, t47);
			}
			x14 = i9768c76b245be2e4(l, lid0, t36, arg5, x2, x13, t47);
			let t51 = splat(4294967295u32);
			let t52 = ceq_r(x14, t51);
			let t53 = t36 & t52;
			{
				let t54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t53, t54, res);
				live = live & !t53;
			}
			let t55 = t36 & live;
			if any(&t55) {
				let t56: R<2> = lo(x14);
				let t57: R<2> = lo(x12);
				let t58 = cat_w(t56, Z2) - cat_w(t57, Z2);
				let t59 = x12 + t1;
				let t60 = t1 * x9;
				let t61 = t59 + t60;
				let t62: R<2> = lo(t61);
				let t63 = x0 + cat_w(t62, Z2);
				sta_u64(t63, t55, t58);
			}
			let t64 = t36 & live;
			let t65 = x11;
			x11 = x11.wrapping_add(1u32);
			t36 = t36 & live;
		}
		let t66 = t15 & live;
		if any(&t66) {
			let t67 = splat(1u32);
			let t68 = x9 + t67;
			let t69 = x5 + t11;
			let t70: R<2> = lo(t69);
			let t71 = x0 + cat_w(t70, Z2);
			sta_u32(t71, t66, t68);
			let t72 = x9 + t67;
			let t73: R<4>;
			let t74 = bits(&t66);
			if t74.count_ones() <= 2 {
				let t75 = words2(t72);
				let t76 = words2(x6);
				let mut t77 = [0u32; 16];
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = splat(t75[j]);
					let t80 = splat(t76[j]);
					let t81 = ic32376666e416898(l, lid0, splat(u32::MAX), t79, t80);
					t77[j] = vgetq_lane_u32::<0>(t81[0]);
					t77[8 + j] = vgetq_lane_u32::<0>(t81[2]);
				}
				t73 = regs4(t77);
			} else {
				t73 = ic32376666e416898(l, lid0, t66, t72, x6);
			}
			let t82: R<2> = lo(t73);
			let t83 = splat(4u32);
			let t84 = x5 + t83;
			let t85: R<2> = lo(t84);
			let t86 = x0 + cat_w(t85, Z2);
			sta_u32(t86, t66, t82);
		}
		let t87 = t15 & live;
		let t88 = splat(1u32);
		let t89 = x9 + t88;
		let t90 = x9;
		x9 = t89;
		t15 = t15 & live;
	}
	if any(&live) {
		let t91 = Z2;
		let t92 = x5 + t91;
		let t93: R<2> = lo(t92);
		let t94 = x0 + cat_w(t93, Z2);
		let t95 = lda_u32(t94, live);
		let t96 = t95 + x4;
		sta_u32(t94, live, t96);
		let t97 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t97, res);
		live = live & !live;
	}
	res
}

/// `n_out`.
pub(super) unsafe fn i64061235876550ca(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `ix_of`.
pub(super) unsafe fn i64bbb9076a6f9d24(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> [[u8; 200]; 8] {
	let mut x2 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i57cae44a7d4446b8(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i7e9ddf756fd72bc6(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = if7097fcf22841b78(l, lid0, live, x1, t6);
	let t8 = words2(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = t10 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x1 + cat_w(t13, Z2);
	let t15 = lda_u32(t14, live);
	let t16 = words2(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words2(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	loop {
		let t19 = ix_on(live, t3);
		let t20 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t19, 200);
		let t21 = ix_on(live, t3);
		let t22 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t21, 200);
		let t23 = clt_r(t20, t22);
		let t24 = t23 & live;
		if !any(&t24) { break; }
		let t25 = ix_on(live, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words2(t3);
		stj_u32(live, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `sk_page_add`.
pub(super) unsafe fn i65de056d35d1b65a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u64) -> bool {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i85ebb0e55aac623d(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = x0 + splat64(2384u64);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), Z2);
	let t9 = eq64(x4, splat64(0u64));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = x0 + splat64(32u64);
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = t12 + splat64(1u64);
		sta_u64(t11, live, t14);
	}
	let t15 = x0 + splat64(40u64);
	let t16 = lda_u64(t15, live);
	let t17 = splat64(2u64) * x4;
	let t18 = t17 * splat64(x2);
	let t19 = t18 + splat64(x2.wrapping_mul(x2));
	let t20 = t16 + t19;
	sta_u64(t15, live, t20);
	let t21 = x0 + splat64(2384u64);
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t23: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t24 = cat_w(t22, t23);
	let t25 = t21 + t24;
	let t26 = lda_u32(t25, live);
	let t27 = splat(x2 as u32);
	let t28 = t26 + t27;
	sta_u32(t25, live, t28);
	res = 1i32 != 0;
	return res;
}

/// `cache_slots`.
pub(super) unsafe fn i664deaf38b72b8fe(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(360u64);
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = Z2;
	let t3 = ceq_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, t2, t4);
	}
	{
		let t7 = splat(24u32);
		let t8 = x1 + t7;
		let t9: R<2> = lo(t8);
		let t10 = x0 + cat_w(t9, Z2);
		let t11 = lda_u32(t10, t6);
		t4 = bsl_r(t6, t11, t4);
	}
	res = t4;
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i6660580624c1ca44(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ida13d297446fe999(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i66814427849d11b5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i034182bf913c0109(l, lid0, live, x0, x1, x2);
	let t0 = icf665916d72768d4(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `one_chunk`.
pub(super) unsafe fn i66a0ee5af13893a2(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0 = splat(1u32);
		let t1 = cgt_r(x0, t0);
		let mut t2 = Z2;
		let t3 = live & t1;
		let t4 = live & !t1;
		{
			t2 = bsl_r(t3, x0, t2);
		}
		{
			t2 = bsl_r(t4, t0, t2);
		}
		let t5 = splat(1u32.wrapping_shl(x1 as u32));
		let t6 = clt_r(t5, t2);
		let t7 = t6 & live;
		if !any(&t7) { break; }
		let t8 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t9: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t9 = x1.wrapping_add(2u32);
	} else {
		t9 = 4u32;
	}
	res = t9;
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
pub(super) unsafe fn i66b001245f125e5d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `semi_flipped`.
pub(super) unsafe fn i66f2fa838256ad58(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<2>, x5: &mut R<4>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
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
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x6);
	let t4 = if04e8aa8cb479311(l, lid0, live, t2, t3, x4);
	let t5 = !t4;
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = if04e8aa8cb479311(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = live & t7;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = i244df549aa371225(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		let t17 = i1b441c23ee03a414(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		let t18 = !t17;
		let t19 = live & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21 = i759e2a4b582962c6(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn i67a5c6a15256327f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18: R<2>;
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 8];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t23 = i09079509f58307b1(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs2(t20);
		} else {
			t18 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t24: R<2>;
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words4(t17);
			let t27 = words2(t18);
			let mut t28 = [0u32; 8];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat64((((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8) as usize as u64);
				let t31 = splat(24u32);
				let t32 = splat(t27[j]);
				let t33 = i027129817c8647d9(l, lid0, splat(u32::MAX), t30, t31, t32);
				t28[j] = vgetq_lane_u32::<0>(t33[0]);
			}
			t24 = regs2(t28);
		} else {
			let t34 = splat(24u32);
			t24 = i027129817c8647d9(l, lid0, t14, t17, t34, t18);
		}
		let t35 = ix_on(t14, t4);
		let t36 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t35, 64);
		let t37 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(t14, t4);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 184);
		let t40: R<2>;
		let t41 = bits(&t14);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 8];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t45 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t44);
				t42[j] = t45;
			}
			t40 = regs2(t42);
		} else {
			t40 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t46 = t39 * t40;
		let t47: R<2>;
		let t48 = bits(&t14);
		if t48.count_ones() <= 2 {
			let t49 = words4(t36);
			let t50 = words2(t46);
			let mut t51 = [0u32; 8];
			let mut t52 = t48;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				let t53 = splat64((((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8) as usize as u64);
				let t54 = splat(32u32);
				let t55 = splat(t50[j]);
				let t56 = i027129817c8647d9(l, lid0, splat(u32::MAX), t53, t54, t55);
				t51[j] = vgetq_lane_u32::<0>(t56[0]);
			}
			t47 = regs2(t51);
		} else {
			let t57 = splat(32u32);
			t47 = i027129817c8647d9(l, lid0, t14, t36, t57, t46);
		}
		let t58 = t24 + t47;
		t12 = bsl_r(t14, t58, t12);
	}
	res = t12;
	return res;
}

/// `ukl_sg_sum`.
#[inline]
pub(super) unsafe fn i67b9bdc4ea8e86ce(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i07894f43a3499c32(l, lid0, live, x0);
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn i68321b031149ebd5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 64u32, 8u32);
	let t4 = splat64(8u64) * x1;
	let t5 = t3 + t4;
	let t6 = t2 + t5;
	res = lda_u64(t6, live);
	return res;
}

/// `replace_rows_replace_items_inner`.
pub(super) unsafe fn i683e212ff1541455(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					t6 = i0f7d46afe00846ee(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_count_inner`.
pub(super) unsafe fn i6865c649c2c3fe48(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [Z2; 8];
	let [mut x17, mut x16_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t21 = iota(0u32);
	x15_36 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36) as *const u8, t21, 40);
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t22, t23);
	let t25 = ie013b1464237841f(l, lid0, splat(u32::MAX), t24, x15_36);
	x16_0 = ld_u64((t25.as_ptr() as *const u8) as *const u8, t21, 64);
	let t26 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(24) as *const u8, t21, 64);
	x16_28 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(28) as *const u8, t21, 64);
	x16_32 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(32) as *const u8, t21, 64);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		let t30 = splat(64u32);
		let t31 = x13 * t30;
		let t32 = splat(x20);
		let t33 = t31 + t32;
		let t34 = iota(x9);
		x21 = t33 + t34;
		let t35 = clt_r(x21, x15_36);
		let t36 = iota(x9.wrapping_add(x20));
		let t37 = clt_r(t36, t30);
		let t38 = t37 & t35;
		let mut t39 = Z2;
		let t40 = !t38;
		{
			let t41 = splat(4u32);
			let t42 = t41 * x21;
			let t43 = x16_24 + t42;
			let t44: R<2> = lo(t43);
			let t45 = x16_0 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t38);
			t39 = bsl_r(t38, t46, t39);
		}
		{
			let t47 = splat(0i32 as u32);
			t39 = bsl_r(t40, t47, t39);
		}
		x22 = t39;
		let t48 = splat(0i32 as u32);
		let t49 = cne_r(x22, t48);
		let mut t50 = Z2;
		let t51 = !t49;
		{
			let t52 = splat(1u32);
			t50 = bsl_r(t49, t52, t50);
		}
		{
			t50 = bsl_r(t51, t0, t50);
		}
		let t53 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t50, x9, x10, arg8);
		x18 = x18.wrapping_add(t53);
		let t54: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t48[r]))));
		let mut t55 = Z2;
		let t56 = !t54;
		{
			let t57 = splat(1u32);
			t55 = bsl_r(t54, t57, t55);
		}
		{
			t55 = bsl_r(t56, t0, t55);
		}
		let t58 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t55, x9, x10, arg8);
		x19 = x19.wrapping_add(t58);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t59 = iota(x9);
		let t60 = ceq_r(t59, t0);
		let t61 = live & t60;
		{
			let t62 = splat(4u32);
			let t63 = t62 * x13;
			let t64 = x16_28 + t63;
			let t65: R<2> = lo(t64);
			let t66 = x16_0 + cat_w(t65, Z2);
			let t67 = splat(x18);
			sta_u32(t66, t61, t67);
			let t68 = t62 * x13;
			let t69 = x16_32 + t68;
			let t70: R<2> = lo(t69);
			let t71 = x16_0 + cat_w(t70, Z2);
			let t72 = splat(x19);
			sta_u32(t71, t61, t72);
		}
	}
}

/// `k0_put`.
pub(super) unsafe fn i6876e7e4e970b30c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(128u64);
	let t1 = lda_u8(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = t2 + splat64((x1 as u64).wrapping_mul(4u64));
	let t4 = lda_u32(t3, live);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t1, t1);
	let t8 = t7 & t6;
	let t9 = live & t8;
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			let t11: R<2>;
			let t12 = bits(&t10);
			if t12.count_ones() <= 2 {
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i0688f9e0db7e786f(l, lid0, splat(u32::MAX), x1);
					t13[j] = vgetq_lane_u32::<0>(t15[0]);
				}
				t11 = regs2(t13);
			} else {
				t11 = i0688f9e0db7e786f(l, lid0, t10, x1);
			}
			let t16 = splat(x3);
			let t17 = clt_r(t16, t11);
			t10 = t10 & t17;
			if !any(&t10) { break; }
			let t18 = x0 + splat64(64u64);
			let t19 = t18 + splat64((x1 as u64).wrapping_mul(8u64));
			let t20 = lda_u64(t19, t10);
			let t21 = x0 + splat64(32u64);
			let t22 = t21 + splat64((x1 as u64).wrapping_mul(4u64));
			let t23 = lda_u32(t22, t10);
			let t24 = x2 + splat64((x3 as u64).wrapping_mul(8u64));
			let t25 = lda_u64(t24, t10);
			let t26 = bits(&t10);
			if t26.count_ones() <= 2 {
				let t27 = words4(t20);
				let t28 = words2(t23);
				let t29 = words4(t25);
				let mut t30 = t26;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = splat64((((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8) as usize as u64);
					let t32 = splat(t28[j]);
					let t33 = splat64((((t29[8 + j] as u64) << 32 | t29[j] as u64) as i64) as u64);
					iedffcc8985d70d1a(l, lid0, splat(u32::MAX), t31, t32, x3, t33);
				}
			} else {
				iedffcc8985d70d1a(l, lid0, t10, t20, t23, x3, t25);
			}
			let t34 = t10 & live;
			let t35 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t36 = x0 + splat64(64u64);
		let t37 = t36 + splat64((x1 as u64).wrapping_mul(8u64));
		let t38 = lda_u64(t37, t9);
		let t39 = x0 + splat64(32u64);
		let t40 = t39 + splat64((x1 as u64).wrapping_mul(4u64));
		let t41 = lda_u32(t40, t9);
		let t42 = x0 + splat64(132u64);
		let t43 = lda_u32(t42, t9);
		let t44 = bits(&t9);
		if t44.count_ones() <= 2 {
			let t45 = words4(t38);
			let t46 = words2(t41);
			let t47 = words2(t43);
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = splat64((((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8) as usize as u64);
				let t50 = splat(t46[j]);
				let t51 = splat((t47[j] as i32) as u32);
				ieb155301f9059575(l, lid0, splat(u32::MAX), t49, t50, t51);
			}
		} else {
			ieb155301f9059575(l, lid0, t9, t38, t41, t43);
		}
		let t52 = x0 + splat64(32u64);
		let t53 = t52 + splat64((x1 as u64).wrapping_mul(4u64));
		let t54 = lda_u32(t53, t9);
		let t55 = t54;
		let t56 = splat(1u32);
		let t57 = t54 + t56;
		sta_u32(t53, t9, t57);
	}
	let t58 = x0 + splat64((x1 as u64).wrapping_mul(4u64));
	let t59 = lda_u32(t58, live);
	let t60 = t59;
	let t61 = splat(1u32);
	let t62 = t59 + t61;
	sta_u32(t58, live, t62);
}

/// `consolidate_seal_items_inner`.
pub(super) unsafe fn i68d9d325683aecc6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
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
					t6 = i45687c8a530cd5f2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_parent`.
pub(super) unsafe fn i690dcd1147105eaf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i76874a607abae43f(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2> = lo(x3);
		let t4: R<4>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words4(x1);
			let t8 = words2(t3);
			let mut t9 = [0u32; 16];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8) as usize as u64);
				let t12 = splat64((((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as usize as u64);
				let t13 = splat(t8[j]);
				let t14 = i76874a607abae43f(l, lid0, splat(u32::MAX), t11, t12, t13);
				t9[j] = vgetq_lane_u32::<0>(t14[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t14[2]);
			}
			t4 = regs4(t9);
		} else {
			t4 = i76874a607abae43f(l, lid0, t0, x0, x1, t3);
		}
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `merge_ranks_inner`.
pub(super) unsafe fn i69ffdc20f1212632(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t27 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t18);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t34 = t32 * t33;
		let t35 = iabc79fb61febd41e(l, lid0, live, t27, t29, t34);
		let t36 = ix_on(live, t18);
		let t37 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t36, 64);
		let t38 = t37 + splat64(20u64);
		let t39 = lda_u32(t38, live);
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any(&t41) {
			i6ef9374565386c70(l, lid0, t41, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t42 = i64061235876550ca(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t43 = clt_r(x9, t42);
		let t44 = live & t43;
		if any(&t44) {
			let t45 = ix_on(t44, t18);
			let t46 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t45, 64);
			let t47 = ix_on(t44, t18);
			let t48 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t47, 64);
			let t49 = i4b04de308366e025(l, lid0, t44, t21.as_ptr() as *const u8, 0u32);
			let t50: R<2>;
			let t51 = bits(&t44);
			if t51.count_ones() <= 2 {
				let mut t52 = [0u32; 8];
				let mut t53 = t51;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t55 = i09079509f58307b1(l, lid0, splat(u32::MAX), t54);
					t52[j] = t55;
				}
				t50 = regs2(t52);
			} else {
				t50 = i64061235876550ca(l, lid0, t44, t21.as_ptr() as *const u8, 0u32);
			}
			let t56: R<2>;
			let t57 = bits(&t44);
			if t57.count_ones() <= 2 {
				let t58 = words2(t50);
				let t59 = words2(x9);
				let mut t60 = [0u32; 8];
				let mut t61 = t57;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62: *const u8 = ((t49.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t63 = splat(t58[j]);
					let t64 = splat(t59[j]);
					let t65 = ia6be097d752ed5af(l, lid0, splat(u32::MAX), t62, t63, t64);
					t60[j] = vgetq_lane_u32::<0>(t65[0]);
				}
				t56 = regs2(t60);
			} else {
				t56 = i157ecfc68af9a78f(l, lid0, t44, t49.as_ptr() as *const u8, 0u32, t50, x9);
			}
			let t66 = splat(4u32);
			let t67 = t66 * t56;
			let t68 = t48 + t67;
			let t69: R<2> = lo(t68);
			let t70 = t46 + cat_w(t69, Z2);
			sta_u32(t70, t44, x9);
		}
		let t71 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t72 = ix_on(live, t18);
		let t73 = ld_u32((t71.as_ptr() as *const u8) as *const u8, t72, 184);
		let t74 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t75 = t73 * t74;
		let t76 = clt_r(x9, t75);
		let t77 = live & t76;
		if any(&t77) {
			let t78 = ix_on(t77, t18);
			let t79 = ld_u64((t35.as_ptr() as *const u8) as *const u8, t78, 40);
			let t80 = ix_on(t77, t18);
			let t81 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t80, 40);
			let t82 = i0281f153c182b400(l, lid0, t77, t14.as_ptr() as *const u8, 0u32, x12);
			let t83 = ibceab667c14e2703(l, lid0, t77, t35.as_ptr() as *const u8, 0u32, t82.as_ptr() as *const u8, 0u32);
			let t84 = i803995b7480c73df(l, lid0, t77, t14.as_ptr() as *const u8, 0u32);
			let t85 = ix_on(t77, t18);
			let t86 = ld_u32((t84.as_ptr() as *const u8) as *const u8, t85, 184);
			let t87: R<2>;
			let t88 = bits(&t77);
			if t88.count_ones() <= 2 {
				let mut t89 = [0u32; 8];
				let mut t90 = t88;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					let t91: *const u8 = ((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t92 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t91);
					t89[j] = t92;
				}
				t87 = regs2(t89);
			} else {
				t87 = i85c279888c4e1613(l, lid0, t77, t21.as_ptr() as *const u8, 0u32);
			}
			let t93 = t86 * t87;
			let t94: R<2>;
			let t95 = bits(&t77);
			if t95.count_ones() <= 2 {
				let t96 = words2(t93);
				let t97 = words2(x9);
				let mut t98 = [0u32; 8];
				let mut t99 = t95;
				while t99 != 0 {
					let j = t99.trailing_zeros() as usize;
					t99 &= t99 - 1;
					let t100: *const u8 = ((t83.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t101 = splat(t96[j]);
					let t102 = splat(t97[j]);
					let t103 = ib7764f9b0ad3c25e(l, lid0, splat(u32::MAX), t100, t101, t102);
					t98[j] = vgetq_lane_u32::<0>(t103[0]);
				}
				t94 = regs2(t98);
			} else {
				t94 = if95245555cc42bd1(l, lid0, t77, t83.as_ptr() as *const u8, 0u32, t93, x9);
			}
			let t104 = splat(4u32);
			let t105 = t104 * t94;
			let t106 = t81 + t105;
			let t107: R<2> = lo(t106);
			let t108 = t79 + cat_w(t107, Z2);
			sta_u32(t108, t77, x9);
		}
	}
}

/// `sk_page_remove`.
pub(super) unsafe fn i6ac2f51250ff38ac(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, mut x2: R<4>) {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i85ebb0e55aac623d(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = t1 & live;
	if any(&t2) {
		return;
	}
	let t3 = x0 + splat64(2384u64);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), Z2);
	let t9 = lt64(x2, x4);
	let mut t10 = Z4;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = eq64(x2, splat64(0u64));
	let t14 = t13 & live;
	if any(&t14) {
		return;
	}
	let t15 = x0 + splat64(40u64);
	let t16 = lda_u64(t15, live);
	let t17 = splat64(2u64) * x4;
	let t18 = t17 * x2;
	let t19 = x2 * x2;
	let t20 = t18 - t19;
	let t21 = t16 - t20;
	sta_u64(t15, live, t21);
	let t22 = x0 + splat64(2384u64);
	let t23: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t24: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t25 = cat_w(t23, t24);
	let t26 = t22 + t25;
	let t27 = lda_u32(t26, live);
	let t28: R<2> = lo(x2);
	let t29 = t27 - t28;
	sta_u32(t26, live, t29);
	let t30 = x0 + splat64(2384u64);
	let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t33 = cat_w(t31, t32);
	let t34 = t30 + t33;
	let t35 = lda_u32(t34, live);
	let t36 = Z2;
	let t37 = ceq_r(t35, t36);
	let t38 = t37 & live;
	if any(&t38) {
		let t39 = x0 + splat64(32u64);
		let t40 = lda_u64(t39, live);
		let t41 = t40;
		let t42 = t40 - splat64(1u64);
		sta_u64(t39, live, t42);
	}
}

/// `cache_order`.
pub(super) unsafe fn i6b503ed5df999317(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2b: *const u8, x2i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r])));
	let t6 = cat_w(t4, t5);
	let t7 = splat64(x2b.wrapping_add(64u64 as usize) as usize as u64) + t6;
	let t8 = cat_w(lo(t7), hi(t7));
	res = i60f7206232aa964b(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `rel_continue_far`.
pub(super) unsafe fn i6b63a674e6131382(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	sta_u32(t3, live, x4);
	let t4 = splat(208u32);
	let t5 = x1 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	sta_u32(t7, live, x2);
	let t8 = splat(144u32);
	let t9 = x1 + t8;
	let t10: R<2> = lo(t9);
	let t11 = x0 + cat_w(t10, Z2);
	let t12 = cat_w(lo(x3), Z2);
	sta_u64(t11, live, t12);
	let t13 = splat(4u32);
	let t14 = x1 + t13;
	let t15: R<2> = lo(t14);
	let t16 = x0 + cat_w(t15, Z2);
	let t17 = lda_u32(t16, live);
	let t18 = splat(82u32);
	let t19 = t17 | t18;
	sta_u32(t16, live, t19);
}

/// `sk_decode_in`.
pub(super) unsafe fn i6cc08e1f7e5344ca(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: bool) -> R<2> {
	let mut x5 = [[0u8; 24]; 8];
	let mut x16 = [[0u8; 24]; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u64 = 0;
	let mut x17: u64 = 0;
	let mut x19: u64 = 0;
	let mut x22: u64 = 0;
	let mut x6 = Z2;
	let [mut x9, mut x12, mut x14, mut x15, mut x18, mut x20, mut x21, mut x23] = [Z4; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, x1, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words2(t1);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t3[j] as usize * 24));
	let t4 = words2(t1);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t4[j] as usize * 24));
	let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t6 = words2(t1);
	stj_u8(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t6[j] as usize * 24));
	let t7: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
	let t8: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
	let t9 = cat_w(lo(t7), lo(t8));
	let t10 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t9;
	let t11 = cat_w(lo(t10), hi(t10));
	let t12 = i2699c92794237580(l, lid0, live, t11);
	let t13 = splat(1u32);
	let t14 = cne_r(t12, t13);
	let t15 = t14 & live;
	if any(&t15) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
	let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
	let t18 = cat_w(lo(t16), lo(t17));
	let t19 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t18;
	let t20 = cat_w(lo(t19), hi(t19));
	x6 = i2699c92794237580(l, lid0, live, t20);
	i6eb3ab090d767fc8(l, lid0, live, x0);
	let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
	let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
	let t23 = cat_w(lo(t21), lo(t22));
	let t24 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t23;
	let t25 = cat_w(lo(t24), hi(t24));
	let t26 = ic458e9564abea441(l, lid0, live, t25);
	sta_u64(x0, live, t26);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t27: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
		let t28: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
		let t29 = cat_w(lo(t27), lo(t28));
		let t30 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t29;
		let t31 = cat_w(lo(t30), hi(t30));
		let t32 = i2699c92794237580(l, lid0, live, t31);
		let t33 = x0 + splat64(80u64);
		let t34 = t33 + splat64(x7 as u64);
		sta_u8(t34, live, t32);
		let t35 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t36: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
		let t37: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
		let t38 = cat_w(lo(t36), lo(t37));
		let t39 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t38;
		let t40 = cat_w(lo(t39), hi(t39));
		let t41 = ic458e9564abea441(l, lid0, live, t40);
		let t42 = icd685fd906a1fa87(l, lid0, live, t41);
		let t43: R<2> = lo(t42);
		let t44 = x0 + splat64(336u64);
		let t45 = t44 + splat64((x8 as u64).wrapping_mul(4u64));
		sta_u32(t45, live, t43);
		let t46 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	let t47: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
	let t48: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
	let t49 = cat_w(lo(t47), lo(t48));
	let t50 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t49;
	let t51 = cat_w(lo(t50), hi(t50));
	x9 = ic458e9564abea441(l, lid0, live, t51);
	let t52 = ix_on(live, t1);
	let t53 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t52, 24);
	let t54: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t53[r])));
	let t55 = t54 & live;
	if any(&t55) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t56 = Z2;
	let t57 = ceq_r(x6, t56);
	let t58 = t57 & live;
	if any(&t58) {
		let t59 = lt64(splat64(64u64), x9);
		let t60 = t59 & live;
		if any(&t60) {
			res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			return res;
		}
		x10 = 0u32;
		loop {
			let t61 = lt64(splat64(x10 as u64), x9);
			let t62 = t61 & live;
			if !any(&t62) { break; }
			let t63: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
			let t64: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
			let t65 = cat_w(lo(t63), lo(t64));
			let t66 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t65;
			let t67 = cat_w(lo(t66), hi(t66));
			let t68 = ic458e9564abea441(l, lid0, live, t67);
			let t69 = icd685fd906a1fa87(l, lid0, live, t68);
			let t70 = x0 + splat64(1360u64);
			let t71 = t70 + splat64((x10 as u64).wrapping_mul(16u64));
			let t72 = t71 + splat64(0u64.wrapping_mul(8u64));
			sta_u64(t72, live, t69);
			let t73: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
			let t74: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
			let t75 = cat_w(lo(t73), lo(t74));
			let t76 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t75;
			let t77 = cat_w(lo(t76), hi(t76));
			let t78 = ic458e9564abea441(l, lid0, live, t77);
			let t79 = x0 + splat64(1360u64);
			let t80 = t79 + splat64((x10 as u64).wrapping_mul(16u64));
			let t81 = t80 + splat64(1u64.wrapping_mul(8u64));
			sta_u64(t81, live, t78);
			let t82 = x0 + splat64(16u64);
			let t83 = splat64(x10.wrapping_add(1u32) as u64);
			sta_u64(t82, live, t83);
			let t84 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		let t85 = ceq_r(x6, t13);
		let t86 = t85 & live;
		if any(&t86) {
			let t87: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
			let t88: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
			let t89 = cat_w(lo(t87), lo(t88));
			let t90 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t89;
			let t91 = cat_w(lo(t90), hi(t90));
			let t92 = ic458e9564abea441(l, lid0, live, t91);
			let t93 = icd685fd906a1fa87(l, lid0, live, t92);
			let t94 = x0 + splat64(24u64);
			sta_u64(t94, live, t93);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					let t95 = x0 + splat64(2384u64);
					let t96 = t95 + splat64((x11 as u64).wrapping_mul(4u64));
					sta_u32(t96, live, t56);
					let t97 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			let t98 = x0 + splat64(40u64);
			let t99 = splat64(0u64);
			sta_u64(t98, live, t99);
			let t100 = x0 + splat64(32u64);
			sta_u64(t100, live, t99);
			x12 = t99;
			x13 = 0u64;
			let mut t101 = live;
			loop {
				let t102 = lt64(splat64(x13), x9);
				t101 = t101 & t102;
				if !any(&t101) { break; }
				let t103: R<4>;
				let t104 = bits(&t101);
				if t104.count_ones() <= 2 {
					let mut t105 = [0u32; 16];
					let mut t106 = t104;
					while t106 != 0 {
						let j = t106.trailing_zeros() as usize;
						t106 &= t106 - 1;
						let t107: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
						let t108 = splat64(t107 as usize as u64);
						let t109 = ic458e9564abea441(l, lid0, splat(u32::MAX), t108);
						t105[j] = vgetq_lane_u32::<0>(t109[0]);
						t105[8 + j] = vgetq_lane_u32::<0>(t109[2]);
					}
					t103 = regs4(t105);
				} else {
					let t110: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
					let t111: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
					let t112 = cat_w(lo(t110), lo(t111));
					let t113 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t112;
					let t114 = cat_w(lo(t113), hi(t113));
					t103 = ic458e9564abea441(l, lid0, t101, t114);
				}
				x14 = t103;
				x12 = x12 + x14;
				let t115 = eq64(x14, splat64(0u64));
				let t116: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 > 0u64 { u32::MAX } else { 0 }), t115[r])));
				let t117 = ge64(x12, splat64(4096u64));
				let t118 = t116 | t117;
				let t119 = t118 & t101;
				if any(&t119) {
					let t120 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t101, t120, res);
					live = live & !t101;
				}
				let t121 = t101 & live;
				if any(&t121) {
					let t122: R<4>;
					let t123 = bits(&t101);
					if t123.count_ones() <= 2 {
						let mut t124 = [0u32; 16];
						let mut t125 = t123;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t127 = splat64(t126 as usize as u64);
							let t128 = ic458e9564abea441(l, lid0, splat(u32::MAX), t127);
							t124[j] = vgetq_lane_u32::<0>(t128[0]);
							t124[8 + j] = vgetq_lane_u32::<0>(t128[2]);
						}
						t122 = regs4(t124);
					} else {
						let t129: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
						let t130: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
						let t131 = cat_w(lo(t129), lo(t130));
						let t132 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t131;
						let t133 = cat_w(lo(t132), hi(t132));
						t122 = ic458e9564abea441(l, lid0, t101, t133);
					}
					x15 = t122;
					let t134: R<2> = lo(x15);
					let t135 = x0 + splat64(2384u64);
					let t136 = x12 * splat64(4u64);
					let t137 = t135 + t136;
					sta_u32(t137, t101, t134);
					let t138 = x0 + splat64(32u64);
					let t139 = lda_u64(t138, t101);
					let t140 = t139;
					let t141 = t139 + splat64(1u64);
					sta_u64(t138, t101, t141);
					let t142 = x0 + splat64(40u64);
					let t143 = lda_u64(t142, t101);
					let t144 = x15 * x15;
					let t145 = t143 + t144;
					sta_u64(t142, t101, t145);
				}
				let t146 = t101 & live;
				let t147 = x13;
				x13 = x13.wrapping_add(1u64);
				t101 = t101 & live;
			}
			if any(&live) {
				let t148 = x0 + splat64(8u64);
				let t149 = splat64(1u64);
				sta_u64(t148, live, t149);
				let t150 = x0 + splat64(16u64);
				let t151 = splat64(18446744073709551615u64);
				sta_u64(t150, live, t151);
			}
		} else {
			let t152 = splat(2u32);
			let t153 = ceq_r(x6, t152);
			let t154 = t153 & live;
			if any(&t154) {
				let t155 = words2(live);
				for j in 0..8 { if t155[j] != 0 { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t156 = live;
				loop {
					let t157 = lt64(splat64(x17), x9);
					t156 = t156 & t157;
					if !any(&t156) { break; }
					let t158: R<4>;
					let t159 = bits(&t156);
					if t159.count_ones() <= 2 {
						let mut t160 = [0u32; 16];
						let mut t161 = t159;
						while t161 != 0 {
							let j = t161.trailing_zeros() as usize;
							t161 &= t161 - 1;
							let t162: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t163 = splat64(t162 as usize as u64);
							let t164 = ic458e9564abea441(l, lid0, splat(u32::MAX), t163);
							t160[j] = vgetq_lane_u32::<0>(t164[0]);
							t160[8 + j] = vgetq_lane_u32::<0>(t164[2]);
						}
						t158 = regs4(t160);
					} else {
						let t165: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
						let t166: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						t158 = ic458e9564abea441(l, lid0, t156, t169);
					}
					x18 = t158;
					let t170: R<4>;
					let t171 = bits(&t156);
					if t171.count_ones() <= 2 {
						let mut t172 = [0u32; 16];
						let mut t173 = t171;
						while t173 != 0 {
							let j = t173.trailing_zeros() as usize;
							t173 &= t173 - 1;
							let t174: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t175 = splat64(t174 as usize as u64);
							let t176 = ic458e9564abea441(l, lid0, splat(u32::MAX), t175);
							t172[j] = vgetq_lane_u32::<0>(t176[0]);
							t172[8 + j] = vgetq_lane_u32::<0>(t176[2]);
						}
						t170 = regs4(t172);
					} else {
						let t177: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
						let t178: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
						let t179 = cat_w(lo(t177), lo(t178));
						let t180 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t179;
						let t181 = cat_w(lo(t180), hi(t180));
						t170 = ic458e9564abea441(l, lid0, t156, t181);
					}
					let t182: R<2>;
					let t183 = bits(&t156);
					if t183.count_ones() <= 2 {
						let t184 = words4(x18);
						let mut t185 = [0u32; 8];
						let mut t186 = t183;
						while t186 != 0 {
							let j = t186.trailing_zeros() as usize;
							t186 &= t186 - 1;
							let t187 = splat64((((t184[8 + j] as u64) << 32 | t184[j] as u64) as i64) as u64);
							let t188 = ica40f2af5d38ade3(l, lid0, splat(u32::MAX), t187);
							t185[j] = vgetq_lane_u32::<0>(t188[0]);
						}
						t182 = regs2(t185);
					} else {
						t182 = ica40f2af5d38ade3(l, lid0, t156, x18);
					}
					let t189 = !t182;
					let t190 = t189 & t156;
					if any(&t190) {
						let t191 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t156, t191, res);
						live = live & !t156;
					}
					let t192 = t156 & live;
					let t193 = x17;
					x17 = x17.wrapping_add(1u64);
					t156 = t156 & live;
				}
				if any(&live) {
					let t194 = lt64(splat64(1024u64), x9);
					let t195 = ix_on(live, t1);
					let t196 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t195, 24);
					let t197: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t196[r])));
					let t198 = t194 | t197;
					let t199 = t198 & live;
					if any(&t199) {
						let t200 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t200, res);
						return res;
					}
					i588d315592b8772c(l, lid0, live, x0);
					x19 = 0u64;
					loop {
						let t201 = lt64(splat64(x19), x9);
						let t202 = t201 & live;
						if !any(&t202) { break; }
						let t203: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
						let t204: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
						let t205 = cat_w(lo(t203), lo(t204));
						let t206 = splat64((x16.as_mut_ptr() as *const u8) as usize as u64) + t205;
						let t207 = cat_w(lo(t206), hi(t206));
						x20 = ic458e9564abea441(l, lid0, live, t207);
						let t208: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
						let t209: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
						let t210 = cat_w(lo(t208), lo(t209));
						let t211 = splat64((x16.as_mut_ptr() as *const u8) as usize as u64) + t210;
						let t212 = cat_w(lo(t211), hi(t211));
						let t213 = ic458e9564abea441(l, lid0, live, t212);
						ic94eab34b068b6cd(l, lid0, live, x0, x20, t213);
						let t214 = x19;
						x19 = x19.wrapping_add(1u64);
					}
				}
			} else {
				let t215 = splat(3u32);
				let t216 = ceq_r(x6, t215);
				let t217 = t216 & live;
				if any(&t217) {
					if !(x4) {
						iebaad2b65e66b48b(l, lid0, live, x0);
					}
					x21 = splat64(0u64);
					x22 = 0u64;
					let mut t218 = live;
					loop {
						let t219 = lt64(splat64(x22), x9);
						t218 = t218 & t219;
						if !any(&t218) { break; }
						let t220: R<4>;
						let t221 = bits(&t218);
						if t221.count_ones() <= 2 {
							let mut t222 = [0u32; 16];
							let mut t223 = t221;
							while t223 != 0 {
								let j = t223.trailing_zeros() as usize;
								t223 &= t223 - 1;
								let t224: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t225 = splat64(t224 as usize as u64);
								let t226 = ic458e9564abea441(l, lid0, splat(u32::MAX), t225);
								t222[j] = vgetq_lane_u32::<0>(t226[0]);
								t222[8 + j] = vgetq_lane_u32::<0>(t226[2]);
							}
							t220 = regs4(t222);
						} else {
							let t227: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
							let t228: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
							let t229 = cat_w(lo(t227), lo(t228));
							let t230 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t229;
							let t231 = cat_w(lo(t230), hi(t230));
							t220 = ic458e9564abea441(l, lid0, t218, t231);
						}
						x23 = t220;
						x21 = x21 + x23;
						let t232 = eq64(x23, splat64(0u64));
						let t233: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x22 > 0u64 { u32::MAX } else { 0 }), t232[r])));
						let t234 = ge64(x21, splat64(8192u64));
						let t235 = t233 | t234;
						let t236 = t235 & t218;
						if any(&t236) {
							let t237 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t218, t237, res);
							live = live & !t218;
						}
						let t238 = t218 & live;
						if any(&t238) {
							let t239: R<4>;
							let t240 = bits(&t218);
							if t240.count_ones() <= 2 {
								let mut t241 = [0u32; 16];
								let mut t242 = t240;
								while t242 != 0 {
									let j = t242.trailing_zeros() as usize;
									t242 &= t242 - 1;
									let t243: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t244 = splat64(t243 as usize as u64);
									let t245 = ic458e9564abea441(l, lid0, splat(u32::MAX), t244);
									t241[j] = vgetq_lane_u32::<0>(t245[0]);
									t241[8 + j] = vgetq_lane_u32::<0>(t245[2]);
								}
								t239 = regs4(t241);
							} else {
								let t246: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
								let t247: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
								let t248 = cat_w(lo(t246), lo(t247));
								let t249 = splat64((x5.as_mut_ptr() as *const u8) as usize as u64) + t248;
								let t250 = cat_w(lo(t249), hi(t249));
								t239 = ic458e9564abea441(l, lid0, t218, t250);
							}
							let t251: R<2> = lo(t239);
							let t252 = x0 + splat64(51536u64);
							let t253 = x21 * splat64(4u64);
							let t254 = t252 + t253;
							sta_u32(t254, t218, t251);
						}
						let t255 = t218 & live;
						let t256 = x22;
						x22 = x22.wrapping_add(1u64);
						t218 = t218 & live;
					}
					if any(&live) {
						let t257 = x0 + splat64(8u64);
						let t258 = splat64(3u64);
						sta_u64(t257, live, t258);
						let t259 = x0 + splat64(16u64);
						let t260 = splat64(18446744073709551615u64);
						sta_u64(t259, live, t260);
					}
				} else {
					let t261 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t261, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t262 = ix_on(live, t1);
		let t263 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t262, 24);
		let t264 = ix_on(live, t1);
		let t265 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t264, 24);
		let t266 = ceq_r(t265, x3);
		let t267 = tst_r(t263, t263);
		let t268 = t267 & t266;
		res = bsl_r(live, t268, res);
		return res;
	}
	res
}

/// `consolidate_place_inner`.
pub(super) unsafe fn i6d07cecd63253377(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = iedefa7f9f3d1457f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	ie62ee9a1abe67071(l, lid0, t20.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `sk_few_add`.
pub(super) unsafe fn i6e10d30a7cca2746(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(16u64);
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = x0 + splat64(1360u64);
		let t5 = t4 + splat64((x3 as u64).wrapping_mul(16u64));
		let t6 = t5 + splat64(0u64.wrapping_mul(8u64));
		let t7 = lda_u64(t6, t0);
		let t8 = eq64(t7, x1);
		let t9 = t8 & t0;
		if any(&t9) {
			let t10 = x0 + splat64(1360u64);
			let t11 = t10 + splat64((x3 as u64).wrapping_mul(16u64));
			let t12 = t11 + splat64(1u64.wrapping_mul(8u64));
			let t13 = lda_u64(t12, t0);
			let t14 = t13 + splat64(x2 as u64);
			sta_u64(t12, t0, t14);
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t0, t15, res);
			live = live & !t0;
		}
		let t16 = t0 & live;
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = x0 + splat64(16u64);
		let t19 = lda_u64(t18, live);
		let t20 = eq64(t19, splat64(64u64));
		let t21 = t20 & live;
		if any(&t21) {
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t22, res);
			return res;
		}
		let t23 = x0 + splat64(1360u64);
		let t24 = x0 + splat64(16u64);
		let t25 = lda_u64(t24, live);
		let t26 = t25 * splat64(16u64);
		let t27 = t23 + t26;
		let t28 = t27 + splat64(0u64.wrapping_mul(8u64));
		sta_u64(t28, live, x1);
		let t29 = x0 + splat64(1360u64);
		let t30 = x0 + splat64(16u64);
		let t31 = lda_u64(t30, live);
		let t32 = t31 * splat64(16u64);
		let t33 = t29 + t32;
		let t34 = t33 + splat64(1u64.wrapping_mul(8u64));
		let t35 = splat64(x2 as u64);
		sta_u64(t34, live, t35);
		let t36 = x0 + splat64(16u64);
		let t37 = lda_u64(t36, live);
		let t38 = t37;
		let t39 = t37 + splat64(1u64);
		sta_u64(t36, live, t39);
		let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t40, res);
		return res;
	}
	res
}

/// `consolidate_rowsout_items_n`.
pub(super) unsafe fn i6e44251cbbdd3383(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t21 = i09079509f58307b1(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs2(t18);
		} else {
			t16 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t22 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t23 = ix_on(t14, t4);
		let t24 = ld_u32((t22.as_ptr() as *const u8) as *const u8, t23, 184);
		let t25: R<2>;
		let t26 = bits(&t14);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 8];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t30 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t29);
				t27[j] = t30;
			}
			t25 = regs2(t27);
		} else {
			t25 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t31 = t24 * t25;
		let t32: R<2>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words2(t16);
			let t35 = words2(t31);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs2(t36);
		} else {
			t32 = i82ac3939e193989a(l, lid0, t14, t16, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

