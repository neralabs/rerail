//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `stats_of`.
pub(super) unsafe fn i95f354e845394004(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 36]; 32] {
	let mut x2 = [[0u8; 36]; 32];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 32] = [[0u8; 36]; 32];
	if !any(&live) { return res; }
	let t0 = i634b67ef59769b9f(l, lid0, live, x0);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t2[j] as usize * 36));
	let t3 = ia7b2768d9569428b(l, lid0, live, x0);
	let t4 = words8(t1);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t4[j] as usize * 36));
	let t5 = i8c5794eed8137f93(l, lid0, live, x0);
	let t6 = words8(t1);
	stj_u32(live, t5, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = words8(t1);
	stj_u32(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t7[j] as usize * 36));
	let t8 = splat(6u32);
	let t9 = words8(t1);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat(2u32);
	let t11 = words8(t1);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 36));
	x3 = 0u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t12 = ix_on(live, t1);
		let t13 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t12, 36);
		let t14 = i9dc62015e99a40eb(l, lid0, live, x0, t13);
		let t15 = splat(1024u32);
		let t16 = t14 + t15;
		let t17 = splat(1u32);
		let t18 = t16 - t17;
		let t19: R<8> = R(core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-10))));
		let t20 = words8(t1);
		stj_u32(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t20[j] as usize * 36));
		let t21 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `phase_dscan`.
pub(super) unsafe fn i96253a7312e72422(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z8;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z16; 4];
	let mut live = splat(u32::MAX);
	let t0 = i52a33c8f4bf24118(l, lid0, splat(u32::MAX), x0b, x0i);
	let t1 = splat(64u32);
	let t2 = t0 + t1;
	let t3 = splat(1u32);
	let t4 = t2 - t3;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6))));
	let t5 = splat64(0u64);
	x6 = t5;
	x7 = 0u32;
	loop {
		let t6 = splat(x7);
		let t7 = clt_r(t6, x5);
		if !any(&t7) { break; }
		x8 = x2.wrapping_add(x7);
		let t8 = iota(x8);
		let t9 = clt_r(t8, x5);
		let mut t10 = Z16;
		let t11 = !t9;
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 40);
			let t17: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t18 = t16 + t17;
			let t19: R<8> = lo(t18);
			let t20 = t14 + cat_w(t19, Z8);
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = i3fc411b50277180c(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		x10_0 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_8 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		let t24 = clt_r(t8, x5);
		if any(&t24) {
			let t25 = x6 + x10_0;
			let t26 = iota(x1i);
			let t27 = ix_on(t24, t26);
			let t28 = ld_u64(x1b as *const u8, t27, 40);
			let t29 = ix_on(t24, t26);
			let t30 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t29, 40);
			let t31: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t32 = t30 + t31;
			let t33: R<8> = lo(t32);
			let t34 = t28 + cat_w(t33, Z8);
			sta_u64(t34, t24, t25);
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		let t35 = iota(x2);
		let t36 = Z8;
		let t37 = cne_r(t35, t36);
		let t38 = live & t37;
		{
			live = live & !t38;
		}
		if any(&live) {
			let t39 = iota(x1i);
			let t40 = ix_on(live, t39);
			let t41 = ld_u64(x1b as *const u8, t40, 40);
			let t42 = ix_on(live, t39);
			let t43 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = t44 * x5;
			let t46 = t43 + t45;
			let t47: R<8> = lo(t46);
			let t48 = t41 + cat_w(t47, Z8);
			sta_u64(t48, live, x6);
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = t51 + splat64(40u64);
			sta_u64(t52, live, x6);
		}
	}
}

/// `clif_rows_len`.
pub(super) unsafe fn i969149035666a32b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64) -> R<2> {
	let mut x2: u64 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = x0 + splat64_n(x2);
	let t1 = addrs_w_n(t0, live);
	x3 = ldj_u32_n(|j| (t1[j] as *const u8) as *const u8);
	res = x3;
	return res;
}

