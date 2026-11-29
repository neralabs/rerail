//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn i5bde8b6baadfeb15(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ieb04ff5a3a63b354(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rel_end`.
#[inline]
pub(super) unsafe fn i5c582d5f67deb08d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = if47e88e206054137(l, lid0, live, x0);
	let t1 = i20d9acc1c15a60b4(l, lid0, live, x0, 0u64);
	res = t0 + t1;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i5c79c397b19f1309(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z8;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i20da87fa50dd27d7(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `order_passes_inner`.
pub(super) unsafe fn i5ceca6179795924c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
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
		let t10 = ic4934a6e03851c49(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t13 = addrs_w_n(x11, live);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t15, 128);
		let t17 = i8eb59d8a3491a9ea(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t18 = ie8a7870e3dd61141(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on_n(live, t14);
		let t20 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		ib24e71e0c685f9ff(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11, t16, x11, t17, t18, t20, x9);
	}
}

/// `refused`.
pub(super) unsafe fn i5cfecb026ac751a9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64_n(8u64);
	let t4 = addrs_w_n(t3, live);
	let t5 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t6 = Z2;
	res = cne_r(t5, t6);
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i5d76fd241053ccd0(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>) -> R<8> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 7];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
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
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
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
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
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
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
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
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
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
		let t60 = ld_u64(x0b as *const u8, t59, 32);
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
			let t80 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t79, 32);
			let t81 = clt_r(t78, t80);
			let t82 = t76 & t81;
			let t83 = ix_on(live, t0);
			let t84 = ld_u64(x0b as *const u8, t83, 32);
			let t85: R<8> = lo(x5);
			let t86 = t84 + cat_w(t85, Z8);
			let t87 = lda_u8(t86, live);
			let t88 = splat(92i32 as u32);
			let t89 = ceq_r(t87, t88);
			let t90 = t82 & t89;
			let t91 = ix_on(live, t0);
			let t92 = ld_u64(x0b as *const u8, t91, 32);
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
				let t102 = ld_u64(x0b as *const u8, t101, 32);
				let t103 = splat(2u32);
				let t104 = x5 + t103;
				let t105 = ix_on(t100, t0);
				let t106 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t105, 32);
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
					let t120 = ld_u64(x0b as *const u8, t119, 32);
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