/// `doc_of`.
pub(super) unsafe fn i96e5f21a570fdd25(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 8] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any_n(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64_n(arg0 as usize as u64);
	let t1 = splat_n((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ifa34a76351e5b729(l, lid0, live, t0, t1);
	let t3 = splat64_n(arg0 as usize as u64);
	let t4 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ifa34a76351e5b729(l, lid0, live, t3, t4);
	let t6 = splat64_n(arg0 as usize as u64);
	let t7 = splat_n((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = ifa34a76351e5b729(l, lid0, live, t6, t7);
	let t9 = splat64_n(arg0 as usize as u64);
	let t10 = splat_n((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = ifa34a76351e5b729(l, lid0, live, t9, t10);
	let t12 = splat64_n(x3_0);
	let t13 = splat64_n(x3_16);
	let t14 = i2ad3b7e3ae7bf60a(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i976a101638e8adb8(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i4020ca69da67609f(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	let t5 = n32(live, 0);
	let t6 = if any_n(&t5) { ic3c3d5bf3f123ba8(l, lid0, t5, n64(t4, 0), n32(x1, 0), n32(x2, 0)) } else { Z4 };
	let t7 = n32(live, 1);
	let t8 = if any_n(&t7) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(8u32), t7, n64(t4, 1), n32(x1, 1), n32(x2, 1)) } else { Z4 };
	let t9 = n32(live, 2);
	let t10 = if any_n(&t9) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(16u32), t9, n64(t4, 2), n32(x1, 2), n32(x2, 2)) } else { Z4 };
	let t11 = n32(live, 3);
	let t12 = if any_n(&t11) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(24u32), t11, n64(t4, 3), n32(x1, 3), n32(x2, 3)) } else { Z4 };
	res = j64([t6, t8, t10, t12]);
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i979816b13ea078a6(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>) -> R<8> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: R<8> = lo(x2);
	let t7 = t5 + cat_w(t6, Z8);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: R<8> = lo(x4);
			let t28 = t26 + cat_w(t27, Z8);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z8;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47 = n32(t42, 0);
		let t48 = if any_n(&t47) { i678da9e51b2a9f71(l, lid0, t47, n64(t44, 0), n32(x2, 0), n32(t46, 0), 4u32) } else { Z2 };
		let t49 = n32(t42, 1);
		let t50 = if any_n(&t49) { i678da9e51b2a9f71(l, lid0.wrapping_add(8u32), t49, n64(t44, 1), n32(x2, 1), n32(t46, 1), 4u32) } else { Z2 };
		let t51 = n32(t42, 2);
		let t52 = if any_n(&t51) { i678da9e51b2a9f71(l, lid0.wrapping_add(16u32), t51, n64(t44, 2), n32(x2, 2), n32(t46, 2), 4u32) } else { Z2 };
		let t53 = n32(t42, 3);
		let t54 = if any_n(&t53) { i678da9e51b2a9f71(l, lid0.wrapping_add(24u32), t53, n64(t44, 3), n32(x2, 3), n32(t46, 3), 4u32) } else { Z2 };
		let t55 = j32([t48, t50, t52, t54]);
		x5 = bsl_r(t42, t55, x5);
		x4 = bsl_r(t42, t55, x4);
		let t56 = splat(4294967295u32);
		let t57 = ceq_r(x4, t56);
		let t58 = t42 & t57;
		{
			res = bsl_r(t58, t56, res);
			live = live & !t58;
		}
	}
	if any(&live) {
		let t59 = ix_on(live, t0);
		let t60 = ld_u64(x0b as *const u8, t59, 24);
		let t61 = n32(live, 0);
		let t62 = if any_n(&t61) { ia541472ef2e68ac1(l, lid0, t61, n64(t60, 0), n32(x3, 0), n32(x4, 0)) } else { Z2 };
		let t63 = n32(live, 1);
		let t64 = if any_n(&t63) { ia541472ef2e68ac1(l, lid0.wrapping_add(8u32), t63, n64(t60, 1), n32(x3, 1), n32(x4, 1)) } else { Z2 };
		let t65 = n32(live, 2);
		let t66 = if any_n(&t65) { ia541472ef2e68ac1(l, lid0.wrapping_add(16u32), t65, n64(t60, 2), n32(x3, 2), n32(x4, 2)) } else { Z2 };
		let t67 = n32(live, 3);
		let t68 = if any_n(&t67) { ia541472ef2e68ac1(l, lid0.wrapping_add(24u32), t67, n64(t60, 3), n32(x3, 3), n32(x4, 3)) } else { Z2 };
		x6 = j32([t62, t64, t66, t68]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t69 = splat(4294967295u32);
		let t70 = ceq_r(x6, t69);
		let t71 = live & t70;
		{
			res = bsl_r(t71, t69, res);
			live = live & !t71;
		}
		if any(&live) {
			let t72 = splat(55296u32);
			let t73 = cge_r(x6, t72);
			let t74 = splat(56320u32);
			let t75 = clt_r(x6, t74);
			let t76 = t73 & t75;
			let t77 = splat(1u32);
			let t78 = x5 + t77;
			let t79 = ix_on(live, t0);
			let t80 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t79, 24);
			let t81 = clt_r(t78, t80);
			let t82 = t76 & t81;
			let t83 = ix_on(live, t0);
			let t84 = ld_u64(x0b as *const u8, t83, 24);
			let t85: R<8> = lo(x5);
			let t86 = t84 + cat_w(t85, Z8);
			let t87 = lda_u8(t86, live);
			let t88 = splat(92i32 as u32);
			let t89 = ceq_r(t87, t88);
			let t90 = t82 & t89;
			let t91 = ix_on(live, t0);
			let t92 = ld_u64(x0b as *const u8, t91, 24);
			let t93 = x5 + t77;
			let t94: R<8> = lo(t93);
			let t95 = t92 + cat_w(t94, Z8);
			let t96 = lda_u8(t95, live);
			let t97 = splat(117i32 as u32);
			let t98 = ceq_r(t96, t97);
			let t99 = t90 & t98;
			let t100 = live & t99;
			if any(&t100) {
				let t101 = ix_on(t100, t0);
				let t102 = ld_u64(x0b as *const u8, t101, 24);
				let t103 = splat(2u32);
				let t104 = x5 + t103;
				let t105 = ix_on(t100, t0);
				let t106 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t105, 24);
				let t107 = n32(t100, 0);
				let t108 = if any_n(&t107) { i678da9e51b2a9f71(l, lid0, t107, n64(t102, 0), n32(t104, 0), n32(t106, 0), 4u32) } else { Z2 };
				let t109 = n32(t100, 1);
				let t110 = if any_n(&t109) { i678da9e51b2a9f71(l, lid0.wrapping_add(8u32), t109, n64(t102, 1), n32(t104, 1), n32(t106, 1), 4u32) } else { Z2 };
				let t111 = n32(t100, 2);
				let t112 = if any_n(&t111) { i678da9e51b2a9f71(l, lid0.wrapping_add(16u32), t111, n64(t102, 2), n32(t104, 2), n32(t106, 2), 4u32) } else { Z2 };
				let t113 = n32(t100, 3);
				let t114 = if any_n(&t113) { i678da9e51b2a9f71(l, lid0.wrapping_add(24u32), t113, n64(t102, 3), n32(t104, 3), n32(t106, 3), 4u32) } else { Z2 };
				x7 = j32([t108, t110, t112, t114]);
				let t115 = ceq_r(x7, t69);
				let mut t116 = Z8;
				let t117 = t100 & t115;
				let t118 = t100 & !t115;
				{
					t116 = bsl_r(t117, t69, t116);
				}
				if any(&t118) {
					let t119 = ix_on(t118, t0);
					let t120 = ld_u64(x0b as *const u8, t119, 24);
					let t121 = x5 + t103;
					let t122: R<8>;
					let t123 = bits(&t118);
					if t123.count_ones() <= 2 {
						let t124 = words16(t120);
						let t125 = words8(t121);
						let t126 = words8(x7);
						let mut t127 = [0u32; 32];
						let mut t128 = t123;
						while t128 != 0 {
							let j = t128.trailing_zeros() as usize;
							t128 &= t128 - 1;
							let t129 = splat64((((t124[32 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8) as usize as u64);
							let t130 = splat(t125[j]);
							let t131 = splat(t126[j]);
							let t132 = splat(u32::MAX);
							let t133 = n32(t132, 0);
							let t134 = if any_n(&t133) { ia541472ef2e68ac1(l, lid0, t133, n64(t129, 0), n32(t130, 0), n32(t131, 0)) } else { Z2 };
							let t135 = n32(t132, 1);
							let t136 = if any_n(&t135) { ia541472ef2e68ac1(l, lid0.wrapping_add(8u32), t135, n64(t129, 1), n32(t130, 1), n32(t131, 1)) } else { Z2 };
							let t137 = n32(t132, 2);
							let t138 = if any_n(&t137) { ia541472ef2e68ac1(l, lid0.wrapping_add(16u32), t137, n64(t129, 2), n32(t130, 2), n32(t131, 2)) } else { Z2 };
							let t139 = n32(t132, 3);
							let t140 = if any_n(&t139) { ia541472ef2e68ac1(l, lid0.wrapping_add(24u32), t139, n64(t129, 3), n32(t130, 3), n32(t131, 3)) } else { Z2 };
							let t141 = j32([t134, t136, t138, t140]);
							t127[j] = vgetq_lane_u32::<0>(t141[0]);
						}
						t122 = regs8(t127);
					} else {
						let t142 = n32(t118, 0);
						let t143 = if any_n(&t142) { ia541472ef2e68ac1(l, lid0, t142, n64(t120, 0), n32(t121, 0), n32(x7, 0)) } else { Z2 };
						let t144 = n32(t118, 1);
						let t145 = if any_n(&t144) { ia541472ef2e68ac1(l, lid0.wrapping_add(8u32), t144, n64(t120, 1), n32(t121, 1), n32(x7, 1)) } else { Z2 };
						let t146 = n32(t118, 2);
						let t147 = if any_n(&t146) { ia541472ef2e68ac1(l, lid0.wrapping_add(16u32), t146, n64(t120, 2), n32(t121, 2), n32(x7, 2)) } else { Z2 };
						let t148 = n32(t118, 3);
						let t149 = if any_n(&t148) { ia541472ef2e68ac1(l, lid0.wrapping_add(24u32), t148, n64(t120, 3), n32(t121, 3), n32(x7, 3)) } else { Z2 };
						t122 = j32([t143, t145, t147, t149]);
					}
					t116 = bsl_r(t118, t122, t116);
				}
				x8 = t116;
				let t150 = cge_r(x8, t74);
				let t151 = splat(57344u32);
				let t152 = clt_r(x8, t151);
				let t153 = t150 & t152;
				let t154 = t100 & t153;
				if any(&t154) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t154, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
					let t155 = x6 - t72;
					let t156: R<8> = R(core::array::from_fn(|r| vshlq_u32(t155[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t157 = splat(65536u32);
					let t158 = t157 + t156;
					let t159 = x8 - t74;
					let t160 = t158 + t159;
					res = bsl_r(t154, t160, res);
					live = live & !t154;
				}
			}
			if any(&live) {
				let t161 = i013be842b569b9f4(l, lid0, live, x6);
				let mut t162 = Z8;
				let t163 = live & t161;
				let t164 = live & !t161;
				{
					t162 = bsl_r(t163, x6, t162);
				}
				{
					t162 = bsl_r(t164, t69, t162);
				}
				res = bsl_r(live, t162, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `cache_hash`.
pub(super) unsafe fn i98b638a5495a07ea(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: &mut [R<2>; 4]) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = splat64_n(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat_n(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t4: R<2> = lo_n((*x2)[t3]);
		let t5 = shl64_n(cat_w_n(t4, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		let t6 = x3 | t5;
		x3 = bsl_w_n(t0, t6, x3);
		let t7 = t0 & live;
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t9: R<2> = lo_n(x1);
	let t10 = shl64_n(cat_w_n(t9, Z2), 40u64 as u32);
	let t11: R<2> = lo_n(x0);
	let t12 = cat_w_n(t11, Z2) ^ t10;
	x5 = t12 * splat64_n(11400714819323198485u64);
	let t13 = x3 * splat64_n(14029467366897019727u64);
	x5 = x5 ^ t13;
	let t14 = shr64_n(x5, 29u64 as u32);
	x5 = x5 ^ t14;
	let t15 = shr64_n(x5, 32u64 as u32);
	res = lo_n(t15);
	return res;
}

/// `phase_ixmarks`.
pub(super) unsafe fn i99281ff9dc12412f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = iota_n(x2i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on_n(live, t0);
	let t5 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	x7 = i5933340d865e3407(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = id524327782914069(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = live & t7;
	{
		live = live & !t8;
	}
	if any_n(&live) {
		let t9 = iota_n(x1i);
		let t10 = ix_on_n(live, t9);
		let t11 = ld_u64_n(x1b as *const u8, t10, 40);
		let t12 = splat_n(4u32);
		let t13 = t12 * x4;
		let t14 = x3 + t13;
		let t15: R<2> = lo_n(t14);
		let t16 = t11 + cat_w_n(t15, Z2);
		let t17 = addrs_w_n(t16, live);
		x8 = ldj_u32_n(|j| (t17[j] as *const u8) as *const u8);
		let t18 = ix_on_n(live, t9);
		let t19 = ld_u64_n(x1b as *const u8, t18, 40);
		let t20 = ix_on_n(live, t9);
		let t21 = ld_u32_n(x1b.wrapping_add(20u64 as usize) as *const u8, t20, 40);
		let t22 = splat_n(8u32);
		let t23 = t22 * x8;
		let t24 = t21 + t23;
		let t25: R<2> = lo_n(t24);
		let t26 = t19 + cat_w_n(t25, Z2);
		let t27 = addrs_w_n(t26, live);
		x9 = ldj_u64_n(|j| (t27[j] as *const u8) as *const u8);
		let t28 = splat_n(32u32);
		let t29 = x7 + t28;
		let t30 = ie7218ad1dca5d62b(l, lid0, live, x0, t29, 4u32);
		let t31: R<2> = lo_n(x9);
		let t32 = ix_on_n(live, t0);
		let t33 = ld_u32_n(x2b.wrapping_add(196u64 as usize) as *const u8, t32, 200);
		let t34 = splat_n(1u32);
		let t35 = t33 - t34;
		let t36 = t31 & t35;
		let t37 = t12 * t36;
		let t38 = t30 + t37;
		let t39: R<2> = lo_n(t38);
		let t40 = x0 + cat_w_n(t39, Z2);
		let t41 = addrs_w_n(t40, live);
		x10 = ldj_u32_n(|j| (t41[j] as *const u8) as *const u8);
		let t42 = shr64_n(x9, 32u64 as u32);
		let t43: R<2> = lo_n(t42);
		let t44 = splat_n(!1u32);
		x11 = t43 & t44;
		x12 = x6;
		let mut t45 = live;
		let mut t46 = Z2;
		loop {
			let t47 = cgt_r(x12, x10);
			let t48 = x12 + t22;
			let t49 = cgt_r(t48, x6);
			let t50 = t47 & t49;
			t45 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t45[r], t46[r]), t50[r])));
			if !any_n(&t45) { break; }
			let mut t51 = Z2;
			let t52 = ix_on_n(t45, t9);
			let t53 = ld_u64_n(x1b as *const u8, t52, 40);
			let t54 = ix_on_n(t45, t0);
			let t55 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t54, 200);
			let t56 = x5 * t55;
			let t57 = t56 + x12;
			let t58 = t57 - t34;
			let t59 = t12 * t58;
			let t60 = x3 + t59;
			let t61: R<2> = lo_n(t60);
			let t62 = t53 + cat_w_n(t61, Z2);
			let t63 = addrs_w_n(t62, t45);
			x13 = ldj_u32_n(|j| (t63[j] as *const u8) as *const u8);
			let t64 = ix_on_n(t45, t9);
			let t65 = ld_u64_n(x1b as *const u8, t64, 40);
			let t66 = ix_on_n(t45, t9);
			let t67 = ld_u32_n(x1b.wrapping_add(20u64 as usize) as *const u8, t66, 40);
			let t68 = t22 * x13;
			let t69 = t67 + t68;
			let t70: R<2> = lo_n(t69);
			let t71 = t65 + cat_w_n(t70, Z2);
			let t72 = addrs_w_n(t71, t45);
			let t73 = ldj_u64_n(|j| (t72[j] as *const u8) as *const u8);
			let t74 = shr64_n(t73, 32u64 as u32);
			let t75: R<2> = lo_n(t74);
			let t76 = splat_n(!1u32);
			let t77 = t75 & t76;
			let t78 = cne_r(t77, x11);
			let t79 = t45 & t78;
			if any_n(&t79) {
				t51 = t51 | t79;
			}
			let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t45[r], live[r]), t46[r]), t51[r])));
			if any_n(&t80) {
				let t81 = ix_on_n(t80, t0);
				let t82 = ld_u32_n(x2b.wrapping_add(184u64 as usize) as *const u8, t81, 200);
				let t83 = ix_on_n(t80, t0);
				let t84 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t83, 200);
				let mut t85x = [0u32; 8];
				let mut t85y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t85x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t85y.as_mut_ptr().add(4 * r), t84[r]); }
				for j in 0..8 { t85x[j] = (t85x[j] as u32).checked_rem(t85y[j] as u32).unwrap_or(0) as u32; }
				let t86: R<2> = R([vld1q_u32(t85x.as_ptr().add(0)), vld1q_u32(t85x.as_ptr().add(4))]);
				let t87 = ix_on_n(t80, t0);
				let t88 = ld_u32_n(x2b.wrapping_add(188u64 as usize) as *const u8, t87, 200);
				let mut t89x = [0u32; 8];
				let mut t89y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t89x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t89y.as_mut_ptr().add(4 * r), t88[r]); }
				for j in 0..8 { t89x[j] = (t89x[j] as u32).checked_rem(t89y[j] as u32).unwrap_or(0) as u32; }
				let t90: R<2> = R([vld1q_u32(t89x.as_ptr().add(0)), vld1q_u32(t89x.as_ptr().add(4))]);
				let t91: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t92: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t93 = cat_w_n(lo_n(t91), lo_n(t92));
				let t94 = splat64_n(x2b.wrapping_add(24u64 as usize) as usize as u64) + t93;
				let t95 = cat_w_n(lo_n(t94), hi_n(t94));
				let t96: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t97: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t98 = cat_w_n(t96, t97);
				let t99 = t95 + t98;
				let t100: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t101: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t102 = cat_w_n(lo_n(t100), lo_n(t101));
				let t103 = splat64_n(x2b.wrapping_add(4u64 as usize) as usize as u64) + t102;
				let t104 = cat_w_n(lo_n(t103), hi_n(t103));
				let t105: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
				let t106: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
				let t107 = cat_w_n(t105, t106);
				let t108 = t104 + t107;
				let t109 = addrs_w_n(t108, t80);
				let t110 = ldj_u32_n(|j| (t109[j] as *const u8) as *const u8);
				let t111 = i31062641076cfc29(l, lid0, t80, x0, t82, t86, t90, t99, t110);
				let t112 = t80 & t111;
				{
					let t113 = splat_n(48u32);
					let t114 = x7 + t113;
					let t115 = ie7218ad1dca5d62b(l, lid0, t112, x0, t114, 4u32);
					let t116 = t12 * x6;
					let t117 = t115 + t116;
					let t118: R<2> = lo_n(t117);
					let t119 = x0 + cat_w_n(t118, Z2);
					let t120 = addrs_w_n(t119, t112);
					let t121 = ldj_u32_n(|j| (t120[j] as *const u8) as *const u8);
					let t122 = t121 | t34;
					sta_u32_n(t119, t112, t122);
				}
				t46 = t46 | t80;
			}
			let t123: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t45[r], live[r]), t46[r])));
			let t124 = x12;
			x12 = x12 + t123;
		}
	}
}