/// `clif_col_at`.
pub(super) unsafe fn i5dccb7c04b478c01(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x14: u64 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let [mut x4, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z4; 26];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x4 = splat64_n(0u64);
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + x4;
	let t2 = addrs_w_n(t1, live);
	x7 = ldj_u32_n(|j| (t2[j] as *const u8) as *const u8);
	x8 = cat_w_n(lo_n(x5), Z2);
	x9 = cat_w_n(lo_n(x6), Z2);
	let t3: R<2> = lo_n(x8);
	let t4 = splat_n(63u32);
	let t5 = t3 & t4;
	let t6: R<2> = lo_n(t5);
	x10 = shrv64_n(x9, t6);
	x11 = x10 + splat64_n(1u64);
	let t7 = i0cfeab65699c236e(l, lid0, live, x11);
	x12 = cat_w_n(lo_n(t7), Z2);
	x13 = splat64_n(63u64) - x12;
	x14 = 1u64;
	let t8: R<2> = lo_n(x13);
	let t9 = t8 & t4;
	let t10: R<2> = lo_n(t9);
	x15 = shlv64_n(splat64_n(x14), t10);
	x16 = x15 + splat64_n(18446744073709551615u64);
	let t11: R<2> = lo_n(x8);
	let t12 = t11 & t4;
	let t13: R<2> = lo_n(t12);
	x17 = shlv64_n(x16, t13);
	x18 = x9 - x17;
	x19 = x8 + x13;
	x20 = x19 + splat64_n(18446744073709551614u64);
	let t14: R<2> = lo_n(x20);
	let t15 = t14 & t4;
	let t16: R<2> = lo_n(t15);
	x21 = shrv64_n(x18, t16);
	x22 = shl64_n(x13, 2u64 as u32);
	x23 = x22 + x21;
	let t17: R<2> = lo_n(x20);
	let t18 = t17 & t4;
	let t19: R<2> = lo_n(t18);
	x24 = shlv64_n(splat64_n(x14), t19);
	x25 = x24 + splat64_n(18446744073709551615u64);
	x26 = x18 & x25;
	x27 = shl64_n(x23, 3u64 as u32);
	x28 = x4 + x27;
	let t20 = x28 + splat64_n(8u64);
	let t21 = x0 + t20;
	let t22 = addrs_w_n(t21, live);
	x29 = ldj_u64_n(|j| (t22[j] as *const u8) as *const u8);
	x30 = x4 + x29;
	x31 = cat_w_n(lo_n(x7), Z2);
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `atoms_word`.
pub(super) unsafe fn i5dd8f9e2a914685b(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = t4 + splat64(x1 as u64);
	let t6 = t2 + t5;
	res = lda_u64(t6, live);
	return res;
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn i5e51a38aae4e5a59(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<4>, x3: R<4>) -> R<4> {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z4; 6];
	let mut live = k;
	let mut res = Z4;
	x4 = 0u64;
	let t0 = splat64_n(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64_n(11400714819323198485u64);
	x9 = shr64_n(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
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

/// `merge_seal_items_inner`.
pub(super) unsafe fn i5ec56cf224ed9d2b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = n32(live, 0);
					let t12 = if any_n(&t11) { Some(iefa17ee6a8d06f1b(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(iefa17ee6a8d06f1b(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(iefa17ee6a8d06f1b(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(iefa17ee6a8d06f1b(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
					t6 = t12.or(t14).or(t16).or(t18).unwrap();
				} else {
					t6 = 0u32;
				}
				let t19 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t19);
				let t20 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_walk`.
pub(super) unsafe fn i5ee75b69cf4eaec6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x10 = [[0u8; 24]; 8];
	let mut x21 = [[0u8; 48]; 8];
	let mut x24 = [[0u8; 48]; 8];
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [Z2; 15];
	let [mut x4, mut x8, mut x14] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w_n(lo_n(t1), lo_n(t2));
	let t4 = splat64_n(x0b as usize as u64) + t3;
	x4 = cat_w_n(lo_n(t4), hi_n(t4));
	let t5 = addrs_w_n(x4, live);
	let t6 = ib16d8e7ba418c146(l, lid0, live, x4, x2);
	let t7 = splat_n(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	if any_n(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t11 = splat_n(4u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
			t10 = t10 & live;
			if any_n(&t10) {
				let t12 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = t10 & t12;
			}
			if !any_n(&t10) { break; }
		}
	}
	if any_n(&live) {
		let t13 = splat_n(4294967295u32);
		x5 = t13;
		let t14 = Z2;
		x6 = t14;
		x7 = ifbe0c8f5fe315330(l, lid0, live, x4, x2);
		let mut t15 = live;
		loop {
			let t16 = cne_r(x7, t13);
			t15 = t15 & t16;
			if !any_n(&t15) { break; }
			let t17 = id34146d0a5cacfcb(l, lid0, t15, x4, x7);
			let t18 = splat_n(26u32);
			let t19 = ceq_r(t17, t18);
			let t20 = t15 & t19;
			{
				let t21 = ceq_r(x6, t14);
				let mut t22 = Z2;
				let t23 = t20 & t21;
				let t24 = t20 & !t21;
				{
					t22 = bsl_r(t23, x7, t22);
				}
				{
					t22 = bsl_r(t24, x5, t22);
				}
				x5 = bsl_r(t20, t22, x5);
				let t25 = x6;
				x6 = x6 - t20;
			}
			let t26 = t15 & live;
			x7 = i56a3169ecac3ff5b(l, lid0, t26, x4, x2, x7);
		}
		let t27 = splat_n(1u32);
		let t28 = cne_r(x6, t27);
		let t29 = live & t28;
		if any_n(&t29) {
			let mut t30 = t29;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t30, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t31 = splat_n(5u32);
				res = bsl_r(t30, t31, res);
				live = live & !t30;
				t30 = t30 & live;
				if any_n(&t30) {
					let t32 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
					t30 = t30 & t32;
				}
				if !any_n(&t30) { break; }
			}
		}
		if any_n(&live) {
			let t33 = if2ba0d206ce747d8(l, lid0, live, x4, x5, 29u32);
			let t34 = cne_r(t33, t13);
			let t35 = live & t34;
			if any_n(&t35) {
				let mut t36 = t35;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t36, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t37 = splat_n(6u32);
					res = bsl_r(t36, t37, res);
					live = live & !t36;
					t36 = t36 & live;
					if any_n(&t36) {
						let t38 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
						t36 = t36 & t38;
					}
					if !any_n(&t36) { break; }
				}
			}
			if any_n(&live) {
				let t39 = if2ba0d206ce747d8(l, lid0, live, x4, x2, 28u32);
				let t40 = cne_r(t39, t13);
				let t41 = live & t40;
				if any_n(&t41) {
					let mut t42 = t41;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t42, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t43 = splat_n(7u32);
						res = bsl_r(t42, t43, res);
						live = live & !t42;
						t42 = t42 & live;
						if any_n(&t42) {
							let t44 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
							t42 = t42 & t44;
						}
						if !any_n(&t42) { break; }
					}
				}
				if any_n(&live) {
					let mut t45 = live;
					loop {
						x9 = i6fbd07311e2316ee(l, lid0, t45, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t46 = cne_r(x9, t13);
						let t47 = t45 & t46;
						{
							res = bsl_r(t47, x9, res);
							live = live & !t47;
						}
						t45 = t45 & live;
						if any_n(&t45) {
							let t48 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
							t45 = t45 & t48;
						}
						if !any_n(&t45) { break; }
					}
					if any_n(&live) {
						loop {
							let t49 = words2(live);
							for j in 0..8 { if t49[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t50 = ix_on_n(live, t0);
							let t51 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t50, 200);
							let t52 = iota_n(0u32);
							let t53 = words2(t52);
							stj_u64_n(live, t51, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t53[j] as usize * 24));
							let t54 = cat_w_n(lo_n(x2), Z2);
							let t55 = words2(t52);
							stj_u64_n(live, t54, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t55[j] as usize * 24));
							let t56 = words2(t52);
							stj_u64_n(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t56[j] as usize * 24));
							let t57: R<2> = R(core::array::from_fn(|r| vmulq_u32(t52[r], vdupq_n_u32(24))));
							let t58: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t52[r], vdupq_n_u32(24))));
							let t59 = cat_w_n(lo_n(t57), lo_n(t58));
							let t60 = splat64_n((x10.as_mut_ptr() as *const u8) as usize as u64) + t59;
							let t61 = cat_w_n(lo_n(t60), hi_n(t60));
							iddf877c58dfc0a21(l, lid0, live, x1b, x1i, 0u32, t61);
							if !(0i32 != 0) { break; }
						}
						x11 = if2ba0d206ce747d8(l, lid0, live, x4, x5, 30u32);
						let t62 = cne_r(x11, t13);
						let t63 = live & t62;
						if any_n(&t63) {
							let mut t64 = t63;
							loop {
								let t65 = splat64_n(((-1i32) as i64) as u64);
								x12 = ide2a07724719abb0(l, lid0, t64, x0b, x0i, x1b, x1i, x2, t65, x11, &mut (*x3));
								let t66 = cne_r(x12, t13);
								let t67 = t64 & t66;
								{
									res = bsl_r(t67, x12, res);
									live = live & !t67;
								}
								t64 = t64 & live;
								if any_n(&t64) {
									let t68 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
									t64 = t64 & t68;
								}
								if !any_n(&t64) { break; }
							}
						}
						if any_n(&live) {
							x13 = if2ba0d206ce747d8(l, lid0, live, x4, x2, 27u32);
							let t69 = ceq_r(x13, t13);
							let t70 = live & t69;
							{
								res = bsl_r(t70, t13, res);
								live = live & !t70;
							}
							if any_n(&live) {
								let t71 = ib16d8e7ba418c146(l, lid0, live, x4, x13);
								let t72 = splat_n(23u32);
								let t73 = cne_r(t71, t72);
								let t74 = live & t73;
								if any_n(&t74) {
									let mut t75 = t74;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t75, x13, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
										let t76 = splat_n(8u32);
										res = bsl_r(t75, t76, res);
										live = live & !t75;
										t75 = t75 & live;
										if any_n(&t75) {
											let t77 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
											t75 = t75 & t77;
										}
										if !any_n(&t75) { break; }
									}
								}
								if any_n(&live) {
									x14 = splat64_n(0i64 as u64);
									x15 = ifbe0c8f5fe315330(l, lid0, live, x4, x13);
									let mut t78 = live;
									loop {
										let t79 = cne_r(x15, t13);
										t78 = t78 & t79;
										if !any_n(&t78) { break; }
										let mut t80 = Z2;
										let t81 = i7ddc2bb75016c3ba(l, lid0, t78, x4, x15);
										let t82 = !t81;
										let t83 = t78 & t82;
										if any_n(&t83) {
											t80 = t80 | t83;
										}
										let t84: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t78[r], live[r]), t80[r])));
										if any_n(&t84) {
											x16 = ib16d8e7ba418c146(l, lid0, t84, x4, x15);
											let t85 = splat_n(25u32);
											let t86 = ceq_r(x16, t85);
											let t87 = t84 & t86;
											if any_n(&t87) {
												let mut t88 = t87;
												loop {
													let t89 = ix_on_n(t88, t0);
													let t90 = ld_u64_n(x0b.wrapping_add(176u64 as usize) as *const u8, t89, 200);
													x17 = i15bf83ef4d78a47e(l, lid0, t88, x0b, x0i, x1b, x1i, x2, x14, t90, x15, &mut (*x3));
													let t91 = cne_r(x17, t13);
													let t92 = t88 & t91;
													{
														res = bsl_r(t92, x17, res);
														live = live & !t92;
													}
													t88 = t88 & live;
													if any_n(&t88) {
														let t93 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
														t88 = t88 & t93;
													}
													if !any_n(&t88) { break; }
												}
											}
											let t94 = t84 & !t86;
											if any_n(&t94) {
												let t95 = splat_n(26u32);
												let t96 = ceq_r(x16, t95);
												let t97 = t94 & t96;
												if any_n(&t97) {
													x18 = if2ba0d206ce747d8(l, lid0, t97, x4, x15, 33u32);
													let t98 = ceq_r(x18, t13);
													let t99 = t97 & t98;
													if any_n(&t99) {
														let mut t100 = t99;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t100, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t101 = splat_n(9u32);
															res = bsl_r(t100, t101, res);
															live = live & !t100;
															t100 = t100 & live;
															if any_n(&t100) {
																let t102 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
																t100 = t100 & t102;
															}
															if !any_n(&t100) { break; }
														}
													}
													let t103: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t97[r], live[r]), t80[r])));
													if any_n(&t103) {
														let t104 = ib16d8e7ba418c146(l, lid0, t103, x4, x18);
														let t105 = cne_r(t104, t85);
														let t106 = t103 & t105;
														if any_n(&t106) {
															let mut t107 = t106;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t107, x18, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t108 = splat_n(10u32);
																res = bsl_r(t107, t108, res);
																live = live & !t107;
																t107 = t107 & live;
																if any_n(&t107) {
																	let t109 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
																	t107 = t107 & t109;
																}
																if !any_n(&t107) { break; }
															}
														}
														let t110: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t103[r], live[r]), t80[r])));
														if any_n(&t110) {
															let mut t111 = t110;
															loop {
																let t112 = ix_on_n(t111, t0);
																let t113 = ld_u64_n(x0b.wrapping_add(184u64 as usize) as *const u8, t112, 200);
																x19 = i15bf83ef4d78a47e(l, lid0, t111, x0b, x0i, x1b, x1i, x2, x14, t113, x18, &mut (*x3));
																let t114 = cne_r(x19, t13);
																let t115 = t111 & t114;
																{
																	res = bsl_r(t115, x19, res);
																	live = live & !t115;
																}
																t111 = t111 & live;
																if any_n(&t111) {
																	let t116 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
																	t111 = t111 & t116;
																}
																if !any_n(&t111) { break; }
															}
														}
													}
												}
												let t117 = t94 & !t96;
												if any_n(&t117) {
													let t118 = splat_n(27u32);
													let t119 = ceq_r(x16, t118);
													let t120 = t117 & t119;
													if any_n(&t120) {
														x20 = if2ba0d206ce747d8(l, lid0, t120, x4, x15, 35u32);
														let t121 = ceq_r(x20, t13);
														let t122 = t120 & t121;
														if any_n(&t122) {
															let mut t123 = t122;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t123, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t124 = splat_n(11u32);
																res = bsl_r(t123, t124, res);
																live = live & !t123;
																t123 = t123 & live;
																if any_n(&t123) {
																	let t125 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
																	t123 = t123 & t125;
																}
																if !any_n(&t123) { break; }
															}
														}
														let t126: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t120[r], live[r]), t80[r])));
														if any_n(&t126) {
															loop {
																let t127 = words2(t126);
																for j in 0..8 { if t127[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t128 = ix_on_n(t126, t0);
																let t129 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t128, 200);
																let t130 = iota_n(0u32);
																let t131 = words2(t130);
																stj_u64_n(t126, t129, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t131[j] as usize * 48));
																let t132 = cat_w_n(lo_n(x2), Z2);
																let t133 = words2(t130);
																stj_u64_n(t126, t132, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t133[j] as usize * 48));
																let t134 = words2(t130);
																stj_u64_n(t126, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t134[j] as usize * 48));
																let t135 = splat64_n(((-1i32) as i64) as u64);
																let t136 = words2(t130);
																stj_u64_n(t126, t135, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t136[j] as usize * 48));
																let t137 = ix_on_n(t126, t0);
																let t138 = ld_u64_n(x0b.wrapping_add(192u64 as usize) as *const u8, t137, 200);
																let t139 = words2(t130);
																stj_u64_n(t126, t138, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t139[j] as usize * 48));
																let t140 = idcdfaae6f122a1f2(l, lid0, t126, x0b, x0i, x20);
																let t141 = words2(t130);
																stj_u64_n(t126, t140, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t141[j] as usize * 48));
																let t142: R<2> = R(core::array::from_fn(|r| vmulq_u32(t130[r], vdupq_n_u32(48))));
																let t143: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t130[r], vdupq_n_u32(48))));
																let t144 = cat_w_n(lo_n(t142), lo_n(t143));
																let t145 = splat64_n((x21.as_mut_ptr() as *const u8) as usize as u64) + t144;
																let t146 = cat_w_n(lo_n(t145), hi_n(t145));
																iddf877c58dfc0a21(l, lid0, t126, x1b, x1i, 1u32, t146);
																if !(0i32 != 0) { break; }
															}
															x22 = 0u32;
															let mut t147 = t126;
															loop {
																let t148 = splat_n(if x22 < 2u32 { u32::MAX } else { 0 });
																t147 = t147 & t148;
																if !any_n(&t147) { break; }
																let t149: u32;
																if ((x22) == (0u32)) {
																	t149 = 34u32;
																} else {
																	t149 = 36u32;
																}
																x23 = if2ba0d206ce747d8(l, lid0, t147, x4, x15, t149);
																let t150 = ceq_r(x23, t13);
																let t151 = t147 & t150;
																if any_n(&t151) {
																	let mut t152 = t151;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t152, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																		let t153 = splat_n(12u32);
																		res = bsl_r(t152, t153, res);
																		live = live & !t152;
																		t152 = t152 & live;
																		if any_n(&t152) {
																			let t154 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
																			t152 = t152 & t154;
																		}
																		if !any_n(&t152) { break; }
																	}
																}
																let t155 = t147 & live;
																if any_n(&t155) {
																	loop {
																		let t156 = words2(t155);
																		for j in 0..8 { if t156[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t157 = ix_on_n(t155, t0);
																		let t158 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t157, 200);
																		let t159 = iota_n(0u32);
																		let t160 = words2(t159);
																		stj_u64_n(t155, t158, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t160[j] as usize * 48));
																		let t161 = cat_w_n(lo_n(x2), Z2);
																		let t162 = words2(t159);
																		stj_u64_n(t155, t161, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t162[j] as usize * 48));
																		let t163 = words2(t159);
																		stj_u64_n(t155, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t163[j] as usize * 48));
																		let t164 = splat64_n(((-1i32) as i64) as u64);
																		let t165 = words2(t159);
																		stj_u64_n(t155, t164, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t165[j] as usize * 48));
																		let t166 = splat64_n((x22 as i64) as u64);
																		let t167 = words2(t159);
																		stj_u64_n(t155, t166, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t167[j] as usize * 48));
																		let t168 = cat_w_n(lo_n(x23), Z2);
																		let t169 = words2(t159);
																		stj_u64_n(t155, t168, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t169[j] as usize * 48));
																		let t170: R<2> = R(core::array::from_fn(|r| vmulq_u32(t159[r], vdupq_n_u32(48))));
																		let t171: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t159[r], vdupq_n_u32(48))));
																		let t172 = cat_w_n(lo_n(t170), lo_n(t171));
																		let t173 = splat64_n((x24.as_mut_ptr() as *const u8) as usize as u64) + t172;
																		let t174 = cat_w_n(lo_n(t173), hi_n(t173));
																		iddf877c58dfc0a21(l, lid0, t155, x1b, x1i, 2u32, t174);
																		if !(0i32 != 0) { break; }
																	}
																	let mut t175 = t155;
																	loop {
																		x25 = i7f5aa8269f3273ed(l, lid0, t175, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		let t176 = cne_r(x25, t13);
																		let t177 = t175 & t176;
																		{
																			res = bsl_r(t177, x25, res);
																			live = live & !t177;
																		}
																		t175 = t175 & live;
																		if any_n(&t175) {
																			let t178 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
																			t175 = t175 & t178;
																		}
																		if !any_n(&t175) { break; }
																	}
																}
																let t179 = t147 & live;
																let t180 = x22;
																x22 = x22.wrapping_add(1u32);
																t147 = t147 & live;
															}
														}
													}
													let t181 = t117 & !t119;
													if any_n(&t181) {
														let mut t182 = t181;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t182, x15, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
															let t183 = splat_n(13u32);
															res = bsl_r(t182, t183, res);
															live = live & !t182;
															t182 = t182 & live;
															if any_n(&t182) {
																let t184 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
																t182 = t182 & t184;
															}
															if !any_n(&t182) { break; }
														}
													}
												}
											}
											let t185: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t80[r])));
											if any_n(&t185) {
												let t186 = x14 + splat64_n(1i64 as u64);
												let t187 = x14;
												x14 = bsl_w_n(t185, t186, x14);
											}
										}
										let t188 = t78 & live;
										let t189 = i56a3169ecac3ff5b(l, lid0, t188, x4, x13, x15);
										x15 = bsl_r(t188, t189, x15);
										t78 = t78 & live;
									}
									if any_n(&live) {
										res = bsl_r(live, t13, res);
										live = live & !live;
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

/// `blk`.
#[inline]
pub(super) unsafe fn i5ef1d9c4136f9f8c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = i14f33d75c3ffbad5(l, lid0, live, x0, x1);
	let t1 = t0 + splat64_n(16u64);
	let t2 = addrs_w_n(t1, live);
	res = ldj_u64_n(|j| (t2[j] as *const u8) as *const u8);
	return res;
}

/// `k0_pass_place_inner`.
pub(super) unsafe fn i5f2ffd19f41a3e74(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 8];
	let mut x18 = [[0u8; 136]; 8];
	let mut x8: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x17] = [Z2; 6];
	let [mut x14, mut x15, mut x16] = [Z4; 3];
	let mut live = splat_n(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat_n(32u32);
	let t3 = x7 * t2;
	let t4 = iota_n(gid0);
	x9 = t4 - t3;
	let t5 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any_n(&t7) {
		let t9 = i5fa2641f06b4ba65(l, lid0, t7, arg5);
		let t10 = splat_n(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any_n(&live) {
		x12 = splat_n(4294967295u32);
		let t11 = x10.as_mut_ptr() as *const u8;
		x13 = i0d4ba4153be7d948(l, lid0, live, arg0, arg1, arg2, x9, t11, 0u32, &mut x11);
		let t12 = splat64_n(arg0 as usize as u64);
		let t13 = splat_n((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = ifa34a76351e5b729(l, lid0, live, t12, t13);
		let t14 = addrs_w_n(x14, live);
		x15 = ia9b7177a178b9517(l, lid0, live, arg0, arg2);
		let t15 = addrs_w_n(x15, live);
		let t16 = splat64_n(arg0 as usize as u64);
		let t17 = splat_n((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ifa34a76351e5b729(l, lid0, live, t16, t17);
		let t18 = addrs_w_n(x16, live);
		x17 = ie2bfa20544aba04b(l, lid0, live, x15);
		let t19 = words2(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t20 = words2(live);
		for j in 0..8 { if t20[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t21 = iota_n(0u32);
		let t22 = words2(t21);
		stj_u32_n(live, t0, |j| ((x18.as_mut_ptr() as *const u8) as *mut u8).add(t22[j] as usize * 136));
		let t23 = words2(live);
		for j in 0..8 { if t23[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t24 = words2(t21);
		stj_u32_n(live, t0, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t24[j] as usize * 136));
		let t25 = words2(live);
		for j in 0..8 { if t25[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t26 = splat64_n(0u64);
		let t27 = words2(t21);
		stj_u64_n(live, t26, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t27[j] as usize * 136));
		let t28 = splat_n(if 1i32 != 0 { 1 } else { 0 });
		let t29 = words2(t21);
		stj_u8_n(live, t28, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t29[j] as usize * 136));
		let t30 = splat_n(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t31 = words2(t21);
		stj_u32_n(live, t30, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t31[j] as usize * 136));
		x19 = 0u32;
		loop {
			if !(x19 < 8u32) { break; }
			let t32 = i9ca2d59eba7ec6f2(l, lid0, live, x17);
			let t33 = splat_n(8u32);
			let t34 = t33 * x9;
			let t35 = splat_n(x19);
			let t36 = t34 + t35;
			let t37 = splat_n(4u32);
			let t38 = t37 * t36;
			let t39 = t32 + t38;
			let t40: R<2> = lo_n(t39);
			let t41 = x14 + cat_w_n(t40, Z2);
			let t42 = addrs_w_n(t41, live);
			let t43 = ldj_u32_n(|j| (t42[j] as *const u8) as *const u8);
			let t44 = words2(t21);
			stj_u32_n(live, t43, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t44[j] as usize * 136));
			let t45: u32 = (arg1.wrapping_add((4u32.wrapping_add(x19) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t46 = splat64_n(arg0 as usize as u64);
			let t47 = splat_n(t45);
			let t48 = ifa34a76351e5b729(l, lid0, live, t46, t47);
			let t49 = words2(t21);
			stj_u64_n(live, t48, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x19 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t49[j] as usize * 136));
			let t50 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t51 = x10.as_mut_ptr() as *const u8;
		let t52 = x18.as_mut_ptr() as *const u8;
		let t53 = i5ee75b69cf4eaec6(l, lid0, live, t51, 0u32, t52, 0u32, x13, &mut x12);
	}
}

/// `stats_of`.
pub(super) unsafe fn i5f653a978684a4c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 36]; 8] {
	let mut x2 = [[0u8; 36]; 8];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 8] = [[0u8; 36]; 8];
	if !any_n(&live) { return res; }
	let t0 = icb5ef88dc7db2250(l, lid0, live, x0);
	let t1 = iota_n(0u32);
	let t2 = words2(t1);
	stj_u32_n(live, t0, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t2[j] as usize * 36));
	let t3 = i68e51a3a3fe798a6(l, lid0, live, x0);
	let t4 = words2(t1);
	stj_u32_n(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t4[j] as usize * 36));
	let t5 = i271e05f276ffb34c(l, lid0, live, x0);
	let t6 = words2(t1);
	stj_u32_n(live, t5, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = words2(t1);
	stj_u32_n(live, x1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t7[j] as usize * 36));
	let t8 = splat_n(6u32);
	let t9 = words2(t1);
	stj_u32_n(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat_n(2u32);
	let t11 = words2(t1);
	stj_u32_n(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 36));
	x3 = 0u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t12 = ix_on_n(live, t1);
		let t13 = ld_u32_n((x2.as_mut_ptr() as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t12, 36);
		let t14 = id636453c870f835d(l, lid0, live, x0, t13);
		let t15 = splat_n(1024u32);
		let t16 = t14 + t15;
		let t17 = splat_n(1u32);
		let t18 = t16 - t17;
		let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-10))));
		let t20 = words2(t1);
		stj_u32_n(live, t19, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t20[j] as usize * 36));
		let t21 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `order_rank_items_n`.
pub(super) unsafe fn i5f904f1d00afe570(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let [mut x6_92, mut x6_120] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ifc746e9a957ed636(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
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
		t8 = bsl_r(t10, x6_92, t8);
	}
	res = t8;
	return res;
}

/// `delta_stopped`.
#[inline]
pub(super) unsafe fn i5fa2641f06b4ba65(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any_n(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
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

/// `kill_rank`.
pub(super) unsafe fn i608e53cc518809b9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat_n(!63u32);
	x3 = x2 & t0;
	let t1 = splat_n(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any_n(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any_n(&t11) {
			let t13 = i455bae14c720f7a5(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat_n(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat_n(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn i60a6117cd69cc18e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<8> = lo(t3);
	let t5 = t1 + cat_w(t4, Z8);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
}

/// `part_of`.
pub(super) unsafe fn i61081bbe9af63b42(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64_n(4u64);
	let t4 = addrs_w_n(t3, live);
	x3 = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
	let t5 = splat_n(4294967295u32);
	let t6 = ceq_r(x3, t5);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		let t10 = splat64_n(0i64 as u64);
		t7 = bsl_w_n(t8, t10, t7);
	}
	if any_n(&t9) {
		let t11 = iota_n(x1i);
		let t12 = ix_on_n(t9, t11);
		let t13 = ld_u64_n(x1b as *const u8, t12, 64);
		let t14 = ix_on_n(t9, t11);
		let t15 = ld_u32_n(x1b.wrapping_add(36u64 as usize) as *const u8, t14, 64);
		let t16 = splat_n(4u32);
		let t17 = t16 * x2;
		let t18 = t15 + t17;
		let t19: R<2> = lo_n(t18);
		let t20 = t13 + cat_w_n(t19, Z2);
		let t21 = addrs_w_n(t20, t9);
		let t22 = ldj_u32_n(|j| (t21[j] as *const u8) as *const u8);
		let t23 = i7bc93112cbea6d76(l, lid0, t9, x0b, x0i, t22, x3);
		t7 = bsl_w_n(t9, t23, t7);
	}
	res = t7;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i61d591f992e0593d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = addrs_w_n(x1, live);
	let t1 = ldj_u32_n(|j| (t0[j] as *const u8) as *const u8);
	let t2 = x0 + splat64_n(12u64);
	let t3 = addrs_w_n(t2, live);
	let t4 = ldj_u32_n(|j| (t3[j] as *const u8) as *const u8);
	let t5 = cge_r(t1, t4);
	let t6 = live & t5;
	{
		let t7 = Z2;
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any_n(&live) {
		let t8 = addrs_w_n(x0, live);
		let t9 = ldj_u64_n(|j| (t8[j] as *const u8) as *const u8);
		let t10 = ldj_u32_n(|j| (t0[j] as *const u8) as *const u8);
		let t11 = t10;
		let t12 = splat_n(1u32);
		let t13 = t10 + t12;
		sta_u32_n(x1, live, t13);
		let t14: R<2> = lo_n(t11);
		let t15 = t9 + cat_w_n(t14, Z2);
		let t16 = addrs_w_n(t15, live);
		x3 = ldj_u8_n(|j| (t16[j] as *const u8) as *const u8);
		let t17 = x0 + splat64_n(16u64);
		let t18: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t19 = ldj_u8_n(|j| (t18[j] as *const u8) as *const u8);
		let t20: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t19[r])));
		let t21 = splat_n(92u32);
		let t22 = cne_r(x3, t21);
		let t23 = t20 | t22;
		let t24 = live & t23;
		if any_n(&t24) {
			let t25 = splat_n(128u32);
			let t26 = clt_r(x3, t25);
			let mut t27 = Z2;
			let t28 = t24 & t26;
			let t29 = t24 & !t26;
			{
				t27 = bsl_r(t28, t12, t27);
			}
			{
				let t30 = splat_n(224u32);
				let t31 = clt_r(x3, t30);
				let mut t32 = Z2;
				let t33 = t29 & t31;
				let t34 = t29 & !t31;
				{
					let t35 = splat_n(2u32);
					t32 = bsl_r(t33, t35, t32);
				}
				{
					let t36 = splat_n(240u32);
					let t37 = clt_r(x3, t36);
					let mut t38 = Z2;
					let t39 = t34 & t37;
					let t40 = t34 & !t37;
					{
						let t41 = splat_n(3u32);
						t38 = bsl_r(t39, t41, t38);
					}
					{
						let t42 = splat_n(4u32);
						t38 = bsl_r(t40, t42, t38);
					}
					t32 = bsl_r(t34, t38, t32);
				}
				t27 = bsl_r(t29, t32, t27);
			}
			x4 = t27;
			sta_u32_n(x2, t24, x3);
			x5 = 1u32;
			let mut t43 = t24;
			loop {
				let t44 = splat_n(x5);
				let t45 = clt_r(t44, x4);
				let t46 = ldj_u32_n(|j| (t0[j] as *const u8) as *const u8);
				let t47 = x0 + splat64_n(12u64);
				let t48: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(12u64 as u64 as usize));
				let t49 = ldj_u32_n(|j| (t48[j] as *const u8) as *const u8);
				let t50 = clt_r(t46, t49);
				let t51 = t45 & t50;
				t43 = t43 & t51;
				if !any_n(&t43) { break; }
				let t52 = addrs_w_n(x2, t43);
				let t53 = ldj_u32_n(|j| (t52[j] as *const u8) as *const u8);
				let t54 = ldj_u64_n(|j| (t8[j] as *const u8) as *const u8);
				let t55 = ldj_u32_n(|j| (t0[j] as *const u8) as *const u8);
				let t56 = t55;
				let t57 = t55 + t12;
				sta_u32_n(x1, t43, t57);
				let t58: R<2> = lo_n(t56);
				let t59 = t54 + cat_w_n(t58, Z2);
				let t60 = addrs_w_n(t59, t43);
				let t61 = ldj_u8_n(|j| (t60[j] as *const u8) as *const u8);
				let t62: R<2> = R(core::array::from_fn(|r| vshlq_u32(t61[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t63 = t53 | t62;
				sta_u32_n(x2, t43, t63);
				let t64 = t43 & live;
				let t65 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t24, x4, res);
			live = live & !t24;
		}
		if any_n(&live) {
			let t66 = ldj_u32_n(|j| (t0[j] as *const u8) as *const u8);
			let t67 = x0 + splat64_n(12u64);
			let t68: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(12u64 as u64 as usize));
			let t69 = ldj_u32_n(|j| (t68[j] as *const u8) as *const u8);
			let t70 = cge_r(t66, t69);
			let t71 = live & t70;
			if any_n(&t71) {
				let t72 = i462c933cbe627736(l, lid0, t71, t21, x2);
				res = bsl_r(t71, t72, res);
				live = live & !t71;
			}
			if any_n(&live) {
				let t73 = ldj_u64_n(|j| (t8[j] as *const u8) as *const u8);
				let t74 = ldj_u32_n(|j| (t0[j] as *const u8) as *const u8);
				let t75 = t74;
				let t76 = t74 + t12;
				sta_u32_n(x1, live, t76);
				let t77: R<2> = lo_n(t75);
				let t78 = t73 + cat_w_n(t77, Z2);
				let t79 = addrs_w_n(t78, live);
				x6 = ldj_u8_n(|j| (t79[j] as *const u8) as *const u8);
				let t80 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t81: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t80[r])));
				let t82: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t81[r])));
				let t83: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t82[r])));
				let t84: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t83[r])));
				let t85: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t84[r])));
				let t86: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t85[r])));
				let t87 = t86;
				't88: {
					let t89: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], Z))));
					if any_n(&t89) {
						let t90 = splat_n(34u32);
						let t91 = i462c933cbe627736(l, lid0, t89, t90, x2);
						res = bsl_r(t89, t91, res);
						live = live & !t89;
					}
					let t92: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(1)))));
					if any_n(&t92) {
						let t93 = i462c933cbe627736(l, lid0, t92, t21, x2);
						res = bsl_r(t92, t93, res);
						live = live & !t92;
					}
					let t94: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(2)))));
					if any_n(&t94) {
						let t95 = splat_n(10u32);
						let t96 = i462c933cbe627736(l, lid0, t94, t95, x2);
						res = bsl_r(t94, t96, res);
						live = live & !t94;
					}
					let t97: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(3)))));
					if any_n(&t97) {
						let t98 = splat_n(9u32);
						let t99 = i462c933cbe627736(l, lid0, t97, t98, x2);
						res = bsl_r(t97, t99, res);
						live = live & !t97;
					}
					let t100: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(4)))));
					if any_n(&t100) {
						let t101 = splat_n(13u32);
						let t102 = i462c933cbe627736(l, lid0, t100, t101, x2);
						res = bsl_r(t100, t102, res);
						live = live & !t100;
					}
					let t103: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(5)))));
					if any_n(&t103) {
						let t104 = ic8fc333cbd93e722(l, lid0, t103, x0, x1);
						x7 = bsl_r(t103, t104, x7);
						let t105 = splat_n(4294967295u32);
						let t106 = ceq_r(x7, t105);
						let mut t107 = Z2;
						let t108 = t103 & t106;
						let t109 = t103 & !t106;
						{
							t107 = bsl_r(t108, t105, t107);
						}
						if any_n(&t109) {
							let t110: R<2>;
							let t111 = bits_n(&t109);
							if t111.count_ones() <= 2 {
								let t112 = words2(x7);
								let t113 = words4(x2);
								let mut t114 = [0u32; 8];
								let mut t115 = t111;
								while t115 != 0 {
									let j = t115.trailing_zeros() as usize;
									t115 &= t115 - 1;
									let t116 = splat_n(t112[j]);
									let t117 = i918e197befd47998(l, lid0, splat_n(u32::MAX), t116, ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8);
									t114[j] = vgetq_lane_u32::<0>(t117[0]);
								}
								t110 = regs2(t114);
							} else {
								t110 = i462c933cbe627736(l, lid0, t109, x7, x2);
							}
							t107 = bsl_r(t109, t110, t107);
						}
						res = bsl_r(t103, t107, res);
						live = live & !t103;
					}
					let t118: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t87[r], vdupq_n_u32(6)))));
					if any_n(&t118) {
						let t119 = ldj_u32_n(|j| (t0[j] as *const u8) as *const u8);
						let t120 = t119;
						let t121 = t119 - t12;
						sta_u32_n(x1, t118, t121);
						let t122 = i462c933cbe627736(l, lid0, t118, t21, x2);
						res = bsl_r(t118, t122, res);
						live = live & !t118;
					}
				}
			}
		}
	}
	res
}

/// `rel_put`.
#[inline]
pub(super) unsafe fn i622b6e86802ea966(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32, x4: R<4>) {
	let mut live = k;
	let t0 = splat_n(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w_n(lo_n(t1), Z2);
	let t3 = ib9d2de1b3b83fd6c(l, lid0, live, x0, t2, x2, x3, x4);
}

/// `semi_key`.
pub(super) unsafe fn i62b8ccd0d1ca7b32(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<8>, x4: &mut R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = 1i32 != 0;
	let t1 = ibdf613a692fd58f2(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = ibdf613a692fd58f2(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z8;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `rows_rel`.
#[inline]
pub(super) unsafe fn i634b67ef59769b9f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `phase_stats`.
pub(super) unsafe fn i635451131549782f(l: &Launch, lid0: u32, x0: R<16>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<8>, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z8; 6];
	let [mut x13, mut x14, mut x16] = [Z16; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		let t0 = iota(x2i);
		let t1 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t2 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t3 = t1 * t2;
		let t4 = cge_r(x8, t3);
		if !any(&t4) { break; }
		let t5 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t6 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t7 = t5 * t6;
		x8 = x8 - t7;
		let t8 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t9 = iota(x2i);
	let t10 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t11x = [0u32; 32];
	let mut t11y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..32 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4)), vld1q_u32(t11x.as_ptr().add(8)), vld1q_u32(t11x.as_ptr().add(12)), vld1q_u32(t11x.as_ptr().add(16)), vld1q_u32(t11x.as_ptr().add(20)), vld1q_u32(t11x.as_ptr().add(24)), vld1q_u32(t11x.as_ptr().add(28))]);
	let t12 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t13x = [0u32; 32];
	let mut t13y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..32 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4)), vld1q_u32(t13x.as_ptr().add(8)), vld1q_u32(t13x.as_ptr().add(12)), vld1q_u32(t13x.as_ptr().add(16)), vld1q_u32(t13x.as_ptr().add(20)), vld1q_u32(t13x.as_ptr().add(24)), vld1q_u32(t13x.as_ptr().add(28))]);
	let t14 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	x11 = i9dc62015e99a40eb(l, lid0, splat(u32::MAX), x0, t14);
	let t15 = splat(1u32);
	let t16 = x10 + t15;
	let t17 = splat(1024u32);
	let t18 = t16 * t17;
	let t19 = clt_r(t18, x11);
	let mut t20 = Z8;
	let t21 = !t19;
	{
		let t22 = x10 + t15;
		let t23 = t22 * t17;
		t20 = bsl_r(t19, t23, t20);
	}
	{
		t20 = bsl_r(t21, x11, t20);
	}
	x12 = t20;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t24 = x10 * t17;
	let t25 = iota(x4);
	x15 = t24 + t25;
	let mut t26 = live;
	loop {
		let t27 = clt_r(x15, x12);
		t26 = t26 & t27;
		if !any(&t26) { break; }
		let t28 = ix_on(t26, t9);
		let t29 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 36);
		let t30 = n32(t26, 0);
		let t31 = if any_n(&t30) { ibb37ebc001671faf(l, lid0, t30, n64(x0, 0), n32(t29, 0), n32(x15, 0), n32(x9, 0)) } else { Z4 };
		let t32 = n32(t26, 1);
		let t33 = if any_n(&t32) { ibb37ebc001671faf(l, lid0.wrapping_add(8u32), t32, n64(x0, 1), n32(t29, 1), n32(x15, 1), n32(x9, 1)) } else { Z4 };
		let t34 = n32(t26, 2);
		let t35 = if any_n(&t34) { ibb37ebc001671faf(l, lid0.wrapping_add(16u32), t34, n64(x0, 2), n32(t29, 2), n32(x15, 2), n32(x9, 2)) } else { Z4 };
		let t36 = n32(t26, 3);
		let t37 = if any_n(&t36) { ibb37ebc001671faf(l, lid0.wrapping_add(24u32), t36, n64(x0, 3), n32(t29, 3), n32(x15, 3), n32(x9, 3)) } else { Z4 };
		x16 = j64([t31, t33, t35, t37]);
		let t38 = lt64s(x16, x13);
		let mut t39 = Z16;
		let t40 = t26 & t38;
		let t41 = t26 & !t38;
		{
			t39 = bsl_w(t40, x16, t39);
		}
		{
			t39 = bsl_w(t41, x13, t39);
		}
		x13 = bsl_w(t26, t39, x13);
		let t42 = lt64s(x14, x16);
		let mut t43 = Z16;
		let t44 = t26 & t42;
		let t45 = t26 & !t42;
		{
			t43 = bsl_w(t44, x16, t43);
		}
		{
			t43 = bsl_w(t45, x14, t43);
		}
		x14 = bsl_w(t26, t43, x14);
		let t46 = t26 & live;
		let t47 = splat(x5);
		x15 = x15 + t47;
	}
	x13 = i2e07af6cd76c9d65(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i2e07af6cd76c9d65(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
		return;
	} else {
		let t48 = Z8;
		let t49 = cne_r(t25, t48);
		let t50 = live & t49;
		{
			live = live & !t50;
		}
		if any(&live) {
			let t51 = iota(x1i);
			let t52 = ix_on(live, t51);
			let t53 = ld_u64(x1b as *const u8, t52, 40);
			let t54 = ix_on(live, t51);
			let t55 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t54, 40);
			let t56 = splat(16u32);
			let t57 = t56 * x3;
			let t58 = t55 + t57;
			let t59: R<8> = lo(t58);
			let t60 = t53 + cat_w(t59, Z8);
			sta_u64(t60, live, x13);
			let t61 = ix_on(live, t51);
			let t62 = ld_u64(x1b as *const u8, t61, 40);
			let t63 = ix_on(live, t51);
			let t64 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t63, 40);
			let t65 = t56 * x3;
			let t66 = t64 + t65;
			let t67 = splat(8u32);
			let t68 = t66 + t67;
			let t69: R<8> = lo(t68);
			let t70 = t62 + cat_w(t69, Z8);
			sta_u64(t70, live, x14);
		}
	}
}

/// `ix_rank`.
pub(super) unsafe fn i637c584a7f4a764b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat_n(!63u32);
	x3 = x2 & t0;
	let t1 = splat_n(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any_n(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any_n(&t11) {
			let t13 = i7328133c17b4ac58(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat_n(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat_n(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `src_cmp`.
pub(super) unsafe fn i63da2edc37866ba4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = 0u32;
	x4 = if42ccfb65eb1e3be(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat_n(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any_n(&t0) { break; }
		let t3 = iota_n(x0i);
		let t4 = ix_on_n(t0, t3);
		let t5 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64_n(48u32.wrapping_add(x3) as u64);
		let t7 = addrs_w_n(t6, t0);
		x5 = ldj_u8_n(|j| (t7[j] as *const u8) as *const u8);
		x6 = i7bc93112cbea6d76(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i7bc93112cbea6d76(l, lid0, t0, x0b, x0i, x2, x5);
		let t8 = ne64_n(x6, x7);
		let t9 = t0 & t8;
		{
			let t10 = lt64s_n(x6, x7);
			let mut t11 = Z2;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				let t14 = splat_n((-1i32) as u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				let t15 = splat_n(1i32 as u32);
				t11 = bsl_r(t13, t15, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t16 = t0 & live;
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t18 = splat_n(0i32 as u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `sk_group_steps`.
pub(super) unsafe fn i643f860dfec0180b(l: &Launch, lid0: u32, x0: R<16>, x1: R<8>, x2: R<16>, x3: u32, mut x4: R<8>, x5: u32, x6: u32, arg8: *const u8) -> R<8> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z8; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = Z8;
	x8 = t0;
	x9 = 0u32;
	loop {
		let t1 = splat(x9);
		let t2 = clt_r(t1, x1);
		if !any(&t2) { break; }
		x10 = x5.wrapping_add(x9);
		let t3 = iota(x10);
		let t4 = clt_r(t3, x1);
		let mut t5 = Z8;
		let t6 = !t4;
		{
			let t7: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r])));
			let t8: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r])));
			let t9 = cat_w(t7, t8);
			let t10 = x0 + t9;
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x11 = t5;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z8;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i2a1babb70acd0c91(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z8;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z8;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t3 - x13;
			let t27 = cat_w(lo(t26), Z8);
			let t28 = n32(t23, 0);
			let t29 = if any_n(&t28) { if37f7bfef69d0f26(l, lid0, t28, n64(t27, 0)) } else { Z2 };
			let t30 = n32(t23, 1);
			let t31 = if any_n(&t30) { if37f7bfef69d0f26(l, lid0.wrapping_add(8u32), t30, n64(t27, 1)) } else { Z2 };
			let t32 = n32(t23, 2);
			let t33 = if any_n(&t32) { if37f7bfef69d0f26(l, lid0.wrapping_add(16u32), t32, n64(t27, 2)) } else { Z2 };
			let t34 = n32(t23, 3);
			let t35 = if any_n(&t34) { if37f7bfef69d0f26(l, lid0.wrapping_add(24u32), t34, n64(t27, 3)) } else { Z2 };
			let t36 = j32([t29, t31, t33, t35]);
			let t37 = cat_w(lo(x11), Z8);
			let t38 = n32(t23, 0);
			let t39 = if any_n(&t38) { if37f7bfef69d0f26(l, lid0, t38, n64(t37, 0)) } else { Z2 };
			let t40 = n32(t23, 1);
			let t41 = if any_n(&t40) { if37f7bfef69d0f26(l, lid0.wrapping_add(8u32), t40, n64(t37, 1)) } else { Z2 };
			let t42 = n32(t23, 2);
			let t43 = if any_n(&t42) { if37f7bfef69d0f26(l, lid0.wrapping_add(16u32), t42, n64(t37, 2)) } else { Z2 };
			let t44 = n32(t23, 3);
			let t45 = if any_n(&t44) { if37f7bfef69d0f26(l, lid0.wrapping_add(24u32), t44, n64(t37, 3)) } else { Z2 };
			let t46 = j32([t39, t41, t43, t45]);
			let t47 = t36 + t46;
			t24 = bsl_r(t23, t47, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t48 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t49 = ne64(x2, splat64(0u64));
		let t50 = cne_r(x11, t0);
		let t51 = t49 & t50;
		{
			let t52 = splat(x3);
			let t53 = t52 + x4;
			let t54 = t53 + x14_0;
			let t55 = t3 - x13;
			let t56 = cat_w(lo(t55), Z8);
			let t57 = n32(t51, 0);
			let t58 = if any_n(&t57) { i1e46a96656f28df3(l, lid0, t57, n64(x2, 0), n32(t54, 0), n64(t56, 0)) } else { Z2 };
			let t59 = n32(t51, 1);
			let t60 = if any_n(&t59) { i1e46a96656f28df3(l, lid0.wrapping_add(8u32), t59, n64(x2, 1), n32(t54, 1), n64(t56, 1)) } else { Z2 };
			let t61 = n32(t51, 2);
			let t62 = if any_n(&t61) { i1e46a96656f28df3(l, lid0.wrapping_add(16u32), t61, n64(x2, 2), n32(t54, 2), n64(t56, 2)) } else { Z2 };
			let t63 = n32(t51, 3);
			let t64 = if any_n(&t63) { i1e46a96656f28df3(l, lid0.wrapping_add(24u32), t63, n64(x2, 3), n32(t54, 3), n64(t56, 3)) } else { Z2 };
			let t65 = j32([t58, t60, t62, t64]);
			let t66 = cat_w(lo(x11), Z8);
			let t67 = n32(t51, 0);
			let t68 = if any_n(&t67) { i1e46a96656f28df3(l, lid0, t67, n64(x2, 0), n32(t65, 0), n64(t66, 0)) } else { Z2 };
			let t69 = n32(t51, 1);
			let t70 = if any_n(&t69) { i1e46a96656f28df3(l, lid0.wrapping_add(8u32), t69, n64(x2, 1), n32(t65, 1), n64(t66, 1)) } else { Z2 };
			let t71 = n32(t51, 2);
			let t72 = if any_n(&t71) { i1e46a96656f28df3(l, lid0.wrapping_add(16u32), t71, n64(x2, 2), n32(t65, 2), n64(t66, 2)) } else { Z2 };
			let t73 = n32(t51, 3);
			let t74 = if any_n(&t73) { i1e46a96656f28df3(l, lid0.wrapping_add(24u32), t73, n64(x2, 3), n32(t65, 3), n64(t66, 3)) } else { Z2 };
			let t75 = j32([t68, t70, t72, t74]);
		}
		x4 = x4 + x14_4;
		let t76 = cne_r(x12_4, t0);
		if any(&t76) {
			let t77 = splat(1u32);
			x8 = x12_4 - t77;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `merge_places_items_n`.
pub(super) unsafe fn i646dce5ba055d9fc(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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
		let t16 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22 = iec923a33b47f9a1a(l, lid0, t14, t16, t21);
		let t23 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i1defd55ba1c63eef(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = t28 + t29;
		let t31 = t25 * t30;
		let t32: R<8>;
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words8(t22);
			let t35 = words8(t31);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = iec923a33b47f9a1a(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i64ca4bf1e36de82e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = splat_n(8u32);
	let t1 = t0 * x2;
	let t2 = splat_n(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo_n(t3);
	let t5 = x0 + cat_w_n(t4, Z2);
	let t6 = addrs_w_n(t5, live);
	x3 = ldj_u64_n(|j| (t6[j] as *const u8) as *const u8);
	let t7 = splat_n(376u32);
	let t8 = t7 + x2;
	let t9: R<2> = lo_n(t8);
	let t10 = x0 + cat_w_n(t9, Z2);
	let t11 = addrs_w_n(t10, live);
	let t12 = ldj_u8_n(|j| (t11[j] as *const u8) as *const u8);
	let t13 = Z2;
	let t14 = cne_r(t12, t13);
	let mut t15 = Z4;
	let t16 = live & t14;
	let t17 = live & !t14;
	{
		let t18 = t0 * x1;
		let t19: R<2> = lo_n(t18);
		let t20 = x3 + cat_w_n(t19, Z2);
		let t21 = x0 + t20;
		let t22 = addrs_w_n(t21, t16);
		let t23 = ldj_u64_n(|j| (t22[j] as *const u8) as *const u8);
		t15 = bsl_w_n(t16, t23, t15);
	}
	{
		let t24 = splat_n(4u32);
		let t25 = t24 * x1;
		let t26: R<2> = lo_n(t25);
		let t27 = x3 + cat_w_n(t26, Z2);
		let t28 = x0 + t27;
		let t29 = addrs_w_n(t28, t17);
		let t30 = ldj_u32_n(|j| (t29[j] as *const u8) as *const u8);
		let t31 = sx64_n(t30);
		t15 = bsl_w_n(t17, t31, t15);
	}
	res = t15;
	return res;
}

/// `work_of`.
pub(super) unsafe fn i64d2ff7dbcea1198(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [Z2; 14];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any_n(&live) { return res; }
	let t0 = splat_n(552u32);
	let t1 = id28abd1ba1f27ae7(l, lid0, live, t0);
	let t2: R<2> = lo_n(t1);
	x2_0 = x0 + cat_w_n(t2, Z2);
	let t3 = addrs_w_n(x2_0, live);
	x2_8 = x1;
	let t4 = splat_n(64u32);
	let t5 = x1 + t4;
	let t6 = splat_n(1u32);
	let t7 = t5 - t6;
	x2_12 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat_n(4u32);
	let t9 = t8 * x1;
	let t10 = x3 + t9;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = t8 * x1;
	let t12 = x3 + t11;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = t8 * x1;
	let t14 = x3 + t13;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = x2_12 + t6;
	let t16 = t8 * t15;
	let t17 = x3 + t16;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = x2_12 + t6;
	let t19 = t8 * t18;
	let t20 = x3 + t19;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = t8 * x1;
	let t22 = x3 + t21;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = t8 * x1;
	let t24 = x3 + t23;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = t8 * x1;
	let t26 = x3 + t25;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = x1 + t6;
	let t28 = t8 * t27;
	let t29 = x3 + t28;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = t8 * x1;
	let t31 = x3 + t30;
	x3 = id28abd1ba1f27ae7(l, lid0, live, t31);
	x2_56 = x3;
	let mut t32 = [[0u8; 64]; 8];
	let t33 = words4(x2_0);
	let t34 = words2(x2_8);
	let t35 = words2(x2_12);
	let t36 = words2(x2_16);
	let t37 = words2(x2_20);
	let t38 = words2(x2_24);
	let t39 = words2(x2_28);
	let t40 = words2(x2_32);
	let t41 = words2(x2_36);
	let t42 = words2(x2_40);
	let t43 = words2(x2_44);
	let t44 = words2(x2_48);
	let t45 = words2(x2_52);
	let t46 = words2(x2_56);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t46[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i64ed45169242bd0d(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<16> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z8; 4];
	let [mut x1, mut x2] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z8;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i20da87fa50dd27d7(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<8> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<8> = lo(t15);
			let t20: R<8> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z8), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27 = id26a7ef4e4c5e229(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = t10 & live;
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = x6 - t28;
		}
	}
	let t31: R<8> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t32 = cne_r(t31, t3);
	let t33 = live & t32;
	{
		let t34 = id26a7ef4e4c5e229(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), Z8);
	res = id26a7ef4e4c5e229(l, lid0, live, x1, t35);
	return res;
}

/// `span_set`.
pub(super) unsafe fn i6501d1d3d2655951(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) {
	let mut x5 = Z4;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = splat_n(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w_n(lo_n(t1), Z2);
	let t2 = Z2;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat_n(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<2> = lo_n(x2);
		let t9 = cat_w_n(t8, Z2) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat_n(t10 as u32);
		let t12 = splat_n((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[2]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[3]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<2> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4))]);
		let t15: R<2> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4))]);
		let t16 = cat_w_n(t14, t15);
		let t17: R<2> = lo_n(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18: R<2> = lo_n(x1);
	let t19 = x0 + cat_w_n(t18, Z2);
	sta_u32_n(t19, live, t4);
	let t20 = splat_n(4u32);
	let t21 = x1 + t20;
	let t22: R<2> = lo_n(t21);
	let t23 = x0 + cat_w_n(t22, Z2);
	sta_u32_n(t23, live, x3);
}

/// `runs_set`.
pub(super) unsafe fn i653662af0ab7c172(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = x0 + splat64_n(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	let t1 = addrs_w_n(t0, live);
	x4 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	let t2 = x0 + splat64_n(376u32.wrapping_add(x2) as u64);
	let t3 = addrs_w_n(t2, live);
	let t4 = ldj_u8_n(|j| (t3[j] as *const u8) as *const u8);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = t6 & live;
	if any_n(&t7) {
		let t8 = splat_n(8u32);
		let t9 = t8 * x1;
		let t10: R<2> = lo_n(t9);
		let t11 = x4 + cat_w_n(t10, Z2);
		let t12 = x0 + t11;
		sta_u64_n(t12, live, x3);
	} else {
		let t13: R<2> = lo_n(x3);
		let t14 = splat_n(4u32);
		let t15 = t14 * x1;
		let t16: R<2> = lo_n(t15);
		let t17 = x4 + cat_w_n(t16, Z2);
		let t18 = x0 + t17;
		sta_u32_n(t18, live, t13);
	}
}

/// `state_live`.
pub(super) unsafe fn i657c78f6584def85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i2eb4cecb1cf74690(l, lid0, live, x0, x1, x2);
	let t0 = splat_n(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = iaf29fa530fc3ee75(l, lid0, live, x0, x3);
		x4 = ib81baa8222201241(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any_n(&t5) { break; }
			let t7 = ia468854036d71917(l, lid0, t5, x0, x5);
			let t8 = i8a56040dd0eb18c0(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any_n(&t11) {
				let t12 = iota_n(0u32);
				let t13 = ix_on_n(t11, t12);
				x5 = ld_u32_n((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any_n(&live) {
			let t15 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `k_arity`.
pub(super) unsafe fn i659fac6f66a38214(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> R<2> {
	let mut x1 = [[0u8; 32]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
	let t1 = splat_n(3u32);
	let t2 = iota_n(0u32);
	let t3 = words2(t2);
	stj_u32_n(live, t1, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 32));
	let t4 = splat_n(6u32);
	let t5 = words2(t2);
	stj_u32_n(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 32));
	let t6 = words2(t2);
	stj_u32_n(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t6[j] as usize * 32));
	let t7 = words2(t2);
	stj_u32_n(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t7[j] as usize * 32));
	let t8 = words2(t2);
	stj_u32_n(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 32));
	let t9 = words2(t2);
	stj_u32_n(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t9[j] as usize * 32));
	let t10 = splat_n(2u32);
	let t11 = words2(t2);
	stj_u32_n(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t11[j] as usize * 32));
	let t12 = words2(t2);
	stj_u32_n(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t12[j] as usize * 32));
	let t13 = ix_on_n(live, t2);
	res = ld_u32_n((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u8, t13, 32);
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i65b5a0c1d9d3e275(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ic4a71c728c8a0bee(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `consolidate_place_inner`.
pub(super) unsafe fn i65f32d88b51dc644(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i1412dc82e41ce654(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = splat(u32::MAX);
	let t20 = n32(t19, 0);
	let t21 = if any_n(&t20) { ifa34a76351e5b729(l, lid0, t20, n64(t17, 0), n32(t18, 0)) } else { Z4 };
	let t22 = n32(t19, 1);
	let t23 = if any_n(&t22) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t22, n64(t17, 1), n32(t18, 1)) } else { Z4 };
	let t24 = n32(t19, 2);
	let t25 = if any_n(&t24) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t24, n64(t17, 2), n32(t18, 2)) } else { Z4 };
	let t26 = n32(t19, 3);
	let t27 = if any_n(&t26) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t26, n64(t17, 3), n32(t18, 3)) } else { Z4 };
	let t28 = j64([t21, t23, t25, t27]);
	let t29 = iota(0u32);
	let t30 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t29, 40);
	let t31 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t28, t30);
	let t32 = splat64(arg0 as usize as u64);
	let t33 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t34 = splat(u32::MAX);
	let t35 = n32(t34, 0);
	let t36 = if any_n(&t35) { ifa34a76351e5b729(l, lid0, t35, n64(t32, 0), n32(t33, 0)) } else { Z4 };
	let t37 = n32(t34, 1);
	let t38 = if any_n(&t37) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t37, n64(t32, 1), n32(t33, 1)) } else { Z4 };
	let t39 = n32(t34, 2);
	let t40 = if any_n(&t39) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t39, n64(t32, 2), n32(t33, 2)) } else { Z4 };
	let t41 = n32(t34, 3);
	let t42 = if any_n(&t41) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t41, n64(t32, 3), n32(t33, 3)) } else { Z4 };
	x17 = j64([t36, t38, t40, t42]);
	let t43 = addrs_w(x17, splat(u32::MAX));
	i38662cfbacf5580e(l, lid0, t16.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `n_out`.
pub(super) unsafe fn i664ac232a0ea22b6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64_n(0u64);
	let t4 = addrs_w_n(t3, live);
	res = ldj_u32_n(|j| (t4[j] as *const u8) as *const u8);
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

/// `clif_rel_get`.
pub(super) unsafe fn i670d1083a5f14bd0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [Z2; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [Z4; 17];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x5 = 0u64;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64_n(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = x0 + splat64_n(x5.wrapping_add(144u64));
	let t3 = addrs_w_n(t2, live);
	x14 = ldj_u64_n(|j| (t3[j] as *const u8) as *const u8);
	let t4 = ne64_n(x14, splat64_n(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	let t5 = splat_n(0i32 as u32);
	let t6 = cne_r(x15, t5);
	let t7 = live & t6;
	if any_n(&t7) {
		x16 = x5;
		x10 = splat64_n(x16);
		let mut t8 = t7;
		let mut t9 = Z2;
		loop {
			let t10 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			t8 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t8[r], t9[r]), t10[r])));
			if !any_n(&t8) { break; }
			let mut t11 = Z2;
			let t12 = x10 + splat64_n(8u64);
			let t13 = x0 + t12;
			let t14 = addrs_w_n(t13, t8);
			x17 = ldj_u32_n(|j| (t14[j] as *const u8) as *const u8);
			let t15 = x10 + splat64_n(144u64);
			let t16 = x0 + t15;
			let t17 = addrs_w_n(t16, t8);
			x13 = ldj_u64_n(|j| (t17[j] as *const u8) as *const u8);
			let t18 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
			let t19 = ne64_n(x13, splat64_n(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t19[r])));
			let t20 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t20[r], vdupq_n_u32(255))));
			let t21 = cne_r(x20, t5);
			let t22 = t8 & t21;
			if any_n(&t22) {
				let t23 = x10 + splat64_n(4u64);
				let t24 = x0 + t23;
				let t25 = addrs_w_n(t24, t22);
				x21 = ldj_u32_n(|j| (t25[j] as *const u8) as *const u8);
				let t26 = splat_n(64u32);
				x22 = x21 & t26;
				let t27 = cne_r(x22, t0);
				let mut t28 = Z4;
				let t29 = t22 & t27;
				let t30 = t22 & !t27;
				{
					let t31 = splat64_n(x8);
					t28 = bsl_w_n(t29, t31, t28);
				}
				{
					t28 = bsl_w_n(t30, x10, t28);
				}
				x23 = t28;
				x24 = x23 + x13;
				let t32 = x10 + splat64_n(152u64);
				let t33 = x0 + t32;
				let t34 = addrs_w_n(t33, t22);
				x25 = ldj_u64_n(|j| (t34[j] as *const u8) as *const u8);
				let t35 = x10 + splat64_n(160u64);
				let t36 = x0 + t35;
				let t37 = addrs_w_n(t36, t22);
				x26 = ldj_u32_n(|j| (t37[j] as *const u8) as *const u8);
				let t38 = ne64_n(x25, splat64_n(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r])));
				let t39 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r])));
				let t40 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t40[r], vdupq_n_u32(255))));
				x30 = x10 + x25;
				let t41 = cne_r(x29, t5);
				let mut t42 = Z4;
				let t43 = t22 & t41;
				let t44 = t22 & !t41;
				{
					t42 = bsl_w_n(t43, x30, t42);
				}
				{
					t42 = bsl_w_n(t44, x24, t42);
				}
				x31 = t42;
				x32 = x31;
				x10 = bsl_w_n(t22, x32, x10);
				t11 = t11 | t22;
			}
			let t45 = t8 & !t21;
			if any_n(&t45) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_w_n(t45, x33, x11);
				x12 = bsl_r(t45, x34, x12);
				t9 = t9 | t45;
			}
		}
		x35 = x6 - x12;
		x36 = x11 + splat64_n(40u64);
		x37 = i14bfea601b9fee85(l, lid0, t7, x0, x36, x35, x7);
		x38 = x37;
		x9 = bsl_w_n(t7, x38, x9);
	}
	let t46 = live & !t6;
	if any_n(&t46) {
		let t47 = x0 + splat64_n(x5.wrapping_add(8u64));
		let t48 = addrs_w_n(t47, t46);
		x39 = ldj_u32_n(|j| (t48[j] as *const u8) as *const u8);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u64);
		let t49 = splat64_n(x41);
		x42 = i14bfea601b9fee85(l, lid0, t46, x0, t49, x40, x7);
		x43 = x42;
		x9 = bsl_w_n(t46, x43, x9);
	}
	res = x9;
	return res;
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn i671a1d0f7d465fb4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = n32(live, 0);
					let t12 = if any_n(&t11) { Some(i3beb80533c0f0d14(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(i3beb80533c0f0d14(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(i3beb80533c0f0d14(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(i3beb80533c0f0d14(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
					t6 = t12.or(t14).or(t16).or(t18).unwrap();
				} else {
					t6 = 0u32;
				}
				let t19 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t19);
				let t20 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `text_ascii`.
pub(super) unsafe fn i678da9e51b2a9f71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = splat_n(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any_n(&t2) { break; }
		let t4: R<2> = lo_n(x5);
		let t5 = x0 + cat_w_n(t4, Z2);
		let t6 = addrs_w_n(t5, t2);
		let t7 = ldj_u8_n(|j| (t6[j] as *const u8) as *const u8);
		let t8 = splat_n(128u32);
		let t9 = cge_r(t7, t8);
		let t10 = t2 & t9;
		{
			let t11 = splat_n(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t2 & live;
		let t13 = splat_n(1u32);
		let t14 = x5 + t13;
		let t15 = x5;
		x5 = t14;
		t2 = t2 & live;
	}
	if any_n(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `rr_lang_name`.
pub(super) unsafe fn i686cc659cedf39ca(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> [[u8; 24]; 32] {
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6_8, mut x6_12] = [Z8; 6];
	let mut x6_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x3 = lda_u32(t1, live);
	let t2 = splat(4u32);
	let t3 = t2 * x2;
	let t4 = splat(336u32);
	x4 = t4 + t3;
	let t5 = t2 * x3;
	x5 = x4 + t5;
	x6_0 = splat64((0usize as *const u8) as usize as u64);
	let t6 = addrs_w(x6_0, live);
	let t7 = Z8;
	x6_8 = t7;
	x6_12 = t7;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t8 = addrs_w(x6_0, live);
	let t9 = cgt_r(x1, t7);
	let mut t10 = Z8;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13 = splat(1u32);
		let t14 = x1 - t13;
		let t15 = t2 * t14;
		let t16 = x4 + t15;
		let t17: R<8> = lo(t16);
		let t18 = x0 + cat_w(t17, Z8);
		let t19 = lda_u32(t18, t11);
		t10 = bsl_r(t11, t19, t10);
	}
	{
		t10 = bsl_r(t12, t7, t10);
	}
	x6_8 = x5 + t10;
	let t20 = t2 * x1;
	let t21 = x4 + t20;
	let t22: R<8> = lo(t21);
	let t23 = x0 + cat_w(t22, Z8);
	let t24 = lda_u32(t23, live);
	x6_12 = x5 + t24;
	x6_16 = 0i32 != 0;
	let mut t25 = [[0u8; 24]; 32];
	let t26 = words16(x6_0);
	let t27 = words8(x6_8);
	let t28 = words8(x6_12);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t25[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t25[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn i68b20e9d318132f0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>) -> [[u8; 168]; 8] {
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any_n(&live) { return res; }
	let t0 = splat_n(8u32);
	let t1 = t0 * x3;
	let t2 = splat_n(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat_n(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo_n(t6);
	let t8 = x1 + cat_w_n(t7, Z2);
	let t9 = addrs_w_n(t8, live);
	let t10 = ldj_u64_n(|j| (t9[j] as *const u8) as *const u8);
	let t11: R<2> = lo_n(t10);
	let t12 = splat64_n(arg0 as usize as u64);
	let t13 = ifa34a76351e5b729(l, lid0, live, t12, t11);
	let t14 = t0 * x3;
	let t15 = splat_n(4u32);
	let t16 = t14 + t15;
	let t17 = t0 * t16;
	let t18 = t5 + t17;
	let t19: R<2> = lo_n(t18);
	let t20 = x1 + cat_w_n(t19, Z2);
	let t21 = addrs_w_n(t20, live);
	let t22 = ldj_u64_n(|j| (t21[j] as *const u8) as *const u8);
	let t23 = t0 * x3;
	let t24 = splat_n(2u32);
	let t25 = t23 + t24;
	let t26 = t0 * t25;
	let t27 = t5 + t26;
	let t28: R<2> = lo_n(t27);
	let t29 = x1 + cat_w_n(t28, Z2);
	let t30 = addrs_w_n(t29, live);
	let t31 = ldj_u64_n(|j| (t30[j] as *const u8) as *const u8);
	let t32: R<2> = lo_n(t31);
	let t33 = splat64_n(arg0 as usize as u64);
	let t34 = ifa34a76351e5b729(l, lid0, live, t33, t32);
	let t35 = t0 * x3;
	let t36 = splat_n(6u32);
	let t37 = t35 + t36;
	let t38 = t0 * t37;
	let t39 = t5 + t38;
	let t40: R<2> = lo_n(t39);
	let t41 = x1 + cat_w_n(t40, Z2);
	let t42 = addrs_w_n(t41, live);
	let t43 = ldj_u64_n(|j| (t42[j] as *const u8) as *const u8);
	let t44 = t0 * x3;
	let t45 = splat_n(3u32);
	let t46 = t44 + t45;
	let t47 = t0 * t46;
	let t48 = t5 + t47;
	let t49: R<2> = lo_n(t48);
	let t50 = x1 + cat_w_n(t49, Z2);
	let t51 = addrs_w_n(t50, live);
	let t52 = ldj_u64_n(|j| (t51[j] as *const u8) as *const u8);
	let t53: R<2> = lo_n(t52);
	let t54 = splat64_n(arg0 as usize as u64);
	let t55 = ifa34a76351e5b729(l, lid0, live, t54, t53);
	let t56 = i2ad3b7e3ae7bf60a(l, lid0, live, t13, t22, t34, t43, t55, x2);
	for j in 0..8 { { res[j] = (((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn i68e51a3a3fe798a6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = x0 + splat64_n(344u64);
	let t1 = addrs_w_n(t0, live);
	let t2 = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
	res = lo_n(t2);
	return res;
}

/// `consolidate_places_items_inner`.
pub(super) unsafe fn i690b0cfcc6d517ef(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i3869badf4e4e934a(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `runs_sign`.
pub(super) unsafe fn i692add01555605f3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<8> = lo(t3);
	let t5 = t1 + cat_w(t4, Z8);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn i693936ebc1b6e442(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64, x2: R<16>, x3: R<16>) -> R<16> {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z16; 6];
	let mut live = k;
	let mut res = Z16;
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i69f5de72baf24582(l: &Launch, lid0: u32, k: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
}