/// `consolidate_seal_inner`.
pub(super) unsafe fn i992d9f1eb22fb24b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		let t21 = i5cfecb026ac751a9(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = !t21;
		let t23 = live & t22;
		if any_n(&t23) {
			i400d96256180d047(l, lid0, t23, t10.as_ptr() as *const u8, 0u32, x12);
		}
		let t24 = splat64_n(arg0 as usize as u64);
		let t25 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t26 = ifa34a76351e5b729(l, lid0, live, t24, t25);
		icd7f2d6a95613d2b(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, t26);
	}
}

/// `square_map_items_inner`.
pub(super) unsafe fn i99e0d4da7c161753(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i8b7c5e92f5398ab1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_rank_items_inner`.
pub(super) unsafe fn i9aaac0987fcd56db(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i5f904f1d00afe570(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_counted`.
pub(super) unsafe fn i9af866a05525e531(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = ib41dfc87a221e6a4(l, lid0, live, &mut (*x0), x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<8> = t1;
	if any(&t2) {
		let t4 = ifec192ab083c911d(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `consolidate_stats_items_n`.
pub(super) unsafe fn i9b066c806f799f32(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = i95f354e845394004(l, lid0, t14, x8, t16);
		let t18: R<8>;
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t23 = iea4e7107905ef956(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i315b21c8ed3259c4(l, lid0, t14, t17.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `merge_ranks_inner`.
pub(super) unsafe fn i9c35faa3292235bb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on_n(live, t14);
		let t28 = ld_u32_n((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iec4d307925780fa8(l, lid0, live, t23, t25, t30);
		let t32 = ix_on_n(live, t14);
		let t33 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = t33 + splat64_n(20u64);
		let t35 = addrs_w_n(t34, live);
		let t36 = ldj_u32_n(|j| (t35[j] as *const u8) as *const u8);
		let t37 = clt_r(x9, t36);
		let t38 = live & t37;
		if any_n(&t38) {
			i3967a42e58150568(l, lid0, t38, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t39 = i664ac232a0ea22b6(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any_n(&t41) {
			let t42 = ix_on_n(t41, t14);
			let t43 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on_n(t41, t14);
			let t45 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t44, 64);
			let t46 = ic58ec1d10c6dd736(l, lid0, t41, t17.as_ptr() as *const u8, 0u32);
			let t47 = i664ac232a0ea22b6(l, lid0, t41, t17.as_ptr() as *const u8, 0u32);
			let t48 = i608e53cc518809b9(l, lid0, t41, t46.as_ptr() as *const u8, 0u32, t47, x9);
			let t49 = splat_n(4u32);
			let t50 = t49 * t48;
			let t51 = t45 + t50;
			let t52: R<2> = lo_n(t51);
			let t53 = t43 + cat_w_n(t52, Z2);
			sta_u32_n(t53, t41, x9);
		}
		let t54 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t55 = ix_on_n(live, t14);
		let t56 = ld_u32_n((t54.as_ptr() as *const u8) as *const u8, t55, 184);
		let t57 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t58 = t56 * t57;
		let t59 = clt_r(x9, t58);
		let t60 = live & t59;
		if any_n(&t60) {
			let t61 = ix_on_n(t60, t14);
			let t62 = ld_u64_n((t31.as_ptr() as *const u8) as *const u8, t61, 40);
			let t63 = ix_on_n(t60, t14);
			let t64 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t63, 40);
			let t65 = ic54027f278cd81cb(l, lid0, t60, t10.as_ptr() as *const u8, 0u32, x12);
			let t66 = i8cc825221030d972(l, lid0, t60, t31.as_ptr() as *const u8, 0u32, t65.as_ptr() as *const u8, 0u32);
			let t67 = id058d267485aff29(l, lid0, t60, t10.as_ptr() as *const u8, 0u32);
			let t68 = ix_on_n(t60, t14);
			let t69 = ld_u32_n((t67.as_ptr() as *const u8) as *const u8, t68, 184);
			let t70 = if378b687cd2e3c0b(l, lid0, t60, t17.as_ptr() as *const u8, 0u32);
			let t71 = t69 * t70;
			let t72 = i637c584a7f4a764b(l, lid0, t60, t66.as_ptr() as *const u8, 0u32, t71, x9);
			let t73 = splat_n(4u32);
			let t74 = t73 * t72;
			let t75 = t64 + t74;
			let t76: R<2> = lo_n(t75);
			let t77 = t62 + cat_w_n(t76, Z2);
			sta_u32_n(t77, t60, x9);
		}
	}
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn i9ca2d59eba7ec6f2(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat_n(1u32);
	let t1 = x0 + t0;
	let t2 = splat_n(4u32);
	let t3 = t2 * t1;
	let t4 = splat_n(400u32);
	res = t4 + t3;
	return res;
}

/// `text_ok`.
pub(super) unsafe fn i9d542d4e99be6826(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	x1 = ld_u32_n(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i0c98d4eda66cb0ea(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z2;
		let t5 = cne_r(t3, t4);
		t2 = t2 & t5;
		if !any_n(&t2) { break; }
		let t6 = splat_n(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = t2 & t7;
		{
			let t9 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		t2 = t2 & live;
	}
	if any_n(&live) {
		let t10 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `delta_set_grid`.
pub(super) unsafe fn i9d87fe6f1590986e(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(31);
		let t3 = words8(x2);
		t1 = { let j = t2; t3[j] };
	} else {
		let t4 = splat(32u32);
		let t5 = x2 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8: R<8> = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-5))));
		let t9 = (bits(&live).trailing_zeros() as usize).min(31);
		let t10 = words8(t8);
		t1 = { let j = t9; t10[j] };
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_digests_items_inner`.
pub(super) unsafe fn i9d96b2ca8fde3835(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = iea51d019b17d9400(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rel_own_len`.
pub(super) unsafe fn i9dc62015e99a40eb(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = Z8;
	let t3 = t1 + t2;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	res = lda_u32(t5, live);
	return res;
}

/// `rr_child`.
pub(super) unsafe fn i9e05db1d00fabc20(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1: R<8>, x2: u32) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x3 = i45572fdcc89739d3(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i6e1b300884578674(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i877cf677516adb12(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `cache_index_room`.
pub(super) unsafe fn i9e268f55539027ac(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = i2e498b993849e592(l, lid0, live, x0);
	let t1 = splat_n(2u32);
	x1 = t1 * t0;
	let t2 = i8dd717812c135b39(l, lid0, live, x0);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat_n(16u32);
		let t7 = cgt_r(x1, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x1, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = splat_n(4u32);
		let t12 = t11 * t8;
		let t13 = splat_n(32u32);
		let t14 = t13 + t12;
		t3 = bsl_r(t4, t14, t3);
	}
	{
		let t15 = Z2;
		t3 = bsl_r(t5, t15, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn i9ef7f3f59158e0ea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	x4 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat_n(4u32);
	let t1 = x6 * t0;
	let t2 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo_n(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo_n(t5);
	let t6 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 4u32);
	let t7 = splat_n(255u32);
	let t8 = t6 + t7;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t9 = x6 * t0;
	let t10 = x9 - t9;
	x10 = if09668606600aa7b(l, lid0, live, t0, t10);
	let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t12 = splat_n(3u32);
	x11 = t11 & t12;
	let t13 = Z2;
	let t14 = ceq_r(x11, t13);
	let mut t15 = Z2;
	let t16 = live & t14;
	let t17 = live & !t14;
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any_n(&t17) {
		let t18 = splat_n(1u32);
		let t19 = x11 - t18;
		let t20 = splat_n(2u32);
		let t21 = t20 * t19;
		let t22 = x7 + t21;
		let t23 = if09668606600aa7b(l, lid0, t17, t22, x8);
		let t24 = ia7613f733d9c5a8f(l, lid0, t17, x0, x1, x4, t23, 2u32);
		let t25: R<2> = lo_n(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat_n(2u32);
	let t27 = t26 * x11;
	let t28 = x7 + t27;
	let t29 = if09668606600aa7b(l, lid0, live, t28, x8);
	let t30 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, x4, t29, 2u32);
	x13 = lo_n(t30);
	let t31 = t26 * x10;
	x14 = x7 + t31;
	x15 = x3 & t7;
	x16 = 9259542123273814144u64;
	let t32: R<2> = lo_n(x15);
	x17 = cat_w_n(t32, Z2) * splat64_n(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		let t34 = clt_r(x19, x13);
		t33 = t33 & t34;
		if !any_n(&t33) { break; }
		let t35 = x14 + x19;
		let t36 = if09668606600aa7b(l, lid0, t33, t35, x8);
		x20 = ia7613f733d9c5a8f(l, lid0, t33, x0, x1, x4, t36, 8u32);
		let t37 = x20 | splat64_n(x16);
		let t38 = x17 & splat64_n(!x16);
		x21 = t37 - t38;
		let t39: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t40 = t39 & x17;
		let t41 = x20 ^ x17;
		let t42 = !t41;
		let t43 = !x21;
		let t44 = t42 & t43;
		let t45 = t40 | t44;
		x22 = splat64_n(x16) & t45;
		x23 = x13 - x19;
		let t46 = splat_n(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = Z4;
		let t49 = t33 & t47;
		let t50 = t33 & !t47;
		{
			t48 = bsl_w_n(t49, x22, t48);
		}
		{
			let t51 = t46 * x23;
			let t52: R<2> = lo_n(t51);
			let t53 = shlv64_n(splat64_n(1u64), t52);
			let t54 = t53 - splat64_n(1u64);
			let t55 = x22 & t54;
			t48 = bsl_w_n(t50, t55, t48);
		}
		let t56 = i4b09f1674e15d1ae(l, lid0, t33, t48);
		let t57 = x18 + t56;
		x18 = bsl_r(t33, t57, x18);
		let t58 = t33 & live;
		x19 = x19 + t46;
	}
	x12 = x18;
	let t59 = i7bed50cfe53c3a5b(l, lid0, live, x0, x1, 16u32);
	let t60: R<2> = R(core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t61 = splat_n(15u32);
	x24 = t60 & t61;
	let t62 = splat_n(1u32);
	let t63 = x10 - t62;
	let t64 = t26 * t63;
	let t65 = x7 + t64;
	let t66 = if09668606600aa7b(l, lid0, live, t65, x8);
	let t67 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, x4, t66, 2u32);
	x25 = lo_n(t67);
	let t68 = x14 + x25;
	let t69 = x12 * x24;
	let t70 = t68 + t69;
	x26 = if09668606600aa7b(l, lid0, live, t70, x8);
	let t71 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t72 = ifa9cf8877dd303da(l, lid0, live, x24);
	res = t71 & t72;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i9f8aedad9695dfc1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: &mut R<8>, x4: R<8>, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[t3] & t4;
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z8;
		let t9 = t7 + t8;
		let t10: R<8> = lo(t9);
		let t11 = x0 + cat_w(t10, Z8);
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<8>; 1]))[t12], t13);
		let mut t15 = Z8;
		let t16 = live & t14;
		let t17 = live & !t14;
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = x2 + t20;
		let t22 = splat(4u32);
		let t23 = t21 + t22;
		let t24: R<8> = lo(t23);
		let t25 = x0 + cat_w(t24, Z8);
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = x1 + t27;
	let t29: R<8> = lo(t28);
	let t30 = x0 + cat_w(t29, Z8);
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = x1 + t32;
	let t34: R<8> = lo(t33);
	let t35 = x0 + cat_w(t34, Z8);
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = x1 + t36;
	let t38 = n32(live, 0);
	if any_n(&t38) { i6501d1d3d2655951(l, lid0, t38, n64(x0, 0), n32(t37, 0), n32(x2, 0), n32(x4, 0), 8u32); }
	let t39 = n32(live, 1);
	if any_n(&t39) { i6501d1d3d2655951(l, lid0.wrapping_add(8u32), t39, n64(x0, 1), n32(t37, 1), n32(x2, 1), n32(x4, 1), 8u32); }
	let t40 = n32(live, 2);
	if any_n(&t40) { i6501d1d3d2655951(l, lid0.wrapping_add(16u32), t40, n64(x0, 2), n32(t37, 2), n32(x2, 2), n32(x4, 2), 8u32); }
	let t41 = n32(live, 3);
	if any_n(&t41) { i6501d1d3d2655951(l, lid0.wrapping_add(24u32), t41, n64(x0, 3), n32(t37, 3), n32(x2, 3), n32(x4, 3), 8u32); }
}

/// `merge_sketch_inner`.
pub(super) unsafe fn i9fce369583187e9e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z8; 2];
	let mut x17 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t26, t27);
	i24af1159cbc081bc(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `parts_get`.
pub(super) unsafe fn ia0d700dcf43897d7(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	res = lda_u64(t5, live);
	return res;
}

/// `merge_passes_inner`.
pub(super) unsafe fn ia109c51bd5c50fac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [Z2; 4];
	let [mut x12, mut x11_0] = [Z4; 2];
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = ix_on_n(live, t14);
		x11_0 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w_n(x11_0, live);
		let t20 = ix_on_n(live, t14);
		x11_16 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on_n(live, t14);
		x11_20 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64_n(arg0 as usize as u64);
		let t23 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t22, t23);
		let t24 = addrs_w_n(x12, live);
		let t25 = ix_on_n(live, t14);
		let t26 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 40);
		iecae651861231d96(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
}

/// `text_in`.
pub(super) unsafe fn ia11d80a9c3b6acfe(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> [[u8; 24]; 32] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z8; 2];
	let mut x3_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x3_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x3_0, live);
	let t1 = Z8;
	x3_8 = t1;
	x3_12 = t1;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	let t2 = addrs_w(x3_0, live);
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t3 = [[0u8; 24]; 32];
	let t4 = words16(x3_0);
	let t5 = words8(x3_8);
	let t6 = words8(x3_12);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t6[j]); (t3[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t3[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t3[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t3[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn ia12724bd97b04020(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i13ddd3bb119ed685(l, lid0, live, x0b, x0i, x1);
	let t0 = splat_n(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = iota_n(x0i);
		let t5 = ix_on_n(live, t4);
		let t6 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = if7e9a9d8c599d6f9(l, lid0, live, t6);
		let t8 = ix_on_n(live, t4);
		let t9 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat_n(5u32);
		let t11 = ic3c3d5bf3f123ba8(l, lid0, live, t9, x3, t10);
		let t12: R<2> = lo_n(t11);
		x4 = t7 + t12;
		let t13 = ix_on_n(live, t4);
		let t14 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat_n(3u32);
		let t16 = ic3c3d5bf3f123ba8(l, lid0, live, t14, x3, t15);
		x5 = lo_n(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any_n(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on_n(t17, t4);
			let t21 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			i1128ea1dabd7c2c5(l, lid0, t17, t21, 1u32);
			let t22 = ix_on_n(t17, t4);
			let t23 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat_n(1u32);
			let t25 = ic3c3d5bf3f123ba8(l, lid0, t17, t23, x8, t24);
			let t26: R<2> = lo_n(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<2> = t32;
		if any_n(&t33) {
			let t35 = ix_on_n(t33, t4);
			let t36 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat_n(1u32);
			let t38 = ic3c3d5bf3f123ba8(l, lid0, t33, t36, x6, t37);
			let t39: R<2> = lo_n(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `sk_page_at`.
pub(super) unsafe fn ia1ba9a3817b3abe4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>) -> R<8> {
	let mut x2 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	x2 = x1 - t1;
	let t2 = x0 + splat64(24u64);
	let t3 = lda_u64(t2, live);
	let t4 = ge64s(x1, t3);
	let t5 = ge64s(x2, splat64(0i64 as u64));
	let t6 = t4 & t5;
	let t7 = lt64s(x2, splat64(4096i64 as u64));
	let t8 = t6 & t7;
	let mut t9 = Z8;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12: R<8> = lo(x2);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = splat(4294967295u32);
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `named_row`.
pub(super) unsafe fn ia1d3e9a9a1596dd3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [[0u8; 12]; 8];
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 6] = [Z2; 6];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
	let t1 = splat_n(a0);
	let t2 = iota_n(0u32);
	let t3 = words2(t2);
	stj_u32_n(live, t1, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 12));
	let t4 = splat_n(a1);
	let t5 = words2(t2);
	stj_u32_n(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 12));
	let t6 = splat_n(a2);
	let t7 = words2(t2);
	stj_u32_n(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 12));
	x5 = Z2;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t8 = ix_on_n(live, t2);
			let t9 = ld_u32_n((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 12);
			let t10 = splat_n(x8);
			let t11 = t9 + t10;
			let t12 = splat64_n(arg0 as usize as u64);
			let t13 = splat_n(a3 as u32);
			let t14 = idfcb48ff7d8e4552(l, lid0, live, t12, t13, x2, t11);
			let t15 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t15] = bsl_w_n(live, t14, x7[t15]);
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = a4 as u32;
		let t18 = i197fcba9540b6273(l, lid0, live, arg0, t17, &mut x7, &mut x9);
		let t19 = live & t18;
		{
			let t20 = splat_n(1u32.wrapping_shl(x6 as u32));
			let t21 = x5 | t20;
			x5 = bsl_r(t19, t21, x5);
			let t22 = iota_n(x3i);
			let t23 = words2(t22);
			stj_u32_n(t19, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t23[j] as usize * 12));
		}
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `merge_digests_items_inner`.
pub(super) unsafe fn ia1db0201caad0749(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = ib0af1c21bfeef0ca(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_args`.
pub(super) unsafe fn ia26768c5565dfba8(l: &Launch, lid0: u32, k: R<8>, x0: &mut [R<16>; 25], x1b: *const u8, x1i: u32, x2: R<8>, x3: R<16>, x4: R<8>, x5: &mut R<8>) -> R<8> {
	let mut x8 = [[0u8; 48]; 32];
	let [mut x7, mut x9] = [Z8; 2];
	let mut x6 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x6 = splat64(0i64 as u64);
	x7 = i45572fdcc89739d3(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x7, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let mut t3 = Z8;
		let t4 = i9af866a05525e531(l, lid0, t0, &mut (*x0), x7);
		let t5 = !t4;
		let t6 = t0 & t5;
		if any(&t6) {
			t3 = t3 | t6;
		}
		let t7: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r])));
		if any(&t7) {
			loop {
				let t8 = words8(t7);
				for j in 0..32 { if t8[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t9 = iota(0u32);
				let t10 = words8(t9);
				stj_u64(t7, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
				let t11 = cat_w(lo(x2), Z8);
				let t12 = words8(t9);
				stj_u64(t7, t11, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
				let t13 = words8(t9);
				stj_u64(t7, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
				let t14 = splat64(((-1i32) as i64) as u64);
				let t15 = words8(t9);
				stj_u64(t7, t14, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
				let t16 = x6 + splat64(1i64 as u64);
				let t17 = x6;
				x6 = bsl_w(t7, t16, x6);
				let t18 = words8(t9);
				stj_u64(t7, t17, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 48));
				let t19 = cat_w(lo(x7), Z8);
				let t20 = words8(t9);
				stj_u64(t7, t19, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t20[j] as usize * 48));
				let t21: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48))));
				let t22: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48))));
				let t23 = cat_w(lo(t21), lo(t22));
				let t24 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t23;
				let t25 = cat_w(lo(t24), hi(t24));
				let t26 = n32(t7, 0);
				if any_n(&t26) { iddf877c58dfc0a21(l, lid0, t26, x1b, x1i, 2u32, n64(t25, 0)); }
				let t27 = n32(t7, 1);
				if any_n(&t27) { iddf877c58dfc0a21(l, lid0.wrapping_add(8u32), t27, x1b, x1i.wrapping_add(8u32), 2u32, n64(t25, 1)); }
				let t28 = n32(t7, 2);
				if any_n(&t28) { iddf877c58dfc0a21(l, lid0.wrapping_add(16u32), t28, x1b, x1i.wrapping_add(16u32), 2u32, n64(t25, 2)); }
				let t29 = n32(t7, 3);
				if any_n(&t29) { iddf877c58dfc0a21(l, lid0.wrapping_add(24u32), t29, x1b, x1i.wrapping_add(24u32), 2u32, n64(t25, 3)); }
				if !(0i32 != 0) { break; }
			}
			let mut t30 = t7;
			loop {
				x9 = ic51719a5c245ba23(l, lid0, t30, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t31 = cne_r(x9, t1);
				let t32 = t30 & t31;
				{
					res = bsl_r(t32, x9, res);
					live = live & !t32;
				}
				t30 = t30 & live;
				if any(&t30) {
					let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t30 = t30 & t33;
				}
				if !any(&t30) { break; }
			}
		}
		let t34 = t0 & live;
		let t35 = i877cf677516adb12(l, lid0, t34, &mut (*x0), x4, x7);
		x7 = bsl_r(t34, t35, x7);
		t0 = t0 & live;
	}
	if any(&live) {
		let t36 = splat(4294967295u32);
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `cache_find`.
pub(super) unsafe fn ia2f458e1108eda79(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x4 = i2e498b993849e592(l, lid0, live, x0);
	let t0 = Z2;
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		x5 = i7b205f68b77f993c(l, lid0, live, x0);
		let t4 = i5b5b2c1e9c8083f3(l, lid0, live, x1, x2, x3);
		let t5 = splat_n(1u32);
		let t6 = x4 - t5;
		x6 = t4 & t6;
		let mut t7 = live;
		loop {
			let t8 = splat_n(if true { u32::MAX } else { 0 });
			t7 = t7 & t8;
			if !any_n(&t7) { break; }
			let t9 = splat_n(4u32);
			let t10 = t9 * x6;
			let t11 = x5 + t10;
			let t12: R<2> = lo_n(t11);
			let t13 = x0 + cat_w_n(t12, Z2);
			let t14 = addrs_w_n(t13, t7);
			x7 = ldj_u32_n(|j| (t14[j] as *const u8) as *const u8);
			let t15 = ceq_r(x7, t0);
			let t16 = t7 & t15;
			{
				let t17 = splat_n(4294967295u32);
				res = bsl_r(t16, t17, res);
				live = live & !t16;
			}
			let t18 = t7 & live;
			if any_n(&t18) {
				let t19 = i728ae5126f3c5327(l, lid0, t18, x0, x7, x1, x2, x3);
				let t20 = t18 & t19;
				{
					res = bsl_r(t20, x7, res);
					live = live & !t20;
				}
			}
			let t21 = t7 & live;
			let t22 = x6 + t5;
			let t23 = x4 - t5;
			x6 = t22 & t23;
			t7 = t7 & live;
		}
	}
	res
}

/// `cache_find`.
pub(super) unsafe fn ia4305baf6a0da15d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x4 = i2e498b993849e592(l, lid0, live, x0);
	let t0 = Z2;
	let t1 = ceq_r(x4, t0);
	let t2 = t1 & live;
	if any_n(&t2) {
		res = splat_n(4294967295u32);
		return res;
	}
	x5 = i7b205f68b77f993c(l, lid0, live, x0);
	let t3 = i003ac92f097a3bac(l, lid0, live, x1, x2, x3);
	let t4 = splat_n(1u32);
	let t5 = x4 - t4;
	x6 = t3 & t5;
	't6: loop {
		if !true { break; }
		let t7 = splat_n(4u32);
		let t8 = t7 * x6;
		let t9 = x5 + t8;
		let t10: R<2> = lo_n(t9);
		let t11 = x0 + cat_w_n(t10, Z2);
		let t12 = addrs_w_n(t11, live);
		x7 = ldj_u32_n(|j| (t12[j] as *const u8) as *const u8);
		let t13 = ceq_r(x7, t0);
		let t14 = t13 & live;
		if any_n(&t14) {
			res = splat_n(4294967295u32);
			return res;
		}
		let t15 = ib115fda66721823d(l, lid0, live, x0, x7, x1, x2, x3);
		let t16 = t15 & live;
		if any_n(&t16) {
			res = x7;
			return res;
		}
		let t17 = x6 + t4;
		let t18 = x4 - t4;
		x6 = t17 & t18;
	}
	res
}

/// `layer_of`.
pub(super) unsafe fn ia468854036d71917(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z2; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any_n(&live) { return res; }
	x2 = i5ef1d9c4136f9f8c(l, lid0, live, x0, x1);
	let t0 = addrs_w_n(x2, live);
	let t1 = x2 + splat64_n(336u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64_n(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w_n(x3_0, live);
	let t5 = x2 + splat64_n(344u64);
	let t6: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64_n(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w_n(x3_8, live);
	let t9 = x2 + splat64_n(352u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64_n(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w_n(x3_16, live);
	x3_32 = if7e9a9d8c599d6f9(l, lid0, live, x3_0);
	x3_36 = i4a26c4572c0c3451(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64_n(4u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32_n(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat_n(64u32);
	let t17 = t15 & t16;
	let t18 = Z2;
	let t19 = cne_r(t17, t18);
	let mut t20 = Z2;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		let t23 = x3_0 + splat64_n(208u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32_n(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat_n(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = x2 + splat64_n(424u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32_n(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64_n(428u64);
	let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32_n(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64_n(424u64);
	let t32: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64_n(48u64);
	let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w_n(x3_24, live);
	x3_56 = i3ea4c05cfd1f4bd7(l, lid0, live, x0);
	let t36 = addrs_w_n(x3_56, live);
	let mut t37 = [[0u8; 64]; 8];
	let t38 = words4(x3_0);
	let t39 = words4(x3_8);
	let t40 = words4(x3_16);
	let t41 = words4(x3_24);
	let t42 = words2(x3_32);
	let t43 = words2(x3_36);
	let t44 = words2(x3_40);
	let t45 = words2(x3_44);
	let t46 = words2(x3_48);
	let t47 = words4(x3_56);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `sk_byte`.
pub(super) unsafe fn ia4a2341b7e860219(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u32_n(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = t5 & live;
	if any_n(&t6) {
		let t7 = splat_n(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words2(t0);
		stj_u8_n(live, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		res = splat_n(0u8 as u32);
		return res;
	}
	let t9 = ix_on_n(live, t0);
	let t10 = ld_u64_n(x0b as *const u8, t9, 24);
	let t11 = ix_on_n(live, t0);
	let t12 = ld_u32_n(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 24);
	let t13 = t12;
	let t14 = splat_n(1u32);
	let t15 = t12 + t14;
	let t16 = words2(t0);
	stj_u32_n(live, t15, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t16[j] as usize * 24));
	let t17: R<2> = lo_n(t13);
	let t18 = t10 + cat_w_n(t17, Z2);
	let t19 = addrs_w_n(t18, live);
	res = ldj_u8_n(|j| (t19[j] as *const u8) as *const u8);
	return res;
}

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn ia50f8f01f1558ab1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = R(core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[r + 8]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[r + 8]))));
	return res;
}

/// `text_hex`.
pub(super) unsafe fn ia541472ef2e68ac1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo_n(x1);
	let t2 = x0 + cat_w_n(t1, Z2);
	let t3 = addrs_w_n(t2, live);
	let t4 = ldj_u8_n(|j| (t3[j] as *const u8) as *const u8);
	let t5 = splat_n(43i32 as u32);
	let t6 = ceq_r(t4, t5);
	let t7 = t0 & t6;
	let t8 = live & t7;
	{
		let t9 = x1;
		x1 = x1 - t8;
	}
	let t10 = ceq_r(x1, x2);
	let t11 = live & t10;
	{
		let t12 = splat_n(4294967295u32);
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any_n(&live) {
		x3 = splat64_n(0u64);
		let mut t13 = live;
		loop {
			let t14 = clt_r(x1, x2);
			t13 = t13 & t14;
			if !any_n(&t13) { break; }
			let t15: R<2> = lo_n(x1);
			let t16 = x0 + cat_w_n(t15, Z2);
			let t17 = addrs_w_n(t16, t13);
			x4 = ldj_u8_n(|j| (t17[j] as *const u8) as *const u8);
			let t18 = splat_n(48u32);
			let t19 = x4 - t18;
			let t20 = splat_n(10u32);
			let t21 = clt_r(t19, t20);
			let mut t22 = Z2;
			let t23 = t13 & t21;
			let t24 = t13 & !t21;
			{
				let t25 = x4 - t18;
				t22 = bsl_r(t23, t25, t22);
			}
			{
				let t26 = splat_n(32u32);
				let t27 = x4 | t26;
				let t28 = splat_n(97u32);
				let t29 = t27 - t28;
				let t30 = splat_n(6u32);
				let t31 = clt_r(t29, t30);
				let mut t32 = Z2;
				let t33 = t24 & t31;
				let t34 = t24 & !t31;
				{
					let t35 = x4 | t26;
					let t36 = t35 - t28;
					let t37 = t36 + t20;
					t32 = bsl_r(t33, t37, t32);
				}
				{
					let t38 = splat_n(16u32);
					t32 = bsl_r(t34, t38, t32);
				}
				t22 = bsl_r(t24, t32, t22);
			}
			x5 = t22;
			let t39 = splat_n(16u32);
			let t40 = ceq_r(x5, t39);
			let t41 = t13 & t40;
			{
				let t42 = splat_n(4294967295u32);
				res = bsl_r(t41, t42, res);
				live = live & !t41;
			}
			let t43 = t13 & live;
			if any_n(&t43) {
				let t44 = x3 * splat64_n(16u64);
				let t45: R<2> = lo_n(x5);
				let t46 = t44 + cat_w_n(t45, Z2);
				x3 = bsl_w_n(t43, t46, x3);
				let t47 = lt64_n(splat64_n(4294967295u64), x3);
				let t48 = t43 & t47;
				{
					let t49 = splat_n(4294967295u32);
					res = bsl_r(t48, t49, res);
					live = live & !t48;
				}
			}
			let t50 = t13 & live;
			let t51 = splat_n(1u32);
			let t52 = x1 + t51;
			let t53 = x1;
			x1 = t52;
			t13 = t13 & live;
		}
		if any_n(&live) {
			let t54: R<2> = lo_n(x3);
			res = bsl_r(live, t54, res);
			live = live & !live;
		}
	}
	res
}

/// `row_before`.
pub(super) unsafe fn ia5b851ec39d8e138(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota_n(x0i);
		let t2 = ix_on_n(t0, t1);
		let t3 = ld_u32_n(x0b.wrapping_add(44u64 as usize) as *const u8, t2, 4160);
		let t4 = splat_n(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any_n(&t0) { break; }
		let t6 = ix_on_n(t0, t1);
		let t7 = ld_u64_n(x0b.wrapping_add(24u64 as usize) as *const u8, t6, 4160);
		let t8 = t7 + splat64_n(x4 as u64);
		let t9 = addrs_w_n(t8, t0);
		x5 = ldj_u8_n(|j| (t9[j] as *const u8) as *const u8);
		x6 = i0f3ad1da58333ab9(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i89ef443c9b4d8e6a(l, lid0, t0, x2, x3, x5);
		let t10 = ne64_n(x6, x7);
		let t11 = t0 & t10;
		{
			let t12 = lt64s_n(x6, x7);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t0 & live;
		let t14 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t15 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t15, res);
		live = live & !live;
	}
	res
}

/// `ukl_sg_shuffle_xor`.
#[inline]
pub(super) unsafe fn ia631391f33384d74(l: &Launch, lid0: u32, x0: R<8>, x1: u32) -> R<8> {
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = words8(x0);
	let t1 = splat(x1 & 31u32);
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some((j ^ t2[j] as usize) & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs8(t3);
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn ia63351c72a45905a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 16);
	let t3 = i8c46470551f491a2(l, lid0, live, x0b, x0i, 64u32, 8u32);
	let t4 = splat64_n(8u64) * x1;
	let t5 = t3 + t4;
	let t6 = t2 + t5;
	let t7 = addrs_w_n(t6, live);
	res = ldj_u64_n(|j| (t7[j] as *const u8) as *const u8);
	return res;
}

/// `order_fences_items_n`.
pub(super) unsafe fn ia63a7f1d68fd9e98(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x6_96, mut x6_120] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ifc746e9a957ed636(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = Z8;
	let t9 = live & x6_120;
	let t10 = live & !x6_120;
	{
		let t11 = Z8;
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_96, t8);
	}
	res = t8;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn ia6d8cc2a0b487e77(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x3, mut x4, mut x5] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i8c46470551f491a2(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64_n(x1, splat64_n(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64_n(0u64);
		t1 = bsl_w_n(t2, t4, t1);
	}
	if any_n(&t3) {
		let t5 = x1 - splat64_n(1u64);
		let t6: R<4>;
		let t7 = bits_n(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64_n((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i90e54cbbdef1a689(l, lid0, splat_n(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = ia63351c72a45905a(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w_n(t3, t6, t1);
	}
	x4 = t1;
	x5 = ia63351c72a45905a(l, lid0, live, x0b, x0i, x1);
	let t13 = iota_n(x2i);
	let t14 = ix_on_n(live, t13);
	x6 = ld_u32_n(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i388042f0d523f79c(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = Z2;
		let t18 = cne_r(t16, t17);
		let t19 = splat_n(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = t18 & t20;
		t15 = t15 & t21;
		if !any_n(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat_n(x9);
			let t24 = clt_r(t23, x8);
			t22 = t22 & t24;
			if !any_n(&t22) { break; }
			let t25 = ge64_n(x4, x5);
			let t26 = iota_n(x0i);
			let t27 = ix_on_n(t22, t26);
			let t28 = ld_u64_n(x0b as *const u8, t27, 16);
			let t29 = x3 + x4;
			let t30 = t28 + t29;
			let t31 = addrs_w_n(t30, t22);
			let t32 = ldj_u8_n(|j| (t31[j] as *const u8) as *const u8);
			let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t34 = splat_n(255u32);
			let t35 = t33 & t34;
			let t36 = cne_r(t32, t35);
			let t37 = t25 | t36;
			let t38 = t22 & t37;
			{
				let t39 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t38, t39, res);
				live = live & !t38;
			}
			let t40 = t22 & live;
			let t41 = x9;
			x9 = x9.wrapping_add(1u32);
			let t42 = x4 + splat64_n(1u64);
			let t43 = x4;
			x4 = bsl_w_n(t40, t42, x4);
			t22 = t22 & live;
		}
		t15 = t15 & live;
	}
	if any_n(&live) {
		let t44 = Z2;
		let t45 = ceq_r(x8, t44);
		let t46 = eq64_n(x4, x5);
		let t47 = t45 & t46;
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn ia7080a1bb49e3735(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any_n(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn ia7613f733d9c5a8f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = iea1843fdeb57e46e(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn ia7b2768d9569428b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `consolidate_place_items_inner`.
pub(super) unsafe fn ia8313ed06519ec5c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i85aae68047f43187(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_sort_items`.
pub(super) unsafe fn ia844d1631f17b13c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0: R<8> = lo(x1);
	let t1 = x0 + cat_w(t0, Z8);
	let t2 = lda_u32(t1, live);
	let t3 = clt_r(t2, x2);
	let mut t4 = Z8;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x2, t4);
	}
	{
		let t7 = Z8;
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ia88c55366042daa9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i1128ea1dabd7c2c5(l, lid0, live, t2, 1u32);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x0b as *const u8, t3, 64);
	res = ic3c3d5bf3f123ba8(l, lid0, live, t4, x1, x2);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ia8f1d18899634944(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 128);
	i210ee14c8ba62c80(l, lid0, live, t2, 1u32);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x0b as *const u8, t3, 128);
	res = ic3c3d5bf3f123ba8(l, lid0, live, t4, x1, x2);
	return res;
}

/// `keys_of`.
pub(super) unsafe fn ia8fcfadca1b4d4e4(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [Z8; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = Z8;
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = id3e580d9edf3d164(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = iota(x0i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 40);
		let t7 = t6 + splat64(24u64);
		let t8 = lda_u32(t7, t3);
		let t9 = splat(x4);
		let t10 = clt_r(t9, t8);
		t3 = t3 & t10;
		if !any(&t3) { break; }
		let t11 = ix_on(t3, t4);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(t3, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t16: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r])));
		let t21: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r])));
		let t22 = cat_w(t20, t21);
		let t23 = t19 + t22;
		let t24 = n32(t3, 0);
		let t25 = if any_n(&t24) { i4706099bf0f90c7a(l, lid0, t24, n64(t12, 0), x4, n64(t23, 0)) } else { Z2 };
		let t26 = n32(t3, 1);
		let t27 = if any_n(&t26) { i4706099bf0f90c7a(l, lid0.wrapping_add(8u32), t26, n64(t12, 1), x4, n64(t23, 1)) } else { Z2 };
		let t28 = n32(t3, 2);
		let t29 = if any_n(&t28) { i4706099bf0f90c7a(l, lid0.wrapping_add(16u32), t28, n64(t12, 2), x4, n64(t23, 2)) } else { Z2 };
		let t30 = n32(t3, 3);
		let t31 = if any_n(&t30) { i4706099bf0f90c7a(l, lid0.wrapping_add(24u32), t30, n64(t12, 3), x4, n64(t23, 3)) } else { Z2 };
		x5 = j32([t25, t27, t29, t31]);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		let mut t32 = t3;
		loop {
			let t33 = splat(x7);
			let t34 = clt_r(t33, x5);
			let t35 = t34 & x6;
			t32 = t32 & t35;
			if !any(&t32) { break; }
			let t36 = ix_on(t32, t1);
			let t37 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t36, 184);
			let t38: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t39: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t40 = cat_w(lo(t38), lo(t39));
			let t41 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t40;
			let t42 = cat_w(lo(t41), hi(t41));
			let t43: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t37[r])));
			let t44: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t37[r])));
			let t45 = cat_w(t43, t44);
			let t46 = t42 + t45;
			let t47 = t46 + splat64((x7 as u64).wrapping_mul(4u64));
			let t48 = lda_u32(t47, t32);
			let t49 = splat(x7);
			let t50 = ceq_r(t48, t49);
			x6 = bsl_r(t32, t50, x6);
			let t51 = t32 & live;
			let t52 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t53 = x3 | x6;
		x3 = bsl_r(t3, t53, x3);
		let t54 = ix_on(t3, t1);
		let t55 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t54, 184);
		let t56 = t55;
		let t57 = splat(1u32);
		let t58 = t55 + t57;
		let t59 = words8(t1);
		stj_u32(t3, t58, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t59[j] as usize * 184));
		let t60: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t61: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t62 = cat_w(lo(t60), lo(t61));
		let t63 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t62;
		let t64 = cat_w(lo(t63), hi(t63));
		let t65: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t56[r])));
		let t66: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t56[r])));
		let t67 = cat_w(t65, t66);
		let t68 = t64 + t67;
		sta_u32(t68, t3, x5);
		let t69 = t3 & live;
		let t70 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t71 = splat(8u32);
	let t72 = cle_r(x2, t71);
	let t73 = !x3;
	let t74 = t72 & t73;
	let t75 = live & t74;
	if any(&t75) {
		x8 = 0u32;
		let mut t76 = t75;
		loop {
			let t77 = splat(x8);
			let t78 = clt_r(t77, x2);
			t76 = t76 & t78;
			if !any(&t76) { break; }
			let t79 = ix_on(t76, t1);
			let t80 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t79, 184);
			let t81: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t82: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t83 = cat_w(lo(t81), lo(t82));
			let t84 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t83;
			let t85 = cat_w(lo(t84), hi(t84));
			let t86: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t80[r])));
			let t87: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t80[r])));
			let t88 = cat_w(t86, t87);
			let t89 = t85 + t88;
			let t90 = t89 + splat64((x8 as u64).wrapping_mul(4u64));
			let t91 = splat(x8);
			sta_u32(t90, t76, t91);
			let t92 = t76 & live;
			let t93 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t94 = ix_on(t75, t1);
		let t95 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t94, 184);
		let t96 = t95;
		let t97 = splat(1u32);
		let t98 = t95 + t97;
		let t99 = words8(t1);
		stj_u32(t75, t98, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t99[j] as usize * 184));
		let t100: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t101: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t102 = cat_w(lo(t100), lo(t101));
		let t103 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t102;
		let t104 = cat_w(lo(t103), hi(t103));
		let t105: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t96[r])));
		let t106: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t96[r])));
		let t107 = cat_w(t105, t106);
		let t108 = t104 + t107;
		sta_u32(t108, t75, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `atoms_of`.
pub(super) unsafe fn ia9128b6d8edd236c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> [[u8; 16]; 32] {
	let [mut x1_0, mut x1_8] = [Z16; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = splat64(0u64);
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u64(t2, live);
	let mut t3 = [[0u8; 16]; 32];
	let t4 = words16(x1_0);
	let t5 = words16(x1_8);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t5[32 + j] as u64) << 32 | t5[j] as u64); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `merge_rowsout_items_inner`.
pub(super) unsafe fn ia9b06fd44052ced6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = i403e458849d648b1(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn ia9b7177a178b9517(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = splat64_n(arg0 as usize as u64);
	let t1 = splat_n((x1 as *const u64).read_unaligned() as u32);
	res = ifa34a76351e5b729(l, lid0, live, t0, t1);
	return res;
}

/// `runs_sign`.
pub(super) unsafe fn iaa1c51b1d8182353(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(600u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t3 = splat_n(4u32);
	let t4 = t3 * x1;
	let t5: R<2> = lo_n(t4);
	let t6 = t2 + cat_w_n(t5, Z2);
	let t7 = x0 + t6;
	let t8 = addrs_w_n(t7, live);
	res = ldj_u32_n(|j| (t8[j] as *const u8) as *const u8);
	return res;
}

/// `rr_number`.
pub(super) unsafe fn iaab20dddd3a0dce5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>) -> R<2> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z2; 5];
	let [mut x6, mut x7, mut x3_0] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w_n(lo_n(t1), lo_n(t2));
	let t4 = splat64_n(x0b as usize as u64) + t3;
	let t5 = cat_w_n(lo_n(t4), hi_n(t4));
	let t6 = ib16d8e7ba418c146(l, lid0, live, t5, x1);
	let t7 = splat_n(44u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	{
		let t10 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any_n(&live) {
		let t11: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t12: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t13 = cat_w_n(lo_n(t11), lo_n(t12));
		let t14 = splat64_n(x0b as usize as u64) + t13;
		let t15 = cat_w_n(lo_n(t14), hi_n(t14));
		let t16 = i386889471733000c(l, lid0, live, t15, x1);
		let t17 = iota_n(0u32);
		let t18 = ix_on_n(live, t17);
		x3_0 = ld_u64_n((t16.as_ptr() as *const u8) as *const u8, t18, 24);
		let t19 = addrs_w_n(x3_0, live);
		let t20 = ix_on_n(live, t17);
		x3_8 = ld_u32_n((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 24);
		let t21 = ix_on_n(live, t17);
		x3_12 = ld_u32_n((t16.as_ptr() as *const u8).wrapping_add(12) as *const u8, t21, 24);
		x4 = x3_8;
		let t22 = clt_r(x4, x3_12);
		let t23: R<2> = lo_n(x4);
		let t24 = x3_0 + cat_w_n(t23, Z2);
		let t25 = addrs_w_n(t24, live);
		let t26 = ldj_u8_n(|j| (t25[j] as *const u8) as *const u8);
		let t27 = splat_n(45i32 as u32);
		let t28 = ceq_r(t26, t27);
		x5 = t22 & t28;
		let t29 = clt_r(x4, x3_12);
		let t30: R<2> = lo_n(x4);
		let t31 = x3_0 + cat_w_n(t30, Z2);
		let t32 = addrs_w_n(t31, live);
		let t33 = ldj_u8_n(|j| (t32[j] as *const u8) as *const u8);
		let t34 = ceq_r(t33, t27);
		let t35: R<2> = lo_n(x4);
		let t36 = x3_0 + cat_w_n(t35, Z2);
		let t37 = addrs_w_n(t36, live);
		let t38 = ldj_u8_n(|j| (t37[j] as *const u8) as *const u8);
		let t39 = splat_n(43i32 as u32);
		let t40 = ceq_r(t38, t39);
		let t41 = t34 | t40;
		let t42 = t29 & t41;
		let t43 = live & t42;
		{
			let t44 = x4;
			x4 = x4 - t43;
		}
		let t45 = ceq_r(x4, x3_12);
		let t46 = live & t45;
		{
			let t47 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t46, t47, res);
			live = live & !t46;
		}
		if any_n(&live) {
			x6 = splat64_n(0u64);
			let mut t48 = Z4;
			let t49 = live & x5;
			let t50 = live & !x5;
			{
				let t51 = splat64_n(9223372036854775808u64);
				t48 = bsl_w_n(t49, t51, t48);
			}
			{
				let t52 = splat64_n(9223372036854775807u64);
				t48 = bsl_w_n(t50, t52, t48);
			}
			x7 = t48;
			let mut t53 = live;
			loop {
				let t54 = clt_r(x4, x3_12);
				t53 = t53 & t54;
				if !any_n(&t53) { break; }
				let t55: R<2> = lo_n(x4);
				let t56 = x3_0 + cat_w_n(t55, Z2);
				let t57 = addrs_w_n(t56, t53);
				let t58 = ldj_u8_n(|j| (t57[j] as *const u8) as *const u8);
				let t59 = splat_n(48u32);
				x8 = t58 - t59;
				let t60 = splat_n(9u32);
				let t61 = cgt_r(x8, t60);
				let t62: R<2> = lo_n(x8);
				let t63 = x7 - cat_w_n(t62, Z2);
				let t64 = splat_n(10u32);
				let (mut t65xl, mut t65xh, mut t65yl, mut t65yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t65xl.as_mut_ptr().add(0), t63[0]); vst1q_u32(t65xh.as_mut_ptr().add(0), t63[2]); vst1q_u32(t65yl.as_mut_ptr().add(0), t64[0]); vst1q_u32(t65yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t65xl.as_mut_ptr().add(4), t63[1]); vst1q_u32(t65xh.as_mut_ptr().add(4), t63[3]); vst1q_u32(t65yl.as_mut_ptr().add(4), t64[1]); vst1q_u32(t65yh.as_mut_ptr().add(4), Z);
				for j in 0..8 { let q = (((t65xh[j] as u64) << 32 | t65xl[j] as u64) as u64).checked_div(((t65yh[j] as u64) << 32 | t65yl[j] as u64) as u64).unwrap_or(0) as u64; t65xl[j] = q as u32; t65xh[j] = (q >> 32) as u32; }
				let t66: R<2> = R([vld1q_u32(t65xl.as_ptr().add(0)), vld1q_u32(t65xl.as_ptr().add(4))]);
				let t67: R<2> = R([vld1q_u32(t65xh.as_ptr().add(0)), vld1q_u32(t65xh.as_ptr().add(4))]);
				let t68 = cat_w_n(t66, t67);
				let t69 = lt64_n(t68, x6);
				let t70 = t61 | t69;
				let t71 = t53 & t70;
				{
					let t72 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t71, t72, res);
					live = live & !t71;
				}
				let t73 = t53 & live;
				if any_n(&t73) {
					let t74 = x6 * splat64_n(10u64);
					let t75: R<2> = lo_n(x8);
					let t76 = t74 + cat_w_n(t75, Z2);
					x6 = bsl_w_n(t73, t76, x6);
				}
				let t77 = t53 & live;
				let t78 = splat_n(1u32);
				let t79 = x4 + t78;
				let t80 = x4;
				x4 = t79;
				t53 = t53 & live;
			}
			if any_n(&live) {
				let mut t81 = Z4;
				let t82 = live & x5;
				let t83 = live & !x5;
				{
					let t84 = splat64_n(0u64) - x6;
					t81 = bsl_w_n(t82, t84, t81);
				}
				{
					t81 = bsl_w_n(t83, x6, t81);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w_n(live, t81, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
				let t85 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t85, res);
				live = live & !live;
			}
		}
	}
	res
}

